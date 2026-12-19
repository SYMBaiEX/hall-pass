use super::*;
use tokens::settings as ui;

fn change(a: Appearance) -> Act {
    Act::Settings(Change::Apply(a))
}
fn option(cx: &Cx, label: &str, next: Appearance) -> Stateful<Div> {
    chip(cx, label, look() == next, change(next))
}
fn setting(label: &str, controls: impl IntoElement) -> Div {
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
fn group() -> Div {
    row().gap(px(space::XS))
}
fn compact_viewport() -> bool {
    let view = viewport();
    view.width < 600. || view.height < 520.
}
fn flag(cx: &Cx, label: &str, selected: bool, action: Act) -> Div {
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
                .when(selected, |v| v.justify_end())
                .child(
                    div()
                        .size(px(mark::MEDIUM as f32))
                        .rounded_full()
                        .shadow(material::contact())
                        .bg(rgb(if selected {
                            colors().on_primary
                        } else {
                            colors().panel
                        })),
                ),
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

fn swatch(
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

impl Hall {
    fn ambient_panel(&self, phase: f32, cx: &Cx) -> Div {
        use ambient::{Glow, Intensity, Speed};
        let compact = compact_viewport();
        let a = look();
        let g = a.glow();
        let update = |next| change(a.with_glow(next));
        let default = Glow::recommended(a.scheme);
        let theme_tint = default.tint(a.scheme);
        let tint = g.tint(a.scheme);
        let preset = |color| {
            GLOW_TINTS
                .iter()
                .find_map(|&(name, value)| (color == value).then_some(name))
        };
        let name = preset(tint).unwrap_or(if tint == theme_tint {
            "Theme"
        } else {
            "Custom"
        });
        let mut swatches = group().child(swatch(
            cx,
            preset(theme_tint).unwrap_or("Theme glow").into(),
            theme_tint,
            g.color.is_none() || g.color == Some(theme_tint),
            true,
            update(Glow { color: None, ..g }),
        ));
        for (label, fill) in GLOW_TINTS {
            if fill != theme_tint {
                swatches = swatches.child(swatch(
                    cx,
                    label.into(),
                    fill,
                    g.color == Some(fill),
                    false,
                    update(Glow {
                        color: Some(fill),
                        ..g
                    }),
                ));
            }
        }
        let hint = if !g.enabled {
            "Your color and motion settings stay saved while the background is off."
        } else if self.p.reduce_motion || cx.reduce_motion() {
            "Reduce motion is on. The glow stays still."
        } else {
            "Each theme remembers its own glow. Adjust grain in Type & layout."
        };
        col()
            .gap(px(if compact { space::SM } else { space::MD }))
            .child(
                row()
                    .justify_between()
                    .child(title("Ambient", ty::SECTION))
                    .child(button(
                        cx,
                        "Reset background",
                        "rotate-ccw",
                        update(default),
                        false,
                    )),
            )
            .child(
                row()
                    .relative()
                    .h(px(if compact {
                        effect::AMBIENT_PREVIEW * 0.68
                    } else {
                        effect::AMBIENT_PREVIEW
                    }))
                    .flex_none()
                    .overflow_hidden()
                    .rounded(px(a.corner(radius::CARD)))
                    .bg(rgb(colors().bg))
                    .border_1()
                    .border_color(rgb(colors().edge))
                    .when(g.enabled, |v| v.child(ambient::surface(phase)))
                    .px(px(if compact { space::SM } else { space::MD }))
                    .justify_between()
                    .child(title(a.scheme.label(), ty::ROW_TITLE))
                    .child(
                        txt(format!("{name}  #{tint:06X}"), ty::META, colors().soft)
                            .font_family(a.mono()),
                    ),
            )
            .child(flag(
                cx,
                "Ambient background",
                g.enabled,
                update(Glow {
                    enabled: !g.enabled,
                    ..g
                }),
            ))
            .child(setting(
                "Glow color",
                group()
                    .gap(px(space::MD))
                    .flex_wrap()
                    .child(swatches.flex_none())
                    .child(
                        group()
                            .flex_none()
                            .child(div().w(px(ui::HEX)).child(
                                Input::new(&self.settings.glow_hex).aria_label("Glow hex code"),
                            ))
                            .child(button(
                                cx,
                                "Apply",
                                "",
                                Act::Settings(Change::GlowHex),
                                false,
                            )),
                    ),
            ))
            .child(setting(
                "Intensity",
                group().children(
                    [
                        (Intensity::Low, "Low"),
                        (Intensity::Medium, "Medium"),
                        (Intensity::High, "High"),
                    ]
                    .map(|(intensity, label)| {
                        option(cx, label, a.with_glow(Glow { intensity, ..g }))
                    }),
                ),
            ))
            .child(rule())
            .child(flag(
                cx,
                "Animation",
                g.animate,
                update(Glow {
                    animate: !g.animate,
                    ..g
                }),
            ))
            .child(setting(
                "Animation speed",
                group().children(
                    [
                        (Speed::Slow, "Slow"),
                        (Speed::Steady, "Steady"),
                        (Speed::Brisk, "Brisk"),
                    ]
                    .map(|(speed, label)| option(cx, label, a.with_glow(Glow { speed, ..g }))),
                ),
            ))
            .child(txt(hint, ty::META, colors().soft))
    }

    fn palette_panel(&self, cx: &Cx) -> Div {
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
                    .child(swatches.flex_none())
                    .child(
                        group()
                            .flex_none()
                            .child(div().w(px(ui::HEX)).child(
                                Input::new(&self.settings.hex).aria_label("Accent hex code"),
                            ))
                            .child(button(cx, "Apply", "", Act::Settings(Change::Hex), false)),
                    ),
            )
            .child(txt(
                "The palette icon restores the theme accent. Custom shades adjust for readability.",
                ty::META,
                colors().soft,
            ))
    }
    fn typography_panel(&self, cx: &Cx) -> Div {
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
                        self.p.large,
                    )),
            )
            .child(setting(
                "Interface",
                group().children(
                    [
                        (
                            Style::Classic,
                            if a.modern() { "Geometric" } else { "Classic" },
                        ),
                        (Style::Studio, "Studio"),
                        (Style::Terminal, "Terminal"),
                    ]
                    .map(|(style, label)| option(cx, label, Appearance { style, ..a })),
                ),
            ))
            .child(setting(
                "Spacing",
                group().children(
                    [(false, "Comfortable"), (true, "Compact")]
                        .map(|(compact, label)| option(cx, label, Appearance { compact, ..a })),
                ),
            ))
            .child(setting(
                "Corners",
                group().children(
                    [
                        (Corners::Auto, "Theme"),
                        (Corners::Soft, "Rounded"),
                        (Corners::Square, "Square"),
                    ]
                    .map(|(corners, label)| option(cx, label, Appearance { corners, ..a })),
                ),
            ))
            .child(setting(
                "Lesson text",
                group().children(
                    [(false, "Sans"), (true, "Serif")]
                        .map(|(serif, label)| option(cx, label, Appearance { serif, ..a })),
                ),
            ))
            .child(setting(
                "Line height",
                group().children([135, 155, 180].map(|leading| {
                    option(cx, &format!("{leading}%"), Appearance { leading, ..a })
                })),
            ))
            .child(flag(cx, "Large lesson text", self.p.large, Act::Large))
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
    fn home_panel(&self, cx: &Cx) -> Div {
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
            .child(title("Dashboard", ty::SECTION))
            .child(preview)
            .child(setting(
                "Chapters",
                group().children(
                    [(1, "List"), (2, "Two columns"), (3, "Three columns")]
                        .map(|(chapters, label)| option(cx, label, Appearance { chapters, ..a })),
                ),
            ))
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
    pub(in crate::ui) fn guide_image(&self, crew: wisp::Crew) -> Arc<RenderImage> {
        let id = crew.selected;
        let mut portraits = self.settings.portraits.borrow_mut();
        if let Some((_, cached)) = portraits.iter().find(|(key, _)| *key == id) {
            cached.clone()
        } else {
            let image = wisp::portrait(crew, colors().accent);
            portraits.push((id, image.clone()));
            image
        }
    }
    fn guide_panel(&self, compact: bool, cx: &Cx) -> Div {
        let a = look();
        let c = colors();
        let current = a.crew.selected;
        let grid_gap = if compact { space::XS } else { space::SM };
        let card_padding = if compact { space::XXS } else { space::SM };
        let portrait = if compact {
            48.
        } else if viewport().width < 540. {
            70.
        } else {
            94.
        };
        let mut panel = col()
            .gap(px(grid_gap))
            .child(flag(
                cx,
                "Show workspace guide",
                a.wisp,
                change(Appearance { wisp: !a.wisp, ..a }),
            ))
            .child(txt(
                "Click to chat, ask for a lesson hint or take a tour. Drag to move.",
                ty::META,
                c.soft,
            ))
            .child(flag(
                cx,
                "Guide reply sounds",
                !a.guide_muted,
                change(Appearance {
                    guide_muted: !a.guide_muted,
                    ..a
                }),
            ));
        for line in wisp::Character::ALL.chunks(3) {
            let mut cards = row().gap(px(grid_gap));
            for &id in line {
                let crew = a.crew.pick(id);
                let selected = id == current;
                let image = self.guide_image(crew);
                cards = cards.child(
                    key_tap(cx, id.name(), change(Appearance { crew, ..a }))
                        .aria_selected(selected)
                        .flex()
                        .when(compact, |v| {
                            v.flex_row().justify_center().gap(px(space::XS))
                        })
                        .when(!compact, |v| v.flex_col())
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .rounded(px(a.corner(radius::CARD)))
                        .border_2()
                        .border_color(rgb(if selected { c.accent } else { c.edge }))
                        .bg(rgb(if selected { c.selected } else { c.panel }))
                        .hover(|v| v.border_color(rgb(c.accent)))
                        .when(compact, |v| v.py(px(card_padding)))
                        .when(!compact, |v| v.pb(px(card_padding)))
                        .child(gpui::img(image).size(px(portrait)))
                        .child(
                            row()
                                .gap(px(space::XS))
                                .child(
                                    txt(id.name(), ty::CONTROL, c.ink)
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .when(selected, |v| {
                                    v.child(icon("circle-check", mark::SMALL, c.accent))
                                }),
                        ),
                );
            }
            panel = panel.child(cards);
        }
        panel
            .child(rule())
            .child(
                txt(format!("{} color", current.part()), ty::BODY, c.ink)
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(self.guide_palette(cx, None))
    }
    pub(in crate::ui) fn guide_palette(&self, cx: &Cx, preview: Option<wisp::Crew>) -> Div {
        let a = look();
        let crew = preview.unwrap_or(a.crew);
        let dye = |color| {
            if preview.is_some() {
                return Act::Chat(wisp::Choice::Tint(color));
            }
            change(Appearance {
                crew: a.crew.dyed(color),
                ..a
            })
        };
        let mut palette = row().flex_wrap().gap(px(space::XS)).child(key_chip(
            cx,
            "Original",
            crew.dye().is_none(),
            dye(None),
        ));
        for (name, color) in ui::GUIDE_DYES {
            let swatch = swatch(
                cx,
                name.into(),
                color,
                crew.dye() == Some(color),
                false,
                dye(Some(color)),
            );
            #[cfg(feature = "visual-tests")]
            let swatch = smoke::companion::probe(swatch, name);
            palette = palette.child(swatch);
        }
        palette
    }
    fn workspace_panel(&self, cx: &Cx) -> Div {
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
            .child(title("Workspace", ty::SECTION))
            .map(|panel| {
                #[cfg(target_os = "macos")]
                if let Some(updater) = cx.try_global::<updates::Updates>() {
                    let (checks, downloads) = updater.preferences();
                    return panel.child(
                        material::surface(col(), Level::Well)
                            .rounded(px(look().corner(14.)))
                            .p(px(12.))
                            .gap(px(8.))
                            .child(setting(
                                concat!("Hall Pass ", env!("CARGO_PKG_VERSION")),
                                button(
                                    cx,
                                    "Check for Updates…",
                                    "",
                                    Act::Settings(Change::CheckUpdates),
                                    false,
                                ),
                            ))
                            .child(flag(
                                cx,
                                "Check automatically",
                                checks,
                                Act::Settings(Change::AutomaticChecks(!checks)),
                            ))
                            .when(checks, |panel| {
                                panel.child(flag(
                                    cx,
                                    "Download and install on quit",
                                    downloads,
                                    Act::Settings(Change::AutomaticDownloads(!downloads)),
                                ))
                            }),
                    );
                }
                panel
            })
            .child(
                material::surface(col(), Level::Well)
                    .rounded(px(look().corner(14.)))
                    .p(px(12.))
                    .gap(px(6.))
                    .child(txt("Interface plugins", ty::META, colors().soft))
                    .child(setting(
                        "Workspace guide",
                        button(
                            cx,
                            if a.wisp {
                                a.crew.selected.name()
                            } else {
                                "Off"
                            },
                            "sparkles",
                            Act::Settings(Change::Tab(5)),
                            false,
                        ),
                    ))
                    .child(setting(
                        "Study music",
                        button(
                            cx,
                            if self.plugins.music {
                                "Uninstall"
                            } else {
                                "Install"
                            },
                            if self.plugins.music { "minus" } else { "plus" },
                            Act::Settings(Change::InstallMusic(!self.plugins.music)),
                            false,
                        ),
                    ))
                    .child(txt(
                        "Control music and browse playlists. Uninstalling keeps your pinned links.",
                        ty::META,
                        colors().soft,
                    )),
            )
            .child(sample)
            .child(setting(
                "Reading width",
                group().children([42, 49, 56].map(|reading| {
                    option(cx, &format!("{reading}%"), Appearance { reading, ..a })
                })),
            ))
            .child(setting(
                "Assignment pane",
                group().children(
                    [(false, "Right"), (true, "Left")]
                        .map(|(reverse, label)| option(cx, label, Appearance { reverse, ..a })),
                ),
            ))
            .child(setting(
                "Code editor",
                group().children(
                    [13, 14, 16, 18].map(|editor| {
                        option(cx, &format!("{editor} px"), Appearance { editor, ..a })
                    }),
                ),
            ))
            .child(rule())
            .child(
                col()
                    .gap(px(space::TINY))
                    .child(flag(
                        cx,
                        "Open first principles by default",
                        a.primers,
                        change(Appearance {
                            primers: !a.primers,
                            ..a
                        }),
                    ))
                    .child(txt(
                        "Show the extra worked example when a lesson includes one.",
                        ty::META,
                        colors().soft,
                    )),
            )
            .child(flag(cx, "Reduce motion", self.p.reduce_motion, Act::Motion))
    }
    pub(in crate::ui) fn settings_panel(&self, phase: f32, cx: &Cx) -> Div {
        let close = Act::Settings(Change::Toggle);
        let view = viewport();
        let compact_chrome = compact_viewport();
        let margin = if compact_chrome { space::XS } else { space::SM };
        let width = ui::WIDTH.min(view.width - 2. * margin);
        let height = ui::HEIGHT.min(view.height - 2. * margin);
        // Reserve room for a complete palette row before adding a sidebar.
        let top_tabs = width < 790.;
        let dense_tabs = top_tabs && width < 600.;
        let compact = compact_chrome || dense_tabs;
        let inset = if compact {
            space::SM
        } else if top_tabs {
            space::MD
        } else {
            space::XL
        };
        let show_shortcuts = width >= 620.;
        let shortcut = if cfg!(target_os = "macos") {
            "⌘ ,   Settings"
        } else {
            "Ctrl ,   Settings"
        };
        let heading = row()
            .items_center()
            .gap(px(space::XS))
            .when(!top_tabs, |v| v.py(px(space::SM)))
            .child(artwork::brand(mark::BRAND))
            .child(title("Settings", ty::CARD_TITLE))
            .when(top_tabs && show_shortcuts, |v| {
                v.child(div().flex_1())
                    .child(txt(shortcut, ty::META, colors().soft))
                    .child(txt("Esc   Close", ty::META, colors().soft))
            });
        let mut nav = col()
            .flex_none()
            .when(!top_tabs, |v| v.w(px(ui::SIDEBAR)))
            .bg(material::fill(Level::Frame))
            .px(px(if top_tabs { space::XS } else { space::MD }))
            .py(px(if dense_tabs {
                space::XXS
            } else if top_tabs {
                space::XS
            } else {
                space::MD
            }))
            .gap(px(if dense_tabs { space::XXS } else { space::XS }))
            .child(heading);
        let entries = [
            ("palette", "Colors"),
            ("type", "Type & layout"),
            ("panels-top-left", "Workspace"),
            ("layout-dashboard", "Dashboard"),
            ("orbit", "Ambient"),
            ("sparkles", "Guide"),
            ("message-circle", "Chat"),
        ];
        let tab_button = |i: usize, symbol: &'static str, name: &'static str| {
            let active = self.settings.tab == i;
            let name = if !dense_tabs && width < 640. {
                match i {
                    1 => "Type",
                    2 if width < 470. => "Work",
                    3 => "Home",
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
            key_tap(cx, name, Act::Settings(Change::Tab(i)))
                .aria_selected(active)
                .flex()
                .items_center()
                .gap(px(space::XS))
                .when(dense_tabs, |v| {
                    v.flex_1()
                        .min_w_0()
                        .justify_center()
                        .px(px(space::XXS))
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
                .child(txt(name, ty::CONTROL, color).font_weight(FontWeight::SEMIBOLD))
        };
        let mut tabs = if dense_tabs {
            col().gap(px(space::XXS))
        } else if top_tabs {
            row().gap(px(space::TINY))
        } else {
            col().gap(px(space::XS))
        };
        if dense_tabs {
            for (row_index, line) in entries.chunks(4).enumerate() {
                let mut tab_row = row().gap(px(space::XXS));
                for (offset, &(symbol, name)) in line.iter().enumerate() {
                    tab_row = tab_row.child(tab_button(row_index * 4 + offset, symbol, name));
                }
                for _ in line.len()..4 {
                    tab_row = tab_row.child(div().flex_1().min_w_0());
                }
                tabs = tabs.child(tab_row);
            }
        } else {
            for (i, (symbol, name)) in entries.into_iter().enumerate() {
                tabs = tabs.child(tab_button(i, symbol, name));
            }
        }
        nav = nav.child(tabs).when(!top_tabs, |v| {
            v.child(div().flex_1())
                .child(txt(shortcut, ty::META, colors().soft))
                .child(txt("Esc   Close", ty::META, colors().soft))
        });
        let pane = match self.settings.tab {
            1 => self.typography_panel(cx),
            2 => self.workspace_panel(cx),
            3 => self.home_panel(cx),
            AMBIENT_TAB => self.ambient_panel(phase, cx),
            5 => self.guide_panel(height < 540., cx),
            CHAT_TAB => self.chat.agent_settings(cx),
            _ => self.palette_panel(cx),
        };
        let status = if !self.settings.error.is_empty() {
            txt(self.settings.error.clone(), ty::META, colors().red)
        } else if self.read_error || self.save_error {
            txt("Profile changes could not be saved", ty::META, colors().red)
        } else {
            txt(
                if compact {
                    "Saved"
                } else {
                    "Saved on this device"
                },
                ty::META,
                colors().soft,
            )
        };
        let scroll_bottom = inset + if compact { space::LG } else { space::MD };
        let fade_panel = colors().panel & 0x00ff_ffff;
        let body = col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(
                        col()
                            .flex_1()
                            .min_h_0()
                            .child(pane.p(px(inset)).pb(px(scroll_bottom)).flex_none())
                            .overflow_y_scrollbar()
                            .id(("settings-scroll", self.settings.tab)),
                    )
                    .when(compact, |v| {
                        v.child(
                            col()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .h(px(30.))
                                .children([0x00, 0x24, 0x54, 0x84, 0xb4, 0xdc].map(|alpha| {
                                    div().flex_1().bg(rgba((fade_panel << 8) | alpha))
                                })),
                        )
                    }),
            )
            .child(rule())
            .child(
                row()
                    .flex_none()
                    .py(px(if compact {
                        space::XXS
                    } else if top_tabs {
                        space::XS
                    } else {
                        space::SM
                    }))
                    .px(px(inset))
                    .gap(px(if top_tabs { space::XS } else { space::MD }))
                    .child(button(
                        cx,
                        "Reset defaults",
                        "rotate-ccw",
                        Act::Settings(Change::Reset),
                        false,
                    ))
                    .child(status.flex_1().min_w_0())
                    .child(button(cx, "Done", "check", close.clone(), true)),
            );
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .when(look().modern(), |v| v.font_family(ty::SANS))
            .track_focus(&self.settings.focus)
            .on_action(
                cx.listener(|s, _: &OpenSettings, w, cx| {
                    s.act(Act::Settings(Change::Toggle), w, cx)
                }),
            )
            .key_context("Appearance")
            .on_action(cx.listener(|s, _: &CloseSettings, w, cx| {
                s.act(Act::Settings(Change::Toggle), w, cx)
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(rgba(if look().modern() { DARK_SCRIM } else { SCRIM }))
                    .id("dismiss-settings")
                    .on_click(cx.listener(move |s, _, w, cx| s.act(close.clone(), w, cx))),
            )
            .child(
                div()
                    .flex()
                    .relative()
                    .occlude()
                    .tab_group()
                    .w(px(width))
                    .h(px(height))
                    .when(top_tabs, |v| v.flex_col())
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(colors().strong_edge))
                    .rounded(px(look().corner(radius::CARD)))
                    .bg(material::fill(Level::Floating))
                    .shadow(vec![material::shade(12., 38., -4., 185)])
                    .text_color(rgb(colors().ink))
                    .text_size(px(ty::BODY as f32))
                    .child(nav)
                    .child(body),
            )
    }
}
