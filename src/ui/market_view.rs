//! The same discovery controls and installation cards on Mac and in Cloud.
use super::*;
#[cfg(not(target_family = "wasm"))]
use hall_pass::market_query;

pub(super) fn duration_label(minutes: u32) -> String {
    let hours = minutes / 60;
    let minutes = minutes % 60;
    match (hours, minutes) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

pub(super) fn heading(compact: bool) -> Div {
    let short = viewport().height < layout::COMPACT_HEIGHT;
    col()
        .gap(px(look().space(if compact {
            space::TINY
        } else if short {
            space::XS
        } else {
            space::MD
        })))
        .child(title(
            if cfg!(target_os = "macos") {
                "Explore"
            } else {
                "Explore a subject"
            },
            if short { ty::SECTION } else { ty::PAGE },
        ))
}
pub(super) fn listings(tools: Div) -> Div {
    row()
        .flex_wrap()
        .justify_between()
        .gap(px(space::XS))
        .child(title("All paths", ty::CARD_TITLE))
        .child(tools)
}
pub(super) struct Filters<'a> {
    pub difficulty: &'a str,
    pub filter: &'a str,
    pub level: fn(String) -> Act,
    pub select: fn(String) -> Act,
    pub updates: bool,
}
impl Filters<'_> {
    pub fn render(
        self,
        mut page: Div,
        search: Div,
        subject: impl IntoElement,
        cx: &Cx,
        compact: bool,
    ) -> Div {
        let Self {
            difficulty,
            filter,
            level,
            select,
            updates,
        } = self;
        let width = viewport().inner();
        let menu = |id: &'static str, choices: Vec<(String, bool, Act)>| {
            let label = choices
                .iter()
                .find(|(_, on, _)| *on)
                .unwrap_or(&choices[0])
                .0
                .clone();
            action_menu(cx, id, label, choices)
        };
        let levels = market_query::LEVELS.map(|x| {
            let label = if x.is_empty() {
                if compact { "Level" } else { "Any difficulty" }
            } else {
                x
            };
            (label.to_owned(), difficulty == x, level(x.into()))
        });
        let filters = market_query::FILTERS
            .into_iter()
            .filter(|s| updates || *s != "Updates")
            .map(|x| {
                let label = if x.is_empty() {
                    if compact { "Paths" } else { "All paths" }
                } else {
                    x
                };
                (label.to_owned(), filter == x, select(x.into()))
            });
        let filters_row = row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(subject)
            .child(menu("market-difficulty", levels.into()))
            .child(menu("market-modules", filters.collect()));
        if width >= 740. {
            page = page.child(
                row()
                    .gap(px(space::SM))
                    .child(search.min_w_0().flex_1())
                    .child(filters_row.flex_none()),
            );
        } else {
            page = page.child(search).child(filters_row);
        }
        page
    }
}
pub(super) fn empty(cx: &Cx, clear: Act) -> Div {
    card()
        .gap(px(space::SM))
        .p(px(space::LG))
        .child(title("No paths match these filters", ty::ROW_TITLE))
        .child(row().child(button(cx, "Clear filters", "rotate-ccw", clear, false)))
}
/// A wide result uses the neighboring tile for its example. At phone width
/// the example stays in the same card beneath the path controls.
pub(super) fn result(
    listing: Stateful<Div>,
    example: Option<Div>,
    columns: usize,
) -> impl Iterator<Item = Stateful<Div>> {
    let (listing, adjacent) = match example {
        Some(example) if columns > 1 => (
            listing,
            Some(
                (if cfg!(target_os = "macos") {
                    col()
                } else {
                    card()
                })
                .id("market-example")
                .min_w_0()
                .p(px(look().space(space::MD)))
                .child(example),
            ),
        ),
        Some(example) => (listing.child(rule()).child(example), None),
        None => (listing, None),
    };
    std::iter::once(listing).chain(adjacent)
}

pub(super) fn listing(
    info: &market_query::Details<'_>,
    expanded: bool,
    compact: bool,
    details: Act,
    actions: Div,
    cx: &Cx,
) -> Stateful<Div> {
    let origin = if info.official() {
        if cfg!(target_os = "macos") {
            "Official"
        } else {
            "OFFICIAL"
        }
    } else if cfg!(target_os = "macos") {
        "Community"
    } else {
        "COMMUNITY"
    };
    let c = colors();
    let (symbol, tint) = shared::emblem(info.id);

    let heading = if cfg!(target_os = "macos") {
        col()
            .min_w_0()
            .flex_1()
            .gap(px(space::TINY))
            .child(title(info.title.to_owned(), ty::ROW_TITLE))
            .child(txt(
                format!(
                    "{} · {} · {} · {origin}",
                    info.difficulty,
                    info.category,
                    duration_label(info.minutes)
                ),
                ty::META,
                c.soft,
            ))
    } else if compact {
        col()
            .min_w_0()
            .flex_1()
            .gap(px(space::TINY))
            .child(title(info.title.to_owned(), ty::ROW_TITLE))
            .child(txt(
                format!(
                    "{origin} · {} · {} · {}",
                    info.difficulty,
                    info.category,
                    duration_label(info.minutes)
                ),
                ty::META,
                c.soft,
            ))
    } else {
        col()
            .min_w_0()
            .flex_1()
            .gap(px(space::TINY))
            .child(title(info.title.to_owned(), ty::CARD_TITLE))
            .child(txt(
                format!("{}   ·   {}", info.difficulty, origin.to_lowercase()),
                ty::META,
                c.soft,
            ))
            .child(txt(
                format!("{}   ·   {}", info.category, duration_label(info.minutes)),
                ty::META,
                c.soft,
            ))
    };
    let description = txt(info.description.to_owned(), ty::BODY, c.soft);
    let description = if compact && !expanded {
        description.line_clamp(2).text_ellipsis()
    } else {
        description
    };
    let surface = if cfg!(target_os = "macos") {
        col().border_b_1().border_color(rgb(c.edge))
    } else {
        card()
    };
    let panel = surface
        .id(SharedString::from(format!("path-{}", info.id)))
        .min_w_0()
        .p(px(look().space(if compact {
            space::SM
        } else {
            space::LG
        })))
        .gap(px(if compact { space::XS } else { space::SM }))
        .when(!cfg!(target_os = "macos"), |v| {
            v.hover(move |s| s.border_color(rgb(c.strong_edge)))
        })
        .child(
            row()
                .gap(px(space::XS))
                .child(heading)
                .when(look().modern() && !compact, |v| {
                    v.child(artwork::subject(
                        info.id,
                        if cfg!(target_os = "macos") { 60. } else { 110. },
                    ))
                })
                .when(!look().modern() && !compact, |v| {
                    v.child(icon(symbol, mark::PATH, tint))
                }),
        );
    let details_content = if expanded {
        let prereqs = if info.prerequisites.is_empty() {
            "No prerequisites".to_string()
        } else {
            format!("Before you start · {}", info.prerequisites.join(" · "))
        };
        Some(
            col()
                .gap(px(space::XS))
                .child(txt(prereqs, ty::CONTROL, c.ink))
                .child(txt(
                    format!(
                        "{}   ·   {}   ·   v{}",
                        info.author, info.license, info.version
                    ),
                    ty::META,
                    c.soft,
                )),
        )
    } else {
        None
    };
    let details = tap(cx, format!("Details · {}", info.title), details)
        .aria_expanded(expanded)
        .flex()
        .gap(px(space::TINY))
        .items_center()
        .h(px(layout::ACTION))
        .child(txt(
            if expanded { "Less" } else { "Details" },
            ty::CONTROL,
            c.soft,
        ))
        .child(icon(
            if expanded {
                "chevron-up"
            } else {
                "chevron-down"
            },
            mark::SMALL,
            c.soft,
        ))
        .hover(move |s| s.bg(rgb(c.hover)));
    let controls = row()
        .justify_between()
        .flex_wrap()
        .gap(px(space::XS))
        .child(details)
        .child(actions);
    if cfg!(target_os = "macos") {
        // Make installation and the installed-path destination visible before
        // a long description increases the height of the storefront row.
        panel
            .child(controls)
            .child(description)
            .children(details_content)
    } else {
        panel
            .child(description)
            .children(details_content)
            .when(!compact, |v| v.child(div().flex_1()))
            .child(controls)
    }
}

pub(super) struct Actions {
    pub pending: bool,
    pub open: Option<Act>,
    pub confirm: bool,
    pub remove: Act,
    pub commit: Act,
    pub cancel: Act,
    pub install: Option<Act>,
    pub offline: bool,
}
impl Actions {
    pub fn render(self, info: &market_query::Details<'_>, cx: &Cx) -> Div {
        let name = info.title;
        let Self {
            pending,
            open,
            confirm,
            remove,
            commit,
            cancel,
            install,
            offline,
        } = self;
        let update = open.is_some();
        let mut actions = row().gap(px(space::XS)).flex_wrap();
        if pending {
            return actions.child(tag("download", "Installing…", colors().soft));
        }
        if let Some(open) = open {
            if confirm {
                return actions
                    .child(button(cx, "Cancel", "", cancel, false))
                    .child(
                        button(cx, "Confirm removal", "trash", commit, false)
                            .aria_label(format!("Remove {name} and keep progress")),
                    );
            }
            actions = actions
                .child(button(cx, "Remove", "", remove, false).aria_label(format!("Remove {name}")))
                .child(
                    button(
                        cx,
                        if cfg!(target_os = "macos") {
                            "Open path"
                        } else {
                            "Open"
                        },
                        "book-open",
                        open,
                        install.is_none(),
                    )
                    .aria_label(format!("Open {name}")),
                );
        }
        if let Some(install) = install {
            if offline {
                actions = actions.child(txt("Requires a connection", ty::META, colors().soft));
            } else {
                let label = if update { "Update" } else { "Install" };
                actions = actions.child(
                    button(cx, label, "download", install, true)
                        .aria_label(format!("{label} {name} version {}", info.version)),
                );
            }
        }
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::duration_label;

    #[test]
    fn humanized_durations_are_scannable() {
        assert_eq!(duration_label(40), "40 min");
        assert_eq!(duration_label(60), "1 h");
        assert_eq!(duration_label(101), "1 h 41 min");
    }
}
