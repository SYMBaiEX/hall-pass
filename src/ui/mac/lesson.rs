use super::*;

/// An example is still ordinary module text. Keep prose, fenced diagrams,
/// display math and the exact code learners copy intact as steps are revealed.
pub(super) struct Example<'a> {
    visible: &'a str,
    start: usize,
    pub(super) number: usize,
    pub(super) total: usize,
}

impl<'a> Example<'a> {
    pub(super) fn at(source: &'a str, requested: usize) -> Self {
        let requested = requested.max(1);
        let mut offset = 0;
        let mut start = 0;
        let mut end = source.len();
        let mut total = 1;
        let mut fence: Option<&str> = None;
        let mut blank = false;
        let mut started = false;
        for line in source.split_inclusive('\n') {
            let text = line.trim();
            if let Some(delimiter) = fence {
                if text == delimiter
                    || (delimiter != "$$"
                        && text.starts_with(delimiter)
                        && text.bytes().all(|ch| ch == delimiter.as_bytes()[0]))
                {
                    fence = None;
                }
            } else if text.is_empty() {
                blank = started;
            } else {
                if blank {
                    total += 1;
                    if total <= requested {
                        start = offset;
                    } else if total == requested.saturating_add(1) {
                        end = offset;
                    }
                }
                blank = false;
                started = true;
                if text == "$$" {
                    fence = Some("$$");
                } else if text.starts_with("```") || text.starts_with("~~~") {
                    let len = text
                        .bytes()
                        .take_while(|ch| *ch == text.as_bytes()[0])
                        .count();
                    fence = Some(&text[..len]);
                }
            }
            offset += line.len();
        }
        Self {
            visible: &source[..end],
            start,
            number: requested.min(total),
            total,
        }
    }

    pub(super) fn render(&self, code: bool, large: bool) -> Div {
        let c = colors();
        let (prior, current) = self.visible.split_at(self.start);
        col()
            .w_full()
            .min_w_0()
            .gap(px(space::MD))
            .when(self.total > 1, |v| {
                let rail =
                    if self.total <= 12 {
                        row().flex_1().min_w_0().gap(px(space::TINY)).children(
                            (1..=self.total).map(|i| {
                                div().h(px(3.)).flex_1().rounded_full().bg(rgb(
                                    if i <= self.number {
                                        c.ink
                                    } else {
                                        c.strong_edge
                                    },
                                ))
                            }),
                        )
                    } else {
                        div().flex_1().h(px(3.)).bg(rgb(c.strong_edge)).child(
                            div()
                                .h_full()
                                .w(relative(self.number as f32 / self.total as f32))
                                .bg(rgb(c.ink)),
                        )
                    };
                v.child(
                    row()
                        .gap(px(space::SM))
                        .child(
                            txt(
                                format!("Step {} of {}", self.number, self.total),
                                ty::CONTROL,
                                c.soft,
                            )
                            .font_weight(FontWeight::MEDIUM),
                        )
                        .child(rail),
                )
            })
            .child(if code {
                // Keep one contiguous, copyable program.
                reader::example(self.visible, large)
            } else if self.total == 1 {
                reader::rich(current, large)
            } else {
                col()
                    .min_w_0()
                    .gap(px(space::SM))
                    .when(!prior.is_empty(), |v| {
                        v.child(
                            reader::rich(prior, large)
                                .pl(px(space::MD + 2.))
                                .opacity(0.84),
                        )
                    })
                    .child(
                        reader::rich(current, large)
                            .border_l_2()
                            .border_color(rgb(c.lilac))
                            .pl(px(space::MD))
                            .py(px(space::TINY)),
                    )
            })
    }
}

impl Stage {
    fn label(self, compact: bool) -> &'static str {
        match (self, compact) {
            (Self::Overview, true) => "Intro",
            (Self::Overview, _) => "Overview",
            (Self::Read, _) => "Read",
            (Self::Example, _) => "Example",
            (Self::Exercise, true) => "Try",
            (Self::Exercise, _) => "Exercise",
        }
    }
}

impl Hall {
    pub(in crate::ui) fn stage_tabs(&self, l: &Lesson, cx: &Cx) -> Div {
        let c = colors();
        let width = viewport().inner();
        let compact = width < 510.;
        let actions = row()
            .gap(px(if compact { 0. } else { space::XS }))
            .children(
                [
                    Stage::Overview,
                    Stage::Read,
                    Stage::Example,
                    Stage::Exercise,
                ]
                .into_iter()
                .filter(|&s| s != Stage::Example || !l.example.trim().is_empty())
                .map(|stage| {
                    let current = stage == self.lesson_stage;
                    key_tap(cx, stage.label(false), Act::LessonStage(stage))
                        .aria_selected(current)
                        .h(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(if compact { space::XS } else { space::SM }))
                        .border_b_2()
                        .border_color(rgb(if current { c.ink } else { c.deep }))
                        .hover(|s| s.bg(rgb(c.hover)))
                        .child(
                            txt(
                                stage.label(compact),
                                ty::CONTROL,
                                if current { c.ink } else { c.soft },
                            )
                            .font_weight(if current {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            }),
                        )
                }),
            );
        actions.flex_none()
    }

    pub(in crate::ui) fn guided_page(
        &self,
        m: &Module,
        course: &Course,
        chapter: &Chapter,
        lesson: &Lesson,
        body: Option<Div>,
        cx: &Cx,
    ) -> Div {
        let content = match self.lesson_stage {
            Stage::Overview => orientation::opening(
                m,
                course,
                chapter,
                lesson,
                cx,
                Act::LessonStage(Stage::Read),
                Act::LessonStage(Stage::Exercise),
                self.p.large,
                Some(self.reader_session.pump),
            ),
            Stage::Read => {
                let (name, to) = if lesson.example.trim().is_empty() {
                    ("Go to exercise", Stage::Exercise)
                } else {
                    ("Work through an example", Stage::Example)
                };
                body.unwrap_or_else(col)
                    .w_full()
                    .max_w(px(if self.p.large { 876. } else { 756. }))
                    .child(rule())
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(space::SM))
                            .child(key_button(
                                cx,
                                name,
                                "arrow-right",
                                Act::LessonStage(to),
                                true,
                            ))
                            .when(to != Stage::Exercise, |v| {
                                v.child(key_button(
                                    cx,
                                    "Go to exercise",
                                    "",
                                    Act::LessonStage(Stage::Exercise),
                                    false,
                                ))
                            }),
                    )
            }
            Stage::Example => self.walkthrough(lesson, cx),
            Stage::Exercise => unreachable!("exercise uses the full workspace"),
        };
        let id = format!("guided-{}-{}-{:?}", m.id, lesson.id, self.lesson_stage);
        let page = col()
            .w_full()
            .flex_none()
            .items_center()
            .child(content)
            .pb(px(layout::PAGE_BOTTOM));
        col()
            .min_w_0()
            .min_h_0()
            .flex_1()
            .child(self.lesson_toolbar(m, course, chapter, lesson, cx).0)
            .child(shared::scroll_pane(
                col().flex_1().min_h_0().child(page),
                id,
            ))
    }

    fn walkthrough(&self, lesson: &Lesson, cx: &Cx) -> Div {
        let c = colors();
        let example = Example::at(&lesson.example, self.example_part);
        let (count, total) = (example.number, example.total);
        let code = lesson.exercise.code();
        let next = if code {
            "What do you expect the next instruction to do?"
        } else {
            "What would you do next?"
        };
        let prompt = if count < total {
            next
        } else if code {
            "Trace the program once from the top. Which line changes the result?"
        } else {
            "Which part of this example could you use on your own?"
        };
        let size = if self.p.large {
            ty::READING_LARGE
        } else {
            ty::READING
        };
        let advance = if count < total {
            key_button(
                cx,
                "Show next step",
                "chevron-down",
                Act::ExamplePart(count + 1),
                true,
            )
        } else {
            key_button(
                cx,
                "Try the exercise",
                "arrow-right",
                Act::LessonStage(Stage::Exercise),
                true,
            )
        };
        col()
            .flex_none()
            .min_w_0()
            .w_full()
            .max_w(px(if self.p.large { 876. } else { 756. }))
            .px(px(viewport().gutter()))
            .py(px(if viewport().height < 660. {
                space::MD
            } else {
                space::XL
            }))
            .gap(px(if viewport().height < 660. {
                space::SM
            } else {
                space::LG
            }))
            .child(title(lesson.title.clone(), ty::SECTION))
            .child(example.render(code, self.p.large))
            .when_some(
                self.reader_session.prediction.as_ref(),
                |v, (step, guess)| {
                    v.child(
                        col()
                            .gap(px(space::XS))
                            .child(txt(
                                format!("Your prediction after step {step}"),
                                ty::CONTROL,
                                c.soft,
                            ))
                            .child(txt(guess.clone(), size, c.ink))
                            .child(txt(
                                "Compare it with the explanation you uncovered. Did it match your prediction?",
                                ty::BODY,
                                c.soft,
                            )),
                    )
                },
            )
            .child(txt(prompt, size, c.ink))
            .when(count < total, |v| {
                if let Some(input) = &self.reader_session.input {
                    v.child(Input::new(input).aria_label("Your prediction").h(px(38.)))
                        .child(txt(
                            "Only you see this. It clears when you leave this lesson.",
                            ty::META,
                            c.soft,
                        ))
                } else {
                    v.child(
                        row().child(
                            key_tap(cx, "Write a prediction", Act::PredictStep)
                                .flex()
                                .items_center()
                                .gap(px(space::XS))
                                .min_h(px(34.))
                                .hover(|v| v.bg(rgb(c.hover)))
                                .child(icon("pencil", mark::SMALL, c.soft))
                                .child(txt("Write a prediction", ty::CONTROL, c.ink)),
                        ),
                    )
                }
            })
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .child(advance)
                    .when(count > 1, |v| {
                        v.child(secondary(cx, "Previous step", count - 1))
                    })
                    .when(count < total, |v| {
                        v.child(secondary(cx, "Show all steps", total))
                    })
                    .when(count == total && count > 2, |v| {
                        v.child(secondary(cx, "Start over", 1))
                    }),
            )
    }
}

fn secondary(cx: &Cx, label: &'static str, part: usize) -> Stateful<Div> {
    key_tap(cx, label, Act::ExamplePart(part))
        .h(px(38.))
        .flex()
        .items_center()
        .px(px(space::XS))
        .rounded(px(look().corner(radius::CONTROL)))
        .hover(|v| v.bg(rgb(colors().hover)))
        .child(txt(label, ty::CONTROL, colors().soft))
}

#[cfg(test)]
mod tests {
    use super::Example;

    #[test]
    fn preserves_paragraphs_and_complete_code_blocks() {
        let text = "Try it.\r\n\r\n```\nlet n = 1;\n\nprint(n);\n```\n\nThen reflect.";
        let first = Example::at(text, 1);
        assert_eq!((first.visible, first.total), ("Try it.\r\n\r\n", 3));
        assert!(Example::at(text, 2).visible.contains("print(n);"));
        assert_eq!(Example::at(text, 3).visible, text);
    }

    #[test]
    fn final_step_has_the_right_origin_even_with_mixed_fences() {
        let input = "Before.\n\n~~~~md\n\n```\n\n~~~~\n\n$$\nA\n\nB\n$$\n\nAfter.";
        let page = Example::at(input, usize::MAX);
        assert_eq!((page.number, page.total), (4, 4));
        assert_eq!(page.visible, input);
        assert_eq!(&page.visible[page.start..], "After.");
        assert_eq!(Example::at(input, 0).visible, "Before.\n\n");
    }
}
