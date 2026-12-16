//! Local vector plates, rasterized once per motif at double resolution.
//! The line work stays legible when the optional grain is disabled.
use super::*;
use resvg::{tiny_skia, usvg};
use std::{cell::RefCell, collections::HashMap, fmt::Write as _};

type Plates = HashMap<(&'static str, bool), Arc<RenderImage>>;
thread_local! {static PLATES:RefCell<Plates>=RefCell::new(HashMap::new());}

pub fn subject(id: &str, width: f32) -> Div {
    let motif = emblem(id).0;
    let grain = look().texture;
    let plate = PLATES.with_borrow_mut(|cache| {
        cache
            .entry((motif, grain))
            .or_insert_with(|| render(motif, grain))
            .clone()
    });
    div()
        .w(px(width))
        .h(px(width * 0.5))
        .flex_none()
        .child(img(plate).size_full().object_fit(ObjectFit::Contain))
}

#[cfg(not(target_family = "wasm"))]
pub fn item(index: usize, side: f32) -> Div {
    let c = colors();
    let v = row().flex_none().size(px(side)).justify_center();
    if index == 2 {
        // The crossbar and two offset rails form a ticket-shaped H.
        return v.child(
            canvas(
                |_, _, _| (),
                move |frame, (), w, _| {
                    let point_at =
                        |x: f32, y: f32| frame.origin + point(px(x * side), px(y * side));
                    let mut p = PathBuilder::fill();
                    p.move_to(point_at(0.08, 0.78));
                    for (x, y) in [
                        (0.26, 0.18),
                        (0.48, 0.18),
                        (0.42, 0.39),
                        (0.64, 0.39),
                        (0.70, 0.18),
                        (0.92, 0.18),
                        (0.74, 0.78),
                        (0.52, 0.78),
                        (0.58, 0.57),
                        (0.36, 0.57),
                        (0.30, 0.78),
                    ] {
                        p.line_to(point_at(x, y));
                    }
                    p.close();
                    if let Ok(path) = p.build() {
                        w.paint_path(path, rgb(c.brand));
                    }
                },
            )
            .size_full(),
        );
    }
    match index {
        1 => insignia::badge("package-open", 0, insignia::Finish::Emblem, side),
        3 => insignia::badge("ribbon", 0, insignia::Finish::Emblem, side),
        _ => v.rounded_full().bg(rgb(c.control_top)).child(icon(
            "user-round",
            (side * 0.53) as u16,
            c.ink,
        )),
    }
}

fn drawing(motif: &str) -> String {
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="280" height="140" viewBox="0 0 280 140">
        <defs>
        <linearGradient id="wire" x2="0.85" y2="0.5"><stop stop-color="#555"/><stop offset=".46" stop-color="#eee"/><stop offset="1" stop-color="#666"/></linearGradient>
        <linearGradient id="lid" x2="0.8" y2="1"><stop stop-color="#565656"/><stop offset=".5" stop-color="#242424"/><stop offset="1" stop-color="#101010"/></linearGradient>
        <radialGradient id="pin" cx=".3" cy=".2" r=".74"><stop stop-color="white"/><stop offset="1" stop-color="#555"/></radialGradient>
        </defs>
        <g fill="none" stroke="#484848" stroke-width=".8">
        <path d="M2 92h36q18 0 18-18t18-18h46M165 84h42q16 0 16-16t16-16h39"/>
        <path stroke-dasharray="2 4" d="M14 31h28q12 0 12 12t12 12M225 68v30q0 12 12 12h22M140 4v131"/>
        </g><g fill="url(#pin)"><circle cx="38" cy="92" r="3.2"/><circle cx="245" cy="52" r="3.2"/></g>
        <g fill="none" stroke="url(#wire)" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round">"##,
    );
    match motif {
        "globe" => {
            s.push_str(r#"<g transform="rotate(-24 140 70)"><circle cx="140" cy="70" r="49" fill="url(#lid)"/>"#);
            for rx in [13, 28, 41] {
                write!(s, r#"<ellipse cx="140" cy="70" rx="{rx}" ry="49"/>"#).unwrap();
            }
            for y in [-39, -25, -9, 9, 25, 39] {
                let dx = (2401. - (y * y) as f32).sqrt();
                write!(
                    s,
                    r#"<path d="M{} {}q{dx} 12 {} 0"/>"#,
                    140. - dx,
                    70 + y,
                    dx * 2.
                )
                .unwrap();
            }
            s.push_str(r#"</g><path d="M95 55C13 127 259 65 182 43" stroke-width="2.2"/><circle cx="81" cy="73" r="4" fill="url(#pin)"/>"#);
        }
        "atom" => {
            for i in 0..6 {
                write!(
                    s,
                    r#"<ellipse cx="140" cy="70" rx="60" ry="19" transform="rotate({} 140 70)"/>"#,
                    i * 30
                )
                .unwrap();
            }
            s.push_str(r#"<circle cx="140" cy="70" r="8" fill="url(#pin)"/><circle cx="174" cy="31" r="4" fill="url(#pin)"/>"#);
        }
        "brain" | "bot" => {
            let levels = if motif == "brain" {
                [3, 5, 4, 2]
            } else {
                [1, 3, 3, 1]
            };
            let node = |i: usize, j: i32| (77 + i * 42, 70 + (j * 2 - levels[i] + 1) * 12);
            let mut dots = String::new();
            for (i, &count) in levels.iter().enumerate() {
                for j in 0..count {
                    let (x, y) = node(i, j);
                    if i > 0 {
                        for k in 0..levels[i - 1] {
                            if motif == "bot" && i == 2 && j != k {
                                continue;
                            }
                            let (u, v) = node(i - 1, k);
                            write!(
                                s,
                                r#"<path d="M{u} {v} C{} {v} {} {y} {x} {y}" opacity=".55"/>"#,
                                u + 24,
                                x - 24
                            )
                            .unwrap();
                        }
                    }
                    let r = if motif == "bot" { 10 } else { 5 };
                    write!(dots,r#"<circle cx="{x}" cy="{y}" r="{r}" fill="url(#lid)"/><circle cx="{x}" cy="{y}" r="1.5"/>"#).unwrap();
                }
            }
            s += &dots;
        }
        "wand-sparkles" => {
            for i in 0..13 {
                write!(
                    s,
                    r#"<path d="M23 75 C100 {} 110 {} 142 64 S195 {} 258 68"/>"#,
                    180 - i * 12,
                    -75 + i * 16,
                    173 - i * 12
                )
                .unwrap();
            }
        }
        "cpu" => {
            for i in 0..10 {
                let x = 108 + i * 7;
                write!(
                    s,
                    r#"<path d="M{x} 19v12m0 78v12M89 {}h12m78 0h12"/>"#,
                    38 + i * 7
                )
                .unwrap();
            }
            s.push_str(r#"<rect x="101" y="31" width="78" height="78" rx="9" fill="url(#lid)"/><rect x="111" y="41" width="58" height="58" rx="5"/><path d="M130 62l-9 8 9 8m20-16 9 8-9 8m-6-23-8 30" stroke-width="2"/>"#);
        }
        _ => {
            let blocks = if motif == "blocks" {
                vec![(98, 49), (182, 49), (140, 73)]
            } else {
                vec![(140, 72), (140, 51), (140, 30)]
            };
            let depth = if motif == "blocks" { 31 } else { 10 };
            for (x, y) in blocks {
                write!(s,r##"<g transform="translate({x} {y})"><path d="M-39 0v{depth}l39 22 39-22V0" fill="#151515"/><path d="M-39 0l39-22 39 22-39 22z" fill="url(#lid)"/><path d="M0 22v{depth}"/></g>"##).unwrap();
            }
        }
    }
    s += "</g></svg>";
    s
}
fn render(motif: &str, grain: bool) -> Arc<RenderImage> {
    raster(&drawing(motif), 280, 140, grain)
}

pub(super) fn raster(svg: &str, width: u32, height: u32, grain: bool) -> Arc<RenderImage> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("built-in line drawing");
    let (w, h) = (2 * width, 2 * height);
    let mut map = tiny_skia::Pixmap::new(w, h).unwrap();
    if grain {
        let mut seed = 31_u32;
        for (i, value) in map.pixels_mut().iter_mut().enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = (i as u32 % w) as f32 / w as f32 - 0.5;
            let y = (i as u32 / w) as f32 / h as f32 - 0.5;
            let alpha = (1. - 4. * (x * x + y * y)).max(0.).powi(2) * (10. + (seed >> 26) as f32);
            *value = tiny_skia::ColorU8::from_rgba(255, 255, 255, alpha as u8).premultiply();
        }
    }
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(2., 2.),
        &mut map.as_mut(),
    );
    let pixels = map
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.blue(), c.green(), c.red(), c.alpha()]
        })
        .collect();
    Arc::new(RenderImage::new(vec![image::Frame::new(
        image::RgbaImage::from_raw(w, h, pixels).unwrap(),
    )]))
}

#[cfg(test)]
mod tests {
    #[test]
    fn offline_illustrations_render_without_texture() {
        for name in [
            "brain",
            "bot",
            "globe",
            "atom",
            "wand-sparkles",
            "cpu",
            "blocks",
            "code-xml",
            "puzzle",
        ] {
            let image = super::render(name, false);
            assert!(
                image
                    .as_bytes(0)
                    .unwrap()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] > 0)
                    .count()
                    > 1000,
                "{name}"
            );
        }
    }
}
