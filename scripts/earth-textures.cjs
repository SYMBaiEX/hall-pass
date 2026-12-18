// Build the wide flyover's high-resolution textures from the full-size JPEGs
// credited in website/orbit/credits.txt. Pass a folder with day.jpg (5400),
// night.jpg (13500) and clouds.jpg (8192). The film and portrait maps stay intact.
const { join } = require('node:path')
const sharp = require(require.resolve('sharp', { paths: [join(__dirname, '../website')] }))

async function generate(source, out) {
  if (!source) throw Error('Expected the directory containing the three source maps')
  for (const [name, width, quality] of [
    ['day', 5400, 88],
    ['night', 8000, 86],
    ['clouds', 6400, 80],
  ]) {
    // The flyover samples a bounded geographic rectangle. Resample once,
    // before cropping, to keep all maps in exactly the same UV coordinates.
    const image = sharp(join(source, name + '.jpg'))
    const info = await image.metadata()
    if (info.width < width || info.width !== 2 * info.height) throw Error('Unexpected map size for ' + name)
    const result = await image
      .resize(width)
      .extract({
        left: (width * 29) / 100,
        top: (width * 4) / 100,
        width: (width * 44) / 100,
        height: (width * 18) / 100,
      })
      .webp({ quality, effort: 5 })
      .toFile(join(out, name + '-detail.webp'))
    console.log(name, result.width, result.height, result.size)
  }
}

generate(process.argv[2], process.argv[3] || 'website/orbit')
