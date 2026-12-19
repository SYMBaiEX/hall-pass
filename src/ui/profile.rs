use super::profile_tokens as pt;
use super::*;
use chrono::{Datelike, NaiveDate};
use gpui_component::tooltip::Tooltip;
use hall_pass::achievements::Achievements;

fn heat(n: usize) -> u32 {
    pt::heat()[match n {
        0 => 0,
        1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }]
}

fn day_cell(day: StudyDay, end: NaiveDate, index: usize) -> Stateful<Div> {
    let label = format!(
        "{}   ·   {}   ·   {} passed",
        day.date.format("%a, %b %-d, %Y"),
        count(day.submissions, "submission", "submissions"),
        day.passed
    );
    div()
        .id(("profile-day", index))
        .aria_label(label.clone())
        .w_full()
        .h(px(pt::CELL))
        .rounded(px(pt::CELL_RADIUS))
        .bg(rgb(heat(day.submissions)))
        .when(day.date == end, |v| {
            v.border_1().border_color(rgb(colors().accent))
        })
        .hover(|v| v.border_1().border_color(rgb(colors().ink)))
        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
}

fn empty_activity(cx: &Cx) -> Div {
    let badge = row()
        .flex_none()
        .size(px(44.))
        .justify_center()
        .rounded_full()
        .bg(material::fill(Level::Well))
        .border_1()
        .border_color(rgb(colors().edge))
        .child(icon("calendar", mark::LARGE, colors().accent));
    let heading = title("No practice yet", ty::SMALL_TITLE);
    let guidance = txt(
        "Submit any exercise to start a day-by-day record of your practice.",
        ty::CONTROL,
        colors().soft,
    );
    let action = button(
        cx,
        "Browse courses",
        "book-open",
        Act::Go(Page::Courses),
        true,
    )
    .flex_none();
    if viewport().inner() < 560. {
        col()
            .gap(px(space::XS))
            .child(row().gap(px(space::SM)).child(badge).child(heading))
            .child(guidance)
            .child(action)
    } else {
        row()
            .gap(px(look().space(space::MD)))
            .child(badge)
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(heading)
                    .child(guidance),
            )
            .child(action)
    }
    .py(px(space::XS))
}

fn calendar(p: &Profile, end: NaiveDate, cx: &Cx) -> Div {
    let days = p.activity(end);
    let attempts = days.iter().map(|d| d.submissions).sum();
    let active = days.iter().filter(|d| d.submissions > 0).count();
    let panel = card()
        .px(px(look().space(space::LG)))
        .py(px(look().space(space::MD)))
        .gap(px(space::SM))
        .child(
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .justify_between()
                .child(title("Study activity", ty::CARD_TITLE))
                .when(attempts > 0, |v| {
                    v.child(txt(
                        format!(
                            "{}   ·   {}",
                            count(attempts, "submission", "submissions"),
                            count(active, "active day", "active days")
                        ),
                        ty::CONTROL,
                        colors().soft,
                    ))
                }),
        );
    if attempts == 0 {
        return panel.child(empty_activity(cx));
    }

    let start = days[0].date;
    let offset = start.weekday().num_days_from_monday() as usize;
    let weeks = (days.len() + offset).div_ceil(7);
    let inset = look().space(space::LG);
    let available = viewport().inner() - 2. * (inset + layout::RULE) - pt::LABEL_WIDTH;
    let per_row = if available / weeks as f32 - pt::CELL_GAP < pt::MIN_CELL_WIDTH {
        weeks.div_ceil(2)
    } else {
        weeks
    };
    let rows = (0..weeks)
        .step_by(per_row)
        .map(|first| calendar_row(&days, end, offset, first..(first + per_row).min(weeks)));
    let mut scale = row().flex_wrap().gap(px(space::SM)).child(txt(
        "Submissions per day",
        ty::LABEL,
        colors().soft,
    ));
    for (shade, label) in pt::heat().into_iter().zip(["0", "1", "2–4", "5–9", "10+"]) {
        scale = scale.child(
            row()
                .gap(px(space::TINY))
                .child(
                    div()
                        .size(px(pt::CELL))
                        .rounded(px(pt::CELL_RADIUS))
                        .bg(rgb(shade)),
                )
                .child(txt(label, ty::LABEL, colors().soft)),
        );
    }
    panel.children(rows).child(
        row()
            .flex_wrap()
            .gap(px(space::XS))
            .justify_between()
            .child(txt(
                format!(
                    "{} – {}",
                    start.format("%b %-d, %Y"),
                    end.format("%b %-d, %Y")
                ),
                ty::META,
                colors().soft,
            ))
            .child(scale),
    )
}

// Offset and IDs stay relative to the first week of the rolling
// year, so splitting the chart never duplicates or reassigns a hover target.
fn calendar_row(
    days: &[StudyDay],
    end: NaiveDate,
    offset: usize,
    weeks: std::ops::Range<usize>,
) -> Div {
    let mut labels = col()
        .flex_none()
        .w(px(pt::LABEL_WIDTH))
        .gap(px(pt::CELL_GAP))
        .child(div().h(px(pt::MONTH_HEIGHT)));
    for weekday in ["Mon", "", "Wed", "", "Fri", "", "Sun"] {
        labels = labels.child(
            row()
                .h(px(pt::CELL))
                .child(txt(weekday, ty::LABEL, colors().soft)),
        );
    }
    let mut grid = div().flex().gap(px(pt::CELL_GAP)).child(labels);
    for week in weeks.clone() {
        let mut block = col().flex_1().min_w_0().gap(px(pt::CELL_GAP));
        let mut month = div().relative().h(px(pt::MONTH_HEIGHT));
        let mut cells = vec![];
        for weekday in 0..7 {
            let index = week * 7 + weekday;
            let day = index.checked_sub(offset).and_then(|i| days.get(i));
            if let Some(day) = day {
                // A month starting in either of the last two weeks of the
                // first row has no room there. Carry its name to row two.
                let first = index == offset && day.date.day() <= 10;
                let carry = weeks.start > 0 && index == weeks.start * 7 && day.date.day() <= 15;
                if week + 2 < weeks.end && (day.date.day() == 1 || first || carry) {
                    month = month.child(
                        txt(day.date.format("%b").to_string(), ty::LABEL, colors().soft)
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(px(pt::LABEL_WIDTH)),
                    );
                }
                cells.push(day_cell(*day, end, index).into_any_element());
            } else {
                cells.push(div().h(px(pt::CELL)).into_any_element());
            }
        }
        block = block.child(month).children(cells);
        grid = grid.child(block);
    }
    grid
}

fn stats(p: &Profile, end: NaiveDate, dense: bool) -> Div {
    let metrics = [
        ("flame", p.streak(end), "Current streak"),
        ("trophy", p.record, "Best streak"),
        ("graduation-cap", p.completed.len(), "Exercises passed"),
        ("code-xml", p.coding.len(), "Code challenges"),
        ("ribbon", p.credentials.len(), "Certificates"),
    ];
    if dense {
        let cramped = viewport().inner() < 560.;
        let mut strip = row()
            .flex_wrap()
            .gap(px(look().space(if cramped {
                space::XS
            } else {
                space::SM
            })))
            .items_center()
            .when(cramped, |v| v.justify_between());
        for (symbol, n, label) in metrics {
            let label = if cramped {
                match label {
                    "Current streak" => "Streak",
                    "Best streak" => "Best",
                    "Exercises passed" => "Passed",
                    "Code challenges" => "Code",
                    "Certificates" => "Certs",
                    other => other,
                }
            } else {
                label
            };
            strip = strip.child(
                row()
                    .flex_none()
                    .items_center()
                    .gap(px(if cramped { space::TINY } else { space::XS }))
                    .child(insignia::badge(
                        symbol,
                        0,
                        insignia::Finish::Emblem,
                        f32::from(mark::MEDIUM),
                    ))
                    .child(material::number(
                        n.to_string(),
                        ty::SMALL_TITLE,
                        colors().ink,
                    ))
                    .child(txt(label, ty::LABEL, colors().soft)),
            );
        }
        return strip;
    }
    let compact = viewport().inner() < pt::FULL_PROFILE;
    let group =
        |indices: std::ops::Range<usize>| {
            let mut strip = row().gap(px(look().space(if compact {
                space::XS
            } else {
                space::MD
            })));
            for (position, index) in indices.enumerate() {
                if position > 0 {
                    strip = strip.child(
                        div()
                            .flex_none()
                            .w(px(layout::RULE))
                            .h(px(layout::ACTION))
                            .bg(rgb(colors().edge)),
                    );
                }
                let (symbol, n, label) = metrics[index];
                let value = if index < 2 {
                    count(n, "day", "days")
                } else {
                    n.to_string()
                };
                let text = txt(label, ty::META, colors().soft);
                let value = material::number(value, ty::CARD_TITLE, colors().ink);
                let icon =
                    insignia::badge(symbol, 0, insignia::Finish::Emblem, f32::from(mark::COURSE));
                let metric = if compact {
                    col()
                        .items_center()
                        .child(row().gap(px(space::XS)).child(icon).child(value))
                        .child(text.text_center())
                } else {
                    row()
                        .gap(px(space::SM))
                        .child(icon)
                        .child(col().child(value).child(text))
                };
                strip = strip.child(metric.flex_1().min_w_0().when(
                    look().modern() && !compact,
                    |v| {
                        v.p(px(space::SM))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .bg(material::fill(Level::Well))
                            .border_1()
                            .border_color(rgb(colors().edge))
                    },
                ));
            }
            strip
        };
    if viewport().columns(pt::METRIC_WIDTH, metrics.len()) < metrics.len() {
        col()
            .gap(px(space::SM))
            .child(group(0..2))
            .child(group(2..metrics.len()))
    } else {
        group(0..metrics.len())
    }
}

impl Hall {
    pub fn profile(&self, cx: &Cx) -> Div {
        let p = &self.p;
        let awards = Achievements::from_profile(p);
        let end = today();
        let xp = p.xp();
        let progress = xp % XP_PER_LEVEL;
        let name = if p.name.is_empty() {
            "Learner".to_owned()
        } else {
            p.name.clone()
        };
        let inner = viewport().inner();
        let stacked = inner < pt::FULL_PROFILE;
        let narrow = viewport().columns(pt::RECORD_WIDTH, 2) == 1;
        let short = viewport().height < layout::COMPACT_HEIGHT;
        let compact = short && narrow;
        let achievement_label = if compact {
            format!("Awards {} / {}", awards.earned(), awards.total())
        } else {
            format!(
                "All achievements  ·  {} / {}",
                awards.earned(),
                awards.total()
            )
        };
        let guide_clearance = layout::BADGE + look().space(space::LG);
        let identity = row()
            .gap(px(look().space(if narrow { space::XS } else { space::MD })))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex_none()
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(colors().selected_edge))
                    .child(self.item(
                        0,
                        if compact {
                            mark::USER * 0.8
                        } else if short {
                            mark::USER
                        } else {
                            mark::PROFILE
                        },
                    )),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(
                        title(
                            name.clone(),
                            if compact {
                                ty::SMALL_TITLE
                            } else if short {
                                ty::ROW_TITLE
                            } else {
                                ty::SECTION
                            },
                        )
                        .truncate()
                        .id("profile-name")
                        .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx)),
                    )
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(insignia::league(p, mark::MEDIUM))
                            .child(txt(
                                p.league(),
                                if compact { ty::META } else { ty::CONTROL },
                                colors().ink,
                            )),
                    ),
            );
        let level = col()
            .w(px(if narrow {
                pt::LEVEL_COMPACT
            } else {
                pt::LEVEL_WIDTH
            }))
            .flex_none()
            .gap(px(space::TINY))
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .child(title(
                        format!("Level {}", p.level()),
                        if short {
                            ty::SMALL_TITLE
                        } else {
                            ty::ROW_TITLE
                        },
                    ))
                    .child(
                        txt(
                            format!("{xp} XP"),
                            if compact { ty::META } else { ty::CONTROL },
                            colors().accent,
                        )
                        .font_weight(FontWeight::BOLD),
                    ),
            )
            .child(bar(progress, XP_PER_LEVEL, true))
            .when(!short, |v| {
                v.child(txt(
                    format!("{} XP to level {}", XP_PER_LEVEL - progress, p.level() + 1),
                    ty::META,
                    colors().soft,
                ))
            });
        let certificate_copy = col()
            .min_w_0()
            .gap(px(space::TINY))
            .child(
                txt("Certificate name", ty::CONTROL, colors().ink)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when(!short, |v| {
                v.child(txt(
                    "Shown on your profile and certificates.",
                    ty::META,
                    colors().soft,
                ))
            });
        let certificate_controls = row()
            .flex_wrap()
            .items_center()
            .gap(px(space::XS))
            .when(narrow, |v| v.w_full())
            .when(short, |v| v.pr(px(guide_clearance)))
            .child(
                div()
                    .when(narrow, |v| v.flex_1().min_w(px(220.)))
                    .when(!narrow, |v| v.flex_none().w(px(layout::NAME_INPUT)))
                    .child(Input::new(&self.name).aria_label("Certificate name")),
            )
            .child(button(
                cx,
                if compact { "Save" } else { "Save name" },
                "check",
                Act::SaveName,
                false,
            ));
        let edit = if narrow {
            col()
                .gap(px(look().space(space::SM)))
                .child(certificate_copy)
                .child(certificate_controls)
        } else {
            row()
                .items_center()
                .justify_between()
                .gap(px(look().space(space::LG)))
                .child(certificate_copy.flex_1())
                .child(certificate_controls.flex_none())
        };
        let summary = row()
            .gap(px(look().space(if short || stacked {
                space::SM
            } else {
                space::XXL
            })))
            .child(identity)
            .child(level);
        let hero = card()
            .bg(material::fill(Level::Hero))
            .px(px(look().space(if compact {
                space::SM
            } else if short {
                space::MD
            } else {
                space::LG
            })))
            .py(px(look().space(if short { space::XS } else { space::MD })))
            .gap(px(look().space(if compact {
                space::XS
            } else if short {
                space::SM
            } else {
                space::MD
            })))
            .child(summary)
            .child(rule())
            .child(stats(p, end, short))
            .child(edit);
        let mut topics = learning::mastery(&self.lib, p);
        topics.retain(|t| t.retries + t.due > 0);
        topics.sort_by_key(|t| std::cmp::Reverse((t.retries, t.due)));
        let motion = if p.reduce_motion {
            "Enable motion"
        } else {
            "Reduce motion"
        };
        let cloud = self.cloud_controls(cx);
        let completed_work = if narrow && p.courses.is_empty() && p.projects.is_empty() {
            Self::empty_finished(cx)
        } else {
            div()
                .flex()
                .when(narrow, |v| v.flex_col())
                .gap(px(look().space(space::MD)))
                .child(self.finished(false, narrow, cx))
                .child(self.finished(true, narrow, cx))
        };
        col()
            .gap(px(look().space(if short {
                space::SM
            } else {
                space::MD
            })))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .justify_between()
                    .child(title(
                        "Profile",
                        if compact {
                            ty::ROW_TITLE
                        } else if short {
                            ty::SECTION
                        } else {
                            ty::PAGE
                        },
                    ))
                    .child(
                        row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(look().space(if compact {
                                space::XS
                            } else if narrow {
                                space::SM
                            } else {
                                space::LG
                            })))
                            .child(button(cx, motion, "sparkle", Act::Motion, false).tooltip(
                                |w, cx| {
                                    Tooltip::new(
                                        "Toggle background, progress and celebration motion",
                                    )
                                    .build(w, cx)
                                },
                            ))
                            .child(link(cx, &achievement_label, Act::Go(Page::Awards))),
                    ),
            )
            .child(hero)
            .child(cloud)
            .when(!p.portfolios.is_empty(), |page| {
                let content = row()
                    .gap(px(look().space(space::SM)))
                    .when(!narrow, |v| v.flex_1().min_w_0())
                    .child(icon("book-open", mark::COURSE, colors().accent))
                    .child(
                        col().flex_1().min_w_0().gap(px(space::XS))
                            .child(title(
                                format!("My portfolio   ·   {}", count(p.portfolios.len(), "submission", "submissions")),
                                ty::CARD_TITLE,
                            ))
                            .child(txt(
                                "Save submitted code and self-reviewed writing as Markdown. Check for private details before sharing.",
                                ty::CONTROL,
                                colors().soft,
                            )),
                    );
                let export = button(cx, "Export portfolio…", "download", Act::ExportPortfolio, false);
                let body = if narrow {
                    col().child(content).child(row().justify_end().child(export))
                } else {
                    row().child(content).child(export)
                };
                page.child(card().p(px(look().space(space::MD))).child(body.gap(px(look().space(space::SM)))))
            })
            .child(card().p(px(look().space(space::MD))).child(
                col().gap(px(space::SM))
                    .child(title("Weekly study goal",ty::CARD_TITLE))
                    .child(txt("Choose how many days to practice each week. Every attempt counts.",ty::CONTROL,colors().soft))
                    .child((1..=7).fold(row().flex_wrap().gap(px(space::XS)), |v,n| v.child(
                        button(cx,&format!("{n} {}",if n==1 {"day"} else {"days"}),"calendar",Act::WeeklyGoal(n),p.goal()==n)
                    )))
            ))
            .child(card().p(px(look().space(space::MD))).child(
                col().gap(px(space::SM))
                    .child(title("Take your practice with you",ty::CARD_TITLE))
                    .child(txt("Save a private JSON file with your drafts, notes, saved lessons, progress, medal count and study settings. Import adds missing drafts, notes and bookmarks. Existing work and grades stay unchanged.",ty::CONTROL,colors().soft))
                    .child(row().flex_wrap().gap(px(space::XS)).child(button(cx,"Save practice file…","download", Act::ExportPractice,false)).child(button(cx,"Import practice…","upload",Act::ImportPractice,false)))
            ))
            .when(!topics.is_empty(), |page| {
                let mut review=col().gap(px(space::SM))
                    .child(title("Topics to revisit",ty::CARD_TITLE));
                for topic in topics.into_iter().take(3){
                    let label=format!("{}   ·   {} of {} passed   ·   {} due   ·   {} missed",topic.name,topic.completed,topic.total,topic.due,topic.retries);
                    review=review.child(row().flex_wrap().gap(px(space::SM)).justify_between()
                        .child(txt(label,ty::CONTROL,colors().soft))
                        .child(link(cx,"Review lesson",Act::Go(Page::Study(topic.key)))));
                }
                page.child(card().p(px(look().space(space::MD))).child(review))
            })
            .child(calendar(p, end, cx))
            .child(completed_work)
    }

    fn empty_finished(cx: &Cx) -> Div {
        let empty_row = |symbol, shade, label, detail| {
            row()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(look().corner(radius::CHIP)))
                .bg(material::fill(Level::Well))
                .px(px(space::SM))
                .py(px(space::XS))
                .child(icon(symbol, mark::MEDIUM, shade))
                .child(
                    txt(label, ty::CONTROL, colors().ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_none(),
                )
                .child(
                    txt(detail, ty::META, colors().soft)
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                )
                .child(txt("0", ty::CONTROL, shade).flex_none())
        };
        card()
            .min_w_0()
            .p(px(look().space(space::MD)))
            .gap(px(space::SM))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(icon("trophy", mark::LARGE, colors().accent))
                    .child(title("Completed work", ty::CARD_TITLE).flex_1().min_w_0())
                    .child(txt("0", ty::ANSWER, colors().accent)),
            )
            .child(empty_row(
                "book-open",
                colors().lilac,
                "Courses",
                "Pass every exercise in a course",
            ))
            .child(empty_row(
                "hammer",
                colors().accent,
                "Projects",
                "Finish a project",
            ))
            .child(
                row()
                    .justify_end()
                    .child(link(cx, "Browse courses", Act::Go(Page::Courses))),
            )
    }

    fn finished(&self, projects: bool, stacked: bool, cx: &Cx) -> Div {
        let (records, label, symbol, shade) = if projects {
            (
                &self.p.projects,
                "Completed projects",
                "hammer",
                colors().accent,
            )
        } else {
            (
                &self.p.courses,
                "Completed courses",
                "book-open",
                colors().lilac,
            )
        };
        let mut list = card()
            .when(!stacked, |v| v.flex_1())
            .min_w_0()
            .p(px(look().space(space::MD)))
            .gap(px(space::SM))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(icon(symbol, mark::LARGE, shade))
                    .child(title(label, ty::CARD_TITLE).flex_1().min_w_0())
                    .child(txt(records.len().to_string(), ty::ANSWER, shade)),
            );
        if records.is_empty() {
            let note = if projects {
                "Finish a project to add it here."
            } else {
                "Pass every exercise in a course to add it here."
            };
            let note = txt(note, ty::CONTROL, colors().soft);
            let browse = link(cx, "Browse courses", Act::Go(Page::Courses));
            if stacked {
                return list.child(col().gap(px(space::XS)).child(note).child(browse));
            }
            return list.child(
                row()
                    .justify_between()
                    .gap(px(space::XS))
                    .child(note.flex_1().min_w_0())
                    .child(browse.flex_none()),
            );
        }
        for key in records {
            let (module, course) = key.split_once("/course/").unwrap_or(("", key));
            let available = self
                .lib
                .modules
                .iter()
                .find(|m| m.id == module)
                .and_then(|m| {
                    m.courses
                        .iter()
                        .find(|c| c.id == course && c.project == projects)
                        .map(|c| (m, c))
                });
            if let Some((m, c)) = available {
                let destination = Act::Go(Page::Syllabus(m.id.clone(), c.id.clone()));
                list = list.child(
                    tap(cx, c.title.clone(), destination)
                        .rounded(px(look().corner(radius::CHIP)))
                        .p(px(space::XS))
                        .hover(|v| v.bg(rgb(colors().hover)))
                        .child(
                            row()
                                .gap(px(space::SM))
                                .child(icon("circle-check", mark::MEDIUM, colors().green))
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            txt(c.title.clone(), ty::BODY, colors().ink)
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(txt(m.title.clone(), ty::META, colors().soft)),
                                )
                                .child(icon("chevron-right", mark::MEDIUM, colors().soft)),
                        ),
                );
            } else {
                let name = self
                    .p
                    .course_titles
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| course.replace('-', " "));
                list = list.child(
                    row()
                        .gap(px(space::SM))
                        .p(px(space::XS))
                        .child(icon("circle-check", mark::MEDIUM, colors().green))
                        .child(txt(name, ty::BODY, colors().ink).flex_1().min_w_0())
                        .child(txt("Module unavailable", ty::META, colors().soft).flex_none()),
                );
            }
        }
        list
    }
}

impl Hall {
    pub(super) fn export_practice(&mut self, cx: &mut Cx) {
        let document = handoff::export(&self.lib, &self.p).to_string();
        self.save_document(document, "Hall-Pass-practice.json", "json", cx);
    }

    pub(super) fn export_portfolio(&mut self, cx: &mut Cx) {
        if self.p.portfolios.is_empty() {
            self.msg = "Submit a program or self-reviewed piece first.".into();
            return;
        }
        let document = self.p.portfolio_markdown();
        self.save_document(document, "Hall-Pass-portfolio.md", "md", cx);
    }

    pub(super) fn save_document(
        &self,
        document: String,
        name: &'static str,
        ext: &'static str,
        cx: &mut Cx,
    ) {
        let rx = cx.prompt_for_new_path(&dirs::download_dir().unwrap_or_else(home), Some(name));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let result = if path.extension().is_some_and(|v| v == ext) {
                    atomic(&path, document.as_bytes())
                } else {
                    Err(anyhow::anyhow!("Use the .{ext} file extension"))
                };
                this.update(cx, |s, cx| {
                    s.msg = result
                        .map(|_| format!("Saved to {}", path.display()))
                        .unwrap_or_else(|e| e.to_string());
                    cx.notify()
                })
                .ok();
            }
        })
        .detach()
    }
}
