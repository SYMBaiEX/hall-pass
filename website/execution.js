// Runs only inside a disposable worker in an opaque-origin, network-disabled frame.
const INPUT_LIMIT = 96000
const OUTPUT_LIMIT = 32768
const TIMEOUTS = { py: 20000, sql: 6000, ts: 12000, js: 6000 }
const encoder = new TextEncoder()
const byteLength = (value) => encoder.encode(value).length

async function worker({ data: { kind, source, tests, files, assets } }) {
  const outputLimit = 32768
  const encoder = new TextEncoder()
  const send = self.postMessage.bind(self)
  const text = (name) => new TextDecoder().decode(assets[name])
  let output = ''
  let outputBytes = 0
  function append(value) {
    value = String(value)
    outputBytes += encoder.encode(value).length
    if (outputBytes >= outputLimit) throw Error('Limit output to 32 KB.')
    output += value
  }
  try {
    const entries = Object.keys(files).sort()
    let script = [entries.map((k) => files[k]).join('\n'), source, tests].join('\n')
    if (kind === 'sql') {
      const init = Function(text('sql-wasm.js') + '\nreturn initSqlJs')()
      const SQL = await init({ wasmBinary: assets['sql-wasm.wasm'] })
      for (const key of [null, ...entries]) {
        const db = new SQL.Database()
        if (key) append('--- ' + key + ' ---\n')
        db.run(key ? files[key] : tests)
        const statement = db.prepare(source)
        while (statement.step())
          append(
            statement
              .get()
              .map((v) => (v === null ? 'NULL' : v instanceof Uint8Array ? '[bytes]' : v))
              .join(',') + '\n',
          )
        statement.free()
        db.close()
      }
    } else if (kind === 'py') {
      // Supply the packaged CPython files in memory, without network permissions.
      const asset = (url) => {
        const name = String(url).split('/').pop()
        if (!Object.hasOwn(assets, name)) throw Error('Unavailable Python package: ' + name)
        return name
      }
      self.fetch = async (url) =>
        new Response(assets[asset(url)], {
          headers: {
            'Content-Type': String(url).endsWith('.wasm') ? 'application/wasm' : 'application/octet-stream',
          },
        })
      self.importScripts = (url) => (0, eval)(text(asset(url)))
      ;(0, eval)(text('pyodide.js'))
      const py = await self.loadPyodide({
        indexURL: 'https://runtime.invalid/',
        stdout: (line) => append(line + '\n'),
        stderr: (line) => append(line + '\n'),
      })
      py.runPython(script)
    } else {
      if (kind === 'ts') {
        const compile = Function(
          'lesson',
          'library',
          text('typescript.js') + '\nreturn ' + text('check-ts.js'),
        )
        script = compile(script, text('lib.es5.d.ts'))
      }
      Function('console', script)({ log: (...args) => append(args.map(String).join(' ') + '\n') })
    }
    send({ output })
  } catch (err) {
    send({ error: String(err).slice(-3000) })
  }
}

const packages = {
  py: ['pyodide.js', 'pyodide.asm.js', 'pyodide.asm.wasm', 'python_stdlib.zip', 'pyodide-lock.json'],
  sql: ['sql-wasm.js', 'sql-wasm.wasm'],
  ts: ['typescript.js', 'lib.es5.d.ts', 'check-ts.js'],
  js: [],
}
const cache = new Map()
async function load(name) {
  if (!cache.has(name))
    cache.set(
      name,
      fetch('/runtime/' + name)
        .then((r) => {
          if (!r.ok) throw Error('Runtime unavailable. Check your connection and retry.')
          return r.arrayBuffer()
        })
        .catch((e) => {
          cache.delete(name)
          throw e
        }),
    )
  return [name, await cache.get(name)]
}

function validFileName(name) {
  return (
    name.length <= 86 &&
    /^[a-z0-9-]+$/.test(name) &&
    !name.startsWith('-') &&
    !name.endsWith('-')
  )
}

function validate(kind, tests, files, source, signal) {
  if (!Object.hasOwn(packages, kind)) throw Error('Unsupported exercise runtime.')
  if (typeof source !== 'string' || byteLength(source) >= INPUT_LIMIT) throw Error('Editor limit is 96 KB.')
  if (typeof tests !== 'string') throw Error('Invalid exercise harness.')
  if (!files || typeof files !== 'object' || Array.isArray(files)) throw Error('Invalid exercise files.')
  if (!signal || typeof signal.addEventListener !== 'function' || typeof signal.removeEventListener !== 'function')
    throw Error('Execution requires an abort signal.')
  const entries = Object.entries(files)
  if (entries.length > 6) throw Error('Invalid exercise files.')
  let harness = byteLength(tests)
  for (const [name, value] of entries) {
    if (!validFileName(name) || typeof value !== 'string') throw Error('Invalid exercise files.')
    harness += byteLength(value)
  }
  if (harness >= INPUT_LIMIT) throw Error('Exercise harness limit is 96 KB.')
}

async function loadAssets(kind, signal, deadline) {
  const loading = Promise.all(packages[kind].map(load))
  let cancel, timer
  const bounded = new Promise((_, reject) => {
    cancel = () => reject(Error('Run cancelled.'))
    timer = setTimeout(
      () => reject(Error('Runtime unavailable. Check your connection and retry.')),
      Math.max(1, deadline - Date.now()),
    )
    if (signal.aborted) cancel()
    else signal.addEventListener('abort', cancel, { once: true })
  })
  try {
    return Object.fromEntries(await Promise.race([loading, bounded]))
  } finally {
    clearTimeout(timer)
    signal.removeEventListener('abort', cancel)
  }
}

export async function execute({ kind, tests = '', files = {} }, source, signal) {
  validate(kind, tests, files, source, signal)
  const deadline = Date.now() + TIMEOUTS[kind]
  const assets = await loadAssets(kind, signal, deadline)
  if (signal.aborted) throw Error('Run cancelled.')
  return new Promise((resolve, reject) => {
    const frame = document.createElement('iframe')
    frame.hidden = true
    frame.sandbox = 'allow-scripts'
    // The parent transfers only public runtime assets, input and the current test harness.
    frame.srcdoc = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' blob:; worker-src blob:"><script>
      onmessage=({data,ports:[port]})=>{
        onmessage=null
        let w,stopped
        port.onmessage=e=>{if(e.data==='stop'){stopped=true;w?.terminate()}}
        const url=URL.createObjectURL(new Blob([data.program],{type:'text/javascript'}))
        w=new Worker(url)
        URL.revokeObjectURL(url)
        if(stopped)w.terminate()
        w.onmessage=e=>{w.terminate();port.postMessage(e.data)}
        w.onerror=e=>{w.terminate();port.postMessage({error:e.message})}
        const transfer=Object.values(data.assets).filter(v=>v instanceof ArrayBuffer)
        w.postMessage(data,transfer)
      }
    </script>`
    const { port1, port2 } = new MessageChannel()
    const timeout = setTimeout(
      () => finish({ error: 'Run timed out. Check for loops and try again.' }),
      Math.max(1, deadline - Date.now()),
    )
    const cancel = () => finish({ error: 'Run cancelled.' })
    let settled = false
    function finish(result) {
      if (settled) return
      settled = true
      clearTimeout(timeout)
      signal.removeEventListener('abort', cancel)
      try {
        port1.postMessage('stop')
      } catch {}
      setTimeout(() => port1.close(), 0)
      frame.remove()
      if (typeof result?.output === 'string' && byteLength(result.output) < OUTPUT_LIMIT) resolve(result.output)
      else reject(Error(String(result?.error || 'Run failed.').slice(-3000)))
    }
    signal.addEventListener('abort', cancel)
    port1.onmessage = (e) => finish(e.data)
    frame.onload = () => {
      try {
        const copies = Object.fromEntries(
          Object.entries(assets).map(([name, buffer]) => [name, buffer.slice(0)]),
        )
        frame.contentWindow.postMessage(
          { program: 'onmessage=' + worker.toString(), kind, source, tests, files, assets: copies },
          '*',
          [port2, ...Object.values(copies)],
        )
      } catch {
        finish({ error: 'Runtime unavailable. Check your connection and retry.' })
      }
    }
    document.body.append(frame)
  })
}
