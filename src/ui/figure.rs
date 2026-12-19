//! Render lesson figures locally. The only JavaScript evaluated is the bundled
//! typesetter. A module supplies TeX as an argument, never as program text.
use super::*;
use resvg::{tiny_skia, usvg};
#[cfg(not(target_family = "wasm"))]
use std::time::Instant;
use std::{cell::RefCell, collections::VecDeque};
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Formula,
    Diagram,
}
#[derive(Clone)]
pub(super) struct Raster {
    image: Arc<RenderImage>,
    width: f32,
    height: f32,
    depth_ratio: f32,
}

impl Raster {
    pub(super) fn aspect_ratio(&self) -> f32 {
        self.width / self.height
    }
}

type Cache = VecDeque<(Kind, String, u32, bool, Option<Raster>)>;
thread_local! {
    static FIGURES: RefCell<Cache> = const {RefCell::new(VecDeque::new())};
}

#[cfg(not(target_family = "wasm"))]
fn formula(tex: &str) -> Option<String> {
    let rt = rquickjs::Runtime::new().ok()?;
    rt.set_memory_limit(64 * 1024 * 1024);
    // Unoptimized QuickJS frames need more stack for MathJax's nested calls.
    let stack_kib = if cfg!(debug_assertions) { 1536 } else { 1024 };
    rt.set_max_stack_size(stack_kib * 1024);
    let start = Instant::now();
    rt.set_interrupt_handler(Some(Box::new(move || {
        start.elapsed() > Duration::from_secs(2)
    })));
    let ctx = rquickjs::Context::full(&rt).ok()?;
    ctx.with(|cx| {
        cx.eval::<(), _>(include_str!("../../Vendor/MathJax/math.js"))
            .ok()?;
        let typeset: rquickjs::Function = cx.globals().get("typeset").ok()?;
        let s: String = typeset.call((tex,)).ok()?;
        (!s.contains("data-mjx-error") && !s.contains("merror")).then_some(s)
    })
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = hpTypesetFormula)]
    fn browser_formula(tex: &str) -> Result<String, JsValue>;
}

#[cfg(target_family = "wasm")]
fn formula(tex: &str) -> Option<String> {
    let svg = browser_formula(tex).ok()?;
    (!svg.contains("data-mjx-error") && !svg.contains("merror")).then_some(svg)
}

fn ex_attribute(svg: &str, name: &str) -> Option<f32> {
    let key = format!("{name}=\"");
    let start = svg.find(&key)? + key.len();
    let rest = &svg[start..];
    let end = rest.find('"')?;
    rest[..end].strip_suffix("ex")?.parse().ok()
}

fn vertical_align_ex(svg: &str) -> Option<f32> {
    let key = "vertical-align:";
    let start = svg.find(key)? + key.len();
    let rest = svg[start..].trim_start();
    let end = rest.find("ex")?;
    rest[..end].parse().ok()
}

fn math_depth_ratio(svg: &str) -> f32 {
    let Some(height) = ex_attribute(svg, "height") else {
        return 0.;
    };
    let Some(align) = vertical_align_ex(svg) else {
        return 0.;
    };
    (-align / height).clamp(-1., 1.)
}

fn raster(kind: Kind, source: &str) -> Option<Raster> {
    if source.is_empty() || source.len() > 2048 || source.lines().count() > 32 {
        return None;
    }
    let svg = match kind {
        Kind::Formula => {
            formula(source)?.replace("currentColor", &format!("#{:06x}", colors().math_ink))
        }
        #[cfg(not(target_family = "wasm"))]
        Kind::Diagram => {
            if !matches!(
                source.split_whitespace().next()?,
                "graph" | "flowchart" | "sequenceDiagram"
            ) || ["%%", "click ", "href", "<img", ";", "&"]
                .iter()
                .any(|s| source.contains(s))
                || source.matches('>').count() > 40
            {
                return None;
            }
            let mut options = mermaid_rs_renderer::RenderOptions::modern();
            options.theme.font_size = layout::DIAGRAM_LABEL;
            options.theme.font_family = if look().modern() {
                ty::SANS
            } else {
                ty::DISPLAY_FONT
            }
            .into();
            std::panic::catch_unwind(|| mermaid_rs_renderer::render_with_options(source, options))
                .ok()?
                .ok()?
        }
        // The pinned Mermaid renderer uses a native monotonic clock in its
        // layout pipeline, which is unavailable in wasm32-unknown-unknown.
        #[cfg(target_family = "wasm")]
        Kind::Diagram => return None,
    };
    let options = usvg::Options {
        font_size: layout::MATH_EM,
        font_family: look().display().into(),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    #[cfg(not(target_family = "wasm"))]
    let mut options = options;
    #[cfg(not(target_family = "wasm"))]
    if kind == Kind::Diagram {
        options.fontdb_mut().load_font_data(if look().modern() {
            include_bytes!("../../Vendor/Geist/Geist-Regular.ttf").to_vec()
        } else {
            include_bytes!("../../Vendor/Alegreya/Alegreya.ttf").to_vec()
        });
    }
    let depth_ratio = if kind == Kind::Formula {
        math_depth_ratio(&svg)
    } else {
        0.
    };
    let tree = usvg::Tree::from_str(&svg, &options).ok()?;
    let size = tree.size();
    let factor = (1400.0 / size.width()).min(750.0 / size.height()).min(2.);
    let width = (size.width() * factor).ceil() as u32;
    let height = (size.height() * factor).ceil() as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(factor, factor),
        &mut pixmap.as_mut(),
    );
    if pixmap.pixels().iter().all(|c| c.alpha() == 0) {
        return None;
    }
    // GPUI consumes straight BGRA. Hand off a ready frame so the first paint
    // never depends on a later asynchronous PNG decode and redraw.
    let mut pixels = Vec::with_capacity(pixmap.data().len());
    for sample in pixmap.pixels() {
        let c = sample.demultiply();
        pixels.extend_from_slice(&[c.blue(), c.green(), c.red(), c.alpha()]);
    }
    let frame = image::Frame::new(image::RgbaImage::from_raw(width, height, pixels)?);
    Some(Raster {
        image: Arc::new(RenderImage::new(vec![frame])),
        width: width as f32 / 2.,
        height: height as f32 / 2.,
        depth_ratio,
    })
}

fn cached(kind: Kind, source: &str) -> Option<Raster> {
    FIGURES.with_borrow_mut(|cache| {
        let ink = colors().math_ink;
        let modern = look().modern();
        if let Some((_, _, _, _, r)) = cache
            .iter()
            .find(|(k, s, i, m, _)| *k == kind && s == source && *i == ink && *m == modern)
        {
            return r.clone();
        }
        let r = raster(kind, source);
        // A failed browser typesetting request can be retried when the bundle
        // becomes available (for example after an offline lesson is reopened).
        if !cfg!(target_family = "wasm") || r.is_some() {
            cache.push_front((kind, source.to_owned(), ink, modern, r.clone()));
        }
        cache.truncate(24);
        r
    })
}

pub(super) fn math_run(source: &str, em: f32, leading: f32) -> Option<AnyElement> {
    let source = format!("{{\\textstyle {}}}", source.trim());
    let r = cached(Kind::Formula, &source)?;
    let scale = (em / layout::MATH_EM).clamp(0.6, 1.1);
    let width = (r.width * scale).min(em * 24.);
    let aspect = r.aspect_ratio();
    let height = width / aspect;
    let text_depth = (em * leading * 0.5 - em * 0.35).max(0.);
    let lift = text_depth - r.depth_ratio * height;
    Some(
        div()
            .flex_none()
            .min_h(px(em * leading))
            .flex()
            .items_end()
            .child(img(r.image).w(px(width)).aspect_ratio(aspect).mb(px(lift)))
            .into_any_element(),
    )
}

pub(super) fn figure(kind: Kind, source: &str, large: bool) -> Div {
    let source = source.trim();
    if source.len() > 2048 {
        return lesson::block(source);
    }
    let Some(r) = cached(kind, source) else {
        return lesson::block(source);
    };
    let scale = if large { 1.2 } else { 1.0 };
    let aspect = r.aspect_ratio();
    let width = (r.width * scale).min(layout::FIGURE_MAX * aspect);
    let padding = look().space(space::SM);
    let card_width = width + 2. * (padding + 1.);
    col()
        .w_full()
        .max_w(px(card_width))
        .min_w_0()
        .self_center()
        .items_center()
        .gap(px(look().space(space::XS)))
        .rounded(px(look().corner(radius::CONTROL)))
        .p(px(padding))
        .border_1()
        .border_color(rgb(colors().edge))
        .bg(rgb(if kind == Kind::Formula {
            colors().code_surface
        } else {
            colors().figure_paper
        }))
        .text_color(rgb(colors().soft))
        .child(
            div()
                .w_full()
                .max_w(px(width))
                .min_w_0()
                .aspect_ratio(aspect)
                .child(
                    img(r.image)
                        .size_full()
                        .min_w_0()
                        .object_fit(ObjectFit::Contain),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::{Kind, formula, math_depth_ratio, raster};
    #[test]
    fn offline_math_and_charts() {
        let f = raster(Kind::Formula, r"\sum_{i=1}^{n} i = \frac{n(n+1)}{2}").expect("math");
        assert!(f.width > 75. && f.height > 16.);
        let [_, r, g, b] = super::colors().math_ink.to_be_bytes();
        assert!(
            f.image
                .as_bytes(0)
                .unwrap()
                .as_chunks::<4>()
                .0
                .contains(&[b, g, r, 255])
        );
        assert!(
            raster(
                Kind::Diagram,
                "flowchart LR\n  A[Read] --> B[Decode]\n  B --> C[Execute]"
            )
            .is_some()
        );
        assert!(raster(Kind::Diagram, "sequenceDiagram\n  Ada->>Bea: Ready").is_some());
        assert!(raster(Kind::Formula, r"\frac{1}").is_none());
        assert!(raster(Kind::Diagram, "flowchart TB\nclick a href").is_none());
    }

    #[test]
    fn mathjax_baseline_depth_is_exposed() {
        let svg = formula(r"m=\left\lfloor\frac{lo+hi}{2}\right\rfloor").expect("math svg");
        let depth = math_depth_ratio(&svg);
        assert!(depth > 0.3 && depth < 0.5, "depth {depth}");
        assert_eq!(
            math_depth_ratio("<svg width=\"2ex\" height=\"2ex\"></svg>"),
            0.
        );
    }

    #[test]
    fn natural_aspect_ratio_is_exposed() {
        let wide = raster(
            Kind::Formula,
            r"lo + hi + lo + hi + lo + hi + lo + hi + lo + hi",
        )
        .expect("wide math");
        assert!(wide.aspect_ratio() > 4.);
        assert!((wide.aspect_ratio() - wide.width / wide.height).abs() < f32::EPSILON);
    }
}
#[cfg(test)]
mod curriculum_tests {
    use super::{Kind, raster};
    use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
    #[test]
    fn every_marketplace_figure_renders_without_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let lib = hall_pass::Library::load(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
            dir.path(),
        );
        let mut formulas = 0;
        let mut diagrams = 0;
        for m in &lib.modules {
            for l in m.path() {
                for field in [&l.body, &l.exercise.task] {
                    let mut fence = None;
                    let mut source = String::new();
                    for event in Parser::new_ext(field, Options::ENABLE_MATH) {
                        match event {
                            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                                source.clear();
                                fence = match lang.trim() {
                                    "mermaid" => Some(Kind::Diagram),
                                    "math" | "latex" | "tex" => Some(Kind::Formula),
                                    _ => None,
                                };
                            }
                            Event::Text(s) if fence.is_some() => source.push_str(&s),
                            Event::End(TagEnd::CodeBlock) => {
                                if let Some(kind) = fence.take() {
                                    assert!(
                                        raster(kind, source.trim()).is_some(),
                                        "{} {source}",
                                        l.id
                                    );
                                    match kind {
                                        Kind::Formula => formulas += 1,
                                        Kind::Diagram => diagrams += 1,
                                    }
                                }
                            }
                            Event::InlineMath(s) | Event::DisplayMath(s) => {
                                assert!(raster(Kind::Formula, &s).is_some(), "{} {s}", l.id);
                                formulas += 1;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        println!("{formulas} formulas, {diagrams} diagrams");
        assert!(formulas >= 10 && diagrams >= 3);
    }
}

pub(super) fn invalidate() {
    FIGURES.with_borrow_mut(|cache| cache.clear());
}
