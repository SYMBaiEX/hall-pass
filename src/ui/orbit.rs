//! The dashboard dial reads clockwise from twelve. Only the etched globe is
//! rasterized. The rings and cursor use the actual lesson order on every visit.
use super::*;
use std::{cell::RefCell, f32::consts::TAU, fmt::Write};

const WIDTH: f32 = 340.;
const HEIGHT: f32 = 218.;
const RADIUS: f32 = 92.;
const MAX_WIDTH: f32 = 310.;

fn plate() -> Arc<RenderImage> {
    thread_local! { static CACHE:RefCell<[Option<Arc<RenderImage>>;2]>=const { RefCell::new([None,None]) }; }
    let grain = look().texture;
    CACHE.with_borrow_mut(|items| items[grain as usize].get_or_insert_with(|| {
        let mut s=String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="340" height="218" viewBox="0 0 340 218">
        <defs>
        <radialGradient id="mist"><stop stop-color="#fff" stop-opacity=".27"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
        <radialGradient id="body" cx=".28" cy=".21" r=".82">
        <stop stop-color="#7b7b7b"/><stop offset=".46" stop-color="#383838"/>
        <stop offset=".89" stop-color="#0b0b0b"/><stop offset="1" stop-color="#333"/></radialGradient>
        <linearGradient id="grid" x1=".16" x2=".8" y2=".83"><stop stop-color="#fff"/><stop offset=".6" stop-color="#bbb"/><stop offset="1" stop-color="#555"/></linearGradient>
        <linearGradient id="plane"><stop stop-color="#737373"/><stop offset=".27" stop-color="#fff"/><stop offset="1" stop-color="#aaa"/></linearGradient>
        </defs>
        <ellipse cx="170" cy="109" rx="164" ry="108" fill="url(#mist)"/>
        <g stroke="#ddd" stroke-opacity=".23" fill="none" stroke-width=".7">
        <path d="M2 109H338M170 0V218" stroke-dasharray="1 4"/>
        <path d="M6 85H41L64 108M277 109L300 132H335M23 80V90M315 127V137"/>
        <circle cx="170" cy="109" r="102" stroke-dasharray="1 4"/>
        <circle cx="170" cy="109" r="81"/>
        <circle cx="170" cy="109" r="76" stroke-dasharray="1 3"/>
        </g>
        <g transform="translate(170 109) rotate(-20)">
        <ellipse rx="145" ry="23" stroke="#ccc" stroke-opacity=".52" fill="none"/>
        <circle r="61" fill="url(#body)" stroke="url(#grid)" stroke-width="1.4"/>
        <g stroke="url(#grid)" stroke-width=".8" fill="none" opacity=".88">"##);
        for x in [11,30,46,56] {
            write!(s,r#"<ellipse rx="{x}" ry="61"/>"#).unwrap();
        }
        for y in [-57,-49,-36,-20,-2,17,34,48,57] {
            let x=(61_f32.powi(2)-(y*y) as f32).sqrt();
            let bend=0.26*x;
            write!(s,r#"<path d="M-{x} {y}q{x} {bend} {} 0"/>"#,x*2.).unwrap();
        }
        s.push_str(r##"</g>
        <path d="M-145 0A145 23 0 0 0 145 0" fill="none" stroke="url(#plane)" stroke-width="1.7"/>
        <g fill="#fff"><circle cx="-120" cy="13" r="2.4"/><circle cx="112" cy="14.6" r="2.2"/></g>
        </g></svg>"##);
        artwork::raster(&s,WIDTH as u32,HEIGHT as u32,grain)
    }).clone())
}

fn marks(completed: Vec<bool>, current: usize, cursor_step: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let scale = f32::from(b.size.width) / WIDTH;
            let c = colors();
            let step = TAU / completed.len() as f32;
            let pos = |angle: f32| {
                b.center()
                    + point(
                        px(angle.sin() * RADIUS * scale),
                        px(-angle.cos() * RADIUS * scale),
                    )
            };
            let arc = |i: usize, weight: f32, color: u32, w: &mut Window| {
                let mut curve = PathBuilder::stroke(px(weight * scale));
                let span = step * 0.84;
                let start = step * i as f32 - span * 0.5;
                let segments = (span * 30.).ceil() as usize;
                curve.move_to(pos(start));
                for s in 1..=segments {
                    curve.line_to(pos(start + span * s as f32 / segments as f32));
                }
                if let Ok(path) = curve.build() {
                    w.paint_path(path, rgb(color));
                }
            };
            let off = mix(c.panel, c.ink, 38);
            let cursor = c.accent;
            for (i, done) in completed.iter().enumerate() {
                if *done {
                    arc(i, 5., c.green, w);
                } else if current == i {
                    arc(i, 4., cursor, w);
                } else {
                    arc(i, 1.65, off, w);
                }
            }
            let center = pos(step * cursor_step);
            let t = 1. - (cursor_step - current as f32).abs().min(1.);
            let dot = |r: f32, color: Hsla, w: &mut Window| {
                let radius = px(r * scale);
                let bounds = Bounds::new(
                    center - point(radius, radius),
                    size(radius * 2., radius * 2.),
                );
                w.paint_quad(quad(
                    bounds,
                    radius,
                    color,
                    px(0.),
                    color,
                    BorderStyle::Solid,
                ));
            };
            dot(14. + 5. * (1. - t), rgba((cursor << 8) | 39).into(), w);
            dot(8., rgb(cursor).into(), w);
            dot(6.5, rgb(c.deep).into(), w);
            dot(
                3. + t,
                rgb(if completed[current] { c.green } else { cursor }).into(),
                w,
            );
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

pub fn dial(width: f32, completed: Vec<bool>, at: usize, reduced: bool) -> Div {
    let width = width.min(MAX_WIDTH);
    let n = completed.iter().filter(|v| **v).count();
    let total = completed.len();
    let label = format!("Lesson {} of {total} · {n} complete", at + 1);
    let dial = div()
        .relative()
        .w(px(width))
        .h(px(width * HEIGHT / WIDTH))
        .child(img(plate()).size_full());
    let dial = if reduced {
        dial.child(marks(completed, at, at as f32))
            .into_any_element()
    } else {
        dial.with_spring(
            ("orbit", total),
            material::progress(at as f32),
            move |v, cursor| v.child(marks(completed, at, cursor)),
        )
        .into_any_element()
    };
    col()
        .flex_none()
        .items_center()
        .child(
            div()
                .id("lesson-orbit")
                .role(Role::Image)
                .aria_label(label)
                .child(dial),
        )
        .child(material::number(
            format!("{n:02} / {total:02} COMPLETE"),
            ty::LABEL,
            colors().soft,
        ))
}
