//! Cloud owns the catalog, the current browser owns its installed subset.
//! Only the catalog index crosses this boundary. Opening a lesson still checks access.
use super::*;
use std::collections::BTreeSet;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name=hpChangeInstall)]
    async fn change_install(id: &str, add: bool) -> Result<(), wasm_bindgen::JsValue>;
}

#[derive(Clone)]
pub enum Change {
    Expand(usize),
    Sample(sampler::State),
    Filter(String),
    Category(String),
    Level(String),
    Clear,
    Ask(Option<usize>),
    Install(usize, bool),
}
fn action(change: Change) -> Act {
    Act::Nav(Nav::Market(change))
}

#[derive(Default)]
pub(super) struct Market {
    pub listings: Vec<Path>,
    search: Option<Entity<InputState>>,
    filter: String,
    category: String,
    difficulty: String,
    expanded: Option<usize>,
    pub(super) confirm: Option<usize>,
    pending: Option<usize>,
    failed_install: Option<String>,
    sample: sampler::State,
    pub(super) scroll: ScrollHandle,
}
impl Path {
    fn details(&self) -> market_query::Details<'_> {
        market_query::Details {
            id: &self.id,
            version: &self.version,
            title: &self.title,
            description: &self.description,
            category: &self.category,
            difficulty: &self.difficulty,
            author: &self.author,
            license: &self.license,
            prerequisites: &self.prerequisites,
            tags: &self.tags,
            minutes: self.minutes,
        }
    }
}

impl Workspace {
    pub(super) fn init_market(&mut self, w: &mut Window, cx: &mut Cx) {
        let input = cx.new(|cx| InputState::new(w, cx).placeholder("Search paths"));
        cx.subscribe(&input, |app, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                app.market.scroll.set_offset(Point::default());
            }
            cx.notify()
        })
        .detach();
        self.market.search = Some(input);
    }

    pub(super) fn market_action(&mut self, change: Change, w: &mut Window, cx: &mut Cx) {
        use Change::*;
        let market = &mut self.market;
        let confirmed = market.confirm.take();
        match change {
            Sample(state) => market.sample.apply(state, &market.scroll),
            Expand(i) => market.expanded = (market.expanded != Some(i)).then_some(i),
            Filter(value) => market.filter = value,
            Category(value) => market.category = value,
            Level(value) => market.difficulty = value,
            Clear => {
                market.filter.clear();
                market.difficulty.clear();
                market.category.clear();
                market
                    .search
                    .as_ref()
                    .unwrap()
                    .update(cx, |f, cx| f.set_value("", w, cx));
            }
            Ask(idx) => market.confirm = idx,
            Install(i, add) => {
                if market.pending.is_some() || (!add && confirmed != Some(i)) {
                    return;
                }
                let id = market.listings[i].id.clone();
                market.failed_install = None;
                market.pending = Some(i);
                cx.spawn(async move |this,cx| {
                    let result = change_install(&id,add).await;
                    let _ = this.update(cx, |app,cx| {
                        app.market.pending = None;
                        if result.is_err() {
                            if add { app.market.failed_install = Some(id); }
                            app.notice = "Couldn’t change this library. Check browser storage and try again.".into();
                        } else if app.page == Page::Marketplace {
                            app.notice = if add {"Installed in this browser."} else {"Removed from this browser. Progress and drafts kept."}.into();
                        }
                        cx.notify();
                    });
                }).detach();
            }
        }
        cx.notify();
    }

    fn sample_target(&self, id: &str) -> sampler::Destination {
        use sampler::Destination::*;
        if let Some(i) = self.paths.iter().position(|m| m.id == id) {
            let (course, lesson) = self.stats.front[i].unwrap_or((0, 0));
            return Open(
                self.paths[i].title.clone(),
                Act::Nav(Nav::Open((i, course, lesson))),
            );
        }
        if let Some((i, path)) = self
            .market
            .listings
            .iter()
            .enumerate()
            .find(|(_, m)| m.id == id)
        {
            if let Some(pending) = self.market.pending {
                return Waiting(path.title.clone(), pending == i);
            }
            return Install(
                path.title.clone(),
                action(Change::Install(i, true)),
                self.market.failed_install.as_deref() == Some(id),
            );
        }
        Note("This path isn’t available here. Try another example.".into())
    }

    pub(super) fn market_page(&self, cx: &Cx) -> Div {
        let m = &self.market;
        let compact = viewport().inner() < 560. || viewport().height < layout::COMPACT_HEIGHT;
        let tools = row().child(link(
            cx,
            "Standard reader",
            Act::Nav(Nav::External("/curriculum?marketplace=1")),
        ));
        let search = m.search.as_ref().unwrap();
        let text = market_query::normalize(&search.read(cx).value());
        let unfiltered = text.is_empty()
            && m.category.is_empty()
            && m.difficulty.is_empty()
            && m.filter.is_empty();
        let page = market_view::heading(compact)
            .when(unfiltered, |v| {
                v.child(m.sample.render(
                    cx,
                    self.progress["reduceMotion"] == true,
                    |s| action(Change::Sample(s)),
                    |id| self.sample_target(id),
                ))
            })
            .child(market_view::listings(tools))
            .child(txt(
                if self.paths.is_empty() {
                    "Choose a path to start your library."
                } else {
                    "Removing a path from this browser keeps your progress and drafts."
                },
                ty::BODY,
                colors().soft,
            ))
            .when(!self.notice.is_empty(), |v| {
                v.child(
                    txt(self.notice.clone(), ty::CONTROL, colors().ink)
                        .id("install-status")
                        .role(Role::Status)
                        .aria_label(self.notice.clone()),
                )
            });
        let categories = m
            .listings
            .iter()
            .map(|p| p.category.as_str())
            .filter(|s| !s.is_empty())
            .collect::<BTreeSet<_>>();
        let subject = action_menu(
            cx,
            "market-subject",
            if m.category.is_empty() {
                "Subject".into()
            } else {
                m.category.clone()
            },
            std::iter::once("")
                .chain(categories)
                .map(|name| {
                    (
                        if name.is_empty() {
                            "All subjects"
                        } else {
                            name
                        }
                        .to_owned(),
                        name == m.category,
                        action(Change::Category(name.into())),
                    )
                })
                .collect(),
        );
        let page = market_view::Filters {
            difficulty: &m.difficulty,
            filter: &m.filter,
            level: |s| action(Change::Level(s)),
            select: |s| action(Change::Filter(s)),
            updates: false,
        }
        .render(
            page,
            catalog::search_field(search, "Search paths", layout::ACTION),
            subject,
            cx,
            compact,
        );
        let query = market_query::Search {
            text: &text,
            category: &m.category,
            difficulty: &m.difficulty,
            filter: &m.filter,
        };
        let mut matches = m
            .listings
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let installed = self.paths.iter().position(|path| path.id == p.id);
                let info = p.details();
                if !query.matches(&info, installed.is_some(), false, &text) {
                    return None;
                }
                Some((i, installed, info))
            })
            .collect::<Vec<_>>();
        if !text.is_empty() {
            matches.sort_by_key(|(_, _, info)| !info.exact(&text));
        }
        let columns = viewport().columns(layout::PATH_TILE_MIN, 2);
        let tiles = matches.into_iter().flat_map(|(i, installed, info)| {
            let actions = market_view::Actions {
                pending: m.pending == Some(i),
                confirm: m.confirm == Some(i),
                open: installed.map(|idx| Act::Nav(Nav::Browse(idx))),
                remove: action(Change::Ask(Some(i))),
                commit: action(Change::Install(i, false)),
                cancel: action(Change::Ask(None)),
                install: installed
                    .is_none()
                    .then(|| action(Change::Install(i, true))),
                offline: false,
            }
            .render(&info, cx);
            let tile = market_view::listing(
                &info,
                m.expanded == Some(i),
                compact,
                action(Change::Expand(i)),
                actions,
                cx,
            );
            let example = if info.exact(&text) {
                m.sample
                    .search_example(info.id, cx, self.progress["reduceMotion"] == true, |s| {
                        action(Change::Sample(s))
                    })
            } else {
                None
            };
            market_view::result(tile, example, columns)
        });
        let rows = catalog::tile_rows(tiles, columns);
        if rows.is_empty() {
            page.child(market_view::empty(cx, action(Change::Clear)))
        } else {
            page.children(rows)
        }
    }
}
