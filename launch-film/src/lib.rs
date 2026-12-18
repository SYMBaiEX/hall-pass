use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir, svgr,
};
include_media_dir!(pub struct LaunchFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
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
    let photo = cast::portrait(id, (t * 30.).round() as _, side);
    svgr!(<g transform={pose(x,y,1.,angle)}>
      <image href={photo} x={-size/2.} y={-size/2.} width={size} height={size}/>
    </g>)
}
fn orbit(cx: f32, cy: f32, r: f32, turn: f32, n: usize) -> Svgr<'static> {
    let dots=(0..n).map(|i|{
        let u=i as f32/n as f32;
        let a=turn-1.35*u;
        let radius=(1.-u)*6.+1.;
        svgr!(<circle cx={cx+r*a.cos()} cy={cy+r*a.sin()} r={radius} fill="#eeeeee" opacity={(1.-u)*0.67}/>)
    }).collect::<Vec<_>>();
    svgr!(<g>
      <circle cx={cx} cy={cy} r={r} fill="none" stroke="#dddddd" stroke-width="1.5" stroke-opacity=".36"/>
      {dots}
      <circle cx={cx+turn.cos()*r} cy={cy+turn.sin()*r} r="9" fill="#ffffff"/>
    </g>)
}
fn nova(x: f32, y: f32, size: f32, spin: f32) -> Svgr<'static> {
    svgr!(<g transform={pose(x,y,size,spin)}>
        <path fill="#ffffff" d="M0,-40 Q2,-2 30,0 Q2,2 0,40 Q-2,2 -30,0 Q-2,-2 0,-40Z"/>
        <circle r="4" fill="#ffffff"/>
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
pub struct LaunchFilmVideo {
    captions: Option<fframes_media::CaptionTrack>,
    sky: Shader,
    moon: fframes_media::ImageData<'static>,
    relief: fframes_media::ImageData<'static>,
    flower: Shader,
    paper: Shader,
}
impl LaunchFilmVideo {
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
            sky: Shader::sksl(include_str!("sky.sksl")),
            moon: fframes_media::ImageData::new_from_bytes(
                "moon.webp",
                include_bytes!("../../website/orbit/moon.webp"),
            )
            .expect("lunar albedo"),
            relief: fframes_media::ImageData::new_from_bytes(
                "relief.webp",
                include_bytes!("../../website/orbit/relief.webp"),
            )
            .expect("lunar relief"),
            flower: Shader::sksl(include_str!("flower.sksl")),
            paper: Shader::sksl(include_str!("paper.sksl")),
        }
    }
}
mod journey;
mod pass;
mod relay;
impl Video for LaunchFilmVideo {
    const FPS: usize = 30;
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
        let read = |clip, cue| AudioTrack::new(clip, Second(cue)..Eof).voice().gain_db(2.);
        AudioMap::from([
            AudioTrack::new("Orbit.wav", Second(0.)..Eof),
            read("vo01.wav", 0.23),
            read("vo02.wav", 5.03),
            read("vo03.wav", 10.26),
            read("vo04.wav", 14.98),
            read("vo05.wav", 19.95),
            read("vo06.wav", 25.04),
            read("vo07.wav", 30.32),
            read("vo08.wav", 35.37),
            read("vo09.wav", 40.30),
            read("vo10.wav", 45.34),
            read("vo11.wav", 49.34),
            read("vo12.wav", 56.16),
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
                .float(
                    "sweep",
                    ease((t - 3.) / 2.) * 1.55
                        + ease((t - 26.) / 5.) * 1.35
                        + ease((t - 44.) / 2.)
                        + 2.7 * rise,
                )
                .float(
                    "horizon",
                    1180. - 350. * rise - 329. * (1. - ease((t - 4.) / 4.)),
                )
                .float("bloom", show(t, 3., 29.95) + 1.45 * rise)
                .float("flare", 0.13 * show(t, 4.50, 5.10)),
        );
        let stop = if t < 30. {
            self.lesson(t, &frame)
        } else if t < 45. {
            let exit = ease((t - 44.14) / 0.84);
            svgr!(<g>
               <g opacity={1.-exit} transform={pose(-53.*exit,-22.*exit,1.+0.06*exit,0.)}>{desk::stage(t,ctx)}</g>
               {relay::baton(t)}
            </g>)
        } else {
            self.relay(t, ctx)
        };
        let ticket = self.ticket(t, &frame);
        let (camera, caption) = if let Some(track) = &self.captions {
            // Clear the bottom of the editor, companion labels and browser rail.
            // Keep the sky full bleed. Ease out of the inset for the two blooms.
            let inset = show(t, 9.36, 27.58) + show(t, 29.46, 54.2);
            let scale = 1. - 0.082 * inset;
            let phrase=frame.get_subtitle_phrase(track).map(|spoken| svgr!(
                <text x="960" y="1023" text-anchor="middle" font-family="Geist" font-weight="500" font-size="53" letter-spacing="-0.6" fill="#fff">{spoken.to_owned()}</text>
            ));
            let opacity = show(t, -0.2, 4.74)
                + show(t, 4.76, 9.27)
                + show(t, 9.88, 27.9)
                + show(t, 29.99, 52.7)
                + show(t, 55.81, 58.72);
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
