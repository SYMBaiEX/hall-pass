import { build } from 'esbuild'
import { constants, copyFileSync, cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { gzipSync } from 'node:zlib'
import { execFileSync } from 'node:child_process'

process.chdir(fileURLToPath(new URL('../..', import.meta.url)))
const source = 'experiments/wisp-vgpu'
const dir = '.build/wisp-vgpu'
const out = dir + '/public/orbit'
mkdirSync(dir, {recursive:true})
execFileSync('sh', [source + '/packed/build.sh'], {stdio:'inherit'})
function fixture(name, base) {
  const path = dir + '/' + name
  rmSync(path, {recursive: true, force: true})
  cpSync(base, path, {recursive: true, mode: constants.COPYFILE_FICLONE})
  return path
}
const match = fixture('public', 'website/public')
copyFileSync(dir+'/packed.wasm', out+'/guide.wasm')
copyFileSync(out+'/guide-worker.js', out+'/production-worker.js')
copyFileSync(source+'/worker.js', out+'/guide-worker.js')
const bundle = await build({
  absWorkingDir: process.cwd(),
  entryPoints: [source+'/renderer.js'], bundle: true, minify: true, format: 'esm',
  target: 'es2022', loader: {'.wgsl':'text'}, write:false, metafile:true,
})
const js = bundle.outputFiles[0].contents
writeFileSync(out+'/guide-vgpu.js', js)
writeFileSync(dir+'/bundle.json', JSON.stringify(bundle.metafile))
console.log('Wisp vGPU module',js.length,'bytes,',gzipSync(js).length,'gzip')

// Same worker presentation path, different API. Only the second local
// fixture points at the WebGL control with identical packed geometry.
const control = fixture('gl', match)
rmSync(control + '/orbit/guide-vgpu.js')
execFileSync(process.execPath, [source + '/packed-gl/build.mjs', control], {stdio:'inherit'})
const worker = readFileSync(source + '/worker.js', 'utf8')
writeFileSync(control + '/orbit/guide-worker.js', worker
  .replace("'vgpu'", "'packed-gl'")
  .replaceAll('createGuideVGPU', 'createPackedGL')
  .replace('guide-vgpu.js', 'packed-gl.js'))

const studio = fixture('studio', match)
writeFileSync(studio + '/orbit/guide-worker.js', worker.replace("'vgpu'", "'studio'"))
