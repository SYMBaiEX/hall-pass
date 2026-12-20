//! Desktop and web use the same sidebar and active lesson controls.
use super::*;
use material::Level;
#[cfg(not(target_os = "macos"))]
use material::{fill as finish, surface};
pub const OPEN: f32 = 208.;

// A new sidebar destination must resolve to an action on both hosts. Its
// position also selects the icon and the keyboard traversal order.
pub(super) const SECTIONS: [(Page, &str); 9] = {
    #[cfg(target_family = "wasm")]
    use Page::{Achievements, Dashboard, Marketplace};
    #[cfg(not(target_family = "wasm"))]
    use Page::{Awards as Achievements, Home as Dashboard, Shop as Marketplace};
    use Page::{Certificates, Courses, Guide, Paths, Plan, Practice};
    [
        (Dashboard, "Dashboard"),
        (Plan, "Study plan"),
        (Paths, "Paths"),
        (Courses, "Courses"),
        (Guide, "Guide"),
        (Marketplace, "Marketplace"),
        (Achievements, "Achievements"),
        (Certificates, "Certificates"),
        (Practice, "Practice"),
    ]
};
// Keep the historical names for saved routes and links from earlier clients.
pub fn section_label(route: &'static str) -> &'static str {
    match route {
        "Dashboard" => "Home",
        "Marketplace" => "Explore",
        "Paths" => "My paths",
        "Courses" => "My courses",
        _ => route,
    }
}

// The desktop list sits between the title bar and study bar. Keep all
// keyboard destinations visible, including Practice at minimum height.
fn navigation_rows() -> (bool, f32) {
    let view = viewport();
    let mut available = view.height - view.header();
    let desktop = !cfg!(any(target_family = "wasm", target_os = "ios"));
    if desktop {
        available -= layout::STUDY_BAR;
    }
    let rows = SECTIONS.len() as f32;
    let native_mac = cfg!(target_os = "macos");
    let row_height = if native_mac { 37. } else { 41. };
    let heading_height = if native_mac { 22. } else { 34. };
    let gap = if native_mac { 3. } else { 5. };
    let expanded = 20. + rows * row_height + 2. * heading_height + space::SM + (rows + 1.) * gap;
    if available >= expanded {
        return (false, row_height);
    }
    // Compact list has 10 px insets, one 7 px divider and a 3 px gap per row.
    let height = if desktop {
        ((available - 20. - 7. - rows * 3.) / rows)
            .floor()
            .clamp(30., 35.)
    } else {
        35.
    };
    (true, height)
}

pub fn navigation(
    current: Option<usize>,
    items: impl IntoIterator<Item = (&'static str, Stateful<Div>)>,
) -> Stateful<Div> {
    let (short, row_height) = navigation_rows();
    navigation_frame(short).child(navigation_list(current, items, short, row_height, false))
}

pub fn drawer_navigation(
    current: Option<usize>,
    items: impl IntoIterator<Item = (&'static str, Stateful<Div>)>,
    close: Stateful<Div>,
) -> Stateful<Div> {
    let (short, row_height) = navigation_rows();
    navigation_frame(short)
        .relative()
        .child(
            navigation_list(current, items, short, row_height, true)
                .flex_1()
                .min_h_0()
                .map(|v| shared::scroll_pane(v, "drawer-navigation")),
        )
        .child(
            div()
                .absolute()
                .top(px(10. + (row_height - layout::ACTION) / 2.))
                .right(px(10.))
                .child(close),
        )
}

fn navigation_frame(short: bool) -> Stateful<Div> {
    let c = colors();
    col()
        .id("page-navigation")
        .tab_group()
        .role(Role::Navigation)
        .aria_label("Hall Pass")
        .flex_none()
        .h_full()
        .w(px(OPEN))
        .overflow_hidden()
        .bg(material::fill(Level::Frame))
        .border_r_1()
        .border_color(rgb(c.edge))
        .p(px(10.))
        .gap(px(if short || cfg!(target_os = "macos") {
            3.
        } else {
            5.
        }))
}

fn navigation_list(
    current: Option<usize>,
    items: impl IntoIterator<Item = (&'static str, Stateful<Div>)>,
    short: bool,
    row_height: f32,
    bottom_pad: bool,
) -> Div {
    let c = colors();
    let native_mac = cfg!(target_os = "macos");
    let mut list = col()
        .w_full()
        .gap(px(if short || native_mac { 3. } else { 5. }));
    for (i, (name, button)) in items.into_iter().enumerate() {
        if i == 0 || i == 5 {
            list = list
                .when(!short, |v| {
                    v.child(
                        row()
                            .flex_none()
                            .h(px(if native_mac { 22. } else { 34. }))
                            .pl(px(12.))
                            .when(i == 5, |r| r.mt(px(space::SM)))
                            .child(if native_mac {
                                txt(if i == 0 { "Learn" } else { "Library" }, ty::LABEL, c.soft)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .whitespace_nowrap()
                            } else {
                                cap(if i == 0 { "LEARN" } else { "LIBRARY" }).whitespace_nowrap()
                            })
                            .gap(px(space::SM))
                            .when(!native_mac, |v| {
                                v.child(div().flex_1().mr(px(space::SM)).h(px(1.)).bg(rgb(c.edge)))
                            }),
                    )
                })
                .when(short && i == 5, |v| {
                    v.child(div().h(px(1.)).bg(rgb(c.edge)).my(px(3.)))
                });
        }
        let active = current == Some(i);
        let color = if active { c.ink } else { c.soft };
        let button = button
            .aria_selected(active)
            .flex()
            .flex_none()
            .items_center()
            .h(px(row_height))
            .rounded(px(look().corner(radius::CONTROL)))
            .relative()
            .when(active && native_mac, |v| {
                v.border_1()
                    .border_color(rgb(c.selected_edge))
                    .bg(material::fill(Level::Selected))
            })
            .when(active && !native_mac, |v| {
                material::surface(v, Level::Selected)
                    .bg(material::light(
                        mix(c.nav, c.accent, 17),
                        mix(c.nav, c.accent, 5),
                        110.,
                    ))
                    .child(
                        div()
                            .absolute()
                            .left(px(-1.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded_full()
                            .bg(rgb(c.accent)),
                    )
            })
            .when(!active, |v| {
                v.border_1()
                    .border_color(rgba(0))
                    // The keyboard focus shadow also paints beneath the row.
                    .focus(|v| v.bg(rgb(c.nav)))
                    .hover(|h| h.bg(rgb(c.hover)).text_color(rgb(c.ink)))
            })
            .text_color(rgb(color))
            .child(
                row()
                    .w(px(if native_mac { 35. } else { 39. }))
                    .flex_none()
                    .justify_center()
                    .child(if i == 8 {
                        div().child(icon(
                            "list-checks",
                            if native_mac {
                                20
                            } else if short {
                                22
                            } else {
                                25
                            },
                            color,
                        ))
                    } else {
                        sidebar_art::icon(
                            i,
                            active,
                            if native_mac {
                                20.
                            } else if short {
                                22.
                            } else {
                                25.
                            },
                        )
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .pl(px(3.))
                    .text_size(px(if native_mac { ty::CONTROL } else { ty::BODY } as f32))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(name),
            );
        list = list.child(button);
    }
    if bottom_pad && cfg!(any(target_family = "wasm", target_os = "ios")) {
        list = list.child(div().flex_none().h(px(space::MD)));
    }
    list
}
#[cfg(not(target_os = "macos"))]
pub fn active_lesson<'a>(
    cx: &Cx,
    lead: Div,
    dial: Option<impl IntoElement>,
    sidebar: bool,
    narrow: bool,
    at: usize,
    steps: impl Iterator<Item = (usize, &'a str, bool, bool, Option<Act>)>,
) -> Div {
    let mut show_line = false;
    let mut rail = row().gap(px(space::XS));
    if look().dots {
        for (i, name, done, previous_done, action) in steps {
            let selected = i == at;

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
                name,
                if done {
                    " · Complete"
                } else if selected {
                    " · Current"
                } else {
                    ""
                }
            );
            if show_line {
                rail = rail.child(div().flex_1().h(px(layout::RULE)).bg(rgb(if previous_done {
                    colors().green
                } else {
                    colors().strong_edge
                })));
            }
            show_line = true;
            let Some(action) = action else {
                rail = rail.child(row().size(px(layout::ACTION)).justify_center().child(icon(
                    "lock",
                    mark::SMALL,
                    colors().soft,
                )));
                continue;
            };
            rail = rail.child(
                tap(cx, label.clone(), action)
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
                        txt(format!("{:02}", i + 1), ty::META, color).font_family(look().mono()),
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
        .child(
            row()
                .gap(px(space::SM))
                .child(lead)
                .when_some(dial, |r, d| r.child(d)),
        )
        .when(look().dots, |v| v.child(rail))
}

pub(super) fn docked() -> bool {
    viewport().width >= OPEN + navigation_tokens::SPLIT
}

pub(super) fn current_path(
    cx: &Cx,
    title: &str,
    count: usize,
    total: usize,
    open: Act,
) -> Stateful<Div> {
    let c = colors();
    let name = title.to_owned();
    let label = format!("Open {name} path · {count} of {total} lessons complete");
    let native_mac = cfg!(target_os = "macos");
    tap(cx, label, open)
        .when(!native_mac, |v| material::surface(v, Level::Tile))
        .when(native_mac, |v| v.border_1().border_color(rgb(c.edge)))
        .flex_none()
        .flex()
        .flex_col()
        .w(px(OPEN - 21.))
        .rounded(px(look().corner(radius::CONTROL)))
        .overflow_hidden()
        .hover(|h| {
            let h = h.border_color(rgb(c.selected_edge));
            if native_mac { h.bg(rgb(c.hover)) } else { h }
        })
        .tooltip(move |w, cx| {
            gpui_component::tooltip::Tooltip::new(format!("Open {name}")).build(w, cx)
        })
        .when(!native_mac, |v| {
            v.child(
                div()
                    .flex_none()
                    .h(px(48.))
                    .overflow_hidden()
                    .border_b_1()
                    .border_color(rgb(c.edge))
                    .child(div().mt(px(-12.)).child(sidebar_art::scene())),
            )
        })
        .child(
            col()
                .gap(px(space::XXS))
                .px(px(space::SM))
                .py(px(space::XS))
                .when(native_mac, |v| {
                    v.child(txt("Current path", ty::META, c.soft))
                })
                .child(
                    row()
                        .items_center()
                        .gap(px(space::XS))
                        .child(
                            txt(title.to_owned(), ty::CONTROL, c.ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0()
                                .when(native_mac, |v| v.line_clamp(2).text_ellipsis())
                                .when(!native_mac, |v| v.truncate()),
                        )
                        .child(icon("chevron-right", mark::SMALL, c.soft)),
                )
                .child(
                    row()
                        .items_center()
                        .gap(px(space::XS))
                        .child(
                            txt(format!("{count} / {total}"), ty::META, c.soft)
                                .flex_none()
                                .whitespace_nowrap(),
                        )
                        .child(div().flex_1().min_w_0().child(bar(count, total, true))),
                ),
        )
}

/// Shared study footer, with room for host-specific controls and status overlays.
pub fn study_bar_frame(cloud_reserve: f32) -> Div {
    let width = viewport().width;
    row()
        .flex_none()
        .w_full()
        .h(px(layout::STUDY_BAR))
        .pl(px(if width < 740. { space::SM } else { space::LG }))
        .pr(px(if cloud_reserve > 0. {
            cloud_reserve
        } else if width < 740. {
            space::SM
        } else {
            space::LG
        }))
        .gap(px(space::SM))
        .border_t_1()
        .border_color(rgb(colors().strong_edge))
        .bg(material::fill(Level::Frame))
}

pub struct StudyMetrics {
    pub stars: usize,
    pub streak: usize,
    pub xp: usize,
    pub lessons_today: usize,
    pub xp_today: usize,
}

impl StudyMetrics {
    fn plan_text(&self, compact: bool) -> String {
        match (self.stars, compact) {
            (0, true) => "Plan".into(),
            (0, false) => "Study plan".into(),
            (n, true) => format!("{n}/3"),
            (n, false) => format!("{n}/3 stars today"),
        }
    }

    fn profile_text(&self, compact: bool) -> String {
        match (self.streak, compact) {
            (0, _) => "Profile".into(),
            (n, true) => format!("{n}d"),
            (n, false) => format!("{n}-day streak"),
        }
    }

    fn achievement_labels(&self, show_today: bool) -> (String, String) {
        let remaining = achievements::XP_PER_LEVEL - self.xp % achievements::XP_PER_LEVEL;
        let level = achievements::level_for_xp(self.xp) + 1;
        let progress = format!("{remaining} XP to level {level}");
        let mut label = progress.clone();
        let mut text = if self.xp == 0 {
            "Achievements".into()
        } else {
            progress
        };
        if show_today {
            let today = format!(" · {} XP today", self.xp_today);
            label.push_str(&today);
            if self.xp_today > 0 {
                text.push_str(&today);
            }
        }
        label.push_str(" · Open achievements");
        (text, label)
    }

    fn practice_text(&self, empty: &str) -> String {
        match self.lessons_today {
            0 => empty.to_owned(),
            1 => "1 lesson today".into(),
            n => format!("{n} lessons today"),
        }
    }
}

pub fn study_metrics(cx: &Cx, metrics: StudyMetrics, width: f32) -> Div {
    #[cfg(target_family = "wasm")]
    let (plan, profile, awards, practice) = (
        Act::Nav(Nav::To(Page::Plan)),
        Act::Nav(Nav::To(Page::Profile)),
        Act::Nav(Nav::To(Page::Achievements)),
        Act::Nav(Nav::To(Page::Practice)),
    );
    #[cfg(not(target_family = "wasm"))]
    let (plan, profile, awards, practice) = (
        Act::Go(Page::Plan),
        Act::Go(Page::Profile),
        Act::Go(Page::Awards),
        Act::Go(Page::Practice),
    );
    let c = colors();
    let stat = |symbol: &str, text: String, label: String, color, action| {
        tap(cx, label, action)
            .flex()
            .items_center()
            .flex_none()
            .gap(px(space::XXS))
            .h(px(if cfg!(target_os = "ios") {
                layout::STUDY_BAR
            } else {
                32.
            }))
            .px(px(space::XS))
            .rounded(px(look().corner(radius::CONTROL)))
            .hover(|v| v.bg(rgb(c.hover)))
            .child(icon(symbol, mark::SMALL, color))
            .child(txt(text, ty::META, c.ink).whitespace_nowrap())
    };
    if !look().rewards {
        return row().when(width >= 175., |v| {
            let label = metrics.practice_text("Review and practice");
            v.child(stat(
                "book-check",
                label.clone(),
                format!("{label} · Open practice"),
                c.accent,
                practice,
            ))
        });
    }
    let compact = width < 360.;
    row()
        .flex_none()
        .gap(px(if width < 500. { space::XXS } else { space::SM }))
        .child(stat(
            if metrics.stars == 0 { "route" } else { "star" },
            metrics.plan_text(compact),
            format!("{} of 3 daily stars · Open study plan", metrics.stars),
            if metrics.stars == 0 { c.soft } else { c.xp() },
            plan,
        ))
        .when(width >= 205., |r| {
            r.child(stat(
                if metrics.streak == 0 { "user" } else { "flame" },
                metrics.profile_text(compact),
                format!("{}-day streak · Open profile", metrics.streak),
                if metrics.streak == 0 { c.soft } else { c.flame },
                profile,
            ))
        })
        .when(width >= 490., |r| {
            // Both XP totals open the same destination. Keep one focus stop.
            let (text, label) = metrics.achievement_labels(width >= 650.);
            r.child(stat(
                if metrics.xp == 0 { "award" } else { "zap" },
                text,
                label,
                if metrics.xp == 0 { c.soft } else { c.xp() },
                awards,
            ))
        })
        .when(width >= 840., |r| {
            r.child(stat(
                "book-check",
                metrics.practice_text("Practice"),
                format!(
                    "{} lessons completed today · Open practice",
                    metrics.lessons_today
                ),
                c.soft,
                practice,
            ))
        })
}

#[cfg(test)]
mod study_metric_tests {
    use super::{StudyMetrics, achievements};

    fn fresh() -> StudyMetrics {
        StudyMetrics {
            stars: 0,
            streak: 0,
            xp: 0,
            lessons_today: 0,
            xp_today: 0,
        }
    }

    #[test]
    fn empty_progress_names_the_destinations() {
        let metrics = fresh();
        assert_eq!(metrics.plan_text(true), "Plan");
        assert_eq!(metrics.plan_text(false), "Study plan");
        assert_eq!(metrics.profile_text(true), "Profile");
        assert_eq!(metrics.profile_text(false), "Profile");
        let (text, label) = metrics.achievement_labels(true);
        assert_eq!(text, "Achievements");
        assert_eq!(
            label,
            format!(
                "{} XP to level 2 · 0 XP today · Open achievements",
                achievements::XP_PER_LEVEL
            )
        );
        assert_eq!(metrics.practice_text("Practice"), "Practice");
        assert_eq!(
            metrics.practice_text("Review and practice"),
            "Review and practice"
        );
    }

    #[test]
    fn earned_totals_share_one_achievement_action() {
        let metrics = StudyMetrics {
            stars: 1,
            streak: 4,
            xp: achievements::XP_PER_LEVEL - 10,
            lessons_today: 1,
            xp_today: 10,
        };
        assert_eq!(metrics.plan_text(true), "1/3");
        assert_eq!(metrics.plan_text(false), "1/3 stars today");
        assert_eq!(metrics.profile_text(true), "4d");
        assert_eq!(metrics.profile_text(false), "4-day streak");
        assert_eq!(metrics.practice_text("Practice"), "1 lesson today");
        assert_eq!(metrics.achievement_labels(false).0, "10 XP to level 2");
        let (text, label) = metrics.achievement_labels(true);
        assert_eq!(text, "10 XP to level 2 · 10 XP today");
        assert_eq!(label, format!("{text} · Open achievements"));
    }

    #[test]
    fn reviewing_a_lesson_can_earn_a_star_without_new_xp() {
        let metrics = StudyMetrics {
            stars: 1,
            xp: achievements::XP_PER_LEVEL,
            ..fresh()
        };
        assert_eq!(metrics.plan_text(true), "1/3");
        assert_eq!(metrics.profile_text(false), "Profile");
        assert_eq!(
            metrics.achievement_labels(true).0,
            format!("{} XP to level 3", achievements::XP_PER_LEVEL)
        );
        assert_eq!(metrics.practice_text("Practice"), "Practice");
    }
}
