//! Offline artwork for the public guide picker. No capture code ships in the app.
use super::super::rig::Emotion;
use super::*;
use std::io::Write;
use std::process::{Command, Stdio};

// The browser can jump to a new cue on each three-second keyframe.
#[test]
#[ignore = "regenerate the website's companion reels"]
fn export_guide_reels() {
    let ffmpeg = std::env::var_os("HALL_PASS_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let mut renderer = Renderer::default();
    for &id in Character::ALL {
        let file = format!("website/films/guides/{}", id.name().to_lowercase());
        let mut encoder = Command::new(&ffmpeg)
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "bgra",
                "-s",
                "640x640",
                "-r",
                "60",
                "-i",
                "-",
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "slow",
                "-threads",
                "5",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                "18",
                "-g",
                "180",
                "-sc_threshold",
                "0",
                "-movflags",
                "+faststart",
                &format!("{file}.mp4"),
            ])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = encoder.stdin.take().unwrap();
        renderer.crew = Crew::default().pick(id);
        let mut body = Rig::default();
        for frame in -30..540 {
            let t = frame as f32 / 60.;
            let local = t.rem_euclid(3.);
            let emotion = match frame {
                0..=99 => Emotion::Greeting,
                100..=149 => Emotion::Curious,
                180..=315 => Emotion::Celebrating,
                _ => Emotion::Idle,
            };
            body.cue = (emotion, local);
            let look = V(-0.53 * (2.1 * t).cos(), 0.22 * (t * 4.2).sin(), 0.);
            let velocity = if emotion == Emotion::Celebrating {
                V(390. * (local * 8.).sin(), -220. * (local * 12.).sin(), 0.)
            } else {
                V::default()
            };
            body.advance(1. / 60., velocity, look, false, (384..452).contains(&frame));
            if frame < 0 {
                continue;
            }
            // Transparent portraits sit on both the glass dock and its moving selection.
            if frame == 22 {
                let mut portrait = renderer.draw(&body, 144, 0xb8cff1);
                for pixel in portrait.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
                let output = std::fs::File::create(format!("{file}-small.png")).unwrap();
                let mut png = png::Encoder::new(output, 144, 144);
                png.set_color(png::ColorType::Rgba);
                png.set_depth(png::BitDepth::Eight);
                png.write_header()
                    .unwrap()
                    .write_image_data(&portrait)
                    .unwrap();
            }
            let mut pixels = renderer.draw(&body, 640, 0xb8cff1);
            for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = i % 640;
                let y = i / 640;
                if x == 0 || x == 639 || y == 0 || y == 639 {
                    assert_eq!(p[3], 0, "{id:?} clipped at {frame}");
                }
                let a = p[3] as u16;
                for (channel, background) in p.iter_mut().zip([10, 10, 10]) {
                    *channel = ((*channel as u16 * a + background * (255 - a)) / 255) as u8;
                }
            }
            pipe.write_all(&pixels).unwrap();
        }
        drop(pipe);
        assert!(encoder.wait().unwrap().success());
        assert!(
            Command::new(&ffmpeg)
                .args([
                    "-y",
                    "-loglevel",
                    "error",
                    "-ss",
                    "0.35",
                    "-i",
                    &format!("{file}.mp4"),
                    "-frames:v",
                    "1",
                    "-q:v",
                    "2",
                    &format!("{file}.jpg")
                ])
                .status()
                .unwrap()
                .success()
        );
    }
}
