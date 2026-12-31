use super::{controls::*, *};
use tokens::settings as ui;

impl Hall {
    fn ambient_panel(&self, light: Option<Div>, cx: &Cx) -> Div {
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
                    .when(!cfg!(target_os = "macos"), |v| {
                        v.child(button(
                            cx,
                            "Reset background",
                            "rotate-ccw",
                            update(default),
                            false,
                        ))
                    }),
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
                    .children(light)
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
            .child(choices(
                cx,
                "Intensity",
                [
                    (Intensity::Low, "Low"),
                    (Intensity::Medium, "Medium"),
                    (Intensity::High, "High"),
                ]
                .map(|(intensity, label)| (label, a.with_glow(Glow { intensity, ..g }))),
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
            .child(choices(
                cx,
                "Animation speed",
                [
                    (Speed::Slow, "Slow"),
                    (Speed::Steady, "Steady"),
                    (Speed::Brisk, "Brisk"),
                ]
                .map(|(speed, label)| (label, a.with_glow(Glow { speed, ..g }))),
            ))
            .child(txt(hint, ty::META, colors().soft))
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
                if cfg!(target_os = "ios") {
                    "Tap your guide to chat, ask for a lesson hint or take a tour."
                } else {
                    "Click to chat, ask for a lesson hint or take a tour. Drag to move."
                },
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
                let card = key_tap(cx, id.name(), change(Appearance { crew, ..a }));
                #[cfg(feature = "visual-tests")]
                let card = smoke::companion::probe(card, id.name());
                cards = cards.child(
                    card.aria_selected(selected)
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
        let original = key_chip(cx, "Original", crew.dye().is_none(), dye(None));
        #[cfg(feature = "visual-tests")]
        let original = smoke::companion::probe(original, "Original");
        let mut palette = row().flex_wrap().gap(px(space::XS)).child(original);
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
    #[cfg(target_os = "macos")]
    fn shortcuts_panel(&self, narrow: bool) -> Div {
        let group = |name: &'static str, shortcuts: &[(&'static str, &'static str)]| {
            card()
                .px(px(space::MD))
                .py(px(space::SM))
                .gap(px(space::XS))
                .child(title(name, ty::CARD_TITLE))
                .children(shortcuts.iter().map(|&(label, keys)| {
                    row()
                        .justify_between()
                        .gap(px(space::XS))
                        .child(txt(label, ty::CONTROL, colors().ink))
                        .child(
                            row()
                                .gap(px(3.))
                                .children(keys.split_whitespace().map(|key| {
                                    gpui_component::kbd::Kbd::label(key)
                                        .outline()
                                        .px(px(space::XS))
                                        .py(px(4.))
                                        .text_color(rgb(colors().ink))
                                })),
                        )
                }))
        };
        let navigation = group(
            "Navigation",
            &[
                ("Search Hall Pass", "⌘ K"),
                ("Search list or Guide", "⌘ F"),
                ("Back", "⌘ ["),
                ("Forward", "⌘ ]"),
                ("Toggle sidebar", "⌥ ⌘ S"),
            ],
        );
        let settings = group(
            "Settings",
            &[
                ("Open or close", "⌘ ,"),
                ("Go to tab", "⌘ 1–8"),
                ("Next tab", "⌃ Tab"),
                ("Previous tab", "⌃ ⇧ Tab"),
                ("Undo last change", "⌘ Z"),
                ("Close", "Esc"),
            ],
        );
        let browsing = if narrow {
            col().child(navigation).child(settings)
        } else {
            row()
                .items_stretch()
                .child(navigation.flex_1())
                .child(settings.flex_1())
        };
        col()
            .gap(px(space::SM))
            .child(title("Keyboard shortcuts", ty::SECTION))
            .child(browsing.gap(px(space::SM)))
            .child(group(
                "Lessons",
                &[
                    ("Open lesson notes", "⇧ ⌘ N"),
                    ("Switch focused tabs", "← →"),
                    ("First or last tab", "Home End"),
                    ("Run a check", "⌘ Return"),
                    ("Submit answer", "⇧ ⌘ Return"),
                ],
            ))
            .child(group(
                "Study music",
                &[
                    ("Previous or next track", "← →"),
                    ("Play or pause with panel focused", "Space"),
                ],
            ))
    }

    fn workspace_panel(&self, cx: &Cx) -> Div {
        #[cfg(target_os = "macos")]
        let system_reduced = ambient::system_reduced();
        #[cfg(not(target_os = "macos"))]
        let system_reduced = false;
        let a = look();
        let compact = compact_viewport();
        col()
            .gap(px(if compact { space::MD } else { space::LG }))
            .child(title("Workspace", ty::SECTION))
            .when(cfg!(target_os = "macos"), |v| {
                v.child(material::surface(col(), Level::Well)
                    .rounded(px(look().corner(14.))).p(px(12.)).gap(px(space::XS))
                    .child(flag(cx, "Reduce motion", self.p.reduce_motion, Act::Motion))
                    .child(txt(if system_reduced {
                        "Reduce Motion is also on in macOS. Animations stay off while it’s enabled."
                    } else {
                        "Limit transitions, Guide animations and background movement."
                    }, ty::META, colors().soft)))
            })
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
                    .child(txt("Study tools", ty::META, colors().soft))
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
                        if cfg!(target_os = "ios") {
                            "Open Apple Music or Spotify and pin Spotify playlists on this device."
                        } else {
                            "Control music and browse playlists. Uninstalling keeps your pinned links."
                        },
                        ty::META,
                        colors().soft,
                    )),
            )
            .child(workspace_layout(cx))
            .child(rule())
            .child(
                col()
                    .gap(px(space::TINY))
                    .child(flag(
                        cx,
                        "Show extra examples by default",
                        a.primers,
                        change(Appearance {
                            primers: !a.primers,
                            ..a
                        }),
                    ))
                    .child(txt(
                        "Opens the worked example in lessons that include one.",
                        ty::META,
                        colors().soft,
                    )),
            )
            .when(!cfg!(target_os = "macos"), |v| v.child(flag(cx, "Reduce motion", self.p.reduce_motion, Act::Motion)))
    }
    pub(in crate::ui) fn settings_panel(&self, light: Option<Div>, cx: &Cx) -> Div {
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
        let show_shortcuts = !cfg!(target_os = "ios") && width >= 620.;
        let shortcut = if cfg!(target_os = "macos") {
            "⌘1–8   Switch tabs"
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
        let mut sections = Some(settings_tabs(cx, self.settings.tab, width, top_tabs));
        let heading = heading.when(cfg!(target_os = "macos") && dense_tabs, |v| {
            v.child(div().flex_1()).children(sections.take())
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
        nav = nav.children(sections);
        nav = nav.when(!top_tabs && show_shortcuts, |v| {
            v.child(div().flex_1())
                .child(txt(shortcut, ty::META, colors().soft))
                .child(txt("Esc   Close", ty::META, colors().soft))
        });
        let pane = match self.settings.tab {
            1 => typography_panel(self.p.large, cx),
            2 => self.workspace_panel(cx),
            3 => home_panel(cx),
            AMBIENT_TAB => self.ambient_panel(light, cx),
            5 => self.guide_panel(height < 540., cx),
            #[cfg(target_os = "macos")]
            CHAT_TAB => col()
                .gap(px(space::SM))
                .child(title("Chat", ty::SECTION))
                .child(self.chat.agent_settings(cx)),
            #[cfg(not(target_os = "macos"))]
            CHAT_TAB => self.chat.agent_settings(cx),
            #[cfg(target_os = "macos")]
            KEYS_TAB => self.shortcuts_panel(dense_tabs),
            _ => palette_panel(&self.settings.hex, cx),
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
        #[cfg(target_os = "macos")]
        let reset = if self.settings.tab == KEYS_TAB {
            row()
        } else if self.settings.tab == CHAT_TAB {
            row().child(button(
                cx,
                "Reset provider",
                "rotate-ccw",
                Act::Settings(Change::Reset),
                false,
            ))
        } else {
            let label = match self.settings.tab {
                0 => "Reset colors",
                1 => "Reset type & layout",
                2 => "Reset workspace",
                3 => "Reset home",
                4 => "Reset background",
                _ => "Reset guide",
            };
            let reset = button(
                cx,
                if compact { "Reset tab" } else { label },
                "rotate-ccw",
                Act::Settings(Change::ResetSection),
                false,
            );
            #[cfg(feature = "visual-tests")]
            let reset = smoke::companion::probe(reset, "reset-settings-tab");
            row()
                .gap(px(space::XS))
                .child(reset)
                .when(self.settings.undo.is_some(), |v| {
                    v.child(button(
                        cx,
                        "Undo",
                        "undo-2",
                        Act::Settings(Change::UndoSection),
                        false,
                    ))
                })
        };
        #[cfg(not(target_os = "macos"))]
        let reset = row().child(button(
            cx,
            "Reset defaults",
            "rotate-ccw",
            Act::Settings(Change::Reset),
            false,
        ));
        let footer_y = if compact {
            space::XXS
        } else if top_tabs {
            space::XS
        } else {
            space::SM
        };
        let footer_height = layout::ACTION + 2. * footer_y + 1.;
        let scroll_bottom = footer_height + inset + if compact { space::TINY } else { space::XXS };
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
                            .child(material::reveal(
                                ("settings-pane", self.settings.tab),
                                pane.p(px(inset)).pb(px(scroll_bottom)).flex_none(),
                            ))
                            .map(|v| {
                                shared::scroll_pane(v, ("settings-scroll", self.settings.tab))
                            }),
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
                    .py(px(footer_y))
                    .px(px(inset))
                    .gap(px(if top_tabs { space::XS } else { space::MD }))
                    .child(reset)
                    .map(|v| {
                        #[cfg(target_os = "macos")]
                        if self.settings.tab == KEYS_TAB
                            || (self.settings.tab == CHAT_TAB && self.chat.provider_save_failed())
                        {
                            return v.child(div().flex_1());
                        }
                        v.child(status.flex_1().min_w_0())
                    })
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
            .map(|view| {
                #[cfg(target_os = "macos")]
                let view = view.capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                    let command = Modifiers {
                        platform: true,
                        ..Default::default()
                    };
                    let modifiers = e.keystroke.modifiers;
                    let cycle = Modifiers {
                        control: true,
                        shift: modifiers.shift,
                        ..Default::default()
                    };
                    let change = match e.keystroke.key.as_str() {
                        "tab" if modifiers == cycle => {
                            let step = if modifiers.shift { KEYS_TAB } else { 1 };
                            Change::Tab((s.settings.tab + step) % (KEYS_TAB + 1))
                        }
                        _ if modifiers != command => return,
                        "z" if s.settings.undo.is_some()
                            && !s.settings.hex.read(cx).focus_handle(cx).is_focused(w)
                            && !s.settings.glow_hex.read(cx).focus_handle(cx).is_focused(w) =>
                        {
                            Change::UndoSection
                        }
                        key => {
                            let Ok(number @ 1..=8) = key.parse::<usize>() else {
                                return;
                            };
                            Change::Tab(number - 1)
                        }
                    };
                    w.prevent_default();
                    cx.stop_propagation();
                    if !e.is_held {
                        s.act(Act::Settings(change), w, cx);
                    }
                }));
                view
            })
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
