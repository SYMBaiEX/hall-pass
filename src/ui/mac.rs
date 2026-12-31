//! The Mac workspace adds a guided first encounter and a local authoring desk.
//! Neither the reader position nor a preview changes a learner's credits.
use super::*;

pub(super) mod kit;
mod lesson;
pub(super) mod motion;
mod orientation;
mod panels;
pub(super) use panels::Panels;
pub(super) mod tank;
pub(super) mod workshop;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Stage {
    #[default]
    Overview,
    Read,
    Example,
    Exercise,
}

pub(super) fn entry_stage(p: &Profile, m: &Module, l: &Lesson) -> Stage {
    if p.practice_origin.is_some() || p.done(m, l) || p.started(m, l) || p.unresolved_miss(m, l) {
        return Stage::Exercise;
    }
    // Explain the purpose at the start of a chapter. Between lessons, go
    // straight to the next reading instead of repeating the introduction.
    let starts_chapter = m
        .courses
        .iter()
        .flat_map(|c| &c.chapters)
        .any(|h| h.lessons.first().is_some_and(|first| first.id == l.id));
    if starts_chapter {
        Stage::Overview
    } else {
        Stage::Read
    }
}

impl Hall {
    pub(super) fn close_workshop(&mut self, w: &mut Window, cx: &mut Cx) -> bool {
        self.workshop_open = false;
        let position = self
            .workshop
            .as_mut()
            .and_then(|s| s.explore_position.take());
        self.scroll.set_offset(position.unwrap_or_default());
        w.focus(&self.focus, cx);
        cx.notify();
        position.is_none()
    }

    pub(super) fn open_lesson_note(&mut self, w: &mut Window, cx: &mut Cx) {
        if !matches!(self.page, Page::Study(_)) {
            return;
        }
        self.change_stage(Stage::Read, w, cx);
        self.show_notes = true;
        self.reader_session
            .reading_scroll
            .set_offset(Point::default());
        self.notes.update(cx, |field, cx| field.focus(w, cx));
        cx.notify();
    }

    pub(super) fn change_stage(&mut self, stage: Stage, w: &mut Window, cx: &mut Cx) {
        let Page::Study(id) = &self.page else { return };
        let Some((_, _, _, lesson)) = self.lib.lookup(id) else {
            return;
        };
        if stage == Stage::Example && lesson.example.trim().is_empty() {
            return;
        }
        if self.lesson_stage == stage {
            return;
        }
        // Keep the same live editor entities, grading result and note text.
        // A section switch must not re-open the lesson or consume a practice attempt.
        self.lesson_stage = stage;
        self.show_task = stage == Stage::Exercise;
        if self.show_task && self.notebook.is_none() && self.report.is_none() {
            self.focus_answer(w, cx);
        } else if stage == Stage::Example
            && let Some(input) = &self.reader_session.input
        {
            input.update(cx, |input, cx| input.focus(w, cx));
        } else {
            w.focus(&self.focus, cx);
        }
        cx.notify();
    }
}

/// The learner may check a prediction against the author's next example step.
/// Scratch text and decoded artwork belong only to this open lesson.
#[derive(Default)]
pub(super) struct ReaderSession {
    pub(super) pump: Pump,
    // Stage tabs unmount their panes. Keep each position until reset_workspace.
    pub(super) overview_scroll: ScrollHandle,
    pub(super) reading_scroll: ScrollHandle,
    pub(super) example_scroll: ScrollHandle,
    input: Option<Entity<InputState>>,
    input_events: Option<Subscription>,
    prediction: Option<(usize, String)>,
    images: std::cell::RefCell<std::collections::HashMap<String, Option<Arc<Image>>>>,
}

/// The small tank in the introduction is independent of Explore's attempts.
#[derive(Default, Clone, Copy)]
pub(super) struct Pump(u8);

impl Pump {
    pub(super) fn litres(self) -> u8 {
        if self.0 == 4 { 3 } else { 8 - 2 * self.0 }
    }

    pub(super) fn advance(&mut self) {
        self.0 = (self.0 + 1) % 5;
    }
}

impl ReaderSession {
    #[cfg(feature = "visual-tests")]
    pub(super) fn smoke_prediction_input(&self, cx: &Cx) -> Option<String> {
        self.input
            .as_ref()
            .map(|entry| entry.read(cx).value().to_string())
    }

    #[cfg(feature = "visual-tests")]
    pub(super) fn smoke_prediction(&self) -> Option<(usize, String)> {
        self.prediction.clone()
    }

    pub(super) fn illustration(&self, asset: &hall_pass::Asset) -> Option<Arc<Image>> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let mut images = self.images.borrow_mut();
        if let Some(img) = images.get(&asset.id) {
            return img.clone();
        }
        let decoded = STANDARD
            .decode(&asset.data)
            .ok()
            .map(|b| Arc::new(Image::from_bytes(ImageFormat::Png, b)));
        images.insert(asset.id.clone(), decoded.clone());
        decoded
    }
}

impl Hall {
    pub(super) fn predict_step(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.lesson_stage != Stage::Example || !matches!(self.page, Page::Study(_)) {
            return;
        }
        let input = cx.new(|cx| InputState::new(w, cx).placeholder("I think the next step will…"));
        self.reader_session.input_events =
            Some(
                cx.subscribe_in(&input, w, |s, _, event: &InputEvent, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. })
                        && s.lesson_stage == Stage::Example
                    {
                        s.show_example_part(s.example_part.saturating_add(1), w, cx);
                    }
                }),
            );
        input.update(cx, |input, cx| input.focus(w, cx));
        self.reader_session.input = Some(input);
    }

    pub(super) fn show_example_part(&mut self, part: usize, w: &mut Window, cx: &mut Cx) {
        if self.lesson_stage != Stage::Example {
            return;
        }
        let Page::Study(key) = &self.page else { return };
        let Some((_, _, _, l)) = self.lib.lookup(key) else {
            return;
        };
        let total = lesson::Example::at(&l.example, self.example_part).total;
        let was = self.example_part;
        let target = part.clamp(1, total);
        let typed = self.reader_session.input.take().and_then(|entry| {
            let value = entry.read(cx).value().trim().to_owned();
            (!value.is_empty() && target > was).then_some((was, value))
        });
        self.reader_session.input_events = None;
        self.reader_session.prediction = typed;
        self.example_part = target;
        w.focus(&self.focus, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Stage, entry_stage};
    use hall_pass::{Library, Module, Profile, today};

    fn module(id: &str) -> Module {
        let mut m: Module =
            serde_json::from_str(include_str!("../../templates/starter.json")).unwrap();
        m.id = id.into();
        let lessons = &mut m.courses[0].chapters[0].lessons;
        let mut next = lessons[0].clone();
        next.id = "follow-up".into();
        next.exercise.id = "follow-up-check".into();
        lessons.push(next);
        m
    }

    #[test]
    fn start_with_context_but_return_to_real_work() {
        let m = module("local.stage");
        let first = m.ordered().next().unwrap();
        let second = m.ordered().nth(1).unwrap();
        let mut p = Profile::default();
        assert_eq!(entry_stage(&p, &m, first), Stage::Overview);
        assert_eq!(entry_stage(&p, &m, second), Stage::Read);
        p.begin_practice();
        assert_eq!(entry_stage(&p, &m, first), Stage::Exercise);
        p.end_practice();
        p.set_draft(&m, first, "work in progress".into());
        assert_eq!(entry_stage(&p, &m, first), Stage::Exercise);
        p.drafts.clear();
        assert_eq!(entry_stage(&p, &m, first), Stage::Overview);
        p.submit(&m, first, false, today());
        assert_eq!(entry_stage(&p, &m, first), Stage::Exercise);
        p.submit(&m, first, true, today());
        assert_eq!(entry_stage(&p, &m, first), Stage::Exercise);
        assert_eq!(entry_stage(&p, &m, second), Stage::Read);
    }

    #[test]
    fn a_chosen_or_attempted_path_beats_the_new_learner_default() {
        let lib = Library {
            modules: vec![
                module("local.aardvark"),
                module("org.hallpass.web"),
                module("org.hallpass.general"),
            ],
            ..Library::default()
        };
        let first = |m: &Module| m.uid(m.ordered().next().unwrap());
        let mut p = Profile::default();
        assert_eq!(lib.next(&p).unwrap(), first(&lib.modules[2]));
        p.active = first(&lib.modules[0]);
        assert_eq!(lib.next(&p).unwrap(), p.active);
        p.history.push((first(&lib.modules[1]), today(), false));
        assert_eq!(lib.next(&p).unwrap(), p.active);
        p.active = "missing/lesson".into();
        assert_eq!(lib.next(&p).unwrap(), first(&lib.modules[1]));
    }
}
