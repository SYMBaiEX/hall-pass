//! Window-space lighting. Only the placement and opacity of cached sprites move.
//! The foreground stays in its own GPUI view and receives all input.
use super::*;
use appearance::Scheme;
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Intensity {
    #[default]
    Low,
    Medium,
    High,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Speed {
    #[default]
    Slow,
    Steady,
    Brisk,
}
impl Speed {
    fn rate(self) -> f64 {
        match self {
            Self::Slow => 1.,
            Self::Steady => 1.6,
            Self::Brisk => 2.4,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Glow {
    pub enabled: bool,
    pub color: Option<u32>,
    pub intensity: Intensity,
    pub animate: bool,
    pub speed: Speed,
}
impl Glow {
    pub fn recommended(scheme: Scheme) -> Self {
        Self {
            enabled: scheme == Scheme::Default,
            color: None,
            intensity: Intensity::Low,
            animate: true,
            speed: Speed::Slow,
        }
    }
    pub fn tint(self, scheme: Scheme) -> u32 {
        self.color.unwrap_or_else(|| match scheme {
            Scheme::Default => GLOW_TINTS[0].1,
            _ => scheme.seed(),
        })
    }
}

// Serialize only overrides, by stable theme key. The fixed array keeps the
// appearance snapshot cheap to copy and independent of the order in Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<Scheme,Glow>", into = "BTreeMap<Scheme,Glow>")]
pub struct Backgrounds([Option<Glow>; Scheme::ALL.len()]);
impl Backgrounds {
    pub fn get(self, s: Scheme) -> Glow {
        self.0[s as usize].unwrap_or_else(|| Glow::recommended(s))
    }
    pub fn set(&mut self, s: Scheme, g: Glow) {
        self.0[s as usize] = (g != Glow::recommended(s)).then_some(g);
    }
    pub fn valid(self) -> bool {
        self.0
            .iter()
            .flatten()
            .all(|g| g.color.is_none_or(|v| v <= RGB_MAX))
    }
}
impl From<BTreeMap<Scheme, Glow>> for Backgrounds {
    fn from(map: BTreeMap<Scheme, Glow>) -> Self {
        let mut result = Self::default();
        for (key, value) in map {
            result.set(key, value);
        }
        result
    }
}
impl From<Backgrounds> for BTreeMap<Scheme, Glow> {
    fn from(b: Backgrounds) -> Self {
        Scheme::ALL
            .into_iter()
            .filter_map(|s| b.0[s as usize].map(|g| (s, g)))
            .collect()
    }
}

#[cfg(target_os = "macos")]
thread_local! { static SYSTEM_REDUCED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[cfg(target_os = "macos")]
pub(super) fn system_reduced() -> bool {
    SYSTEM_REDUCED.get()
}

#[cfg(target_os = "macos")]
pub fn sync_motion(cx: &mut App, preference: bool) {
    use objc2_app_kit::NSWorkspace;
    let reduced = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
    if SYSTEM_REDUCED.replace(reduced) != reduced {
        cx.refresh_windows();
    }
    cx.set_reduce_motion(reduced || preference);
}

#[derive(Default)]
struct Clock {
    phase: f64,
    last: Option<Instant>,
}
impl Clock {
    fn advance(&mut self, now: Instant, active: bool, speed: Speed) -> f32 {
        if active {
            if let Some(last) = self.last.replace(now) {
                // Discard long gaps such as sleep or a suspended window.
                self.phase += now.duration_since(last).as_secs_f64().min(0.25) * speed.rate();
            }
        } else {
            self.last = None;
        }
        self.phase as f32
    }
}

// Keep settings controls out of the display loop. Only the live lighting
// preview needs the clock phase, so that tab bypasses the cache.
struct SettingsLayer(Entity<Hall>);
impl Render for SettingsLayer {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Viewport::update(workspace_size(w));
        reset_ids();
        self.0.update(cx, |hall, cx| hall.settings_panel(0., cx))
    }
}

pub struct Stage {
    settings: Entity<SettingsLayer>,
    companion: Entity<wisp::Companion>,
    hall: Entity<Hall>,
    clock: Clock,
    refresh_on_show: bool,
    #[cfg(target_os = "ios")]
    status_style: Option<gpui_platform_ios::StatusBarContentStyle>,
}
impl Stage {
    pub fn new(hall: Entity<Hall>, w: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(w, |_, _, cx| cx.notify())
            .detach();
        // A hidden window receives no frames. Keep a pending refresh across
        // occlusion so the cached workspace is rebuilt as soon as it is visible.
        cx.subscribe_in(&hall, w, |stage, _, _: &cloud::ProfileSynced, w, _| {
            stage.refresh_on_show = !w.is_visible();
            #[cfg(feature = "visual-tests")]
            {
                smoke::SYNC_REFRESH.set(smoke::SYNC_REFRESH.get() + 1);
                smoke::DEFERRED_REFRESH.set(stage.refresh_on_show);
            }
            if !stage.refresh_on_show {
                w.refresh();
            }
        })
        .detach();
        cx.observe_window_visibility(w, |stage, visibility, w, cx| {
            if visibility.is_visible() && std::mem::take(&mut stage.refresh_on_show) {
                w.refresh();
            }
            cx.notify();
        })
        .detach();
        Self {
            settings: cx.new(|cx| {
                cx.observe(&hall, |_, _, cx| cx.notify()).detach();
                SettingsLayer(hall.clone())
            }),
            companion: cx.new(|cx| wisp::Companion::new(hall.clone(), w, cx)),
            hall,
            clock: Clock::default(),
            refresh_on_show: false,
            #[cfg(target_os = "ios")]
            status_style: None,
        }
    }

    #[cfg(target_os = "ios")]
    fn ios_frame(&mut self, content: Div, w: &Window, cx: &Context<Self>) -> Div {
        use gpui_platform_ios::{StatusBarContentStyle, ios::set_status_bar_style};

        let style = if look().scheme.light() {
            StatusBarContentStyle::Dark
        } else {
            StatusBarContentStyle::Light
        };
        if self.status_style.replace(style) != Some(style) {
            set_status_bar_style(style);
        }

        let visible = w.fully_visible_bounds();
        let hall = self.hall.read(cx);
        let back = if hall.settings.open {
            Some(Act::Settings(appearance::Change::Toggle))
        } else if hall.finder.open {
            Some(Act::Finder)
        } else if hall.player.open {
            Some(Act::Music(music::Control::Panel))
        } else if hall.sidebar.drawer {
            Some(Act::ToggleSidebar)
        } else if !hall.cloud_needs_overlay() && !hall.trail.is_empty() {
            Some(Act::Back)
        } else {
            None
        };
        // The edge gesture starts outside the safe area on landscape phones.
        div()
            .relative()
            .size_full()
            .bg(rgb(colors().bg))
            .when_some(back, |v, action| {
                v.on_back_gesture(cx.listener(move |stage, event: &BackGestureEvent, w, cx| {
                    if event.phase == BackGesturePhase::Committed {
                        stage
                            .hall
                            .update(cx, |hall, cx| hall.act(action.clone(), w, cx));
                    }
                }))
            })
            .child(
                content
                    .absolute()
                    .left(visible.left())
                    .top(visible.top())
                    .w(visible.size.width)
                    .h(visible.size.height)
                    .overflow_hidden()
                    .id("ios-workspace")
                    .role(Role::Main),
            )
    }
}
impl Render for Stage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = look();
        let g = a.glow();
        #[cfg(target_os = "macos")]
        {
            // Apply the profile to Kit too, including changes from undo and profile switches.
            let reduced = self.hall.read(cx).p.reduce_motion || system_reduced();
            cx.set_reduce_motion(reduced);
            material::MOTION.set(!reduced);
        }
        let moving = g.enabled
            && g.animate
            && !self.hall.read(cx).p.reduce_motion
            && !cx.reduce_motion()
            && w.is_visible()
            && w.is_window_active();
        let phase = self.clock.advance(Instant::now(), moving, g.speed);
        if moving {
            #[cfg(feature = "visual-tests")]
            smoke::MOTION.set(smoke::MOTION.get() + 1);
            // Pace the whole animated scene on one platform display link. Hall
            // stays cached unless the workspace itself has been invalidated.
            w.request_animation_frame();
        }
        // Cached display lists omit AccessKit nodes on reused frames in GPUI 0.3.
        let accessible = cfg!(target_os = "ios") && w.is_a11y_active();
        let content = div()
            .relative()
            .size_full()
            .bg(rgb(colors().bg))
            .when(g.enabled, |v| v.child(surface(phase)))
            .when_else(
                accessible,
                |v| v.child(self.hall.clone()),
                |v| {
                    v.child(
                        self.hall
                            .clone()
                            .cached(StyleRefinement::default().size_full()),
                    )
                },
            )
            .child(self.companion.clone())
            // The preview shares the window clock without invalidating the lesson.
            .when(self.hall.read(cx).settings.open, |v| {
                let panel = if self.hall.read(cx).settings.tab == appearance::AMBIENT_TAB {
                    Viewport::update(workspace_size(w));
                    reset_ids();
                    self.hall
                        .update(cx, |hall, cx| hall.settings_panel(phase, cx))
                        .into_any_element()
                } else if accessible {
                    self.settings.clone().into_any_element()
                } else {
                    self.settings
                        .clone()
                        .cached(StyleRefinement::default().size_full())
                        .into_any_element()
                };
                v.child(
                    div()
                        .absolute()
                        .inset_0()
                        .id("appearance-layer")
                        .when(accessible, |v| v.role(Role::Dialog))
                        .child(panel),
                )
            });
        #[cfg(target_os = "ios")]
        let content = self.ios_frame(content, w, cx);
        content
    }
}

// One palette at a time, even when a learner tries many custom colors.
struct Sprites {
    tint: u32,
    base: u32,
    fields: [Arc<RenderImage>; 2],
    film: Arc<RenderImage>,
}
thread_local! {static CACHE:RefCell<Option<Sprites>>=const{RefCell::new(None)};}
fn sprite(side: u32, rgb: u32, mut alpha: impl FnMut(u32, u32) -> u8) -> Arc<RenderImage> {
    let [_, r, g, b] = rgb.to_be_bytes();
    let pixels = image::RgbaImage::from_fn(side, side, |x, y| image::Rgba([b, g, r, alpha(x, y)]));
    Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
}

fn field(tint: u32, offset: f32) -> Arc<RenderImage> {
    let side = effect::AMBIENT_FIELD;
    sprite(side, tint, |x, y| {
        let u = x as f32 * 2. / side as f32 - 1.;
        let v = y as f32 * 2. / side as f32 - 1.;
        // Bend the broad falloff along two different, nonconcentric ridges.
        let x = u + 0.16 * (3.1 * v + offset).sin() + 0.045 * (7.3 * v - 2.1 * u).cos();
        let y = v + 0.23 * (3.7 * u + offset).sin() + 0.065 * (9. * u + 4.8 * v).cos();
        let density = 1. - 0.86 * x * x - 1.38 * y * y
            + 0.055 * (11. * x - 6. * y).sin()
            + 0.025 * (16. * v + 7. * x).cos();
        let fade = ((1. - u * u) * (1. - v * v) * 2.).clamp(0., 1.);
        (255. * density.clamp(0., 1.).powi(2) * fade * fade) as u8
    })
}

fn film(base: u32) -> Arc<RenderImage> {
    let mut seed = 1234567_u32;
    sprite(effect::FILM_TILE, base, |_, _| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let density = (seed >> 24) as f32 / 255.;
        (density * density * 221.) as u8
    })
}

pub fn release_stale(c: &Palette, w: &mut Window) {
    CACHE.with_borrow_mut(|cache| {
        if let Some(s) = cache {
            if s.tint != c.glow_tint {
                for texture in &s.fields {
                    let _ = w.drop_image(texture.clone());
                }
            }
            if s.base != c.bg {
                let _ = w.drop_image(s.film.clone());
            }
        }
    });
}

fn sprites(tint: u32, base: u32) -> ([Arc<RenderImage>; 2], Arc<RenderImage>) {
    CACHE.with_borrow_mut(|cache| {
        let s = cache.get_or_insert_with(|| Sprites {
            tint,
            base,
            fields: [field(tint, 0.), field(tint, 2.6)],
            film: film(base),
        });
        if s.tint != tint {
            s.tint = tint;
            s.fields = [field(tint, 0.), field(tint, 2.6)];
        }
        if s.base != base {
            s.base = base;
            s.film = film(base);
        }
        (s.fields.clone(), s.film.clone())
    })
}

struct Light {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    alpha: f32,
}
fn lights(t: f32) -> [Light; 2] {
    [
        Light {
            x: 0.68 + 0.215 * (t * 0.094).sin(),
            y: 0.08 + 0.19 * (t * 0.077).sin(),
            width: 1.24 + 0.13 * (t * 0.115).sin(),
            height: 1.18 + 0.18 * (t * 0.071).cos(),
            alpha: 0.86 + 0.14 * (t * 0.156 + 0.4).sin(),
        },
        Light {
            x: 0.22 + 0.235 * (t * 0.066 + 2.9).sin(),
            y: 0.83 + 0.15 * (t * 0.108 + 1.2).cos(),
            width: 1.31 + 0.17 * (t * 0.087).cos(),
            height: 1.26 + 0.21 * (t * 0.055).sin(),
            alpha: 0.81 + 0.19 * (t * 0.124 + 1.8).sin(),
        },
    ]
}

// Limit the source color itself. Blending any number of translucent
// layers stays between this endpoint and the canvas. Compute on theme changes.
pub fn resolved_tint(a: appearance::Appearance, c: &Palette) -> u32 {
    let tint = a.glow().tint(a.scheme);
    (1..=34)
        .rev()
        .map(|weight| mix(c.bg, tint, weight))
        .find(|&bg| {
            [c.ink, c.soft, c.accent, c.green, c.red, c.flame, c.lilac]
                .into_iter()
                .all(|ink| contrast(ink, bg) >= 4.55)
        })
        .unwrap_or(c.bg)
}

pub fn surface(phase: f32) -> Div {
    let a = look();
    let g = a.glow();
    let c = colors();
    let (fields, grain) = sprites(c.glow_tint, c.bg);
    let power = match g.intensity {
        Intensity::Low => 0.43,
        Intensity::Medium => 0.70,
        Intensity::High => 1.,
    };
    let mut layer = div().absolute().inset_0().size_full().overflow_hidden();
    for (light, texture) in lights(phase).into_iter().zip(fields) {
        layer = layer.child(
            div()
                .absolute()
                .inset_0()
                .size_full()
                .opacity(power * light.alpha)
                .child(
                    canvas(
                        |_, _, _| (),
                        move |area, (), w, _| {
                            let size = size(
                                area.size.width * light.width,
                                area.size.height * light.height,
                            );
                            let center = area.origin
                                + point(area.size.width * light.x, area.size.height * light.y);
                            let bounds = Bounds::new(
                                center - point(size.width / 2., size.height / 2.),
                                size,
                            );
                            let _ = w.paint_image(
                                bounds,
                                bounds,
                                Corners::default(),
                                texture,
                                0,
                                false,
                            );
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                ),
        );
    }
    // Stationary, physical-pixel grain attenuates the moving light. No noise
    // is sampled on the CPU during animation, and dark pixels stay dark.
    if a.texture {
        layer = layer.child(
            canvas(
                |_, _, _| (),
                move |area, (), w, _| {
                    let tile = px(effect::FILM_TILE as f32 / w.scale_factor());
                    let columns = (area.size.width / tile).ceil() as usize;
                    let rows = (area.size.height / tile).ceil() as usize;
                    for y in 0..rows {
                        for x in 0..columns {
                            let bounds = Bounds::new(
                                area.origin + point(tile * x as f32, tile * y as f32),
                                size(tile, tile),
                            );
                            let _ = w.paint_image(
                                bounds,
                                bounds,
                                Corners::default(),
                                grain.clone(),
                                0,
                                false,
                            );
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    }
    layer
}

#[cfg(test)]
mod tests {
    use super::{
        Clock, Duration, GLOW_TINTS, Glow, Instant, Intensity, Palette, RGB_MAX, Scheme, Speed,
        contrast, mix,
    };
    use crate::ui::appearance::Appearance;
    #[test]
    fn slow_clock_freezes_and_resumes_without_catching_up() {
        let mut clock = Clock::default();
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!(clock.advance(t, true, Speed::Slow), 0.);
        assert_eq!(clock.advance(at(100), true, Speed::Slow), 0.1);
        assert_eq!(clock.advance(at(200), false, Speed::Brisk), 0.1);
        assert_eq!(clock.advance(at(9000), true, Speed::Brisk), 0.1);
        assert_eq!(clock.advance(at(9100), true, Speed::Brisk), 0.34);
    }

    #[test]
    fn default_light_is_neutral_and_alternatives_are_opt_in() {
        let a = Appearance::default();
        assert!(a.glow().enabled && a.glow().animate);
        assert_eq!(a.glow().intensity, Intensity::Low);
        assert_eq!(a.glow().speed, Speed::Slow);
        let c = Palette::new(a);
        for col in [a.glow().tint(a.scheme), c.bg, c.glow_tint] {
            let [_, r, g, b] = col.to_be_bytes();
            assert_eq!((r, g), (g, b));
        }
        for scheme in Scheme::ALL.into_iter().skip(1) {
            assert!(!a.backgrounds.get(scheme).enabled)
        }
    }

    #[test]
    fn glow_contrast_covers_all_themes_and_extremes() {
        for scheme in Scheme::ALL {
            let a = Appearance {
                scheme,
                ..Appearance::default()
            };
            for tint in GLOW_TINTS
                .map(|t| t.1)
                .into_iter()
                .chain([0, RGB_MAX, scheme.seed()])
            {
                let c = Palette::new(a.with_glow(Glow {
                    color: Some(tint),
                    enabled: true,
                    ..a.glow()
                }));
                for ink in [c.ink, c.soft, c.accent, c.green, c.red, c.flame, c.lilac] {
                    for step in 0..=100 {
                        assert!(
                            contrast(ink, mix(c.bg, c.glow_tint, step)) >= 4.5,
                            "{scheme:?} {ink:06X} {tint:06X} {step}"
                        );
                    }
                }
            }
        }
    }
}
