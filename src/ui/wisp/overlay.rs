//! Keep live portraits on GPUI's display clock without invalidating the whole
//! window. This local GPUI scene contains only the transparent portrait and
//! the Guide's celestial chart. Input and accessibility stay in the main view.
mod ink;
use super::*;
use chat::SkyPainter;
use gpui_platform_apple::metal_renderer::MetalRenderer;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::c_void;

unsafe extern "C" {
    fn hp_portrait_place(
        owner: *mut c_void,
        layer: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        scale: f32,
        ink: bool,
    ) -> bool;
    fn hp_portrait_remove(layer: *mut c_void);
}

#[derive(Clone, Copy)]
pub(super) struct Home {
    pub dest: V,
    pub screen: V,
    pub side: f32,
    pub resolution: usize,
}
#[derive(Clone, Copy)]
enum Playback {
    Home(Home),
    Guide,
}

#[derive(Default)]
pub(super) struct Overlay {
    layer: Option<Layer>,
    ink: ink::Sheet,
    pub(super) ink_pending: bool,
    failed: bool,
    playback: Option<Playback>,
    pending: bool,
}

struct Layer {
    renderer: MetalRenderer,
    frame: Option<(Bounds<Pixels>, f32, Pixels)>,
    scene: Scene,
}
impl Layer {
    fn new() -> Option<Self> {
        Some(Self {
            renderer: MetalRenderer::new(Default::default(), true, false).ok()?,
            frame: None,
            scene: Scene::default(),
        })
    }
    fn hide(&mut self) {
        if self.frame.take().is_some() {
            // SAFETY: the renderer owns this CAMetalLayer. Only the main
            // thread touches the layer, including on window destruction.
            unsafe { hp_portrait_remove(self.renderer.layer_ptr().cast()) };
            self.scene.clear();
        }
    }
    fn place(&mut self, w: &Window, frame: Bounds<Pixels>, ink: bool) -> bool {
        let scale = w.scale_factor();
        if self.frame == Some((frame, scale, w.viewport_size().height)) {
            return true;
        }
        let Ok(handle) = HasWindowHandle::window_handle(w) else {
            return false;
        };
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return false;
        };
        // SAFETY: both the GPUI view and renderer outlive this main-thread
        // call. AppKit retains the child layer, never the borrowed view.
        if !unsafe {
            hp_portrait_place(
                handle.ns_view.as_ptr(),
                self.renderer.layer_ptr().cast(),
                frame.left().into(),
                frame.top().into(),
                frame.size.width.into(),
                frame.size.height.into(),
                scale,
                ink,
            )
        } {
            return false;
        }
        self.renderer.update_drawable_size(
            frame
                .size
                .scale(scale)
                .map(|v| DevicePixels(v.0.round() as i32)),
        );
        self.frame = Some((frame, scale, w.viewport_size().height));
        true
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        self.hide();
    }
}

struct LocalScene<'a> {
    scene: &'a mut Scene,
    scale: f32,
    mask: ContentMask<Pixels>,
}

impl LocalScene<'_> {
    // GPUI snaps the two corners separately, rounding half toward zero.
    fn snapped(&self, bounds: Bounds<Pixels>) -> Bounds<ScaledPixels> {
        let snap = |x: Pixels| {
            let v = f32::from(x) * self.scale;
            ScaledPixels((v.abs() - 0.5).ceil().copysign(v))
        };
        Bounds::from_corners(bounds.origin.map(snap), bounds.bottom_right().map(snap))
    }
}
impl SkyPainter for LocalScene<'_> {
    fn paint_path(&mut self, path: gpui::Path, color: Rgba) {
        self.scene
            .insert_primitive(PaintedPath::new(path, self.scale, self.mask, color.into()));
    }
    fn paint_quad(&mut self, quad: PaintQuad) {
        self.scene.insert_primitive(Quad {
            order: 0,
            bounds: self.snapped(quad.bounds),
            content_mask: self.mask.scale(self.scale),
            background: quad.background,
            border_color: quad.border_color,
            corner_radii: quad.corner_radii.scale(self.scale),
            border_widths: quad.border_widths.scale(self.scale),
            border_style: quad.border_style,
        });
    }
}

impl Overlay {
    pub(super) fn same_home(&self, dest: V, screen: V) -> bool {
        matches!(self.playback, Some(Playback::Home(h)) if h.dest == dest && h.screen == screen)
    }
    pub(super) fn on_stage(&self) -> bool {
        matches!(self.playback, Some(Playback::Guide))
    }
    pub(super) fn stop(&mut self) {
        self.playback = None;
        self.ink.hide();
        if let Some(layer) = &mut self.layer {
            layer.hide();
        }
    }

    pub(super) fn layout_ink(
        &mut self,
        writing: Option<&chat::Writing>,
        w: &Window,
        cx: &App,
    ) -> bool {
        self.ink_pending = false;
        if self.on_stage()
            && let Some(writing) = writing
            && self.ink.layout(writing, w, cx)
        {
            return true;
        }
        self.ink.hide();
        false
    }

    fn present(
        &mut self,
        w: &Window,
        image: &Portrait,
        region: Bounds<Pixels>,
        area: Bounds<Pixels>,
        sky: Option<(chat::Sky, Point<Pixels>)>,
    ) -> bool {
        let Portrait::Surface(surface) = image else {
            return false;
        };
        if self.failed {
            return false;
        }
        #[cfg(feature = "visual-tests")]
        {
            // GPUI snapshot tests cannot see an independent CAMetalLayer.
            static SEPARATE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
                std::env::var("HALL_PASS_PORTRAIT_LAYER").map_or_else(
                    |_| !std::env::var("HALL_PASS_SMOKE").is_ok_and(|mode| mode != "energy"),
                    |v| v == "1",
                )
            });
            if !*SEPARATE {
                return false;
            }
        }
        let scale = w.scale_factor();
        let visible = region.intersect(&Bounds::new(Point::default(), w.viewport_size()));
        if visible.size.width <= px(0.) || visible.size.height <= px(0.) {
            return false;
        }
        let region = Bounds::from_corners(
            visible.origin.map(|v| (v * scale).floor() / scale),
            visible.bottom_right().map(|v| (v * scale).ceil() / scale),
        );
        if self.layer.is_none() {
            self.layer = Layer::new();
        }
        let Some(layer) = self.layer.as_mut() else {
            self.failed = true;
            return false;
        };
        // on_next_frame precedes GPUI's dirty check. An input event can
        // therefore lay out the window just after the tick already presented.
        if self.playback.is_some()
            && layer.frame == Some((region, scale, w.viewport_size().height))
            && layer
                .scene
                .surfaces
                .first()
                .is_some_and(|s| std::ptr::eq(&*s.image_buffer, &**surface))
        {
            return true;
        }
        if !layer.place(w, region, false) {
            self.failed = true;
            return false;
        }
        layer.scene.clear();
        let mut local = LocalScene {
            scene: &mut layer.scene,
            scale,
            mask: ContentMask {
                bounds: Bounds::new(Point::default(), region.size),
            },
        };
        if let Some((sky, mid)) = sky {
            sky.paint(&mut local, mid - region.origin);
        }
        let bounds = local.snapped(Bounds::new(area.origin - region.origin, area.size));
        local.scene.insert_primitive(PaintSurface {
            order: 0,
            bounds,
            content_mask: local.mask.scale(scale),
            image_buffer: surface.clone(),
        });
        layer.scene.finish();
        self.failed = !layer.renderer.try_draw(&layer.scene);
        !self.failed
    }
}

impl Companion {
    fn schedule(&mut self, playback: Playback, w: &Window, cx: &Wcx) {
        self.overlay.playback = Some(playback);
        if std::mem::replace(&mut self.overlay.pending, true) {
            return;
        }
        let entity = cx.weak_entity();
        w.on_next_frame(move |w, cx| {
            let _ = entity.update(cx, |s, cx| {
                s.overlay.pending = false;
                let Some(mode) = s.overlay.playback.take() else {
                    return;
                };
                if !s.advance_overlay(mode, w, cx) {
                    // A new layout, pause or failed drawable returns ownership
                    // to the window. It paints this pose via the normal path.
                    cx.notify();
                }
            });
        });
    }

    fn advance_overlay(&mut self, mode: Playback, w: &mut Window, cx: &mut Wcx) -> bool {
        let hall = self.hall.read(cx);
        if !w.is_window_active()
            || !w.is_visible()
            || hall.p.reduce_motion
            || cx.reduce_motion()
            || hall.page != self.page
            || (!hall.settings.a.wisp && hall.page != Page::Guide)
            || self.grab.is_some()
            || hall.settings.open
            || hall.finder.open
            || hall.player.open
            || hall.sidebar.drawer
            || self.panel != Panel::Hidden
        {
            return false;
        }
        match mode {
            Playback::Home(home) => {
                let (center, _, _, _) =
                    self.update_pose(home.dest, home.screen, None, false, w, cx);
                self.renderer.stream = true;
                let image = self.image(w, home.resolution, look().crew);
                self.present_home(home, center, &image, w, cx)
            }
            Playback::Guide => {
                let (sky, image, awake) = self.stage_frame(w, cx);
                awake
                    && (self.overlay.ink_pending || self.overlay.ink.draw(cx))
                    && self.present_guide(sky, &image, w, cx)
            }
        }
    }

    pub(super) fn present_home(
        &mut self,
        home: Home,
        center: V,
        image: &Portrait,
        w: &Window,
        cx: &Wcx,
    ) -> bool {
        if self.page != Page::Home
            || self.panel != Panel::Hidden
            || self.grab.is_some()
            || (home.dest - self.center).len() > 0.1
            || self.velocity.len() > 1.
            || (home.side - HOME_SIDE).abs() > 0.01
            || self.framing.speed.abs() > 0.01
            || self.body.pose().orb > 0.001
        {
            return false;
        }
        let side = px(home.side);
        let area = Bounds::new(
            point(px(center.0) - side / 2., px(center.1) - side / 2.),
            size(side, side),
        );
        // Reserve the complete bob so the layer itself stays motionless.
        let mid = point(px(home.dest.0), px(home.dest.1));
        let margin = point(side / 2. + px(2.), side / 2. + px(5.));
        let region = Bounds::from_corners(mid - margin, mid + margin);
        if !self.overlay.present(w, image, region, area, None) {
            return false;
        }
        self.overlay.ink.hide();
        self.schedule(Playback::Home(home), w, cx);
        true
    }

    pub(super) fn present_guide(
        &mut self,
        sky: chat::Sky,
        image: &Portrait,
        w: &Window,
        cx: &Wcx,
    ) -> bool {
        // The opening stroke crosses Wisp, so keep both in the same
        // stacking context until the pen reaches the transcript.
        if self.grab.is_some() || self.hall.read(cx).chat.casting() {
            return false;
        }
        let Some((slot, clip)) = self.stage_slot(cx) else {
            return false;
        };
        let mid = slot.center();
        // The flight envelope includes approach, depth and the outer orbit.
        // Max drift is 0.177, max half-span is 0.54. Keep the margin
        // fixed over flight, with room for the largest particle.
        let radius = px(sky.side * 0.72 + 2.).max(px(sky.side * 0.59 + 16.));
        let margin = point(radius, radius);
        let region = Bounds::from_corners(mid - margin, mid + margin).intersect(&clip.bounds);
        if !self
            .overlay
            .present(w, image, region, sky.area(mid), Some((sky, mid)))
        {
            return false;
        }
        #[cfg(feature = "visual-tests")]
        smoke::companion::remember("Live portrait", sky.area(mid).center());
        self.schedule(Playback::Guide, w, cx);
        true
    }
}
