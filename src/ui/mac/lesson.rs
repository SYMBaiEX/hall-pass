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
        material::surface(col(), Level::Panel)
            .rounded(px(look().corner(radius::CARD)))
            .p(px(look().space(space::MD)))
            .w_full()
            .min_w_0()
            .gap(px(space::SM))
            .when(self.total > 1, |v| {
                let label = format!("Step {} of {}", self.number, self.total);
                v.child(
                    row()
                        .gap(px(space::MD))
                        .child(title(label.clone(), ty::CONTROL).flex_none())
                        .child(div().flex_1().min_w_0().child(kit::progress(
                            "example-progress",
                            label,
                            self.number,
                            self.total,
                            c.lilac,
                        ))),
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
                        v.child(reader::rich(prior, large).px(px(space::SM)))
                    })
                    .child(material::reveal(
                        ("example-step", self.number),
                        reader::rich(current, large)
                            .rounded(px(look().corner(radius::CONTROL)))
                            .bg(rgb(mix(c.panel, c.lilac, 10)))
                            .p(px(space::SM)),
                    ))
            })
    }
}

impl Stage {
    pub(in crate::ui) fn label(self, compact: bool) -> &'static str {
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

impl ReaderSession {
    fn guided_scroll(&self, stage: Stage) -> &ScrollHandle {
        match stage {
            Stage::Overview => &self.overview_scroll,
            Stage::Read => &self.reading_scroll,
            Stage::Example => &self.example_scroll,
            Stage::Exercise => unreachable!("exercise uses the full workspace"),
        }
    }
}

impl Hall {
    pub(in crate::ui) fn stage_tabs(&self, l: &Lesson, cx: &Cx) -> Div {
        let compact = viewport().inner() < 510.;
        let stages: Vec<_> = [
            Stage::Overview,
            Stage::Read,
            Stage::Example,
            Stage::Exercise,
        ]
        .into_iter()
        .filter(|&s| s != Stage::Example || !l.example.trim().is_empty())
        .collect();
        let options = stages
            .iter()
            .copied()
            .map(|stage| {
                (
                    stage.label(compact),
                    stage.label(false).to_owned(),
                    stage == self.lesson_stage,
                    Act::LessonStage(stage),
                )
            })
            .collect();
        // Keep arrow keys local to the tab strip. The reader also hosts
        // predictions, notes and code editors that need their own cursor keys.
        let strip = kit::segments(cx, "lesson-stages", options)
            .id("lesson-stage-navigation")
            .tab_index(0)
            .role(Role::Group)
            .aria_label(format!(
                "Lesson sections, {} selected. Use left and right arrows to change sections.",
                self.lesson_stage.label(false)
            ))
            .rounded(px(look().corner(radius::CONTROL)))
            .focus_visible(|v| v.border_1().border_color(rgb(colors().accent)))
            .on_key_down(cx.listener(move |s, event: &KeyDownEvent, w, cx| {
                if event.keystroke.modifiers != Modifiers::default() {
                    return;
                }
                let Some(index) = stages.iter().position(|stage| *stage == s.lesson_stage) else {
                    return;
                };
                let target = match event.keystroke.key.as_str() {
                    "left" => index.saturating_sub(1),
                    "right" => (index + 1).min(stages.len() - 1),
                    "home" => 0,
                    "end" => stages.len() - 1,
                    _ => return,
                };
                cx.stop_propagation();
                w.prevent_default();
                if target != index && !event.is_held {
                    let focus = w.focused(cx);
                    s.act(Act::LessonStage(stages[target]), w, cx);
                    // Clicks move focus into the new section. Keyboard users
                    // can keep moving along the strip until they tab away.
                    if let Some(focus) = focus {
                        w.focus(&focus, cx);
                    }
                }
            }));
        row().flex_none().h(px(40.)).child(strip)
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
        let scroll = self.reader_session.guided_scroll(self.lesson_stage);
        let id = format!("guided-{}-{}-{:?}", m.id, lesson.id, self.lesson_stage);
        let page = col()
            .w_full()
            .flex_none()
            .items_center()
            .child(motion::settle(SharedString::from(id.clone()), 0, content))
            .pb(px(layout::PAGE_BOTTOM));
        #[cfg(feature = "visual-tests")]
        let page = page.relative().child(
            canvas(
                |b, _, _| smoke::READER_TOP.set(Some(b.top())),
                |_, _, _, _| (),
            )
            .absolute()
            .inset_0(),
        );
        col()
            .min_w_0()
            .min_h_0()
            .flex_1()
            .child(self.lesson_toolbar(m, course, chapter, lesson, cx).0)
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .id(SharedString::from(id))
                    .overflow_y_scroll()
                    .track_scroll(scroll)
                    .vertical_scrollbar(scroll),
            )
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
                        material::surface(col(), Level::Tile)
                            .rounded(px(look().corner(radius::CONTROL)))
                            .p(px(space::SM))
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
    use super::{Example, ReaderSession, Stage, point, px};

    #[test]
    fn guided_positions_are_independent_and_local_to_the_open_lesson() {
        let session = ReaderSession::default();
        let stages = [
            (Stage::Read, -240.),
            (Stage::Example, -96.),
            (Stage::Overview, -32.),
        ];
        for (stage, y) in stages {
            session
                .guided_scroll(stage)
                .set_offset(point(px(0.), px(y)));
        }

        let next = ReaderSession::default();
        for (stage, y) in stages {
            assert_eq!(session.guided_scroll(stage).offset().y, px(y));
            assert_eq!(next.guided_scroll(stage).offset().y, px(0.));
        }
    }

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
