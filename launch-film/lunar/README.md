# Closing lunar orbit

[CGI Moon Kit](https://svs.gsfc.nasa.gov/4720/), NASA’s Scientific Visualization Studio, Ernie Wright. Lunar Reconnaissance Orbiter LOLA supplies the elevation measurements. The matching LROC albedo map comes from the Hall Pass website’s orbit assets.

From `launch-film/` run

```sh
mkdir -p frames/lunar5
curl -fL 'https://assets.science.nasa.gov/content/dam/science/cds/svs/a000000/a004700/a004720/ldem_64_uint.tif' -o frames/lunar5/LOLA.tif
shasum -a 256 frames/lunar5/LOLA.tif
cargo run --release --locked --manifest-path lunar/extract/Cargo.toml
```

The extractor expects NASA’s uncompressed little-endian TIFF, SHA-256 `0f40bce8b42864deddb6943a38474879e691d5b20647aa5e54c2612b23106499`. This selection covers 32° W to 32° E and 8° N to 28° S in plate carrée projection at the native 64 samples per degree.

The 4096 × 2304 PNG stores each unsigned sample losslessly as red (high byte) and green (low byte), leaving blue at zero. In metres, the radius is `1727400 + (256 * red + green) / 2`. The film embeds this tile, so the TIFF and extractor are unnecessary for rendering. The SkSL in `src/sky.sksl` computes normals, shadows and subpixel filtering at playback time.
