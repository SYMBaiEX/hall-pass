//! Optical levels shared by the dashboard, browsing lists and workspaces.
//! The edge faces the light. Only objects above the working plane cast a shadow.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Level {
    Frame,
    Hero,
    Panel,
    Tile,
    Selected,
    Well,
    Floating,
}
use Level::*;

pub fn light(top: u32, bottom: u32, angle: f32) -> Background {
    if look().scheme == appearance::Scheme::Midnight || look().style == appearance::Style::Terminal
    {
        return rgb(bottom).into();
    }
    linear_gradient(
        angle,
        linear_color_stop(rgb(top), 0.),
        linear_color_stop(rgb(bottom), 1.),
    )
}
pub fn fill(level: Level) -> Background {
    let c = colors();
    let lift = |amount| mix(c.panel, c.ink, amount);
    let white = look().scheme.light();
    match level {
        Frame => light(mix(c.nav, c.ink, 2), c.nav, 180.),
        Hero => light(
            lift(if white { 4 } else { 11 }),
            mix(c.panel, c.deep, 30),
            135.,
        ),
        Panel => light(lift(4), c.panel, 154.),
        Tile => light(lift(6), lift(2), 173.),
        Selected => light(
            mix(c.panel, c.accent, if white { 10 } else { 16 }),
            mix(c.panel, c.accent, 7),
            155.,
        ),
        Well => light(c.deep, mix(c.deep, c.lift, 34), 177.),
        Floating => light(lift(6), c.panel, 160.),
    }
}
pub fn shade(dy: f32, blur: f32, spread: f32, opacity: u32) -> BoxShadow {
    BoxShadow {
        color: rgba(if look().scheme.light() {
            opacity / 3
        } else {
            opacity
        })
        .into(),
        offset: point(px(0.), px(dy)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }
}

pub fn contact() -> Vec<BoxShadow> {
    vec![shade(1., 1., 0., 106), shade(3., 5., -2., 84)]
}
pub fn surface<T: Styled>(v: T, level: Level) -> T {
    let c = colors();
    let edge = match level {
        Hero | Floating => mix(c.strong_edge, c.ink, 10),
        Selected => c.selected_edge,
        Panel | Tile => mix(c.edge, c.ink, 6),
        _ => c.edge,
    };
    let v = v.bg(fill(level)).border_1().border_color(rgb(edge));
    match level {
        Floating => v.shadow(vec![shade(4., 8., -2., 160), shade(16., 40., -4., 178)]),
        Hero => v.shadow(vec![shade(2., 3., 0., 150), shade(10., 23., -6., 142)]),
        Panel | Selected => v.shadow(contact()),
        _ => v,
    }
}

pub fn enamel(v: Div, tone: u32) -> Div {
    let c = colors();
    v.bg(light(mix(c.panel, tone, 19), mix(c.deep, tone, 6), 145.))
        .border_color(rgb(mix(c.edge, tone, 22)))
}

pub fn number(value: impl Into<SharedString>, size: u16, color: u32) -> Div {
    txt(value, size, color)
        .font_family(look().mono())
        .font_weight(FontWeight::MEDIUM)
}

// Sample the OS and learner preferences once when the Mac window begins
// rendering. Child controls (including RenderOnce medal cards) share that frame.
#[cfg(target_os = "macos")]
thread_local! { pub(super) static MOTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

pub fn motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        MOTION.get()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn settle_row(id: impl Into<ElementId>, index: usize, content: Div) -> AnyElement {
    #[cfg(target_os = "macos")]
    {
        mac::motion::settle(id, index, content)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (id, index);
        content.into_any_element()
    }
}

pub fn reveal(id: impl Into<ElementId>, content: Div) -> AnyElement {
    if !motion() {
        return content.into_any_element();
    }
    // Keep the destination space reserved so neighboring controls stay put.
    let animation = Animation::new(Duration::from_millis(effect::REVEAL_MS));
    #[cfg(target_os = "macos")]
    let animation = animation.with_easing(mac::motion::reveal);
    content
        .with_animation(id, animation, |v, t| {
            v.relative().top(px(4. * (1. - t))).opacity(0.56 + t * 0.44)
        })
        .into_any_element()
}

/// Near-critical damping keeps a moving progress indicator inside its track.
pub fn progress(target: f32) -> SpringAnimation<f32> {
    SpringAnimation::new(SpringConfig::new(240., 31., 1.)).to(target)
}
