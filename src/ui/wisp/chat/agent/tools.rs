//! Curated Hall Pass capabilities. Resolve requests on the UI thread so a
//! search never requires cloning a library into a prompt or worker.
use super::*;
use serde_json::{Value, json};

const PAGES: &[(&str, Page)] = &[
    ("dashboard", Page::Home),
    ("paths", Page::Paths),
    ("study plan", Page::Plan),
    ("courses", Page::Courses),
    ("practice", Page::Practice),
    ("guide", Page::Guide),
    ("achievements", Page::Awards),
    ("certificates", Page::Certificates),
    ("profile", Page::Profile),
    ("marketplace", Page::Shop),
];

#[cfg(any(not(target_os = "ios"), test))]
pub(super) fn specs() -> Value {
    let names = PAGES.iter().map(|(s, _)| *s).collect::<Vec<_>>().join(", ");
    json!([
        {"type":"function","name":"study","description":"Read a weekly progress summary, next lesson, search lesson titles by keywords, or read a specific assignment and hint. Use a lesson ID or current. Only request what is needed.",
        "inputSchema":{"type":"object","properties":{"kind":{"type":"string","enum":["week","next","search","lesson"]},"query":{"type":"string","description":"Keywords, lesson ID or current. Empty for week/next."}},"required":["kind","query"],"additionalProperties":false}},
        {"type":"function","name":"offer","description":format!("Show a button to open a page ({names}, settings, finder), open a lesson, its course or path by lesson ID, search courses, or set a goal of 1–7 days. Use follow_up to suggest a short editable question. The learner must click to apply."),
        "inputSchema":{"type":"object","properties":{"action":{"type":"string","enum":["page","lesson","course","path","search","weekly_goal","follow_up"]},"value":{"type":"string"}},"required":["action","value"],"additionalProperties":false}}
    ])
}

pub(super) fn action(lib: &Library, kind: &str, value: &str) -> Option<(String, Act)> {
    if value.is_empty() || value.len() > 200 || value.chars().any(char::is_control) {
        return None;
    }
    Some(match kind {
        "page" => {
            let act = match value {
                "settings" => Act::Settings(appearance::Change::Toggle),
                "finder" => Act::Finder,
                _ => Act::Go(PAGES.iter().find(|p| p.0 == value)?.1.clone()),
            };
            (format!("Open {value}"), act)
        }
        "path" | "course" => {
            let (module, course, _, _) = lib.lookup(value)?;
            if kind == "course" {
                (
                    format!("Open {}", short(&course.title, 48)),
                    Act::Go(Page::Syllabus(module.id.clone(), course.id.clone())),
                )
            } else {
                (
                    format!("Open {}", short(&module.title, 48)),
                    Act::Go(Page::Map(module.id.clone())),
                )
            }
        }
        "lesson" => {
            let title = &lib.lookup(value)?.3.title;
            (
                format!("Open {}", short(title, 48)),
                Act::Go(Page::Study(value.into())),
            )
        }
        "search" => (
            format!("Search for {}", short(value, 44)),
            Act::SearchCourses(value.into()),
        ),
        "follow_up" if value.chars().count() <= 72 => (value.into(), Act::GuideDraft(value.into())),
        "weekly_goal" => {
            let days = value.parse::<u8>().ok().filter(|n| (1..=7).contains(n))?;
            (
                format!(
                    "Set weekly goal to {days} {}",
                    if days == 1 { "day" } else { "days" }
                ),
                Act::WeeklyGoal(days),
            )
        }
        _ => return None,
    })
}

impl Hall {
    pub(in crate::ui::wisp::chat::agent) fn guide_tool(
        &mut self,
        name: &str,
        args: &Value,
    ) -> engine::Result<Value> {
        let invalid = "Unknown or invalid action. Check arguments and available lesson IDs.";
        let lookup = |key: &str| {
            self.lib
                .lookup(key)
                .map(|(_, _, _, l)| json!({"id":key,"title":short(&l.title,100)}))
        };
        match name {
            "study" => {
                let q = args["query"].as_str().unwrap_or_default().trim();
                if q.len() > 200 {
                    return Err(invalid);
                }
                match args["kind"].as_str() {
                    Some("week") => Ok(
                        json!({"week":learning::week(&self.p,today(),self.p.goal()),"completed":self.p.completed.len()}),
                    ),
                    Some("next") => Ok(learning::recommended_lesson(&self.lib, &self.p, today())
                        .and_then(|(key, hint)| {
                            let mut item = lookup(&key)?;
                            item["reason"] = json!(hint);
                            Some(item)
                        })
                        .unwrap_or(Value::Null)),
                    Some("search") if !q.is_empty() => {
                        let q = q.to_lowercase();
                        let mut hits = vec![];
                        for m in &self.lib.modules {
                            for (course, l) in m.courses.iter().flat_map(|c| {
                                c.chapters
                                    .iter()
                                    .flat_map(|ch| &ch.lessons)
                                    .map(move |l| (c, l))
                            }) {
                                let haystack = format!("{} {} {}", m.title, course.title, l.title)
                                    .to_lowercase();
                                if q.split_whitespace().all(|term| haystack.contains(term)) {
                                    hits.push(json!({"id":m.uid(l),"title":short(&l.title,100),"done":self.p.done(m,l),"locked":self.lib.prerequisite(&self.p,&m.uid(l),false).is_some()}));
                                    if hits.len() == 6 {
                                        return Ok(json!(hits));
                                    }
                                }
                            }
                        }
                        Ok(json!(hits))
                    }
                    Some("lesson") => {
                        let key = if q == "current" || q.is_empty() {
                            self.chat
                                .agent
                                .pending
                                .as_ref()
                                .and_then(|t| t.lesson.as_deref())
                                .ok_or("No active lesson.")?
                        } else {
                            q
                        };
                        let (module, course, _, l) = self.lib.lookup(key).ok_or(invalid)?;
                        if let Some((m, required)) = self.lib.prerequisite(&self.p, key, false) {
                            return Ok(
                                json!({"locked":true,"prerequisite":m.uid(required),"title":short(&required.title,100)}),
                            );
                        }
                        Ok(
                            json!({"id":key,"title":short(&l.title,100),"path":short(&module.title,80),"course":short(&course.title,80),"assignment":short(&l.exercise.task,1200),"hint":short(&l.exercise.hint,460)}),
                        )
                    }
                    _ => Err(invalid),
                }
            }
            "offer" => {
                let kind = args["action"].as_str().ok_or(invalid)?;
                let value = args["value"].as_str().ok_or(invalid)?.trim();
                if kind == "lesson"
                    && self
                        .lib
                        .prerequisite(&self.p, value, self.p.in_plan)
                        .is_some()
                {
                    return Err("Lesson locked. Offer the next available lesson instead.");
                }
                let (label, _) = action(&self.lib, kind, value).ok_or(invalid)?;
                let offers = &mut self.chat.agent.pending.as_mut().ok_or(invalid)?.offers;
                if !offers.iter().any(|o| o.kind == kind && o.value == value) {
                    if offers.len() >= 3 {
                        return Err("Already offered three actions.");
                    }
                    offers.push(dialogue::Offer {
                        kind: kind.into(),
                        value: value.into(),
                    });
                }
                let result = json!({"button":label,"status":"awaiting learner click"});
                Ok(result)
            }
            _ => Err(invalid),
        }
    }
}

// Some harnesses answer a next-lesson request in prose without calling
// offer. Only link an unambiguous catalog title. Never infer mutations.
pub(super) fn complete_offers(lib: &Library, turn: &mut Turn) {
    if turn.offers.len() >= 3 || turn.offers.iter().any(|o| o.kind == "lesson") {
        return;
    }
    let opening = short(&turn.reply, 600).to_lowercase();
    let question = short(&turn.question, 300).to_lowercase();
    if ![
        "recommend",
        "start with",
        "next lesson",
        "try ",
        "study next",
    ]
    .iter()
    .any(|cue| opening.contains(cue) || question.contains(cue))
    {
        return;
    }
    let mut found = None;
    for module in &lib.modules {
        for lesson in module
            .courses
            .iter()
            .flat_map(|c| &c.chapters)
            .flat_map(|c| &c.lessons)
        {
            let title = lesson.title.to_lowercase();
            if title.len() >= 8
                && opening.match_indices(&title).any(|(i, _)| {
                    !opening[..i].ends_with(char::is_alphanumeric)
                        && !opening[i + title.len()..].starts_with(char::is_alphanumeric)
                })
            {
                if found.is_some() {
                    return;
                }
                found = Some(module.uid(lesson));
            }
        }
    }
    if let Some(value) = found {
        turn.offers.insert(
            0,
            dialogue::Offer {
                kind: "lesson".into(),
                value,
            },
        );
    }
}

pub(super) fn location(h: &Hall) -> String {
    if let Some(item) = h.chat_context() {
        return if h.page == Page::Guide {
            format!("guide discussing lesson {}", item.key)
        } else {
            format!("lesson {}", item.key)
        };
    }
    PAGES
        .iter()
        .find(|p| p.1 == h.page)
        .map_or("course outline", |p| p.0)
        .into()
}

#[cfg(test)]
mod tests {
    use super::{Library, action};
    #[test]
    fn tools_only_offer_valid_app_actions() {
        let lib = Library::default();
        assert!(action(&lib, "page", "study plan").is_some());
        for (key, value) in [
            ("follow_up", "line one\nline two"),
            ("weekly_goal", "8"),
            ("page", "https://example.org"),
            ("lesson", "unknown"),
            ("submit", "yes"),
            ("run", "a"),
        ] {
            assert!(action(&lib, key, value).is_none());
        }
    }
}
