//! The transcript is still laid out, scrolled and announced by GPUI. Between
//! layouts only the transparent patch containing the moving ink needs drawing.
use super::*;
use chat::{InkPainter, Writing};
use std::{borrow::Cow, collections::HashMap};

#[derive(Default)]
pub(super) struct Sheet {
    layer: Option<Layer>,
    writing: Option<Writing>,
    glyphs: Glyphs,
    settled: bool,
    failed: bool,
}

impl Sheet {
    pub(super) fn hide(&mut self) {
        self.writing = None;
        if let Some(layer) = &mut self.layer {
            layer.hide();
        }
    }

    pub(super) fn layout(&mut self, writing: &Writing, w: &Window, cx: &App) -> bool {
        if self.failed {
            return false;
        }
        let previous = self
            .layer
            .as_ref()
            .and_then(|layer| layer.frame)
            .filter(|(_, scale, height)| {
                *scale == w.scale_factor() && *height == w.viewport_size().height
            })
            .map(|(bounds, _, _)| bounds);
        let Some(region) = writing.region(w, previous) else {
            self.hide();
            return true;
        };
        if self.layer.is_none() {
            self.layer = Layer::new();
        }
        let Some(layer) = self.layer.as_mut() else {
            self.failed = true;
            return false;
        };
        // A line wrap changes the sheet's height. Present its first drawable
        // with the geometry change so Core Animation never scales old text
        // into new bounds. Steady frames stay fully asynchronous.
        let moved = layer.frame != Some((region, w.scale_factor(), w.viewport_size().height));
        if moved {
            layer.renderer.set_presents_with_transaction(true);
        }
        if !layer.place(w, region, true) {
            self.failed = true;
            return false;
        }
        self.writing = Some(writing.clone());
        self.settled = false;
        self.draw(cx)
    }

    pub(super) fn draw(&mut self, cx: &App) -> bool {
        let (Some(writing), Some(layer)) = (&self.writing, &mut self.layer) else {
            return true;
        };
        let Some((region, scale, _)) = layer.frame else {
            return false;
        };
        // Draw the final stationary pose once. During a provider pause the
        // drawable stays in place. New onsets or a layout wake it immediately.
        let settled = writing.settled();
        if self.settled && settled {
            return true;
        }
        self.settled = settled;
        let atlas = layer.renderer.sprite_atlas();
        if atlas.take_glyphs_invalidated() || self.glyphs.len() >= 4096 {
            self.glyphs.clear();
        }
        layer.scene.clear();
        let mut painter = Painter {
            local: LocalScene {
                scene: &mut layer.scene,
                scale,
                mask: ContentMask {
                    bounds: Bounds::new(Point::default(), region.size),
                },
            },
            origin: region.origin.scale(scale),
            fonts: cx.global::<InkFonts>().0.as_ref(),
            atlas: atlas.as_ref(),
            glyphs: &mut self.glyphs,
            failed: false,
        };
        writing.paint(region.origin, &mut painter);
        if painter.failed {
            self.failed = true;
            return false;
        }
        layer.scene.finish();
        self.failed = !layer.renderer.try_draw(&layer.scene);
        if layer.renderer.presents_with_transaction() {
            layer.renderer.set_presents_with_transaction(false);
        }
        #[cfg(feature = "visual-tests")]
        if !self.failed {
            smoke::INK_FRAMES.set(smoke::INK_FRAMES.get() + 1);
        }
        !self.failed
    }
}

type Glyphs = HashMap<RenderGlyphParams, Option<(Point<DevicePixels>, AtlasTile)>>;

struct Painter<'a> {
    local: LocalScene<'a>,
    origin: Point<ScaledPixels>,
    fonts: &'a dyn PlatformTextSystem,
    atlas: &'a dyn PlatformAtlas,
    glyphs: &'a mut Glyphs,
    failed: bool,
}
impl SkyPainter for Painter<'_> {
    fn paint_path(&mut self, path: gpui::Path, color: Rgba) {
        self.local.paint_path(path, color);
    }
    fn paint_quad(&mut self, quad: PaintQuad) {
        self.local.paint_quad(quad);
    }
}

// Match Window::paint_glyph/paint_emoji on a transparent Mac drawable.
// Quantize in screen space so clipping the left edge never changes a variant.
fn position(value: f32, variants: u8) -> (ScaledPixels, u8) {
    let unit = f32::from(variants);
    let v = value * unit;
    let snapped = (v.abs() - 0.5).ceil().copysign(v) / unit;
    (
        ScaledPixels(snapped.trunc()),
        (snapped.fract() * unit) as u8,
    )
}

impl Painter<'_> {
    fn resolve(
        &mut self,
        params: RenderGlyphParams,
    ) -> anyhow::Result<Option<(Point<DevicePixels>, AtlasTile)>> {
        if let Some(hit) = self.glyphs.get(&params) {
            return Ok(*hit);
        }
        let bounds = self.fonts.glyph_raster_bounds(&params)?;
        let entry = if bounds.is_zero() {
            None
        } else {
            let tile = self
                .atlas
                .get_or_insert_with(params.clone().into(), &mut || {
                    let (size, data) = self.fonts.rasterize_glyph(&params, bounds)?;
                    Ok(Some((size, Cow::Owned(data))))
                })?
                .ok_or_else(|| anyhow::anyhow!("missing Guide glyph"))?;
            Some((bounds.origin, tile))
        };
        self.glyphs.insert(params, entry);
        Ok(entry)
    }
}

impl InkPainter for Painter<'_> {
    fn glyph(
        &mut self,
        at: Point<Pixels>,
        font_id: FontId,
        glyph_id: GlyphId,
        font_size: Pixels,
        color: Option<Hsla>,
    ) {
        let scale_factor = self.local.scale;
        let scaled = at.scale(scale_factor);
        let (x, sx) = position(
            scaled.x.0,
            if color.is_some() {
                SUBPIXEL_VARIANTS_X
            } else {
                1
            },
        );
        let (y, sy) = position(scaled.y.0, SUBPIXEL_VARIANTS_Y);
        let glyph = self.resolve(RenderGlyphParams {
            font_id,
            glyph_id,
            font_size,
            scale_factor,
            subpixel_variant: point(sx, sy),
            is_emoji: color.is_none(),
            subpixel_rendering: false,
            dilation: color.map_or(0, |c| self.fonts.glyph_dilation_for_color(c)),
        });
        let (offset, tile) = match glyph {
            Ok(Some(hit)) => hit,
            Ok(None) => return,
            Err(_) => {
                self.failed = true;
                return;
            }
        };
        let bounds = Bounds::new(
            point(x, y) - self.origin + offset.map(Into::into),
            tile.bounds.size.map(Into::into),
        );
        let content_mask = self.local.mask.scale(scale_factor);
        if let Some(color) = color {
            self.local.scene.insert_primitive(MonochromeSprite {
                order: 0,
                animation: SpriteAnimationId::NONE,
                bounds,
                content_mask,
                color,
                tile,
                transformation: TransformationMatrix::unit(),
            });
        } else {
            self.local.scene.insert_primitive(PolychromeSprite {
                order: 0,
                pad: 0,
                grayscale: false.into(),
                bounds,
                content_mask,
                tile,
                corner_radii: Default::default(),
                opacity: 1.,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn glyph_variants_round_half_toward_zero_and_carry_to_next_pixel() {
        let pos = |v| {
            let (at, variant) = super::position(v, 4);
            (at.0, variant)
        };
        assert_eq!(pos(30.125), (30., 0));
        assert_eq!(pos(30.13), (30., 1));
        assert_eq!(pos(30.875), (30., 3));
        assert_eq!(pos(30.88), (31., 0));
    }
}
