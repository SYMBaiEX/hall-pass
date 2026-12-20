//! Transport-independent contract. Only the adapter handles credentials, RPC
//! envelopes and remote thread identifiers. Nothing here depends on GPUI.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;

pub(super) const DEFAULT_MODEL: &str = "gpt-6-luna";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub provider: String,
    pub model: String,
    pub effort: String,
}

#[derive(Debug)]
pub(super) struct Model {
    pub id: String,
    pub label: String,
    pub efforts: Vec<String>,
    pub default_effort: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            provider: String::new(),
            model: DEFAULT_MODEL.into(),
            effort: String::new(),
        }
    }
}
impl Preferences {
    pub fn reconcile(&mut self, models: &[Model]) {
        if self.model.is_empty() && !matches!(self.provider.as_str(), "ollama" | "lmstudio") {
            self.model = DEFAULT_MODEL.into();
        }
        if let Some(model) = models.iter().find(|m| m.id == self.model)
            && !model.efforts.contains(&self.effort)
        {
            self.effort.clone_from(&model.default_effort);
        }
    }
}

pub(super) struct Prompt {
    pub nickname: String,
    pub voice: &'static str,
    pub message: String,
    pub location: String,
    pub recap: String,
    pub settings: Preferences,
    pub conversation: u64,
}
pub(super) enum Job {
    Connect { login: bool },
    Ask(Prompt),
}
pub(super) enum Outcome {
    SignedOut,
    Ready(Vec<Model>),
    Answer(String),
}
pub(super) type Result<T> = std::result::Result<T, &'static str>;
pub(super) trait Harness: Send {
    fn run(&mut self, job: Job, stream: &Stream) -> Result<Outcome>;
}

pub(super) enum Event {
    Status(&'static str),
    Text {
        replace: bool,
        text: String,
    },
    Tool {
        name: String,
        args: Value,
        reply: mpsc::Sender<Result<Value>>,
    },
    Done(Box<dyn Harness>, Result<Outcome>),
}
#[cfg(target_os = "macos")]
type Request = Arc<std::sync::OnceLock<ureq::Agent>>;

pub(super) struct Stream {
    #[cfg(target_os = "macos")]
    request: Request,
    sender: mpsc::SyncSender<Event>,
    stopped: Arc<AtomicBool>,
}
impl Stream {
    #[cfg(target_os = "macos")]
    pub fn track_request(&self, client: &ureq::Agent) -> Result<()> {
        // Each job has its own client. Check Stop after registering to cover
        // cancellation before the worker thread even started.
        self.request
            .set(client.clone())
            .map_err(|_| "Already connected")?;
        if self.stopped() {
            return Err("Stopped");
        }
        Ok(())
    }

    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
    pub fn send(&self, e: Event) -> Result<()> {
        self.sender.send(e).map_err(|_| "Guide disconnected")
    }
    pub fn tool(&self, name: String, args: Value) -> Result<Value> {
        let (reply, rx) = mpsc::channel();
        self.send(Event::Tool { name, args, reply })?;
        rx.recv_timeout(Duration::from_secs(5))
            .map_err(|_| "Guide unavailable")?
    }
}
pub(super) struct Run {
    #[cfg(target_os = "macos")]
    request: Request,
    pub events: mpsc::Receiver<Event>,
    stop: Arc<AtomicBool>,
}
impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        #[cfg(target_os = "macos")]
        if let Some(client) = self.request.get() {
            client.clone().shutdown();
        }
    }
}
impl Run {
    pub fn start(mut adapter: Box<dyn Harness>, job: Job) -> Self {
        let (sender, events) = mpsc::sync_channel(96);
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(target_os = "macos")]
        let request = Request::default();
        let stream = Stream {
            #[cfg(target_os = "macos")]
            request: request.clone(),
            sender,
            stopped: stop.clone(),
        };
        std::thread::spawn(move || {
            let result = adapter.run(job, &stream);
            let _ = stream.send(Event::Done(adapter, result));
        });
        Self {
            events,
            stop,
            #[cfg(target_os = "macos")]
            request,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_MODEL, Model, Preferences};
    fn model(id: &str) -> Model {
        Model {
            id: id.into(),
            label: id.into(),
            efforts: vec!["medium".into(), "low".into()],
            default_effort: "medium".into(),
        }
    }
    #[test]
    fn local_servers_require_an_explicit_model_and_do_not_inherit_effort() {
        let mut p = Preferences {
            provider: "ollama".into(),
            model: String::new(),
            effort: String::new(),
        };
        let mut local = model("tiny");
        local.efforts.clear();
        local.default_effort.clear();
        p.reconcile(std::slice::from_ref(&local));
        assert!(p.model.is_empty());
        p.model = "tiny".into();
        p.effort = "high".into();
        p.reconcile(&[local]);
        assert_eq!(p.model, "tiny");
        assert!(p.effort.is_empty());
    }

    #[test]
    fn luna_default_never_silently_selects_another_model() {
        let mut p: Preferences = serde_json::from_str(r#"{"provider":"codex"}"#).unwrap();
        p.reconcile(&[model("alternative")]);
        assert_eq!(p.model, "gpt-6-luna");
        p.reconcile(&[model("alternative"), model(DEFAULT_MODEL)]);
        assert_eq!(p.model, "gpt-6-luna");
        assert_eq!(p.effort, "medium");
        p.model = "alternative".into();
        p.effort = "low".into();
        p.reconcile(&[model(DEFAULT_MODEL), model("alternative")]);
        assert_eq!(p.model, "alternative");
        assert_eq!(p.effort, "low");
    }
}
