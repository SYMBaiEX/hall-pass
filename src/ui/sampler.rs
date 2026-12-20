//! A small, reversible experiment before installation. Never writes a Profile.
use super::*;
use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
thread_local! {
    pub(super) static TRIAL_BUTTONS: RefCell<HashMap<&'static str, Bounds<Pixels>>> = RefCell::new(HashMap::new());
}

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
fn probe(row: Div, label: &'static str, index: usize) -> Div {
    row.on_children_prepainted(move |bounds, _, _| {
        TRIAL_BUTTONS.with_borrow_mut(|items| {
            items.insert(label, bounds[index]);
        });
    })
}

#[derive(serde::Deserialize)]
struct Sample {
    path: String,
    topic: String,
    goal: String,
    work: String,
    art: String,
    title: String,
    prompt: String,
    choices: Vec<String>,
    correct: usize,
    replies: Vec<String>,
    next: String,
}

const SAMPLE_COUNT: usize = 4;
static SAMPLES: LazyLock<[Sample; SAMPLE_COUNT]> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../samples.json")).expect("bundled sample activities")
});

#[derive(Clone, Copy, Default)]
struct Attempt {
    answer: Option<u8>,
    minutes: u8,
}

#[derive(Clone, Copy, Default)]
pub struct State {
    index: usize,
    comparing: bool,
    attempts: [Attempt; SAMPLE_COUNT],
}

impl State {
    pub(super) fn compare(self) -> Self {
        Self {
            comparing: true,
            ..self
        }
    }

    pub(super) fn select(self, index: usize) -> Self {
        Self {
            index,
            comparing: false,
            ..self
        }
    }

    fn attempt(self) -> Attempt {
        self.attempts[self.index]
    }

    pub(super) fn update(mut self, minutes: u8, answer: Option<u8>) -> Self {
        self.attempts[self.index] = Attempt { minutes, answer };
        self
    }

    pub fn apply(&mut self, next: Self, scroll: &ScrollHandle) {
        // A choice near the bottom of the comparison can replace the list
        // with a much shorter example. Bring the new question back into view.
        if self.comparing != next.comparing || self.index != next.index {
            scroll.set_offset(Point::default());
        }
        *self = next;
    }

    fn solved(self) -> bool {
        self.attempt().answer.map(usize::from) == Some(SAMPLES[self.index].correct)
    }

    fn litres(self) -> u8 {
        if self.solved() {
            3
        } else {
            8 - 2 * self.attempt().minutes
        }
    }

    fn trial_label(self) -> String {
        let verb = if self.solved() {
            "Review"
        } else if self.attempt().answer.is_some() || self.attempt().minutes > 0 {
            "Resume"
        } else {
            "Try"
        };
        format!("{verb} {}", SAMPLES[self.index].topic)
    }

    fn comparison(
        self,
        cx: &Cx,
        change: fn(State) -> Act,
        target: impl Fn(&str) -> Destination,
    ) -> Div {
        let compact = viewport().inner() < 660.;
        let short = !compact && viewport().height < 760.;
        let spacing = if short { space::XS } else { space::SM };
        let art_width = if short { 64. } else { 88. };
        let c = colors();
        material::surface(col(), Level::Hero)
            .p(px(if compact || short {
                space::MD
            } else {
                space::XL
            }))
            .gap(px(spacing))
            .rounded(px(look().corner(radius::CARD)))
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(space::XS))
                    .child(title(
                        if compact {
                            "Compare paths"
                        } else {
                            "What would you like to do?"
                        },
                        ty::SECTION,
                    ))
                    .child(button(
                        cx,
                        "Back to example",
                        "arrow-left",
                        change(self.select(self.index)),
                        false,
                    )),
            )
            .child(txt("Try any example in this session.", ty::CONTROL, c.soft))
            .children(SAMPLES.iter().enumerate().map(|(index, item)| {
                let trial = self.select(index);
                let (detail, actions) = target(&item.path).comparison_actions(cx, trial, change);
                let goal = title(item.goal.clone(), ty::ROW_TITLE);
                let path = txt(detail, ty::CONTROL, c.soft);
                let description = txt(item.work.clone(), ty::BODY, c.ink);
                let task = col()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .when(!compact, |v| v.flex_1());
                let task = if short {
                    task.child(row().flex_wrap().gap(px(space::SM)).child(goal).child(path))
                        .child(description)
                } else {
                    task.child(goal).child(description).child(path)
                };
                col().gap(px(spacing)).child(rule()).child(
                    div()
                        .flex()
                        .gap(px(space::SM))
                        .when(compact, |v| v.flex_col())
                        .when(!compact, |v| {
                            v.items_center()
                                .child(illustration(item, trial.litres(), art_width))
                        })
                        .child(task)
                        .child(actions),
                )
            }))
    }

    // Keep the unfiltered sampler's selected tab and comparison mode intact
    // while a search result updates its own attempt.
    fn with_attempts(self, trial: Self) -> Self {
        Self {
            attempts: trial.attempts,
            ..self
        }
    }

    pub fn search_example(self, id: &str, cx: &Cx, change: fn(State) -> Act) -> Option<Div> {
        let index = SAMPLES.iter().position(|s| s.path == id)?;
        let sample = &SAMPLES[index];
        let trial = self.select(index);
        let update = |s| change(self.with_attempts(s));
        let work = col()
            .min_w_0()
            .gap(px(space::XS))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(illustration(sample, trial.litres(), 64.))
                    .child(
                        title(sample.title.clone(), ty::ROW_TITLE)
                            .min_w_0()
                            .flex_1(),
                    ),
            )
            .child(txt(sample.prompt.clone(), ty::BODY, colors().ink));
        let attempt = trial.attempt();
        Some(
            trial
                .question(cx, work, update)
                .when(attempt.minutes > 0 || attempt.answer.is_some(), |v| {
                    v.child(row().child(button(
                        cx,
                        "Start over",
                        "rotate-ccw",
                        update(trial.update(0, None)),
                        false,
                    )))
                })
                .child(txt("This example isn’t saved.", ty::META, colors().soft)),
        )
    }

    fn question(self, cx: &Cx, mut work: Div, change: impl Fn(State) -> Act) -> Div {
        let c = colors();
        let sample = &SAMPLES[self.index];
        let Attempt { minutes, answer } = self.attempt();
        let answer = answer.map(usize::from);
        let tank = sample.art == "tank";
        if tank && !self.solved() {
            let mut controls = row().gap(px(space::SM)).flex_wrap();
            if minutes < 3 {
                controls = controls.child(button(
                    cx,
                    "Pump for 1 minute",
                    "play",
                    change(self.update(minutes + 1, None)),
                    true,
                ));
            }
            let status = if minutes == 3 {
                "After 3 minutes  ·  8 − (2 × 3) = 2 litres".into()
            } else if minutes == 0 {
                "Start with 8 litres".into()
            } else {
                format!("8 − 2 × {} = {} litres", minutes, self.litres())
            };
            work = work.child(controls.child(message("pump-level", status, c.soft)));
        }
        let mut choices = row().flex_wrap().gap(px(space::XS));
        for (i, option) in sample.choices.iter().enumerate() {
            let selected = answer == Some(i);
            let tone = c.flame;
            if self.solved() {
                if selected {
                    choices = choices.child(
                        row()
                            .h(px(layout::ACTION))
                            .child(title(option.clone(), ty::ANSWER)),
                    );
                }
                continue;
            }
            choices = choices.child(
                button(
                    cx,
                    option,
                    "",
                    change(self.update(minutes, Some(i as u8))),
                    false,
                )
                .aria_selected(selected)
                .when(selected, |v| {
                    v.border_color(rgb(tone)).bg(rgb(mix(c.panel, tone, 13)))
                }),
            );
        }
        work = work.child(choices);
        if let Some(answer) = answer {
            let good = self.solved();
            let tone = if good { c.green } else { c.flame };
            work = work.child(
                row()
                    .gap(px(space::XS))
                    .items_start()
                    .child(icon(
                        if good { "circle-check" } else { "lightbulb" },
                        mark::LARGE,
                        tone,
                    ))
                    .child(
                        message("sample-result", sample.replies[answer].clone(), tone)
                            .flex_1()
                            .min_w_0(),
                    ),
            );
        }
        work
    }

    pub fn render(
        self,
        cx: &Cx,
        change: fn(State) -> Act,
        target: impl Fn(&str) -> Destination,
    ) -> Div {
        if self.comparing {
            return self.comparison(cx, change, target);
        }
        let sample = &SAMPLES[self.index];
        let Attempt { minutes, answer } = self.attempt();
        let width = viewport().inner();
        let narrow = width < 650.;
        let small = width < 490.;
        let beside_tabs = narrow && width >= 336. && viewport().height < 560.;
        let c = colors();
        let tabs = row()
            .flex_wrap()
            .gap(px(space::TINY))
            .children(SAMPLES.iter().enumerate().map(|(index, item)| {
                let current = index == self.index;
                tap(
                    cx,
                    self.select(index).trial_label(),
                    change(self.select(index)),
                )
                .aria_selected(current)
                .flex()
                .items_center()
                .justify_center()
                .h(px(layout::ACTION))
                .px(px(if small { space::XS } else { space::MD }))
                .border_b_2()
                .border_color(rgb(if current { c.accent } else { c.edge }))
                .hover(|v| v.bg(rgb(c.hover)))
                .child(
                    txt(
                        item.topic.clone(),
                        ty::CONTROL,
                        if current { c.accent } else { c.soft },
                    )
                    .font_weight(FontWeight::SEMIBOLD),
                )
            }));
        // Keep the pump and answers in reach when the window is short.
        let tabs = if beside_tabs {
            row()
                .gap(px(space::XS))
                .child(tabs.min_w_0().flex_1())
                .child(illustration(sample, self.litres(), 72.))
        } else {
            tabs
        };
        let mut work = col()
            .min_w_0()
            .gap(px(space::SM))
            .when(!narrow, |v| v.flex_1())
            .child(tabs)
            .when(narrow && !beside_tabs, |v| {
                v.child(row().justify_center().child(illustration(
                    sample,
                    self.litres(),
                    if viewport().height < 650. { 90. } else { 144. },
                )))
            })
            .child(title(
                sample.title.clone(),
                if small { ty::SECTION } else { ty::HERO },
            ))
            .child(txt(sample.prompt.clone(), ty::ANSWER, c.ink).max_w(px(590.)));
        work = self.question(cx, work, change);
        if self.solved() {
            let mut next = target(&sample.path).render(cx);
            if sample.path == "org.hallpass.ai"
                && let Some(index) = SAMPLES.iter().position(|s| s.path == "org.hallpass.web")
            {
                let coding = self.select(index);
                let related = row().child(
                    button(cx, &coding.trial_label(), "", change(coding), false).min_h(px(44.)),
                );
                #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                let related = probe(related, "coding", 0);
                next = next.child(related);
            }
            work = work
                .child(txt(sample.next.clone(), ty::BODY, c.ink))
                .child(next);
        }
        let footer = row().flex_wrap().gap(px(space::XS)).child(button(
            cx,
            "Compare paths",
            "",
            change(self.compare()),
            false,
        ));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let footer = probe(footer, "compare", 0);
        let mut footer = footer;
        if minutes != 0 || answer.is_some() {
            footer = footer.child(button(
                cx,
                "Start over",
                "rotate-ccw",
                change(self.update(0, None)),
                false,
            ));
        }
        work = work.child(footer.child(txt(
            "Try as often as you like. This example isn’t saved.",
            ty::META,
            c.soft,
        )));

        material::surface(row(), Level::Hero)
            .min_w_0()
            .p(px(if small { space::MD } else { space::XL }))
            .gap(px(space::LG))
            .rounded(px(look().corner(radius::CARD)))
            .child(work.when(narrow, |v| v.w_full()))
            .when(!narrow, |v| {
                v.child(illustration(
                    sample,
                    self.litres(),
                    (width * 0.30).min(315.),
                ))
            })
    }
}

fn message(id: &'static str, text: String, color: u32) -> Stateful<Div> {
    txt(text.clone(), ty::BODY, color)
        .id(id)
        .role(Role::Status)
        .aria_label(text)
}

pub enum Destination {
    Install(String, Act, bool),
    Open(String, Act),
    Waiting(String, bool),
    Note(String),
}
impl Destination {
    fn comparison_actions(self, cx: &Cx, trial: State, change: fn(State) -> Act) -> (String, Div) {
        let sample = button(cx, &trial.trial_label(), "", change(trial), false).min_h(px(44.));
        let actions = row().flex_wrap().gap(px(space::XS));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let actions = if trial.index == 0 {
            match &self {
                Self::Open(..) => probe(actions, "open", 0),
                Self::Install(..) => probe(actions, "install", 1),
                _ => actions,
            }
        } else {
            actions
        };
        match self {
            Self::Open(name, act) => {
                let open = button(cx, "Open lesson", "", act, true)
                    .min_h(px(44.))
                    .aria_label(format!("Open lesson in {name}"));
                (
                    format!("{name} · In your library"),
                    actions.child(open).child(sample),
                )
            }
            Self::Install(name, act, failed) => {
                let label = if failed {
                    "Retry install"
                } else {
                    "Install path"
                };
                let install = button(cx, label, "", act, false)
                    .min_h(px(44.))
                    .aria_label(format!("{label} · {name}"));
                let controls = actions.child(sample).child(install);
                let controls = if failed {
                    col()
                        .gap(px(space::XS))
                        .child(message(
                            "sample-install",
                            "Install failed".into(),
                            colors().flame,
                        ))
                        .child(controls)
                } else {
                    controls
                };
                (name, controls)
            }
            Self::Waiting(name, current) => (
                name,
                actions.child(sample).when(current, |v| {
                    v.child(message(
                        "sample-install",
                        "Installing…".into(),
                        colors().soft,
                    ))
                }),
            ),
            Self::Note(note) => (note, actions.child(sample)),
        }
    }

    fn render(self, cx: &Cx) -> Div {
        match self {
            Self::Note(note) => {
                row()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .child(txt(note, ty::CONTROL, colors().soft))
            }
            Self::Waiting(name, current) => row()
                .flex_wrap()
                .gap(px(space::SM))
                .child(title(name, ty::ROW_TITLE))
                .when(current, |v| {
                    v.child(message(
                        "sample-install",
                        "Installing…".into(),
                        colors().soft,
                    ))
                }),
            Self::Install(name, act, failed) => {
                let label = if failed {
                    "Retry install"
                } else if name == "Artificial Intelligence" {
                    "Install AI path"
                } else {
                    "Install path"
                };
                pathway(cx, name, label, act).when(failed, |v| {
                    v.child(message(
                        "sample-install",
                        "Install failed".into(),
                        colors().flame,
                    ))
                })
            }
            Self::Open(name, act) => pathway(cx, name, "Open lesson", act),
        }
    }
}

fn pathway(cx: &Cx, name: String, label: &str, act: Act) -> Div {
    row()
        .flex_wrap()
        .gap(px(space::SM))
        .child(title(name.clone(), ty::ROW_TITLE))
        .child(
            button(cx, label, "arrow-right", act, true)
                .min_h(px(44.))
                .aria_label(format!("{label} · {name}")),
        )
}

pub fn lesson_art(lesson: &str, width: f32) -> Option<Div> {
    let path = match lesson {
        "ge01-arithmetic-with-meaning" => "org.hallpass.general",
        "ml-first-what-makes-a-system-learn" => "org.hallpass.ai",
        "cs01-algorithms-across-cultures" => "org.hallpass.cs",
        "python-hello-night-shift" => "org.hallpass.web",
        _ => return None,
    };
    SAMPLES
        .iter()
        .find(|sample| sample.path == path)
        .map(|item| illustration(item, 8, width.min(270.)))
}

fn diagram(art: &str, litres: u8, ink: u32) -> String {
    let template = match art {
        "tank" => include_str!("../../Art/FieldGuide/tank.svg"),
        "rain" => include_str!("../../Art/FieldGuide/rain.svg"),
        "flower" => include_str!("../../Art/FieldGuide/flower.svg"),
        "search" => include_str!("../../Art/FieldGuide/search.svg"),
        _ => unreachable!("bundled sample artwork"),
    };
    let svg = template.replace("currentColor", &format!("#{ink:06x}"));
    if art == "tank" {
        // One 15-unit tick per litre. Move the entire surface inside the vessel clip.
        let drop = 15 * (8 - litres);
        svg.replace("translate(0 0)", &format!("translate(0 {drop})"))
    } else {
        svg
    }
}

fn illustration(item: &'static Sample, litres: u8, width: f32) -> Div {
    type Images = HashMap<(&'static str, u8, u32), Arc<RenderImage>>;
    thread_local! { static ART: RefCell<Images> = RefCell::new(HashMap::new()); }
    let ink = colors().ink;
    let level = if item.art == "tank" { litres } else { 0 };
    let image = ART.with_borrow_mut(|images| {
        images
            .entry((&item.art, level, ink))
            .or_insert_with(|| artwork::raster(&diagram(&item.art, level, ink), 340, 270, false))
            .clone()
    });
    div()
        .flex_none()
        .w(px(width))
        .h(px(width * 270. / 340.))
        .child(img(image).size_full())
}

#[cfg(test)]
mod tests {
    use super::{SAMPLES, State, diagram};
    use gpui::{ScrollHandle, point, px};
    use resvg::usvg;

    #[test]
    fn sampler_diagrams_follow_the_current_theme_and_pump() {
        use super::{
            appearance::{Appearance, Scheme},
            tokens::color::Palette,
        };
        let ink = |scheme| {
            Palette::new(Appearance {
                scheme,
                ..Appearance::default()
            })
            .ink
        };
        for item in SAMPLES.iter() {
            let dark = diagram(&item.art, 8, ink(Scheme::Default));
            let light = diagram(&item.art, 8, ink(Scheme::Paper));
            assert_ne!(dark, light);
            for svg in [dark, light] {
                usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
            }
        }
        for (litres, drop) in [(8, 0), (6, 30), (4, 60), (2, 90), (3, 75)] {
            let svg = diagram("tank", litres, ink(Scheme::Default));
            assert!(svg.contains(&format!(r#"id="water" transform="translate(0 {drop})""#)));
        }
    }

    #[test]
    fn samples_have_feedback_for_every_choice() {
        for item in SAMPLES.iter() {
            assert_eq!(item.choices.len(), item.replies.len());
            assert!(item.correct < item.choices.len());
            assert!(item.replies.iter().all(|v| !v.is_empty()));
            assert!(matches!(
                item.art.as_str(),
                "tank" | "rain" | "flower" | "search"
            ));
        }
    }
    #[test]
    fn comparing_keeps_trials_separate_until_each_is_reset() {
        let scroll = ScrollHandle::new();
        let mut state = State::default().update(2, Some(0));
        scroll.set_offset(point(px(0.), px(-240.)));
        state.apply(state.compare(), &scroll);
        assert_eq!(scroll.offset().y, px(0.));
        scroll.set_offset(point(px(0.), px(-180.)));
        state.apply(state.select(1), &scroll);
        assert_eq!(scroll.offset().y, px(0.));
        assert_eq!(state.trial_label(), "Try AI");
        state = state.update(0, Some(1));
        assert_eq!(state.trial_label(), "Review AI");
        state = state.select(0);
        assert_eq!(state.litres(), 4);
        assert_eq!(state.attempt().answer, Some(0));
        assert_eq!(state.trial_label(), "Resume Math");
        state = state.update(0, None);
        assert_eq!(state.trial_label(), "Try Math");
        assert!(state.select(1).solved());
        assert!(!State::default().select(1).solved());
    }

    #[test]
    fn a_search_attempt_keeps_the_previous_tab_and_comparison() {
        let previous = State::default().update(2, Some(0)).compare();
        let ai = SAMPLES
            .iter()
            .position(|item| item.path == "org.hallpass.ai")
            .unwrap();
        let trial = previous
            .select(ai)
            .update(0, Some(SAMPLES[ai].correct as u8));
        let after = previous.with_attempts(trial);
        assert!(after.comparing);
        assert_eq!(after.index, previous.index);
        assert_eq!(after.litres(), 4);
        assert!(after.select(ai).solved());
        assert!(!previous.select(ai).solved());
    }

    #[test]
    fn pump_is_reversible_and_refill_happens_once() {
        let mut step = State::default();
        for i in 0..=3 {
            step = step.update(i, None);
            assert_eq!(step.litres(), 8 - 2 * i);
        }
        step = step.update(3, Some(0));
        assert!(!step.solved());
        step = step.update(3, Some(1));
        assert!(step.solved());
        assert_eq!(step.litres(), 3);
        assert_eq!(State::default().litres(), 8);
    }
}
