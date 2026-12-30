//! Browser host for the desktop Guide. The active profile and character own a
//! local book. Only freshly committed turns arm the voice and ink clock.
use super::*;
use dialogue::{Provider as _, Scripted, Turn};
use history::{Book, Edit};
use std::{cell::Cell, collections::HashMap, rc::Rc};

#[path = "../../src/ui/wisp/chat/choices.rs"]
mod choices;
use Choice::*;
pub(crate) use choices::Choice;
use choices::QUIZ;
#[path = "../../src/ui/wisp/chat/dialogue.rs"]
mod dialogue;
#[path = "../../src/ui/wisp/chat/history.rs"]
mod history;
#[path = "../../src/ui/wisp/chat/ink.rs"]
mod ink;
#[path = "../../src/ui/wisp/chat/panel.rs"]
mod panel;
#[path = "../../src/ui/wisp/speech.rs"]
mod speech;
#[path = "../../src/ui/wisp/voice.rs"]
mod voice;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn now() -> f64;
    #[wasm_bindgen(catch, js_name = hpGuideRead)]
    fn read(name: &str) -> Result<Option<String>, wasm_bindgen::JsValue>;
    #[wasm_bindgen(js_name = hpPreference)]
    fn save(name: &str, value: &str) -> bool;
}

fn read_book(id: Character) -> anyhow::Result<Book> {
    let raw = read(&book_key(id)).map_err(|_| anyhow::anyhow!("Browser storage is unavailable"))?;
    let Some(raw) = raw else {
        return Ok(Book::default());
    };
    Book::validated(serde_json::from_str(&raw)?)
}

fn book_key(id: Character) -> String {
    format!("chat.{}", id.name().to_ascii_lowercase())
}

struct Reply {
    start: f64,
    finish: u64,
    voiced: bool,
    emotion: Emotion,
}

pub(super) struct Chat {
    id: Character,
    composer: Entity<TextareaState>,
    composer_rows: Rc<Cell<usize>>,
    composer_focused: bool,
    search: Entity<InputState>,
    rename: Entity<InputState>,
    list_scroll: ScrollHandle,
    scroll: ScrollHandle,
    visible: usize,
    book: Book,
    drafts: HashMap<(Character, Option<u64>), String>,
    library: Option<Choice>,
    topic: Choice,
    error: Option<&'static str>,
    reply: Option<Reply>,
    ink: ink::Ink,
}

impl Chat {
    fn new(id: Character, w: &mut Window, cx: &mut Cx) -> Self {
        let composer = cx.new(|cx| {
            TextareaState::new(w, cx)
                .auto_grow(1, panel::COMPOSER_ROWS)
                .submit_on_enter(true)
                .placeholder(format!("Message {}…", id.name()))
        });
        cx.subscribe_in(
            &composer,
            w,
            |s, _, event: &InputEvent, w, cx| match event {
                InputEvent::PressEnter { shift, secondary } if !shift || *secondary => {
                    s.chat_choice(Submit, w, cx)
                }
                InputEvent::Focus | InputEvent::Blur => {
                    if let Some(chat) = s.guide.chat.as_mut() {
                        chat.composer_focused = matches!(event, InputEvent::Focus);
                    }
                    cx.notify();
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        )
        .detach();
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search conversations…"));
        cx.subscribe(&search, |s, _, event: &InputEvent, cx| {
            if let Some(chat) = s.guide.chat.as_mut()
                && matches!(event, InputEvent::Change)
            {
                chat.list_scroll.set_offset(Default::default());
                cx.notify();
            }
        })
        .detach();
        let rename = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&rename, w, |s, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                s.chat_choice(SaveTitle, w, cx);
            }
        })
        .detach();
        let mut error = None;
        let book = read_book(id).unwrap_or_else(|_| {
            error = Some("Couldn’t open this guide’s chats. Browser storage is unchanged.");
            Book::default()
        });
        let mut chat = Self {
            id,
            composer,
            composer_focused: false,
            composer_rows: Rc::new(Cell::new(panel::COMPOSER_ROWS)),
            search,
            rename,
            book,
            error,
            drafts: Default::default(),
            library: None,
            list_scroll: ScrollHandle::new(),
            scroll: ScrollHandle::new(),
            visible: 0,
            topic: Start,
            ink: Default::default(),
            reply: None,
        };
        chat.reset_thread();
        chat
    }

    fn name(&self, id: Character) -> &'static str {
        id.name()
    }

    fn reset_thread(&mut self) {
        self.reply = None;
        self.visible = 50;
        self.topic = self.book.turns().last().map_or(Start, |t| t.topic);
        self.scroll = ScrollHandle::new();
        self.show_latest();
    }

    fn show_latest(&self) {
        self.scroll.scroll_to_bottom()
    }
    fn at_latest(&self) -> bool {
        self.scroll.max_offset().y + self.scroll.offset().y <= px(1.)
    }

    fn commit(&mut self, id: Character, edit: Edit) -> bool {
        // Recheck revision and active thread just before writing, as on Mac.
        let result = read_book(id).and_then(|fresh| self.book.edited(fresh, edit));
        let Ok(updated) = result else {
            self.error = Some("Couldn’t update chat history. Reload this tab to see any changes.");
            return false;
        };
        let Ok(data) = serde_json::to_string(&updated) else {
            return false;
        };
        if !save(&book_key(id), &data) {
            self.error = Some("Couldn’t save this chat. Check available browser storage.");
            return false;
        }
        self.book = updated;
        self.error = None;
        true
    }

    fn elapsed(&self) -> Option<u64> {
        self.reply.as_ref().map(|r| (now() - r.start) as u64)
    }

    fn cue(&self, cx: &Cx) -> u32 {
        if let Some(reply) = &self.reply {
            if !reply.voiced {
                return 7;
            }
            return match reply.emotion {
                Emotion::Celebrating => 3,
                Emotion::Encouraging => 9,
                Emotion::Greeting => 0,
                _ => 1,
            };
        }
        if self.composer_focused && !self.composer.read(cx).value().is_empty() {
            8
        } else {
            0
        }
    }
}

impl Guide {
    pub(crate) fn interrupt(&mut self) {
        stop_speech();
        if let Some(chat) = self.chat.as_mut() {
            chat.reply = None;
        }
    }

    pub(crate) fn frame(&mut self, w: &mut Window, cx: &mut Cx) {
        let id = self.crew.selected;
        if self.chat.as_ref().is_none_or(|chat| chat.id != id) {
            let mut chat = Chat::new(id, w, cx);
            if let Some(mut previous) = self.chat.take() {
                let value = previous.composer.read(cx).value();
                if !value.is_empty() {
                    previous
                        .drafts
                        .insert((previous.id, previous.book.active), value.to_string());
                }
                chat.drafts = previous.drafts;
                if let Some(draft) = chat.drafts.remove(&(id, chat.book.active)) {
                    chat.composer.update(cx, |s, cx| s.set_value(draft, w, cx));
                }
            }
            self.chat = Some(chat);
        }
        let Some(chat) = self.chat.as_mut() else {
            return;
        };
        let Some(ms) = chat.elapsed() else { return };
        let reply = chat.reply.as_mut().unwrap();
        if ms >= reply.finish || !enabled() || cx.reduce_motion() {
            chat.reply = None;
            return;
        }
        if ms >= dialogue::THINK_MS && !reply.voiced {
            reply.voiced = true;
            speak(&chat.book.turns().last().unwrap().reply);
        }
        w.request_animation_frame();
    }
}

impl Workspace {
    fn guide_pick(&self) -> Option<(String, &str, &str)> {
        self.paths.get(self.path)?;
        let step = self.quest_plan().suggestion;
        let (lesson, _) = self.quest_target(step.id.as_deref()?)?;
        Some((lesson.id.clone(), &lesson.title, step.hint))
    }

    pub(crate) fn chat_choice(&mut self, choice: Choice, w: &mut Window, cx: &mut Cx) {
        if self.page != Page::Guide || self.practice.is_some() {
            return;
        }
        let id = self.guide.crew.selected;
        let Some(chat) = self.guide.chat.as_ref() else {
            return;
        };
        cx.notify();
        match choice {
            ToggleVoice => return toggle_sound(),
            EditGuide => return self.navigate(Nav::To(Page::Settings), w, cx),
            Latest => return chat.show_latest(),
            History | BackToChat | NewChat | OpenChat(_) | RenameChat(_) | SaveTitle
            | PinChat(_) | DeleteChat(_) | ConfirmDelete | Earlier => {
                self.guide.interrupt();
                self.guide.chat.as_mut().unwrap().manage(choice, id, w, cx);
                return;
            }
            Start => {
                self.guide.interrupt();
                self.guide.chat.as_mut().unwrap().topic = Start;
                return;
            }
            _ => {}
        }
        let value = chat.composer.read(cx).value();
        let text = if choice == Submit { value.trim() } else { "" };
        if choice == Submit && text.is_empty() {
            return;
        }
        if text.chars().count() > 400 {
            self.guide.chat.as_mut().unwrap().error = Some("Use up to 400 characters per message.");
            return;
        }
        let action = if choice == Submit {
            dialogue::contextual(text, chat.topic, false)
        } else {
            choice
        };
        let today = self.progress["todayIndex"]
            .as_u64()
            .unwrap_or_default()
            .min(6) as usize;
        let week = &self.progress["week"];
        let history = chat.book.turns();
        let turn = Scripted.reply(dialogue::Request {
            guide: id,
            nickname: chat.name(id),
            learner: self.progress["name"].as_str().unwrap_or_default(),
            input: text,
            action,
            history: &history[history.len().saturating_sub(50)..],
            lesson: None,
            next: if action == Next {
                self.guide_pick()
            } else {
                None
            },
            week: (action == Progress).then(|| dialogue::Week {
                days: (0..=today).filter(|&i| week[i] == true).count(),
                target: self.progress["goal"].as_u64().unwrap_or(3).clamp(1, 7) as usize,
                studied_today: week[today] == true,
            }),
        });
        let emotion = turn.emotion();
        let chat = self.guide.chat.as_mut().unwrap();
        if !chat.commit(id, Edit::Send(turn)) {
            return;
        }
        stop_speech();
        chat.topic = action;
        chat.show_latest();
        if choice == Submit {
            chat.composer.update(cx, |s, cx| {
                s.set_value("", w, cx);
                s.focus(w, cx);
            });
        }
        if enabled() && !cx.reduce_motion() {
            prime();
            let turn = chat.book.turns().last().unwrap();
            chat.ink = ink::Ink::new(turn);
            chat.reply = Some(Reply {
                start: now(),
                finish: dialogue::THINK_MS + turn.duration() + ink::SETTLE,
                voiced: false,
                emotion,
            });
        }
    }
}

impl Workspace {
    pub(crate) fn guide_page(&self, cx: &Cx) -> Div {
        let Some(chat) = self.guide.chat.as_ref() else {
            return col();
        };
        let crew = self.guide.crew;
        let id = crew.selected;
        let name = chat.name(id);
        let c = colors();
        let view = viewport();
        let narrow = view.inner() < 780.;
        let compact = view.height < 660. || view.inner() < 510.;
        let cramped = view.height < 520.;
        let height = (view.height - view.header() - 2. * view.top() - 42.).max(380.);
        let mut frame = col()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .gap(px(space::XS));
        if let Some(mode) = chat.library {
            frame = frame
                .child(chat.library_view(id, mode, cx))
                .when_some(chat.error, |v, e| v.child(txt(e, ty::META, c.red)));
        } else {
            let elapsed = chat.elapsed();
            let welcome = !compact && chat.book.turns().is_empty();
            let subject = chat.book.current().map_or(name, |t| t.heading(None));
            let header = row()
                .gap(px(space::XS))
                .flex_none()
                .when(narrow, |v| {
                    v.child(
                        self.guide
                            .actor(if compact { 38. } else { 48. }, chat.cue(cx)),
                    )
                })
                .child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .child(
                            txt(subject.to_owned(), ty::ROW_TITLE, c.ink)
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            txt(
                                if elapsed.is_some() {
                                    format!("{name} is typing…")
                                } else {
                                    Scripted.status().to_owned()
                                },
                                ty::META,
                                c.soft,
                            )
                            .truncate(),
                        ),
                )
                .child(if muted() {
                    chat.tool(cx, "Unmute guide replies", "volume-x", ToggleVoice)
                } else {
                    chat.tool(cx, "Mute guide replies", "volume-2", ToggleVoice)
                })
                .child(chat.tool(cx, "Customize guide", "settings", EditGuide))
                .child(chat.tool(cx, "Chat history", "clock-arrow-left", History))
                .child(chat.tool(cx, "New chat", "plus", NewChat));
            let type_size = if self.large { ty::ROW_TITLE } else { ty::BODY };
            let thread = chat.thread(
                cx,
                panel::ThreadView {
                    name,
                    id,
                    dense: compact,
                    cramped,
                    type_size,
                    invite: welcome.then(|| {
                        chat.welcome(
                            cx,
                            name,
                            id,
                            self.guide_pick()
                                .map_or("Find your starting point", |(_, title, _)| title),
                        )
                    }),
                    pending: false,
                    elapsed,
                },
                |turn| {
                    panel::bubble(false, compact, cramped).child(txt(
                        turn.reply.clone(),
                        type_size,
                        c.ink,
                    ))
                },
            );
            let to = |page| Act::Nav(Nav::To(page));
            frame = frame
                .child(header)
                .child(rule())
                .child(thread.when(chat.scroll.max_offset().y > px(1.), |v| {
                    v.vertical_scrollbar(&chat.scroll)
                }))
                .when_some(chat.error, |v, e| {
                    v.child(txt(e, ty::META, c.red).id("chat-error").role(Role::Status))
                })
                .when(!welcome && elapsed.is_none(), |v| {
                    v.child(
                        chat.suggestions(
                            cx,
                            compact,
                            false,
                            panel::Links {
                                marketplace: to(Page::Marketplace),
                                plan: to(Page::Plan),
                                awards: to(Page::Achievements),
                                goal: to(Page::Settings),
                                finder: Act::Nav(Nav::Finder),
                                paths: to(Page::Paths),
                            },
                            |id| self.quest_target(id).map(|(_, act)| act),
                            |query| Act::Nav(Nav::SearchCourses(query)),
                        )
                        .flex_none(),
                    )
                })
                .child(
                    chat.composer_view(
                        cx,
                        name,
                        compact,
                        row()
                            .gap(px(space::XS))
                            .child(icon("sparkles", mark::SMALL, c.accent))
                            .child(txt("On device", ty::META, c.ink)),
                        ("Send", "arrow-up", Act::Chat(Submit)),
                    ),
                )
                .when_some(elapsed, |v, ms| {
                    let ink = chat.ink.clone();
                    v.child(
                        canvas(
                            |_, _, _| (),
                            move |_, _, w, _| {
                                if let Some(t) = ms.checked_sub(dialogue::THINK_MS) {
                                    ink.paint_web(t, crew, w)
                                } else {
                                    ink.cast(ms, None, crew, w)
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                });
        }
        let pad = look().space(space::XL);
        let left = (view.inner() - pad) * 0.46;
        let side = (left * 0.84).min((view.height - 210.).clamp(180., 565.));
        row()
            .h(px(height))
            .w_full()
            .gap(px(pad))
            .items_stretch()
            .when(!narrow, |v| {
                v.child(
                    col()
                        .w(px(left))
                        .min_h_0()
                        .items_center()
                        .justify_center()
                        .gap(px(space::MD))
                        .child(self.guide.actor(side, chat.cue(cx)))
                        .child(link(cx, "Open study plan", Act::Nav(Nav::To(Page::Plan)))),
                )
            })
            .child(frame)
    }
}
