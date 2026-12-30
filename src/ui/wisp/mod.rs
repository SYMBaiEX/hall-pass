//! Window-local companion. This entity is a sibling of the cached workspace:
//! a physics tick never needs to rebuild the editor, sidebar or lesson.
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod audio;
mod chat;
pub(super) use chat::{AgentControl, Chat, Choice};
mod crew;
pub(super) use crew::{Character, Crew};
mod flight;
mod guide;
#[cfg(target_os = "macos")]
mod metal;
#[cfg(target_os = "macos")]
mod overlay;
#[cfg(target_os = "macos")]
pub(super) struct InkFonts(pub Arc<dyn PlatformTextSystem>);
#[cfg(target_os = "macos")]
impl Global for InkFonts {}

mod render;
mod rig;
mod speech;
mod voice;
use super::*;
use rig::{Rig, V};
use std::{cell::Cell, rc::Rc, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Lesson,
    Sidebar,
    Plan,
    Guide,
    Search,
    Settings,
}
const TOUR: [Stop; 6] = [
    Stop::Lesson,
    Stop::Sidebar,
    Stop::Plan,
    Stop::Guide,
    Stop::Search,
    Stop::Settings,
];
#[derive(Default)]
pub(super) struct Landmarks(Rc<[Cell<Option<Bounds<Pixels>>>; TOUR.len()]>);
impl Landmarks {
    // Cached desktop panels retain their last measured navigation targets.
    #[cfg(target_os = "macos")]
    pub fn clear_lesson(&self) {
        self.0[Stop::Lesson as usize].set(None);
    }
    pub fn clear(&self) {
        for slot in self.0.iter() {
            slot.set(None)
        }
    }
    pub fn mark(&self, id: Stop) -> impl IntoElement + use<> {
        let slots = self.0.clone();
        canvas(
            move |b, w, _| {
                slots[id as usize].set(Some(Bounds::new(b.origin - workspace_origin(w), b.size)))
            },
            |_, _, _, _| (),
        )
        .absolute()
        .inset_0()
        .size_full()
    }
    fn stops(&self, size: V) -> Vec<(Stop, Bounds<Pixels>)> {
        TOUR.into_iter()
            .filter_map(|id| {
                let b = self.0[id as usize].get()?;
                let (x, y) = (f32::from(b.left()), f32::from(b.top()));
                (x >= 0.
                    && y >= 0.
                    && f32::from(b.right()) <= size.0
                    && f32::from(b.bottom()) <= size.1 - 44.
                    && b.size.width > px(16.)
                    && b.size.height > px(16.)
                    && (id != Stop::Lesson || y >= viewport().header()))
                .then_some((id, b))
            })
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Hidden,
    Hello,
    Tour(Stop),
}
#[derive(Clone, Copy)]
enum Command {
    Toggle,
    Rest,
    Close,
    Visit(Stop),
    Find,
    OpenGuide,
}
const GUIDE_WIDTH: f32 = 348.;
const GUIDE_GAP: f32 = 60.;
#[derive(PartialEq)]
struct FrameKey {
    moving: bool,
    side: usize,
    accent: u32,
    pose: rig::Pose,
    crew: Crew,
}
#[derive(Clone)]
enum Portrait {
    Image(Arc<RenderImage>),
    #[cfg(target_os = "macos")]
    Surface(metal::Surface),
}
impl Portrait {
    fn paint(self, w: &mut Window, area: Bounds<Pixels>) {
        match self {
            Self::Image(image) => {
                let _ = w.paint_image(area, area, Corners::default(), image, 0, false);
            }
            #[cfg(target_os = "macos")]
            Self::Surface(surface) => w.paint_surface(area, surface),
        }
    }

    fn release(self, w: &mut Window) {
        match self {
            Self::Image(image) => {
                let _ = w.drop_image(image);
            }
            #[cfg(target_os = "macos")]
            Self::Surface(_) => {}
        }
    }
}
struct Grab {
    start: V,
    offset: V,
    moved: bool,
}
type Wcx<'a> = Context<'a, Companion>;
fn pos(p: Point<Pixels>) -> V {
    V(p.x.into(), p.y.into(), 0.)
}
// GPUI reports input and prepaint bounds in window coordinates. The companion
// and its spotlight are positioned relative to the unobscured workspace.
fn workspace_origin(w: &Window) -> Point<Pixels> {
    if cfg!(target_os = "ios") {
        w.fully_visible_bounds().origin
    } else {
        Point::default()
    }
}
fn local_pos(p: Point<Pixels>, w: &Window) -> V {
    pos(p - workspace_origin(w))
}
const HOME_SIDE: f32 = 152.;
const MINI_SIDE: f32 = 72.;
const MINI_EDGE: f32 = 3.;
const STUDY_CLEARANCE: f32 = layout::STUDY_BAR + 2.;
const NARROW_WIDTH: f32 = 700.;
const MEDIUM_WIDTH: f32 = 960.;
const SHORT_HOME_HEIGHT: f32 = 540.;
const STUDY_BAR_MUSIC_RESERVE: f32 = 188.;
const STUDY_BAR_METRIC_START_RATIO: f32 = 0.52;
const STUDY_BAR_FOCUS_MARGIN: f32 = 6.;
// If the gap between music and metrics is too small, both the footer and
// the guide use the same trailing slot. The guide renders in a separate layer.
const GUIDE_SLOT: f32 = 48.;

pub(super) fn footer_reserve(width: f32) -> f32 {
    let room = width * STUDY_BAR_METRIC_START_RATIO - STUDY_BAR_MUSIC_RESERVE;
    if room < 2. * (mini_reach(1.) + STUDY_BAR_FOCUS_MARGIN) {
        GUIDE_SLOT
    } else {
        0.
    }
}

fn clamp(p: V, size: V, r: f32) -> V {
    V(
        p.0.clamp(r, (size.0 - r).max(r)),
        p.1.clamp(66. + r, (size.1 - STUDY_CLEARANCE - r).max(66. + r)),
        0.,
    )
}
fn compact_study(screen: V) -> bool {
    screen.0 < NARROW_WIDTH || screen.1 <= SHORT_HOME_HEIGHT
}
fn study_lane(screen: V, r: f32) -> (f32, f32) {
    let left = STUDY_BAR_MUSIC_RESERVE + r + STUDY_BAR_FOCUS_MARGIN;
    let right = screen.0 * STUDY_BAR_METRIC_START_RATIO - r - STUDY_BAR_FOCUS_MARGIN;
    let reserve = footer_reserve(screen.0);
    if reserve > 0. {
        let x = screen.0 - reserve * 0.5;
        (x, x)
    } else {
        (left, right.max(left))
    }
}
fn study_park(screen: V, r: f32) -> V {
    let (left, right) = study_lane(screen, r);
    V((left + right) * 0.5, screen.1 - layout::STUDY_BAR * 0.5, 0.)
}
fn clamp_study(p: V, screen: V, r: f32) -> V {
    let (left, right) = study_lane(screen, r);
    V(
        p.0.clamp(left, right),
        screen.1 - layout::STUDY_BAR * 0.5,
        0.,
    )
}
fn clamp_companion(p: V, screen: V, r: f32, parked: bool) -> V {
    if parked {
        clamp_study(p, screen, r)
    } else {
        clamp(p, screen, r)
    }
}
// Scale the canvas independently of the texture. The cloth and face already
// fold in the rig, so the outer frame should ease out of its dock too.
#[cfg(target_os = "macos")]
#[derive(Default)]
struct Framing {
    expanded: f32,
    speed: f32,
}

#[cfg(target_os = "macos")]
impl Framing {
    const FULL: f32 = 174.;

    fn advance(&mut self, side: f32, dt: f32, snap: bool) -> f32 {
        let range = Self::FULL - MINI_SIDE;
        let target = (side - MINI_SIDE) / range;
        (self.expanded, self.speed) = if snap {
            (target, 0.)
        } else {
            mac::motion::panel(self.expanded, self.speed, target, dt)
        };
        MINI_SIDE + range * self.expanded
    }
}

fn hit_width(side: f32, orb: f32) -> f32 {
    (0.62 - 0.31 * orb) * side
}
fn hit_height(side: f32, orb: f32) -> f32 {
    hit_width(side, orb) * (1.13 - 0.13 * orb)
}
fn stage_pixels(side: f32, scale: f32) -> usize {
    let pixels = (side * scale * 1.08).ceil() as usize;
    pixels.clamp(192, 1_152).next_multiple_of(64)
}

fn mini_reach(orb: f32) -> f32 {
    hit_height(MINI_SIDE, orb) * 0.5 + MINI_EDGE
}
fn reach(mini: bool, orb: f32) -> f32 {
    if mini { mini_reach(orb) } else { 58. }
}
fn mini_home(screen: V, page: &Page) -> V {
    let r = mini_reach(1.);
    if compact_study(screen) {
        return study_park(screen, r);
    }
    let x = screen.0 - r;
    if matches!(page, Page::Home) && compact_home(screen) {
        return V(x, screen.1 * 0.52, 0.);
    }
    V(x, screen.1 - STUDY_CLEARANCE - r, 0.)
}
fn compact_home(screen: V) -> bool {
    // In short desktop windows the full portrait covers the Medals link.
    // Use the side gutter to leave both the card and footer controls clear.
    screen.0 < MEDIUM_WIDTH || screen.1 < layout::COMPACT_HEIGHT
}
pub(super) struct Companion {
    hall: Entity<Hall>,
    chat_view: Entity<chat::MiniChat>,
    focus: FocusHandle,
    body: Rig,
    flight: flight::Flight,
    renderer: render::Renderer,
    #[cfg(target_os = "macos")]
    framing: Framing,
    #[cfg(target_os = "macos")]
    overlay: overlay::Overlay,
    center: V,
    velocity: V,
    home: Option<V>,
    grab: Option<Grab>,
    #[cfg(target_os = "ios")]
    touch_position: Option<V>,
    last: Option<Instant>,
    panel: Panel,
    small: bool,
    page: Page,
    texture: Option<(FrameKey, Portrait)>,
}
impl Companion {
    pub fn new(hall: Entity<Hall>, w: &mut Window, cx: &mut Wcx) -> Self {
        cx.observe(&hall, |_, _, cx| cx.notify()).detach();
        #[cfg(target_os = "macos")]
        cx.observe(&hall.read(cx).chat.pulse.clone(), |s, _, cx| {
            // The next paint will supply a newly shaped line. Do not submit
            // the previous line again just before it on the same display tick.
            s.overlay.ink_pending = true;
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(w, |s, w, cx| {
            if !w.is_window_active() {
                s.hall.read(cx).chat.silence();
                s.grab = None;
                s.last = None;
            }
            cx.notify()
        })
        .detach();
        cx.observe_window_visibility(w, |s, w, _, cx| {
            if !w.is_visible() {
                s.hall.read(cx).chat.silence();
            }
            cx.notify()
        })
        .detach();
        Self {
            chat_view: cx.new(|cx| chat::MiniChat::new(hall.clone(), cx)),
            hall,
            focus: cx.focus_handle(),
            body: Rig::default(),
            flight: flight::Flight::default(),
            renderer: render::Renderer::default(),
            #[cfg(target_os = "macos")]
            framing: Framing::default(),
            #[cfg(target_os = "macos")]
            overlay: overlay::Overlay::default(),
            center: V::default(),
            velocity: V::default(),
            home: None,
            grab: None,
            #[cfg(target_os = "ios")]
            touch_position: None,
            last: None,
            panel: Panel::Hidden,
            small: false,
            page: Page::Home,
            texture: None,
        }
    }
    fn panel_width(&self, screen: V) -> f32 {
        if self.panel == Panel::Hello {
            (screen.0 - 132.).clamp(GUIDE_WIDTH, 402.)
        } else {
            GUIDE_WIDTH
        }
    }
    fn command(&mut self, cmd: Command, w: &mut Window, cx: &mut Wcx) {
        if matches!(cmd, Command::Visit(_))
            || matches!(cmd, Command::Toggle) && self.panel == Panel::Hidden
        {
            w.focus(&self.focus, cx);
        } else if self.focus.contains_focused(w, cx) {
            w.focus(&self.hall.read(cx).focus.clone(), cx);
        }
        self.panel = match cmd {
            Command::Toggle if self.panel == Panel::Hidden => {
                self.small = false;
                self.hall.read(cx).chat.show_latest();
                // On touch devices the user may just want a suggestion. Focusing
                // a field before its first paint also starts a UIKit resize.
                if !cfg!(target_os = "ios") {
                    w.focus(&self.hall.read(cx).chat.input_focus(cx), cx);
                }
                Panel::Hello
            }
            Command::Visit(stop) => {
                self.hall.read(cx).chat.queue_tour(stop.copy().1);
                Panel::Tour(stop)
            }
            Command::Rest => {
                self.small = true;
                Panel::Hidden
            }
            Command::OpenGuide => {
                self.hall
                    .update(cx, |h, cx| h.act(Act::Go(Page::Guide), w, cx));
                Panel::Hidden
            }
            Command::Find => {
                self.hall.update(cx, |h, cx| h.act(Act::Finder, w, cx));
                Panel::Hidden
            }
            _ => Panel::Hidden,
        };
        if self.panel == Panel::Hidden && !matches!(cmd, Command::OpenGuide) {
            self.hall.read(cx).chat.silence();
        }
        cx.notify()
    }
    fn release(&mut self, p: V, w: &mut Window, cx: &mut Wcx) {
        if let Some(g) = self.grab.take() {
            if g.moved || (p - g.start).len() > 4. {
                let mut home = p + g.offset;
                let size = workspace_size(w);
                let screen = V(size.width.into(), size.height.into(), 0.);
                if compact_study(screen) {
                    home = clamp_study(home, screen, mini_reach(1.));
                }
                self.home = Some(home);
                self.velocity = self.velocity.cap(460.);
                cx.notify()
            } else {
                self.command(Command::Toggle, w, cx)
            }
        }
    }
    // GPUI synthesizes mouse clicks for taps, but a finger drag must be
    // claimed before it becomes a scroll. Only claim the companion itself.
    #[cfg(target_os = "ios")]
    fn touch_handle(cx: &Wcx) -> impl IntoElement + use<> {
        let entity = cx.weak_entity();
        canvas(
            |bounds, w, _| w.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, w, _| {
                w.on_mouse_event(move |e: &TouchDragEvent, phase, w, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    if e.phase == TouchPhase::Started {
                        if w.default_prevented() || !hitbox.is_hovered(w) {
                            return;
                        }
                        w.prevent_default();
                    }
                    let _ = entity.update(cx, |s, cx| {
                        let p = local_pos(e.position, w);
                        if e.phase == TouchPhase::Started {
                            s.grab = Some(Grab {
                                start: p,
                                offset: s.center - p,
                                moved: false,
                            });
                            s.touch_position = Some(p);
                        }
                        let Some(grab) = &mut s.grab else { return };
                        if s.touch_position.is_none() {
                            return;
                        }
                        match e.phase {
                            TouchPhase::Started | TouchPhase::Moved => {
                                if (p - grab.start).len() > 8. {
                                    grab.moved = true;
                                    s.panel = Panel::Hidden;
                                }
                                s.touch_position = Some(p);
                            }
                            TouchPhase::Ended => {
                                let end = if grab.moved { p } else { grab.start };
                                s.touch_position = None;
                                s.release(end, w, cx);
                            }
                            TouchPhase::Cancelled => {
                                s.grab = None;
                                s.touch_position = None;
                            }
                        }
                        cx.stop_propagation();
                        cx.notify();
                    });
                });
            },
        )
        .size_full()
    }
    fn stage_resolution(&self, side: f32, scale: f32) -> usize {
        // Keep the fallback's pixel budget. Once Metal is active, cover the
        // Retina backing area even on the forward part of a glide. Bucket by
        // layout width, never by the animated depth, to reuse the attachments.
        if cfg!(target_os = "macos") && self.renderer.accelerated() {
            return stage_pixels(side, scale);
        }
        (side * scale).clamp(200., 576.) as usize
    }

    fn image(&mut self, w: &mut Window, side: usize, crew: Crew) -> Portrait {
        let mut key = FrameKey {
            moving: self.renderer.stream,
            side,
            accent: colors().accent,
            pose: self.body.pose(),
            crew,
        };
        if let Some((k, image)) = &self.texture
            && *k == key
        {
            return image.clone();
        }
        #[cfg(feature = "visual-tests")]
        let start = Instant::now();
        self.renderer.stream &= self.texture.as_ref().is_some_and(|(old, _)| {
            old.moving && old.crew == key.crew && old.accent == key.accent && old.side == side
        });
        self.renderer.crew = key.crew;
        let texture = match self.renderer.frame(&self.body, side, key.accent, true) {
            render::Frame::Pixels(raw, width) => {
                key.side = width;
                let pixels = image::RgbaImage::from_raw(width as u32, width as u32, raw)
                    .expect("BGRA surface");
                Portrait::Image(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
            }
            #[cfg(target_os = "macos")]
            render::Frame::Surface(frame) => Portrait::Surface(frame),
        };
        if let Some((_, old)) = self.texture.replace((key, texture.clone())) {
            old.release(w);
        }
        #[cfg(feature = "visual-tests")]
        {
            if self.renderer.accelerated() {
                smoke::METAL_FRAMES.set(smoke::METAL_FRAMES.get() + 1);
            }
            smoke::WISP_FRAMES.set(smoke::WISP_FRAMES.get() + 1);
            smoke::WISP_COST.set(smoke::WISP_COST.get() + start.elapsed());
        }
        texture
    }

    fn update_pose(
        &mut self,
        dest: V,
        screen: V,
        target: Option<Bounds<Pixels>>,
        mini: bool,
        w: &mut Window,
        cx: &mut Wcx,
    ) -> (V, bool, f32, bool) {
        // A display callback may have just drawn this pose before GPUI
        // processed an unrelated invalidation. Reuse its exact sample.
        #[cfg(target_os = "macos")]
        if !mini
            && self.panel == Panel::Hidden
            && self.grab.is_none()
            && self.page == Page::Home
            && self.overlay.same_home(dest, screen)
            && w.is_window_active()
            && w.is_visible()
            && !self.hall.read(cx).p.reduce_motion
            && !cx.reduce_motion()
        {
            let bob = (self.body.pose().phase * 2.3).sin() * 3.;
            return (self.center + V(0., bob, 0.), false, 0., true);
        }
        let now = Instant::now();
        let dt = self
            .last
            .replace(now)
            .map_or(0., |last| (now - last).as_secs_f32().min(0.067));
        let reduced = self.hall.read(cx).p.reduce_motion || cx.reduce_motion();
        let awake = w.is_visible() && w.is_window_active() && !reduced;
        if !awake || self.center.0 == 0. {
            self.center = dest;
            self.velocity = V::default();
        } else if self.grab.is_some() {
            self.velocity = self
                .velocity
                .mix((dest - self.center) * (1. / dt.max(0.005)), 0.48);
            self.center = dest
        } else {
            let steps = (dt * 120.).ceil().max(1.);
            for _ in 0..steps as usize {
                let k = if target.is_some() { 10. } else { 13. };
                let accel = (dest - self.center) * (k * k) - self.velocity * (1.75 * k);
                self.velocity = self.velocity + accel * (dt / steps);
                self.center = self.center + self.velocity * (dt / steps)
            }
        }
        let parked = mini && compact_study(screen);
        let clearance = if parked {
            mini_reach(1.)
        } else if cfg!(target_os = "macos") && !compact_study(screen) && awake {
            // The parked orb sits much closer to the window edge. Moving the
            // clamp to the full-size inset on click would teleport it by 44 pt.
            let orb = self.body.pose().orb;
            mini_reach(1.) + (58. - mini_reach(1.)) * (1. - orb)
        } else {
            reach(mini, self.body.pose().orb)
        };
        self.center = clamp_companion(self.center, screen, clearance, parked);
        // Small adjustments to make room for the guide should keep Wisp unfolded.
        let distance = (dest - self.center).len();
        let flying = self.grab.is_none()
            && distance > 22.
            && (target.is_some() || distance > 115. || self.body.pose().orb > 0.35);
        let gaze = target.map_or_else(|| local_pos(w.mouse_position(), w), |b| pos(b.center()));
        let resting = mini
            && self.body.pose().orb > 0.997
            && !flying
            && self.velocity.len() < 4.
            && self.grab.is_none();
        if reduced || resting || !awake {
            let chat = &self.hall.read(cx).chat;
            if awake && resting && self.panel == Panel::Hello {
                chat.articulation(false);
            } else {
                chat.silence();
            }
            if reduced && self.body.pose().phase != 0. {
                self.body = Rig::default();
            }
            let face = if self.panel == Panel::Hello
                && dest.0 + GUIDE_GAP + GUIDE_WIDTH + space::SM > screen.0
            {
                -0.45
            } else {
                0.45
            };
            let still = target.map_or(V(face, -0.55, 0.), |_| {
                ((gaze - self.center) * 0.01).cap(1.)
            });
            self.body.pause(mini, still);
        } else {
            let chat = &self.hall.read(cx).chat;
            self.body.articulation = match self.panel {
                Panel::Hello if self.grab.is_none() => chat.articulation(false),
                Panel::Tour(_) if self.grab.is_none() => {
                    if !flying && self.body.pose().orb < 0.15 {
                        chat.voice_frame("")
                    } else {
                        V::default()
                    }
                }
                _ => {
                    chat.silence();
                    V::default()
                }
            };
            self.body.cue = if self.panel == Panel::Hello && self.grab.is_none() {
                chat.cue()
            } else {
                (rig::Emotion::Idle, 0.)
            };
            self.body.simulate_cape = look().crew.selected == Character::Wisp;
            self.body.advance(
                dt,
                self.velocity,
                (gaze - self.center) * 0.007,
                self.grab.is_some(),
                mini || flying,
            );
        }
        let bob = if awake && !resting && self.grab.is_none() {
            (self.body.pose().phase * 2.3).sin() * 3.
        } else {
            0.
        };
        let center = self.center + V(0., bob, 0.);
        (center, flying, dt, awake && !resting)
    }
}
impl Render for Companion {
    fn render(&mut self, w: &mut Window, cx: &mut Wcx) -> impl IntoElement {
        let root = div().absolute().inset_0().size_full().id("workspace-guide");
        let hall = self.hall.read(cx);
        if (!hall.settings.a.wisp && hall.page != Page::Guide)
            || hall.finder.open
            || hall.settings.open
            || hall.player.open
            || hall.sidebar.drawer
        {
            hall.chat.silence();
            self.grab = None;
            self.panel = Panel::Hidden;
            self.last = None;
            if let Some((_, old)) = self.texture.take() {
                old.release(w);
            }
            #[cfg(target_os = "macos")]
            self.overlay.stop();
            return root;
        }
        if self.page != hall.page {
            if matches!(self.panel, Panel::Tour(_)) {
                hall.chat.silence();
            }
            if self.page == Page::Guide || hall.page == Page::Guide {
                self.body.cue = (rig::Emotion::Idle, 0.);
                self.flight = flight::Flight::default();
                self.last = None;
                self.center = V::default();
                self.velocity = V::default();
            }
            self.page = hall.page.clone();
            self.panel = Panel::Hidden;
            self.grab = None;
        }

        // A cached or throttled ambient background is not an animation clock
        // for the pen. Drive just the companion layer while letters are landing.
        if ((!cfg!(target_os = "macos") && self.page == Page::Guide) || self.panel == Panel::Hello)
            && hall.chat.writing()
            && w.is_window_active()
            && w.is_visible()
            && !hall.p.reduce_motion
            && !cx.reduce_motion()
        {
            w.request_animation_frame();
        }
        if self.page == Page::Guide {
            let reduced = hall.p.reduce_motion || cx.reduce_motion();
            let ink = hall
                .chat
                .ink_layer(reduced, Some(self.flight.offset), cx.weak_entity());
            return root.child(self.stage_portrait(w, cx)).child(ink);
        }
        let size = workspace_size(w);
        let screen = V(size.width.into(), size.height.into(), 0.);
        let stops = if self.panel == Panel::Hidden {
            Vec::new()
        } else {
            hall.landmarks.stops(screen)
        };
        let target = if let Panel::Tour(stop) = self.panel {
            stops.iter().find(|(id, _)| *id == stop).map(|(_, b)| *b)
        } else {
            None
        };
        if matches!(self.panel, Panel::Tour(_)) && target.is_none() {
            hall.chat.silence();
            self.panel = Panel::Hello
        }
        let rests_by_default = match &self.page {
            Page::Home => self.small || compact_home(screen),
            _ => true,
        };
        let compact = compact_study(screen);
        #[cfg(target_os = "ios")]
        if (compact || self.grab.is_none()) && self.touch_position.take().is_some() {
            self.grab = None;
        }
        let touch_chat = cfg!(target_os = "ios") && self.panel == Panel::Hello;
        let docked = touch_chat && compact;
        let mini = docked
            || (self.panel == Panel::Hidden
                && rests_by_default
                && (!self.grab.as_ref().is_some_and(|g| g.moved) || compact));
        let mouse = local_pos(w.mouse_position(), w);
        #[cfg(target_os = "ios")]
        let mouse = self.touch_position.unwrap_or(mouse);
        let home = self.home.unwrap_or(if mini {
            mini_home(screen, &self.page)
        } else {
            V(screen.0 - 73., screen.1 - 119., 0.)
        });
        let mut dest = if let Some(b) = target {
            let mut v = pos(b.center());
            if v.1 < 66. {
                v.1 = 139.;
            } else if v.0 < screen.0 * 0.5 {
                v.0 = f32::from(b.right()) + 66.
            } else {
                v.0 = f32::from(b.left()) - 66.
            }
            v
        } else {
            home
        };
        if let Some(ref g) = self.grab {
            dest = mouse + g.offset;
        } else if docked {
            dest = study_park(screen, mini_reach(1.));
        } else if self.panel != Panel::Hidden {
            if self.panel == Panel::Hello {
                dest.1 = dest
                    .1
                    .min(screen.1 - if hall.p.large { 219. } else { 177. });
            }
            // On narrow windows slide to the nearer margin, keeping the guide
            // and its dismiss control clear of both the helmet and the spotlight.
            let room = self.panel_width(screen) + GUIDE_GAP + space::SM;
            if dest.0.max(screen.0 - dest.0) < room {
                dest.0 = if dest.0 < screen.0 * 0.5 {
                    screen.0 - room
                } else {
                    room
                };
                if let Some(b) = target
                    && b.top() >= px(66.)
                {
                    dest.1 = if dest.1 < screen.1 * 0.5 {
                        f32::from(b.bottom()) + 108.
                    } else {
                        f32::from(b.top()) - 155.
                    };
                }
            }
        }
        if cfg!(target_os = "macos") && mini && self.last.is_none() {
            // Start in the dock instead of folding from an unpainted full pose.
            self.body.pause(true, V(0.45, -0.55, 0.));
        }
        let parked = mini && compact;
        let clearance = if parked {
            mini_reach(1.)
        } else {
            reach(mini, self.body.pose().orb)
        };
        dest = clamp_companion(dest, screen, clearance, parked);
        let immediate = self.last.is_none()
            || !w.is_visible()
            || !w.is_window_active()
            || hall.p.reduce_motion
            || cx.reduce_motion();
        if mini
            && (docked || self.home.is_none())
            && self.grab.is_none()
            && (!cfg!(target_os = "macos") || compact || immediate)
        {
            self.center = dest;
            self.velocity = V::default();
        }
        let (center, flying, _dt, animating) = self.update_pose(dest, screen, target, mini, w, cx);
        let side = if mini {
            MINI_SIDE
        } else if screen.0 < NARROW_WIDTH {
            124.
        } else if self.panel != Panel::Hidden {
            174.
        } else {
            HOME_SIDE
        };
        #[cfg(target_os = "macos")]
        let (side, resolution) = {
            let frame = self.framing.advance(side, _dt, immediate);
            if mini && !immediate && (frame > MINI_SIDE + 0.1 || (self.center - dest).len() > 0.1) {
                w.request_animation_frame();
            }
            // Keep a stable render target throughout an interrupted expansion.
            let texture_side = if mini && frame < MINI_SIDE + 0.5 {
                MINI_SIDE
            } else {
                Framing::FULL
            };
            (
                frame,
                (texture_side * w.scale_factor()).ceil().clamp(144., 384.) as usize,
            )
        };
        #[cfg(not(target_os = "macos"))]
        let resolution = (side * w.scale_factor()).clamp(140., 300.) as usize;
        self.renderer.stream = !self.hall.read(cx).p.reduce_motion
            && !cx.reduce_motion()
            && w.is_window_active()
            && w.is_visible()
            && self.body.pose().orb < 0.99;
        let texture = self.image(w, resolution, look().crew);
        #[cfg(target_os = "macos")]
        let separate = animating
            && !mini
            && !flying
            && self.present_home(
                overlay::Home {
                    dest,
                    screen,
                    side,
                    resolution,
                },
                center,
                &texture,
                w,
                cx,
            );
        #[cfg(not(target_os = "macos"))]
        let separate = false;
        #[cfg(target_os = "macos")]
        if !separate {
            self.overlay.stop();
        }
        let glow = look().glow();
        if animating && !separate && (cfg!(target_os = "macos") || !glow.enabled || !glow.animate) {
            w.request_animation_frame();
        }
        let name = self.hall.read(cx).chat.name(look().crew.selected);
        let pose = self.body.pose();
        let hit = hit_width(side, pose.orb);
        let hit_h = hit_height(side, pose.orb);
        #[cfg(target_os = "ios")]
        let (hit, hit_h) = (hit.max(44.), hit_h.max(44.));
        #[cfg(feature = "visual-tests")]
        smoke::companion::remember(
            look().crew.selected.name(),
            point(px(center.0), px(center.1)),
        );
        let mut layer = root.when(
            cfg!(target_os = "ios") && self.panel != Panel::Hidden,
            |v| {
                v.on_back_gesture(cx.listener(|s, e: &BackGestureEvent, w, cx| {
                    if e.phase == BackGesturePhase::Committed {
                        s.command(Command::Close, w, cx);
                    }
                }))
            },
        );
        if touch_chat {
            layer = layer.child(
                div()
                    .absolute()
                    .inset_0()
                    .bottom(px(layout::STUDY_BAR))
                    .bg(rgba(colors().workspace_overlay))
                    .opacity(0.62)
                    .occlude(),
            );
        }
        if let Some(b) = target {
            // Keep the active control at full contrast and soften everything
            // around it with the current theme's workspace overlay.
            let shade = |x: Pixels, y: Pixels, width: Pixels, height: Pixels| {
                div()
                    .absolute()
                    .left(x)
                    .top(y)
                    .w(width)
                    .h(height)
                    .bg(rgba(colors().workspace_overlay))
                    .opacity(0.72)
            };
            layer = layer
                .child(shade(px(0.), px(0.), size.width, b.top()))
                .child(shade(
                    px(0.),
                    b.bottom(),
                    size.width,
                    size.height - b.bottom(),
                ))
                .child(shade(px(0.), b.top(), b.left(), b.size.height))
                .child(shade(
                    b.right(),
                    b.top(),
                    size.width - b.right(),
                    b.size.height,
                ));
        }
        if flying && pose.orb > 0.35 {
            let direction = self.velocity.unit();
            let normal = V(-direction.1, direction.0, 0.);
            let reach = (self.velocity.len() * 0.046).min(88.);
            for k in 1..=5 {
                let t = k as f32 / 5.;
                let p = center - direction * (16. + t * reach)
                    + normal * ((pose.phase * 14. - t * 7.).sin() * t * 10.);
                layer = layer.child(
                    icon("sparkle", 16 - k * 2, colors().accent)
                        .absolute()
                        .left(px(p.0 - 6.))
                        .top(px(p.1 - 6.))
                        .opacity((1. - t * 0.7) * pose.orb),
                );
            }
        }
        if let Some(b) = target {
            layer = layer.child(
                div()
                    .absolute()
                    .left(b.left() - px(3.))
                    .top(b.top() - px(3.))
                    .w(b.size.width + px(6.))
                    .h(b.size.height + px(6.))
                    .rounded(px(if self.panel == Panel::Tour(Stop::Lesson) && pills() {
                        f32::from(b.size.height) / 2. + 3.
                    } else {
                        look().corner(radius::CONTROL)
                    }))
                    .border_2()
                    .border_color(rgb(colors().accent))
                    .bg(rgba((colors().accent << 8) | 0x18)),
            );
        }
        let entity = cx.weak_entity();
        let is_dragging = self.grab.is_some();
        #[cfg(target_os = "macos")]
        let beat = if mini && !is_dragging && !immediate && !flying && look().modern() {
            self.hall
                .read(cx)
                .celebration
                .as_ref()
                .and_then(|reward| reward.companion_beat())
        } else {
            None
        };
        let canvas = canvas(
            |_, _, _| (),
            move |area, _, w, _| {
                // Lift the illustration only. The parked guide keeps its
                // keyboard focus, mouse target and place beside the footer.
                #[cfg(target_os = "macos")]
                let area = if let Some(t) = beat {
                    w.request_animation_frame();
                    let mut lifted = area;
                    let hop = (t * std::f32::consts::PI * 1.6).min(std::f32::consts::PI);
                    lifted.origin.y -= px(5. * hop.sin().powi(2));
                    let inward = if area.center().x > w.viewport_size().width * 0.5 {
                        -1.
                    } else {
                        1.
                    };
                    let tint = mix(colors().ink, look().crew.color(), 48);
                    for (i, (x, y)) in [(18., -6.), (11., -17.), (-3., -21.)]
                        .into_iter()
                        .enumerate()
                    {
                        let phase = (t - i as f32 * 0.12) / 0.76;
                        if (0. ..1.).contains(&phase) {
                            let shine = (phase * std::f32::consts::PI).sin();
                            let at = area.center() + point(px(inward * x), px(y - 8. * phase));
                            chat::glint(w, at, 5. * shine, tint, shine);
                        }
                    }
                    lifted
                } else {
                    area
                };
                if !separate {
                    texture.paint(w, area);
                }
                let handle = entity.clone();
                w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        let _ = handle.update(cx, |s, cx| {
                            if s.grab.is_some() {
                                s.release(local_pos(e.position, w), w, cx);
                                cx.stop_propagation();
                            }
                        });
                    }
                });
                if is_dragging {
                    w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                        if phase == DispatchPhase::Capture {
                            let _ = entity.update(cx, |s, cx| {
                                if e.pressed_button != Some(MouseButton::Left) {
                                    s.release(local_pos(e.position, w), w, cx)
                                } else if let Some(g) = &mut s.grab {
                                    if (local_pos(e.position, w) - g.start).len() > 4. {
                                        g.moved = true;
                                        s.panel = Panel::Hidden;
                                    }
                                    cx.notify();
                                    cx.stop_propagation();
                                }
                            });
                        }
                    });
                }
            },
        )
        .absolute()
        .left(px(center.0 - side / 2.))
        .top(px(center.1 - side / 2.))
        .size(px(side));
        let control = div().id("wisp");
        #[cfg(target_os = "ios")]
        let control = control.when(!compact, |v| v.child(Self::touch_handle(cx)));
        layer = layer.child(canvas).child(
            control
                .absolute()
                .left(px(center.0 - hit / 2.))
                .top(px(center.1 - hit / 2. - side * 0.049 * (1. - pose.orb)))
                .w(px(hit))
                .h(px(hit_h))
                .occlude()
                .tab_index(0)
                .role(Role::Button)
                .aria_label(format!("{name}, your Hall Pass guide"))
                .cursor(if is_dragging {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, e: &MouseDownEvent, w, cx| {
                        let start = local_pos(e.position, w);
                        #[cfg(target_os = "ios")]
                        {
                            s.touch_position = None;
                        }
                        s.grab = Some(Grab {
                            start,
                            offset: s.center - start,
                            moved: false,
                        });
                        w.prevent_default();
                        cx.stop_propagation();
                        cx.notify()
                    }),
                )
                .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                    if matches!(e.keystroke.key.as_str(), "space" | "enter") {
                        if !e.is_held {
                            s.command(Command::Toggle, w, cx);
                        }
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                })),
        );
        // UIKit derives its keyboard state from the text handler painted in
        // this frame. Removing that handler during a flight dismisses the
        // keyboard, moves the target again and starts another flight.
        let show_card = !flying || (cfg!(target_os = "ios") && self.panel == Panel::Hello);
        if self.panel != Panel::Hidden && show_card {
            layer = layer.child(
                self.card(&stops, screen, dest, cx)
                    .id("wisp-popover")
                    .track_focus(&self.focus)
                    .tab_group()
                    .capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                        if e.keystroke.key == "escape" && s.panel != Panel::Hidden {
                            s.command(Command::Close, w, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .role(if touch_chat {
                        Role::Dialog
                    } else {
                        Role::Group
                    })
                    .aria_label(format!("{name} workspace guide"))
                    .on_mouse_down_out(cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                        let d = local_pos(e.position, w) - center;
                        if d.0.abs() > hit * 0.5 || d.1.abs() > hit * 0.64 {
                            s.command(Command::Close, w, cx);
                        }
                    })),
            )
        }
        if self.panel == Panel::Hello && show_card {
            let hall = self.hall.read(cx);
            layer = layer.child(hall.chat.ink_layer(
                hall.p.reduce_motion || cx.reduce_motion(),
                None,
                cx.weak_entity(),
            ));
        }
        layer
    }
}

// Static portraits share the model and dye of the moving guide. Generate once per
// palette, even when the settings layer is being resized or scrolled.
pub(super) fn portrait(crew: Crew, accent: u32) -> Arc<RenderImage> {
    const N: usize = 192;
    // Reuse one synchronous pipeline for the picker, independent of the
    // moving guide's in-flight frame. No extra display link or timer.
    thread_local! {
        static PORTRAITS: std::cell::RefCell<render::Renderer> = Default::default();
    }
    let mut body = Rig::default();
    body.pause(false, V(0.42, -0.24, 0.));
    let raw = PORTRAITS.with_borrow_mut(|renderer| {
        renderer.crew = crew;
        renderer.draw(&body, N, accent)
    });
    Arc::new(RenderImage::new(vec![image::Frame::new(
        image::RgbaImage::from_raw(N as u32, N as u32, raw).unwrap(),
    )]))
}

#[cfg(test)]
mod footer_tests {
    use super::{
        STUDY_BAR_FOCUS_MARGIN, STUDY_BAR_MUSIC_RESERVE, V, footer_reserve, mini_reach, study_lane,
    };

    #[test]
    fn guide_texture_tracks_backing_scale_without_resizing_on_every_pixel() {
        assert_eq!(super::stage_pixels(48., 2.), 192);
        assert_eq!(super::stage_pixels(412., 2.), 896);
        assert_eq!(super::stage_pixels(413., 2.), 896);
        assert_eq!(super::stage_pixels(565., 2.), 1152);
        assert_eq!(super::stage_pixels(565., 3.), 1152);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn opening_and_reversing_the_dock_keeps_its_size_continuous() {
        use super::{Framing, MINI_SIDE};
        let mut frame = Framing::default();
        let first = frame.advance(Framing::FULL, 1. / 120., false);
        assert!((MINI_SIDE..MINI_SIDE + 12.).contains(&first));
        let mid = frame.advance(Framing::FULL, 0.04, false);
        assert!((first..Framing::FULL).contains(&mid));
        assert!((frame.advance(MINI_SIDE, 0., false) - mid).abs() < 0.01);
        for _ in 0..60 {
            frame.advance(MINI_SIDE, 1. / 120., false);
        }
        assert!(frame.expanded < 0.001);
        assert_eq!(frame.advance(Framing::FULL, 0., true), Framing::FULL);
        assert_eq!(frame.speed, 0.);
    }

    #[test]
    fn compact_guide_keeps_clear_of_music_even_after_dragging() {
        let radius = mini_reach(1.);
        for width in 320..700 {
            let w = width as f32;
            let reserve = footer_reserve(w);
            let (left, right) = study_lane(V(w, 812., 0.), radius);
            assert!(left <= right);
            let edge = if reserve > 0. {
                w - reserve
            } else {
                STUDY_BAR_MUSIC_RESERVE
            };
            assert!(left - radius >= edge + STUDY_BAR_FOCUS_MARGIN);
            assert!(right + radius <= w - STUDY_BAR_FOCUS_MARGIN);
        }
        assert!(footer_reserve(375.) > 0.);
        assert_eq!(footer_reserve(480.), 0.);
        assert_eq!(footer_reserve(1320.), 0.);
    }
}
