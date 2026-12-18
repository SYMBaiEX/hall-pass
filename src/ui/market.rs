use super::*;

fn duration_label(minutes: u32) -> String {
    let hours = minutes / 60;
    let minutes = minutes % 60;
    match (hours, minutes) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

impl Hall {
    pub(super) fn empty_library(&self, page: &'static str, cx: &Cx) -> Div {
        let (headline, detail) = if page == "Study plan" {
            (
                "Start a study plan",
                "Install a path such as General Education or Computer Science to see the stages you can study.",
            )
        } else if !self.p.history.is_empty() || !self.p.active.is_empty() {
            (
                "Bring your paths back",
                "Reinstall a path on this Mac to pick up your saved progress and drafts.",
            )
        } else {
            (
                "What would you like to learn?",
                "Choose a path in the Marketplace. Install it once and study offline on this Mac.",
            )
        };
        col().gap(px(space::LG)).child(title(page, ty::PAGE)).child(
            material::surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .p(px(look().space(space::XL)))
                .gap(px(space::SM))
                .child(self.item(1, layout::TRACK))
                .child(title(headline, ty::SECTION))
                .child(txt(detail, ty::BODY, colors().soft))
                .child(row().pt(px(space::XS)).child(button(
                    cx,
                    "Browse Marketplace",
                    "arrow-right",
                    Act::Go(Page::Shop),
                    true,
                ))),
        )
    }

    pub fn market(&self, cx: &Cx) -> Div {
        let width = viewport().inner();
        let short = viewport().height < layout::COMPACT_HEIGHT;
        let compact = width < 560. || short;
        let refresh = if self.refresh {
            "Refreshing…"
        } else {
            "Refresh"
        };
        let tools = row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(action_menu(
                cx,
                "market-actions",
                if compact { "Tools" } else { "Module tools" }.into(),
                vec![
                    ("Import module".into(), false, Act::Import),
                    ("New module".into(), false, Act::Template),
                    ("Modules folder".into(), false, Act::OpenFolder),
                ],
            ))
            .child(button(cx, refresh, "refresh-cw", Act::Refresh, false));
        let mut page = col()
            .gap(px(look().space(if compact {
                space::TINY
            } else if short {
                space::XS
            } else {
                space::MD
            })))
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(space::XS))
                    .child(title(
                        "Marketplace",
                        if short { ty::SECTION } else { ty::PAGE },
                    ))
                    .child(tools),
            );

        let local_source = checkout().is_some();
        let disconnected = !local_source && offline();
        let no_catalog = self.catalog.entries.is_empty();
        let no_library = self.lib.modules.is_empty();
        let caption = if compact {
            if self.refresh && no_catalog {
                "Loading paths…"
            } else if disconnected {
                "Offline · downloads paused"
            } else if self.catalog_error.is_some() {
                if no_catalog {
                    "Marketplace unavailable"
                } else {
                    "Saved listings · refresh for updates"
                }
            } else if local_source {
                "Linked marketplace · choose what to install"
            } else if no_library && (!self.p.history.is_empty() || !self.p.active.is_empty()) {
                "Reinstall a path to resume progress"
            } else if no_library {
                "Choose a path to study offline"
            } else {
                "Remove paths anytime · progress is kept"
            }
        } else if self.refresh && no_catalog {
            "Loading available paths…"
        } else if disconnected {
            "Offline mode is on. Downloads are paused."
        } else if self.catalog_error.is_some() {
            if no_catalog {
                "Couldn’t load the Marketplace."
            } else {
                "Showing saved listings. Refresh to check for updates."
            }
        } else if local_source {
            "Linked marketplace · Refresh updates the listings. You choose what to install."
        } else if no_library && (!self.p.history.is_empty() || !self.p.active.is_empty()) {
            "Reinstall a path to resume your saved progress on this Mac."
        } else if no_library {
            "Pick a path to start your library. Once installed, you can study it offline."
        } else {
            "Choose what to keep on this Mac. Removing a path preserves your progress."
        };
        let status = txt(
            caption,
            if compact { ty::CONTROL } else { ty::BODY },
            colors().soft,
        );
        page = page.child(status);
        if let Some(error) = &self.catalog_error {
            page = page.child(txt(error.clone(), ty::CONTROL, colors().red));
        }
        for error in &self.lib.errors {
            page = page.child(txt(error.clone(), ty::CONTROL, colors().red));
        }
        if no_catalog && no_library {
            if self.refresh {
                return page;
            }
            let help = if disconnected {
                "Turn off offline mode to refresh the catalog, or import a module from this Mac."
            } else {
                "Refresh the catalog to try again, or import a module from this Mac."
            };
            return page.child(
                card()
                    .p(px(space::LG))
                    .gap(px(space::SM))
                    .child(title("No paths available", ty::ROW_TITLE))
                    .child(txt(help, ty::BODY, colors().soft))
                    .child(row().child(button(cx, "Import module", "upload", Act::Import, true))),
            );
        }

        let menu = |id: &'static str, choices: Vec<(String, bool, Act)>| {
            let label = choices
                .iter()
                .find(|(_, on, _)| *on)
                .unwrap_or(&choices[0])
                .0
                .clone();
            action_menu(cx, id, label, choices)
        };
        let levels = marketplace::LEVELS.map(|x| {
            let label = if x.is_empty() {
                if compact { "Level" } else { "Any difficulty" }
            } else {
                x
            };
            (label.to_owned(), self.difficulty == x, Act::Level(x.into()))
        });
        let filters = marketplace::FILTERS.map(|x| {
            let label = if x.is_empty() {
                if compact { "Paths" } else { "All paths" }
            } else {
                x
            };
            (label.to_owned(), self.filter == x, Act::Filter(x.into()))
        });
        let filters_row = row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(self.subject_menu(cx, true))
            .child(menu("market-difficulty", levels.into()))
            .child(menu("market-modules", filters.into()));
        if width >= 740. {
            page = page.child(
                row()
                    .gap(px(space::SM))
                    .child(self.find(cx).min_w_0().flex_1())
                    .child(filters_row.flex_none()),
            );
        } else {
            page = page.child(self.find(cx)).child(filters_row);
        }
        let items = marketplace::browse(
            &self.catalog,
            &self.lib,
            marketplace::Search {
                text: &self.query(cx),
                category: &self.category,
                difficulty: &self.difficulty,
                filter: &self.filter,
            },
        );
        if items.is_empty() {
            return page.child(
                card()
                    .gap(px(space::SM))
                    .p(px(space::LG))
                    .child(title("No paths match these filters", ty::ROW_TITLE))
                    .child(row().child(button(
                        cx,
                        "Clear filters",
                        "rotate-ccw",
                        Act::ClearFilters,
                        false,
                    ))),
            );
        }
        let columns = viewport().columns(layout::PATH_TILE_MIN, 2);
        page.children(library::tile_rows(
            items.iter().map(|item| self.listing(item, cx, compact)),
            columns,
        ))
    }

    fn listing(&self, item: &marketplace::Item<'_>, cx: &Cx, compact: bool) -> Stateful<Div> {
        let info = &item.info;
        let origin = if item.official() {
            "OFFICIAL"
        } else {
            "COMMUNITY"
        };
        let c = colors();
        let (symbol, tint) = emblem(info.id);
        let expanded = self.expanded_listing.as_deref() == Some(info.id);
        let heading = if compact {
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
                .child(cap(format!("{origin}   /   {}", info.difficulty)))
                .child(title(info.title.to_owned(), ty::CARD_TITLE))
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
        let mut panel = card()
            .id(SharedString::from(format!("path-{}", info.id)))
            .min_w_0()
            .p(px(look().space(if compact {
                space::SM
            } else {
                space::LG
            })))
            .gap(px(if compact { space::XS } else { space::SM }))
            .hover(move |s| s.border_color(rgb(c.strong_edge)))
            .child(
                row()
                    .gap(px(space::XS))
                    .child(heading)
                    .when(look().modern() && !compact, |v| {
                        v.child(artwork::subject(info.id, 110.))
                    })
                    .when(!look().modern() && !compact, |v| {
                        v.child(icon(symbol, mark::PATH, tint))
                    }),
            )
            .child(description);
        if expanded {
            let prereqs = if info.prerequisites.is_empty() {
                "No prerequisites".to_string()
            } else {
                format!("Before you start · {}", info.prerequisites.join(" · "))
            };
            panel = panel.child(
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
            );
        }
        let details = tap(
            cx,
            format!("Details · {}", info.title),
            Act::Details(info.id.into()),
        )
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
        let panel = if compact {
            panel
        } else {
            panel.child(div().flex_1())
        };
        panel.child(
            row()
                .justify_between()
                .flex_wrap()
                .gap(px(space::XS))
                .child(details)
                .child(self.market_actions(item, cx)),
        )
    }

    fn market_actions(&self, item: &marketplace::Item<'_>, cx: &Cx) -> Div {
        let id = item.info.id;
        let name = item.info.title;
        let mut actions = row().gap(px(space::XS)).flex_wrap();
        if self.installing.as_deref() == Some(id) {
            return actions.child(tag("download", "Installing…", colors().soft));
        }
        if item.installed.is_some() {
            if self.confirm == id {
                return actions
                    .child(button(cx, "Cancel", "", Act::Dismiss, false))
                    .child(
                        button(
                            cx,
                            "Confirm removal",
                            "trash-2",
                            Act::ConfirmRemove(id.into()),
                            false,
                        )
                        .aria_label(format!("Remove {name} and keep progress")),
                    );
            }
            actions = actions
                .child(
                    button(cx, "Remove", "", Act::Remove(id.into()), false)
                        .aria_label(format!("Remove {name}")),
                )
                .child(
                    button(
                        cx,
                        "Open",
                        "book-open",
                        Act::Go(Page::Map(id.into())),
                        !item.update,
                    )
                    .aria_label(format!("Open {name}")),
                );
        }
        if let Some(index) = item.listing
            && (item.installed.is_none() || item.update)
        {
            let listing = &self.catalog.entries[index];
            let label = if item.update { "Update" } else { "Install" };
            if listing.package.starts_with("https://") && offline() {
                actions = actions.child(txt("Requires a connection", ty::META, colors().soft));
            } else {
                actions = actions.child(
                    button(
                        cx,
                        label,
                        "download",
                        Act::Install(listing.sha256.clone()),
                        true,
                    )
                    .aria_label(format!("{label} {name} version {}", listing.version)),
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
