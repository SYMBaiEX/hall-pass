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
use rig::Emotion;
use stage::glint;
use std::cell::RefCell;
use std::{collections::HashMap, path::Path};

type Names = HashMap<Character, String>;

const COMPOSER_ROWS: usize = 4;
const COMPACT_COMPOSER_ROWS: usize = 2;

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

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(in crate::ui) enum Choice {
    Start,
    Next,
    Progress,
    Explore,
    Quiz(usize),
    Answer(usize, usize),
    Hello,
    CheckIn,
    LessonTask,
    LessonHint,
    Introduce,
    Hint(usize),
    Thanks,
    Win,
    Stuck,
    Unknown,
    AgentReply,
    Interrupted,
    Submit,
    History,
    BackToChat,
    NewChat,
    OpenChat(u64),
    RenameChat(u64),
    SaveTitle,
    PinChat(u64),
    DeleteChat(u64),
    ConfirmDelete,
    Earlier,
    Latest,
    Save,
    ResetName,
    EditGuide,
    Preview(Character),
    Tint(Option<u32>),
    CancelEdit,
    Wave,
    ToggleVoice,
}
use Choice::*;

struct Question {
    prompt: &'static str,
    options: [&'static str; 3],
    correct: usize,
    hint: &'static str,
    explanation: &'static str,
}
const QUIZ: &[Question] = &[
    Question {
        prompt: "A number doubles three times, starting at 2. What do you get?",
        options: ["6", "8", "16"],
        correct: 2,
        hint: "Start at 2. Write down the result each time you multiply by 2. You need three results.",
        explanation: "Double 2 to get 4, then 8, then 16.",
    },
    Question {
        prompt: "You have 8 sorted cards and rule out half each time. How many cuts leave just one card?",
        options: ["2", "3", "4"],
        correct: 1,
        hint: "One cut leaves 4 cards. How many more halvings does it take to reach 1?",
        explanation: "Three cuts take you from 8 to 4 to 2 to 1. That’s the idea behind binary search.",
    },
    Question {
        prompt: "A folder has 5 files. You copy 2 of them into the same folder with new names. How many files are there now?",
        options: ["7", "5", "3"],
        correct: 0,
        hint: "The two files have new names. Do the originals disappear when you make a copy?",
        explanation: "Copying leaves the originals in place, so the two new files bring the total to 7.",
    },
];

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
    pulse: Entity<()>,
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
        cx.subscribe(&search, |h, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                h.chat.list_scroll.set_offset(Default::default());
                cx.notify();
            }
        })
        .detach();
        let rename = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&rename, w, |h, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                h.act(Act::Chat(SaveTitle), w, cx);
            }
        })
        .detach();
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
            pulse: cx.new(|_| ()),
            composing: None,
            composer_focused: false,
            slot: StageSlot::default(),
            configured: home().join("guide-names.json").is_file() || look().crew != Crew::default(),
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
    fn elapsed(&self) -> u64 {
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

                        if h.page == Page::Guide {
                            cx.notify();
                        } else {
                            chat.pulse.update(cx, |_, cx| cx.notify());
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
                w.focus(&self.focus, cx);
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
                (
                    learning::week(&self.p, date, self.p.goal()),
                    self.p.days.contains(&date)
                        || self.p.history.iter().any(|(_, d, _)| *d == date),
                )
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
        } else if self.page != Page::Guide {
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
        let answered = dense && !self.chat.book.turns().is_empty();
        let mut options = Vec::new();
        let mut option = |label: &'static str, act: Act| {
            let tile = key_chip(cx, label, false, act);
            #[cfg(feature = "visual-tests")]
            let tile = smoke::companion::probe(tile, label);
            options.push(tile);
        };
        let studying = self.chat_context().is_some();
        if studying && !matches!(self.chat.topic, Quiz(_) | Hint(_)) {
            option("Lesson hint", Act::Chat(LessonHint));
            option("Assignment", Act::Chat(LessonTask));
        }
        match self.chat.topic {
            Next if !studying => {
                if let Some(key) = self
                    .chat
                    .book
                    .turns()
                    .last()
                    .and_then(|t| t.lesson.as_ref())
                    && let Some((m, _, _, l)) = self.lib.lookup(key)
                {
                    let action = if self.p.done(m, l) {
                        Act::QuestReview(key.clone())
                    } else {
                        Act::Go(Page::Study(key.clone()))
                    };
                    option("Open lesson", action);
                } else {
                    option("Browse modules", Act::Go(Page::Shop));
                }
                option("View study plan", Act::Go(Page::Plan));
            }
            Progress => {
                option("See achievements", Act::Go(Page::Awards));
                option("Adjust weekly goal", Act::Go(Page::Profile));
            }
            Explore => {
                option("Find a lesson", Act::Finder);
                option("Browse paths", Act::Go(Page::Paths));
            }
            Quiz(i) | Hint(i) => {
                for (n, label) in QUIZ[i].options.iter().enumerate() {
                    option(label, Act::Chat(Answer(i, n)));
                }
                if matches!(self.chat.topic, Quiz(_)) {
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
                if let Some(t) = self.chat.book.turns().last() {
                    option("Search courses", Act::SearchCourses(t.question.clone()));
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
                if self.chat.book.turns().is_empty() {
                    option("How are you?", Act::Chat(CheckIn));
                }
            }
        }
        if !answered
            && (!studying || matches!(self.chat.topic, Quiz(_) | Hint(_)))
            && matches!(
                self.chat.topic,
                Next | Progress | Explore | Quiz(_) | Hint(_) | Answer(..) | Unknown
            )
        {
            option("More topics", Act::Chat(Start));
        }
        row().flex_wrap().gap(px(space::XS)).children(options)
    }

    fn welcome_chat(&self, cx: &Cx, name: &str, id: Character) -> Div {
        let c = colors();
        let next = learning::recommended_lesson(&self.lib, &self.p, today())
            .and_then(|(key, _)| self.lib.lookup(&key))
            .map_or("Find your starting point", |(_, _, _, lesson)| {
                &lesson.title
            });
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
        if let Some(mode) = chat.library {
            return frame
                .child(chat.library_view(mode, cx))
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
        let bubble = |user: bool| {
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
        };
        // Follow changes in reply height, composer wrapping and window size
        // only while the learner is reading at the end.
        if chat.at_latest() {
            chat.show_latest();
        }
        let welcome = !compact
            && chat.book.turns().is_empty()
            && chat.agent.pending.is_none()
            && viewport().height >= 660.;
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
            .when(
                !welcome && chat.book.turns().is_empty() && chat.agent.pending.is_none(),
                |v| {
                    v.child(bubble(false).child(txt(
                        format!("Hi, I’m {name}. {}", dialogue::greeting(id)),
                        type_size,
                        c.ink,
                    )))
                },
            );
        if welcome {
            thread = thread
                .child(
                    self.welcome_chat(cx, name, id)
                        .w_full()
                        .max_w(px(560.))
                        .self_center(),
                )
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
                self.rich_reply(cx, turn, compact)
            } else {
                bubble(false).child(txt(text.to_owned(), type_size, c.ink))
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
        if let Some(t) = &chat.agent.pending {
            let mut exchange = col()
                .flex_none()
                .min_w_0()
                .gap(px(if cramped { space::TINY } else { space::XS }))
                .child(bubble(true).child(txt(t.question.clone(), type_size, c.on_primary)));
            let animate = streaming && !self.p.reduce_motion && !cx.reduce_motion();
            if animate && t.reply.is_empty() {
                exchange = exchange.child(bubble(false).child(chat.ink.thinking()));
            } else if animate && ink::Ink::simple(&t.reply) {
                exchange =
                    exchange.child(bubble(false).child(chat.ink.measure(&t.reply, type_size)));
            } else if !t.reply.is_empty() {
                exchange = exchange.child(
                    col()
                        .flex_none()
                        .min_w_0()
                        .child(reader::rich(&t.reply, self.p.large)),
                );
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
        let collapse_suggestions =
            dense && !chat.book.turns().is_empty() && !matches!(chat.topic, Quiz(_) | Hint(_));
        let heading = if dense {
            let status = SharedString::from(if streaming {
                format!("{name} · {}", chat.provider_status())
            } else if typing {
                format!("{name} is typing…")
            } else if let Some(item) = lesson.as_ref() {
                format!("{name} · {}", item.title)
            } else {
                format!("{name} · {}", chat.provider_status())
            });
            row()
                .gap(px(space::XS))
                .when(self.page == Page::Guide, |v| {
                    v.child(
                        self.guide_stage(if cramped { 24. } else { 28. }, cx)
                            .flex_none(),
                    )
                })
                .when(self.page != Page::Guide, |v| {
                    v.child(icon(
                        if lesson.is_some() {
                            "book-open"
                        } else {
                            "sparkles"
                        },
                        mark::SMALL,
                        c.accent,
                    ))
                })
                .child(
                    txt(status.clone(), ty::META, c.soft)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .id("guide-chat-title")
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
                                } else if self.page == Page::Guide {
                                    let rank =
                                        achievements::Journey::rank_for(self.p.completed.len());
                                    format!(
                                        "{name}  ·  {}  ·  {}",
                                        achievements::Journey::ranks()[rank].name,
                                        chat.provider_status()
                                    )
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
            .child(
                heading
                    .flex_none()
                    .pb(px(if dense { 0. } else { space::XS })),
            )
            .child(rule())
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
                    && chat.agent.pending.is_none()
                    && !collapse_suggestions
                    && (!chat.agent.remote() || chat.book.turns().is_empty()),
                |v| v.child(self.suggestions(cx, dense).flex_none()),
            )
            .when(chat.agent.failed(), |v| v.child(chat.agent.footer(cx)))
            .child(chat.compose_panel(cx, name, dense).when(cramped, |v| {
                v.gap(px(space::TINY)).px(px(space::XS)).py(px(space::TINY))
            }))
    }
}

// The floating view borrows the Hall conversation, including its input and
// scroll position. Only reply ticks invalidate it during the animation.
pub(super) struct MiniChat(Entity<Hall>);
impl MiniChat {
    pub(super) fn new(hall: Entity<Hall>, cx: &mut Context<Self>) -> Self {
        cx.observe(&hall, |_, _, cx| cx.notify()).detach();
        let pulse = hall.read(cx).chat.pulse.clone();
        cx.observe(&pulse, |_, _, cx| cx.notify()).detach();
        Self(hall)
    }
}
impl Render for MiniChat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        reset_ids();
        self.0.update(cx, |h, cx| h.conversation(cx, true))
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
        col().items_center().justify_center().child(sky)
    }

    fn guide_setup(&self, cx: &Cx, available: f32, compact: bool, stage: Option<Div>) -> Div {
        let crew = self.chat.preview();
        let c = colors();
        let picker_gap = if compact { space::TINY } else { space::XS };
        let control_gap = if compact { space::TINY } else { space::XS };
        let section_gap = if compact { space::XS } else { space::LG };
        let field_gap = if compact { space::TINY } else { space::SM };
        let label_size = if compact { ty::CONTROL } else { ty::BODY };
        let greeting_size = if compact { ty::META } else { ty::CONTROL };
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
        let companion = field("Choose your companion")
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
        let note_text = if compact {
            "Chats, name and color stay on this device."
        } else {
            "Each companion keeps its own chats, name and color on this device."
        };
        let note = txt(note_text, ty::META, c.soft);
        let save = key_button(cx, "Save guide", "check", Act::Chat(Save), true);
        #[cfg(feature = "visual-tests")]
        let save = smoke::companion::probe(save, "Save guide");
        let actions = row()
            .gap(px(space::XS))
            .child(save)
            .when(self.chat.configured, |v| {
                v.child(key_button(cx, "Cancel", "", Act::Chat(CancelEdit), false))
            });
        let setup = col().justify_center().gap(px(section_gap));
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
                        .child(actions.flex_none()),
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
                .child(actions)
        }
    }

    pub(in crate::ui) fn guide_page(&self, cx: &Cx) -> Div {
        let editing = self.chat.editing();
        let width = viewport().inner();
        let stack = width < 780.;
        let compact_edit = stack && editing;
        let pad = look().space(if stack { space::MD } else { space::XL });
        let inner = width;
        let left = (inner - pad) * 0.46;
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
            self.conversation(cx, false)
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
            div()
                .flex()
                .gap(px(pad))
                .child(
                    col()
                        .w(px(left))
                        .flex_none()
                        .min_h_0()
                        .child(self.guide_stage(side, cx).flex_1().min_h_0())
                        .when(week, |v| v.child(self.guide_week(cx))),
                )
                .child(content.flex_1().min_w_0())
        };
        col()
            .when(editing, |v| {
                v.gap(px(if compact_edit { space::XS } else { space::LG }))
                    .child(title(
                        "Customize your guide",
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
