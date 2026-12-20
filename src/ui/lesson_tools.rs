//! Both readers put private study tools beside the lesson title.
use super::*;
pub(super) struct Tools<'a> {
    pub name: &'a str,
    pub title_size: u16,
    pub compact: bool,
    pub project: Option<&'static str>,
    pub bookmarked: bool,
    pub notes: &'a Entity<TextareaState>,
    pub show_notes: bool,
    pub lab: bool,
    pub listen: Option<(bool, bool)>,
    pub lab_available: bool,
    pub error: Option<&'static str>,
}
impl Tools<'_> {
    pub(super) fn render(self, mut left: Div, cx: &Cx) -> Div {
        let Self {
            name,
            title_size,
            compact,
            project,
            bookmarked,
            notes,
            show_notes,
            lab,
            listen: speech,
            lab_available,
            error,
        } = self;
        let native_mac = cfg!(target_os = "macos");
        if native_mac {
            left = left.child(
                col()
                    .w_full()
                    .min_w_0()
                    .gap(px(look().space(space::XS)))
                    .child(title(name.to_owned(), title_size).min_w_0())
                    .when_some(project, |v, label| {
                        v.child(txt(label, ty::META, colors().soft))
                    }),
            );
        }
        if compact {
            let mut aids = vec![
                (
                    if bookmarked { "Bookmarked" } else { "Bookmark" }.to_owned(),
                    bookmarked,
                    Act::Bookmark,
                ),
                ("My notes".to_owned(), show_notes, Act::Notes),
            ];
            if let Some((playing, _)) = speech {
                aids.push((
                    if playing {
                        "Stop reading"
                    } else {
                        "Read task aloud"
                    }
                    .to_owned(),
                    playing,
                    Act::Narrate,
                ));
            }
            if lab_available {
                aids.push(("Python lab".to_owned(), lab, Act::Notebook));
            }
            left = left.child(
                row()
                    .gap(px(space::XS))
                    .when(!native_mac, |v| {
                        v.child(title(name.to_owned(), title_size).flex_1().min_w_0())
                    })
                    .child(action_menu(cx, "lesson-aids", "Lesson tools".into(), aids)),
            );
        } else if native_mac {
            left = left.child(
                row()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .items_center()
                    .child(mac_tool(
                        cx,
                        if bookmarked { "Bookmarked" } else { "Bookmark" },
                        bookmarked,
                        Act::Bookmark,
                    ))
                    .child(mac_tool(cx, "My notes", show_notes, Act::Notes))
                    .when(lab_available, |v| {
                        v.child(mac_tool(cx, "Python lab", lab, Act::Notebook))
                    })
                    .when_some(speech, |v, (playing, _)| {
                        v.child(mac_tool(
                            cx,
                            if playing { "Stop reading" } else { "Listen" },
                            playing,
                            Act::Narrate,
                        ))
                    }),
            );
        } else {
            left = left.child(
                row()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .when_some(project, |row, label| {
                        row.child(txt(label, ty::META, colors().accent))
                            .child(div().flex_1())
                    })
                    .child(key_chip(
                        cx,
                        if bookmarked { "Bookmarked" } else { "Bookmark" },
                        bookmarked,
                        Act::Bookmark,
                    ))
                    .child(key_chip(cx, "My notes", show_notes, Act::Notes))
                    .when(lab_available, |v| {
                        v.child(key_chip(cx, "Python lab", lab, Act::Notebook))
                    })
                    .when_some(speech, |v, (playing, _)| {
                        v.child(listen(true, playing, false, cx))
                    }),
            );
        }
        if speech.is_some_and(|(_, failed)| failed) {
            left = left.child(speech_failure());
        }
        if show_notes {
            left = left
                .child(Textarea::new(notes).h(px(layout::NOTES)))
                .child(txt(
                    "Private notes save on this device.",
                    ty::META,
                    colors().soft,
                ))
        }
        if let Some(message) = error {
            left = left.child(txt(message, ty::META, colors().red));
        }
        if !compact && !native_mac {
            left = left.child(title(name.to_owned(), title_size).min_w_0());
        }
        left
    }
}

fn mac_tool(cx: &Cx, label: &str, selected: bool, action: Act) -> Stateful<Div> {
    let c = colors();
    key_tap(cx, label.to_owned(), action)
        .aria_selected(selected)
        .flex_none()
        .flex()
        .items_center()
        .min_h(px(36.))
        .px(px(space::SM))
        .rounded(px(look().corner(radius::CONTROL)))
        .when(selected, |v| v.bg(rgb(c.selected)))
        .hover(|v| v.bg(rgb(c.hover)))
        .child(
            txt(
                label.to_owned(),
                ty::CONTROL,
                if selected { c.ink } else { c.soft },
            )
            .font_weight(FontWeight::MEDIUM),
        )
}

pub(super) fn listen(compact: bool, playing: bool, failed: bool, cx: &Cx) -> Div {
    let label = if playing {
        if compact { "Stop" } else { "Stop reading" }
    } else if compact {
        "Listen"
    } else {
        "Read task aloud"
    };
    row()
        .flex_wrap()
        .gap(px(space::XS))
        .when(!compact, |v| {
            v.child(button(cx, label, "audio-lines", Act::Narrate, false))
        })
        .when(compact, |v| {
            v.child(
                key_tap(cx, label, Act::Narrate)
                    .flex()
                    .items_center()
                    .gap(px(space::XXS))
                    .rounded(px(look().corner(radius::CHIP)))
                    .px(px(space::XS))
                    .py(px(space::XXS))
                    .when(cfg!(target_os = "macos"), |v| v.min_h(px(36.)))
                    .hover(|v| v.bg(rgb(colors().hover)))
                    .child(icon("audio-lines", mark::SMALL, colors().soft))
                    .child(
                        txt(label, ty::CONTROL, colors().soft).font_weight(FontWeight::SEMIBOLD),
                    ),
            )
        })
        .when(failed, |v| v.child(speech_failure()))
}

fn speech_failure() -> Div {
    txt(
        "Couldn’t start the local voice. Check system speech settings.",
        ty::CONTROL,
        colors().soft,
    )
}
