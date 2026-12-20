//! Reversible, private experiments before path installation.
use super::*;

#[path = "experiment/drawing.rs"]
mod drawing;
#[path = "experiment/model.rs"]
mod model;

#[derive(Clone, Copy, Default)]
struct Round {
    // Zero means the model's default; all other values are step indices + 1.
    values: [u8; 2],
    hint: bool,
}

#[derive(Clone, Copy, Default)]
pub struct State {
    rounds: [Round; 2],
    goal: u8,
}

impl State {
    fn active(self) -> Round {
        self.rounds[self.goal as usize]
    }

    fn scene(self, topic: &str) -> model::Scene {
        let defaults = model::lesson(topic, self.goal, [None; 2]);
        let mut values = [None; 2];
        for (index, control) in defaults.controls.iter().enumerate() {
            if let Some(step) = self.active().values[index].checked_sub(1) {
                values[index] = Some(control.min + i32::from(step) * control.step);
            }
        }
        model::lesson(topic, self.goal, values)
    }

    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
    pub(super) fn test_values(self, topic: &str) -> [i32; 2] {
        let mut values = [0; 2];
        for (index, control) in self.scene(topic).controls.iter().enumerate() {
            values[index] = control.value;
        }
        values
    }

    fn adjust(mut self, index: usize, control: &model::Control, direction: i32) -> Self {
        let value = (control.value + direction * control.step).clamp(control.min, control.max);
        if value == control.value {
            return self;
        }
        let step = (value - control.min) / control.step + 1;
        self.rounds[self.goal as usize].values[index] = step as u8;
        self
    }

    fn toggle_hint(mut self) -> Self {
        self.rounds[self.goal as usize].hint = !self.active().hint;
        self
    }

    fn switch(mut self) -> Self {
        self.goal = 1 - self.goal;
        self
    }

    fn reset(mut self) -> Self {
        self.rounds[self.goal as usize] = Round::default();
        self
    }

    pub(super) fn render(
        self,
        topic: &str,
        cx: &Cx,
        change: impl Fn(Self) -> Act + Copy + 'static,
        back: Act,
        target: Div,
    ) -> Div {
        let scene = self.scene(topic);
        let c = colors();
        let width = viewport().inner();
        let wide = width >= 680.;
        let diagram_width = if wide {
            (width * 0.43).min(420.)
        } else {
            (width - 2. * space::MD).clamp(160., 420.)
        };
        let mut values = [0, 0];
        for (index, control) in scene.controls.iter().enumerate() {
            values[index] = control.value;
        }
        let graphic =
            row()
                .justify_center()
                .child(drawing::drawing(topic, self.goal, values, diagram_width));
        let metric = scene.metric.clone();
        let explanation = scene.explanation.clone();
        let mut work = col()
            .min_w_0()
            .gap(px(space::SM))
            .child(txt(scene.brief, ty::BODY, c.soft))
            .child(txt(scene.question, ty::ANSWER, c.ink))
            .children(scene.controls.iter().enumerate().map(|(index, control)| {
                let value = format!("{} {}", control.value, control.unit);
                let value = value.trim().to_owned();
                let step = |direction, text, symbol| {
                    let enabled = if direction < 0 {
                        control.value > control.min
                    } else {
                        control.value < control.max
                    };
                    let verb = if direction < 0 {
                        "Decrease"
                    } else {
                        "Increase"
                    };
                    let label = if enabled {
                        format!(
                            "{verb} {} by {} {}",
                            control.label, control.step, control.unit
                        )
                    } else {
                        format!("{verb} {}: limit reached", control.label)
                    };
                    let control_button = button(
                        cx,
                        text,
                        symbol,
                        change(self.adjust(index, control, direction)),
                        false,
                    )
                    .aria_label(label.trim().to_owned())
                    .min_h(px(44.))
                    .min_w(px(44.));
                    control_button.when(!enabled, |v| v.opacity(0.45))
                };
                let controls = row()
                    .gap(px(space::XS))
                    .child(step(-1, "−", ""))
                    .child(
                        txt(value, ty::ANSWER, c.ink)
                            .min_w(px(86.))
                            .flex_1()
                            .text_center(),
                    )
                    .child(step(1, "+", ""));
                #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                let controls = if index == 0 {
                    sampler::probe(controls, "experiment-plus", 2)
                } else {
                    controls
                };
                col()
                    .gap(px(space::TINY))
                    .child(txt(control.label, ty::CONTROL, c.ink))
                    .child(controls)
            }))
            .child(
                col()
                    .gap(px(space::TINY))
                    .p(px(space::SM))
                    .rounded(px(look().corner(radius::CARD)))
                    .border_1()
                    .border_color(rgb(if scene.solved { c.green } else { c.edge }))
                    .child(
                        txt(
                            metric.clone(),
                            ty::ANSWER,
                            if scene.solved { c.green } else { c.ink },
                        )
                        .id("experiment-metric")
                        .role(Role::Status)
                        .aria_label(metric),
                    )
                    .child(
                        txt(explanation.clone(), ty::BODY, c.soft)
                            .id("experiment-explanation")
                            .role(Role::Status)
                            .aria_label(explanation),
                    ),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(button(
                        cx,
                        if self.active().hint {
                            "Hide hint"
                        } else {
                            "Get a hint"
                        },
                        "",
                        change(self.toggle_hint()),
                        false,
                    ))
                    .child(button(
                        cx,
                        "Reset controls",
                        "rotate-ccw",
                        change(self.reset()),
                        false,
                    )),
            )
            .when(self.active().hint, |v| {
                v.child(
                    txt(scene.tip.clone(), ty::BODY, c.soft)
                        .id("experiment-hint")
                        .role(Role::Status)
                        .aria_label(scene.tip),
                )
            });
        if scene.solved {
            work = work.child(
                txt(
                    "Goal reached. You can adjust the controls and compare another result.",
                    ty::BODY,
                    c.green,
                )
                .id("experiment-solved")
                .role(Role::Status),
            );
        }
        if self.goal == 1 || scene.solved {
            work = work.child(row().child(button(
                cx,
                if self.goal == 0 {
                    "Try a new goal"
                } else {
                    "Back to first goal"
                },
                "",
                change(self.switch()),
                false,
            )));
        }
        let first_solved = if self.goal == 0 {
            scene.solved
        } else {
            self.switch().scene(topic).solved
        };
        if first_solved {
            work = work.child(target);
        }
        let body = if wide {
            row()
                .items_start()
                .gap(px(space::LG))
                .child(graphic)
                .child(work.flex_1())
        } else {
            col().gap(px(space::SM)).child(graphic).child(work.w_full())
        };
        let header = row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(button(cx, "Back to example", "arrow-left", back, false))
            .child(txt(
                if self.goal == 0 {
                    "First goal"
                } else {
                    "New goal"
                },
                ty::CONTROL,
                c.soft,
            ));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let header = sampler::probe(header, "experiment-back", 0);
        material::surface(col(), Level::Hero)
            .min_w_0()
            .p(px(space::MD))
            .rounded(px(look().corner(radius::CARD)))
            .gap(px(space::SM))
            .child(header)
            .child(title(scene.title, ty::SECTION))
            .child(body)
            .child(txt(
                "Experiment freely. Your changes are not graded or saved.",
                ty::META,
                c.soft,
            ))
    }
}
