//! Portable evidence of practice. Freeze what the learner actually submitted, even
//! if the exercise is later updated, uninstalled, or reopened for another attempt.
use crate::{Lesson, Module, Profile};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkSample {
    pub lesson: String,
    pub title: String,
    pub version: String,
    pub date: NaiveDate,
    pub kind: String,
    pub task: String,
    pub criteria: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<(String, String)>,
    pub text: String,
}

impl Profile {
    /// Call immediately after a successful submission. Keep first and most recent
    /// versions only. Reopening the editor never changes the learner's evidence.
    pub fn record_portfolio(&mut self, m: &Module, l: &Lesson, input: &str) {
        let e = &l.exercise;
        if !(e.code() || e.kind == "portfolio") || !self.done(m, l) {
            return;
        }
        let lesson = m.uid(l);
        let Some((id, date, true)) = self.history.last() else {
            return;
        };
        if id != &lesson {
            return;
        }
        let entries = self.portfolios.entry(m.credit(l)).or_default();
        if entries
            .last()
            .is_some_and(|v| v.text == input && v.version == m.version)
        {
            return;
        }
        entries.truncate(1);
        if entries
            .first()
            .is_some_and(|v| v.text == input && v.version == m.version)
        {
            return;
        }
        entries.push(WorkSample {
            lesson,
            title: l.title.clone(),
            version: m.version.clone(),
            date: *date,
            kind: e.kind.clone(),
            task: e.task.clone(),
            criteria: if e.kind == "portfolio" {
                e.options.clone()
            } else {
                Vec::new()
            },
            resources: e
                .files
                .iter()
                .map(|(key, text)| (key.clone(), text.clone()))
                .collect(),
            text: input.to_owned(),
        });
    }

    pub fn portfolio_markdown(&self) -> String {
        let mut out = String::from(
            "# Hall Pass · My portfolio\n\nFirst and latest distinct submissions. Code passed local exercise checks. Written work is self-assessed against the listed criteria. This is a personal study record.\n\n",
        );
        for (n, items) in self.portfolios.values().enumerate() {
            for (i, item) in items.iter().enumerate() {
                let stage = if i == 0 {
                    "First submission"
                } else {
                    "Revision"
                };
                writeln!(out, "## {} · {stage} · {}\n", n + 1, item.date).unwrap();
                // All module and learner strings are untrusted Markdown.
                literal(
                    &mut out,
                    "",
                    &format!(
                        "{}\n{}  v{}\n\n{}",
                        item.title, item.lesson, item.version, item.task
                    ),
                );
                let lang = match item.kind.as_str() {
                    "py" => "python",
                    "js" => "javascript",
                    "ts" => "typescript",
                    "sql" => "sql",
                    _ => "",
                };
                if item.kind == "portfolio" {
                    out.push_str("**Self-review · criteria marked met**\n\n");
                    for c in &item.criteria {
                        literal(&mut out, "", c);
                    }
                    out.push_str("**Written response**\n\n");
                } else {
                    if !item.resources.is_empty() {
                        out.push_str("**Course files used during checks**\n\n");
                        for (name, code) in &item.resources {
                            literal(&mut out, "", name);
                            literal(&mut out, lang, code);
                        }
                    }
                    out.push_str("**Program · local checks passed**\n\n");
                }
                literal(&mut out, lang, &item.text);
            }
        }
        out
    }
}

fn literal(out: &mut String, lang: &str, value: &str) {
    let fence = "`".repeat(3.max(1 + value.split(|c| c != '`').map(str::len).max().unwrap_or(0)));
    writeln!(out, "{fence}{lang}\n{value}\n{fence}\n").unwrap();
}
