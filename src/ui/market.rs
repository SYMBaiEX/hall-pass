use super::*;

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
                "Reinstall a path on this device to pick up your saved progress and drafts.",
            )
        } else {
            (
                "What would you like to learn?",
                if cfg!(target_os = "macos") {
                    "Try a short question in Explore or install a path. Once installed, you can study offline."
                } else {
                    "Choose a path in the Marketplace. Install it once and study offline on this device."
                },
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
                    if cfg!(target_os = "macos") {
                        "Explore paths"
                    } else {
                        "Browse Marketplace"
                    },
                    "arrow-right",
                    Act::Go(Page::Shop),
                    true,
                ))),
        )
    }

    fn sample_target(&self, id: &str) -> sampler::Destination {
        use sampler::Destination::*;
        if let Some(path) = self.lib.modules.iter().find(|m| m.id == id)
            && let Some(lesson) = path
                .ordered()
                .find(|l| !self.p.done(path, l))
                .or_else(|| path.ordered().next())
        {
            return Open(path.title.clone(), Act::Go(Page::Study(path.uid(lesson))));
        }
        if let Some(entry) = self.catalog.entries.iter().find(|m| m.id == id) {
            if let Some(pending) = &self.installing {
                return Waiting(entry.title.clone(), pending == id);
            }
            if entry.package.starts_with("https://") && offline() {
                return Note(format!(
                    "{} · Connect to install. Examples work offline.",
                    entry.title
                ));
            }
            return Install(
                entry.title.clone(),
                Act::Install(entry.sha256.clone()),
                self.failed_install.as_deref() == Some(id),
            );
        }
        Note("This path isn’t in your catalog. Try another example or refresh the listings.".into())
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
                    #[cfg(target_os = "macos")]
                    ("Course workshop".into(), false, Act::OpenWorkshop),
                    #[cfg(target_os = "macos")]
                    ("Save starter JSON…".into(), false, Act::Template),
                    #[cfg(not(target_os = "macos"))]
                    ("New module".into(), false, Act::Template),
                    #[cfg(not(target_os = "ios"))]
                    ("Modules folder".into(), false, Act::OpenFolder),
                ],
            ))
            .child(button(cx, refresh, "refresh-cw", Act::Refresh, false));
        let text = marketplace::normalize(&self.query(cx));
        let unfiltered = text.is_empty()
            && self.category.is_empty()
            && self.difficulty.is_empty()
            && self.filter.is_empty();
        let mut page = market_view::heading(compact)
            .when(cfg!(target_os = "macos") && unfiltered && !short, |v| {
                v.child(txt(
                    "Try a question, then install a path when you’re ready.",
                    ty::BODY,
                    colors().soft,
                ))
            })
            .when(unfiltered, |v| {
                v.child(
                    self.sample
                        .render(cx, self.p.reduce_motion, Act::Sample, |id| {
                            self.sample_target(id)
                        }),
                )
            })
            .when(cfg!(target_os = "macos"), |v| v.child(rule()))
            .child(market_view::listings(tools));
        let local_source = checkout().is_some();
        let included = !local_source
            && self
                .catalog
                .entries
                .iter()
                .any(|e| !e.package.starts_with("https://"));
        let disconnected = !local_source && offline();
        let no_catalog = self.catalog.entries.is_empty();
        let no_library = self.lib.modules.is_empty();
        let caption = if compact {
            if self.refresh && no_catalog {
                "Loading paths…"
            } else if included && self.catalog_error.is_some() {
                "Can’t refresh · included paths still work"
            } else if included {
                "Included paths work offline"
            } else if disconnected {
                "Offline · downloads paused"
            } else if self.catalog_error.is_some() {
                if no_catalog {
                    "Marketplace unavailable"
                } else {
                    "Saved listings · refresh for updates"
                }
            } else if cfg!(target_os = "ios") && local_source {
                "Available offline · choose a path to study"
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
        } else if included && self.catalog_error.is_some() {
            "Couldn’t check for updates. You can still install the included paths offline."
        } else if included {
            "You can install included paths offline. Refresh when connected to check for updates."
        } else if disconnected {
            "Offline mode is on. Downloads are paused."
        } else if self.catalog_error.is_some() {
            if no_catalog {
                "Couldn’t load the Marketplace."
            } else {
                "Showing saved listings. Refresh to check for updates."
            }
        } else if cfg!(target_os = "ios") && local_source {
            "All paths are included in the app. Add a path to your library to study offline."
        } else if local_source {
            "Linked marketplace · Refresh updates the listings. You choose what to install."
        } else if no_library && (!self.p.history.is_empty() || !self.p.active.is_empty()) {
            "Reinstall a path to resume your saved progress on this device."
        } else if no_library {
            "Pick a path to start your library. Once installed, you can study it offline."
        } else {
            "Choose what to keep on this device. Removing a path preserves your progress."
        };
        let status = txt(
            caption,
            if compact { ty::CONTROL } else { ty::BODY },
            colors().soft,
        );
        page = page.child(status);
        if !included && let Some(error) = &self.catalog_error {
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
                "Turn off offline mode to refresh the catalog, or import a module from this device."
            } else {
                "Refresh the catalog to try again, or import a module from this device."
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

        page = market_view::Filters {
            difficulty: &self.difficulty,
            filter: &self.filter,
            level: Act::Level,
            select: Act::Filter,
            updates: true,
        }
        .render(
            page,
            self.find(cx),
            self.subject_menu(cx, true),
            cx,
            compact,
        );
        let mut items = marketplace::browse(
            &self.catalog,
            &self.lib,
            marketplace::Search {
                text: &text,
                category: &self.category,
                difficulty: &self.difficulty,
                filter: &self.filter,
            },
        );
        if cfg!(target_os = "macos") && unfiltered {
            // The four subjects demonstrated above provide clear first steps.
            // Keep the registry order for other paths and all filtered results.
            items.sort_by_key(|item| match item.info.id {
                "org.hallpass.general" => 0,
                "org.hallpass.web" => 1,
                "org.hallpass.cs" => 2,
                "org.hallpass.ai" => 3,
                _ => 4,
            });
        }
        if items.is_empty() {
            return page.child(market_view::empty(cx, Act::ClearFilters));
        }
        let columns = if cfg!(target_os = "macos") && width < 760. {
            1
        } else {
            viewport().columns(layout::PATH_TILE_MIN, 2)
        };
        page.children(library::tile_rows(
            items.iter().flat_map(|item| {
                let id = item.info.id;
                let listing = item
                    .listing
                    .filter(|_| item.installed.is_none() || item.update)
                    .map(|i| &self.catalog.entries[i]);
                let actions = market_view::Actions {
                    pending: self.installing.as_deref() == Some(id),
                    confirm: self.confirm == id,
                    open: item.installed.map(|_| Act::Go(Page::Map(id.into()))),
                    remove: Act::Remove(id.into()),
                    commit: Act::ConfirmRemove(id.into()),
                    cancel: Act::Dismiss,
                    install: listing.map(|l| Act::Install(l.sha256.clone())),
                    offline: listing
                        .is_some_and(|l| l.package.starts_with("https://") && offline()),
                }
                .render(&item.info, cx);
                let tile = market_view::listing(
                    &item.info,
                    self.expanded_listing.as_deref() == Some(id),
                    compact,
                    Act::Details(id.into()),
                    actions,
                    cx,
                );
                let example = if item.info.exact(&text) {
                    self.sample
                        .search_example(id, cx, self.p.reduce_motion, Act::Sample)
                } else {
                    None
                };
                market_view::result(tile, example, columns)
            }),
            columns,
        ))
    }
}
