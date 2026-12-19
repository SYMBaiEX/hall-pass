//! Installed plan order is independent of Marketplace listing order. Rebuild the
//! route with the progress snapshot, never while painting the dashboard.
use super::*;
use shell::{Position, Stats};

#[derive(Default)]
pub(super) struct Study {
    pub active: bool,
    preview: Option<Preview>,
}

struct Preview {
    position: Position,
    content: Option<Result<Example, ()>>,
    hint: bool,
}

#[derive(Deserialize)]
struct Example {
    id: String,
    revision: String,
    example: String,
    exercise: Prompt,
}

#[derive(Deserialize)]
struct Prompt {
    task: String,
    hint: String,
}

struct Stage {
    spec: &'static plan::Stage,
    complete_install: bool,
    target: Position,
    done: usize,
    total: usize,
}

#[derive(Default)]
pub(super) struct Route {
    stages: Vec<Stage>,
    steps: Vec<Position>,
    frontier: usize,
}

impl Route {
    pub(super) fn new(paths: &[Path], stats: &Stats) -> Self {
        let mut route = Self::default();
        for spec in plan::PLAN {
            let start = route.steps.len();
            let mut complete_install = true;
            let mut done = 0;
            let mut next = None;
            for key in spec.sections.split_whitespace() {
                let before = route.steps.len();
                let (slug, unit) = plan::selector(key);
                for (p, path) in paths.iter().enumerate() {
                    if path.id.strip_prefix("org.hallpass.") != Some(slug) {
                        continue;
                    }
                    for (c, course) in path.courses.iter().enumerate() {
                        if !plan::covers(unit, &course.id) {
                            continue;
                        }
                        for (i, lesson) in course.lessons().enumerate() {
                            let pos = (p, c, i);
                            if stats.done(lesson) {
                                done += 1;
                                if route.frontier == route.steps.len() {
                                    route.frontier += 1;
                                }
                            } else {
                                next.get_or_insert(pos);
                            }
                            route.steps.push(pos);
                        }
                    }
                }
                complete_install &= before != route.steps.len();
            }
            let total = route.steps.len() - start;
            if total > 0 {
                route.stages.push(Stage {
                    spec,
                    complete_install,
                    done,
                    total,
                    target: next.unwrap_or(route.steps[start]),
                });
            }
        }
        route
    }

    pub(super) fn available(&self, pos: Position) -> bool {
        self.steps[..(self.frontier + 1).min(self.steps.len())].contains(&pos)
    }

    pub(super) fn current(&self) -> Option<Position> {
        self.steps
            .get(self.frontier)
            .or(self.steps.first())
            .copied()
    }

    pub(super) fn next(&self, pos: Position) -> Option<Position> {
        let i = self.steps.iter().position(|&step| step == pos)?;
        (i < self.frontier)
            .then(|| self.steps.get(i + 1).copied())
            .flatten()
    }
}

impl Stage {
    fn heading<'a>(&self, course: &'a Course) -> (&'a str, &'a str) {
        if self.complete_install {
            (self.spec.title, self.spec.checkpoint)
        } else {
            (&course.title, &course.description)
        }
    }
}

impl Workspace {
    pub(super) fn active_stage(&self) -> Option<(usize, usize, &str)> {
        if !self.study.active {
            return None;
        }
        let stages = &self.stats.plan.stages;
        let (index, stage) = stages
            .iter()
            .enumerate()
            .find(|(_, s)| s.target == (self.path, self.course, self.lesson))?;
        let (title, _) = stage.heading(&self.paths[self.path].courses[self.course]);
        Some((index, stages.len(), title))
    }

    pub(super) fn study_plan(&self, cx: &Cx) -> Div {
        let mut body = col().gap(px(space::MD));
        if self.stats.plan.stages.is_empty() {
            return body
                .child(txt(
                    "Your installed paths are available for independent study.",
                    ty::BODY,
                    colors().soft,
                ))
                .child(link(
                    cx,
                    "Open learning paths",
                    Act::Nav(Nav::To(Page::Paths)),
                ));
        }
        body = body.child(txt("These stages follow your installed paths. Finish each lesson to unlock the next. You can also study a path on its own.", ty::BODY, colors().ink));
        for (index, stage) in self.stats.plan.stages.iter().enumerate() {
            let pos @ (p, c, i) = stage.target;
            let path = &self.paths[p];
            let course = &path.courses[c];
            let (title_text, checkpoint) = stage.heading(course);
            let ready = self.stats.plan.available(pos) && self.stats.available(pos);
            let complete = stage.done == stage.total;
            let label = if complete {
                "Review"
            } else if stage.done == 0 {
                "Start"
            } else {
                "Continue"
            };
            let heading = title(title_text.to_owned(), ty::CARD_TITLE).min_w_0();
            let action = if ready {
                row().child(button(
                    cx,
                    label,
                    if complete { "circle-check" } else { "play" },
                    Act::Nav(Nav::Open(pos)),
                    !complete,
                ))
            } else {
                row()
                    .gap(px(space::XS))
                    .child(icon("lock", mark::SMALL, colors().soft))
                    .child(cap("LOCKED"))
            };
            let stage_card = card()
                .p(px(look().space(space::MD)))
                .gap(px(space::SM))
                .child(cap(format!(
                    "STAGE {:02}  /  {} OF {} LESSONS",
                    index + 1,
                    stage.done,
                    stage.total
                )))
                .child(dashboard::heading_actions(
                    heading,
                    action,
                    viewport().inner() < 620.,
                ))
                .when(!checkpoint.is_empty(), |v| {
                    v.child(txt(checkpoint.to_owned(), ty::CONTROL, colors().soft))
                })
                .child(bar(stage.done, stage.total, ready && !complete))
                .child(txt(
                    format!(
                        "{}   ·   {}",
                        path.title,
                        course.lessons().nth(i).unwrap().title
                    ),
                    ty::BODY,
                    colors().soft,
                ))
                .when(ready, |v| v.child(self.plan_warmup(index, pos, cx)));
            body = body.child(stage_card);
        }
        body
    }

    pub(super) fn preview_open(&self, pos: Position) -> bool {
        self.study
            .preview
            .as_ref()
            .is_some_and(|entry| entry.position == pos)
    }

    pub(super) fn toggle_preview(&mut self, pos: Position, cx: &mut Cx) {
        if self.preview_open(pos) {
            self.study.preview = None;
            return;
        }
        if !self.stats.available(pos) || !self.stats.plan.available(pos) {
            return;
        }
        let (p, c, i) = pos;
        let lesson = self.paths[p].courses[c].lessons().nth(i).unwrap();
        let (id, revision, slug) = (
            lesson.id.clone(),
            lesson.revision.clone(),
            self.paths[p].slug.clone(),
        );
        self.study.preview = Some(Preview {
            position: pos,
            content: None,
            hint: false,
        });
        cx.spawn(async move |this, cx| {
            let content = practice::open_lesson(&id, &slug)
                .await
                .ok()
                .and_then(|v| v.as_string())
                .and_then(|s| serde_json::from_str::<Example>(&s).ok())
                .filter(|v| v.id == id && v.revision == revision)
                .ok_or(());
            this.update(cx, |view, cx| {
                if let Some(preview) = &mut view.study.preview
                    && preview.position == pos
                {
                    preview.content = Some(content);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn toggle_plan_hint(&mut self) {
        if let Some(preview) = &mut self.study.preview {
            preview.hint = !preview.hint;
        }
    }

    pub(super) fn plan_warmup(&self, index: usize, pos: Position, cx: &Cx) -> Div {
        let body = self
            .study
            .preview
            .as_ref()
            .filter(|entry| entry.position == pos)
            .map(|entry| match &entry.content {
                Some(Ok(data)) => dashboard::warmup_content(
                    cx,
                    &data.example,
                    &data.exercise.task,
                    &data.exercise.hint,
                    self.large,
                    entry.hint,
                    Act::Nav(Nav::PlanHint),
                ),
                Some(Err(())) => txt(
                    "Example unavailable. Reopen the warm-up to try again.",
                    ty::BODY,
                    colors().soft,
                ),
                None => cap("Opening example…"),
            });
        dashboard::warmup(cx, index, Act::Nav(Nav::Warmup(pos)), body)
    }
}
