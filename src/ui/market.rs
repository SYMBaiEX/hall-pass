use super::*;

const TOOLBAR_INLINE: f32 = 920.;
const ACTIONS_INLINE: f32 = 720.;

impl Hall {
    pub fn market(&self, cx: &Cx) -> Div {
        let refresh = if self.refresh {
            "Refreshing…"
        } else {
            "Refresh"
        };
        let width = viewport().inner();
        let compact = width < ACTIONS_INLINE || viewport().height < layout::COMPACT_HEIGHT;
        let local = row()
            .flex_none()
            .gap(px(space::XS))
            .child(button(cx, "New module", "file-plus", Act::Template, false))
            .child(button(
                cx,
                "Modules folder",
                "folder-open",
                Act::OpenFolder,
                false,
            ));
        let registry = row()
            .flex_none()
            .gap(px(space::XS))
            .child(button(cx, refresh, "refresh-cw", Act::Refresh, false))
            .child(button(cx, "Import module", "upload", Act::Import, true));
        // Keep each pair together when the toolbar moves below the title.
        let crowded = width < TOOLBAR_INLINE;
        let tools = if crowded {
            row()
                .flex_none()
                .gap(px(space::XS))
                .child(action_menu(
                    cx,
                    "market-actions",
                    "Module actions".into(),
                    vec![
                        ("New module".into(), false, Act::Template),
                        ("Modules folder".into(), false, Act::OpenFolder),
                        (refresh.into(), false, Act::Refresh),
                    ],
                ))
                .child(button(cx, "Import module", "upload", Act::Import, true))
        } else {
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .child(local)
                .child(registry)
        };
        let intro = match (remote().is_some(), compact) {
            (true, true) => "Online registry  ·  Installed modules work offline.",
            (true, false) => {
                "Online registry  ·  Refresh updates listings only. Installed modules work offline."
            }
            (false, true) => "Local registry  ·  Installed modules stay on this laptop.",
            (false, false) => {
                "Local registry  ·  Try the example or import a Hall Pass JSON file. Installed modules stay on this laptop."
            }
        };
        let heading = if width >= 620. {
            row().justify_between().items_center()
        } else {
            col().gap(px(space::XS))
        };
        let heading = heading
            .child(title(
                "Marketplace",
                if compact { ty::SECTION } else { ty::PAGE },
            ))
            .child(tools);
        let mut v = col()
            .gap(px(look().space(if compact {
                space::XS
            } else {
                space::MD
            })))
            .child(heading)
            .child(txt(intro, ty::BODY, colors().soft));
        for e in &self.lib.errors {
            v = v.child(txt(e.clone(), ty::CONTROL, colors().red))
        }
        let levels = marketplace::LEVELS.map(|x| {
            let label = if x.is_empty() { "Any difficulty" } else { x };
            (label.to_owned(), self.difficulty == x, Act::Level(x.into()))
        });
        let filters = marketplace::FILTERS.map(|x| {
            let label = if x.is_empty() { "All modules" } else { x };
            (label.to_owned(), self.filter == x, Act::Filter(x.into()))
        });
        v = v.child(self.find(cx));
        if width < TOOLBAR_INLINE || look().modern() {
            // Show active filters without pushing results below several rows of chips.
            let menu = |id: &'static str, choices: Vec<(String, bool, Act)>| {
                let label = choices
                    .iter()
                    .find(|choice| choice.1)
                    .unwrap_or(&choices[0])
                    .0
                    .clone();
                action_menu(cx, id, label, choices)
            };
            v = v.child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(self.subject_menu(cx, true))
                    .child(menu("market-difficulty", levels.into()))
                    .child(menu("market-modules", filters.into())),
            );
        } else {
            v = v.child(self.category_bar(cx, true));
            for choices in [levels.as_slice(), filters.as_slice()] {
                v = v.child(row().gap(px(space::XS)).flex_wrap().children(
                    choices.iter().map(|(label, selected, action)| {
                        chip(cx, label, *selected, action.clone())
                    }),
                ));
            }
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
            return v.child(
                card()
                    .gap(px(space::SM))
                    .p(px(space::LG))
                    .child(title("No modules match", ty::ROW_TITLE))
                    .child(row().child(button(
                        cx,
                        "Clear filters",
                        "rotate-ccw",
                        Act::ClearFilters,
                        false,
                    ))),
            );
        }
        for item in items {
            let origin = if item.official() {
                "OFFICIAL"
            } else {
                "COMMUNITY"
            };
            // An in-progress removal adds Cancel. An update adds another button.
            // Give either state its own action line before it can squeeze the title.
            let stacked = width < ACTIONS_INLINE
                || (item.installed.is_some()
                    && width < TOOLBAR_INLINE
                    && (item.update || self.confirm == item.info.id));
            let primary = if stacked {
                self.market_primary_action(&item, cx)
            } else {
                None
            };
            let actions = self.market_actions(&item, cx, !stacked);
            let has_secondary = item.installed.is_some() && (item.update || !item.official());
            let info = item.info;
            let prereqs = if info.prerequisites.is_empty() {
                "None".to_owned()
            } else {
                info.prerequisites.join(", ")
            };
            let narrow = width < ACTIONS_INLINE;
            let details = if narrow {
                let requirements = if info.prerequisites.is_empty() {
                    "No prerequisites".to_owned()
                } else {
                    format!("Requires {prereqs}")
                };
                format!(
                    "By {} · {} · v{} · {} min · {requirements}",
                    info.author, info.license, info.version, info.minutes
                )
            } else {
                format!(
                    "By {}    ·    {}    ·    v{}    ·    {} min    ·    Prerequisites   {prereqs}",
                    info.author, info.license, info.version, info.minutes
                )
            };
            let name = title(info.title.to_owned(), ty::CARD_TITLE);
            let name = if stacked {
                row()
                    .w_full()
                    .gap(px(space::XS))
                    .child(name.min_w_0().truncate())
                    .when_some(primary, |v, action| v.child(action))
            } else {
                name
            };
            let heading = col()
                .when(!stacked, |v| v.flex_1().min_w_0())
                .child(cap(format!(
                    "{origin}    /    {}    ·    {}",
                    info.category, info.difficulty
                )))
                .child(name);
            let mut panel = card()
                .bg(material::fill(Level::Panel))
                .p(px(look().space(if compact {
                    space::MD
                } else {
                    space::LG
                })))
                .gap(px(look().space(space::SM)));
            let description = txt(info.description.to_owned(), ty::BODY, colors().soft)
                .when(narrow, |v| v.min_w_0().truncate());
            let metadata = txt(
                details,
                ty::META,
                if look().modern() {
                    colors().soft
                } else {
                    colors().lilac
                },
            )
            .when(narrow, |v| v.min_w_0().truncate());
            let heading = if look().modern() && width > 700. {
                row()
                    .gap(px(space::MD))
                    .when(!stacked, |v| v.flex_1().min_w_0())
                    .child(artwork::subject(info.id, 106.))
                    .child(heading.flex_1().min_w_0())
            } else {
                heading
            };
            panel = if stacked {
                let panel = panel.child(heading).child(description).child(metadata);
                if has_secondary {
                    panel.child(actions)
                } else {
                    panel
                }
            } else {
                panel
                    .child(row().gap(px(space::SM)).child(heading).child(actions))
                    .child(description)
                    .child(metadata)
            };
            v = v.child(panel);
        }
        v
    }
    fn market_install_action(&self, listing: usize, update: bool, cx: &Cx) -> Stateful<Div> {
        button(
            cx,
            if self.working {
                "Installing…"
            } else if update {
                "Update"
            } else {
                "Install"
            },
            "download",
            Act::Install(listing),
            true,
        )
    }

    fn market_primary_action(
        &self,
        item: &marketplace::Item<'_>,
        cx: &Cx,
    ) -> Option<Stateful<Div>> {
        if let Some(i) = item.listing
            && (item.installed.is_none() || item.update)
        {
            return Some(self.market_install_action(i, item.update, cx));
        }
        item.installed.map(|_| {
            button(
                cx,
                "Open",
                "book-open",
                Act::Go(Page::Map(item.info.id.to_owned())),
                true,
            )
        })
    }

    fn market_actions(&self, item: &marketplace::Item<'_>, cx: &Cx, include_primary: bool) -> Div {
        let id = item.info.id;
        let mut actions = row().flex_wrap().gap(px(space::XS));
        if include_primary
            && let Some(i) = item.listing
            && (item.installed.is_none() || item.update)
        {
            actions = actions.child(self.market_install_action(i, item.update, cx))
        }
        if let Some(m) = item.installed {
            actions = actions.child(txt(
                format!("Installed v{}", m.version),
                ty::META,
                colors().green,
            ));
            if include_primary || item.update {
                actions = actions.child(button(
                    cx,
                    "Open",
                    "book-open",
                    Act::Go(Page::Map(id.to_owned())),
                    false,
                ));
            }
            if !item.official() {
                actions = if self.confirm == id {
                    actions.child(
                        row()
                            .flex_none()
                            .gap(px(space::XS))
                            .child(button(
                                cx,
                                "Confirm removal",
                                "trash-2",
                                Act::ConfirmRemove(id.to_owned()),
                                false,
                            ))
                            .child(button(cx, "Cancel", "", Act::Dismiss, false)),
                    )
                } else {
                    actions.child(button(
                        cx,
                        "Remove",
                        "minus",
                        Act::Remove(id.to_owned()),
                        false,
                    ))
                }
            }
        }
        actions
    }
}
