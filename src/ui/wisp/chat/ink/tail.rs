//! A formatted reply stays in the reader. Between layouts the pen sheet
//! can also carry a few more letters of its final, undecorated word.
use super::{Bounds, InkPainter, Instant, Pixels, Point, Rc, TextLayout, Window, point, px};

pub(super) struct Tail {
    source: String,
    layout: TextLayout,
    system: std::rc::Weak<gpui::WindowTextSystem>,
    run: gpui::TextRun,
    origin: Point<Pixels>,
    limit: Pixels,
    word: usize,
    line: Option<gpui::ShapedLine>,
    pub(super) updated: Option<Instant>,
}

fn word_start(text: &str) -> Option<usize> {
    let start = text.rfind(' ')? + 1;
    let word = &text[start..];
    (!word.is_empty() && word.len() <= 48 && word.bytes().all(|c| c.is_ascii_alphabetic()))
        .then_some(start)
}

impl Tail {
    pub(super) fn new(source: String, layout: TextLayout, len: usize, w: &Window) -> Option<Self> {
        let word = word_start(&source)?;
        let prefix = source.len() - word;
        let lines = layout.line_layouts();
        let [line] = lines.as_slice() else {
            return None;
        };
        if line.len() != len || len < prefix {
            return None;
        }
        let run = w.text_style().to_run(0);
        if line.unwrapped_layout.runs.last()?.font_id != w.text_system().resolve_font(&run.font) {
            return None;
        }
        let mut origin = layout.position_for_index(len - prefix)?;
        if origin.y != layout.position_for_index(len)?.y {
            return None;
        }
        let height = layout.line_height();
        let limit = layout.bounds().origin.x + line.wrap_width?;
        let mask = w.content_mask().bounds;
        if origin.y < mask.origin.y || origin.y + height > mask.bottom_right().y {
            return None;
        }
        origin.y += (height - line.ascent() - line.descent()) / 2. + line.ascent();
        Some(Self {
            source,
            layout,
            system: Rc::downgrade(w.text_system()),
            run,
            origin,
            limit: limit.min(mask.bottom_right().x),
            word,
            line: None,
            updated: None,
        })
    }

    pub(super) fn extend(&mut self, reply: &str, region: Bounds<Pixels>) -> Option<Point<Pixels>> {
        let extra = reply.strip_prefix(&self.source)?;
        if extra.is_empty()
            || extra.len() > 12
            || !extra.bytes().all(|b| b.is_ascii_alphabetic() || b == b' ')
        {
            return None;
        }
        // Markdown ignores trailing space. Do not advance the pen past it.
        let text = reply[self.word..].trim_end();
        let lines = self.layout.line_layouts();
        let raw = &lines.first()?.unwrapped_layout;
        let prefix = self.source.len() - self.word;
        let start = raw.len - prefix;
        let x = raw.x_for_index(start);
        self.run.len = text.len();
        let shaped = self.system.upgrade()?.shape_line(
            text.to_owned().into(),
            raw.font_size,
            std::slice::from_ref(&self.run),
            None,
        );
        let [run] = shaped.runs.as_slice() else {
            return None;
        };
        let old = raw.runs.last()?;
        if run.font_id != old.font_id
            || run.glyphs.len() != text.len()
            || self.origin.x + shaped.width + px(2.) >= self.limit
        {
            return None;
        }
        // Kerning or a ligature across the seam must go back to GPUI.
        let mut prior = old.glyphs.iter().filter(|g| g.index >= start);
        for (i, glyph) in run.glyphs.iter().enumerate() {
            if glyph.index != i || glyph.is_emoji {
                return None;
            }
            if i < prefix {
                let before = prior.next()?;
                if before.index != start + i
                    || before.id != glyph.id
                    || before.position - point(x, px(0.)) != glyph.position
                {
                    return None;
                }
            }
        }
        let mut tip = self.layout.position_for_index(raw.len)?;
        tip.x = self.origin.x + shaped.width + px(6.);
        tip.y += self.layout.line_height() * 0.55;
        let margin = point(px(18.), px(10.));
        if !region.contains(&(tip + margin))
            || !region.contains(&(tip - margin))
            || self.origin.y + raw.descent > region.bottom_right().y
            || self.origin.y - raw.ascent < region.origin.y
            || self.origin.x + shaped.x_for_index(prefix) < region.origin.x + px(2.)
        {
            return None;
        }
        #[cfg(feature = "visual-tests")]
        crate::ui::smoke::INK_EXTENSIONS.set(crate::ui::smoke::INK_EXTENSIONS.get() + 1);
        self.line = Some(shaped);
        self.updated = Some(Instant::now());
        Some(tip)
    }

    pub(super) fn paint(&self, offset: Point<Pixels>, w: &mut impl InkPainter) {
        if let Some(line) = &self.line {
            let run = &line.runs[0];
            for glyph in run.glyphs.iter().skip(self.source.len() - self.word) {
                w.glyph(
                    self.origin + glyph.position - offset,
                    run.font_id,
                    glyph.id,
                    line.font_size,
                    Some(self.run.color),
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn only_ordinary_final_words_can_extend() {
    assert_eq!(word_start("**Bold** and"), Some(9));
    for s in ["**Bold**", "a \n", "a é", "a `code`", "a b.", "a "] {
        assert_eq!(word_start(s), None);
    }
}
