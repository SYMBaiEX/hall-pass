// Give the online document, loader and Wasm the same cache identity, even when
// the previous service worker still controls the first navigation after deploy.
import { createHash } from 'node:crypto'
import { readFile, readdir, writeFile } from 'node:fs/promises'

const hash = createHash('sha256')
for (const file of ['.study/shell.js', '.study/workspace.js', '.study/learn.js', 'public/gpui/hall.js', 'public/gpui/hall_bg.wasm', 'public/gpui/math.js',
  'public/orbit/guide-speech.js', 'public/orbit/workspace-guide.js', 'public/orbit/guide-worker.js', 'public/orbit/guide.wasm']) {
  hash.update(await readFile(file))
}
const revision = '?gpui=' + hash.digest('hex').slice(0, 16)

async function stamp(file, edits) {
  let text = await readFile(file, 'utf8')
  for (const [from, to] of edits) {
    if (text.split(from).length !== 2) throw Error('Check GPUI revision marker in ' + file + ' for ' + from)
    text = text.replace(from, to)
  }
  await writeFile(file, text)
}

// The shared shell provides progress and goal data to every authenticated
// page. A new entry script must never read an older snapshot format.
for (const file of await readdir('.study')) {
  if (!file.endsWith('.html')) continue
  const path = '.study/' + file
  const source = await readFile(path, 'utf8')
  if (source.includes('src="/shell.js"')) {
    await writeFile(path, source.replace('src="/shell.js"', 'src="/shell.js' + revision + '"'))
  }
}

for (const page of ['workspace', 'learn']) {
  await stamp('.study/' + page + '.html', [
    ['src="/' + page + '.js"', 'src="/' + page + '.js' + revision + '"'],
  ])
  await stamp('.study/' + page + '.js', [
    ["import('/gpui/math.js')", "import('/gpui/math.js" + revision + "')"],
    ["import('/gpui/hall.js')", "import('/gpui/hall.js" + revision + "')"],
    ['await init()', "await init({module_or_path: '/gpui/hall_bg.wasm" + revision + "'})"],
  ])
}
// A CSS-only update should not force another Wasm download.
const readerCSS = '?gpui=' + createHash('sha256').update(await readFile('.study/learn.css')).digest('hex').slice(0, 16)
await stamp('.study/learn.html', [
  ['href="/learn.css"', 'href="/learn.css' + readerCSS + '"'],
])
await stamp('public/offline-worker.js', [
  ["const READER_CSS_QUERY = ''", "const READER_CSS_QUERY = '" + readerCSS + "'"],
  ["const GPUI_QUERY = ''", "const GPUI_QUERY = '" + revision + "'"],
])

// Every actor dependency must belong to the same generation as its GPUI caller.
await stamp('.study/workspace.html', ['guide-speech', 'workspace-guide'].map(name =>
  [`src="/orbit/${name}.js"`, `src="/orbit/${name}.js${revision}"`]))
await stamp('public/orbit/workspace-guide.js', [
  ["'/orbit/guide-worker.js'", `'/orbit/guide-worker.js${revision}'`],
])
await stamp('public/orbit/guide-worker.js', [
  ["'/orbit/guide.wasm'", `'/orbit/guide.wasm${revision}'`],
])
