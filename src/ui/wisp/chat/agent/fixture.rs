//! A deterministic, entirely local second adapter for the native smoke test.
use super::engine::*;
use serde_json::json;
use std::time::Duration;

#[derive(Default)]
pub(super) struct Fixture;
impl Harness for Fixture {
    fn run(&mut self, job: Job, stream: &Stream) -> Result<Outcome> {
        match job {
            Job::Connect { .. } => Ok(Outcome::Ready(
                ["gpt-6-luna", "example-model"]
                    .into_iter()
                    .map(|id| Model {
                        id: id.into(),
                        label: id.into(),
                        efforts: vec!["low".into(), "medium".into(), "high".into()],
                        default_effort: "medium".into(),
                    })
                    .collect(),
            )),
            Job::Ask(p) => {
                if p.message == "What should I study next?" {
                    stream.tool(
                        "offer".into(),
                        json!({"action":"follow_up","value":"Can you give me a hint?"}),
                    )?;
                    return Ok(Outcome::Answer("I’d start with **Arithmetic as a Model of Change**.\n\nImagine you gain **3 points** every day. You start at zero. What will your score be after a week?".into()));
                }
                if p.message == "Can you give me a hint?" {
                    let lesson =
                        stream.tool("study".into(), json!({"kind":"lesson","query":"current"}))?;
                    if lesson["title"] != "Arithmetic as a Model of Change" {
                        return Err("Follow-up lost the recommended lesson");
                    }
                    return Ok(Outcome::Answer("How many days are in a week?".into()));
                }
                if matches!(p.message.as_str(), "energy plain" | "energy rich") {
                    let line = if p.message == "energy rich" {
                        "The **rate** is three points per day. After seven days you have `3 × 7 = 21` points.\n\n"
                    } else {
                        "The rate is three points per day. After seven days you have 3 × 7 = 21 points. "
                    };
                    let answer = line.repeat(7);
                    for chunk in answer.split_inclusive(' ') {
                        stream.send(Event::Text {
                            replace: false,
                            text: chunk.into(),
                        })?;
                        std::thread::sleep(Duration::from_millis(44));
                    }
                    return Ok(Outcome::Answer(answer));
                }
                if p.message == "long response" {
                    let mut answer = String::new();
                    for day in 1..=30 {
                        let text = format!(
                            "**Day {day}** — Three points a day gives you {} points.\n\n",
                            day * 3
                        );
                        answer.push_str(&text);
                        stream.send(Event::Text {
                            replace: false,
                            text,
                        })?;
                        if day > 19 {
                            std::thread::sleep(Duration::from_millis(120));
                        }
                    }
                    return Ok(Outcome::Answer(answer));
                }
                if p.message == "stop me" {
                    for _ in 0..100 {
                        if stream.stopped() {
                            return Err("Stopped");
                        }
                        std::thread::sleep(Duration::from_millis(30));
                    }
                    return Ok(Outcome::Answer("stale".into()));
                }
                if p.settings.model != DEFAULT_MODEL || p.settings.effort != "low" {
                    return Err("Model preferences were lost");
                }
                let _ = stream.tool("study".into(), json!({"kind":"week","query":""}))?;
                let text = "### Counting from zero\nIn Python, the **first item** is at index `0`.\n\n```python\nplanets = [\"Mars\", \"Earth\", \"Venus\"]\nprint(planets[1])\n```\n\nWhich planet will this print?";
                for chunk in text.split_inclusive(' ') {
                    stream.send(Event::Text {
                        replace: false,
                        text: chunk.into(),
                    })?;
                    std::thread::sleep(Duration::from_millis(24));
                }
                stream.tool("offer".into(), json!({"action":"page","value":"practice"}))?;
                Ok(Outcome::Answer(text.into()))
            }
        }
    }
}
