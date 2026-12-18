// Run only on the assembled public site. Keep original media, fonts and offline
// manifests in the workspace unchanged. No duplicate downloads or CDN transforms.
import { readFile, writeFile, readdir, unlink, appendFile } from 'node:fs/promises'
import { join } from 'node:path'
import sharp from 'sharp'
import woff2 from 'wawoff2'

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

// Serialize the full-resolution conversions to bound build memory on CI.
for (const file of files) {
  const source = join(showcase, file)
  const dest = source.replace(/\.png$/, '.webp')
  const input = sharp(source)
  const { width, height } = await input.metadata()
  const result = await input.webp({ lossless: true, effort: 3 }).toFile(dest)
  if (result.width !== width || result.height !== height) throw Error('Resized screenshot ' + file)
  if (!originals.has(file)) await unlink(source)
}

// Reuse the exact font weights and glyph coverage of the offline app. Later
// @font-face rules win only on public pages that load font.css.
const base = await readFile(join(output, 'base.css'), 'utf8')
const faces = base.match(/@font-face\s*\{[^}]+Geist[^}]+\}/g)
for (const face of faces) {
  const name = face.match(/\/media\/(Geist[\w-]+)\.ttf/)[1]
  const ttf = await readFile(join(output, 'media', name + '.ttf'))
  await writeFile(join(output, 'orbit', name + '.woff2'), await woff2.compress(ttf))
}
await appendFile(
  join(output, 'orbit', 'font.css'),
  '\n' + faces.join('\n').replaceAll('/media/', '/orbit/').replaceAll('.ttf', '.woff2') + '\n',
)
