// Runs only inside a disposable worker in an opaque-origin, network-disabled frame.
async function worker({ data: { kind, source, tests, files, assets } }) {
  const send = self.postMessage.bind(self)
  const text = (name) => new TextDecoder().decode(assets[name])
  let output = ''
  function append(value) {
    output += value
    if (output.length > 32768) throw Error('Limit output to 32 KB.')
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

export async function execute({ kind, tests = '', files = {} }, source, signal) {
  if (new TextEncoder().encode(source).length >= 96000) throw Error('Editor limit is 96 KB.')
  const assets = Object.fromEntries(await Promise.all(packages[kind].map(load)))
  signal.throwIfAborted()
  return new Promise((resolve, reject) => {
    const frame = document.createElement('iframe')
    frame.hidden = true
    frame.sandbox = 'allow-scripts'
    // The parent transfers only public runtime assets, input and the current test harness.
    frame.srcdoc = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' blob:; worker-src blob:"><script>
      onmessage=({data,ports:[port]})=>{
        onmessage=null
        const w=new Worker(URL.createObjectURL(new Blob([data.program],{type:'text/javascript'})))
        w.onmessage=e=>{w.terminate();port.postMessage(e.data)}
        w.onerror=e=>{w.terminate();port.postMessage({error:e.message})}
        w.postMessage(data)
      }
    </script>`
    const { port1, port2 } = new MessageChannel()
    const timeout = setTimeout(
      () => finish({ error: 'Run timed out. Check for loops and try again.' }),
      kind === 'py' ? 20000 : 6000,
    )
    const cancel = () => finish({ error: 'Run cancelled.' })
    function finish(result) {
      clearTimeout(timeout)
      signal.removeEventListener('abort', cancel)
      port1.close()
      frame.remove()
      if (typeof result?.output === 'string' && result.output.length <= 32768) resolve(result.output)
      else reject(Error(String(result?.error || 'Run failed.').slice(-3000)))
    }
    signal.addEventListener('abort', cancel)
    port1.onmessage = (e) => finish(e.data)
    frame.onload = () =>
      frame.contentWindow.postMessage(
        { program: 'onmessage=' + worker.toString(), kind, source, tests, files, assets },
        '*',
        [port2],
      )
    document.body.append(frame)
  })
}
