//! A small, reversible experiment before installation. Never writes a Profile.
use super::*;
use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

#[derive(serde::Deserialize)]
struct Sample {
    path: String,
    topic: String,
    art: String,
    title: String,
    prompt: String,
    choices: Vec<String>,
    correct: usize,
    replies: Vec<String>,
    next: String,
}

static SAMPLES: LazyLock<Vec<Sample>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../samples.json")).expect("bundled sample activities")
});

#[derive(Clone, Copy, Default)]
pub struct State {
    pub index: usize,
    pub answer: Option<usize>,
    pub minutes: u8,
}

impl State {
    pub fn path(self) -> &'static str {
        &SAMPLES[self.index].path
    }

    fn solved(self) -> bool {
        self.answer == Some(SAMPLES[self.index].correct)
    }

    fn litres(self) -> u8 {
        if self.solved() {
            3
        } else {
            8 - 2 * self.minutes
        }
    }

    pub fn render(self, cx: &Cx, change: fn(State) -> Act, destination: Destination) -> Div {
        let sample = &SAMPLES[self.index];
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
                    format!("Try {}", item.topic),
                    change(if current {
                        self
                    } else {
                        State {
                            index,
                            ..Default::default()
                        }
                    }),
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
        let tank = sample.art == "tank";
        if tank && !self.solved() {
            let mut controls = row().gap(px(space::SM)).flex_wrap();
            if self.minutes < 3 {
                controls = controls.child(button(
                    cx,
                    "Pump for 1 minute",
                    "play",
                    change(State {
                        minutes: self.minutes + 1,
                        answer: None,
                        ..self
                    }),
                    true,
                ));
            }
            let status = if self.minutes == 3 {
                "After 3 minutes  ·  8 − (2 × 3) = 2 litres".into()
            } else if self.minutes == 0 {
                "Start with 8 litres".into()
            } else {
                format!("8 − 2 × {} = {} litres", self.minutes, self.litres())
            };
            work = work.child(controls.child(message("pump-level", status, c.soft)));
        }
        let mut choices = row().flex_wrap().gap(px(space::XS));
        for (i, option) in sample.choices.iter().enumerate() {
            let selected = self.answer == Some(i);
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
                    change(State {
                        answer: Some(i),
                        ..self
                    }),
                    false,
                )
                .aria_selected(selected)
                .when(selected, |v| {
                    v.border_color(rgb(tone)).bg(rgb(mix(c.panel, tone, 13)))
                }),
            );
        }
        work = work.child(choices);
        if let Some(answer) = self.answer {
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
            if good {
                work = work
                    .child(txt(sample.next.clone(), ty::BODY, c.ink))
                    .child(destination.render(cx));
            }
        }
        let mut footer = row().flex_wrap().gap(px(space::SM));
        if self.minutes != 0 || self.answer.is_some() {
            footer = footer.child(button(
                cx,
                "Start over",
                "rotate-ccw",
                change(State {
                    index: self.index,
                    ..Default::default()
                }),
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
    Install(String, Act),
    Open(String, Act),
    Note(&'static str),
}
impl Destination {
    fn render(self, cx: &Cx) -> Div {
        match self {
            Self::Note(note) => txt(note, ty::CONTROL, colors().soft),
            Self::Install(name, act) => {
                let label = if name == "Artificial Intelligence" {
                    "Install AI path"
                } else {
                    "Install path"
                };
                pathway(cx, name, label, act)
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
        .child(button(cx, label, "arrow-right", act, true).aria_label(format!("{label} · {name}")))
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
    fn pump_is_reversible_and_refill_happens_once() {
        let mut step = State::default();
        for i in 0..=3 {
            step.minutes = i;
            assert_eq!(step.litres(), 8 - 2 * i);
        }
        step.answer = Some(0);
        assert!(!step.solved());
        step.answer = Some(1);
        assert!(step.solved());
        assert_eq!(step.litres(), 3);
        assert_eq!(State::default().litres(), 8);
    }
}
