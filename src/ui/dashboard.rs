use super::*;
use chrono::{Datelike, Days};
use material::{Level, fill as finish, number, surface};

// Let headings own the available line. Actions move below them before either
// side needs to truncate, and keep their intrinsic width for hit testing.
fn heading_actions(heading: Div, actions: Div, stacked: bool) -> Div {
    if stacked {
        col().gap(px(space::XS)).child(heading).child(actions)
    } else {
        row()
            .gap(px(space::SM))
            .child(heading.flex_1().min_w_0())
            .child(actions.flex_none())
    }
}

impl Hall {
    pub fn dashboard(&self, cx: &Cx) -> Div {
        let Some(key) = self.lib.next(&self.p) else {
            return self.empty_library("Dashboard", cx);
        };
        let (m, c, h, l) = self.lib.lookup(&key).unwrap();
        let width = viewport().inner();
        let narrow = width < 620.;
        let sidebar = look().rewards && width >= 900.;
        let page_size = if width < 800. { ty::SECTION } else { ty::PAGE };
        let chapters = viewport().columns(280., usize::from(look().chapters));
        let stage = self
            .p
            .in_plan
            .then(|| {
                study::installed_stages(&self.lib)
                    .enumerate()
                    .find(|(_, stage)| {
                        stage
                            .iter(&self.lib)
                            .any(|(path, step)| path.id == m.id && step.id == l.id)
                    })
            })
            .flatten()
            .map(|(i, stage)| {
                let title = if stage.fully_installed(&self.lib) {
                    stage.title
                } else {
                    &c.title
                };
                (i, study::installed_stages(&self.lib).count(), title)
            });
        let ls = c.lessons();
        let n = self.p.count(m, &ls);
        let path = m.path();
        let completed = self.p.count(m, &path);
        let at = ls.iter().position(|p| p.id == l.id).unwrap();
        let first = at.saturating_sub(2).min(ls.len().saturating_sub(5));
        let ch = c.chapters.iter().position(|v| v.id == h.id).unwrap();
        let start_label = if completed == path.len() {
            "Review path"
        } else if n == 0 && self.lib.lookup(&self.p.active).is_none() {
            "Start learning"
        } else {
            "Continue learning"
        };
        let area = if sidebar {
            width - layout::SIDEBAR - space::MD
        } else {
            width
        };
        let short_height = viewport().height < layout::COMPACT_HEIGHT;
        let compact_hero = narrow && short_height;
        let squeezed_hero = short_height && width < 900.;
        let dial = |compact: bool| {
            let width = if narrow {
                (area * 0.27).clamp(108., 150.)
            } else if compact {
                (area * 0.18).clamp(112., 150.)
            } else {
                (area * 0.39).max(170.)
            };
            orbit::dial(
                width,
                ls.iter().map(|l| self.p.done(m, l)).collect(),
                at,
                self.p.reduce_motion || cx.reduce_motion(),
            )
        };
        let visual = if compact_hero {
            None
        } else {
            Some(dial(squeezed_hero))
        };
        let compact_metadata = || {
            if narrow {
                format!(
                    "{}  /  LESSON {:02} OF {:02}  /  CHAPTER {}",
                    m.title.to_uppercase(),
                    at + 1,
                    ls.len(),
                    ch + 1,
                )
            } else {
                format!(
                    "{}  /  LESSON {:02} OF {:02}  /  CHAPTER {}  ·  {}",
                    m.title.to_uppercase(),
                    at + 1,
                    ls.len(),
                    ch + 1,
                    h.title.to_uppercase(),
                )
            }
        };
        let active = if look().modern() {
            let action = button(
                cx,
                start_label,
                "arrow-right",
                Act::Go(Page::Study(key.clone())),
                true,
            )
            .relative()
            .child(self.landmarks.mark(wisp::Stop::Lesson))
            .h(px(if squeezed_hero {
                layout::ACTION
            } else {
                layout::ACTIVE_NODE
            }))
            .px(px(if squeezed_hero { space::LG } else { space::XL }));
            let tint = if self.p.done(m, l) {
                colors().green
            } else {
                colors().xp()
            };
            let reward = tag(
                if self.p.done(m, l) {
                    "circle-check"
                } else {
                    "sparkles"
                },
                if self.p.done(m, l) {
                    "Completed".into()
                } else {
                    format!("+{} XP", l.exercise.xp)
                },
                tint,
            );
            let steps = ls.iter().enumerate().skip(first).take(5).map(|(i, step)| {
                let action = (i == at
                    || self
                        .lib
                        .prerequisite(&self.p, &m.uid(step), self.p.in_plan)
                        .is_none())
                .then(|| Act::Go(Page::Study(m.uid(step))));
                (
                    i,
                    step.title.as_str(),
                    self.p.done(m, step),
                    i > 0 && self.p.done(m, ls[i - 1]),
                    action,
                )
            });
            let active_panel = if squeezed_hero {
                let metadata = compact_metadata();
                let context = col()
                    .min_w_0()
                    .flex_1()
                    .gap(px(space::XS))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::XS))
                            .when(!narrow, |v| {
                                v.child(icon("book-open", mark::SMALL, colors().soft))
                            })
                            .child(cap(metadata).flex_1().min_w_0().truncate()),
                    )
                    .child(
                        title(
                            l.title.clone(),
                            if narrow { ty::CARD_TITLE } else { ty::SECTION },
                        )
                        .min_w_0()
                        .truncate(),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(space::SM))
                            .child(action)
                            .child(reward),
                    );
                let node_height = layout::ACTION - space::XS;
                let mut rail = row()
                    .items_center()
                    .h(px(layout::ACTION))
                    .gap(px(space::XS));
                let mut position = 0;
                for (i, step_title, done, connected, target) in steps {
                    if position > 0 {
                        rail = rail.child(div().flex_1().h(px(layout::RULE)).rounded_full().bg(
                            rgb(if connected {
                                colors().green
                            } else {
                                colors().edge
                            }),
                        ));
                    }
                    position += 1;
                    let selected = i == at;
                    let Some(target) = target else {
                        rail = rail.child(
                            row()
                                .h(px(node_height))
                                .px(px(space::TINY))
                                .items_center()
                                .justify_center()
                                .child(icon("lock", mark::SMALL, colors().soft)),
                        );
                        continue;
                    };
                    let tint = if done {
                        colors().green
                    } else if selected {
                        colors().ink
                    } else {
                        colors().soft
                    };
                    let content = row()
                        .items_center()
                        .gap(px(space::TINY))
                        .when(done, |v| {
                            v.child(icon("check", mark::SMALL, colors().green))
                        })
                        .when(selected && !done, |v| {
                            v.child(icon("play", mark::SMALL, colors().ink))
                        })
                        .child(number(format!("{:02}", i + 1), ty::LABEL, tint));
                    rail = rail.child(
                        tap(cx, step_title.to_owned(), target)
                            .flex_none()
                            .h(px(node_height))
                            .px(px(space::SM))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(colors().deep))
                            .border_1()
                            .border_color(rgb(if selected {
                                colors().accent
                            } else {
                                colors().strong_edge
                            }))
                            .hover(|v| v.border_color(rgb(colors().accent)))
                            .child(content),
                    );
                }
                surface(col(), Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .when(sidebar, |v| v.flex_1())
                    .min_w_0()
                    .px(px(look().space(if narrow { space::MD } else { space::LG })))
                    .py(px(look().space(space::SM)))
                    .gap(px(look().space(space::SM)))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::MD))
                            .child(context)
                            .when_some(visual, |v, visual| v.child(visual)),
                    )
                    .child(rail)
            } else {
                let lead = shared::LessonHeading {
                    path: &m.title,
                    lesson: &l.title,
                    at,
                    total: ls.len(),
                    chapter_number: ch + 1,
                    chapter: &h.title,
                    area,
                }
                .render(
                    Some(icon("book-open", mark::SMALL, colors().soft).into_any_element()),
                    action,
                    reward,
                );
                desk::active_lesson(cx, lead, visual, sidebar, narrow, at, steps)
            };
            active_panel.when_some(stage, |v, (i, ..)| v.child(self.warmup(i, l, cx)))
        } else {
            let mut rail = row()
                .relative()
                .justify_between()
                .px(px(space::SM))
                .h(px(if squeezed_hero {
                    layout::ACTION
                } else {
                    layout::TRACK
                }))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .rounded_full()
                        .h(px(layout::TRACK_LINE))
                        .bg(rgb(colors().deep))
                        .border_1()
                        .border_color(rgb(colors().edge)),
                );
            for (i, v) in ls.iter().enumerate().skip(first).take(5) {
                let selected = i == at;
                let done = self.p.done(m, v);
                let d = if squeezed_hero {
                    if selected {
                        layout::ACTION
                    } else {
                        layout::ACTION - space::XS
                    }
                } else if selected {
                    layout::ACTIVE_NODE
                } else {
                    layout::NODE
                };
                let (top, bot) = if selected || done {
                    (colors().reward_top, colors().reward_bottom)
                } else {
                    (colors().orb_top, colors().orb_bottom)
                };
                if !selected
                    && self
                        .lib
                        .prerequisite(&self.p, &m.uid(v), self.p.in_plan)
                        .is_some()
                {
                    rail = rail.child(
                        row()
                            .size(px(d))
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(colors().deep))
                            .child(icon("lock", mark::SMALL, colors().soft)),
                    );
                    continue;
                }
                let node = tap(cx, v.title.clone(), Act::Go(Page::Study(m.uid(v))))
                    .flex()
                    .size(px(d))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .bg(rgb(colors().deep))
                    .border_1()
                    .border_color(rgb(if selected || done {
                        colors().accent
                    } else {
                        colors().strong_edge
                    }))
                    .hover(|x| x.border_color(rgb(colors().accent)))
                    .when(selected, |d| {
                        d.shadow(vec![BoxShadow {
                            inset: false,
                            color: rgba(colors().glow_amber).into(),
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(effect::NODE_GLOW),
                            spread_radius: px(layout::INDICATOR),
                        }])
                    })
                    .child(
                        row()
                            .size(px(d - space::XS))
                            .rounded_full()
                            .justify_center()
                            .border_1()
                            .border_color(rgb(if selected || done {
                                colors().reward_top
                            } else {
                                colors().orb_top
                            }))
                            .bg(grad(top, bot))
                            .child(
                                title(
                                    (i + 1).to_string(),
                                    if selected {
                                        ty::CARD_TITLE
                                    } else {
                                        ty::SMALL_TITLE
                                    },
                                )
                                .text_color(rgb(
                                    if selected || done {
                                        colors().on_primary
                                    } else {
                                        colors().ink
                                    },
                                )),
                            ),
                    );
                rail = rail.child(node)
            }
            let reward = tag(
                "sparkles",
                if self.p.done(m, l) {
                    "Completed".to_owned()
                } else {
                    format!("+{} XP", l.exercise.xp)
                },
                colors().accent,
            )
            .flex_none();
            let metadata = if squeezed_hero {
                compact_metadata()
            } else {
                format!(
                    "{}   /   LESSON {} OF {}",
                    m.title.to_uppercase(),
                    at + 1,
                    ls.len()
                )
            };
            let context = col()
                .min_w_0()
                .flex_1()
                .gap(px(look().space(if squeezed_hero {
                    space::XS
                } else {
                    space::SM
                })))
                .child(cap(metadata).truncate())
                .child(title(
                    l.title.clone(),
                    if squeezed_hero {
                        if narrow { ty::CARD_TITLE } else { ty::SECTION }
                    } else if area < 640. {
                        ty::SECTION
                    } else {
                        page_size
                    },
                ))
                .when(!squeezed_hero, |v| {
                    v.child(txt(
                        format!("Chapter {}   ·   {}", ch + 1, h.title),
                        ty::BODY,
                        colors().soft,
                    ))
                })
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::SM))
                        .child(
                            button(
                                cx,
                                start_label,
                                "play",
                                Act::Go(Page::Study(key.clone())),
                                true,
                            )
                            .relative()
                            .child(self.landmarks.mark(wisp::Stop::Lesson))
                            .when(squeezed_hero, |v| v.h(px(layout::ACTION))),
                        )
                        .child(reward),
                );
            surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .when(sidebar, |v| v.flex_1())
                .min_w_0()
                .px(px(look().space(if narrow {
                    space::MD
                } else if squeezed_hero {
                    space::LG
                } else {
                    space::XXL
                })))
                .py(px(look().space(if squeezed_hero {
                    space::SM
                } else if narrow {
                    space::MD
                } else {
                    space::XL
                })))
                .gap(px(look().space(if squeezed_hero {
                    space::XS
                } else if narrow {
                    space::SM
                } else {
                    space::MD
                })))
                .child(
                    row()
                        .gap(px(space::MD))
                        .child(context)
                        .when_some(visual, |v, visual| v.child(visual)),
                )
                .when(look().dots, |v| v.child(rail))
                .when_some(stage, |v, (i, ..)| v.child(self.warmup(i, l, cx)))
        };
        let mut chapter_grid = col().gap(px(space::SM));
        for (r, group) in c.chapters.chunks(chapters).enumerate() {
            let mut line = div().flex().gap(px(space::SM));
            for (i, v) in group.iter().enumerate() {
                let total = v.lessons.len();
                let count = v.lessons.iter().filter(|l| self.p.done(m, l)).count();
                let current = v.id == h.id;
                let target = v
                    .lessons
                    .iter()
                    .find(|l| !self.p.done(m, l))
                    .unwrap_or(&v.lessons[0]);
                let chapter = r * chapters + i + 1;
                let done = count == total;
                let percent = if total == 0 { 0 } else { count * 100 / total };
                let state = match (current, done) {
                    (false, _)
                        if self
                            .lib
                            .prerequisite(&self.p, &m.uid(target), false)
                            .is_some() =>
                    {
                        "LOCKED"
                    }
                    (true, true) => "REVIEW",
                    (true, _) => "CURRENT",
                    (_, true) => "COMPLETE",
                    _ if count > 0 => "STARTED",
                    _ => "CHAPTER",
                };
                let tint = if done {
                    colors().green
                } else if current {
                    colors().accent
                } else {
                    colors().soft
                };
                let button = tap(
                    cx,
                    format!(
                        "Chapter {chapter}, {}, {state}, {count} of {total} lessons completed",
                        v.title
                    ),
                    Act::Go(Page::Study(m.uid(if current { l } else { target }))),
                );
                line = line.child(
                    surface(
                        button,
                        if current {
                            Level::Selected
                        } else if done {
                            Level::Tile
                        } else {
                            Level::Well
                        },
                    )
                    .flex()
                    .flex_col()
                    .justify_between()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XS))
                    .px(px(look().space(space::MD)))
                    .py(px(look().space(space::SM)))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .when(current, |v| {
                        v.border_color(rgb(mix(colors().selected_edge, colors().accent, 45)))
                    })
                    .hover(|v| v.border_color(rgb(colors().accent)).bg(finish(Level::Tile)))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(icon(
                                if done {
                                    "circle-check"
                                } else if current {
                                    "play"
                                } else {
                                    "book-open"
                                },
                                mark::SMALL,
                                tint,
                            ))
                            .child(
                                number(format!("{state}  {chapter:02}"), ty::LABEL, tint)
                                    .flex_1()
                                    .min_w_0()
                                    .truncate(),
                            )
                            .child(
                                row()
                                    .flex_none()
                                    .items_center()
                                    .gap(px(space::XS))
                                    .child(row().flex_none().w(px(52.)).justify_end().child(
                                        number(format!("{count}/{total}"), ty::META, colors().soft),
                                    ))
                                    .child(row().flex_none().w(px(40.)).justify_end().child(
                                        number(format!("{percent}%"), ty::META, colors().ink),
                                    )),
                            ),
                    )
                    .child(
                        title(
                            v.title.clone(),
                            if look().modern() {
                                ty::ANSWER
                            } else {
                                ty::SMALL_TITLE
                            },
                        )
                        .flex_1(),
                    )
                    .child(bar(count, total, current)),
                );
            }
            for _ in group.len()..chapters {
                line = line.child(
                    div()
                        .flex_1()
                        .px(px(look().space(space::MD)))
                        .py(px(look().space(space::SM))),
                )
            }
            chapter_grid = chapter_grid.child(line)
        }
        let mut bottom = col().gap(px(space::SM)).child(
            row()
                .justify_between()
                .child(title("Path overview", ty::SECTION))
                .when(look().modern() && width >= 620., |v| {
                    v.child(txt(
                        format!("{completed} / {} lessons", path.len()),
                        ty::META,
                        colors().soft,
                    ))
                })
                .child(link(
                    cx,
                    "Full curriculum",
                    Act::Go(Page::Map(m.id.clone())),
                )),
        );
        let mut section = "";
        for v in &m.courses {
            if section != v.section {
                section = &v.section;
                bottom = bottom.child(cap(section.to_uppercase()))
            }
            let lessons = v.lessons();
            let k = self.p.count(m, &lessons);
            bottom = bottom.child(
                tap(
                    cx,
                    v.title.clone(),
                    Act::Go(Page::Syllabus(m.id.clone(), v.id.clone())),
                )
                .bg(rgb(colors().panel))
                .border_1()
                .border_color(rgb(colors().edge))
                .rounded(px(look().corner(radius::CONTROL)))
                .px(px(look().space(space::MD)))
                .py(px(space::SM))
                .hover(|s| {
                    s.border_color(rgb(if look().modern() {
                        colors().selected_edge
                    } else {
                        colors().accent
                    }))
                })
                .child(
                    row()
                        .gap(px(look().space(if narrow { space::XS } else { space::MD })))
                        .child(jewel(k == lessons.len(), c.id == v.id, mark::MEDIUM as f32))
                        .child(icon(
                            if v.project { "hammer" } else { "book-open" },
                            mark::LARGE,
                            if v.project {
                                colors().accent
                            } else {
                                if look().modern() {
                                    colors().soft
                                } else {
                                    colors().lilac
                                }
                            },
                        ))
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .child(txt(course_label(m, v), ty::LABEL, colors().soft))
                                .child(title(v.title.clone(), ty::ROW_TITLE))
                                .when(narrow, |v| {
                                    v.child(div().pt(px(space::XS)).child(bar(
                                        k,
                                        lessons.len(),
                                        false,
                                    )))
                                }),
                        )
                        .child(
                            txt(
                                format!("{k} / {}", lessons.len()),
                                ty::CONTROL,
                                colors().soft,
                            )
                            .flex_none(),
                        )
                        .when(!narrow, |v| {
                            v.child(div().w(px(layout::COURSE_PROGRESS)).flex_none().child(bar(
                                k,
                                lessons.len(),
                                false,
                            )))
                        })
                        .child(icon("chevron-right", mark::SMALL, colors().soft)),
                ),
            )
        }
        let target = h.lessons.iter().filter(|v| self.p.done(m, v)).count();
        let small = col()
            .when(sidebar && !look().modern(), |v| {
                v.w(px(layout::SIDEBAR)).flex_none()
            })
            .gap(px(space::SM))
            .child(title("Next reward", ty::SECTION))
            .child(
                card()
                    .p(px(look().space(space::MD)))
                    .gap(px(space::SM))
                    .child(
                        row()
                            .gap(px(space::SM))
                            .child(insignia::badge(
                                "package-open",
                                0,
                                insignia::Finish::Emblem,
                                mark::CHEST,
                            ))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(title("Chapter chest", ty::ROW_TITLE))
                                    .child(txt(
                                        format!("Finish {}", h.title),
                                        ty::CONTROL,
                                        colors().soft,
                                    )),
                            ),
                    )
                    .child(bar(target, h.lessons.len(), true))
                    .child(link(cx, "View achievements", Act::Go(Page::Awards))),
            );
        let heading = if let Some((i, total, stage_title)) = stage {
            col()
                .gap(px(space::TINY))
                .child(cap(format!(
                    "STUDY PLAN     /     STAGE {} OF {total}",
                    i + 1
                )))
                .child(title(
                    stage_title.to_owned(),
                    if look().modern() {
                        ty::SECTION
                    } else {
                        page_size
                    },
                ))
        } else {
            title(
                "Dashboard",
                if compact_hero {
                    ty::CARD_TITLE
                } else {
                    page_size
                },
            )
        };
        let count = txt(
            format!("{n} / {} lessons", ls.len()),
            ty::CONTROL,
            colors().soft,
        )
        .flex_none();
        let syllabus = link(
            cx,
            "View syllabus",
            Act::Go(Page::Syllabus(m.id.clone(), c.id.clone())),
        )
        .flex_none();
        let course = title(
            c.title.clone(),
            if look().modern() {
                ty::CARD_TITLE
            } else {
                ty::SECTION
            },
        );
        let course_heading = if width < 760. {
            col()
                .gap(px(space::XS))
                .child(course)
                .child(row().justify_between().child(count).child(syllabus))
        } else {
            row()
                .gap(px(space::SM))
                .child(
                    row()
                        .flex_1()
                        .min_w_0()
                        .gap(px(space::SM))
                        .child(course.min_w_0())
                        .child(count),
                )
                .child(syllabus)
        };
        let compact_heading = compact_hero;
        let actions = |compact: bool| {
            row()
                .gap(px(look().space(if compact {
                    space::MD
                } else {
                    space::LG
                })))
                .when(narrow && !compact, |v| v.justify_between())
                .child(if compact {
                    styled_button(
                        tap(cx, "Study plan", Act::Go(Page::Plan)),
                        "Study plan",
                        "route",
                        false,
                    )
                    .h(px(layout::ACTION - space::TINY))
                    .px(px(space::SM))
                } else {
                    button(cx, "Study plan", "route", Act::Go(Page::Plan), false)
                })
                .child(link(cx, "Switch path", Act::Go(Page::Paths)))
        };
        let masthead = if let Some((i, total, stage_title)) = stage.filter(|_| compact_heading) {
            col()
                .gap(px(space::XS))
                .child(
                    row()
                        .gap(px(space::SM))
                        .child(
                            cap(format!("PLAN / STAGE {} / {total}", i + 1))
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .child(actions(true).flex_none()),
                )
                .child(
                    title(stage_title.to_owned(), ty::ROW_TITLE)
                        .min_w_0()
                        .truncate(),
                )
        } else {
            let stacked = narrow && !(compact_heading && width >= 440.);
            heading_actions(heading, actions(compact_heading), stacked)
        };
        let mut page = col()
            .gap(px(look().space(if compact_hero {
                space::XS
            } else if narrow {
                space::SM
            } else {
                space::LG
            })))
            .child(masthead)
            .child(if sidebar {
                div()
                    .flex()
                    .when(stage.is_some_and(|(i, ..)| self.bridge == Some(i)), |v| {
                        v.items_start()
                    })
                    .gap(px(look().space(space::MD)))
                    .child(active)
                    .child(self.streak(cx, false).w(px(layout::SIDEBAR)).flex_none())
            } else {
                active
            });
        let chapters_view = col()
            .gap(px(space::MD))
            .child(course_heading)
            .child(chapter_grid);
        if look().modern() && look().overview {
            let index = self.overview_tab.min(if look().rewards { 2 } else { 1 });
            let compact = width < 620.;
            let tabs = row()
                .gap(px(if compact { space::TINY } else { space::SM }))
                .children(
                    [
                        ("Chapters", "layers"),
                        ("Path overview", "route"),
                        ("Rewards", "award"),
                    ]
                    .into_iter()
                    .take(if look().rewards { 3 } else { 2 })
                    .enumerate()
                    .map(|(i, (name, symbol))| {
                        surfaces::tab(
                            cx,
                            name,
                            if width < 490. { "" } else { symbol },
                            index == i,
                            Act::Overview(i),
                            compact,
                        )
                    }),
                );
            let inner =
                match index {
                    1 => bottom,
                    2 => col()
                        .gap(px(space::MD))
                        .child(self.journey_panel(
                            &achievements::Journey::from_profile(&self.p, today()),
                            cx,
                        ))
                        .child(small),
                    _ => chapters_view,
                };
            let panel = surfaces::panel(
                "overview",
                tabs,
                index,
                inner.p(px(look().space(if compact {
                    space::SM
                } else {
                    space::LG
                }))),
                colors().panel,
                self.p.reduce_motion || cx.reduce_motion(),
            );
            page = page.child(panel);
            if !sidebar && look().rewards {
                page = page.child(self.streak(cx, width >= 700.));
            }
            return page;
        }
        page = page.child(chapters_view);
        if sidebar {
            if look().overview {
                page = page.child(rule()).child(
                    div()
                        .flex()
                        .gap(px(look().space(space::XL)))
                        .child(bottom.flex_1().min_w_0())
                        .child(small),
                );
            }
        } else {
            if look().rewards {
                let rewards = if look().overview && !narrow {
                    div()
                        .flex()
                        .gap(px(space::MD))
                        .child(self.streak(cx, false).flex_1().min_w_0())
                        .child(small.flex_1().min_w_0())
                } else {
                    col()
                        .gap(px(space::MD))
                        .child(self.streak(cx, width >= 700.))
                        .when(look().overview, |v| v.child(small))
                };
                page = page.child(rewards);
            }
            if look().overview {
                page = page.child(rule()).child(bottom);
            }
        }
        page
    }
    fn streak(&self, cx: &Cx, two_column: bool) -> Div {
        let d = today();
        let streak = self.p.streak(d);
        let goal = learning::week(&self.p, d, self.p.goal());
        let start = d - Days::new(d.weekday().num_days_from_monday() as u64);
        let mut week = row().justify_between();
        for (i, day) in ["M", "T", "W", "T", "F", "S", "S"].into_iter().enumerate() {
            let date = start + Days::new(i as u64);
            let today = date == d;
            let done = date <= d
                && (self.p.days.contains(&date)
                    || self.p.history.iter().any(|(_, when, _)| *when == date));
            week = week.child(
                col()
                    .items_center()
                    .gap(px(space::XS))
                    .child(
                        txt(
                            day,
                            ty::LABEL,
                            if today {
                                colors().accent
                            } else {
                                colors().soft
                            },
                        )
                        .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        row()
                            .size(px(layout::CALENDAR_DAY))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(if today || done {
                                colors().accent
                            } else {
                                colors().edge
                            }))
                            .bg(rgb(if done {
                                colors().studied
                            } else {
                                colors().deep
                            }))
                            .items_center()
                            .justify_center()
                            .when(done, |v| {
                                v.child(
                                    row()
                                        .size(px(layout::CALENDAR_DAY - space::XS))
                                        .rounded_full()
                                        .bg(rgb(colors().accent))
                                        .items_center()
                                        .justify_center()
                                        .child(icon("check", mark::SMALL, colors().on_primary)),
                                )
                            })
                            .when(!done && today, |v| {
                                v.child(
                                    div()
                                        .size(px(layout::TODAY_DOT))
                                        .rounded_full()
                                        .bg(rgb(colors().ink)),
                                )
                            }),
                    ),
            )
        }
        let header = row()
            .gap(px(space::SM))
            .child(
                row()
                    .size(px(layout::STREAK))
                    .shadow(material::contact())
                    .bg(grad(colors().ember_top, colors().ember_bottom))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(colors().ember_edge))
                    .justify_center()
                    .child(insignia::badge(
                        "flame",
                        0,
                        insignia::Finish::Emblem,
                        mark::FLAME as f32,
                    )),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(space::XS))
                            .flex_wrap()
                            .child(number(streak.to_string(), ty::COUNTER, colors().ink))
                            .child(title("day streak", ty::SMALL_TITLE)),
                    )
                    .child(txt(
                        if self.p.days.contains(&d) {
                            "Today’s practice is complete"
                        } else if streak > 0 {
                            "Keep your streak alive"
                        } else {
                            "Finish a lesson to start"
                        },
                        ty::META,
                        colors().soft,
                    )),
            );
        let weekly = surface(
            col()
                .gap(px(space::SM))
                .child(
                    row()
                        .justify_between()
                        .gap(px(space::SM))
                        .child(
                            txt(
                                format!("{} of {} study days", goal.days, goal.target),
                                ty::CONTROL,
                                colors().ink,
                            )
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex_1()
                            .min_w_0(),
                        )
                        .child(link(cx, "Set goal", Act::Go(Page::Profile)).flex_none()),
                )
                .child(bar(goal.days, goal.target, true))
                .child(week),
            Level::Well,
        )
        .p(px(look().space(space::SM)))
        .rounded(px(look().corner(radius::CONTROL)));
        let activity = col()
            .gap(px(space::SM))
            .child(daily_stars(self.p.daily_stars(d)))
            .when(look().modern(), |v| {
                v.child(
                    row()
                        .justify_between()
                        .child(txt("Lessons passed", ty::CONTROL, colors().soft))
                        .child(
                            txt(self.p.completed.len().to_string(), ty::BODY, colors().ink)
                                .font_family(look().mono()),
                        ),
                )
            });
        let footer = row()
            .justify_between()
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XS))
                    .child(insignia::league(&self.p, mark::LARGE))
                    .child(title(self.p.league(), ty::SMALL_TITLE).flex_1().min_w_0()),
            )
            .child(link(cx, "Medals", Act::Go(Page::Awards)).flex_none());
        let compact = viewport().inner() < 620.;
        if two_column {
            card()
                .px(px(look().space(space::LG)))
                .py(px(look().space(space::MD)))
                .bg(finish(Level::Panel))
                .child(
                    row()
                        .items_start()
                        .gap(px(look().space(space::XL)))
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(space::MD))
                                .child(header)
                                .child(weekly),
                        )
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(space::MD))
                                .child(activity)
                                .child(rule())
                                .child(footer),
                        ),
                )
        } else {
            card()
                .px(px(look().space(if compact {
                    space::MD
                } else {
                    space::LG
                })))
                .py(px(look().space(if compact {
                    space::SM
                } else {
                    space::MD
                })))
                .gap(px(if compact { space::SM } else { space::MD }))
                .bg(finish(Level::Panel))
                .child(header)
                .child(weekly)
                .child(activity)
                .child(rule())
                .child(footer)
        }
    }
}

impl Hall {
    pub(super) fn plan_queue(&self) -> Vec<String> {
        study::route(&self.lib).map(|(m, l)| m.uid(l)).collect()
    }

    pub(super) fn study_plan(&self, cx: &Cx) -> Div {
        let narrow = viewport().inner() < 620.;
        if study::route(&self.lib).next().is_none() {
            return self.empty_library("Study plan", cx);
        }
        let heading = title(
            "Your study plan",
            if narrow { ty::SECTION } else { ty::PAGE },
        );
        let portfolio = link(cx, "My portfolio", Act::Go(Page::Profile));
        let guide = button(
            cx,
            if self.show_guide {
                "Close guide"
            } else {
                "Study tips"
            },
            "book-open",
            Act::ToggleGuide,
            false,
        );
        let tip = txt(
            "Read a worked example, try a new case, then explain one mistake.",
            ty::CONTROL,
            colors().soft,
        );
        let (heading, actions) = if narrow {
            (
                heading,
                col()
                    .gap(px(space::XS))
                    .child(row().justify_between().child(guide).child(portfolio))
                    .child(tip),
            )
        } else {
            (
                heading_actions(heading, row().child(portfolio), false),
                row()
                    .gap(px(space::SM))
                    .child(guide)
                    .child(tip.flex_1().min_w_0()),
            )
        };
        let introduction = "These stages follow your installed paths. Finish each lesson to unlock the next. You can also study a path on its own.";
        let mut page = col()
            .gap(px(look().space(if narrow { space::SM } else { space::MD })))
            .child(heading)
            .child(txt(introduction, ty::BODY, colors().ink).max_w(px(780.)))
            .child(actions);
        if self.show_guide {
            for (i, &(heading, body)) in STUDY_TIPS.iter().enumerate() {
                let open = self.guide_sections.contains(&i);
                page = page.child(
                    card()
                        .gap(px(space::SM))
                        .child(
                            tap(cx, heading, Act::GuideSection(i))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(space::SM))
                                .p(px(look().space(space::MD)))
                                .hover(|v| v.bg(rgb(colors().hover)))
                                .child(title(heading, ty::SECTION).flex_1().min_w_0())
                                .child(icon(
                                    if open { "chevron-up" } else { "chevron-down" },
                                    mark::MEDIUM,
                                    colors().soft,
                                )),
                        )
                        .when(open, |v| {
                            v.child(
                                lesson::rich(body, self.p.large)
                                    .px(px(look().space(space::MD)))
                                    .pb(px(look().space(space::MD))),
                            )
                        }),
                );
            }
            page = page.child(row().child(link(cx, "Back to my stages", Act::ToggleGuide)));
        }
        let mut recommended = true;
        let stages = study::installed_stages(&self.lib).collect::<Vec<_>>();
        for (i, stage) in stages.iter().enumerate() {
            let ls = stage.lessons(&self.lib);
            let Some(&first) = ls.first() else { continue };
            let done = ls.iter().filter(|(m, l)| self.p.done(m, l)).count();
            let finished = done == ls.len();
            let active = recommended && !finished;
            recommended &= finished;
            let (m, l) = ls
                .iter()
                .copied()
                .find(|(m, l)| !self.p.done(m, l))
                .unwrap_or(first);
            let locked = !active && !finished;
            let label = if locked {
                "Locked"
            } else if finished {
                "Review"
            } else if done > 0 {
                "Continue"
            } else {
                "Start"
            };
            let stage_label = if narrow {
                format!("STAGE {:02}  /  {} OF {} LESSONS", i + 1, done, ls.len())
            } else {
                format!(
                    "STAGE {:02}    /    {} OF {} LESSONS",
                    i + 1,
                    done,
                    ls.len()
                )
            };
            let action = button(
                cx,
                label,
                if locked {
                    "lock"
                } else if finished {
                    "circle-check"
                } else {
                    "play"
                },
                Act::Go(Page::Study(m.uid(l))),
                active,
            );
            let action = if narrow {
                action.h(px(layout::ACTION - space::TINY)).px(px(space::SM))
            } else {
                action
            };
            let (name, checkpoint) = if !stage.fully_installed(&self.lib)
                && let Some((_, course, _, _)) = self.lib.lookup(&m.uid(l))
            {
                (course.title.clone(), course.description.clone())
            } else {
                (stage.title.to_owned(), stage.checkpoint.to_owned())
            };
            let name = title(name, if narrow { ty::CARD_TITLE } else { ty::SECTION }).min_w_0();
            let checkpoint = txt(
                checkpoint,
                if narrow { ty::CONTROL } else { ty::BODY },
                if narrow { colors().soft } else { colors().ink },
            );
            let description = if narrow {
                col()
                    .gap(px(space::XS))
                    .child(cap(stage_label))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::SM))
                            .child(name.flex_1().min_w_0())
                            .child(action.flex_none()),
                    )
                    .child(bar(done, ls.len(), active))
                    .child(checkpoint)
            } else {
                row()
                    .gap(px(look().space(space::MD)))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::XS))
                            .child(cap(stage_label))
                            .child(name)
                            .child(checkpoint),
                    )
                    .child(action)
            };
            let stage_panel = card()
                .p(px(look().space(if narrow { space::SM } else { space::LG })))
                .gap(px(if narrow { space::XS } else { space::SM }))
                .when(active, |v| {
                    v.bg(grad(colors().lift, colors().panel_end))
                        .border_color(rgb(colors().accent))
                })
                .child(description)
                .when(!narrow, |v| v.child(bar(done, ls.len(), active)))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(icon("book-open", mark::SMALL, colors().soft))
                        .child(
                            txt(
                                format!("{}   ·   {}", m.title, l.title),
                                ty::CONTROL,
                                colors().soft,
                            )
                            .flex_1()
                            .min_w_0(),
                        ),
                )
                .child(self.warmup(i, l, cx));
            page = page.child(if look().modern() {
                let line = div().w(px(layout::RULE)).bg(rgb(if finished {
                    colors().green
                } else {
                    colors().strong_edge
                }));
                div()
                    .flex()
                    .gap(px(space::SM))
                    .child(
                        col()
                            .items_center()
                            .child(div().h(px(space::LG)))
                            .child(jewel(finished, active, mark::MEDAL as f32))
                            .when(i + 1 < stages.len(), |v| {
                                v.child(line.flex_1().mb(px(-look().space(space::MD) - space::LG)))
                            }),
                    )
                    .child(stage_panel.flex_1().min_w_0())
            } else {
                stage_panel
            });
        }
        page
    }
}

// These are client controls. All warm-up text comes from the learner’s installed lesson.
const STUDY_TIPS: &[(&str, &str)] = &[
    (
        "Build a plan",
        "Install a subject in **Marketplace**. Related courses appear together here. Removing a path keeps your work, and reinstalling brings it back.",
    ),
    (
        "Start your first session",
        "Open a **Warm-up**. Predict what the example will do, then compare it with the task. Choose **Start** to try the lesson.",
    ),
    (
        "Check an attempt",
        "Use **Run** for a draft and **Submit** to record an attempt. If the result surprises you, try one smaller input and see where your prediction changed.",
    ),
    (
        "Remember your reasoning",
        "In **My notes**, explain one choice in your own words. Save a question to revisit while the example is still fresh.",
    ),
    (
        "Set a review routine",
        "Open **Practice** to review saved work or revisit mistakes. Try answering from memory before you look at your earlier solution.",
    ),
    (
        "Study one subject",
        "Open **Learning paths** and pick a subject to study it on its own. You keep credit for finished lessons when you return to the plan.",
    ),
];

impl Hall {
    fn warmup(&self, i: usize, lesson: &Lesson, cx: &Cx) -> Div {
        let open = self.bridge == Some(i);
        col()
            .gap(px(space::SM))
            .child(rule())
            .child(
                tap(cx, format!("Warm-up for stage {}", i + 1), Act::Bridge(i))
                    .flex()
                    .items_center()
                    .gap(px(space::XS))
                    .hover(|v| v.bg(rgb(colors().hover)))
                    .child(icon(
                        "lightbulb",
                        mark::MEDIUM,
                        if look().modern() {
                            colors().soft
                        } else {
                            colors().lilac
                        },
                    ))
                    .child(
                        txt(
                            "Warm-up   ·   Work through an example",
                            ty::BODY,
                            if look().modern() {
                                colors().soft
                            } else {
                                colors().lilac
                            },
                        )
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(icon(
                        if open { "chevron-up" } else { "chevron-down" },
                        mark::MEDIUM,
                        colors().soft,
                    )),
            )
            .when(open, |v| {
                v.child(lesson::rich(&lesson.example, self.p.large))
                    .child(cap("TRY IT   /   UNGRADED"))
                    .child(lesson::rich(&lesson.exercise.task, self.p.large))
                    .child(row().child(chip(
                        cx,
                        if self.answer_visible {
                            "Hide hint"
                        } else {
                            "Show a hint"
                        },
                        self.answer_visible,
                        Act::BridgeAnswer,
                    )))
                    .when(self.answer_visible, |v| {
                        v.child(
                            lesson::rich(&lesson.exercise.hint, self.p.large)
                                .text_color(rgb(colors().green)),
                        )
                    })
            })
    }
}
