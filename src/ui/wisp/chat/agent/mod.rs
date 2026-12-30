//! The Guide owns conversation state and presentation. A harness gets a
//! bounded request and can only ask the UI for the capabilities in tools.rs.
#[cfg(not(target_os = "ios"))]
mod codex;
#[cfg_attr(
    target_os = "ios",
    allow(dead_code, reason = "No remote Guide adapter on iOS")
)]
mod engine;
#[cfg(feature = "visual-tests")]
mod fixture;
#[cfg(target_os = "macos")]
mod native;
mod panel;
mod tools;
use super::*;
use engine::{Event, Harness, Job, Model, Outcome, Preferences, Prompt, Run};

#[derive(Clone, Copy)]
pub(in crate::ui) enum Control {
    Settings,
    Local,
    Connect(usize),
    Login,
    Model(usize),
    Effort(usize),
    Stop,
    Retry,
    Reset,
}

struct Backend {
    id: &'static str,
    label: &'static str,
    create: fn() -> Box<dyn Harness>,
}
const BACKENDS: &[Backend] = &[
    #[cfg(not(target_os = "ios"))]
    Backend {
        id: "codex",
        label: "ChatGPT via Codex",
        create: || Box::<codex::Codex>::default(),
    },
    #[cfg(feature = "visual-tests")]
    Backend {
        id: "fixture",
        label: "Test adapter",
        create: || Box::<fixture::Fixture>::default(),
    },
    #[cfg(target_os = "macos")]
    Backend {
        id: "ollama",
        label: "Ollama",
        create: || Box::new(native::Server::Ollama),
    },
    #[cfg(target_os = "macos")]
    Backend {
        id: "lmstudio",
        label: "LM Studio",
        create: || Box::new(native::Server::Studio),
    },
];
impl Backend {
    fn enabled(&self) -> bool {
        match self.id {
            #[cfg(feature = "visual-tests")]
            "fixture" => offline() && home().join(".test-profile").is_file(),
            _ => !offline(),
        }
    }
}
#[derive(Default)]
pub(super) struct Agent {
    prefs: Preferences,
    #[cfg(target_os = "macos")]
    installed: Vec<(&'static str, &'static str)>,
    models: Vec<Model>,
    adapter: Option<Box<dyn Harness>>,
    task: Option<Task<()>>,
    pub pending: Option<Turn>,
    conversation: u64,
    has_thread: bool,
    signed_out: bool,
    status: &'static str,
    pub last_delta: Option<Instant>,
    pub started: Option<Instant>,
    failed: bool,
    save_error: bool,
}
fn short(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn excerpt(turns: &[Turn], provider: &str) -> String {
    // Never upload local practice, interrupted replies, or other conversations.
    let mut pairs = turns
        .iter()
        .rev()
        // Codex was the only production adapter before provider tags.
        .filter(|t| t.topic == AgentReply && t.provider.as_deref().unwrap_or("codex") == provider)
        .take(3)
        .map(|t| [short(&t.question, 240), short(&t.reply, 480)])
        .collect::<Vec<_>>();
    if pairs.is_empty() {
        return String::new();
    }
    pairs.reverse();
    serde_json::to_string(&pairs).unwrap_or_default()
}
impl Agent {
    pub fn load() -> Self {
        let prefs = hall_pass::read(&home().join("guide-provider.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            prefs,
            ..Self::default()
        }
    }
    fn save(&mut self) {
        self.save_error = serde_json::to_vec(&self.prefs)
            .ok()
            .and_then(|bytes| atomic(&home().join("guide-provider.json"), &bytes).ok())
            .is_none();
    }
    pub fn remote(&self) -> bool {
        self.backend().is_some()
    }
    fn backend(&self) -> Option<&'static Backend> {
        BACKENDS
            .iter()
            .find(|b| b.id == self.prefs.provider && b.enabled())
    }
    pub fn ready(&self) -> bool {
        self.models.iter().any(|m| m.id == self.prefs.model)
    }
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }
    pub fn streaming(&self) -> bool {
        self.pending.is_some() && self.busy()
    }
    pub fn reset(&mut self) {
        self.has_thread = false;
        self.conversation += 1;
        if self.pending.take().is_some() {
            self.task = None;
            self.failed = false;
            self.last_delta = None;
            self.status = "";
        }
    }
    pub fn status(&self) -> &str {
        if !self.status.is_empty() {
            return self.status;
        }
        if self.signed_out {
            return "Sign in with ChatGPT";
        }
        if self.models.is_empty() {
            return "Connect a model in Chat settings.";
        }
        if !self.ready() {
            return "Selected model unavailable. Choose a model below.";
        }
        match self.backend() {
            Some(b) if b.id == "codex" => "Connected to ChatGPT",
            Some(b) => b.label,
            None => "On device",
        }
    }
    fn launch(&mut self, job: Job, cx: &mut Cx) {
        let Some(backend) = self.backend() else {
            return;
        };
        if self.busy() {
            return;
        }
        self.status = match job {
            Job::Connect { .. } => "Connecting…",
            Job::Ask(_) => "Thinking…",
        };
        self.failed = false;
        self.has_thread = false;
        self.last_delta = None;
        self.started = Some(Instant::now());
        let adapter = self.adapter.take().unwrap_or_else(backend.create);
        let run = Run::start(adapter, job);
        let mut delivery = Delivery::default();
        // Drain small deltas together. An inactive Guide has no polling timer.
        self.task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(if delivery.writing() {
                        16
                    } else {
                        40
                    }))
                    .await;
                if !this
                    .update(cx, |h, cx| h.poll_guide(&run, &mut delivery, cx))
                    .unwrap_or(false)
                {
                    break;
                }
            }
        }));
    }
}
// Keep transport bursts out of the display clock. The task owns the buffer,
// so Stop or changing conversations drops any queued text with the worker.
#[derive(Default)]
struct Delivery {
    target: String,
    last: u64,
    done: bool,
    backlog: bool,
}
impl Delivery {
    fn writing(&self) -> bool {
        self.done || self.backlog
    }

    fn advance(&mut self, visible: &mut String, ms: u64, animate: bool) -> (bool, bool) {
        if !animate {
            let changed = *visible != self.target;
            if changed {
                visible.clone_from(&self.target);
            }
            self.backlog = false;
            return (changed, self.done);
        }
        if ms < dialogue::THINK_MS {
            return (false, false);
        }
        let mut changed = false;
        if !self.target.starts_with(visible.as_str()) {
            // A provider can revise a partial result. Keep the common prefix.
            let same = visible
                .chars()
                .zip(self.target.chars())
                .take_while(|(a, b)| a == b)
                .map(|(c, _)| c.len_utf8())
                .sum();
            visible.truncate(same);
            changed = true;
        }
        let rest = &self.target[visible.len()..];
        if !rest.is_empty() {
            let dt = ms.saturating_sub(self.last).clamp(1, 40) as usize;
            // Bound individual bursts, while letting a final-only response
            // catch up faster than a provider's ordinary token cadence.
            let rate = (90 + rest.len() / 3).min(480);
            let count = (dt * rate).div_ceil(1000);
            let end = rest
                .char_indices()
                .nth(count)
                .map_or(rest.len(), |(i, _)| i);
            visible.push_str(&rest[..end]);
            self.last = ms;
            changed = true;
        }
        self.backlog = *visible != self.target;
        let delay = ink::SETTLE;
        (
            changed,
            self.done && *visible == self.target && ms >= self.last + delay,
        )
    }
}

impl Hall {
    pub(in crate::ui) fn agent_control(&mut self, control: Control, w: &mut Window, cx: &mut Cx) {
        use Control::*;
        let a = &mut self.chat.agent;
        match control {
            Settings => {
                self.customize(appearance::Change::Tab(appearance::CHAT_TAB), w, cx);
                if !self.settings.open {
                    self.customize(appearance::Change::Toggle, w, cx);
                }
                return;
            }
            Stop => {
                self.chat.stop_remote(look().crew.selected);
                return;
            }
            Retry => {
                if !a.failed {
                    return;
                }
                if a.ready()
                    && let Some(turn) = a.pending.take()
                {
                    self.ask_guide(turn.question, cx);
                }
                return;
            }
            _ if a.busy() => return,
            Reset | Local => {
                if matches!(control, Reset) {
                    a.prefs = Preferences::default();
                }
                if matches!(a.prefs.provider.as_str(), "lmstudio" | "ollama") {
                    a.prefs = Preferences::default();
                }
                a.prefs.provider.clear();
                a.adapter = None;
                a.models.clear();
                a.signed_out = false;
                a.status = "";
                a.reset();
            }
            Connect(_) | Login => {
                if let Connect(i) = control {
                    let Some(backend) = BACKENDS.get(i).filter(|b| b.enabled()) else {
                        return;
                    };
                    if a.prefs.provider != backend.id
                        && (!a.prefs.provider.is_empty() || backend.id != "codex")
                    {
                        a.prefs = Preferences::default();
                        if matches!(backend.id, "ollama" | "lmstudio") {
                            a.prefs.model.clear();
                        }
                    }
                    a.prefs.provider = backend.id.into();
                }
                if a.pending.is_some() {
                    self.chat.stop_remote(look().crew.selected);
                }
                let a = &mut self.chat.agent;
                a.signed_out = false;
                a.models.clear();
                a.adapter = None;
                a.launch(
                    Job::Connect {
                        login: matches!(control, Login),
                    },
                    cx,
                );
            }
            Model(i) => {
                let Some(m) = a.models.get(i) else { return };
                a.prefs.model.clone_from(&m.id);
                a.prefs.effort.clone_from(&m.default_effort);
            }
            Effort(i) => {
                let Some(e) = a
                    .models
                    .iter()
                    .find(|m| m.id == a.prefs.model)
                    .and_then(|m| m.efforts.get(i))
                else {
                    return;
                };
                a.prefs.effort.clone_from(e);
            }
        }
        self.chat.agent.save();
        self.chat.pulse.update(cx, |_, cx| cx.notify());
    }
    pub(super) fn ask_guide(&mut self, question: String, cx: &mut Cx) {
        let id = look().crew.selected;
        let prompt = Prompt {
            nickname: self.chat.name(id).into(),
            voice: match id {
                Character::Wisp => "A gentle ghost. Offer a small clue, then invite a prediction.",
                Character::Kip => "An upbeat pilot. Break down a challenge into short missions.",
                Character::Luma => {
                    "An inquisitive sky ray. Give a visual analogy before the formal idea."
                }
                Character::Byte => {
                    "A precise little robot. Use tiny worked examples and trace each step."
                }
                Character::Puff => {
                    "A playful explorer. Suggest experiments and celebrate discoveries."
                }
                Character::Sol => "A sunny coach. Recognize progress and suggest one next action.",
            },
            message: question.clone(),
            location: tools::location(self),
            recap: if self.chat.agent.has_thread && self.chat.agent.prefs.provider == "codex" {
                String::new()
            } else {
                excerpt(self.chat.book.turns(), &self.chat.agent.prefs.provider)
            },
            settings: self.chat.agent.prefs.clone(),
            conversation: self.chat.agent.conversation,
        };
        let lesson = self.chat_context().map(|l| l.key.to_owned());
        let chat = &mut self.chat;
        chat.spoken.get_mut().begin_stream();
        chat.typing = None;
        chat.ink = ink::Ink::default();
        chat.reaction = Some((Instant::now(), Emotion::Thinking));
        chat.error = None;
        chat.composing = None;
        chat.agent.pending = Some(Turn {
            provider: Some(chat.agent.prefs.provider.clone()),
            offers: vec![],
            sent_at: None,
            question,
            reply: String::new(),
            topic: AgentReply,
            lesson,
        });
        chat.agent.launch(Job::Ask(prompt), cx);
        chat.show_latest();
    }
    fn poll_guide(&mut self, run: &Run, delivery: &mut Delivery, cx: &mut Cx) -> bool {
        let mut changed = false;
        let mut finished = false;
        for _ in 0..96 {
            if delivery.done {
                break;
            }
            let event = match run.events.try_recv() {
                Ok(e) => e,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(_) => {
                    self.chat.agent.failure("The guide disconnected.");
                    finished = true;
                    changed = true;
                    break;
                }
            };
            let a = &mut self.chat.agent;
            changed |= !matches!(&event, Event::Text { .. } if a.status == "Writing…");
            match event {
                Event::Status(s) => a.status = s,
                Event::Tool { name, args, reply } => {
                    a.status = if name == "study" {
                        "Checking Hall Pass…"
                    } else {
                        "Preparing an action…"
                    };
                    let _ = reply.send(self.guide_tool(&name, &args));
                }
                Event::Text { replace, text } => {
                    if replace {
                        delivery.target.clear();
                    }
                    delivery.target.push_str(&text);
                    delivery.backlog = true;
                    a.last_delta = Some(Instant::now());
                    a.status = "Writing…";
                }
                Event::Done(adapter, result) => {
                    if result.is_ok() {
                        a.adapter = Some(adapter);
                    }
                    a.status = "";
                    match result {
                        Ok(Outcome::SignedOut) => a.signed_out = true,
                        Ok(Outcome::Ready(models)) => {
                            a.signed_out = false;
                            a.models = models;
                            a.prefs.reconcile(&a.models);
                            a.save();
                        }
                        Ok(Outcome::Answer(text)) => {
                            delivery.target = text;
                            delivery.done = true;
                            a.last_delta = Some(Instant::now());
                            a.status = "Writing…";
                            break;
                        }
                        Err(e) => a.failure(e),
                    }
                    a.task = None;
                    finished = true;
                    break;
                }
            }
        }
        if !finished && delivery.writing() {
            let chat = &mut self.chat;
            let ms = chat.elapsed();
            let animate = !self.p.reduce_motion && !cx.reduce_motion();
            if let Some(turn) = &mut chat.agent.pending {
                let (advanced, settled) = delivery.advance(&mut turn.reply, ms, animate);
                if advanced {
                    chat.ink.update_stream(&turn.reply, ms);
                    #[cfg(target_os = "macos")]
                    {
                        changed |= chat.ink.prepare_stream(
                            &turn.reply,
                            &delivery.target,
                            animate && self.page == Page::Guide && !self.settings.open,
                        );
                    }
                    #[cfg(not(target_os = "macos"))]
                    {
                        changed = true;
                    }
                    chat.agent.last_delta = Some(Instant::now());
                }
                if settled {
                    let id = look().crew.selected;
                    let mut turn = chat.agent.pending.take().unwrap();
                    chat.agent.task = None;
                    chat.agent.status = "";
                    chat.spoken
                        .get_mut()
                        .finish_stream(Instant::now(), id, &turn.reply);
                    tools::complete_offers(&self.lib, &mut turn);
                    chat.store_agent_turn(id, turn);
                    finished = true;
                    changed = true;
                }
            }
        }
        if changed {
            let chat = &mut self.chat;
            if finished && let Some(turn) = &mut chat.agent.pending {
                if chat.agent.failed {
                    turn.reply = std::mem::take(&mut delivery.target);
                }
                chat.spoken.get_mut().abort_stream();
            }
            chat.pulse.update(cx, |_, cx| cx.notify());
            if self.settings.open
                || (self.page == Page::Guide && (finished || !cfg!(target_os = "macos")))
            {
                cx.notify()
            }
        }
        !finished
    }
}
impl Agent {
    fn failure(&mut self, why: &'static str) {
        self.task = None;
        self.failed = true;
        self.status = why;
    }
}
impl Chat {
    pub(super) fn stop_remote(&mut self, id: Character) {
        self.spoken.get_mut().cancel();
        let a = &mut self.agent;
        a.task = None;
        a.status = "";
        a.failed = false;
        if let Some(mut t) = a.pending.take() {
            // The adapter may have completed while the last words were being drawn.
            // Do not resume a provider thread containing a discarded answer.
            a.adapter = None;
            t.topic = Interrupted;
            t.offers.clear();
            if !t.reply.is_empty() {
                t.reply.push_str("\n\n");
            }
            t.reply.push_str("Response stopped.");
            self.store_agent_turn(id, t);
        }
    }
    fn store_agent_turn(&mut self, id: Character, turn: Turn) {
        let topic = turn.topic;
        if self.commit(id, Edit::Send(turn.clone())) {
            self.agent.has_thread = topic == AgentReply;
            self.topic = topic;
            self.reaction = Some((Instant::now(), Emotion::Encouraging));
        } else {
            self.agent.pending = Some(turn);
            self.agent.adapter = None;
        }
    }
}
impl Agent {
    pub fn reconnect(&mut self, cx: &mut Cx) {
        self.launch(Job::Connect { login: false }, cx);
    }
}
#[cfg(test)]
mod tests {
    use super::{AgentReply, Interrupted, LessonHint, Turn, excerpt};
    #[test]
    fn burst_revisions_and_reduced_motion() {
        let mut d = super::Delivery {
            target: "hello 🎓".repeat(32),
            ..Default::default()
        };
        let mut v = String::new();
        assert_eq!(d.advance(&mut v, 0, true), (false, false));
        assert_eq!(d.advance(&mut v, 500, true), (true, false));
        assert!(!v.is_empty() && v.len() < d.target.len());
        d.target = "hi 🌕".into();
        d.done = true;
        assert!(!d.advance(&mut v, 520, true).1);
        d.advance(&mut v, 550, true);
        assert!(d.advance(&mut v, 850, true).1);
        assert_eq!(v, d.target);
        d.target = "**bold**".repeat(500);
        assert!(d.advance(&mut v, 851, false).1);
        assert_eq!(v, d.target);
    }

    #[test]
    fn recap_is_bounded_and_excludes_local_and_interrupted_turns() {
        let turns = [
            AgentReply,
            AgentReply,
            AgentReply,
            AgentReply,
            LessonHint,
            Interrupted,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, topic)| Turn {
            provider: None,
            offers: vec![],
            sent_at: None,
            question: format!("question-{i}"),
            reply: "🎓".repeat(5000),
            topic,
            lesson: None,
        })
        .collect::<Vec<_>>();
        let recap = excerpt(&turns, "codex");
        assert!(excerpt(&turns, "ollama").is_empty());
        assert!(!recap.contains("question-0"));
        assert!(!recap.contains("question-4"));
        assert!(!recap.contains("question-5"));
        assert!(recap.contains("question-3"));
        assert!(recap.chars().count() < 1500);
    }
}
