//! Shared GPUI chat affordances. The host supplies the input state, provider
//! controls, and navigation actions. Presentation stays identical.
use super::*;
use gpui_component::Sizable;

pub(super) const COMPOSER_ROWS: usize = 4;
const COMPACT_COMPOSER_ROWS: usize = 2;

pub(super) fn bubble(user: bool, dense: bool, cramped: bool) -> Div {
    let c = colors();

    let light = look().scheme.light();
    div()
        .flex_none()
        .max_w(relative(if cramped {
            0.94
        } else if dense {
            0.88
        } else if user {
            0.76
        } else {
            0.84
        }))
        .px(px(if cramped { space::XS } else { space::SM }))
        .py(px(if cramped { space::TINY } else { space::XS }))
        .rounded(px(look().corner(radius::CARD)))
        .border_1()
        .when(user, |v| {
            v.self_end()
                .bg(grad(c.primary_top, c.primary_bottom))
                .border_color(rgb(c.primary_edge))
                .rounded_br(px(look().corner(2.)))
        })
        .when(!user, |v| {
            v.self_start()
                .bg(material::light(
                    mix(c.panel, c.ink, if light { 5 } else { 9 }),
                    mix(c.panel, c.ink, if light { 9 } else { 5 }),
                    173.,
                ))
                .border_color(rgb(mix(c.edge, c.ink, 8)))
                .rounded_bl(px(look().corner(2.)))
        })
}

impl Chat {
    pub(super) fn welcome(&self, cx: &Cx, name: &str, id: Character, next: &str) -> Div {
        let c = colors();
        let prompt = |label: &'static str, symbol: &str, choice| {
            let button = key_tap(cx, label, Act::Chat(choice));
            #[cfg(feature = "visual-tests")]
            let button = smoke::companion::probe(button, label);
            button
                .flex()
                .items_center()
                .min_w_0()
                .gap(px(space::SM))
                .p(px(space::MD))
                .rounded(px(look().corner(radius::CARD)))
                .border_1()
                .border_color(rgb(c.edge))
                .hover(|v| v.bg(rgb(c.hover)).border_color(rgb(c.control_edge)))
                .child(icon(symbol, mark::MEDAL, c.accent))
        };
        let mut options = row().gap(px(space::XS));
        if viewport().inner() < 480. {
            options = options.flex_col().items_stretch();
        }
        for (label, symbol, choice) in [
            ("Quiz me", "list-checks", Quiz(0)),
            ("How am I doing?", "chart-no-axes-column", Progress),
        ] {
            options = options.child(
                prompt(label, symbol, choice)
                    .when(viewport().inner() >= 480., |v| v.flex_1())
                    .child(txt(label, ty::BODY, c.ink).font_weight(FontWeight::MEDIUM)),
            );
        }
        col()
            .flex_none()
            .gap(px(space::XS))
            .pb(px(space::XS))
            .child(title(format!("Hi, I’m {name}."), ty::PAGE))
            .child(txt(dialogue::greeting(id), ty::READING, c.soft).mb(px(space::SM)))
            .child(
                prompt("What should I study next?", "book-open", Next)
                    .bg(material::fill(Level::Tile))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::TINY))
                            .child(
                                txt("What should I study next?", ty::READING, c.ink)
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(txt(next.to_owned(), ty::CONTROL, c.soft).truncate()),
                    )
                    .child(icon("arrow-up-right", mark::MEDIUM, c.soft)),
            )
            .child(options)
    }

    pub(super) fn composer_view(
        &self,
        cx: &Cx,
        name: &str,
        compact: bool,
        button: impl IntoElement,
        send: (&'static str, &str, Act),
    ) -> Div {
        let c = colors();
        let (label, symbol, action) = send;
        let rows = if compact {
            COMPACT_COMPOSER_ROWS
        } else {
            COMPOSER_ROWS
        };
        if self.composer_rows.get() != rows {
            self.composer_rows.set(rows);
            let composer = self.composer.clone();
            let mode = self.composer_rows.clone();
            cx.spawn(async move |_, cx| {
                let rows = mode.get();
                composer.update(cx, |s, cx| s.set_auto_grow(1, rows, cx));
            })
            .detach();
        }
        let empty = label == "Send" && self.composer.read(cx).value().trim().is_empty();
        #[cfg(target_os = "macos")]
        let send = {
            use gpui_component::{
                Disableable,
                button::{Button, ButtonVariants},
            };
            let primary = label != "Stop";
            let control = Button::new("guide-composer-action")
                .accessibility_label(label)
                .when(primary, |b| b.primary())
                .when(label == "Stop", |b| b.outline())
                .disabled(empty)
                .when(compact, |b| b.small())
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(icon(
                            symbol,
                            mark::SMALL,
                            if primary { c.on_primary } else { c.ink },
                        ))
                        .child(label),
                )
                .on_click(cx.listener(move |h, _, w, cx| h.act(action.clone(), w, cx)));
            let slot = div().id("guide-composer-slot").child(control);
            #[cfg(feature = "visual-tests")]
            let slot = smoke::companion::probe(slot, label);
            slot
        };
        #[cfg(not(target_os = "macos"))]
        let send = key_button(cx, label, symbol, action, !empty)
            .flex_none()
            .when(empty, |v| v.cursor_default());
        #[cfg(all(feature = "visual-tests", not(target_os = "macos")))]
        let send = smoke::companion::probe(send, label);
        col()
            .flex_none()
            .min_w_0()
            .gap(px(if compact { space::XXS } else { space::SM }))
            .border_1()
            .border_color(rgb(if self.composer_focused {
                c.accent
            } else {
                c.control_edge
            }))
            .rounded(px(look().corner(radius::CARD)))
            .bg(material::fill(Level::Tile))
            .p(px(if compact { space::XS } else { space::SM }))
            .child(
                Textarea::new(&self.composer)
                    .appearance(false)
                    .bordered(false)
                    .when(compact, |v| v.small())
                    .aria_label(if cfg!(target_os = "ios") {
                        format!("Message {name}. Tap Send to send your message.")
                    } else {
                        format!("Message {name}. Enter to send, Shift Enter for a new line.")
                    }),
            )
            .child(
                row()
                    .gap(px(space::XXS))
                    .child(button)
                    .child(div().flex_1())
                    .when(!self.at_latest(), |v| {
                        v.child(self.tool(cx, "Latest", "arrow-down", Latest))
                    })
                    .when(
                        self.at_latest() && !compact && viewport().inner() > 1120.,
                        |v| v.child(txt("⇧ Enter for a new line", ty::META, c.soft)),
                    )
                    .child(send),
            )
    }
}

pub(super) struct Links {
    pub marketplace: Act,
    pub plan: Act,
    pub awards: Act,
    pub goal: Act,
    pub finder: Act,
    pub paths: Act,
}

pub(super) struct ThreadView<'a> {
    pub name: &'a str,
    pub id: Character,
    pub dense: bool,
    pub cramped: bool,
    pub type_size: u16,
    pub invite: Option<Div>,
    pub pending: bool,
    pub elapsed: Option<u64>,
}

impl Chat {
    pub(super) fn suggestions(
        &self,
        cx: &Cx,
        dense: bool,
        studying: bool,
        links: Links,
        open: impl FnOnce(&str) -> Option<Act>,
        search: impl FnOnce(String) -> Act,
    ) -> Div {
        let answered = dense && !self.book.turns().is_empty();
        let mut options = Vec::new();
        let mut option = |label: &'static str, act: Act| {
            let tile = key_chip(cx, label, false, act)
                .when(cfg!(target_os = "ios"), |v| v.min_w(px(44.)).min_h(px(44.)));
            #[cfg(feature = "visual-tests")]
            let tile = smoke::companion::probe(tile, label);
            options.push(tile);
        };
        if studying && !matches!(self.topic, Quiz(_) | Hint(_)) {
            option("Lesson hint", Act::Chat(LessonHint));
            option("Assignment", Act::Chat(LessonTask));
        }
        match self.topic {
            Next if !studying => {
                if let Some(action) = self
                    .book
                    .turns()
                    .last()
                    .and_then(|t| t.lesson.as_deref())
                    .and_then(open)
                {
                    option("Open lesson", action);
                } else {
                    option("Browse modules", links.marketplace);
                }
                option("View study plan", links.plan);
            }
            Progress => {
                option("See achievements", links.awards);
                option("Adjust weekly goal", links.goal);
            }
            Explore => {
                option("Find a lesson", links.finder);
                option("Browse paths", links.paths);
            }
            Quiz(i) | Hint(i) => {
                for (n, label) in QUIZ[i].options.iter().enumerate() {
                    option(label, Act::Chat(Answer(i, n)));
                }
                if matches!(self.topic, Quiz(_)) {
                    option(
                        if answered { "Hint" } else { "Give me a hint" },
                        Act::Chat(Hint(i)),
                    );
                }
            }
            Answer(i, _) => {
                option("Another question", Act::Chat(Quiz((i + 1) % QUIZ.len())));
            }
            Unknown => {
                if let Some(t) = self.book.turns().last() {
                    option("Search courses", search(t.question.clone()));
                }
                option("Quiz me", Act::Chat(Quiz(0)));
            }
            _ if dense && !studying => {
                option("Next lesson", Act::Chat(Next));
                option("Quiz me", Act::Chat(Quiz(0)));
                option("Progress", Act::Chat(Progress));
            }
            _ if studying => {
                option("Quiz me", Act::Chat(Quiz(0)));
            }
            _ => {
                option("What should I study next?", Act::Chat(Next));
                option("Quiz me", Act::Chat(Quiz(0)));
                option("How am I doing?", Act::Chat(Progress));
                option("Help me find something", Act::Chat(Explore));
                if self.book.turns().is_empty() {
                    option("How are you?", Act::Chat(CheckIn));
                }
            }
        }
        if !answered
            && (!studying || matches!(self.topic, Quiz(_) | Hint(_)))
            && matches!(
                self.topic,
                Next | Progress | Explore | Quiz(_) | Hint(_) | Answer(..) | Unknown
            )
        {
            option("More topics", Act::Chat(Start));
        }
        row().flex_wrap().gap(px(space::XS)).children(options)
    }

    pub(super) fn thread(
        &self,
        cx: &Cx,
        view: ThreadView<'_>,
        rich: impl Fn(&Turn) -> Div,
    ) -> Stateful<Div> {
        let ThreadView {
            name,
            id,
            dense,
            cramped,
            type_size,
            invite,
            pending,
            elapsed,
        } = view;
        let chat = self;
        let typing = elapsed.is_some();
        let ms = elapsed.unwrap_or_default();
        let c = colors();
        let bubble = |user| bubble(user, dense, cramped);
        // Follow changes in reply height, composer wrapping and window size
        // only while the learner is reading at the end.
        if chat.at_latest() {
            chat.show_latest();
        }
        let welcome = invite.is_some();
        let mut thread = col()
            .flex_1()
            .min_h_0()
            .id("guide-chat-history")
            .aria_label(format!("Conversation with {name}"))
            .overflow_y_scroll()
            .track_scroll(&chat.scroll)
            .when(!welcome, |v| v.pr(px(space::SM)))
            .py(px(if cramped { 0. } else { space::XS }))
            .gap(px(if cramped {
                space::XS
            } else if dense {
                space::SM
            } else {
                space::LG
            }))
            // This spacer collapses to zero for overflowing conversations.
            // End justification would make the first messages unreachable.
            .child(div().flex_grow(1.).min_h_0())
            .when(!welcome && chat.book.turns().is_empty() && !pending, |v| {
                v.child(bubble(false).child(txt(
                    format!("Hi, I’m {name}. {}", dialogue::greeting(id)),
                    type_size,
                    c.ink,
                )))
            });
        if let Some(invite) = invite {
            thread = thread
                .child(invite.w_full().max_w(px(560.)).self_center())
                .child(div().flex_grow(1.).min_h_0());
        }
        let first = chat.book.turns().len().saturating_sub(chat.visible);
        if first > 0 {
            thread = thread.child(
                key_chip(cx, "Show earlier messages", false, Act::Chat(Earlier)).self_center(),
            );
        }
        for (i, turn) in chat.book.turns().iter().enumerate().skip(first) {
            let latest = i + 1 == chat.book.turns().len();
            let text = if latest && typing {
                if ms < dialogue::THINK_MS {
                    ""
                } else if turn.reply.len() > 200 {
                    turn.visible(chat.ink.voiced(ms, turn) + 135)
                } else {
                    &turn.reply
                }
            } else {
                &turn.reply
            };
            let exchange = col()
                .flex_none()
                .min_w_0()
                .gap(px(if cramped { space::TINY } else { space::XS }))
                .child(bubble(true).child(txt(turn.question.clone(), type_size, c.on_primary)));
            let reply = if text.is_empty() {
                bubble(false).child(chat.ink.thinking())
            } else if latest && typing {
                bubble(false).child(chat.ink.measure(text, type_size))
            } else if matches!(turn.topic, AgentReply | Interrupted) {
                rich(turn)
            } else {
                let reply = bubble(false).child(txt(text.to_owned(), type_size, c.ink));
                #[cfg(target_os = "macos")]
                let reply = col()
                    .flex_none()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(reply)
                    .child(Self::reply_actions(cx, turn));
                reply
            };
            thread =
                thread.child(if latest {
                    exchange.child(reply.id("guide-reply").role(Role::Status).aria_label(
                        if typing {
                            format!("{name} is typing")
                        } else {
                            format!("{name} says {}", turn.reply)
                        },
                    ))
                } else {
                    exchange.child(reply)
                });
        }
        thread
    }
}
