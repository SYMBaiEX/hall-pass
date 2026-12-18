use fframes::cli::clap; // the derive below expands to `clap::...`
use fframes::{EncoderOptions, RenderOptions, StaticMediaProvider, cli};
#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"),
    not(target_feature = "crt-static"),
))]
use fframes_dylib as _;
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, metal::SkiaMetalCtx,
};
use launch_film::{DEFAULT_FPS, HEIGHT, LaunchFilmMedia, LaunchFilmVideo, WIDTH};
use std::process::ExitCode;

/// Flags of this video next to the standard ones of `fframes::cli` (render, frame, strip,
/// inspect, audio, ...). Run `cargo run --release -- --help`.
#[derive(Debug, clap::Args)]
struct VideoArgs {
    /// Native animation and encoding rate, including preview and frame inspection.
    #[arg(long, global = true, default_value = "60", value_parser = ["60", "120"])]
    fps: String,
    /// Render the same English cues as the sidecar into the picture for autoplay.
    #[arg(long, global = true)]
    open_captions: bool,
    /// Encode for streaming on the public site, keeping the original frame rate.
    #[arg(long, global = true)]
    web: bool,
    /// Render only the orbital background, for example the website's closing Moon.
    #[arg(long, global = true, conflicts_with = "open_captions")]
    sky_only: bool,
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    // Preview seeks and CLI frame ranges use Video::FPS, so select the time
    // base before resolving any timestamps, even for a single-frame render.
    match args.app.fps.as_str() {
        "120" => run::<120>(args),
        _ => run::<DEFAULT_FPS>(args),
    }
}

fn run<const RATE: usize>(args: cli::Cli<VideoArgs>) -> ExitCode {
    let media = LaunchFilmMedia::prepare().expect("media");
    let video = LaunchFilmVideo::<RATE>::new(&media)
        .with_captions(args.app.open_captions)
        .with_sky_only(args.app.sky_only);
    let gpu = SkiaMetalCtx::new(WIDTH, HEIGHT).expect("GPU context");

    let encoder = if args.app.web {
        EncoderOptions {
            // Keep the buffer cap across the full film, with a seek point every two seconds.
            gop_size: (2 * RATE) as i32,
            segment_frames: Some(60 * RATE),
            codec_params: Some(&[
                ("crf", "21"),
                ("preset", "slow"),
                ("tune", "animation"),
                ("maxrate", "5M"),
                ("bufsize", "10M"),
            ]),
            ..Default::default()
        }
    } else {
        EncoderOptions {
            codec_params: Some(&[("crf", "14"), ("preset", "medium"), ("tune", "animation")]),
            ..Default::default()
        }
    };
    cli::new(
        &video,
        RenderOptions {
            media: Some(&media),
            audio_mix: fframes::AudioMixOptions {
                master_gain_db: 2.10,
                limiter: Some(fframes::LimiterOptions {
                    ceiling_db: -1.6,
                    ..Default::default()
                }),
                ..Default::default()
            },
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                ..encoder
            },
            ..Default::default()
        },
    )
    .args(args)
    // Frame previews (frame, strip, onion) render with the same Skia backend.
    .backend(
        SkiaFFramesRenderer::new_metal(
            &gpu,
            SkiaPipelineConfig {
                concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
                ..Default::default()
            },
        )
        .expect("skia renderer"),
    )
    // `preview` opens the real-time GPU player.
    .preview(fframes_native_player::cli_preview)
    .run()
}
