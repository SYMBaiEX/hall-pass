use super::lesson::block;
use super::{navigation_tokens as nav, *};
#[cfg(not(target_family = "wasm"))]
use hall_pass::grade::hash;
fn step(cx: &Cx, label: &str, v: String, minus: String, plus: String) -> Div {
    row()
        .min_w_0()
        .w_full()
        .flex_wrap()
        .gap(px(space::SM))
        .items_center()
        .child(
            txt(label.to_owned(), ty::BODY, colors().ink)
                .flex_none()
                .whitespace_nowrap(),
        )
        .child(
            row()
                .flex_none()
                .items_center()
                .gap(px(space::XS))
                .child(key_chip(cx, "−", false, Act::Input(minus)))
                .child(mono(v).w(px(layout::STEP_VALUE)).text_center())
                .child(key_chip(cx, "+", false, Act::Input(plus))),
        )
}

fn measurement(label: &str, value: String, width: f32) -> Div {
    row()
        .flex_none()
        .min_w(px(width))
        .gap(px(space::XS))
        .items_center()
        .child(txt(label.to_owned(), ty::CONTROL, colors().soft).whitespace_nowrap())
        .child(mono(value).w(px(layout::STEP_VALUE / 2.)).text_right())
}
fn pair(s: &str) -> (i32, i32) {
    s.split_once(',')
        .and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
        .unwrap_or_default()
}

fn editor_height(height: f32, available: f32, has_report: bool, side_by_side: bool) -> f32 {
    if has_report && side_by_side {
        height.min((available / 3.).max(layout::EDITOR_MIN))
    } else {
        height
    }
}

// The Mac keeps its report on Hall. The browser owns it in the practice
// session, outside the shared editor fields.
#[derive(Clone, Copy)]
pub(super) enum CodeStatus {
    Retry,
    Passed,
    Submitted,
}

impl CodeStatus {
    pub(super) fn from_check(passed: bool, submitted: bool) -> Self {
        match (passed, submitted) {
            (false, _) => Self::Retry,
            (true, false) => Self::Passed,
            (true, true) => Self::Submitted,
        }
    }
}

impl Hall {
    // Main and Tests occupy the first two slots. Keep every named file's
    // index stable when a learner resizes the window after running tests.
    pub(super) fn on_results_tab(&self, e: &Exercise) -> bool {
        e.code() && self.tab == e.files.len() + 2
    }

    pub(super) fn code(
        &self,
        e: &Exercise,
        height: f32,
        status: Option<CodeStatus>,
        result: Option<Div>,
        cx: &Cx,
    ) -> Div {
        let ext = e.kind.as_str();
        let modern = look().modern();
        let width = nav::work_width() - 2. * nav::inset(nav::work_width());
        let results = self.on_results_tab(e);
        let setup = if ext == "sql" { "Setup" } else { "Tests" };
        let files = std::iter::once(setup.to_owned())
            .chain(e.files.keys().map(|file| format!("{file}.{ext}")));
        let outcome = status.map(|check| match check {
            CodeStatus::Submitted => (
                "circle-check",
                "Recorded",
                colors().green,
                "Practice recorded. Open Results for the explanation and output.",
            ),
            CodeStatus::Passed => (
                "circle-check",
                "Passed",
                colors().green,
                "Check passed. Submit to record your practice.",
            ),
            CodeStatus::Retry => (
                "pencil",
                "Try again",
                colors().accent,
                "Open Results to see what to change. Your code is still here.",
            ),
        });
        let outcome_width = outcome.map_or(0., |(_, label, _, _)| {
            if width >= 500. {
                (label.len() + 3) as f32 * 7. + space::XS
            } else {
                14.
            }
        });
        let grouped = !e.files.is_empty()
            && (nav::work_width() < 760.
                || nav::work_height() < 550.
                || e.files.len() > 2
                || (modern
                    && e.files.keys().map(|f| f.len() + 14).sum::<usize>() as f32 * 8.
                        + 370.
                        + outcome_width
                        > width));
        let file_tab = |name: &str, symbol: &str, index, essential: bool| {
            let action = Act::File(index);
            if modern {
                surfaces::tab(
                    cx,
                    name,
                    if width < 415. && !essential {
                        ""
                    } else {
                        symbol
                    },
                    self.tab == index,
                    action,
                    true,
                )
            } else {
                key_chip(cx, name, self.tab == index, action)
            }
        };
        let mut tabs = row()
            .gap(px(space::XS))
            .when(!modern, |v| v.flex_wrap())
            .child(file_tab(&format!("main.{ext}"), "file-code", 0, false));
        let mut caption = None;
        if grouped {
            let choices = files
                .enumerate()
                .map(|(i, filename)| {
                    let active = self.tab == i + 1;
                    if active {
                        caption = Some(format!("{filename}  ·  Read only"));
                    }
                    (filename, active, Act::File(i + 1))
                })
                .collect();
            tabs = tabs.child(action_menu(
                cx,
                "reference-files",
                format!("{setup} & files"),
                choices,
            ));
        } else {
            for (i, filename) in files.enumerate() {
                let label = if modern {
                    if self.tab == i + 1 {
                        caption = Some(format!("{filename}  ·  Read only"));
                    }
                    filename
                } else {
                    format!("{filename} · read only")
                };
                tabs = tabs.child(file_tab(&label, "lock", i + 1, false));
            }
        }
        let legacy_results = if modern {
            None
        } else {
            outcome.map(|(_, label, _, _)| format!("Results · {}", label.to_lowercase()))
        };
        let mut results_tab = file_tab(
            legacy_results.as_deref().unwrap_or("Results"),
            outcome
                .map(|(symbol, _, _, _)| symbol)
                .unwrap_or("list-checks"),
            e.files.len() + 2,
            outcome.is_some(),
        );
        if modern && let Some((_, label, color, description)) = outcome {
            results_tab = results_tab
                .aria_description(description)
                .when(width >= 500., |tab| {
                    tab.child(
                        txt(format!("· {label}"), ty::LABEL, color)
                            .font_family(look().mono())
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap(),
                    )
                })
                .when(width < 500., |tab| {
                    tab.child(div().size(px(6.)).rounded_full().bg(rgb(color)).flex_none())
                });
        }
        tabs = tabs.child(results_tab);
        let selected = if grouped {
            if results { 2 } else { self.tab.min(1) }
        } else {
            self.tab
        };
        let shell = |body: Div| {
            #[cfg(target_os = "macos")]
            if e.files.is_empty() {
                let results_label = outcome.map_or("Results".to_owned(), |(_, label, _, _)| {
                    format!("Results, {label}")
                });
                let segments = mac::kit::segments(
                    cx,
                    "editor-source-tabs",
                    vec![
                        (
                            "Editor",
                            format!("Edit main.{ext}"),
                            self.tab == 0,
                            Act::File(0),
                        ),
                        (
                            setup,
                            format!("{setup}, read only"),
                            self.tab == 1,
                            Act::File(1),
                        ),
                        ("Results", results_label, results, Act::File(2)),
                    ],
                );
                let label = outcome.map(|(_, label, color, _)| txt(label, ty::META, color));
                return col()
                    .gap(px(space::XS))
                    .child(
                        row()
                            .flex_wrap()
                            .justify_between()
                            .gap(px(space::XS))
                            .child(segments)
                            .children(label),
                    )
                    .child(
                        material::surface(col(), Level::Well)
                            .rounded(px(look().corner(radius::CONTROL)))
                            .child(material::reveal(("editor-pane", selected), body)),
                    );
            }
            if modern {
                surfaces::panel(
                    "source-tabs",
                    tabs,
                    selected,
                    body,
                    colors().code_surface,
                    self.p.reduce_motion || cx.reduce_motion(),
                )
            } else {
                col().min_w_0().gap(px(space::SM)).child(tabs).child(body)
            }
        };
        if results {
            let body = result.unwrap_or_else(|| {
                txt(
                    "Run your code to see test results here.",
                    ty::BODY,
                    colors().soft,
                )
                .p(px(space::MD))
            });
            return shell(body);
        }
        let mut v = col()
            .min_w_0()
            .gap(px(space::SM))
            .when(modern && self.tab != 0, |v| v.p(px(space::SM)));
        if let Some(name) = caption {
            v = v.child(txt(name, ty::CONTROL, colors().lilac));
        }
        if ext == "sql" && !e.files.is_empty() && (self.tab > 0 || nav::work_height() >= 480.) {
            v = v.child(txt(
                "One query runs on each dataset. Compare the rows in Setup and the other files.",
                ty::META,
                colors().soft,
            ));
        }
        shell(if self.tab == 0 {
            v.child(surfaces::editor(
                &self.editor,
                editor_height(
                    height,
                    nav::work_height(),
                    status.is_some(),
                    !nav::stacked(),
                ),
            ))
        } else if self.tab == 1 {
            v.child(block(&format!(
                "{}\n\nExpected output\n{}",
                if e.tests.is_empty() {
                    "Compare standard output"
                } else {
                    &e.tests
                },
                e.expected
            )))
        } else {
            v.child(block(
                e.files
                    .values()
                    .nth(self.tab - 2)
                    .map(|s| s.as_str())
                    .unwrap_or(""),
            ))
        })
    }
    pub(super) fn lab(&self, e: &Exercise, checked: Option<bool>, cx: &Cx) -> Div {
        let input = self.entry.read(cx).value();
        let s = input.as_str();
        let mut v = col().min_w_0().gap(px(space::SM));
        let kind = e.kind.as_str();
        let compact = nav::work_width() < 640.;
        match kind {
            "pick" => {
                for (i, o) in e.options.iter().enumerate() {
                    let selected = o == s;
                    let result = checked.filter(|_| selected);
                    let tint = match result {
                        Some(true) => colors().green,
                        Some(false) => colors().flame,
                        None if selected => colors().accent,
                        None => colors().edge,
                    };
                    let control = key_tap(cx, o.clone(), Act::Input(o.clone()));
                    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                    let control = match i {
                        0 => smoke::companion::probe(control, "Quick choice 0"),
                        1 => smoke::companion::probe(control, "Quick choice 1"),
                        2 => smoke::companion::probe(control, "Quick choice 2"),
                        _ => control,
                    };
                    v = v.child(
                        control
                            .aria_selected(selected)
                            .min_w_0()
                            .rounded(px(look().corner(radius::CARD)))
                            .border_1()
                            .border_color(rgb(tint))
                            .bg(rgb(if selected {
                                colors().selected
                            } else {
                                colors().panel
                            }))
                            .hover(|v| v.border_color(rgb(colors().lilac)))
                            .p(px(look().space(space::MD)))
                            .child(
                                row()
                                    .gap(px(space::SM))
                                    .child(match result {
                                        Some(pass) => answer_mark(
                                            pass,
                                            mark::MEDIUM,
                                            tint,
                                            self.p.reduce_motion || cx.reduce_motion(),
                                        ),
                                        None => jewel(false, selected, mark::MEDIUM as f32),
                                    })
                                    .child(
                                        txt(
                                            format!("{}   {}", (b'A' + i as u8) as char, o),
                                            if self.p.large {
                                                ty::READING_LARGE
                                            } else {
                                                ty::READING
                                            },
                                            colors().ink,
                                        )
                                        .flex_1()
                                        .min_w_0(),
                                    ),
                            ),
                    )
                }
            }
            "order" => {
                v = v.child(txt(
                    "Select each step in order. Select it again to remove it.",
                    ty::CONTROL,
                    colors().soft,
                ));
                let mut opts = s
                    .split('~')
                    .filter(|s| e.options.iter().any(|o| o == s))
                    .collect::<Vec<_>>();
                if compact {
                    let answer_size = if self.p.large {
                        ty::READING_LARGE
                    } else {
                        ty::READING
                    };
                    let choice_row = |key: String,
                                      text: String,
                                      selected: bool,
                                      number: Option<usize>,
                                      input: String| {
                        key_tap(cx, key, Act::Input(input))
                            .aria_selected(selected)
                            .min_w_0()
                            .w_full()
                            .rounded(px(look().corner(radius::CARD)))
                            .border_1()
                            .border_color(rgb(if selected {
                                colors().accent
                            } else {
                                colors().edge
                            }))
                            .bg(rgb(if selected {
                                colors().selected
                            } else {
                                colors().panel
                            }))
                            .hover(|v| v.border_color(rgb(colors().lilac)))
                            .px(px(look().space(space::SM)))
                            .py(px(look().space(space::XS)))
                            .child(
                                row()
                                    .min_w_0()
                                    .gap(px(space::SM))
                                    .items_center()
                                    .child(if let Some(number) = number {
                                        txt(format!("{number:02}"), ty::CONTROL, colors().accent)
                                            .font_family(look().mono())
                                            .font_weight(FontWeight::MEDIUM)
                                            .w(px(20.))
                                            .flex_none()
                                    } else {
                                        div().w(px(20.)).flex_none().child(
                                            div()
                                                .size(px(12.))
                                                .rounded_full()
                                                .border_1()
                                                .border_color(rgb(colors().soft)),
                                        )
                                    })
                                    .child(txt(text, answer_size, colors().ink).flex_1().min_w_0()),
                            )
                    };
                    for (i, o) in opts.iter().enumerate() {
                        let mut rem = opts.clone();
                        rem.remove(i);
                        v = v.child(choice_row(
                            (*o).to_owned(),
                            (*o).to_owned(),
                            true,
                            Some(i + 1),
                            rem.join("~"),
                        ))
                    }
                    v = v.child(rule());
                    for o in &e.options {
                        if !opts.contains(&o.as_str()) {
                            opts.push(o);
                            v = v.child(choice_row(
                                o.clone(),
                                o.clone(),
                                false,
                                None,
                                opts.join("~"),
                            ));
                            opts.pop();
                        }
                    }
                } else {
                    for (i, o) in opts.iter().enumerate() {
                        let mut rem = opts.clone();
                        rem.remove(i);
                        v = v.child(key_chip(
                            cx,
                            &format!("{}.   {o}", i + 1),
                            true,
                            Act::Input(rem.join("~")),
                        ))
                    }
                    v = v.child(rule());
                    for o in &e.options {
                        if !opts.contains(&o.as_str()) {
                            opts.push(o);
                            v = v.child(key_chip(cx, o, false, Act::Input(opts.join("~"))));
                            opts.pop();
                        }
                    }
                }
            }
            "hash" | "sig" | "mine" | "answer" => {
                v = v.child(
                    Input::new(&self.entry)
                        .aria_label("Answer")
                        .appearance(true)
                        .bordered(true)
                        .focus_bordered(true)
                        .min_w_0()
                        .w_full()
                        .min_h(px(44.))
                        .px(px(look().space(if compact {
                            space::SM
                        } else {
                            space::MD
                        })))
                        .py(px(look().space(space::XS)))
                        .rounded(px(look().corner(radius::CARD)))
                        .border_1()
                        .border_color(rgb(colors().edge))
                        .bg(rgb(colors().panel))
                        .text_color(rgb(colors().ink)),
                );
                if kind == "hash" || kind == "mine" {
                    let digest = if kind == "hash" {
                        hash(s)
                    } else {
                        hash(&format!("block:7:{s}"))
                    };
                    let mut label = col().gap(px(space::XS)).child(cap("LIVE DIGEST"));
                    let original = hash("Hall Pass");
                    let highlight_ranges = |i: usize, line: &str| {
                        line.bytes()
                            .enumerate()
                            .filter(|(j, b)| {
                                if kind == "mine" {
                                    i + j < 2
                                } else {
                                    original.as_bytes()[i + j] != *b
                                }
                            })
                            .map(|(j, _)| {
                                (
                                    j..j + 1,
                                    HighlightStyle {
                                        color: Some(rgb(colors().accent).into()),
                                        ..Default::default()
                                    },
                                )
                            })
                            .collect::<Vec<_>>()
                    };
                    if compact {
                        let mut groups = row().min_w_0().w_full().gap(px(space::XS)).flex_wrap();
                        for i in (0..digest.len()).step_by(8) {
                            let end = (i + 8).min(digest.len());
                            let line = &digest[i..end];
                            groups = groups.child(
                                div()
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .text_color(rgb(colors().lilac))
                                    .text_size(px(ty::BODY as f32))
                                    .font_family(look().mono())
                                    .child(
                                        StyledText::new(line.to_owned())
                                            .with_highlights(highlight_ranges(i, line)),
                                    ),
                            )
                        }
                        label = label.child(groups);
                    } else {
                        for i in (0..digest.len()).step_by(32) {
                            let line = &digest[i..i + 32];
                            label = label.child(
                                div()
                                    .text_color(rgb(colors().lilac))
                                    .text_size(px(ty::ANSWER as f32))
                                    .font_family(look().mono())
                                    .child(
                                        StyledText::new(line.to_owned())
                                            .with_highlights(highlight_ranges(i, line)),
                                    ),
                            )
                        }
                    }
                    v = v.child(
                        card()
                            .gap(px(space::SM))
                            .p(px(look().space(if nav::work_width() < 510. {
                                space::SM
                            } else {
                                space::LG
                            })))
                            .child(label),
                    );
                    if kind == "mine" {
                        let n = s.parse::<u32>().unwrap_or(0);
                        v = v.child(row().gap(px(space::XS)).children(
                            [1, 10, 100].into_iter().map(|k| {
                                key_chip(
                                    cx,
                                    &format!("+{k}"),
                                    false,
                                    Act::Input(n.saturating_add(k).to_string()),
                                )
                            }),
                        ))
                    } else {
                        v = v.child(txt(
                            "Highlighted digits differ from the original hash.",
                            ty::CONTROL,
                            colors().soft,
                        ))
                    }
                } else if kind == "sig" {
                    let r = evaluate(e, s);
                    v = v.child(tag(
                        "shield-check",
                        r.output,
                        if r.pass {
                            colors().green
                        } else {
                            colors().soft
                        },
                    ))
                }
            }
            "circuit" | "pair" => {
                let two = kind == "pair";
                let gates: &[&str] = if two {
                    &["H0", "X0", "Z0", "H1", "X1", "Z1", "CX"]
                } else {
                    &["H", "X", "Z"]
                };
                let mut seq = s.split_whitespace().collect::<Vec<_>>();
                seq.pop();
                let mut g = row().gap(px(space::XS)).flex_wrap();
                if s.len() < 177 {
                    for gate in gates {
                        g = g.child(key_chip(
                            cx,
                            gate,
                            false,
                            Act::Input(format!("{s} {gate}").trim().into()),
                        ))
                    }
                }
                v = v
                    .child(g.child(key_chip(cx, "Undo", false, Act::Input(seq.join(" ")))))
                    .child(block(&format!(
                        "{}   {}",
                        if two { "|00⟩" } else { "|0⟩" },
                        s.replace(' ', " → ")
                    )))
                    .child(
                        row()
                            .justify_between()
                            .child(txt("Basis   ·   Amplitude", ty::CONTROL, colors().soft))
                            .child(txt("Probability", ty::CONTROL, colors().soft)),
                    );
                if let Some(probs) = quantum(s, two) {
                    for (i, a) in probs.into_iter().enumerate() {
                        let p = a * a;
                        let n = if two { 2 } else { 1 };
                        v = v.child(
                            row()
                                .gap(px(space::SM))
                                .child(mono(format!("|{i:0n$b}⟩   {a:+.4}")))
                                .child(div().flex_1().child(bar(
                                    (p * 1000.).round() as usize,
                                    1000,
                                    a >= 0.,
                                )))
                                .child(
                                    mono(format!("{:.1}%", p * 100.))
                                        .w(px(layout::PERCENT))
                                        .text_right(),
                                ),
                        )
                    }
                }
            }
            "utxo" | "locks" => {
                let choices: &[&str] = if kind == "locks" {
                    &["A", "B", "C"]
                } else {
                    &["3", "5", "8", "11"]
                };
                let mut line = row().gap(px(space::SM)).flex_wrap();
                for &c in choices {
                    let mut set = s
                        .split('+')
                        .filter(|o| choices.contains(o))
                        .collect::<Vec<_>>();
                    let selected = set.contains(&c);
                    if selected {
                        set.retain(|x| x != &c)
                    } else {
                        set.push(c)
                    }
                    line = line.child(
                        key_tap(cx, c, Act::Input(set.join("+")))
                            .flex_none()
                            .min_w(px(if kind == "locks" { 88. } else { 72. }))
                            .p(px(look().space(if nav::work_width() < 510. {
                                space::SM
                            } else {
                                space::LG
                            })))
                            .rounded(px(look().corner(radius::CARD)))
                            .border_1()
                            .border_color(rgb(if selected {
                                colors().accent
                            } else {
                                colors().edge
                            }))
                            .bg(rgb(if selected {
                                colors().selected
                            } else {
                                colors().panel
                            }))
                            .child(title(c, ty::CARD_TITLE).text_center()),
                    )
                }
                v = v.child(line).child(mono(evaluate(e, s).output))
            }
            "tlv" => {
                let mut grid = row().gap(px(space::XS)).flex_wrap();
                for (i, byte) in "07 00 03 00 aa bb cc 08 00 01 00 ff"
                    .split_whitespace()
                    .enumerate()
                {
                    grid = grid.child(
                        col()
                            .gap(px(space::TINY))
                            .items_center()
                            .child(txt(i.to_string(), ty::META, colors().soft))
                            .child(key_chip(
                                cx,
                                byte,
                                s == i.to_string(),
                                Act::Input(i.to_string()),
                            )),
                    )
                }
                v = v.child(grid)
            }
            "line" | "votes" => {
                let votes = kind == "votes";
                let (x, y) = pair(s);
                let (a, b, tick) = if votes { (0, 100, 5) } else { (-5, 5, 1) };
                let adjust = |n: i32, delta: i32| n.saturating_add(delta).clamp(a, b);
                let label = |n| {
                    if votes {
                        format!("{n}%")
                    } else {
                        format!("{n}")
                    }
                };
                v = v
                    .child(step(
                        cx,
                        if votes { "First round" } else { "Weight" },
                        label(x),
                        format!("{},{y}", adjust(x, -tick)),
                        format!("{},{y}", adjust(x, tick)),
                    ))
                    .child(step(
                        cx,
                        if votes { "Second round" } else { "Bias" },
                        label(y),
                        format!("{x},{}", adjust(y, -tick)),
                        format!("{x},{}", adjust(y, tick)),
                    ));
                if votes {
                    v = v.child(bar(x.max(0) as usize, 100, true)).child(bar(
                        y.max(0) as usize,
                        100,
                        false,
                    ))
                } else {
                    for (i, t) in [1, 3, 5].into_iter().enumerate() {
                        v = v.child(
                            row()
                                .min_w_0()
                                .w_full()
                                .flex_wrap()
                                .gap(px(space::SM))
                                .child(measurement("x =", i.to_string(), 52.))
                                .child(measurement("Target", t.to_string(), 88.))
                                .child(measurement(
                                    "Prediction",
                                    (x as i64 * i as i64 + y as i64).to_string(),
                                    128.,
                                )),
                        )
                    }
                }
                v = v.child(block(&evaluate(e, s).output))
            }
            "pods" | "rate" => {
                let rate = kind == "rate";
                let n = if rate {
                    (s.parse::<f64>().unwrap_or(0.) * 10.).round() as i32
                } else {
                    s.parse::<i32>().unwrap_or(1)
                };
                let value = |n: i32| {
                    if rate {
                        format!("{:.1}", n.clamp(0, 10) as f64 / 10.)
                    } else {
                        n.clamp(1, 8).to_string()
                    }
                };
                let report = evaluate(e, s).output;
                let report = if compact && !rate {
                    report.replace(" req/s", "\u{00a0}rps")
                } else {
                    report
                };
                v = v
                    .child(step(
                        cx,
                        if rate {
                            "Learning rate (alpha)"
                        } else {
                            "Desired replicas"
                        },
                        value(n),
                        value(n.saturating_sub(1)),
                        value(n.saturating_add(1)),
                    ))
                    .child(bar(n.max(0) as usize, if rate { 10 } else { 8 }, true))
                    .child(block(&report))
            }
            _ => {}
        }
        v
    }
}
