// Run only on the assembled public site. Keep original media, fonts and offline
// manifests in the workspace unchanged. No duplicate downloads or CDN transforms.
import { createHash } from 'node:crypto'
import { mkdir, readFile, writeFile, readdir, unlink, appendFile } from 'node:fs/promises'
import { join } from 'node:path'
import sharp from 'sharp'
import woff2 from 'wawoff2'

// Keep encodings at the repository root. The website is an npm workspace,
// so its own .vercel directory is discarded on a fresh checkout.
// A changed source, encoder, recipe or damaged cache entry requires a fresh encode.
const cache = new URL('../../.vercel/cache/public-media/', import.meta.url)
const recipe = createHash('sha256')
  .update(await readFile(new URL(import.meta.url)))
  .update(await readFile(new URL('../../package-lock.json', import.meta.url)))
  .update(JSON.stringify(sharp.versions))
let reused = 0
async function encode(name, source, convert) {
  const path = new URL(name, cache)
  const key = recipe.copy().update(name).update(source).digest()
  const hash = bytes => createHash('sha256').update(key).update(bytes).digest()
  try {
    const entry = await readFile(path)
    const bytes = entry.subarray(32)
    if (bytes.length && entry.subarray(0, 32).equals(hash(bytes))) {
      reused++
      return bytes
    }
  } catch {
    // A clean build has no previous output.
  }
  const bytes = await convert(source)
  try {
    await mkdir(cache, { recursive: true })
    await writeFile(path, Buffer.concat([hash(bytes), bytes]))
  } catch {
    // A read-only or full cache must not prevent a clean build.
  }
  return bytes
}

const output = process.argv[2]
const showcase = join(output, 'showcase')
const files = (await readdir(showcase)).filter((name) => name.endsWith('.png'))
const originals = new Set()
for (const entry of await readdir(output, { recursive: true })) {
  if (!entry.endsWith('.html')) continue
  const page = join(output, entry)
  const html = await readFile(page, 'utf8')
  if (!html.includes('/showcase/')) continue
  // Keep public PNG URLs used for social previews. Other links and screenshots
  // share one full-resolution, lossless WebP including on the Mac preview tabs.
  const next = html.replace(
    /(https:\/\/hallpasslabs\.com)?\/showcase\/([a-z0-9-]+)\.png/g,
    (url, canonical, key) => {
      if (!files.includes(key + '.png')) throw Error('Missing public screenshot ' + key)
      if (canonical) {
        originals.add(key + '.png')
        return url
      }
      return '/showcase/' + key + '.webp'
    },
  )
  await writeFile(page, next)
}

async function screenshot(file) {
  const source = join(showcase, file)
  const dest = source.replace(/\.png$/, '.webp')
  const webp = await encode(file + '.webp', await readFile(source), async bytes => {
    const input = sharp(bytes)
    const { width, height } = await input.metadata()
    const { data, info } = await input.webp({ lossless: true, effort: 3 }).toBuffer({ resolveWithObject: true })
    if (info.width !== width || info.height !== height) throw Error('Resized screenshot ' + file)
    return data
  })
  await writeFile(dest, webp)
  if (!originals.has(file)) await unlink(source)
}

// Bound the number of full-resolution images in memory on a two-core builder.
for (let i = 0; i < files.length; i += 2) {
  await Promise.all(files.slice(i, i + 2).map(screenshot))
}

// Reuse the exact font weights and glyph coverage of the offline app. Later
// @font-face rules win only on public pages that load font.css.
const base = await readFile(join(output, 'base.css'), 'utf8')
const faces = base.match(/@font-face\s*\{[^}]+Geist[^}]+\}/g)
for (const face of faces) {
  const name = face.match(/\/media\/(Geist[\w-]+)\.ttf/)[1]
  const ttf = await readFile(join(output, 'media', name + '.ttf'))
  await writeFile(join(output, 'orbit', name + '.woff2'), await encode(name + '.woff2', ttf, bytes => woff2.compress(bytes)))
}
await appendFile(
  join(output, 'orbit', 'font.css'),
  '\n' + faces.join('\n').replaceAll('/media/', '/orbit/').replaceAll('.ttf', '.woff2') + '\n',
)
console.log(`Reused ${reused} of ${files.length + faces.length} public media encodings.`)
