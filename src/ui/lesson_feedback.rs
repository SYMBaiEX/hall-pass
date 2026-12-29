//! Shared practice results and retry guidance.
use super::navigation_tokens as nav;
use super::reader::rich;
use super::*;
use grade::{Comparison, Report, answer_format_advice};

#[derive(Clone, Copy)]
pub(super) enum Receipt {
    Check,
    Unsaved,
    Saved { xp: u16, milestone: &'static str },
}

impl Receipt {
    pub fn saved(xp: u16, project: bool, course_done: bool, chapter_done: bool) -> Self {
        let milestone = match (course_done, project, chapter_done) {
            (true, true, _) => "Project complete",
            (true, false, _) => "Course complete",
            (false, _, true) => "Chapter complete",
            _ => "Lesson complete",
        };
        Self::Saved { xp, milestone }
    }
}

pub(super) fn result_status(pass: bool, receipt: Receipt) -> (String, String) {
    match (pass, receipt) {
        (true, Receipt::Saved { xp: 0, .. }) => (
            "Review recorded".into(),
            "Self-reported practice recorded again. Your first pass already earned XP.".into(),
        ),
        (true, Receipt::Saved { xp, milestone }) => (
            format!("{milestone} · +{xp} XP"),
            format!("{milestone}. Self-reported practice. {xp} XP awarded."),
        ),
        (true, Receipt::Check) => (
            "Correct · Submit to record".into(),
            "Correct. Submit to record your practice, or keep editing.".into(),
        ),
        (false, Receipt::Saved { .. }) => (
            "Try again · Attempt recorded".into(),
            "Attempt recorded. Edit your answer and try again.".into(),
        ),
        (false, Receipt::Check) => (
            "Try again".into(),
            "Nothing was submitted. Edit your answer and try again.".into(),
        ),
        (true, Receipt::Unsaved) => (
            "Correct · Couldn’t save".into(),
            "Correct. Practice could not be saved. Keep your work open and retry saving.".into(),
        ),
        (false, Receipt::Unsaved) => (
            "Try again · Couldn’t save".into(),
            "The attempt could not be saved. Keep your work open.".into(),
        ),
    }
}

pub(super) fn recovery_advice(e: &Exercise, input: &str) -> String {
    if let Some(advice) = answer_format_advice(e, input) {
        return advice;
    }
    if e.code() {
        return "Check the details below, edit the main file and run the code again.".into();
    }
    if input.trim().is_empty() {
        return "Enter or choose an answer before checking.".into();
    }
    if e.kind == "answer" && e.id == "ge01-tank-change-checkpoint" && e.solution == "900" {
        return match input.trim() {
            "740" => "You found the 740 litres left after pumping. What happens when you add 160 litres?",
            "540" => "The pump removed 540 litres. Subtract that from the starting amount, then add the refill.",
            _ => "Multiply the amount pumped each minute by 12. Add the refill just once.",
        }.into();
    }
    match e.kind.as_str() {
        "pick" => {
            "Compare your choice with the question. Choose another answer to check it.".into()
        }
        "order" => "Keep the steps that match. Select a step again to remove it.".into(),
        _ => "Your answer is still here. Change it and check again.".into(),
    }
}

pub(super) struct Completion<'a> {
    pub title: &'a str,
    pub next: Option<(&'a str, &'a str)>,
    pub suggestion: Option<&'a str>,
}

impl Completion<'_> {
    // Wisp sometimes suggests a review instead of the toolbar's next lesson.
    fn separate_title(&self) -> Option<&str> {
        let (id, title) = self.next?;
        (Some(id) != self.suggestion).then_some(title)
    }
}

pub(super) struct Feedback<'a> {
    pub report: &'a Report,
    pub path_id: &'a str,
    pub lesson_id: &'a str,
    pub revision: &'a str,
    pub insight: &'a lesson_twist::Insight,
    pub exercise: &'a Exercise,
    pub completed: Option<Completion<'a>>,
    pub input: &'a str,
    pub receipt: Receipt,
    pub hint: bool,
    pub large: bool,
}

impl Feedback<'_> {
    pub fn panel(
        &self,
        cx: &Cx,
        next: Option<Stateful<Div>>,
        stars: Option<usize>,
        edit: Act,
        toggle_hint: Act,
    ) -> Div {
        let r = self.report;
        let e = self.exercise;
        let color = if matches!(self.receipt, Receipt::Unsaved) {
            colors().red
        } else if r.pass {
            colors().green
        } else {
            colors().accent
        };
        let (mut status, mut announcement) = result_status(r.pass, self.receipt);
        if cfg!(target_os = "macos") {
            match (r.pass, self.receipt) {
                (true, Receipt::Check) => {
                    status = "Correct · not submitted".into();
                    announcement =
                        "Correct. Submit practice to record your pass, or keep editing.".into();
                }
                (false, Receipt::Check) => {
                    status = "Try again · not submitted".into();
                }
                (true, Receipt::Saved { xp: 0, .. }) => {
                    announcement =
                        "Review saved. Your first correct submission already earned XP.".into();
                }
                (true, Receipt::Saved { xp, milestone }) => {
                    announcement = format!("{milestone}. Practice saved. {xp} XP awarded.");
                }
                _ => {}
            }
        }
        let retry_choice = e.kind == "pick" && !r.pass && matches!(self.receipt, Receipt::Check);
        if retry_choice {
            announcement = "Nothing was submitted. Choose another answer to try again.".into();
        }
        let correction = r.pass && self.insight.corrected();
        if correction {
            announcement.push_str(" You revised your answer and got it right.");
        }
        if let Some(done) = &self.completed {
            announcement.push_str(&format!(" You practiced {}.", done.title));
            if let Some((_, next_title)) = done.next {
                announcement.push_str(&format!(" Up next, {next_title}."));
            }
        }
        #[cfg(target_os = "macos")]
        let result_key = SharedString::from(format!(
            "result-{}-{}-{}",
            self.lesson_id,
            e.id,
            match self.receipt {
                Receipt::Check => "check",
                Receipt::Unsaved => "unsaved",
                Receipt::Saved { .. } => "saved",
            }
        ));
        #[cfg(target_os = "macos")]
        let result = row()
            .gap(px(space::XS))
            .child(
                answer_mark(
                    r.pass && !matches!(self.receipt, Receipt::Unsaved),
                    mark::LARGE,
                    color,
                    !material::motion(),
                )
                .id(result_key.clone()),
            )
            .child(title(status, ty::CONTROL).text_color(rgb(color)));
        #[cfg(not(target_os = "macos"))]
        let result = tag(
            if r.pass { "circle-check" } else { "pencil" },
            status,
            color,
        );
        let mut info = card()
            .when(look().modern(), |v| {
                v.border_color(rgb(mix(colors().edge, color, 24)))
            })
            .gap(px(space::SM))
            .p(px(look().space(space::MD)))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .justify_between()
                    .child(
                        result.id("exercise-result-status")
                        .role(Role::Status)
                        .aria_label(announcement),
                    )
                    .children(next),
            )
            .when(cfg!(target_os = "macos") && r.pass && matches!(self.receipt, Receipt::Check), |v| {
                v.child(txt("Submit practice to record your pass. You can keep editing first.", ty::CONTROL, colors().soft))
            })
            .when(cfg!(target_os = "macos") && matches!(self.receipt, Receipt::Unsaved), |v| {
                v.child(txt("Your attempt could not be saved. Keep this lesson open and submit again to retry.", ty::CONTROL, colors().ink))
            })
            .when(correction, |v| {
                v.child(txt(
                    "You revised your answer and got it right.",
                    if self.large {
                        ty::READING_LARGE
                    } else {
                        ty::BODY
                    },
                    colors().ink,
                ))
            })
            .when(r.pass, |v| {
                let explanation = rich(&e.feedback, self.large);
                #[cfg(target_os = "macos")]
                if look().modern() {
                    return v.child(material::settle_row(result_key, 1, explanation));
                }
                v.child(explanation)
            })
            .when(r.pass && !matches!(self.receipt, Receipt::Unsaved), |v| {
                v.children(self.insight.panel(
                    cx,
                    (self.path_id, self.lesson_id),
                    self.revision,
                    e,
                    self.completed.is_some(),
                    self.large,
                ))
            })
            .when_some(
                self.completed.as_ref().and_then(Completion::separate_title),
                |v, title| {
                    let size = if self.large {
                        ty::READING_LARGE
                    } else {
                        ty::BODY
                    };
                    v.child(txt(format!("Up next · {title}"), size, colors().ink))
                },
            )
            .children(stars.map(daily_stars));
        // The options are still right above the result. Editing a single choice
        // means tapping another one, so this needs no separate editor controls.
        if retry_choice {
            if cfg!(target_os = "macos") && !e.hint.trim().is_empty() {
                info = info.child(
                    row().child(
                        key_button(
                            cx,
                            if self.hint { "Hide hint" } else { "Show hint" },
                            "lightbulb",
                            toggle_hint,
                            false,
                        )
                        .aria_expanded(self.hint),
                    ),
                );
            }
            return if self.hint && !e.hint.trim().is_empty() {
                info.child(rich(&e.hint, self.large))
            } else {
                info.child(txt(
                    "Choose another answer to try again.",
                    if self.large {
                        ty::READING_LARGE
                    } else {
                        ty::BODY
                    },
                    colors().ink,
                ))
            };
        }
        if !r.pass {
            let compact = nav::work_width() < 520.;
            let mut actions = row()
                .when(compact, |row| row.flex_wrap())
                .gap(px(space::XS))
                .child(key_button(
                    cx,
                    if compact { "Edit" } else { "Edit answer" },
                    if compact { "" } else { "pencil" },
                    edit,
                    true,
                ));
            if !e.hint.trim().is_empty() {
                actions = actions.child(
                    key_button(
                        cx,
                        match (self.hint, compact) {
                            (true, true) => "Hide",
                            (true, false) => "Hide hint",
                            (false, true) => "Hint",
                            (false, false) => "Show hint",
                        },
                        if compact { "" } else { "lightbulb" },
                        toggle_hint,
                        false,
                    )
                    .aria_expanded(self.hint),
                );
            }
            #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
            let actions = actions.on_children_prepainted(|bounds, _, _| {
                smoke::companion::remember("Retry edit", bounds[0].center());
                if let Some(hint) = bounds.get(1) {
                    smoke::companion::remember("Retry hint", hint.center());
                }
            });
            let size = if self.large {
                ty::READING_LARGE
            } else {
                ty::BODY
            };
            let guidance = match r
                .comparison
                .as_ref()
                .and_then(|diff| mismatch_focus(diff, size))
            {
                Some(focus) => focus.into_any_element(),
                None => txt(recovery_advice(e, self.input), size, colors().ink).into_any_element(),
            };
            let recovery = col()
                .id("failure-recovery")
                .gap(px(space::SM))
                .when(e.kind != "pick" || !self.hint, |v| v.child(guidance))
                .child(actions)
                .when(self.hint && !e.hint.trim().is_empty(), |v| {
                    v.child(
                        div()
                            .id("failure-hint")
                            .role(Role::Group)
                            .aria_label("Hint")
                            .bg(material::fill(Level::Selected))
                            .when(cfg!(target_os = "macos"), |v| {
                                v.border_1()
                                    .rounded(px(look().corner(radius::CONTROL)))
                                    .border_color(rgb(colors().selected_edge))
                            })
                            .when(!cfg!(target_os = "macos"), |v| {
                                v.border_l_2().border_color(rgb(colors().accent))
                            })
                            .px(px(look().space(space::MD)))
                            .py(px(space::SM))
                            .child(material::reveal("retry-hint", rich(&e.hint, self.large))),
                    )
                });
            info = info.child(recovery);
        }
        info
    }

    pub fn details(&self, mut info: Div) -> Div {
        let r = self.report;
        let e = self.exercise;
        if let Some(diff) = &r.comparison {
            // A single mismatch is already shown in full above the retry controls.
            if r.pass || diff.expected.contains('\n') || diff.actual.contains('\n') {
                info = info.child(comparison(diff, !matches!(self.receipt, Receipt::Check)));
            }
        } else if e.kind != "pick"
            && !r.output.is_empty()
            && (r.pass || e.kind != "answer" || answer_format_advice(e, self.input).is_none())
        {
            info = info.child(if e.code() && !r.pass {
                diagnostic_output(&r.output)
            } else {
                mono(r.output.clone())
            });
        }
        info
    }
}

pub(super) fn split_error_output(output: &str) -> Option<(&str, &str)> {
    output
        .split_once("\n\nExpected\n")
        .filter(|(error, _)| !error.trim().is_empty())
}

fn diagnostic_output(output: &str) -> Div {
    let Some((error, expected)) = split_error_output(output) else {
        return mono(output.to_owned());
    };
    let expected = if expected.is_empty() {
        "(no expected output)".into()
    } else {
        expected.to_owned()
    };
    let tight = nav::work_width() < 520.;
    let horizontal = if tight { space::XS } else { space::SM };
    let section = if tight { space::XXS } else { space::XS };
    let body = if tight { space::XS } else { space::SM };
    col()
        .min_w_0()
        .overflow_hidden()
        .rounded(px(look().corner(radius::CONTROL)))
        .border_1()
        .border_color(rgb(mix(colors().edge, colors().red, 28)))
        .bg(material::fill(Level::Well))
        .child(
            row()
                .gap(px(space::XS))
                .px(px(horizontal))
                .py(px(section))
                .border_b_1()
                .border_color(rgb(colors().edge))
                .child(icon("circle-x", mark::SMALL, colors().red))
                .child(
                    txt("Error details", ty::META, colors().red).font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(
            mono(error.trim_end().to_owned())
                .min_w_0()
                .px(px(horizontal))
                .py(px(body)),
        )
        .child(
            row()
                .px(px(horizontal))
                .py(px(section))
                .border_t_1()
                .border_color(rgb(colors().edge))
                .child(cap("EXPECTED OUTPUT")),
        )
        .child(
            mono(expected)
                .min_w_0()
                .px(px(horizontal))
                .pb(px(body))
                .pt(px(section)),
        )
}

pub(super) fn comparison_line(line: Option<&str>, mismatched: bool) -> String {
    match line {
        None => "—".to_owned(),
        Some("") => "(empty)".to_owned(),
        Some(value) if mismatched && value.trim() != value => format!("“{value}”"),
        Some(value) => value.to_owned(),
    }
}

pub(super) fn first_mismatch<'a>(
    expected: &[&'a str],
    actual: &[&'a str],
) -> Option<(usize, Option<&'a str>, Option<&'a str>)> {
    (0..expected.len().max(actual.len())).find_map(|i| {
        let expected = expected.get(i).copied();
        let actual = actual.get(i).copied();
        (expected != actual).then_some((i + 1, expected, actual))
    })
}

fn mono_scroll(value: String, color: u32) -> Div {
    div().min_w_0().child(
        div()
            .w_full()
            .min_w_0()
            .overflow_x_scrollbar()
            .child(mono(value).text_color(rgb(color)).min_w_0()),
    )
}

fn mono_pair(label: &'static str, value: String, color: u32) -> Div {
    col()
        .gap(px(space::XXS))
        .min_w_0()
        .child(cap(label))
        .child(mono_scroll(value, color).w_full())
}

fn mono_inline_pair(label: &'static str, value: String, color: u32) -> Div {
    row()
        .items_center()
        .gap(px(space::XS))
        .min_w_0()
        .child(cap(label).w(px(88.)).flex_none())
        .child(mono_scroll(value, color).flex_1().min_w_0())
}

// Preserve blank lines inside the output. An empty stream has no first line.
fn output_lines(output: &str) -> Vec<&str> {
    if output.is_empty() {
        Vec::new()
    } else {
        output.split('\n').collect()
    }
}

fn spacing_only(expected: Option<&str>, actual: Option<&str>) -> bool {
    let (Some(a), Some(b)) = (expected, actual) else {
        return false;
    };
    let visible = |ch: &char| !ch.is_whitespace();
    a != b && a.chars().filter(visible).eq(b.chars().filter(visible))
}

fn focus_value(line: Option<&str>, mark_spacing: bool) -> String {
    let text = comparison_line(line, true);
    if !mark_spacing {
        return text;
    }
    text.replace(' ', "·").replace('\t', "→")
}

fn difference_title(line: usize, expected: Option<&str>, actual: Option<&str>) -> String {
    match (expected, actual) {
        (Some(_), None) if line == 1 => "Your code produced no output".into(),
        (Some(_), None) => format!("Output stops before line {line}"),
        (None, _) => format!("Extra output on line {line}"),
        (Some(_), Some(_)) if spacing_only(expected, actual) => {
            format!("Check spacing on output line {line}")
        }
        (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => {
            format!("Check capitalization on output line {line}")
        }
        (Some(a), Some(b)) => {
            let position = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count() + 1;
            format!("Output line {line} differs at character {position}")
        }
    }
}

fn mismatch_focus(diff: &Comparison, size: u16) -> Option<Stateful<Div>> {
    let expected = output_lines(&diff.expected);
    let actual = output_lines(&diff.actual);
    let (line, expected, actual) = first_mismatch(&expected, &actual)?;
    let title = difference_title(line, expected, actual);
    let spacing = spacing_only(expected, actual);
    Some(
        col()
            .id("first-mismatch")
            .role(Role::Group)
            .aria_label(title.clone())
            .gap(px(space::XXS))
            .min_w_0()
            .border_l_2()
            .border_color(rgb(colors().accent))
            .pl(px(space::SM))
            .child(txt(title, size, colors().ink).font_weight(FontWeight::SEMIBOLD))
            .child(mono_inline_pair(
                "EXPECTED",
                focus_value(expected, spacing),
                colors().ink,
            ))
            .child(mono_inline_pair(
                "YOUR OUTPUT",
                focus_value(actual, spacing),
                colors().ink,
            ))
            .when(spacing, |v| {
                v.child(txt(
                    "· marks a space and → marks a tab.",
                    ty::META,
                    colors().soft,
                ))
            }),
    )
}

fn comparison(diff: &Comparison, submitted: bool) -> Div {
    let expected = output_lines(&diff.expected);
    let actual = output_lines(&diff.actual);
    let total = expected.len().max(actual.len());
    if total == 0 {
        return txt("No output, as expected.", ty::META, colors().soft);
    }
    let matched = expected.iter().zip(&actual).filter(|(x, y)| x == y).count();
    let action = if submitted {
        "Submission"
    } else {
        "Practice check"
    };
    let unit = if total == 1 { "line" } else { "lines" };
    let summary = txt(
        format!("{action}   ·   {matched} of {total} {unit} matched"),
        ty::META,
        colors().soft,
    );
    if total > 50 {
        return col()
            .gap(px(space::XS))
            .child(summary)
            .child(rule())
            .child(cap("EXPECTED"))
            .child(mono(diff.expected.clone()))
            .child(cap("ACTUAL"))
            .child(mono(if diff.actual.is_empty() {
                "(no output)".to_owned()
            } else {
                diff.actual.clone()
            }));
    }
    if nav::work_width() < 520. {
        let mut lines = col().gap(px(space::XS)).child(summary);
        for i in 0..total {
            let (a, b) = (expected.get(i).copied(), actual.get(i).copied());
            let ok = a == b;
            let color = if ok { colors().green } else { colors().red };
            let state = if ok {
                "Matched"
            } else if a.is_none() {
                "Extra"
            } else if b.is_none() {
                "Missing"
            } else {
                "Different"
            };
            lines = lines.child(
                col()
                    .w_full()
                    .gap(px(space::XS))
                    .overflow_hidden()
                    .rounded(px(look().corner(radius::CHIP)))
                    .border_1()
                    .border_color(rgb(if ok {
                        colors().edge
                    } else {
                        mix(colors().edge, colors().red, 32)
                    }))
                    .bg(rgb(colors().signal(ok)))
                    .p(px(space::XS))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(icon(if ok { "check" } else { "x" }, mark::MEDIUM, color))
                            .child(
                                txt(format!("Line {}", i + 1), ty::META, color)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .flex_1(),
                            )
                            .child(txt(state, ty::META, color)),
                    )
                    .child(mono_pair("EXPECTED", comparison_line(a, !ok), colors().ink))
                    .child(mono_pair("ACTUAL", comparison_line(b, !ok), color)),
            );
        }
        return lines;
    }
    let mut table = col().gap(px(space::XS)).child(summary).child(rule()).child(
        row()
            .gap(px(space::SM))
            .child(div().w(px(mark::MEDIUM as f32)))
            .child(cap("EXPECTED").flex_1())
            .child(cap("ACTUAL").flex_1()),
    );
    for i in 0..total {
        let (a, b) = (expected.get(i).copied(), actual.get(i).copied());
        let ok = a == b;
        let color = if ok { colors().green } else { colors().red };
        table = table.child(
            row()
                .gap(px(space::SM))
                .when(look().modern(), |v| {
                    v.rounded(px(look().corner(radius::CHIP)))
                        .bg(rgb(colors().signal(ok)))
                        .p(px(space::XS))
                })
                .child(icon(if ok { "check" } else { "x" }, mark::MEDIUM, color))
                .child(
                    mono_scroll(comparison_line(a, !ok), colors().ink)
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    mono_scroll(comparison_line(b, !ok), color)
                        .flex_1()
                        .min_w_0(),
                ),
        )
    }
    table
}

#[cfg(test)]
mod tests {
    use super::{difference_title, first_mismatch, focus_value, output_lines, spacing_only};

    #[test]
    fn next_lesson_is_named_once_even_when_wisp_recommends_review() {
        let mut done = super::Completion {
            title: "Counting",
            next: Some(("units", "Using units")),
            suggestion: None,
        };
        assert_eq!(done.separate_title(), Some("Using units"));
        done.suggestion = Some("review");
        assert_eq!(done.separate_title(), Some("Using units"));
        done.suggestion = Some("units");
        assert_eq!(done.separate_title(), None);
        done.next = None;
        assert_eq!(done.separate_title(), None);
    }

    fn guidance(expected: &str, actual: &str) -> String {
        let (line, a, b) = first_mismatch(&output_lines(expected), &output_lines(actual)).unwrap();
        difference_title(line, a, b)
    }

    #[test]
    fn marks_internal_spaces_and_tabs_only_for_spacing_differences() {
        let a = Some("red  fox");
        let b = Some("red\tfox");
        let mark = spacing_only(a, b);
        assert_eq!(focus_value(a, mark), "red··fox");
        assert_eq!(focus_value(b, mark), "red→fox");
        assert!(spacing_only(a, Some("redfox")));
        assert!(!spacing_only(a, a));
        assert!(!spacing_only(None, b));
        assert_eq!(
            focus_value(b, spacing_only(b, Some("blue fox"))),
            "red\tfox"
        );
    }

    #[test]
    fn separates_absent_output_from_internal_blank_lines() {
        assert!(output_lines("").is_empty());
        assert_eq!(output_lines("a\n\nb"), ["a", "", "b"]);
        assert_eq!(guidance("4", ""), "Your code produced no output");
        assert_eq!(guidance("4\n8", "4"), "Output stops before line 2");
        assert_eq!(guidance("4", "4\n8"), "Extra output on line 2");
    }

    #[test]
    fn locates_the_first_useful_change_in_the_output() {
        assert_eq!(
            guidance("a\nB", "a\nb"),
            "Check capitalization on output line 2"
        );
        assert_eq!(guidance("a b", "a\tb"), "Check spacing on output line 1");
        assert_eq!(guidance("é8", "é9"), "Output line 1 differs at character 2");
        assert_eq!(
            guidance("abc", "ab"),
            "Output line 1 differs at character 3"
        );
    }
}
