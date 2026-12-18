// Build the wide flyover's high-resolution textures from the full-size JPEGs
// credited in website/orbit/credits.txt. Pass a folder with day.jpg (5400),
// night.jpg (13500) and clouds.jpg (8192). The film and portrait maps stay intact.
const { join } = require('node:path')
const sharp = require(require.resolve('sharp', { paths: [join(__dirname, '../website')] }))

async function generate(source, out) {
  if (!source) throw Error('Expected the directory containing the three source maps')
  for (const [name, width, quality] of [
    ['day', 5400, 88],
    ['night', 8000, 92],
    ['clouds', 6400, 80],
  ]) {
    const image = sharp(join(source, name + '.jpg'))
    const info = await image.metadata()
    if (info.width < width || info.width !== 2 * info.height) throw Error('Unexpected map size for ' + name)
    // Same texel density throughout. The sunrise masks the northern and
    // eastern lights. Keep a border for the film's bloom taps and mipmaps.
    const lights = name === 'night'
    const crop = lights
      ? { left: 2320, top: 640, width: 2816, height: 1120 }
      : { left: width * 29 / 100, top: width * 4 / 100, width: width * 44 / 100, height: width * 18 / 100 }
    let tile = image.resize(width).extract(crop)
    if (lights) {
      // The film only samples red and blue. Pack them into the first two
      // channels for direct RG8 upload without a per-visitor conversion.
      const raw = { width: crop.width, height: crop.height, channels: 3 }
      const rgb = await tile.removeAlpha().raw().toBuffer()
      for (let i = 0; i < rgb.length; i += 3) {
        const green = rgb[i + 1]
        rgb[i + 1] = rgb[i + 2]
        rgb[i + 2] = green
      }
      tile = sharp(rgb, { raw })
    }
    const file = (lights ? 'lights' : name) + '-detail.webp'
    const result = await tile.webp({ quality, effort: 5 }).toFile(join(out, file))
    console.log(file, result.width, result.height, result.size)
  }
}

generate(process.argv[2], process.argv[3] || 'website/orbit')
