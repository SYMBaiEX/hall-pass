use super::*;

fn act(control: Control) -> Act {
    Act::Settings(appearance::Change::Agent(control))
}
fn selector(
    cx: &Cx,
    id: &'static str,
    title: &'static str,
    items: Vec<(String, bool, Act)>,
) -> Div {
    let label = txt(title, ty::BODY, colors().ink).font_weight(FontWeight::SEMIBOLD);
    if cfg!(target_os = "macos") {
        let value = items.iter().find(|(_, selected, _)| *selected).map_or_else(
            || format!("Choose {}", title.to_lowercase()),
            |item| item.0.clone(),
        );
        let control = action_menu(cx, id, value, items);
        #[cfg(feature = "visual-tests")]
        let control = smoke::companion::probe(div().id(title).child(control), title);
        row()
            .justify_between()
            .flex_wrap()
            .gap(px(space::XS))
            .child(label)
            .child(control)
    } else {
        let mut choices = row().gap(px(space::XS)).flex_wrap();
        for (name, selected, action) in items {
            choices = choices.child(key_chip(cx, &name, selected, action));
        }
        col().gap(px(space::XS)).child(label).child(choices)
    }
}

impl Chat {
    #[cfg(target_os = "macos")]
    pub(in crate::ui) fn discover_providers(&mut self) {
        if !offline() {
            self.agent.installed = native::installed();
        }
    }

    #[cfg(target_os = "macos")]
    pub(in crate::ui) fn provider_save_failed(&self) -> bool {
        self.agent.save_error
    }

    pub(in crate::ui) fn agent_settings(&self, cx: &Cx) -> Div {
        let c = colors();
        let a = &self.agent;
        let remote = a.remote();
        let mut providers = vec![("On device".into(), !remote, act(Control::Local))];
        for (i, b) in BACKENDS.iter().enumerate().filter(|(_, b)| b.enabled()) {
            #[cfg(target_os = "macos")]
            if matches!(b.id, "ollama" | "lmstudio")
                && b.id != a.prefs.provider
                && !a.installed.iter().any(|(id, _)| *id == b.id)
            {
                continue;
            }
            providers.push((
                b.label.into(),
                b.id == a.prefs.provider,
                act(Control::Connect(i)),
            ));
        }
        let info = if !remote && !offline() {
            "Practice with built-in questions and hints. Your messages stay on this device."
        } else if offline() {
            "Offline mode is on. Your guide uses local replies."
        } else if a.prefs.provider != "codex" {
            "Your server receives your message and up to three earlier exchanges with this provider. Check where your server runs the model. Lesson tools require Codex."
        } else {
            "ChatGPT uses your Codex account. It receives messages, your guide’s name, page or lesson ID, and requested lesson details or progress. Reopening a chat can include excerpts from three earlier AI exchanges."
        };
        let mut result = col()
            .when(cfg!(target_os = "macos"), |v| {
                material::surface(v, Level::Panel)
                    .p(px(space::MD))
                    .rounded(px(look().corner(radius::CARD)))
                    .flex_none()
            })
            .gap(px(space::SM))
            .child(selector(cx, "guide-provider", "Chat provider", providers))
            .child(txt(info, ty::META, c.soft))
            .when(a.save_error, |v| {
                v.child(txt(
                    "Provider preferences could not be saved.",
                    ty::META,
                    c.red,
                ))
            });
        #[cfg(target_os = "macos")]
        if !offline() {
            let mut supported = Vec::new();
            let mut other = Vec::new();
            for &(id, name) in &a.installed {
                if BACKENDS.iter().any(|b| b.id == id) {
                    supported.push(name);
                } else {
                    other.push(name);
                }
            }
            let note = if supported.is_empty() {
                "Install Codex, Ollama or LM Studio to connect a model.".into()
            } else {
                format!("Found on this Mac  ·  {}", supported.join(", "))
            };
            result = result.child(txt(note, ty::META, c.soft));
            if !other.is_empty() {
                result = result.child(txt(
                    format!(
                        "{} installed. Guide can’t connect to {} yet.",
                        other.join(" and "),
                        if other.len() > 1 {
                            "these apps"
                        } else {
                            "this app"
                        }
                    ),
                    ty::META,
                    c.soft,
                ));
            }
        }
        if !remote {
            return result;
        }
        result = result.child(
            row()
                .gap(px(space::XS))
                .child(
                    txt(a.status().to_owned(), ty::META, c.ink)
                        .flex_1()
                        .min_w_0()
                        .id("account-state")
                        .role(Role::Status),
                )
                .when(a.busy(), |v| {
                    v.child(key_button(cx, "Stop", "square", act(Control::Stop), false))
                })
                .when(!a.busy(), |v| {
                    v.child(if a.signed_out {
                        key_button(
                            cx,
                            "Sign in with ChatGPT",
                            "arrow-up-right",
                            act(Control::Login),
                            true,
                        )
                    } else {
                        key_chip(
                            cx,
                            "Refresh",
                            false,
                            act(Control::Connect(
                                BACKENDS
                                    .iter()
                                    .position(|b| b.id == a.prefs.provider)
                                    .unwrap_or_default(),
                            )),
                        )
                    })
                }),
        );
        if a.models.is_empty() {
            return result;
        }
        let models = a
            .models
            .iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    m.label.clone(),
                    m.id == a.prefs.model,
                    act(Control::Model(i)),
                )
            })
            .collect();
        result = result
            .child(rule())
            .child(selector(cx, "guide-model", "Model", models));
        if let Some(m) = a.models.iter().find(|m| m.id == a.prefs.model)
            && !m.efforts.is_empty()
        {
            let efforts = m
                .efforts
                .iter()
                .enumerate()
                .map(|(i, e)| (e.clone(), *e == a.prefs.effort, act(Control::Effort(i))))
                .collect();
            result = result
                .child(rule())
                .child(selector(cx, "guide-effort", "Reasoning effort", efforts))
                .child(txt(
                    "Higher effort gives your guide more time to think through a question.",
                    ty::META,
                    c.soft,
                ));
        }
        result
    }
    pub(in crate::ui::wisp::chat) fn provider_status(&self) -> &str {
        if self.agent.remote() {
            self.agent.status()
        } else {
            self.provider.status()
        }
    }
    pub(in crate::ui::wisp::chat) fn compose_panel(
        &self,
        cx: &Cx,
        name: &str,
        compact: bool,
        floating: bool,
    ) -> Div {
        let a = &self.agent;
        let c = colors();
        let label = if a.remote() {
            a.models.iter().find(|m| m.id == a.prefs.model).map_or_else(
                || a.backend().map_or("On device", |b| b.label).into(),
                |m| {
                    if a.prefs.effort.is_empty() {
                        m.label.clone()
                    } else {
                        format!("{}  ·  {}", m.label, a.prefs.effort)
                    }
                },
            )
        } else {
            "On device".into()
        };
        let button = key_tap(
            cx,
            format!("Chat settings, {label}"),
            act(Control::Settings),
        )
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(space::XXS))
        .rounded(px(look().corner(radius::CONTROL)))
        .px(px(space::XS))
        .py(px(space::XXS))
        .hover(|v| v.bg(rgb(c.hover)))
        .child(icon("sparkles", mark::SMALL, c.accent))
        .child(txt(label, ty::META, c.ink).min_w_0().truncate())
        .child(icon("settings", mark::SMALL, c.soft));
        #[cfg(feature = "visual-tests")]
        let button = smoke::companion::probe(button, "Chat settings");
        // The floating chat owns the accessibility tree. A keyboard in
        // landscape leaves no header and the study bar is outside the dialog.
        let button = if cfg!(target_os = "ios") && floating && viewport().editing_landscape() {
            interactive("guide-hide-keyboard", "Hide keyboard")
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(60.))
                .min_h(px(44.))
                .child(txt("Done", ty::CONTROL, c.ink).font_weight(FontWeight::SEMIBOLD))
                .on_click(cx.listener(|s, _, w, cx| {
                    w.focus(&s.focus, cx);
                    w.dismiss_virtual_keyboard();
                }))
        } else {
            button
        };
        let (label, symbol, action) = if a.busy() {
            ("Stop", "square", act(Control::Stop))
        } else if a.remote() && !a.ready() {
            (
                if a.models.is_empty() {
                    "Connect"
                } else {
                    "Select model"
                },
                "arrow-up-right",
                act(Control::Settings),
            )
        } else {
            ("Send", "arrow-up", Act::Chat(Submit))
        };
        self.composer_view(cx, name, compact, button, (label, symbol, action))
    }
}
impl Agent {
    pub(in crate::ui::wisp::chat) fn failed(&self) -> bool {
        self.failed && self.pending.is_some()
    }
    pub(in crate::ui::wisp::chat) fn footer(&self, cx: &Cx) -> Div {
        row()
            .flex_none()
            .gap(px(space::XS))
            .child(
                txt(self.status, ty::META, colors().ink)
                    .min_w_0()
                    .flex_1()
                    .id("guide-issue")
                    .role(Role::Status),
            )
            .child(key_chip(cx, "Retry", false, act(Control::Retry)))
            .child(key_chip(cx, "Dismiss", false, act(Control::Stop)))
    }
}

impl Hall {
    pub(in crate::ui::wisp::chat) fn reply_frame(&self, turn: &Turn, compact: bool) -> Div {
        let c = colors();
        col()
            .min_w_0()
            .flex_none()
            .gap(px(space::SM))
            .when(!compact, |v| {
                v.child(
                    row()
                        .gap(px(space::XS))
                        .when(cfg!(target_os = "macos"), |v| {
                            v.child(img(self.guide_image(look().crew)).size(px(26.)).flex_none())
                        })
                        .when(!cfg!(target_os = "macos"), |v| {
                            v.child(icon("sparkles", mark::SMALL, c.accent))
                        })
                        .child(
                            txt(
                                self.chat.name(look().crew.selected).to_owned(),
                                ty::CONTROL,
                                c.ink,
                            )
                            .font_weight(FontWeight::SEMIBOLD),
                        )
                        .when_some(turn.sent_at, |v, at| {
                            let local = at.with_timezone(&chrono::Local);
                            let format = if local.date_naive() == chrono::Local::now().date_naive()
                            {
                                "%H:%M"
                            } else {
                                "%b %-d, %H:%M"
                            };
                            v.child(txt(local.format(format).to_string(), ty::META, c.soft))
                        }),
                )
            })
    }
    pub(in crate::ui::wisp::chat) fn rich_reply(&self, cx: &Cx, turn: &Turn, compact: bool) -> Div {
        let c = colors();
        let mut reply = self
            .reply_frame(turn, compact)
            .child(reader::guide_layout(&turn.reply, self.p.large).0);
        let mut prompts = row().gap(px(space::XS)).flex_wrap();
        let mut has_prompt = false;
        // Re-resolve saved references. A course may have been removed or
        // completed since the reply was received.
        for offer in turn.offers.iter().take(3) {
            let prerequisite;
            let offer = if offer.kind == "lesson"
                && let Some((m, l)) = self.lib.prerequisite(&self.p, &offer.value, self.p.in_plan)
            {
                prerequisite = dialogue::Offer {
                    kind: "lesson".into(),
                    value: m.uid(l),
                };
                &prerequisite
            } else {
                offer
            };
            let Some((label, action)) = tools::action(&self.lib, &offer.kind, &offer.value) else {
                continue;
            };
            let button = key_tap(cx, label.clone(), action);
            if offer.kind == "follow_up" {
                has_prompt = true;
                #[cfg(feature = "visual-tests")]
                let button = smoke::companion::probe(button, "Draft follow-up");
                prompts = prompts.child(
                    button
                        .flex()
                        .items_center()
                        .min_w_0()
                        .gap(px(space::XXS))
                        .px(px(space::SM))
                        .py(px(space::XS))
                        .rounded(px(look().corner(radius::CARD)))
                        .border_1()
                        .border_color(rgb(c.edge))
                        .hover(|v| v.bg(rgb(c.hover)))
                        .tooltip(|w, cx| {
                            gpui_component::tooltip::Tooltip::new("Draft this follow-up")
                                .build(w, cx)
                        })
                        .child(icon("corner-down-right", mark::SMALL, c.accent))
                        .child(txt(label, ty::CONTROL, c.ink).min_w_0()),
                );
                continue;
            }
            #[cfg(feature = "visual-tests")]
            let button = smoke::companion::probe(button, "Guide action");
            let (symbol, title, detail, verb) = match action_details(self, offer) {
                Some(details) => details,
                None => ("sparkles", label, String::new(), ""),
            };
            reply = reply.child(
                button
                    .flex()
                    .items_center()
                    .gap(px(space::SM))
                    .min_w_0()
                    .p(px(space::SM))
                    .bg(material::fill(Level::Tile))
                    .border_1()
                    .border_color(rgb(c.edge))
                    .rounded(px(look().corner(radius::CARD)))
                    .hover(|v| v.bg(rgb(c.hover)).border_color(rgb(c.accent)))
                    .child(
                        row()
                            .justify_center()
                            .flex_none()
                            .size(px(if compact { 32. } else { 40. }))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .bg(rgb(c.selected))
                            .child(icon(symbol, mark::LARGE, c.accent)),
                    )
                    .child(
                        col()
                            .gap(px(space::TINY))
                            .min_w_0()
                            .flex_1()
                            .child(txt(title, ty::BODY, c.ink).font_weight(FontWeight::SEMIBOLD))
                            .when(!detail.is_empty(), |v| {
                                v.child(txt(detail, ty::META, c.soft).truncate())
                            }),
                    )
                    .when(
                        !compact && viewport().inner() >= 975. && !verb.is_empty(),
                        |v| {
                            v.child(
                                txt(verb, ty::CONTROL, c.accent).font_weight(FontWeight::SEMIBOLD),
                            )
                        },
                    )
                    .child(icon("arrow-right", mark::MEDIUM, c.accent)),
            );
        }
        reply.child(Chat::reply_actions(cx, turn).when(has_prompt, |v| v.child(prompts)))
    }
}

impl Chat {
    pub(in crate::ui::wisp::chat) fn reply_actions(cx: &Cx, turn: &Turn) -> Div {
        use gpui_component::clipboard::Clipboard;
        let c = colors();
        row()
            .gap(px(space::SM))
            .child(
                Clipboard::new(("copy-guide", next_id()))
                    .accessibility_label("Copy reply")
                    .tooltip("Copy reply")
                    .value(SharedString::from(turn.reply.clone())),
            )
            .child(
                key_tap(
                    cx,
                    "Edit question in composer",
                    Act::GuideDraft(turn.question.clone()),
                )
                .flex()
                .items_center()
                .gap(px(space::TINY))
                .p(px(space::TINY))
                .rounded(px(look().corner(radius::CONTROL)))
                .hover(|v| v.bg(rgb(c.hover)))
                .child(icon("pencil", mark::SMALL, c.soft))
                .tooltip(|w, cx| {
                    gpui_component::tooltip::Tooltip::new("Edit question in composer").build(w, cx)
                }),
            )
    }
}

fn action_details(
    hall: &Hall,
    offer: &dialogue::Offer,
) -> Option<(&'static str, String, String, &'static str)> {
    let key = &offer.value;
    Some(match offer.kind.as_str() {
        "lesson" => {
            let (m, course, _, lesson) = hall.lib.lookup(key)?;
            let verb = if hall.p.done(m, lesson) {
                "Review"
            } else {
                "Open"
            };
            (
                "book-open",
                lesson.title.clone(),
                course.title.clone(),
                verb,
            )
        }
        "course" => {
            let (m, course, _, _) = hall.lib.lookup(key)?;
            (
                "book-open",
                course.title.clone(),
                format!("Course  ·  {}", m.title),
                "Open",
            )
        }
        "path" => (
            "map",
            hall.lib.lookup(key)?.0.title.clone(),
            "Learning path".into(),
            "Open",
        ),
        "search" => ("search", key.clone(), "Search courses".into(), "Search"),
        _ => return None,
    })
}
