//! Shared practice results and retry guidance.
use super::navigation_tokens as nav;
use super::reader::rich;
use super::*;
use grade::{Comparison, Report, answer_format_advice};

pub(super) fn result_status(pass: bool, submitted: bool, xp: u16) -> (String, String) {
    match (pass, submitted, xp) {
        (true, true, 0) => (
            "Practice recorded · No new XP".into(),
            "Self-reported practice. This pass was already recorded, so no new XP was awarded.".into(),
        ),
        (true, true, n) => (
            format!("Practice recorded   ·   +{n} XP"),
            format!("Self-reported practice. {n} XP awarded."),
        ),
        (true, false, _) => (
            "Practice check passed · Not submitted".into(),
            "Practice check passed. Nothing was submitted. Submit for XP when ready, or keep editing."
                .into(),
        ),
        (false, true, _) => (
            "Practice attempt · Needs revision".into(),
            "Practice attempt recorded. It needs revision. Show the hint or edit the answer.".into(),
        ),
        (false, false, _) => (
            "Practice check failed · Not submitted".into(),
            "Practice check failed. Nothing was submitted. Show the hint or edit the answer.".into(),
        ),
    }
}

pub(super) fn recovery_advice(e: &Exercise, input: &str) -> String {
    if let Some(advice) = answer_format_advice(e, input) {
        return advice;
    }
    if e.code() {
        "Compare the first different line, edit the main file, then run the practice check again."
            .into()
    } else if input.trim().is_empty() {
        "Enter or choose an answer, then use the practice check. Nothing is submitted yet.".into()
    } else {
        "Edit the same answer and check it again. Open the hint if you want a next step.".into()
    }
}

pub(super) struct Feedback<'a> {
    pub report: &'a Report,
    pub exercise: &'a Exercise,
    pub input: &'a str,
    pub submitted: bool,
    pub xp: u16,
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
        let color = if r.pass { colors().green } else { colors().red };
        let (status, announcement) = result_status(r.pass, self.submitted, self.xp);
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
                        tag(
                            if r.pass { "circle-check" } else { "circle-x" },
                            status,
                            color,
                        )
                        .id("exercise-result-status")
                        .role(Role::Status)
                        .aria_label(announcement),
                    )
                    .children(next),
            )
            .children(stars.map(daily_stars));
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
            let mismatch = r.comparison.as_ref().and_then(mismatch_focus);
            let recovery = col()
                .id("failure-recovery")
                .gap(px(space::SM))
                .child(actions)
                .children(mismatch)
                .child(txt(
                    recovery_advice(e, self.input),
                    ty::CONTROL,
                    colors().ink,
                ))
                .when(self.hint && !e.hint.trim().is_empty(), |v| {
                    v.child(
                        div()
                            .id("failure-hint")
                            .role(Role::Group)
                            .aria_label("Hint")
                            .bg(material::fill(Level::Selected))
                            .border_l_2()
                            .border_color(rgb(colors().accent))
                            .px(px(look().space(space::MD)))
                            .py(px(space::SM))
                            .child(rich(&e.hint, self.large)),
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
            info = info.child(comparison(diff, self.submitted));
        } else if !r.output.is_empty()
            && (r.pass || e.kind != "answer" || answer_format_advice(e, self.input).is_none())
        {
            info = info.child(if e.code() && !r.pass {
                diagnostic_output(&r.output)
            } else {
                mono(r.output.clone())
            });
        }
        if r.pass {
            info = info.child(rich(&e.feedback, self.large));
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
        .child(cap(label))
        .child(mono_scroll(value, color).flex_1().min_w_0())
}

fn mismatch_focus(diff: &Comparison) -> Option<Stateful<Div>> {
    let expected = diff.expected.split('\n').collect::<Vec<_>>();
    let actual = diff.actual.split('\n').collect::<Vec<_>>();
    let (line, expected, actual) = first_mismatch(&expected, &actual)?;
    let compact = nav::work_width() < 520.;
    Some(
        col()
            .id("first-mismatch")
            .role(Role::Group)
            .aria_label(format!("First difference on line {line}"))
            .gap(px(space::XS))
            .overflow_hidden()
            .rounded(px(look().corner(radius::CONTROL)))
            .border_1()
            .border_color(rgb(mix(colors().edge, colors().red, 32)))
            .bg(rgb(colors().signal(false)))
            .p(px(if compact { space::XS } else { space::SM }))
            .child(
                row()
                    .gap(px(space::XS))
                    .child(icon("circle-x", mark::SMALL, colors().red))
                    .child(
                        txt(
                            format!("First difference · line {line}"),
                            ty::CONTROL,
                            colors().red,
                        )
                        .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .when(compact, |v| {
                v.child(mono_inline_pair(
                    "EXPECTED",
                    comparison_line(expected, true),
                    colors().ink,
                ))
                .child(mono_inline_pair(
                    "ACTUAL",
                    comparison_line(actual, true),
                    colors().red,
                ))
            })
            .when(!compact, |v| {
                v.child(mono_pair(
                    "EXPECTED",
                    comparison_line(expected, true),
                    colors().ink,
                ))
                .child(mono_pair(
                    "ACTUAL",
                    comparison_line(actual, true),
                    colors().red,
                ))
            }),
    )
}

fn comparison(diff: &Comparison, submitted: bool) -> Div {
    let expected = diff.expected.split('\n').collect::<Vec<_>>();
    let actual = diff.actual.split('\n').collect::<Vec<_>>();
    let total = expected.len().max(actual.len());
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
            } else if a.is_none() || b.is_none() {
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
