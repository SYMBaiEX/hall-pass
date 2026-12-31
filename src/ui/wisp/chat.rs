//! One transcript for the Guide page and floating companion.
mod agent;
pub(in crate::ui) use agent::Control as AgentControl;
mod dialogue;
mod history;
mod ink;
mod spoken;
mod stage;
use super::*;
use dialogue::Turn;
use gpui_component::input::{InputGroup, InputGroupAddon};
use history::{Book, Edit};
#[cfg(target_os = "macos")]
pub(super) use ink::{InkPainter, Writing};
pub(super) use ink::{SkyPainter, glint};
use rig::Emotion;
#[cfg(target_os = "macos")]
pub(super) use stage::Sky;
use std::cell::RefCell;
use std::{collections::HashMap, path::Path};

type Names = HashMap<Character, String>;

use panel::COMPOSER_ROWS;

fn nickname(text: &str) -> Result<&str, &'static str> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 16 || text.chars().any(char::is_control) {
        return Err("Use 1 to 16 characters for your guide’s name.");
    }
    Ok(text)
}

fn load_names(path: &Path) -> anyhow::Result<Names> {
    if !path.try_exists()? {
        return Ok(Names::new());
    }
    let mut names: Names = serde_json::from_slice(&hall_pass::read(path)?)?;
    names.retain(|_, name| nickname(name).is_ok());
    Ok(names)
}

mod choices;
use Choice::*;
pub(in crate::ui) use choices::Choice;
use choices::QUIZ;
mod panel;
type SlotBounds = (Bounds<Pixels>, ContentMask<Pixels>);
#[derive(Default, Clone)]
struct StageSlot(Rc<Cell<Option<SlotBounds>>>);
pub(in crate::ui) struct Chat {
    slot: StageSlot,
    names: Names,
    configured: bool,
    draft: Option<Crew>,
    pub(in crate::ui) field: Entity<InputState>,
    pub(in crate::ui) topic: Choice,
    message: String,
    pub(in crate::ui) composer: Entity<TextareaState>,
    composer_rows: Rc<Cell<usize>>,
    agent: agent::Agent,
    provider: Box<dyn dialogue::Provider>,
    book: Book,
    library: Option<Choice>,
    search: Entity<InputState>,
    rename: Entity<InputState>,
    list_scroll: ScrollHandle,
    drafts: HashMap<(Character, Option<u64>), String>,
    visible: usize,
    pub(in crate::ui) scroll: ScrollHandle,

    error: Option<&'static str>,
    reaction: Option<(Instant, Emotion)>,
    typing: Option<Task<()>>,
    ink: ink::Ink,
    spoken: RefCell<spoken::Spoken>,
    pub(super) pulse: Entity<()>,
    #[cfg(target_os = "macos")]
    transcript: Entity<MiniChat>,
    composing: Option<Instant>,
    composer_focused: bool,
}
impl Chat {
    pub(in crate::ui) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let id = look().crew.selected;
        let names = load_names(&home().join("guide-names.json"));
        let message = names
            .as_ref()
            .err()
            .map(|e| format!("Could not load guide names. {e}"))
            .unwrap_or_default();
        let names = names.unwrap_or_default();
        let field = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value(names.get(&id).cloned().unwrap_or_else(|| id.name().into()))
        });
        cx.subscribe_in(&field, w, |s, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) && s.page == Page::Guide {
                s.act(Act::Chat(Save), w, cx);
            }
        })
        .detach();
        let composer = cx.new(|cx| {
            TextareaState::new(w, cx)
                .auto_grow(1, COMPOSER_ROWS)
                .submit_on_enter(true)
                .placeholder(format!(
                    "Message {}…",
                    names.get(&id).map(String::as_str).unwrap_or(id.name())
                ))
        });
        cx.subscribe_in(
            &composer,
            w,
            |s, field, event: &InputEvent, w, cx| match event {
                InputEvent::PressEnter { shift, secondary } if !shift || *secondary => {
                    s.act(Act::Chat(Submit), w, cx)
                }
                InputEvent::Focus | InputEvent::Blur => {
                    s.chat.composer_focused = matches!(event, InputEvent::Focus);
                    cx.notify();
                }
                InputEvent::Change => {
                    let was_typing = s.chat.composing.is_some();
                    s.chat.composing =
                        (!field.read(cx).value().trim().is_empty()).then(Instant::now);
                    if was_typing != s.chat.composing.is_some() {
                        cx.notify();
                    }
                }
                _ => {}
            },
        )
        .detach();
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search conversations…"));
        cx.subscribe_in(&search, w, |h, _, event: &InputEvent, _w, cx| match event {
            InputEvent::Change => {
                h.chat.list_scroll.set_offset(Default::default());
                cx.notify();
            }
            #[cfg(target_os = "macos")]
            InputEvent::PressEnter { .. } => {
                if let Some(choice) = h.chat.first_hit(look().crew.selected, cx) {
                    h.act(Act::Chat(choice), _w, cx);
                }
            }
            _ => {}
        })
        .detach();
        let rename = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&rename, w, |h, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                h.act(Act::Chat(SaveTitle), w, cx);
            }
        })
        .detach();
        let pulse = cx.new(|_| ());
        #[cfg(target_os = "macos")]
        let transcript = {
            let hall = cx.entity();
            cx.new(|cx| MiniChat::with_pulse(hall, pulse.clone(), false, cx))
        };
        let mut chat = Self {
            composer,
            composer_rows: Rc::new(Cell::new(COMPOSER_ROWS)),
            agent: agent::Agent::load(),
            provider: Box::new(dialogue::Scripted),
            book: Book::default(),
            library: None,
            search,
            rename,
            list_scroll: ScrollHandle::new(),
            drafts: HashMap::new(),
            visible: 50,
            scroll: ScrollHandle::new(),
            error: None,
            typing: None,
            ink: ink::Ink::default(),
            spoken: Default::default(),
            pulse,
            #[cfg(target_os = "macos")]
            transcript,
            composing: None,
            composer_focused: false,
            slot: StageSlot::default(),
            // Open Guide on a phone or tablet continues the conversation
            // started in the floating panel. Customization is still optional.
            configured: cfg!(target_os = "ios")
                || home().join("guide-names.json").is_file()
                || look().crew != Crew::default(),
            draft: None,
            names,
            field,
            topic: Start,
            message,
            reaction: None,
        };
        chat.restore(id);
        chat.agent.reconnect(cx);
        chat
    }
    pub(in crate::ui) fn name(&self, id: Character) -> &str {
        self.names.get(&id).map(String::as_str).unwrap_or(id.name())
    }
    pub(in crate::ui) fn switch(&mut self, id: Character, w: &mut Window, cx: &mut Cx) {
        if self.agent.pending.is_some() {
            self.stop_remote(look().crew.selected);
        }
        self.field
            .update(cx, |s, cx| s.set_value(self.name(id).to_owned(), w, cx));
        self.draft = None;
        let value = self.composer.read(cx).value();
        if !value.is_empty() {
            self.drafts
                .insert((look().crew.selected, self.book.active), value.to_string());
        }
        self.message.clear();
        self.restore(id);
        self.configured = true;
        let draft = self
            .drafts
            .remove(&(id, self.book.active))
            .unwrap_or_default();
        self.composer.update(cx, |s, cx| {
            s.set_placeholder(format!("Message {}…", self.name(id)), w, cx);
            s.set_value(draft, w, cx);
        });
        self.reaction = Some((Instant::now(), Emotion::Greeting));
    }
    fn editing(&self) -> bool {
        !self.configured || self.draft.is_some()
    }
    fn preview(&self) -> Crew {
        self.draft.unwrap_or(look().crew)
    }
    pub(in crate::ui) fn resume(&self, w: &mut Window, cx: &mut Cx) {
        self.show_latest();
        // A lesson link can interrupt a half-written follow-up. Give the
        // keyboard back to its draft, leaving ordinary navigation alone.
        if !self.editing() && self.library.is_none() && !self.composer.read(cx).value().is_empty() {
            self.composer.update(cx, |s, cx| s.focus(w, cx));
        }
    }
    pub(in crate::ui) fn show_latest(&self) {
        self.scroll.scroll_to_bottom();
    }
    fn path(id: Character) -> std::path::PathBuf {
        home().join(format!(
            "guide-chat-{}.json",
            id.name().to_ascii_lowercase()
        ))
    }
    fn restore(&mut self, id: Character) {
        self.error = None;
        self.book = Book::read(&Self::path(id)).unwrap_or_else(|_| {
            self.error = Some("Couldn’t read this guide’s chats. The file is unchanged.");
            Book::default()
        });
        self.reset_thread();
    }
    fn reset_thread(&mut self) {
        self.spoken.get_mut().cancel();
        self.agent.reset();
        self.composing = None;
        self.typing = None;
        self.reaction = None;
        self.library = None;
        self.visible = 50;
        self.topic = self.book.turns().last().map_or(Start, |t| t.topic);
        self.scroll = ScrollHandle::new();
        self.show_latest();
    }
    fn commit(&mut self, id: Character, edit: Edit) -> bool {
        if let Err(error) = self.book.commit(&Self::path(id), edit) {
            self.error = Some(match error.to_string().as_str() {
                "Chat file full" => "Storage full. Delete an old chat to free space.",
                "Chat history changed" => {
                    "History changed in another window. Reopen the app to reload it."
                }
                _ => "Couldn’t save changes. Check the local chat file.",
            });
            return false;
        }
        self.error = None;
        true
    }
    pub(in crate::ui) fn full_height(&self) -> bool {
        !self.editing()
    }
    pub(in crate::ui) fn at_latest(&self) -> bool {
        self.scroll.max_offset().y + self.scroll.offset().y <= px(1.)
    }
    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn incoming(&self) -> Option<&str> {
        self.agent.pending.as_ref().map(|t| t.reply.as_str())
    }

    pub(super) fn writing(&self) -> bool {
        self.typing.is_some() || self.agent.streaming()
    }

    #[cfg(target_os = "macos")]
    pub(super) fn casting(&self) -> bool {
        self.writing() && self.elapsed() < dialogue::THINK_MS
    }

    fn elapsed(&self) -> u64 {
        // A wave changes the guide's expression without restarting the pen.
        if self.agent.streaming()
            && let Some(start) = self.agent.started
        {
            return start.elapsed().as_millis() as u64;
        }
        self.reaction
            .map_or(0, |(start, _)| start.elapsed().as_millis() as u64)
    }
    pub(super) fn input_focus(&self, cx: &App) -> FocusHandle {
        match self.library {
            Some(RenameChat(_)) => self.rename.read(cx).focus_handle(cx),
            Some(_) => self.search.read(cx).focus_handle(cx),
            None => self.composer.read(cx).focus_handle(cx),
        }
    }
    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn active_input(&self) -> Entity<InputState> {
        match self.library {
            Some(RenameChat(_)) => self.rename.clone(),
            Some(_) => self.search.clone(),
            None => panic!("history input requested outside history"),
        }
    }
    pub(super) fn silence(&self) {
        self.spoken.borrow_mut().cancel();
    }
    pub(super) fn queue_tour(&self, text: &str) {
        self.spoken
            .borrow_mut()
            .queue_tour(speech::Score::phrase_for(
                look().crew.selected as u8,
                text,
                0,
            ));
    }
    pub(super) fn articulation(&self, stage: bool) -> V {
        if self.library.is_some() || (stage && self.editing()) {
            self.silence();
            return V::default();
        }
        let text = self.agent.pending.as_ref().map_or("", |turn| {
            spoken::visible_stream(&turn.reply, self.elapsed())
        });
        self.voice_frame(text)
    }
    pub(super) fn voice_frame(&self, text: &str) -> V {
        let a = look();
        self.spoken
            .borrow_mut()
            .frame(Instant::now(), a.crew.selected, a.guide_muted, text)
    }
    pub(super) fn cue(&self) -> (Emotion, f32) {
        if self.agent.streaming() {
            return if self.agent.last_delta.is_some() {
                (Emotion::Curious, self.elapsed() as f32 / 1000.)
            } else {
                (Emotion::Thinking, 0.)
            };
        }
        if self.typing.is_none()
            && self
                .composing
                .is_some_and(|t| t.elapsed().as_secs_f32() < 1.2)
        {
            return (Emotion::Listening, 0.);
        }
        let Some((_, mood)) = self.reaction else {
            return (Emotion::Idle, 0.);
        };
        let ms = self.elapsed();
        if self.typing.is_some() && ms < dialogue::THINK_MS {
            return (Emotion::Thinking, 0.);
        }
        let t = ms.saturating_sub(dialogue::THINK_MS) as f32 / 1000.;
        if t < 2. {
            (mood, t)
        } else {
            (Emotion::Idle, 0.)
        }
    }
    fn animate(&mut self, cx: &mut Cx) {
        let turn = self.book.turns().last().unwrap();
        self.ink = ink::Ink::new(turn);
        if let Some((start, _)) = self.reaction {
            self.spoken.get_mut().say(
                start + Duration::from_millis(dialogue::THINK_MS),
                self.ink.score(turn, look().crew.selected as u8),
            );
        }
        let long = turn.reply.len() > 200;
        let finish = dialogue::THINK_MS + turn.duration() + ink::SETTLE;
        self.typing = Some(cx.spawn(async move |this, cx| {
            // Continuous animation lives on the display clock. Only change
            // chat layout for the first line, long replies and completion.
            let mut delay = dialogue::THINK_MS;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                let running = this
                    .update(cx, |h, cx| {
                        let chat = &mut h.chat;
                        let elapsed = chat.elapsed();
                        let finished = h.p.reduce_motion || cx.reduce_motion() || elapsed >= finish;
                        delay = if elapsed < dialogue::THINK_MS {
                            dialogue::THINK_MS - elapsed
                        } else if long {
                            56
                        } else {
                            finish.saturating_sub(elapsed)
                        };
                        if finished {
                            chat.typing = None;
                        }

                        chat.pulse.update(cx, |_, cx| cx.notify());
                        if h.page == Page::Guide && (finished || !cfg!(target_os = "macos")) {
                            cx.notify();
                        }
                        !finished
                    })
                    .unwrap_or(false);
                if !running {
                    break;
                }
            }
        }));
    }
    fn save_name(&mut self, id: Character, w: &mut Window, cx: &mut Cx) -> anyhow::Result<()> {
        let path = home().join("guide-names.json");
        let mut names = load_names(&path)?;
        let value = self.field.read(cx).value();
        let name = nickname(&value).map_err(anyhow::Error::msg)?;
        if name == id.name() {
            names.remove(&id);
        } else {
            names.insert(id, name.into());
        }
        atomic(&path, &serde_json::to_vec_pretty(&names)?)?;
        self.names = names;
        self.field
            .update(cx, |s, cx| s.set_value(name.to_owned(), w, cx));
        if self.typing.is_none() {
            self.reaction = Some((Instant::now(), Emotion::Greeting));
        }
        self.message.clear();
        Ok(())
    }
}

impl Hall {
    pub(in crate::ui) fn chat_choice(&mut self, choice: Choice, w: &mut Window, cx: &mut Cx) {
        let id = look().crew.selected;
        match choice {
            ToggleVoice => {
                let a = look();
                self.customize(
                    appearance::Change::Apply(appearance::Appearance {
                        guide_muted: !a.guide_muted,
                        ..a
                    }),
                    w,
                    cx,
                );
                return;
            }
            EditGuide | CancelEdit | Preview(_) | ResetName => {
                self.chat.silence();
                let preview = match choice {
                    EditGuide => Some(look().crew),
                    CancelEdit => None,
                    Preview(id) => Some(self.chat.preview().pick(id)),
                    _ => self.chat.draft,
                };
                self.chat.draft = preview;
                let selected = self.chat.preview().selected;
                let name = if choice == ResetName {
                    selected.name()
                } else {
                    self.chat.name(selected)
                }
                .to_owned();
                self.chat.field.update(cx, |s, cx| s.set_value(name, w, cx));
                self.chat.message.clear();
                self.chat.library = None;
                self.chat.typing = None;
                self.chat.reaction = Some((Instant::now(), Emotion::Greeting));
                if matches!(choice, EditGuide | CancelEdit) {
                    self.scroll.set_offset(point(px(0.), px(0.)));
                    self.chat.show_latest();
                }
                return;
            }
            Tint(dye) => {
                self.chat.draft = Some(self.chat.preview().dyed(dye));
                self.chat.reaction = Some((Instant::now(), Emotion::Curious));
                return;
            }
            Wave => {
                self.chat.silence();
                self.chat.typing = None;
                self.chat.reaction = Some((Instant::now(), Emotion::Celebrating));
                return;
            }
            Save => {
                let first_start = cfg!(target_os = "macos") && !self.chat.configured;
                let crew = self.chat.preview();
                if let Err(e) = self.chat.save_name(crew.selected, w, cx) {
                    self.chat.message = e.to_string();
                    return;
                }
                self.customize(
                    appearance::Change::Apply(appearance::Appearance { crew, ..look() }),
                    w,
                    cx,
                );
                if !self.settings.error.is_empty() {
                    self.chat.draft = Some(crew);
                    return;
                }
                self.chat.configured = true;
                self.chat.composer.update(cx, |s, cx| {
                    s.set_placeholder(format!("Message {}…", self.chat.name(crew.selected)), w, cx)
                });
                self.chat.draft = None;
                self.chat.show_latest();
                self.scroll.set_offset(point(px(0.), px(0.)));
                if first_start {
                    self.chat.composer.update(cx, |s, cx| s.focus(w, cx));
                } else {
                    w.focus(&self.focus, cx);
                }
                return;
            }
            Latest => {
                self.chat.scroll.set_offset(-self.chat.scroll.max_offset());
                self.chat.show_latest();
                self.chat.composer.update(cx, |s, cx| s.focus(w, cx));
                return;
            }
            History | BackToChat | NewChat | OpenChat(_) | RenameChat(_) | SaveTitle
            | PinChat(_) | DeleteChat(_) | ConfirmDelete | Earlier => {
                if self.chat.agent.pending.is_some()
                    && matches!(choice, NewChat | OpenChat(_) | ConfirmDelete)
                {
                    self.chat.stop_remote(id);
                }
                self.chat.manage(choice, id, w, cx);
                return;
            }
            Start => {
                self.chat.topic = Start;
                return;
            }
            _ => {}
        }
        if self.chat.library.is_some() || (self.page == Page::Guide && self.chat.editing()) {
            return;
        }
        let typed = choice == Submit;
        let value = self.chat.composer.read(cx).value();
        let text = if typed { value.trim() } else { "" };
        if typed && text.is_empty() {
            return;
        }
        if self.chat.agent.busy() || self.chat.agent.pending.is_some() {
            return;
        }
        if self.chat.agent.remote()
            && (typed
                || matches!(
                    choice,
                    Next | Progress | Explore | Quiz(_) | LessonHint | LessonTask | CheckIn | Hello
                ))
        {
            if !self.chat.agent.ready() {
                self.agent_control(AgentControl::Settings, w, cx);
                return;
            }
            if text.chars().count() > 12000 {
                self.chat.error = Some("Use up to 12,000 characters per message.");
                return;
            }
            let question = match choice {
                Next => "What should I study next?",
                Progress => "How am I doing this week?",
                Explore => "Help me find a lesson.",
                Quiz(_) => "Quiz me. Ask one question at a time.",
                LessonHint => "Give me a hint for the current lesson.",
                LessonTask => "What is my assignment?",
                CheckIn => "How are you?",
                Hello => "Hello!",
                _ => text,
            };
            self.ask_guide(question.into(), cx);
            if typed {
                self.chat.composer.update(cx, |s, cx| {
                    s.set_value("", w, cx);
                    s.focus(w, cx);
                });
            }
            return;
        }
        if text.chars().count() > 400 {
            self.chat.error = Some("Use up to 400 characters per message.");
            return;
        }
        let chat = &self.chat;
        let topic = if typed {
            dialogue::contextual(text, chat.topic, self.chat_context().is_some())
        } else {
            choice
        };
        let recent = chat.book.turns();
        let offset = recent.len().saturating_sub(50);
        let turn = chat.provider.reply(dialogue::Request {
            guide: id,
            nickname: chat.name(id),
            learner: &self.p.name,
            input: text,
            action: topic,
            history: &recent[offset..],
            lesson: self.chat_context(),
            next: if topic == Next {
                learning::recommended_lesson(&self.lib, &self.p, today()).and_then(|(key, hint)| {
                    let (_, _, _, item) = self.lib.lookup(&key)?;
                    Some((key, &*item.title, hint))
                })
            } else {
                None
            },
            week: (topic == Progress).then(|| {
                let date = today();
                let week = learning::week(&self.p, date, self.p.goal());
                dialogue::Week {
                    days: week.days,
                    target: week.target,
                    studied_today: self.p.days.contains(&date)
                        || self.p.history.iter().any(|(_, d, _)| *d == date),
                }
            }),
        });
        let topic = turn.topic;
        let emotion = turn.emotion();
        if !self.chat.commit(id, Edit::Send(turn)) {
            return;
        }
        self.chat.topic = topic;
        self.chat.composing = None;
        self.chat.typing = None;
        self.chat.reaction = None;
        self.chat.show_latest();
        if typed {
            self.chat.composer.update(cx, |field, cx| {
                field.set_value("", w, cx);
                field.focus(w, cx);
            });
        } else if self.page != Page::Guide && !cfg!(target_os = "ios") {
            self.chat
                .composer
                .update(cx, |field, cx| field.focus(w, cx));
        } else {
            w.focus(&self.focus, cx);
        }
        if !self.p.reduce_motion && !cx.reduce_motion() {
            self.chat.reaction = Some((Instant::now(), emotion));
            self.chat.animate(cx);
        }
    }

    fn suggestions(&self, cx: &Cx, dense: bool) -> Div {
        self.chat.suggestions(
            cx,
            dense,
            self.chat_context().is_some(),
            panel::Links {
                marketplace: Act::Go(Page::Shop),
                plan: Act::Go(Page::Plan),
                awards: Act::Go(Page::Awards),
                goal: Act::Go(Page::Profile),
                finder: Act::Finder,
                paths: Act::Go(Page::Paths),
            },
            |key| {
                let (m, _, _, l) = self.lib.lookup(key)?;
                Some(if self.p.done(m, l) {
                    Act::QuestReview(key.to_owned())
                } else {
                    Act::Go(Page::Study(key.to_owned()))
                })
            },
            Act::SearchCourses,
        )
    }

    fn welcome_chat(&self, cx: &Cx, name: &str, id: Character) -> Div {
        let next = learning::recommended_lesson(&self.lib, &self.p, today())
            .and_then(|(key, _)| self.lib.lookup(&key))
            .map_or("Find your starting point", |(_, _, _, lesson)| {
                &lesson.title
            });
        self.chat.welcome(cx, name, id, next)
    }

    fn guide_week(&self, cx: &Cx) -> Div {
        use chrono::Datelike;
        let date = today();
        let today_index = date.weekday().num_days_from_monday() as usize;
        let week = learning::week(&self.p, date, self.p.goal());
        let c = colors();
        let progress = format!("{} of {} study days this week", week.days, week.target);
        let mut days = row().justify_between();
        let mut studied = Vec::new();
        for (i, label) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .into_iter()
            .enumerate()
        {
            let current = i == today_index;
            let done = week.studied[i];
            if done {
                studied.push(label);
            }
            let mark = row()
                .justify_center()
                .size(px(28.))
                .rounded_full()
                .when(current, |v| v.border_1().border_color(rgb(c.accent)))
                .when(done, |v| v.child(icon("star-fill", mark::MEDIUM, c.green)))
                .when(!done, |v| {
                    v.child(div().rounded_full().size(px(6.)).bg(rgb(if current {
                        c.accent
                    } else {
                        c.strong_edge
                    })))
                });
            days = days.child(
                col()
                    .items_center()
                    .gap(px(space::TINY))
                    .child(mark)
                    .child(txt(label, ty::LABEL, if current { c.ink } else { c.soft })),
            );
        }
        let mut label = format!("Open study plan. {progress}.");
        if !studied.is_empty() {
            label.push_str(&format!(" Studied on {}.", studied.join(", ")));
        }
        col().items_center().flex_none().child(
            key_tap(cx, label, Act::Go(Page::Plan))
                .w_full()
                .max_w(px(340.))
                .when(cfg!(target_os = "macos"), |v| {
                    material::surface(v, Level::Panel)
                })
                .p(px(space::SM))
                .rounded(px(look().corner(radius::CARD)))
                .hover(|v| v.bg(rgb(c.hover)))
                .tooltip(|w, cx| {
                    gpui_component::tooltip::Tooltip::new("Open study plan").build(w, cx)
                })
                .child(
                    row()
                        .justify_center()
                        .gap(px(space::XS))
                        .mb(px(space::XS))
                        .child(txt(progress, ty::CONTROL, c.ink).font_weight(FontWeight::MEDIUM))
                        .child(icon("arrow-up-right", mark::SMALL, c.soft)),
                )
                .child(days),
        )
    }

    fn conversation(&self, cx: &Cx, compact: bool) -> Div {
        let c = colors();
        let chat = &self.chat;
        let id = look().crew.selected;
        let name = chat.name(id);
        let dense = compact || viewport().height < 620.;
        let cramped = viewport().height < 520.;
        let frame = col().size_full().min_h_0().min_w_0().gap(px(if cramped {
            space::TINY
        } else {
            space::XS
        }));
        // Scope Find to the focused conversation, including the floating Guide
        // above a searchable page. Never interrupt rename or delete confirmation.
        #[cfg(target_os = "macos")]
        let frame = frame.when(matches!(chat.library, None | Some(History)), |v| {
            v.key_context("Browse")
                .on_action(cx.listener(|h, _: &crate::ui::FindHere, w, cx| {
                    cx.stop_propagation();
                    h.act(Act::Chat(History), w, cx);
                    h.chat.search.update(cx, |field, cx| {
                        field.focus(w, cx);
                        field.select_all(w, cx);
                    });
                }))
        });
        if let Some(mode) = chat.library {
            return frame
                .child(chat.library_view(id, mode, cx))
                .when_some(chat.error, |v, e| v.child(txt(e, ty::META, c.ink)));
        }
        let type_size = if self.p.large {
            ty::ROW_TITLE
        } else {
            ty::BODY
        };
        let streaming = chat.agent.streaming();
        let typing = chat.typing.is_some() && !self.p.reduce_motion && !cx.reduce_motion();
        let ms = chat.elapsed();
        let bubble = |user| panel::bubble(user, dense, cramped);
        let welcome = !compact
            && chat.book.turns().is_empty()
            && chat.agent.pending.is_none()
            && viewport().height >= 660.;
        let mut thread = chat.thread(
            cx,
            panel::ThreadView {
                name,
                id,
                dense,
                cramped,
                type_size,
                invite: welcome.then(|| self.welcome_chat(cx, name, id)),
                pending: chat.agent.pending.is_some(),
                elapsed: typing.then_some(ms),
            },
            |turn| self.rich_reply(cx, turn, compact),
        );
        if let Some(t) = &chat.agent.pending {
            let mut exchange = col()
                .flex_none()
                .min_w_0()
                .gap(px(if cramped { space::TINY } else { space::XS }))
                .child(bubble(true).child(txt(t.question.clone(), type_size, c.on_primary)));
            let animate = streaming && !self.p.reduce_motion && !cx.reduce_motion();
            if animate && t.reply.is_empty() {
                exchange = exchange.child(bubble(false).child(chat.ink.thinking()));
            } else if !t.reply.is_empty() {
                let body = if animate && ink::Ink::simple(&t.reply) {
                    let size = if self.p.large {
                        ty::READING_LARGE
                    } else {
                        ty::READING
                    } + if look().serif { 2 } else { 0 };
                    #[cfg(target_os = "macos")]
                    let text = chat.ink.stream_text(&t.reply);
                    #[cfg(not(target_os = "macos"))]
                    let text = &t.reply;
                    chat.ink
                        .measure(text, size)
                        .when(look().serif, |v| v.font_family(ty::DISPLAY_FONT))
                        .line_height(relative(look().leading as f32 / 100.))
                        .w_full()
                        .max_w(px(size as f32 * 40.))
                } else {
                    let (body, last) = if animate {
                        reader::streaming_layout(&t.reply, self.p.large)
                    } else {
                        reader::guide_layout(&t.reply, self.p.large)
                    };
                    if animate {
                        chat.ink.track(body, last, &t.reply)
                    } else {
                        body
                    }
                };
                exchange = exchange.child(self.reply_frame(t, compact).child(body));
            }
            thread = thread.child(exchange);
            if streaming {
                thread = thread.child(
                    txt(chat.agent.status().to_owned(), ty::META, c.soft)
                        .id("guide-stream")
                        .role(Role::Status),
                );
            }
        }
        let control = |label: &'static str, symbol: &str, choice: Choice, primary| {
            let button = key_button(cx, label, symbol, Act::Chat(choice), primary);
            #[cfg(feature = "visual-tests")]
            let button = smoke::companion::probe(button, label);
            button
        };
        let tool = |label: &'static str, symbol: &str, choice: Choice| {
            chat.tool(cx, label, symbol, choice)
                .when(cramped, |v| v.size(px(24.)))
        };
        let lesson = self.chat_context();
        let collapse_suggestions = dense
            && !chat.book.turns().is_empty()
            && !matches!(chat.topic, Quiz(_) | Hint(_))
            && !(cfg!(target_os = "ios") && matches!(chat.topic, Answer(..)));
        let heading = if dense {
            let floating = cfg!(target_os = "ios") && self.page != Page::Guide;
            let status = SharedString::from(if floating {
                if typing || streaming {
                    format!("{name} is typing…")
                } else if let Some(item) = lesson.as_ref() {
                    item.title.to_string()
                } else if chat.agent.remote() {
                    chat.provider_status().to_string()
                } else {
                    "On-device replies".to_string()
                }
            } else if streaming {
                format!("{name} · {}", chat.provider_status())
            } else if typing {
                format!("{name} is typing…")
            } else if let Some(item) = lesson.as_ref() {
                format!("{name} · {}", item.title)
            } else {
                format!("{name} · {}", chat.provider_status())
            });
            // The popover already names the companion. Keep the full
            // context in the tooltip and accessibility label at narrow sizes.
            let caption = if cfg!(target_os = "macos") && self.page != Page::Guide {
                if typing || streaming {
                    status.clone()
                } else if lesson.is_some() {
                    "Current lesson".into()
                } else if chat.agent.remote() {
                    chat.provider_status().into()
                } else {
                    "On-device replies".into()
                }
            } else {
                status.clone()
            };
            row()
                .gap(px(space::XS))
                .when(self.page == Page::Guide, |v| {
                    v.child(
                        self.guide_stage(if cramped { 24. } else { 28. }, cx)
                            .flex_none(),
                    )
                })
                .when(
                    self.page != Page::Guide && (!floating || lesson.is_some()),
                    |v| {
                        v.child(icon(
                            if lesson.is_some() {
                                "book-open"
                            } else {
                                "sparkles"
                            },
                            mark::SMALL,
                            c.accent,
                        ))
                    },
                )
                .child(
                    txt(caption, ty::META, c.soft)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .id("guide-chat-title")
                        .aria_label(status.clone())
                        .tooltip(move |w, cx| {
                            gpui_component::tooltip::Tooltip::new(status.clone()).build(w, cx)
                        }),
                )
        } else {
            let heading = chat
                .book
                .current()
                .map_or(name, |t| t.heading(lesson.as_ref().map(|item| item.title)));
            let heading_size = if heading.chars().count() > 27 {
                ty::READING
            } else {
                ty::ROW_TITLE
            };
            let full_title = SharedString::from(heading.to_owned());
            row()
                .gap(px(space::XS))
                .when(viewport().inner() < 780., |v| {
                    v.child(self.guide_stage(48., cx).flex_none())
                })
                .when(viewport().inner() >= 780., |v| {
                    v.child(img(self.guide_image(look().crew)).size(px(44.)).flex_none())
                })
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            txt(full_title.clone(), heading_size, c.ink)
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .id("guide-chat-title")
                                .tooltip(move |w, cx| {
                                    gpui_component::tooltip::Tooltip::new(full_title.clone())
                                        .build(w, cx)
                                }),
                        )
                        .child(
                            txt(
                                if streaming {
                                    format!("{name}  ·  {}", chat.provider_status())
                                } else if typing {
                                    format!("{name} is typing…")
                                } else if cfg!(target_os = "ios") && !chat.agent.remote() {
                                    "On-device replies".into()
                                } else if self.page == Page::Guide {
                                    let rank =
                                        achievements::Journey::rank_for(self.p.completed.len());
                                    let provider =
                                        if cfg!(target_os = "macos") && !chat.agent.remote() {
                                            "On-device replies"
                                        } else {
                                            chat.provider_status()
                                        };
                                    let rank = achievements::Journey::ranks()[rank].name;
                                    if heading == name {
                                        format!("{rank}  ·  {provider}")
                                    } else {
                                        format!("{name}  ·  {rank}  ·  {provider}")
                                    }
                                } else if chat.book.current().is_some() {
                                    format!("{name}  ·  {}", chat.provider_status())
                                } else {
                                    chat.provider_status().into()
                                },
                                ty::META,
                                c.soft,
                            )
                            .truncate(),
                        ),
                )
        };
        let heading = heading
            .child(if look().guide_muted {
                chat.tool(cx, "Unmute guide replies", "volume-x", ToggleVoice)
            } else {
                chat.tool(cx, "Mute guide replies", "volume-2", ToggleVoice)
            })
            .when(!compact, |v| {
                v.child(tool("Customize guide", "settings", EditGuide))
            })
            .when(collapse_suggestions && lesson.is_some(), |v| {
                v.child(tool("Lesson hint", "lightbulb", LessonHint))
                    .child(tool("Assignment", "clipboard-list", LessonTask))
            })
            .when(dense || viewport().inner() < 1240., |v| {
                v.child(tool("Chat history", "clock-arrow-left", History))
            })
            .when(!dense && viewport().inner() >= 1240., |v| {
                v.child(control("Chat history", "clock-arrow-left", History, false))
            })
            .when(dense || viewport().inner() < 975., |v| {
                v.child(tool("New chat", "plus", NewChat))
            })
            .when(!dense && viewport().inner() >= 975., |v| {
                v.child(control("New chat", "plus", NewChat, false))
            });
        frame
            .when(!viewport().editing_landscape(), |frame| {
                frame
                    .child(
                        heading
                            .flex_none()
                            .pb(px(if dense { 0. } else { space::XS })),
                    )
                    .child(rule())
            })
            .child(thread.when(chat.scroll.max_offset().y > px(1.), |v| {
                v.vertical_scrollbar(&chat.scroll)
            }))
            .when_some(chat.error, |v, error| {
                v.child(
                    txt(error, ty::META, c.ink)
                        .id("chat-error")
                        .role(Role::Status),
                )
            })
            .when(
                !welcome
                    && !typing
                    && !(cfg!(target_os = "ios") && chat.composer_focused)
                    && chat.agent.pending.is_none()
                    && !collapse_suggestions
                    && (!chat.agent.remote() || chat.book.turns().is_empty()),
                |v| v.child(self.suggestions(cx, dense).flex_none()),
            )
            .when(chat.agent.failed(), |v| v.child(chat.agent.footer(cx)))
            .child(
                chat.compose_panel(cx, name, dense, self.page != Page::Guide)
                    .when(cramped, |v| {
                        v.gap(px(space::TINY)).px(px(space::XS)).py(px(space::TINY))
                    }),
            )
    }
}

// The floating view borrows the Hall conversation, including its input and
// scroll position. Only reply ticks invalidate it during the animation.
pub(super) struct MiniChat {
    hall: WeakEntity<Hall>,
    compact: bool,
}
impl MiniChat {
    pub(super) fn new(hall: Entity<Hall>, cx: &mut Context<Self>) -> Self {
        let pulse = hall.read(cx).chat.pulse.clone();
        Self::with_pulse(hall, pulse, true, cx)
    }
    fn with_pulse(
        hall: Entity<Hall>,
        pulse: Entity<()>,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&hall, |_, _, cx| cx.notify()).detach();
        cx.observe(&pulse, |_, _, cx| cx.notify()).detach();
        Self {
            hall: hall.downgrade(),
            compact,
        }
    }
}
impl Render for MiniChat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        reset_ids();
        self.hall
            .update(cx, |h, cx| h.conversation(cx, self.compact))
            .unwrap_or_else(|_| div())
    }
}
impl Hall {
    fn chat_context(&self) -> Option<dialogue::LessonContext<'_>> {
        let key = match &self.page {
            Page::Study(key) => key,
            Page::Guide => self
                .chat
                .book
                .turns()
                .iter()
                .rev()
                .filter_map(Turn::focus_lesson)
                .find(|key| self.lib.lookup(key).is_some())?,
            _ => return None,
        };
        let item = self.lib.lookup(key)?.3;
        Some(dialogue::LessonContext {
            key,
            title: &item.title,
            task: &item.exercise.task,
            hint: &item.exercise.hint,
        })
    }
    fn guide_stage(&self, side: f32, cx: &Cx) -> Div {
        let slot = self.chat.slot.clone();

        let sky = key_operable(
            cx,
            div()
                .id("guide-flight")
                .role(Role::Button)
                .aria_label("Say hello")
                .tab_index(0),
            Act::Chat(if self.chat.editing() || self.chat.agent.remote() {
                Wave
            } else {
                Hello
            }),
        )
        .size(px(side))
        .relative()
        .cursor(CursorStyle::OpenHand)
        .child(
            canvas(
                move |b, w, _| slot.0.set(Some((b, w.content_mask()))),
                |_, _, _, _| (),
            )
            .absolute()
            .inset_0(),
        );
        #[cfg(target_os = "macos")]
        let sky = sky.when(side >= 156. && look().texture, |v| {
            v.child(artwork::night_sky())
        });
        col().items_center().justify_center().child(sky)
    }

    fn guide_setup(&self, cx: &Cx, available: f32, compact: bool, stage: Option<Div>) -> Div {
        let crew = self.chat.preview();
        let c = colors();
        let first_visit = cfg!(target_os = "macos") && !self.chat.configured;
        let picker_gap = if compact { space::TINY } else { space::XS };
        let control_gap = if compact { space::TINY } else { space::XS };
        let section_gap = if compact { space::XS } else { space::LG };
        let field_gap = if compact { space::TINY } else { space::SM };
        let label_size = if compact { ty::CONTROL } else { ty::BODY };
        let greeting_size = if compact { ty::META } else { ty::CONTROL };
        let available = if cfg!(target_os = "macos") && !compact {
            available - 2. * space::LG - 2.
        } else {
            available
        };
        let size = ((available - 5. * picker_gap) / 6. - 5.).clamp(
            if compact { 32. } else { 36. },
            if compact { 40. } else { 59. },
        );
        let mut picker = row().gap(px(picker_gap)).flex_wrap();
        for &id in Character::ALL {
            let label = id.name();
            let chosen = crew.selected == id;
            let control = key_tap(cx, label, Act::Chat(Preview(id)))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(control_gap))
                .aria_selected(chosen)
                .child(
                    div()
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(if chosen { c.accent } else { c.edge }))
                        .bg(rgb(if chosen { c.selected } else { c.deep }))
                        .hover(|v| v.border_color(rgb(c.accent)))
                        .child(img(self.guide_image(look().crew.pick(id))).size(px(size))),
                )
                .child(txt(label, ty::META, if chosen { c.ink } else { c.soft }));
            #[cfg(feature = "visual-tests")]
            let control = smoke::companion::probe(control, label);
            picker = picker.child(control);
        }
        let field = |label: &str| {
            col()
                .gap(px(field_gap))
                .child(txt(label.to_owned(), label_size, c.ink).font_weight(FontWeight::SEMIBOLD))
        };
        let greeting = txt(dialogue::greeting(crew.selected), greeting_size, c.soft);
        let companion = field(if first_visit {
            "Companion"
        } else {
            "Choose your companion"
        })
        .child(picker)
        .child(if compact {
            greeting.truncate()
        } else {
            greeting
        });
        let color = field(&format!("{} color", crew.selected.part()))
            .child(self.guide_palette(cx, Some(crew)));
        let name = field("Guide name").child(
            row()
                .gap(px(space::XS))
                .child(
                    div().min_w_0().flex_1().child(
                        InputGroup::new("guide-name-field")
                            .input(Input::new(&self.chat.field).aria_label("Guide name"))
                            .addon(InputGroupAddon::new("guide-name-edit").child(icon(
                                "pencil",
                                mark::SMALL,
                                c.soft,
                            )))
                            .min_h(px(layout::ACTION))
                            .bg(material::fill(Level::Well))
                            .border_color(rgb(c.strong_edge)),
                    ),
                )
                .when(self.chat.names.contains_key(&crew.selected), |v| {
                    v.child(key_button(cx, "Reset", "", Act::Chat(ResetName), false))
                }),
        );
        let note_text = if cfg!(target_os = "macos") && self.chat.agent.remote() {
            "Your guide preferences and chat history are saved on this device."
        } else if compact {
            "Chats, name and color stay on this device."
        } else {
            "Each companion keeps its own chats, name and color on this device."
        };
        let note = txt(note_text, ty::META, c.soft);
        let save_label = if first_visit {
            format!("Start with {}", crew.selected.name())
        } else {
            "Save guide".to_owned()
        };
        let save = key_button(
            cx,
            &save_label,
            if first_visit { "arrow-right" } else { "check" },
            Act::Chat(Save),
            true,
        );
        #[cfg(feature = "visual-tests")]
        let save = smoke::companion::probe(
            save,
            if first_visit && crew.selected == Character::Wisp {
                "Start with Wisp"
            } else {
                "Save guide"
            },
        );
        let actions = row()
            .gap(px(space::XS))
            .child(save)
            .when(self.chat.configured, |v| {
                v.child(key_button(cx, "Cancel", "", Act::Chat(CancelEdit), false))
            });
        let (starter, actions) = if first_visit {
            let intro = col()
                .gap(px(space::XS))
                .child(txt(
                    "Find your next lesson, try a short quiz or review your progress.",
                    ty::CONTROL,
                    c.ink,
                ))
                .child(txt(
                    if self.chat.agent.remote() {
                        "This uses your selected chat connection. You can also choose on-device help in chat settings."
                    } else {
                        "Your guide can help offline. You can change these choices anytime."
                    },
                    ty::META,
                    c.soft,
                ))
                .child(actions)
                .child(rule());
            (Some(intro), None)
        } else {
            (None, Some(actions))
        };
        let setup = col()
            .when(cfg!(target_os = "macos") && !compact, |v| {
                material::surface(v, Level::Panel)
                    .rounded(px(look().corner(radius::CARD)))
                    .p(px(space::LG))
                    .self_center()
                    .w_full()
            })
            .justify_center()
            .gap(px(section_gap))
            .children(starter);
        if compact {
            let footer_text = if self.chat.message.is_empty() {
                note_text.to_owned()
            } else {
                self.chat.message.clone()
            };
            let footer = if self.chat.message.is_empty() {
                txt(footer_text, ty::META, c.soft)
                    .truncate()
                    .id("guide-setup-note")
            } else {
                txt(footer_text, ty::META, c.soft)
                    .truncate()
                    .id("guide-name-status")
                    .role(Role::Status)
            };
            setup
                .child(
                    row()
                        .items_start()
                        .gap(px(space::SM))
                        .when_some(stage, |v, stage| v.child(stage.flex_none()))
                        .child(companion.flex_1().min_w_0()),
                )
                .child(rule())
                .child(color)
                .child(
                    row()
                        .items_end()
                        .gap(px(space::SM))
                        .child(name.flex_1().min_w_0())
                        .children(actions.map(|v| v.flex_none())),
                )
                .child(footer)
        } else {
            setup
                .child(companion)
                .child(rule())
                .child(color)
                .child(name)
                .when(!self.chat.message.is_empty(), |v| {
                    v.child(
                        txt(self.chat.message.clone(), ty::META, c.soft)
                            .id("guide-name-status")
                            .role(Role::Status),
                    )
                })
                .child(note)
                .children(actions)
        }
    }

    pub(in crate::ui) fn guide_aside(&self, side: f32, week: bool, cx: &Cx) -> Div {
        col()
            .min_h_0()
            .child(self.guide_stage(side, cx).flex_1().min_h_0())
            .when(week, |v| v.child(self.guide_week(cx)))
    }

    pub(in crate::ui) fn guide_page(&self, cx: &Cx) -> Div {
        let editing = self.chat.editing();
        let first_visit = cfg!(target_os = "macos") && !self.chat.configured;
        let width = viewport().inner();
        let stack =
            width < 780. || (cfg!(target_os = "macos") && editing && viewport().height < 680.);
        // The compact conversation's portrait lives in its header. When the
        // keyboard hides that header, discard the previous frame's paint slot.
        #[cfg(target_os = "ios")]
        if stack && !editing && self.chat.library.is_none() && viewport().editing_landscape() {
            self.chat.slot.0.set(None);
        }
        let compact_edit = stack && editing;
        let pad = look().space(if stack { space::MD } else { space::XL });
        let inner = width;
        let left = (inner - pad)
            * if cfg!(target_os = "macos") && !editing {
                0.39
            } else {
                0.46
            };
        let side = if stack && !editing {
            48.
        } else if compact_edit {
            (viewport().height * 0.22).clamp(96., 120.)
        } else if stack {
            (viewport().height * 0.36).clamp(156., 296.)
        } else {
            // Leave enough room for the cape at the far end of a glide.
            (left * 0.84).min((viewport().height - 210.).clamp(180., 565.))
        };
        let week = !stack && !editing && viewport().height >= 715.;
        let setup_width = if compact_edit {
            inner - side - space::SM
        } else if stack {
            inner
        } else {
            inner - left - pad
        };
        let content = if editing {
            let setup_stage = compact_edit.then(|| self.guide_stage(side, cx));
            self.guide_setup(cx, setup_width, compact_edit, setup_stage)
        } else {
            #[cfg(target_os = "macos")]
            let conversation = div()
                .when(!stack && viewport().height >= 660., |v| {
                    material::surface(v, Level::Panel)
                        .rounded(px(look().corner(radius::CARD)))
                        .p(px(space::MD))
                })
                .flex()
                .flex_col()
                .size_full()
                .min_h_0()
                .min_w_0()
                .child(self.chat.transcript.clone());
            #[cfg(not(target_os = "macos"))]
            let conversation = self.conversation(cx, false);
            conversation
        };
        let split = if compact_edit {
            content
        } else if stack {
            col()
                .gap(px(pad))
                .when(editing || self.chat.library.is_some(), |v| {
                    v.child(self.guide_stage(side, cx).flex_none())
                })
                .child(content.when(!editing, |v| v.flex_1().min_h_0()))
        } else {
            #[cfg(target_os = "macos")]
            let aside = self.panels.guide_aside(side, week).map_or_else(
                || self.guide_aside(side, week, cx),
                |panel| col().min_h_0().child(panel),
            );
            #[cfg(not(target_os = "macos"))]
            let aside = self.guide_aside(side, week, cx);
            div()
                .flex()
                .gap(px(pad))
                .child(aside.w(px(left)).flex_none())
                .child(content.flex_1().min_w_0())
        };
        col()
            .when(editing, |v| {
                v.gap(px(if compact_edit { space::XS } else { space::LG }))
                    .child(title(
                        if first_visit {
                            "Meet your guide"
                        } else {
                            "Customize your guide"
                        },
                        if compact_edit {
                            ty::ROW_TITLE
                        } else {
                            ty::PAGE
                        },
                    ))
            })
            .child(split.when(!editing, |v| v.flex_1().min_h_0()))
            .when(!self.settings.error.is_empty(), |v| {
                v.child(txt(self.settings.error.clone(), ty::CONTROL, colors().soft))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Character, atomic, load_names, nickname};
    #[test]
    fn nicknames_survive_restart_and_preserve_originals() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("guide-names.json");
        let mut names = load_names(&path).unwrap();
        assert!(names.is_empty());
        names.insert(Character::Luma, nickname("  Luna 🌙 ").unwrap().into());
        names.insert(Character::Wisp, "Nova".into());
        atomic(&path, &serde_json::to_vec_pretty(&names).unwrap()).unwrap();
        let saved = load_names(&path).unwrap();
        assert_eq!(saved[&Character::Luma], "Luna 🌙");
        assert_eq!(saved[&Character::Wisp], "Nova");
        assert_eq!(Character::Wisp.name(), "Wisp");
        for bad in ["   ", "a\nb", "12345678901234567"] {
            assert!(nickname(bad).is_err());
        }
    }
}
