//! Finder launches don't normally inherit shell paths. Discovery checks
//! install locations only. No server is contacted until the learner opts in.
use super::engine::*;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    time::Duration,
};

pub(super) fn binary(name: &str) -> Option<PathBuf> {
    let mut dirs = vec![];
    let mut apps = vec![PathBuf::from("/Applications")];
    if let Some(home) = dirs::home_dir() {
        for dir in [
            ".local/bin",
            ".npm-global/bin",
            ".bun/bin",
            ".lmstudio/bin",
            ".opencode/bin",
            "Library/pnpm",
        ] {
            dirs.push(home.join(dir));
        }
        apps.push(home.join("Applications"));
    }
    if name == "codex" {
        for app in apps {
            dirs.push(
                app.join("ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS"),
            );
            dirs.push(app.join("Codex.app/Contents/Resources"));
        }
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path).filter(|p| p.is_absolute()));
    }
    dirs.into_iter().map(|dir| dir.join(name)).find(|p| {
        p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

fn detected(id: &str) -> bool {
    let (cli, app) = match id {
        "codex" => return binary("codex").is_some(),
        "lmstudio" => ("lms", "LM Studio.app"),
        "ollama" => ("ollama", "Ollama.app"),
        "claude" => ("claude", "Claude.app"),
        "opencode" => ("opencode", "OpenCode.app"),
        _ => return false,
    };
    PathBuf::from("/Applications").join(app).is_dir()
        || dirs::home_dir().is_some_and(|p| p.join("Applications").join(app).is_dir())
        || binary(cli).is_some()
}

pub(super) fn installed() -> Vec<(&'static str, &'static str)> {
    [
        ("codex", "Codex"),
        ("ollama", "Ollama"),
        ("lmstudio", "LM Studio"),
        ("claude", "Claude"),
        ("opencode", "OpenCode"),
    ]
    .into_iter()
    .filter(|(id, _)| detected(id))
    .collect()
}

// Both applications expose the same OpenAI-compatible loopback interface.
// Never follow a redirect, forward through a proxy, or offer execution tools.
pub(super) enum Server {
    Ollama,
    Studio,
}
const INVALID: &str = "Couldn’t read the model response. Check the local server.";
const LIMIT: u64 = 2 * 1024 * 1024;
fn models(body: &[u8]) -> Result<Vec<Model>> {
    let list: Value = serde_json::from_slice(body).map_err(|_| INVALID)?;
    let mut models = Vec::new();
    for entry in list["data"].as_array().ok_or(INVALID)?.iter().take(256) {
        if let Some(id) = entry["id"].as_str().filter(|id| {
            !id.trim().is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)
        }) {
            models.push(Model {
                id: id.into(),
                label: id.into(),
                efforts: vec![],
                default_effort: String::new(),
            });
        }
    }
    if models.is_empty() {
        return Err("Load a chat model in your local server, then refresh.");
    }
    Ok(models)
}

fn answer(body: impl Read, mut emit: impl FnMut(&str) -> Result<()>) -> Result<String> {
    let mut answer = String::new();
    for line in BufReader::new(body.take(LIMIT)).lines() {
        let line = line.map_err(|_| INVALID)?;
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            continue;
        };
        if data == "[DONE]" && !answer.trim().is_empty() {
            return Ok(answer);
        }
        let chunk: Value = serde_json::from_str(data).map_err(|_| INVALID)?;
        if chunk.get("error").is_some() {
            return Err(INVALID);
        }
        if let Some(text) = chunk["choices"][0]["delta"]["content"].as_str() {
            if answer.len() + text.len() > 128 * 1024 {
                return Err("Reply too long. Try a narrower question.");
            }
            answer.push_str(text);
            emit(text)?;
        }
    }
    Err(INVALID)
}

impl Harness for Server {
    fn run(&mut self, job: Job, stream: &Stream) -> Result<Outcome> {
        let (base, unavailable) = match self {
            Self::Ollama => ("http://127.0.0.1:11434/v1", "Start Ollama, then refresh."),
            Self::Studio => (
                "http://127.0.0.1:1234/v1",
                "Start the LM Studio server on port 1234, then refresh.",
            ),
        };
        let client = ureq::Agent::new_with_config(
            hall_pass::http_config()
                .proxy(None)
                .max_redirects(0)
                .timeout_connect(Some(Duration::from_secs(2)))
                .timeout_global(Some(Duration::from_secs(if matches!(job, Job::Ask(_)) {
                    120
                } else {
                    5
                })))
                .build(),
        );
        stream.track_request(&client)?;
        match job {
            Job::Connect { .. } => {
                let mut response = client
                    .get(format!("{base}/models"))
                    .call()
                    .map_err(|_| unavailable)?;
                let body = response
                    .body_mut()
                    .with_config()
                    .limit(LIMIT)
                    .read_to_vec()
                    .map_err(|_| INVALID)?;
                Ok(Outcome::Ready(models(&body)?))
            }
            Job::Ask(p) => {
                let mut messages = vec![json!({"role":"system", "content":format!(
                    "You are a Hall Pass study guide. {} Teach using small examples. You have no access to the learner’s files, assignments or progress.", p.voice)})];
                if let Ok(recap) = serde_json::from_str::<Vec<[String; 2]>>(&p.recap) {
                    for [q, a] in recap {
                        messages.push(json!({"role":"user","content":q}));
                        messages.push(json!({"role":"assistant","content":a}));
                    }
                }
                messages.push(json!({"role":"user","content":p.message}));
                let request = json!({"model":p.settings.model,"stream":true,"messages":messages});
                let mut response = client
                    .post(format!("{base}/chat/completions"))
                    .header("Content-Type", "application/json")
                    .send(request.to_string())
                    .map_err(|_| unavailable)?;
                answer(response.body_mut().as_reader(), |text| {
                    if stream.stopped() {
                        return Err("Stopped");
                    }
                    stream.send(Event::Text {
                        replace: false,
                        text: text.into(),
                    })
                })
                .map(Outcome::Answer)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stop_interrupts_a_stalled_local_response() {
        use std::{io::Write, net::TcpListener, sync::mpsc, thread};
        struct Waiting(String, mpsc::Sender<()>);
        impl Harness for Waiting {
            fn run(&mut self, _: Job, stream: &Stream) -> Result<Outcome> {
                let agent = ureq::Agent::new_with_config(
                    hall_pass::http_config()
                        .proxy(None)
                        .timeout_global(Some(Duration::from_secs(8)))
                        .build(),
                );
                stream.track_request(&agent)?;
                let mut response = agent.get(&self.0).call().unwrap();
                let result = answer(response.body_mut().as_reader(), |_| {
                    self.1.send(()).unwrap();
                    Ok(())
                });
                self.1.send(()).unwrap();
                result.map(Outcome::Answer)
            }
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        let (hold, wait) = mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: 8192\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n").unwrap();
            let _ = wait.recv_timeout(Duration::from_secs(10));
        });
        let run = Run::start(Box::new(Waiting(url, tx)), Job::Connect { login: false });
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        drop(run);
        rx.recv_timeout(Duration::from_secs(2))
            .expect("Stop must unblock the pending read");
        drop(hold);
        server.join().unwrap();
    }

    #[test]
    fn local_choices_and_stream() {
        assert!(models(br#"{"data":[]}"#).is_err());
        let list = models(br#"{"data":[{"id":"tiny:7b"},{"id":""}]}"#).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "tiny:7b");
        let lines = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello 🌙\"}}]}\n\n";
        assert!(answer(lines.as_bytes(), |_| Ok(())).is_err());
        let full = format!("{lines}data: [DONE]\n");
        let mut text = String::new();
        let reply = answer(full.as_bytes(), |t| {
            text.push_str(t);
            Ok(())
        })
        .unwrap();
        assert_eq!(text, "Hello 🌙");
        assert_eq!(reply, text);
        assert!(answer(full.as_bytes(), |_| Err("Stopped")).is_err());
    }
}
