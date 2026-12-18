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
    mod render;
    mod rig;
    include!("cast.rs");
}
use fframes::{
    Shader, ShaderUniforms, Transform,
    animation::{AnimationRuntime, Easing},
};
use std::f32::consts::PI;
use std::sync::LazyLock;
mod desk;
const WHITE: &str = "#fcfaf5";
const SUN: &str = "#ffc376";
const HAZE: &str = "#b4b3b8";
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
        svgr!(<circle cx={cx+r*a.cos()} cy={cy+r*a.sin()} r={radius} fill="#ffe295" opacity={(1.-u)*0.67}/>)
    }).collect::<Vec<_>>();
    svgr!(<g>
      <circle cx={cx} cy={cy} r={r} fill="none" stroke="#ffe5c2" stroke-width="1.5" stroke-opacity=".36"/>
      {dots}
      <circle cx={cx+turn.cos()*r} cy={cy+turn.sin()*r} r="9" fill="#ffffff"/>
    </g>)
}
fn nova(x: f32, y: f32, size: f32, spin: f32) -> Svgr<'static> {
    svgr!(<g transform={pose(x,y,size,spin)}>
        <path fill="#ffd49c" d="M0,-40 Q2,-2 30,0 Q2,2 0,40 Q-2,2 -30,0 Q-2,-2 0,-40Z"/>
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
    sky: Shader,
    flower: Shader,
}
impl LaunchFilmVideo {
    pub fn new(_: &LaunchFilmMedia) -> Self {
        Self {
            sky: Shader::sksl(include_str!("sky.sksl")),
            flower: Shader::sksl(include_str!("flower.sksl")),
        }
    }
    fn hook(&self, t: f32) -> Svgr<'static> {
        let out = ease((t - 3.43) / 0.71);
        let theta = -2.1 + t * 1.51;
        let p = 1. - out;
        svgr!(<g>
        <g opacity={1.-ease((t-3.35)/0.44)} transform={pose(147.-107.*out,0.,1.,0.)}>
          {line(t+0.45,0.,418.,118.,"Can you draw",WHITE)}
          {line(t+0.18,0.,550.,118.,"a flower",WHITE)}
          {line(t-0.22,0.,681.,104.,"with one circle?",SUN)}
        </g>
        <g opacity={p}>{orbit(1380.,505.,370.,theta,48)}{sparks(t,1380.,505.,380.,16)}</g>
        {mascot(0,t,1370.+(34.-19.*out)*(t*2.1).sin()-665.*out,496.+(40.-19.*out)*(t*2.62).cos()+308.*out,867.-578.*out,-6.*(2.2*t).sin()+22.*out)}
        </g>)
    }
    fn loop_scene(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        let expand = ease((t - 9.36) / 0.79);
        let dive = ease((t - 11.42) / 0.66);
        let x = mix(1360., 960., expand);
        let y = mix(545., 422., expand);
        let progress = 1. + 23. * ease((t - 5.15) / 3.92);
        let layer = self.flower.draw(
            frame,
            ShaderUniforms::new()
                .float("clock", t)
                .float("circles", progress)
                .float("burst", ease((t - 8.54) / 0.53) + 6. * dive),
        );
        let dial = unit((t - 3.83) * 2.0);
        let a = show(t, 3.79, 9.78);
        let c = (progress.round() as u32).max(1);
        let b = 1. - ease((t - 9.07) / 0.65);
        let actor = (t >= 4.14 && b > 0.).then(|| {
            mascot(
                0,
                t,
                705. + 15. * (t * 2.1).sin() + 52. * (1. - b),
                804. + 21. * (t * 2.62).cos() - 140. * (1. - b),
                289.,
                24. * ease((4.52 - t) * 2.) + 6. * (t * 2.).cos(),
            )
        });
        let entry = ease((t - 3.42) / 0.71);
        let tick = 0.4 + 0.6 * (t * 9.).cos().abs();
        svgr!(<g>
          <g opacity={a} transform={pose(145.+140.*(entry-1.)-165.*expand,270.,1.,0.)}>
              {word(0.,0.,92.,"Turn the pen.",WHITE)}
              {line(t-4.13,0.,102.,92.,"Repeat 24 times.",SUN)}
              <g transform={Transform::translate(0.,244.)}>
                {mono(0.,0.,54.,"for i in range(24):",WHITE)}
                <g opacity={ease((t-4.18)*3.)}>{mono(78.,83.,54.,"circle(100)",WHITE)}</g>
                <g opacity={ease((t-4.44)*3.)}>{mono(78.,166.,54.,"left(15)",SUN)}
                   <rect x="352" y="121" width="5" height="56" fill="#ffc376" opacity={tick}/>
                </g>
              </g>
              <g opacity={ease(t-4.8)}>
                {mono(0.,562.,34.,&format!("{:02} / 24",c),HAZE)}
                <rect y="589" width="360" height="4" rx="2" fill="#34343c"/>
                <rect y="589" width={progress*15.} height="4" rx="2" fill="#ffbe76"/>
              </g>
          </g>
          <g transform={pose(x,y,0.9+0.1*dial-0.13*expand+4.3*dive,expand*15.+dive*70.)} opacity={dial}>
            <image href={layer.href()} x="-500" y="-500" width="1000" height="1000"/>
            <g opacity={ease((t-6.2)/1.75)}>{sparks(t,0.,0.,392.,41)}</g>
          </g>
          <g opacity={show(t,9.58,11.82)}>
             {middle(960.,940.-(expand-1.)*85.,114.,"Your first Python loop.",WHITE)}
          </g>
          <g opacity={b}>{actor}</g>
        </g>)
    }
}
impl Video for LaunchFilmVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(38.)
    }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([fframes::AudioTrack::new(
            "Orbit.wav",
            fframes::AudioTimestamp::Second(0.)..fframes::AudioTimestamp::Eof,
        )
        .gain_db(1.)])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let horizon = 860. + 320. * ease((t - 2.9) / 1.9) - 360. * ease((t - 32.8) / 2.2)
            + 28. * (t * 0.83).cos();
        let sweep = [3.5, 11.5, 17.5, 23.5, 29.5, 33.5]
            .iter()
            .map(|start| 1.5 * ease((t - start) / 1.))
            .sum();
        let sky = self.sky.draw(
            &frame,
            ShaderUniforms::new()
                .float("horizon", horizon)
                .float("sweep", sweep)
                .float("bloom", show(t, -1., 11.93))
                .float("flare", 0.),
        );
        let part = if t < 3.51 {
            self.hook(t)
        } else if t < 4.14 {
            svgr!(<g>{self.loop_scene(t,&frame)}{self.hook(t)}</g>)
        } else if t < 12. {
            self.loop_scene(t, &frame)
        } else {
            desk::stage(t, ctx)
        };
        let flash = 1. - ease((t - 12.).abs().min((t - 34.).abs()) / 0.43);
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">
        <image href={sky.href()} x="0" y="0" width="1920" height="1080"/>
        {part}
        <rect width="1920" height="1080" fill="#fff3ce" opacity={flash}/>
        </svg>)
    }
}
