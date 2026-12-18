use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir, svgr,
};
include_media_dir!(pub struct LaunchFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
pub const DEFAULT_FPS: usize = 60;
mod tokens {
    pub mod color {
        pub const RGB_MAX: u32 = 0xffffff;
    }
}
#[path = "../../src/ui/wisp/"]
#[allow(dead_code, unexpected_cfgs)]
mod cast {
    mod crew;
    mod metal;
    #[path = "rig.rs"]
    mod physics;
    mod render;
    include!("cast.rs");
}
use fframes::{
    Shader, ShaderUniforms, Transform,
    animation::{AnimationRuntime, Easing},
};
use std::f32::consts::PI;
use std::sync::LazyLock;
mod desk;
const WHITE: &str = "#ffffff";
const HAZE: &str = "#bbbbbb";
static EASE: LazyLock<AnimationRuntime> =
    LazyLock::new(|| AnimationRuntime::new(1., &Easing::EaseInOut));
fn unit(t: f32) -> f32 {
    t.clamp(0., 1.)
}
fn ease(t: f32) -> f32 {
    EASE.solve(&unit(t))
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn show(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / 0.38) * ease((b - t) / 0.33)
}
fn pose(x: f32, y: f32, s: f32, rot: f32) -> Transform {
    Transform {
        translate_x: x.into(),
        translate_y: y.into(),
        rotate: (rot as f64).into(),
        scale: (s as f64).into(),
        ..Default::default()
    }
}
fn word(x: f32, y: f32, size: f32, label: &str, ink: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="Geist" font-size={size} font-weight="700" letter-spacing={-size*0.045} fill={ink}>{label.to_owned()}</text>)
}
fn mono(x: f32, y: f32, size: f32, label: &str, ink: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="Geist Mono" font-weight="500" font-size={size} fill={ink}>{label.to_owned()}</text>)
}
fn line(t: f32, x: f32, y: f32, size: f32, label: &str, ink: &'static str) -> Svgr<'static> {
    let a = ease(t / 0.52);
    svgr!(<g opacity={a} transform={Transform::translate(0.,65.*(1.-a))}>{word(x,y,size,label,ink)}</g>)
}
fn middle(x: f32, y: f32, size: f32, label: &str, ink: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="Geist" font-weight="700" font-size={size} fill={ink} text-anchor="middle" letter-spacing={-size*0.038}>{label.to_owned()}</text>)
}
fn mascot(id: usize, t: f32, x: f32, y: f32, size: f32, angle: f32) -> Svgr<'static> {
    let side = if size > 510. {
        960
    } else if size > 320. {
        576
    } else {
        336
    };
    let photo = cast::portrait(id, cast::tick(t), side);
    svgr!(<g transform={pose(x,y,1.,angle)}>
      <image href={photo} x={-size/2.} y={-size/2.} width={size} height={size}/>
    </g>)
}
fn nova(x: f32, y: f32, size: f32, spin: f32) -> Svgr<'static> {
    svgr!(<g transform={pose(x,y,size,spin)}>
        <path fill="#ffffff" d="M0,-40 Q2,-2 30,0 Q2,2 0,40 Q-2,2 -30,0 Q-2,-2 0,-40Z"/>
        <circle r="4" fill="#ffffff"/>
    </g>)
}
fn glint(x: f32, y: f32, size: f32, tint: [f32; 3]) -> Svgr<'static> {
    static SPARK: LazyLock<Shader> = LazyLock::new(|| Shader::sksl(include_str!("spark.sksl")));
    let [r, g, b] = tint;
    let light = SPARK.draw(
        &Frame::new(0, 0, DEFAULT_FPS),
        ShaderUniforms::new().float3("tint", r, g, b),
    );
    svgr!(<g transform={pose(x,y,size,0.)}>
        <image href={light.href()} x="-160" y="-160" width="320" height="320"/>
    </g>)
}
fn sparks(t: f32, cx: f32, cy: f32, r: f32, n: usize) -> Svgr<'static> {
    let stars = (0..n)
        .map(|i| {
            let q = i as f32;
            let a = q * 2.399 + t * 0.33;
            let f = (t * 0.34 + q * 0.606).rem_euclid(1.);
            let rr = r * (0.38 + 0.88 * f);
            nova(
                cx + a.cos() * rr,
                cy + a.sin() * rr,
                (f * PI).sin().powi(2) * (0.23 + 0.21 * a.sin().abs()),
                20. * t + q,
            )
        })
        .collect::<Vec<_>>();
    svgr!(<g>{stars}</g>)
}
#[derive(Debug)]
pub struct LaunchFilmVideo<const RATE: usize = DEFAULT_FPS> {
    captions: Option<fframes_media::CaptionTrack>,
    sky_only: bool,
    sky: Shader,
    day: fframes_media::ImageData<'static>,
    night: fframes_media::ImageData<'static>,
    clouds: fframes_media::ImageData<'static>,
    moon: fframes_media::ImageData<'static>,
    relief: fframes_media::ImageData<'static>,
    flower: Shader,
    paper: Shader,
    portal: Shader,
}
impl<const RATE: usize> LaunchFilmVideo<RATE> {
    pub fn with_sky_only(mut self, enabled: bool) -> Self {
        self.sky_only = enabled;
        self
    }

    pub fn with_captions(mut self, enabled: bool) -> Self {
        // Keep the external SRT and the social cut on a single time base.
        self.captions = enabled.then(|| {
            let mut vtt = String::from("WEBVTT\n\n");
            for line in include_str!("../Hall-Pass-Launch.en.srt").lines() {
                if line.contains(" --> ") {
                    vtt.push_str(&line.replace(',', "."));
                } else {
                    vtt.push_str(line);
                }
                vtt.push('\n');
            }
            fframes_media::CaptionTrack::parse(&vtt).expect("valid English subtitle cues")
        });
        self
    }

    pub fn new(_: &LaunchFilmMedia) -> Self {
        Self {
            captions: None,
            sky_only: false,
            sky: Shader::sksl(concat!(
                include_str!("sky.sksl"),
                include_str!("../../website/orbit/earthrise.sksl")
            )),
            day: fframes_media::ImageData::new_from_bytes(
                "day.webp",
                include_bytes!("../../website/orbit/day.webp"),
            )
            .expect("Earth day map"),
            night: fframes_media::ImageData::new_from_bytes(
                "night.webp",
                include_bytes!("../../website/orbit/night.webp"),
            )
            .expect("Earth lights"),
            clouds: fframes_media::ImageData::new_from_bytes(
                "clouds.webp",
                include_bytes!("../../website/orbit/clouds.webp"),
            )
            .expect("Earth clouds"),
            moon: fframes_media::ImageData::new_from_bytes(
                "moon.webp",
                include_bytes!("../../website/orbit/moon.webp"),
            )
            .expect("lunar albedo"),
            relief: fframes_media::ImageData::new_from_bytes(
                "lola.png",
                include_bytes!("../lunar/lola.png"),
            )
            .expect("lunar relief"),
            flower: Shader::sksl(include_str!("flower.sksl")),
            portal: Shader::sksl(concat!(
                include_str!("optics.sksl"),
                include_str!("portal.sksl")
            )),
            paper: Shader::sksl(include_str!("paper.sksl")),
        }
    }
}
mod journey;
mod pass;
mod relay;
mod rim;
impl<const RATE: usize> Video for LaunchFilmVideo<RATE> {
    const FPS: usize = RATE;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(60.)
    }
    fn audio(&self) -> AudioMap<'_> {
        use fframes::{
            AudioTimestamp::{Eof, Second},
            AudioTrack,
        };
        // Match the individual takes before the score and master limiter.
        let read = |clip, cue, db| AudioTrack::new(clip, Second(cue)..Eof).voice().gain_db(db);
        AudioMap::from([
            AudioTrack::new("Orbit.wav", Second(0.)..Eof),
            read("vo01.wav", 0.20, 2.35),
            read("vo02.wav", 4.84, 2.35),
            read("vo03.wav", 9.98, 2.35),
            read("vo04.wav", 15.20, 2.35),
            read("vo05.wav", 20.12, 2.35),
            read("vo06.wav", 24.99, 2.35),
            read("vo07.wav", 28.62, 2.35),
            read("vo08.wav", 35.34, 2.35),
            read("vo09.wav", 39.77, 2.35),
            read("vo10.wav", 45.04, 2.35),
            read("vo11.wav", 49.34, 2.35),
            read("vo12.wav", 56.16, 2.35),
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let rise = ease((t - 52.4) / 4.2);
        let sky = self.sky.draw(
            &frame,
            ShaderUniforms::new()
                .image("rock", &self.moon)
                .image("terrain", &self.relief)
                .image("dayMap", &self.day)
                .image("nightMap", &self.night)
                .image("cloudMap", &self.clouds)
                .float(
                    "sweep",
                    ease((t - 3.) / 2.) * 1.55
                        + ease((t - 26.) / 5.) * 1.35
                        + ease((t - 44.) / 2.)
                        + 2.7 * rise,
                )
                .float(
                    "horizon",
                    1180.
                        - 350. * rise
                        - (372. + 53. * ease(t / 2.8)) * (1. - ease((t - 3.65) / 3.3)),
                )
                .float("bloom", show(t, 3., 29.95) + 1.45 * rise)
                .float(
                    "flare",
                    0.086 * show(t, 4.36, 5.13) + 0.076 * show(t, 29.45, 30.26),
                ),
        );
        if self.sky_only {
            return svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">
                <image href={sky.href()} width="1920" height="1080"/>
            </svg>);
        }
        let stop = if t < 30. {
            self.lesson(t, &frame)
        } else if t < 45. {
            let exit = ease((t - 44.14) / 0.84);
            let enter = ease((t - 30.) / 0.55);
            svgr!(<g>
               <g opacity={(1.-exit)*enter} transform={pose(-53.*exit+96.*(1.-enter),-22.*exit+54.*(1.-enter),0.9+0.1*enter+0.06*exit,0.)}>{desk::stage(t,ctx)}</g>
               {relay::baton(t)}
            </g>)
        } else {
            self.relay(&frame)
        };
        let ticket = self.ticket(t, &frame);
        let (camera, caption) = if let Some(track) = &self.captions {
            // Clear the bottom of the editor, companion labels and browser rail.
            // The narrator now carries the viewer directly from bloom to paths.
            let inset = show(t, 9.36, 54.2);
            let scale = 1. - 0.082 * inset;
            let phrase=frame.get_subtitle_phrase(track).map(|spoken| svgr!(
                <text x="960" y="1023" text-anchor="middle" font-family="Geist" font-weight="500" font-size="53" letter-spacing="-0.6" fill="#fff">{spoken.to_owned()}</text>
            ));
            let opacity = show(t, -0.2, 27.83) + show(t, 28.20, 52.89) + show(t, 55.81, 58.72);
            let band = svgr!(<g>
                <rect y="944" width="1920" height="136" fill="#060606" opacity={0.92*opacity}/>
                {phrase}
            </g>);
            (pose(960. * (1. - scale), 0., scale, 0.), Some(band))
        } else {
            (Transform::default(), None)
        };
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">
            <image href={sky.href()} width="1920" height="1080"/>
            <g transform={camera}>{stop}</g>{ticket}{caption}
        </svg>)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_output_frame_advances_the_rig_at_the_same_wall_time() {
        for (fps, stride) in [
            (LaunchFilmVideo::<60>::FPS, 2),
            (LaunchFilmVideo::<120>::FPS, 1),
        ] {
            for i in 0..60 * fps {
                let frame = Frame::new(i, i, fps);
                assert_eq!(cast::tick(frame.seconds()), i as i32 * stride);
            }
        }
    }
}
