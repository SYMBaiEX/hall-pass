//! Desktop and web use the same sidebar and active lesson controls.
use super::*;
use material::{Level, fill as finish, surface};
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
    let expanded = 20. + rows * 41. + 2. * 34. + space::SM + (rows + 1.) * 5.;
    if available >= expanded {
        return (false, 41.);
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
        .gap(px(if short { 3. } else { 5. }))
}

fn navigation_list(
    current: Option<usize>,
    items: impl IntoIterator<Item = (&'static str, Stateful<Div>)>,
    short: bool,
    row_height: f32,
    bottom_pad: bool,
) -> Div {
    let c = colors();
    let mut list = col().w_full().gap(px(if short { 3. } else { 5. }));
    for (i, (name, button)) in items.into_iter().enumerate() {
        if i == 0 || i == 5 {
            list = list
                .when(!short, |v| {
                    v.child(
                        row()
                            .flex_none()
                            .h(px(34.))
                            .pl(px(12.))
                            .when(i == 5, |r| r.mt(px(space::SM)))
                            .child(
                                cap(if i == 0 { "LEARN" } else { "LIBRARY" }).whitespace_nowrap(),
                            )
                            .gap(px(space::SM))
                            .child(div().flex_1().mr(px(space::SM)).h(px(1.)).bg(rgb(c.edge))),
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
            .when(active, |v| {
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
                    .w(px(39.))
                    .flex_none()
                    .justify_center()
                    .child(if i == 8 {
                        div().child(icon("list-checks", if short { 22 } else { 25 }, color))
                    } else {
                        sidebar_art::icon(i, active, if short { 22. } else { 25. })
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .pl(px(3.))
                    .text_size(px(ty::BODY as f32))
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
    material::surface(tap(cx, label, open), Level::Tile)
        .flex_none()
        .flex()
        .flex_col()
        .w(px(OPEN - 21.))
        .rounded(px(look().corner(radius::CONTROL)))
        .overflow_hidden()
        .hover(|h| h.border_color(rgb(c.selected_edge)))
        .tooltip(move |w, cx| {
            gpui_component::tooltip::Tooltip::new(format!("Open {name}")).build(w, cx)
        })
        .child(
            div()
                .flex_none()
                .h(px(48.))
                .overflow_hidden()
                .border_b_1()
                .border_color(rgb(c.edge))
                .child(div().mt(px(-12.)).child(sidebar_art::scene())),
        )
        .child(
            col()
                .gap(px(space::XXS))
                .px(px(space::SM))
                .py(px(space::XS))
                .child(
                    row()
                        .items_center()
                        .gap(px(space::XS))
                        .child(
                            txt(title.to_owned(), ty::CONTROL, c.ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0()
                                .truncate(),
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

pub fn study_metrics(cx: &Cx, metrics: StudyMetrics, width: f32) -> Div {
    let StudyMetrics {
        stars,
        streak,
        xp,
        lessons_today,
        xp_today,
    } = metrics;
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
            .h(px(32.))
            .px(px(space::XS))
            .rounded(px(look().corner(radius::CONTROL)))
            .hover(|v| v.bg(rgb(c.hover)))
            .child(icon(symbol, mark::SMALL, color))
            .child(txt(text, ty::META, c.ink).whitespace_nowrap())
    };
    if !look().rewards {
        let label = match lessons_today {
            0 => "Review and practice".to_owned(),
            1 => "1 lesson today".to_owned(),
            n => format!("{n} lessons today"),
        };
        return row().when(width >= 175., |v| {
            v.child(stat(
                "book-check",
                label.clone(),
                format!("{label} · Open practice"),
                c.accent,
                practice,
            ))
        });
    }
    let remaining = achievements::XP_PER_LEVEL - xp % achievements::XP_PER_LEVEL;
    let level = achievements::level_for_xp(xp) + 1;
    row()
        .flex_none()
        .gap(px(if width < 500. { space::XXS } else { space::SM }))
        .child(stat(
            "star",
            if width < 360. {
                format!("{stars}/3")
            } else {
                format!("{stars}/3 stars today")
            },
            format!("{stars} of 3 daily stars · Open study plan"),
            c.xp(),
            plan,
        ))
        .when(width >= 205., |r| {
            r.child(stat(
                "flame",
                if width < 360. {
                    format!("{streak}d")
                } else {
                    format!("{streak}-day streak")
                },
                format!("{streak}-day streak · Open profile"),
                c.flame,
                profile,
            ))
        })
        .when(width >= 490., |r| {
            r.child(stat(
                "zap",
                format!("{remaining} XP to level {level}"),
                format!("{remaining} XP to level {level} · Open achievements"),
                c.xp(),
                awards.clone(),
            ))
        })
        .when(width >= 650., |r| {
            r.child(stat(
                "zap",
                format!("{xp_today} XP today"),
                format!("{xp_today} XP today · Open achievements"),
                c.xp(),
                awards,
            ))
        })
        .when(width >= 840., |r| {
            r.child(stat(
                "book-check",
                format!(
                    "{lessons_today} {} today",
                    if lessons_today == 1 {
                        "lesson"
                    } else {
                        "lessons"
                    }
                ),
                format!("{lessons_today} lessons completed today · Open practice"),
                c.soft,
                practice,
            ))
        })
}
