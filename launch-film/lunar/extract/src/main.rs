use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom};

fn main() -> std::io::Result<()> {
    let mut file = File::open("frames/lunar5/LOLA.tif")?;
    // Uncompressed little-endian half-metre samples in the NASA LOLA LDEM 64 DEM.
    let mut header = [0u8; 8];
    file.read_exact(&mut header)?;
    assert_eq!(header, [73, 73, 42, 0, 8, 0, 164, 31]);
    let w = 4096;
    let h = 2304;
    let lon = 0_i64;
    let lat = 8_i64;
    let mut buf = vec![0; 2 * w];
    let mut tile = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let row = ((90 - lat) * 64 + y as i64) as u64;
        let col = ((180 + lon - 32) * 64) as u64;
        file.seek(SeekFrom::Start(8 + 2 * (row * 23040 + col)))?;
        file.read_exact(&mut buf)?;
        for sample in buf.chunks_exact(2) {
            tile.extend_from_slice(&[sample[1], sample[0], 0]);
        }
    }
    let writer = BufWriter::new(File::create("lunar/lola.png")?);
    let mut png = png::Encoder::new(writer, w as _, h as _);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.add_text_chunk(
        "Source".into(),
        "NASA CGI Moon Kit, Ernie Wright, LDEM 64 UINT, 0.5m steps above radius 1727400m, R*256+G"
            .into(),
    )
    .unwrap();
    png.add_text_chunk(
        "Bounds".into(),
        format!(
            "Longitude {} to {}, latitude {} to {}, plate carree",
            lon - 32,
            lon + 32,
            lat,
            lat - 36
        ),
    )
    .unwrap();
    png.write_header()?.write_image_data(&tile)?;
    Ok(())
}
