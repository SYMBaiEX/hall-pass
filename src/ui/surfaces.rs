//! A single outline joins the selected control to its content. Use actual
//! layout bounds so file names, font changes and resizing all move the joins.
use super::*;
use gpui_component::{Sizable, Size as ControlSize};
use std::{cell::Cell, rc::Rc};

pub fn tab(
    cx: &Cx,
    name: &str,
    symbol: &str,
    active: bool,
    action: Act,
    compact: bool,
) -> Stateful<Div> {
    let c = colors();
    let color = if active { c.ink } else { c.soft };
    let label = if compact {
        name.to_owned()
    } else {
        name.to_uppercase()
    };
    tap(
        cx,
        if active {
            format!("{name} · selected")
        } else {
            name.to_owned()
        },
        action,
    )
    .aria_selected(active)
    .flex()
    .items_center()
    .justify_center()
    .gap(px(space::XS))
    .rounded(px(if pills() {
        radius::TAB
    } else {
        look().corner(radius::CHIP)
    }))
    .when(!active, |v| {
        v.bg(material::fill(Level::Well))
            .hover(move |h| h.bg(rgb(c.hover)))
    })
    .h(px(if compact {
        layout::ACTION
    } else {
        layout::SEARCH
    }))
    .px(px(if compact { space::SM } else { space::LG }))
    .when(!symbol.is_empty(), |v| {
        v.child(icon(symbol, mark::SMALL, color))
    })
    .child(
        txt(label, if compact { ty::META } else { ty::LABEL }, color)
            .font_family(look().mono())
            .font_weight(FontWeight::MEDIUM),
    )
}

pub fn panel(
    id: &'static str,
    tabs: Div,
    selected: usize,
    body: Div,
    surface: u32,
    reduced: bool,
) -> Div {
    let bounds = Rc::new(Cell::new(None));
    let measured = bounds.clone();
    let tabs = tabs.on_children_prepainted(move |children, _, _| {
        measured.set(children.get(selected).copied());
    });
    let backdrop = canvas(
        |_, _, _| (),
        move |area, (), window, _| {
            if let Some(active) = bounds.get() {
                let c = colors();
                let body = material::light(mix(surface, c.ink, 6), surface, 180.);
                let rim = material::light(mix(c.edge, c.ink, 20), c.edge, 180.);
                for (builder, paint) in [
                    (PathBuilder::fill(), body),
                    (PathBuilder::stroke(px(layout::RULE)), rim),
                ] {
                    if let Ok(path) = outline(builder, area, active).build() {
                        window.paint_path(path, paint);
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    let content = if reduced {
        body.into_any_element()
    } else {
        let animation = Animation::new(Duration::from_millis(effect::REVEAL_MS));
        #[cfg(target_os = "macos")]
        let animation = animation.with_easing(mac::motion::reveal);
        #[cfg(not(target_os = "macos"))]
        let animation = animation.with_easing(ease_in_out);
        body.with_animation((id, selected), animation, |v, t| v.opacity(0.76 + t * 0.24))
            .into_any_element()
    };
    col()
        .relative()
        .min_w_0()
        .child(backdrop)
        .child(tabs.flex_none())
        .child(div().h(px(space::XS)).flex_none())
        .child(content)
}

fn outline(mut path: PathBuilder, frame: Bounds<Pixels>, tab: Bounds<Pixels>) -> PathBuilder {
    let w = f32::from(frame.size.width) - layout::RULE;
    let h = f32::from(frame.size.height) - layout::RULE;
    let y = f32::from(tab.bottom() - frame.top()) + space::XS;
    let l = f32::from(tab.left() - frame.left()).max(0.);
    let r = f32::from(tab.right() - frame.left()).min(w);
    let radius = if pills() {
        radius::TAB
    } else {
        look().corner(radius::CHIP)
    };
    let a = radius
        .min(y / 2.)
        .min((r - l) / 2.)
        .min((h - y).max(0.) / 2.);
    let p = |x, y| frame.origin + point(px(x + 0.5), px(y + 0.5));
    path.move_to(p(0., h - a));
    if l > 2. * a {
        path.line_to(p(0., y + a));
        path.curve_to(p(a, y), p(0., y));
        path.line_to(p(l - a, y));
        path.curve_to(p(l, y - a), p(l, y));
    }
    path.line_to(p(l, a));
    path.curve_to(p(l + a, 0.), p(l, 0.));
    path.line_to(p(r - a, 0.));
    path.curve_to(p(r, a), p(r, 0.));
    if w - r > 2. * a {
        path.line_to(p(r, y - a));
        path.curve_to(p(r + a, y), p(r, y));
        path.line_to(p(w - a, y));
        path.curve_to(p(w, y + a), p(w, y));
    }
    path.line_to(p(w, h - a));
    path.curve_to(p(w - a, h), p(w, h));
    path.line_to(p(a, h));
    path.curve_to(p(0., h - a), p(0., h));
    path.close();
    path
}

const EDITOR_LINE_HEIGHT_RATIO: f32 = 1.5;
const LINE_SNAP_EPSILON: f32 = 0.01;

fn height_in_whole_lines(height: f32, line_height: f32, vertical_inset: f32) -> f32 {
    if line_height <= 0. {
        return height;
    }
    let padding = vertical_inset * 2.;
    let lines = (height - padding) / line_height;
    if lines < 1. {
        return height;
    }
    let nearest = lines.round();
    if (lines - nearest).abs() * line_height <= LINE_SNAP_EPSILON {
        return height;
    }
    padding + lines.floor() * line_height
}

// The gutter belongs to the same surface as the file tab.
pub fn editor(state: &Entity<EditorState>, height: f32) -> Div {
    let tight = height <= 100.;
    let size = if tight {
        ControlSize::Small
    } else {
        ControlSize::Medium
    };
    let modern = look().modern();
    let inset = if tight { space::TINY } else { space::XS };
    let editor_height = if modern && tight {
        height + 2. * (space::XS - inset)
    } else {
        height
    };
    let editor_height = height_in_whole_lines(
        editor_height,
        (look().editor as f32 * EDITOR_LINE_HEIGHT_RATIO).round(),
        f32::from(size.input_py()),
    );
    let gutter_size = (look().editor as f32 * 0.85).round().max(10.);
    col().min_w_0().when(modern, |v| v.p(px(inset))).child(
        material::surface(col(), Level::Well)
            .rounded(px(look().corner(radius::CONTROL)))
            .overflow_hidden()
            .child(
                Editor::new(state)
                    .aria_label("Code editor")
                    .bordered(false)
                    .with_size(size)
                    .gutter_style(
                        gpui_component::input::GutterStyle::default()
                            .with_gap(px(space::XS))
                            .with_line_number_color(rgb(colors().soft).into())
                            .with_active_line_number_color(rgb(colors().accent).into())
                            .with_line_number_font_size(px(gutter_size)),
                    )
                    .h(px(editor_height)),
            ),
    )
}
