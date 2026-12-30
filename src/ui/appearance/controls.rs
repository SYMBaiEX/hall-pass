use super::*;
use tokens::settings as ui;

pub(super) fn change(a: Appearance) -> Act {
    Act::Settings(Change::Apply(a))
}
pub(super) fn choices<const N: usize>(
    cx: &Cx,
    name: &'static str,
    items: [(&'static str, Appearance); N],
) -> Div {
    #[cfg(target_os = "macos")]
    {
        let options = items
            .into_iter()
            .map(|(label, next)| (label.to_string(), look() == next, change(next)))
            .collect();
        setting(name, mac::kit::choices(cx, name, options))
    }
    #[cfg(not(target_os = "macos"))]
    setting(
        name,
        group().children(items.map(|(label, next)| option(cx, label, next))),
    )
}

#[cfg(not(target_os = "macos"))]
pub(super) fn option(cx: &Cx, label: &str, next: Appearance) -> Stateful<Div> {
    chip(cx, label, look() == next, change(next))
}
pub(super) fn setting(label: &str, controls: impl IntoElement) -> Div {
    row()
        .justify_between()
        .flex_wrap()
        .gap(px(space::SM))
        .child(
            txt(label.to_owned(), ty::BODY, colors().ink)
                .font_weight(FontWeight::MEDIUM)
                .flex_none(),
        )
        .child(controls)
}
pub(super) fn group() -> Div {
    row().flex_wrap().gap(px(space::XS))
}
pub(crate) fn compact_viewport() -> bool {
    let view = viewport();
    view.width < 600. || view.height < 520.
}
#[cfg(target_os = "macos")]
pub(super) fn flag(cx: &Cx, label: &str, selected: bool, action: Act) -> Div {
    setting(label, mac::kit::toggle(cx, label, selected, action))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn flag(cx: &Cx, label: &str, selected: bool, action: Act) -> Div {
    let thumb = div()
        .size(px(mark::MEDIUM as f32))
        .rounded_full()
        .shadow(material::contact())
        .bg(rgb(if selected {
            colors().on_primary
        } else {
            colors().panel
        }));
    let distance = mark::USER_SWITCH - 2. * mark::SWITCH_INSET - mark::MEDIUM as f32;
    let target = if selected { 1. } else { 0. };
    let thumb = if material::motion() {
        thumb
            .with_spring(
                SharedString::from(format!("switch-{label}")),
                material::progress(target),
                move |v, t| v.ml(px(distance * t.clamp(0., 1.))),
            )
            .into_any_element()
    } else {
        thumb.ml(px(distance * target)).into_any_element()
    };
    setting(
        label,
        tap(
            cx,
            format!("{} · {}", label, if selected { "On" } else { "Off" }),
            action,
        )
        .aria_selected(selected)
        .flex()
        .gap(px(space::XS))
        .items_center()
        .child(txt(
            if selected { "On" } else { "Off" },
            ty::CONTROL,
            colors().soft,
        ))
        .child(
            row()
                .w(px(mark::USER_SWITCH))
                .h(px(space::XL))
                .rounded_full()
                .p(px(mark::SWITCH_INSET))
                .bg(rgb(if selected {
                    colors().accent
                } else {
                    colors().strong_edge
                }))
                .child(thumb),
        ),
    )
}

fn sample(cx: &Cx, scheme: Scheme) -> Stateful<Div> {
    let a = Appearance { scheme, ..look() };
    let c = Palette::new(a);
    let selected = scheme == look().scheme;
    let compact = compact_viewport();
    let line = |width, color| {
        div()
            .w(relative(width))
            .h(px(ui::LINE))
            .rounded_full()
            .bg(rgb(color))
    };
    tap(cx, scheme.label(), change(a))
        .aria_selected(selected)
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .border_2()
        .border_color(rgb(if selected {
            colors().accent
        } else {
            colors().edge
        }))
        .rounded(px(look().corner(radius::CARD)))
        .hover(|v| v.border_color(rgb(colors().accent)))
        .child(
            row()
                .h(px(if compact {
                    ui::SAMPLE * 0.68
                } else {
                    ui::SAMPLE
                }))
                .bg(material::light(mix(c.panel, c.ink, 8), c.bg, 135.))
                .rounded_t(px((look().corner(radius::CARD) - 2.).max(0.)))
                .p(px(if compact { space::XS } else { space::SM }))
                .gap(px(if compact { space::XXS } else { space::XS }))
                .child(
                    col()
                        .gap(px(space::XXS))
                        .flex_1()
                        .child(
                            txt(
                                "Aa",
                                if compact { ty::CARD_TITLE } else { ty::SECTION },
                                c.ink,
                            )
                            .font_family(a.display())
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.)),
                        )
                        .child(line(0.90, c.soft))
                        .child(line(0.56, c.accent)),
                )
                .child(
                    col()
                        .justify_center()
                        .gap(px(space::XXS))
                        .flex_1()
                        .h_full()
                        .p(px(if compact { space::XXS } else { space::XS }))
                        .rounded(px(a.corner(radius::CHIP)))
                        .bg(rgb(c.code_surface))
                        .border_1()
                        .border_color(rgb(c.strong_edge))
                        .child(line(0.65, c.syntax_keyword))
                        .child(line(0.94, c.code))
                        .child(line(0.4, c.syntax_string)),
                ),
        )
        .child(
            row()
                .bg(rgb(c.panel))
                .border_t_1()
                .border_color(rgb(c.edge))
                .rounded_b(px((look().corner(radius::CARD) - 2.).max(0.)))
                .px(px(space::SM))
                .py(px(space::XXS))
                .child(
                    txt(scheme.label(), ty::CONTROL, c.ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_1(),
                )
                .when(selected, |v| {
                    v.child(icon("circle-check", mark::SMALL, c.accent))
                }),
        )
}

pub(super) fn swatch(
    cx: &Cx,
    label: String,
    fill: u32,
    selected: bool,
    theme: bool,
    action: Act,
) -> Stateful<Div> {
    key_tap(cx, label.clone(), action)
        .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(label.clone()).build(w, cx))
        .aria_selected(selected)
        .flex()
        .justify_center()
        .items_center()
        .size(px(if compact_viewport() {
            ui::ACCENT * 0.86
        } else {
            ui::ACCENT
        }))
        .rounded_full()
        .border_2()
        .border_color(rgb(if selected {
            colors().ink
        } else {
            colors().panel
        }))
        .hover(|v| v.border_color(rgb(colors().soft)))
        .child(
            row()
                .size(px(mark::LARGE as f32))
                .justify_center()
                .rounded_full()
                .bg(rgb(fill))
                .when(theme || selected, |v| {
                    v.child(icon(
                        if theme { "palette" } else { "check" },
                        mark::SMALL,
                        swatch_ink(fill),
                    ))
                }),
        )
}

pub(crate) fn palette_panel(hex: &Entity<InputState>, cx: &Cx) -> Div {
    let a = look();
    let compact = compact_viewport();
    let gap = if compact { space::XS } else { space::SM };
    let mut panel = col().gap(px(gap)).child(title("Color theme", ty::SECTION));
    let columns = if viewport().width < 600. {
        2
    } else if viewport().width < 814. {
        3
    } else {
        4
    };
    // Keep the two principal choices first. Balance the final row.
    for schemes in Scheme::ALL.chunks(columns) {
        panel = panel.child(
            row()
                .gap(px(gap))
                .children(schemes.iter().map(|s| sample(cx, *s))),
        )
    }
    let mut swatches = group();
    for tint in std::iter::once(None).chain(ACCENTS.map(Some)) {
        let selected = a.accent == tint;
        let fill = tint.unwrap_or_else(|| a.scheme.seed());
        swatches = swatches.child(swatch(
            cx,
            tint.map_or("Theme accent".into(), |v| format!("Accent #{v:06X}")),
            fill,
            selected,
            tint.is_none(),
            change(Appearance { accent: tint, ..a }),
        ));
    }
    panel
        .child(rule())
        .child(
            row()
                .justify_between()
                .child(title("Accent", ty::ROW_TITLE))
                .child(
                    txt(
                        format!("Display  #{:06X}", colors().accent),
                        ty::META,
                        colors().soft,
                    )
                    .font_family(look().mono()),
                ),
        )
        .child(
            row()
                .justify_between()
                .flex_wrap()
                .gap(px(gap))
                .child(swatches.min_w_0())
                .child(
                    group()
                        .flex_none()
                        .child(
                            div()
                                .w(px(ui::HEX))
                                .child(Input::new(hex).aria_label("Accent hex code")),
                        )
                        .child(button(cx, "Apply", "", Act::Settings(Change::Hex), false)),
                ),
        )
        .child(txt(
            "The palette icon restores the theme accent. Custom shades adjust for readability.",
            ty::META,
            colors().soft,
        ))
}
pub(crate) fn typography_panel(large: bool, cx: &Cx) -> Div {
    let a = look();
    let compact = compact_viewport();
    let preview_space = a.space(if compact { space::SM } else { space::MD });
    col()
        .gap(px(if compact { space::XS } else { space::SM }))
        .child(title("Type & layout", ty::SECTION))
        .child(
            card()
                .bg(rgb(colors().lift))
                .p(px(preview_space))
                .gap(px(preview_space))
                .child(title(
                    "A question of scale",
                    if compact { ty::ROW_TITLE } else { ty::SECTION },
                ))
                .child(lesson::rich(
                    "Each pixel spans **one block**. Trace a 12-pixel route.",
                    large,
                )),
        )
        .child(choices(
            cx,
            "Interface",
            [
                (
                    Style::Classic,
                    if a.modern() { "Geometric" } else { "Classic" },
                ),
                (Style::Studio, "Studio"),
                (Style::Terminal, "Terminal"),
            ]
            .map(|(style, label)| (label, Appearance { style, ..a })),
        ))
        .child(choices(
            cx,
            "Spacing",
            [(false, "Comfortable"), (true, "Compact")]
                .map(|(compact, label)| (label, Appearance { compact, ..a })),
        ))
        .child(choices(
            cx,
            "Corners",
            [
                (Corners::Auto, "Theme"),
                (Corners::Soft, "Rounded"),
                (Corners::Square, "Square"),
            ]
            .map(|(corners, label)| (label, Appearance { corners, ..a })),
        ))
        .child(choices(
            cx,
            "Lesson text",
            [(false, "Sans"), (true, "Serif")]
                .map(|(serif, label)| (label, Appearance { serif, ..a })),
        ))
        .child(choices(
            cx,
            "Line height",
            [(135, "135%"), (155, "155%"), (180, "180%")]
                .map(|(leading, label)| (label, Appearance { leading, ..a })),
        ))
        .child(flag(cx, "Large lesson text", large, Act::Large))
        .child(flag(
            cx,
            if a.modern() {
                "Fine grain"
            } else {
                "Background texture"
            },
            a.texture,
            change(Appearance {
                texture: !a.texture,
                ..a
            }),
        ))
}
pub(crate) fn home_panel(cx: &Cx) -> Div {
    let a = look();
    let compact = compact_viewport();
    let block = |color| {
        div()
            .bg(rgb(color))
            .rounded(px(a.corner(radius::CHIP)))
            .flex_1()
            .h_full()
    };
    let preview = col()
        .gap(px(if compact { space::XXS } else { space::XS }))
        .p(px(if compact { space::SM } else { space::MD }))
        .border_1()
        .border_color(rgb(colors().edge))
        .rounded(px(a.corner(radius::CARD)))
        .bg(rgb(colors().bg))
        .child(
            group()
                .h(px(if compact {
                    layout::ACTION * 0.72
                } else {
                    layout::ACTION
                }))
                .child(block(colors().selected_edge))
                .when(a.rewards, |v| {
                    v.child(
                        div()
                            .h_full()
                            .w(relative(0.24))
                            .bg(rgb(colors().lilac))
                            .rounded(px(a.corner(radius::CHIP))),
                    )
                }),
        )
        .child(
            group()
                .h(px(if compact { space::MD } else { space::LG }))
                .children((0..a.chapters).map(|_| block(colors().soft))),
        )
        .when(a.overview, |v| {
            v.child(
                group()
                    .h(px(if compact { space::XS } else { space::SM }))
                    .child(block(colors().edge)),
            )
        });
    col()
            .gap(px(if compact { space::SM } else { space::MD }))
            .child(title(desk::section_label("Dashboard"), ty::SECTION))
            .child(preview)
            .child(choices(cx, "Chapters", [(1, "List"), (2, "Two columns"), (3, "Three columns")]
                        .map(|(chapters, label)| (label, Appearance { chapters, ..a }))))
            .child(flag(
                cx,
                "Numbered lesson shortcuts",
                a.dots,
                change(Appearance { dots: !a.dots, ..a }),
            ))
            .child(flag(
                cx,
                "Streak and rewards",
                a.rewards,
                change(Appearance {
                    rewards: !a.rewards,
                    ..a
                }),
            ))
            .child(flag(
                cx,
                "Path overview",
                a.overview,
                change(Appearance {
                    overview: !a.overview,
                    ..a
                }),
            ))
            .child(flag(
                cx,
                "Level and XP in the top bar",
                a.xp_bar,
                change(Appearance {
                    xp_bar: !a.xp_bar,
                    ..a
                }),
            ))
            .child(rule())
            .child(txt(
                if viewport().width < layout::DESKTOP {
                    "Chapter columns and the top bar adapt to the window width. Your full progress is in Profile."
                } else {
                    "Hidden activities still count. You can always find your progress in Profile."
                },
                ty::CONTROL,
                colors().soft,
            ))
}

pub(crate) fn workspace_layout(cx: &Cx) -> Div {
    let a = look();
    let compact = compact_viewport();
    let preview_pad = if compact { space::SM } else { space::MD };
    let preview_gap = if compact { space::XXS } else { space::XS };
    let sample = div()
        .flex()
        .when(a.reverse, |v| v.flex_row_reverse())
        .rounded(px(a.corner(radius::CARD)))
        .border_1()
        .border_color(rgb(colors().edge))
        .overflow_hidden()
        .child(
            col()
                .p(px(preview_pad))
                .gap(px(preview_gap))
                .bg(rgb(colors().lift))
                .min_w_0()
                .w(relative(a.share()))
                .child(title("Reading", ty::CARD_TITLE))
                .child(txt(
                    "Find the area of a rectangle.",
                    ty::CONTROL,
                    colors().soft,
                )),
        )
        .child(
            col()
                .flex_1()
                .min_w_0()
                .p(px(preview_pad))
                .bg(rgb(colors().code_surface))
                .gap(px(preview_gap))
                .child(txt("main.py", ty::META, colors().soft))
                .child(
                    txt(
                        "area = width * height",
                        a.editor.into(),
                        colors().syntax_function,
                    )
                    .font_family(look().mono()),
                ),
        );
    col()
        .gap(px(if compact { space::MD } else { space::LG }))
        .child(sample)
        .child(choices(
            cx,
            "Reading width",
            [(42, "42%"), (49, "49%"), (56, "56%")]
                .map(|(reading, label)| (label, Appearance { reading, ..a })),
        ))
        .child(choices(
            cx,
            "Assignment pane",
            [(false, "Right"), (true, "Left")]
                .map(|(reverse, label)| (label, Appearance { reverse, ..a })),
        ))
        .child(choices(
            cx,
            "Code editor",
            [(13, "13 px"), (14, "14 px"), (16, "16 px"), (18, "18 px")]
                .map(|(editor, label)| (label, Appearance { editor, ..a })),
        ))
}

pub(crate) fn settings_tabs(cx: &Cx, selected: usize, width: f32, top_tabs: bool) -> AnyElement {
    let native = !cfg!(target_family = "wasm");
    let dense_tabs = top_tabs && width < 600.;
    let entries = [
        (0, "palette", "Colors", true),
        (1, "type", "Type & layout", true),
        (2, "panels-top-left", "Workspace", true),
        (
            3,
            "layout-dashboard",
            desk::section_label("Dashboard"),
            true,
        ),
        (4, "orbit", "Ambient", native),
        (5, "sparkles", "Guide", true),
        (6, "message-circle", "Chat", native),
        #[cfg(target_os = "macos")]
        (KEYS_TAB, "list-checks", "Shortcuts", true),
    ];
    #[cfg(target_os = "macos")]
    if dense_tabs {
        let label = entries
            .iter()
            .find(|e| e.0 == selected)
            .map_or("Section", |e| e.2);
        let choices = entries
            .into_iter()
            .map(|(i, _, name, _)| {
                (
                    name.to_owned(),
                    selected == i,
                    Act::Settings(Change::Tab(i)),
                )
            })
            .collect();
        return action_menu(cx, "settings-sections", label.to_owned(), choices).into_any_element();
    }
    #[cfg(target_os = "macos")]
    if top_tabs {
        let options = entries
            .iter()
            .map(|&(i, _, name, _)| {
                let label = match i {
                    1 => "Type",
                    2 => "Layout",
                    KEYS_TAB => "Keys",
                    _ => name,
                };
                (
                    label,
                    name.to_owned(),
                    selected == i,
                    Act::Settings(Change::Tab(i)),
                )
            })
            .collect();
        return div()
            .w_full()
            .min_w_0()
            .id("settings-tabs")
            .overflow_x_scrollbar()
            .child(mac::kit::segments(cx, "settings-sections", options))
            .into_any_element();
    }
    let tab_button = |i: usize, symbol: &'static str, name: &'static str| {
        let active = selected == i;
        let label = if width < 640. || (cfg!(target_os = "macos") && top_tabs) {
            match i {
                1 => "Type",
                #[cfg(target_os = "macos")]
                KEYS_TAB => "Keys",
                2 if dense_tabs && width < 510. => "Layout",
                _ => name,
            }
        } else {
            name
        };
        let color = if active {
            colors().accent
        } else {
            colors().soft
        };
        tap(cx, name, Act::Settings(Change::Tab(i)))
            .aria_selected(active)
            .flex()
            .items_center()
            .gap(px(space::XS))
            .when(dense_tabs, |v| {
                v.flex_none()
                    .justify_center()
                    .px(px(space::XS))
                    .py(px(space::TINY))
            })
            .when(top_tabs && !dense_tabs, |v| {
                v.flex_grow(1.).justify_center().py(px(space::XS))
            })
            .when(!top_tabs, |v| v.p(px(space::SM)))
            .rounded(px(look().corner(radius::CONTROL)))
            .when(active, |v| v.bg(rgb(colors().selected)))
            .hover(|v| v.bg(rgb(colors().hover)))
            .when(width >= 670., |v| {
                v.child(icon(symbol, mark::MEDIUM, color))
            })
            .child(txt(label, ty::CONTROL, color).font_weight(FontWeight::SEMIBOLD))
    };
    let mut tabs = if dense_tabs {
        row().flex_none().gap(px(space::XXS))
    } else if top_tabs {
        row().gap(px(space::TINY))
    } else {
        col().gap(px(space::XS))
    };
    for (i, symbol, name, available) in entries {
        if available {
            tabs = tabs.child(tab_button(i, symbol, name));
        }
    }
    if dense_tabs {
        div()
            .w_full()
            .min_w_0()
            .overflow_x_scrollbar()
            .id("settings-tabs")
            .child(tabs)
            .into_any_element()
    } else {
        tabs.into_any_element()
    }
}
