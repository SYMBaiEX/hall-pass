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
            return self.market(cx);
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
                study::PLAN.iter().enumerate().find(|(_, stage)| {
                    stage
                        .lessons(&self.lib)
                        .iter()
                        .any(|(m, l)| m.uid(l) == key)
                })
            })
            .flatten();
        let ls = c.lessons();
        let n = self.p.count(m, &ls);
        let path = m.path();
        let completed = self.p.count(m, &path);
        let at = ls.iter().position(|p| p.id == l.id).unwrap();
        let first = at.saturating_sub(2).min(ls.len().saturating_sub(5));
        let ch = c.chapters.iter().position(|v| v.id == h.id).unwrap();
        let start_label = if completed == path.len() {
            "Review path"
        } else if n == 0 && self.p.active.is_empty() {
            "Start learning"
        } else {
            "Continue learning"
        };
        let area = if sidebar {
            width - layout::SIDEBAR - space::MD
        } else {
            width
        };
        let dial = || {
            orbit::dial(
                (area * 0.39).max(170.),
                ls.iter().map(|l| self.p.done(m, l)).collect(),
                at,
                self.p.reduce_motion || cx.reduce_motion(),
            )
        };
        let active = if look().modern() {
            let action = button(
                cx,
                start_label,
                "arrow-right",
                Act::Go(Page::Study(key.clone())),
                true,
            )
            .h(px(layout::ACTIVE_NODE))
            .px(px(space::XL));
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
            let lead = col()
                .min_w_0()
                .flex_1()
                .gap(px(look().space(space::SM)))
                .child(
                    row()
                        .gap(px(space::XS))
                        .flex_wrap()
                        .when(area >= 640., |v| {
                            v.child(icon("book-open", mark::SMALL, colors().soft))
                        })
                        .child(cap(format!(
                            "{}   /   LESSON {:02} OF {:02}",
                            m.title.to_uppercase(),
                            at + 1,
                            ls.len()
                        ))),
                )
                .child(
                    title(
                        l.title.clone(),
                        if area < 680. {
                            ty::SECTION
                        } else if area < 840. {
                            ty::PAGE
                        } else {
                            ty::HERO
                        },
                    )
                    .when(area >= 840. && l.title.chars().count() <= 33, |v| {
                        v.max_w(px(ty::HERO as f32 * 10.))
                    })
                    .line_height(relative(1.10)),
                )
                .child(txt(
                    format!("Chapter {}   ·   {}", ch + 1, h.title),
                    ty::BODY,
                    colors().soft,
                ))
                .child(
                    row()
                        .pt(px(space::XS))
                        .gap(px(space::MD))
                        .flex_wrap()
                        .child(action)
                        .child(reward),
                );
            let mut rail = row().gap(px(space::XS));
            if look().dots {
                for (i, step) in ls.iter().enumerate().skip(first).take(5) {
                    let selected = i == at;
                    let done = self.p.done(m, step);
                    let color = if done {
                        colors().green
                    } else if selected {
                        colors().ink
                    } else {
                        colors().soft
                    };
                    let label = format!(
                        "Lesson {} · {}{}",
                        i + 1,
                        step.title,
                        if done {
                            " · Complete"
                        } else if selected {
                            " · Current"
                        } else {
                            ""
                        }
                    );
                    if i > first {
                        rail = rail.child(div().flex_1().h(px(layout::RULE)).bg(rgb(
                            if self.p.done(m, ls[i - 1]) {
                                colors().green
                            } else {
                                colors().strong_edge
                            },
                        )));
                    }
                    rail = rail.child(
                        tap(cx, label.clone(), Act::Go(Page::Study(m.uid(step))))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(space::XXS))
                            .h(px(layout::ACTION))
                            .min_w(px(layout::ACTION))
                            .px(px(space::XS))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .when(pills(), |v| v.rounded_full())
                            .border_1()
                            .border_color(rgb(if selected {
                                colors().selected_edge
                            } else {
                                colors().edge
                            }))
                            .bg(finish(if selected {
                                Level::Selected
                            } else {
                                Level::Well
                            }))
                            .when(selected, |v| {
                                v.shadow(material::contact())
                                    .border_color(rgb(colors().ink))
                            })
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(label.clone()).build(w, cx)
                            })
                            .when(done || selected, |v| {
                                v.child(icon(
                                    if done { "check" } else { "play" },
                                    mark::SMALL,
                                    color,
                                ))
                            })
                            .child(
                                txt(format!("{:02}", i + 1), ty::META, color)
                                    .font_family(look().mono()),
                            ),
                    );
                }
            }
            surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .when(sidebar, |v| v.flex_1())
                .min_w_0()
                .when(pills(), |v| v.rounded(px(radius::FEATURE)))
                .px(px(look().space(if narrow {
                    space::MD
                } else {
                    space::XXL
                })))
                .py(px(look().space(space::LG)))
                .gap(px(look().space(space::SM)))
                .child(row().gap(px(space::SM)).child(lead).child(dial()))
                .when(look().dots, |v| v.child(rail))
                .when_some(stage, |v, (i, _)| {
                    v.child(self.warmup(i, &bridges()[i], cx))
                })
        } else {
            let mut rail = row()
                .relative()
                .justify_between()
                .px(px(space::SM))
                .h(px(layout::TRACK))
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
                let d = if selected {
                    layout::ACTIVE_NODE
                } else {
                    layout::NODE
                };
                let (top, bot) = if selected || done {
                    (colors().reward_top, colors().reward_bottom)
                } else {
                    (colors().orb_top, colors().orb_bottom)
                };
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
            let context = col()
                .min_w_0()
                .flex_1()
                .gap(px(look().space(space::SM)))
                .child(cap(format!(
                    "{}   /   LESSON {} OF {}",
                    m.title.to_uppercase(),
                    at + 1,
                    ls.len()
                )))
                .child(title(
                    l.title.clone(),
                    if area < 640. { ty::SECTION } else { page_size },
                ))
                .child(txt(
                    format!("Chapter {}   ·   {}", ch + 1, h.title),
                    ty::BODY,
                    colors().soft,
                ))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::SM))
                        .child(button(
                            cx,
                            start_label,
                            "play",
                            Act::Go(Page::Study(key.clone())),
                            true,
                        ))
                        .child(reward),
                );
            surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .when(sidebar, |v| v.flex_1())
                .min_w_0()
                .px(px(look().space(if narrow {
                    space::MD
                } else {
                    space::XXL
                })))
                .py(px(look().space(if narrow { space::MD } else { space::XL })))
                .gap(px(look().space(if narrow { space::SM } else { space::MD })))
                .child(row().gap(px(space::MD)).child(context).child(dial()))
                .when(look().dots, |v| v.child(rail))
                .when_some(stage, |v, (i, _)| {
                    v.child(self.warmup(i, &bridges()[i], cx))
                })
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
                let state = match (current, done) {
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
                                    .min_w_0(),
                            )
                            .child(number(
                                format!("{count} / {total}"),
                                ty::META,
                                colors().soft,
                            )),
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
        let heading = if let Some((i, stage)) = stage {
            col()
                .gap(px(space::TINY))
                .child(cap(format!(
                    "CS & AI     /     STAGE {} OF {}",
                    i + 1,
                    study::PLAN.len()
                )))
                .child(title(
                    stage.title,
                    if look().modern() {
                        ty::SECTION
                    } else {
                        page_size
                    },
                ))
        } else {
            title("Dashboard", page_size)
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
        let mut page = col()
            .gap(px(look().space(if narrow { space::SM } else { space::LG })))
            .child(heading_actions(
                heading,
                row()
                    .gap(px(look().space(space::LG)))
                    .when(narrow, |v| v.justify_between())
                    .child(button(
                        cx,
                        if stage.is_some() {
                            "Study plan"
                        } else {
                            "CS & AI study plan"
                        },
                        "route",
                        Act::Go(Page::Plan),
                        false,
                    ))
                    .child(link(cx, "Switch path", Act::Go(Page::Paths))),
                narrow,
            ))
            .child(if sidebar {
                div()
                    .flex()
                    .when(stage.is_some_and(|(i, _)| self.bridge == Some(i)), |v| {
                        v.items_start()
                    })
                    .gap(px(look().space(space::MD)))
                    .child(active)
                    .child(self.streak(cx).w(px(layout::SIDEBAR)).flex_none())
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
            let inner = match index {
                1 => bottom,
                2 => small,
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
                page = page.child(self.streak(cx));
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
                        .child(self.streak(cx).flex_1().min_w_0())
                        .child(small.flex_1().min_w_0())
                } else {
                    col()
                        .gap(px(space::MD))
                        .child(self.streak(cx))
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
    fn streak(&self, cx: &Cx) -> Div {
        let d = today();
        let streak = self.p.streak(d);
        let start = d - Days::new(d.weekday().num_days_from_monday() as u64);
        let mut week = row().justify_between();
        for (i, day) in ["M", "T", "W", "T", "F", "S", "S"].into_iter().enumerate() {
            let date = start + Days::new(i as u64);
            let done = self.p.days.contains(&date);
            week = week.child(
                col()
                    .items_center()
                    .gap(px(space::XS))
                    .child(
                        txt(
                            day,
                            ty::LABEL,
                            if date == d {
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
                            .border_color(rgb(if date == d || done {
                                colors().accent
                            } else {
                                colors().edge
                            }))
                            .bg(rgb(if done {
                                colors().studied
                            } else {
                                colors().deep
                            }))
                            .justify_center()
                            .when(done, |v| {
                                v.child(icon("check", mark::SMALL, colors().accent))
                            })
                            .when(!done && date == d, |v| {
                                v.child(
                                    div()
                                        .size(px(layout::TODAY_DOT))
                                        .rounded_full()
                                        .bg(rgb(colors().accent)),
                                )
                            }),
                    ),
            )
        }
        card()
            .px(px(look().space(space::LG)))
            .py(px(look().space(space::MD)))
            .justify_between()
            .gap(px(space::SM))
            .bg(finish(Level::Panel))
            .child(
                row()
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
                    ),
            )
            .when(look().modern(), |v| {
                v.child(rule()).child(
                    row()
                        .justify_between()
                        .child(txt("This week", ty::META, colors().soft))
                        .child(
                            txt(
                                format!(
                                    "{} / 7 days",
                                    (0..7)
                                        .filter(|i| self.p.days.contains(&(start + Days::new(*i))))
                                        .count()
                                ),
                                ty::META,
                                colors().ink,
                            )
                            .font_family(look().mono()),
                        ),
                )
            })
            .child(
                surface(week, Level::Well)
                    .p(px(space::XS))
                    .rounded(px(look().corner(radius::CONTROL))),
            )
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
            })
            .child(rule())
            .child(
                row()
                    .justify_between()
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::XS))
                            .child(insignia::league(&self.p, mark::LARGE))
                            .child(title(self.p.league(), ty::SMALL_TITLE).flex_1().min_w_0()),
                    )
                    .child(link(cx, "Medals", Act::Go(Page::Awards)).flex_none()),
            )
    }
}

impl Hall {
    pub(super) fn plan_queue(&self) -> Vec<String> {
        study::PLAN
            .iter()
            .flat_map(|s| s.lessons(&self.lib))
            .map(|(m, l)| m.uid(l))
            .collect()
    }

    pub(super) fn study_plan(&self, cx: &Cx) -> Div {
        let narrow = viewport().inner() < 620.;
        let heading = title(
            "From first principles to applied AI",
            if narrow { ty::SECTION } else { ty::PAGE },
        );
        let portfolio = link(cx, "My portfolio", Act::Go(Page::Profile));
        let guide = button(
            cx,
            if self.show_guide {
                "Close guide"
            } else {
                "First hour & study tips"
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
        let introduction = "Start at the first unfamiliar skill. Each stage uses your existing credit. Follow Next across courses, or return here to choose a stage. Everything works on this laptop.";
        let mut page = col()
            .gap(px(look().space(if narrow { space::SM } else { space::MD })))
            .child(heading)
            .child(txt(introduction, ty::BODY, colors().ink).max_w(px(780.)))
            .child(actions);
        if self.show_guide {
            // Keep the in-app quick start and the distributed study guide in sync.
            for (i, part) in include_str!("../../curriculum/STUDY.md")
                .split("\n## ")
                .skip(1)
                .enumerate()
            {
                let Some((heading, body)) = part.split_once('\n') else {
                    continue;
                };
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
        for (i, stage) in study::PLAN.iter().enumerate() {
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
            let label = if finished {
                "Review"
            } else if done > 0 {
                "Continue"
            } else {
                "Start"
            };
            let stage_label = format!(
                "STAGE {:02}    /    {} OF {} LESSONS",
                i + 1,
                done,
                ls.len()
            );
            let action = button(
                cx,
                label,
                if finished { "circle-check" } else { "play" },
                Act::Go(Page::Study(m.uid(l))),
                active,
            );
            let name = title(stage.title, ty::SECTION);
            let checkpoint = txt(stage.checkpoint, ty::BODY, colors().ink);
            let description = if narrow {
                col()
                    .gap(px(space::XS))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(cap(stage_label).flex_1().min_w_0())
                            .child(action),
                    )
                    .child(name)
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
                .p(px(look().space(if narrow { space::MD } else { space::LG })))
                .gap(px(space::SM))
                .when(active, |v| {
                    v.bg(grad(colors().lift, colors().panel_end))
                        .border_color(rgb(colors().accent))
                })
                .child(description)
                .child(bar(done, ls.len(), active))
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
                .child(self.warmup(i, &bridges()[i], cx));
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
                            .when(i + 1 < study::PLAN.len(), |v| {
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

#[derive(serde::Deserialize)]
struct Bridge {
    title: String,
    explanation: String,
    try_it: String,
    answer: String,
}
static BRIDGES: std::sync::OnceLock<[Bridge; study::PLAN.len()]> = std::sync::OnceLock::new();
fn bridges() -> &'static [Bridge] {
    BRIDGES
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../curriculum/bridges.json"))
                .expect("bundled warm-ups")
        })
        .as_slice()
}
impl Hall {
    fn warmup(&self, i: usize, b: &Bridge, cx: &Cx) -> Div {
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
                            format!("Warm-up   ·   {}", b.title),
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
                v.child(lesson::rich(&b.explanation, self.p.large))
                    .child(cap("TRY IT   /   UNGRADED"))
                    .child(lesson::rich(&b.try_it, self.p.large))
                    .child(row().child(chip(
                        cx,
                        if self.answer_visible {
                            "Hide answer"
                        } else {
                            "Check your reasoning"
                        },
                        self.answer_visible,
                        Act::BridgeAnswer,
                    )))
                    .when(self.answer_visible, |v| {
                        v.child(
                            lesson::rich(&b.answer, self.p.large).text_color(rgb(colors().green)),
                        )
                    })
            })
    }
}
