//! Retain the two lights and their physical-pixel film together. The workspace
//! and its preview have separate view handles.
use super::*;
use objc2::{rc::Retained, runtime::AnyObject};
use std::ffi::c_void;

unsafe extern "C" {
    fn hp_light_view(base: u32) -> *mut AnyObject;
    fn hp_light_add(view: *mut c_void, bgra: *const u8, side: usize, waves: *const Wave) -> bool;
    fn hp_light_film(view: *mut c_void, bgra: *const u8, side: usize) -> bool;
    fn hp_light_timing(view: *const AnyObject, phase: f64, rate: f64, power: f32);
}

#[derive(PartialEq, Eq)]
struct PaletteKey {
    base: u32,
    tint: u32,
    film: bool,
}

struct Layer {
    view: NativeView,
    owner: Retained<AnyObject>,
    playback: Option<(Option<Speed>, Intensity)>,
}

impl Layer {
    fn attach(key: &PaletteKey, w: &mut Window, cx: &mut App) -> Option<Self> {
        // SAFETY: this runs on AppKit's main thread. Creation transfers a +1
        // reference to a fresh, unattached NSView. GPUI also retains it on success.
        let owner = unsafe { Retained::from_raw(hp_light_view(key.base)) }?;
        let ptr = std::ptr::NonNull::from(&*owner).cast();
        let (fields, film) = sprites(key.tint, key.base);
        for (field, waves) in fields.iter().zip(&FIELDS) {
            let bytes = field.as_bytes(0)?;
            let side = effect::AMBIENT_FIELD as usize;
            if bytes.len() != side * side * 4 {
                return None;
            }
            // SAFETY: the native code copies the pixels and all five waves
            // before returning. Only the view outlives this call.
            if !unsafe { hp_light_add(ptr.as_ptr(), bytes.as_ptr(), side, waves.as_ptr()) } {
                return None;
            }
        }
        if key.film {
            let bytes = film.as_bytes(0)?;
            let side = effect::FILM_TILE as usize;
            // SAFETY: the native image copies the checked BGRA slice synchronously.
            if bytes.len() != side * side * 4
                || !unsafe { hp_light_film(ptr.as_ptr(), bytes.as_ptr(), side) }
            {
                return None;
            }
        }
        // SAFETY: owner is still live and has no superview.
        let view = unsafe { NativeView::new(ptr, w, cx) }.ok()?;
        view.set_background(rgb(key.base), cx);
        Some(Self {
            view,
            owner,
            playback: None,
        })
    }

    fn play(&mut self, phase: f64, speed: Option<Speed>, intensity: Intensity) {
        let playback = (speed, intensity);
        if self.playback != Some(playback) {
            // SAFETY: owner is the retained view above. Only its private sublayers change.
            unsafe {
                hp_light_timing(
                    &*self.owner,
                    phase,
                    speed.map_or(0., Speed::rate),
                    intensity.power(),
                );
            }
            self.playback = Some(playback);
        }
    }
}

#[derive(Default)]
pub(super) struct Backdrop {
    key: Option<PaletteKey>,
    layer: Option<Layer>,
}

impl Backdrop {
    pub(super) fn running(&self) -> bool {
        self.layer
            .as_ref()
            .and_then(|l| l.playback)
            .is_some_and(|(speed, _)| speed.is_some())
    }

    pub(super) fn pause(&mut self, phase: f64) {
        if let Some(layer) = &mut self.layer
            && let Some((_, power)) = layer.playback
        {
            layer.play(phase, None, power);
        }
    }

    pub(super) fn show(
        &mut self,
        enabled: bool,
        moving: bool,
        phase: f64,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<NativeView> {
        // GPUI-only snapshots do not include AppKit subviews.
        #[cfg(feature = "visual-tests")]
        {
            static ENABLED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
                std::env::var("HALL_PASS_NATIVE_LIGHT").map_or_else(
                    |_| !std::env::var("HALL_PASS_SMOKE").is_ok_and(|mode| mode != "energy"),
                    |value| value == "1",
                )
            });
            if !*ENABLED {
                return None;
            }
        }
        if !enabled {
            *self = Self::default();
            return None;
        }
        let c = colors();
        let g = look().glow();
        let key = PaletteKey {
            base: c.bg,
            tint: c.glow_tint,
            film: look().texture,
        };
        if self.key.as_ref() != Some(&key) {
            // A still theme needs no compositor allocation. Cache attach
            // failures too, so the fallback never retries on every frame.
            if !moving {
                *self = Self::default();
                return None;
            }
            self.layer = Layer::attach(&key, w, cx);
            self.key = Some(key);
        }
        let layer = self.layer.as_mut()?;
        layer.play(phase, moving.then_some(g.speed), g.intensity);
        Some(layer.view.clone())
    }
}
