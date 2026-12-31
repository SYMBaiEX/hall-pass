//! Shared GPUI library, including the path grid, syllabus, filters and paging.
//! Hosts provide progress, links and content metadata, never a second layout.
#[cfg(target_family = "wasm")]
use super::Path as Module;
use super::*;
use std::collections::BTreeSet;
#[path = "catalog_index.rs"]
mod index;
pub use index::*;

pub(super) trait Progress {
    fn done(&self, module: &Module, lesson: &Lesson) -> bool;
    fn started(&self, module: &Module, lesson: &Lesson) -> bool;
    fn saved(&self, _module: &Module, _lesson: &Lesson) -> bool {
        false
    }
    fn prerequisite(&self, module: &Module, lesson: &Lesson) -> Option<&Lesson>;
}

#[derive(Clone)]
pub enum Change {
    Kind(Kind),
    Status(Status),
    Category(String),
    Results(usize),
    Clear,
    PracticeFilter(String),
    ShowPrerequisite(Option<String>),
}
pub(super) enum Destination<'a> {
    Plan,
    Paths,
    Marketplace,
    SearchCourses(String),
    Browse(&'a Module),
    Syllabus(&'a Module, &'a Course),
    Study(&'a Module, &'a Lesson),
}
pub(super) trait Host {
    fn destination(&self, target: Destination<'_>) -> Act;
    fn back_link(&self, cx: &Cx, path: Option<&Module>) -> Stateful<Div>;
    fn link_to_path(&self) -> bool;
    fn exercise(&self, lesson: &Lesson) -> (&'static str, usize);
    #[cfg(target_os = "macos")]
    fn current_path(&self) -> Option<String>;
}
#[cfg(target_family = "wasm")]
#[derive(Default)]
pub(super) struct Filters {
    pub selection: Selection,
    pub explained_lock: Option<String>,
    pub category: String,
    pub exercise: String,
    pub queue_order: Vec<(usize, usize, usize)>,
    pub queue_origin: Option<(usize, usize, usize)>,
    pub scroll: ScrollHandle,
}

pub(super) struct Paging<'a> {
    pub noun: &'a str,
    pub filters: Option<Div>,
}
pub(super) struct View<'a, P> {
    pub host: &'a dyn Host,
    pub progress: P,
    pub modules: &'a [Module],
    pub index: &'a Index,
    pub search: &'a Entity<InputState>,
    pub category: &'a str,
    pub selection: Selection,
    pub scoped: Option<&'a str>,
}

fn lessons(m: &Module) -> Vec<&Lesson> {
    m.courses
        .iter()
        .flat_map(|c| &c.chapters)
        .flat_map(|c| &c.lessons)
        .collect()
}
const PER_PAGE: usize = 8;
pub(super) const COMPACT_CONTROL: f32 = 30.;
const COMPACT_ROW_ICON: f32 = 28.;

fn clear_results(searching: bool, filtering: bool) -> Option<(&'static str, &'static str)> {
    match (searching, filtering) {
        (true, true) => Some((
            "Clear search and filters",
            "Try another search or clear the search and filters.",
        )),
        (true, false) => Some(("Clear search", "Try another topic or clear your search.")),
        (false, true) => Some(("Clear filters", "Choose another filter or clear filters.")),
        (false, false) => None,
    }
}

pub(super) fn back(cx: &Cx, label: &str, action: Act) -> Stateful<Div> {
    let control = tap(cx, label.to_owned(), action);
    #[cfg(feature = "visual-tests")]
    let control = smoke::companion::probe(control, "Catalog breadcrumb");
    control
        .flex()
        .items_center()
        .self_start()
        .max_w_full()
        .gap(px(space::XS))
        .child(icon("arrow-left", mark::SMALL, colors().soft))
        .text_color(rgb(colors().soft))
        .text_size(px(ty::CONTROL as f32))
        .hover(|s| s.text_color(rgb(colors().accent)))
        .child(div().min_w_0().truncate().child(label.to_owned()))
}

// Each tile has a real width before GPUI measures its text. In particular,
// flex-basis:0 on a multiline description can lose its intrinsic height.
pub(super) fn tile_rows(
    tiles: impl IntoIterator<Item = Stateful<Div>>,
    columns: usize,
) -> Vec<Div> {
    tile_rows_with_gap(tiles, columns, space::MD)
}
fn tile_rows_with_gap(
    tiles: impl IntoIterator<Item = Stateful<Div>>,
    columns: usize,
    base_gap: f32,
) -> Vec<Div> {
    let gap = look().space(base_gap);
    let width = (viewport().inner() - gap * (columns - 1) as f32) / columns as f32;
    let mut tiles = tiles.into_iter().peekable();
    let mut rows = Vec::new();
    while tiles.peek().is_some() {
        let strip = div()
            .flex()
            .items_stretch()
            .gap(px(gap))
            .children(tiles.by_ref().take(columns).map(|t| t.w(px(width))));
        #[cfg(feature = "visual-tests")]
        let strip =
            strip.on_children_prepainted(|tiles, _, _| smoke::resize::remember_tiles(tiles));
        rows.push(strip);
    }
    rows
}
pub(super) fn intro(heading: &str, subtitle: &str) -> Div {
    col()
        .gap(px(space::XS))
        .child(
            title(heading.to_owned(), ty::PAGE)
                .min_w_0()
                .line_clamp(2)
                .text_ellipsis(),
        )
        .child(
            txt(subtitle.to_owned(), ty::READING, colors().soft)
                .max_w(px(layout::SUMMARY_WIDTH))
                .line_clamp(2)
                .text_ellipsis(),
        )
}
fn compact_catalog() -> bool {
    viewport().inner() < 700. || viewport().height < layout::COMPACT_HEIGHT
}
pub(super) fn compact_practice_queue() -> bool {
    viewport().height < 600. && viewport().inner() >= 430.
}
fn detail_title(text: String, compact: bool) -> Div {
    let heading = title(text, if compact { ty::SECTION } else { ty::PAGE })
        .min_w_0()
        .line_clamp(2)
        .text_ellipsis();
    if compact {
        heading.line_height(relative(1.12))
    } else {
        heading
    }
}
fn detail_copy(text: String, compact: bool, lines: usize) -> Div {
    let copy = txt(
        text,
        if compact { ty::CONTROL } else { ty::BODY },
        colors().soft,
    )
    .min_w_0()
    .max_w(px(layout::SUMMARY_WIDTH))
    .line_clamp(lines)
    .text_ellipsis();
    if compact {
        copy.line_height(relative(1.3))
    } else {
        copy
    }
}
fn detail_meta(text: String, compact: bool) -> Div {
    let line = txt(
        text,
        if compact { ty::META } else { ty::CONTROL },
        colors().soft,
    )
    .min_w_0();
    if compact {
        line.truncate().line_height(relative(1.15))
    } else {
        line
    }
}
pub(super) fn search_field(search: &Entity<InputState>, label: &'static str, height: f32) -> Div {
    div().child(
        row()
            .items_center()
            .gap(px(space::XS))
            .bg(material::fill(Level::Well))
            .border_1()
            .border_color(rgb(colors().strong_edge))
            .id("search-field")
            .hover(|v| v.border_color(rgb(colors().selected_edge)))
            .in_focus(|v| v.border_color(rgb(colors().accent)))
            .px(px(space::SM))
            .rounded(px(look().corner(radius::CONTROL)))
            .h(px(height))
            .child(icon("search", mark::MEDIUM, colors().soft))
            .child(
                Input::new(search)
                    .appearance(false)
                    .cleanable(true)
                    .aria_label(label),
            ),
    )
}

fn course_kind_menu(cx: &Cx, kinds: [(Kind, &'static str); 3], selected: Kind) -> Div {
    let label = kinds.iter().find(|(kind, _)| *kind == selected).unwrap().1;
    div().child(action_menu(
        cx,
        "course-kinds",
        label.into(),
        kinds
            .into_iter()
            .map(|(kind, name)| (name.to_owned(), kind == selected, Change::Kind(kind).into()))
            .collect(),
    ))
}

impl<P: Progress> View<'_, P> {
    fn query(&self, cx: &Cx) -> String {
        self.search.read(cx).value().trim().to_lowercase()
    }
    fn results(&self, cx: &Cx) -> Vec<Match<'_>> {
        let query = self.query(cx);
        let results = self.index.search(
            self.modules,
            &self.progress,
            &query,
            self.scoped.unwrap_or(self.category),
            self.selection,
        );
        #[cfg(target_os = "macos")]
        if query.is_empty() {
            let current = self.host.current_path();
            let mut ordered = results;
            ordered.sort_by_cached_key(|r| {
                (
                    current.as_deref() != Some(r.path.id.as_str()),
                    self.modules.iter().position(|m| m.id == r.path.id).unwrap(),
                    r.index,
                )
            });
            return ordered;
        }
        results
    }
    pub fn paths(&self, cx: &Cx) -> Div {
        let q = self.query(cx);
        let saved = cfg!(target_os = "macos") && self.selection.status == Status::Saved;
        // A path can be underway even when the last course studied is
        // complete. Bookmarks, in contrast, match individual lessons.
        let results = if cfg!(target_os = "macos") && self.selection.status == Status::Started {
            self.index
                .search(self.modules, &self.progress, &q, "", Selection::default())
        } else {
            self.results(cx)
        };
        let compact = compact_catalog();
        let mut paths = Vec::new();
        let modules = self.modules.iter().collect::<Vec<_>>();
        #[cfg(target_os = "macos")]
        let (modules, current_path) = {
            let mut modules = modules;
            let current = self.host.current_path();
            if q.is_empty() {
                modules.sort_by_key(|m| current.as_deref() != Some(m.id.as_str()));
            }
            (modules, current)
        };
        for m in modules {
            let hits = results
                .iter()
                .filter(|r| r.path.id == m.id)
                .collect::<Vec<_>>();
            let Some(first) = hits.first() else { continue };
            let path = lessons(m);
            let n = path.iter().filter(|l| self.progress.done(m, l)).count();
            let complete = n == path.len();
            #[cfg(target_os = "macos")]
            if self.selection.status == Status::Started
                && (complete || (n == 0 && !path.iter().any(|l| self.progress.started(m, l))))
            {
                continue;
            }
            #[cfg(target_os = "macos")]
            let current = q.is_empty() && current_path.as_deref() == Some(m.id.as_str());
            #[cfg(not(target_os = "macos"))]
            let current = false;
            let count_projects = m.courses.iter().filter(|c| c.project).count();
            let details = if saved {
                count(hits.len(), "bookmarked lesson", "bookmarked lessons")
            } else if q.is_empty() {
                format!(
                    "{}  ·  {}  ·  {}",
                    count(m.courses.len() - count_projects, "course", "courses"),
                    count(count_projects, "project", "projects"),
                    count(path.len(), "lesson", "lessons")
                )
            } else {
                format!(
                    "{}  ·  {}",
                    count(hits.len(), "match", "matches"),
                    first.hit.map_or(&first.course.title, |l| &l.title)
                )
            };
            let label = if saved {
                "View bookmarks"
            } else if complete {
                "Review"
            } else if n > 0 {
                "Continue"
            } else if cfg!(target_os = "macos") {
                "View path"
            } else {
                "Explore"
            };
            let (symbol, color) = emblem(&m.id);
            let art_width = if compact {
                88.
            } else if cfg!(target_os = "macos") {
                120.
            } else {
                104.
            };
            let tile = tap(
                cx,
                format!("{label} {} · {details}", m.title),
                self.host.destination(Destination::Browse(m)),
            )
            .flex()
            .flex_col()
            .min_w_0()
            .justify_between()
            .gap(px(look().space(if compact {
                space::XS
            } else {
                space::SM
            })))
            .bg(material::fill(
                if current || (!cfg!(target_os = "macos") && n > 0 && !complete) {
                    Level::Selected
                } else {
                    Level::Panel
                },
            ))
            .border_1()
            .shadow(material::contact())
            .border_color(rgb(mix(colors().edge, color, 12)))
            .when(current, |v| {
                v.border_1().border_color(rgb(colors().selected_edge))
            })
            .rounded(px(look().corner(radius::CARD)))
            .hover(move |h| {
                h.border_color(rgb(color))
                    .bg(rgb(mix(colors().hover, color, 8)))
            })
            .px(px(look().space(if compact {
                space::SM
            } else {
                space::MD
            })))
            .py(px(look().space(if compact {
                space::XS
            } else {
                space::SM
            })))
            .child(
                row()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::TINY))
                            .child({
                                let heading = title(
                                    m.title.clone(),
                                    if compact {
                                        ty::SMALL_TITLE
                                    } else {
                                        ty::ROW_TITLE
                                    },
                                )
                                .min_w_0()
                                .truncate();
                                if compact {
                                    heading.line_height(relative(1.12))
                                } else {
                                    heading
                                }
                            })
                            .child({
                                let details = if current {
                                    format!("Current path · {details}")
                                } else {
                                    details
                                };
                                let meta =
                                    txt(details, ty::META, colors().soft).min_w_0().truncate();
                                if compact {
                                    meta.line_height(relative(1.15))
                                } else {
                                    meta
                                }
                            }),
                    )
                    .when(look().modern(), |v| {
                        v.child(artwork::subject(&m.id, art_width))
                    })
                    .when(!look().modern(), |v| {
                        v.child(icon(symbol, mark::PATH, color))
                    }),
            )
            .child(
                row()
                    .justify_between()
                    .gap(px(if compact { space::SM } else { space::MD }))
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::XS))
                            .when(n > 0 && !saved, |v| {
                                v.child(
                                    txt(
                                        format!("{}% complete", n * 100 / path.len()),
                                        ty::META,
                                        if complete {
                                            colors().green
                                        } else {
                                            colors().soft
                                        },
                                    )
                                    .flex_none(),
                                )
                                .child(div().flex_1().min_w_0().child(bar(n, path.len(), true)))
                            })
                            .when(n == 0 || saved, |v| {
                                v.child(
                                    txt(
                                        if saved {
                                            first
                                                .hit
                                                .map_or(&first.course.title, |l| &l.title)
                                                .clone()
                                        } else if q.is_empty() {
                                            format!("Start with {}", m.courses[0].title)
                                        } else {
                                            m.difficulty.clone()
                                        },
                                        ty::META,
                                        colors().soft,
                                    )
                                    .min_w_0()
                                    .flex_1()
                                    .truncate(),
                                )
                            }),
                    )
                    .child(if cfg!(target_os = "macos") {
                        row()
                            .gap(px(space::XS))
                            .flex_none()
                            .child(txt(label, ty::CONTROL, colors().ink))
                            .child(icon("arrow-right", mark::SMALL, colors().soft))
                    } else {
                        tag("arrow-right", label, colors().accent).flex_none()
                    }),
            );
            #[cfg(all(target_os = "macos", feature = "visual-tests"))]
            let tile = if saved && paths.is_empty() {
                smoke::companion::probe(tile, "bookmarked-path")
            } else {
                tile
            };
            paths.push(tile)
        }
        let mut page = col()
            .gap(px(look().space(if compact {
                space::SM
            } else {
                space::MD
            })))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .child(title(
                        if cfg!(target_os = "macos") {
                            "My paths"
                        } else {
                            "Learning paths"
                        },
                        if compact { ty::SECTION } else { ty::PAGE },
                    ))
                    .child(button(
                        cx,
                        "Study plan",
                        "route",
                        self.host.destination(Destination::Plan),
                        false,
                    )),
            )
            .child(
                row()
                    .gap(px(if compact { space::SM } else { space::MD }))
                    .child(
                        search_field(
                            self.search,
                            "Search paths",
                            if compact {
                                layout::ACTION
                            } else {
                                layout::SEARCH
                            },
                        )
                        .min_w_0()
                        .flex_1(),
                    )
                    .child(
                        link(
                            cx,
                            if q.is_empty() {
                                "All courses"
                            } else {
                                "Matching courses"
                            },
                            self.host.destination(Destination::SearchCourses(q)),
                        )
                        .flex_none(),
                    ),
            );
        #[cfg(target_os = "macos")]
        {
            let options = [
                (Status::All, "All paths"),
                (Status::Started, "In progress"),
                (Status::Saved, "Bookmarked"),
            ];
            page = page.child(mac::kit::segments(
                cx,
                "path-filter",
                options
                    .into_iter()
                    .map(|(value, name)| {
                        (
                            name,
                            name.to_owned(),
                            self.selection.status == value,
                            Change::Status(value).into(),
                        )
                    })
                    .collect(),
            ));
        }
        if paths.is_empty() {
            page = page.child(self.no_matches(cx, "paths"));
        }
        let grid = tile_rows_with_gap(
            paths,
            viewport().columns(
                layout::PATH_TILE_MIN,
                if cfg!(target_os = "macos") { 3 } else { 2 },
            ),
            if compact { space::SM } else { space::MD },
        );
        #[cfg(target_os = "macos")]
        let grid = grid.into_iter().enumerate().map(|(row, strip)| {
            mac::motion::settle(
                (
                    SharedString::from(format!("paths-{}", self.selection.status as usize)),
                    row,
                ),
                row,
                strip,
            )
        });
        page.children(grid)
    }

    pub fn map(&self, id: &str, cx: &Cx) -> Div {
        let Some(m) = self.modules.iter().find(|m| m.id == id) else {
            return self.paths(cx);
        };
        let lessons = lessons(m);
        let done = lessons.iter().filter(|l| self.progress.done(m, l)).count();
        let next = lessons
            .iter()
            .find(|l| !self.progress.done(m, l))
            .unwrap_or(&lessons[0]);
        let required = if cfg!(target_os = "macos") {
            self.progress.prerequisite(m, next)
        } else {
            None
        };
        let action = if required.is_some() {
            "Go to prerequisite"
        } else if done == lessons.len() {
            "Review path"
        } else if done > 0 || self.progress.started(m, next) {
            "Continue path"
        } else {
            "Start path"
        };
        let compact = compact_catalog();
        let mut heading = col()
            .when(cfg!(target_os = "macos"), |v| {
                material::surface(v, Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .p(px(look().space(space::MD)))
            })
            .gap(px(if compact { space::XXS } else { space::SM }))
            .child(self.host.back_link(cx, None))
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .flex_wrap()
                    .child(detail_title(m.title.clone(), compact).flex_1())
                    .child({
                        let action_button = button(
                            cx,
                            action,
                            "play",
                            self.host
                                .destination(Destination::Study(m, required.unwrap_or(next))),
                            true,
                        )
                        .flex_none();
                        if compact {
                            action_button.h(px(if cfg!(target_os = "macos") {
                                34.
                            } else {
                                COMPACT_CONTROL
                            }))
                        } else {
                            action_button
                        }
                    }),
            )
            .child({
                let metadata = if cfg!(target_os = "macos") {
                    format!(
                        "{done} of {} lessons completed · {} estimated study time",
                        lessons.len(),
                        market_view::duration_label(m.minutes)
                    )
                } else if compact {
                    format!(
                        "{done}/{} lessons · {} min · {}",
                        lessons.len(),
                        m.minutes,
                        m.difficulty
                    )
                } else {
                    format!(
                        "{done} of {} lessons  ·  {} min  ·  {}  ·  {}  ·  v{}",
                        lessons.len(),
                        m.minutes,
                        m.difficulty,
                        m.author,
                        m.version
                    )
                };
                detail_meta(metadata, compact)
            })
            .child(detail_copy(
                m.description.clone(),
                compact,
                if compact && viewport().height < 500. {
                    1
                } else {
                    2
                },
            ));
        #[cfg(target_os = "macos")]
        {
            heading = heading.child(mac::kit::progress(
                "path-progress",
                m.title.clone(),
                done,
                lessons.len(),
                colors().green,
            ));
        }
        #[cfg(target_os = "macos")]
        if done < lessons.len() {
            heading = heading.child(detail_meta(
                if let Some(step) = required {
                    format!("Complete {} first", step.title)
                } else {
                    format!("Next lesson: {}", next.title)
                },
                compact,
            ));
        }
        if !m.prerequisites.is_empty() {
            heading = heading.child(detail_meta(
                format!("Prerequisites   {}", m.prerequisites.join(" · ")),
                compact,
            ))
        }
        col()
            .gap(px(look().space(if compact {
                space::SM
            } else {
                space::LG
            })))
            .child(heading)
            .child(self.catalog_list(cx, true))
    }

    pub fn courses(&self, cx: &Cx) -> Div {
        let compact = compact_catalog();
        col()
            .gap(px(look().space(if compact {
                space::TINY
            } else {
                space::MD
            })))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .child(title(
                        if cfg!(target_os = "macos") {
                            "My courses"
                        } else {
                            "Courses"
                        },
                        if compact { ty::SECTION } else { ty::PAGE },
                    ))
                    .child(link(
                        cx,
                        "Explore paths",
                        self.host.destination(Destination::Paths),
                    )),
            )
            .child(self.catalog_list(cx, false))
    }
    fn no_matches(&self, cx: &Cx, noun: &str) -> Div {
        let searching = !self.query(cx).is_empty();
        let filtering = self.selection.kind != Kind::All
            || self.selection.status != Status::All
            || (self.scoped.is_none() && !self.category.is_empty());
        let clear = clear_results(searching, filtering);
        let heading = if clear.is_some() {
            format!("No matching {noun}")
        } else {
            format!("No {noun} available")
        };
        let detail = match clear {
            Some((_, detail)) => detail,
            None if self.scoped.is_some() => "Browse your other installed paths.",
            None => "Explore to find another path to install.",
        };
        #[cfg(target_os = "macos")]
        let (heading, detail) = match (noun, searching, self.selection.status) {
            ("paths", false, Status::Saved) => (
                "No bookmarks yet".to_owned(),
                "Select Bookmark in a lesson to find its path here.",
            ),
            ("paths", false, Status::Started) => (
                "No paths in progress".to_owned(),
                "Open a lesson from All paths to get started.",
            ),
            _ => (heading, detail),
        };
        card()
            .gap(px(space::SM))
            .p(px(space::LG))
            .child(title(heading, ty::ROW_TITLE))
            .child(txt(detail, ty::BODY, colors().soft))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .when_some(clear, |v, (label, _)| {
                        let clear = button(cx, label, "rotate-ccw", Change::Clear.into(), false);
                        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                        let clear = smoke::companion::probe(clear, label);
                        v.child(clear)
                    })
                    .when(clear.is_none() && self.scoped.is_some(), |v| {
                        v.child(link(
                            cx,
                            "My paths",
                            self.host.destination(Destination::Paths),
                        ))
                    })
                    .when(clear.is_none() && self.scoped.is_none(), |v| {
                        v.child(link(
                            cx,
                            "Explore",
                            self.host.destination(Destination::Marketplace),
                        ))
                    }),
            )
    }
    fn catalog_list(&self, cx: &Cx, scoped: bool) -> Div {
        let results = self.results(cx);
        let query_empty = self.query(cx).is_empty();
        #[cfg(target_os = "macos")]
        let preferred = self.host.current_path();
        #[cfg(not(target_os = "macos"))]
        let preferred: Option<String> = None;
        let saved = cfg!(target_os = "macos") && self.selection.status == Status::Saved;
        let mut seen = BTreeSet::new();
        let rows = results
            .iter()
            .filter(|r| saved || seen.insert((r.path.id.as_str(), r.course.id.as_str())))
            .collect::<Vec<_>>();
        let selected = self.selection;
        let all = rows.len();
        let compact = compact_catalog();
        let mut controls = row()
            .flex_wrap()
            .gap(px(if compact { space::TINY } else { space::XS }));
        if !scoped {
            let mut items = vec![(
                "All paths".into(),
                self.category.is_empty(),
                Change::Category(String::new()).into(),
            )];
            let mut label = "All paths".to_owned();
            for m in self.modules {
                let active = m.id == self.category;
                if active {
                    label = m.title.clone();
                }
                items.push((
                    m.title.clone(),
                    active,
                    Change::Category(m.id.clone()).into(),
                ));
            }
            controls = controls.child(action_menu(cx, "course-paths", label, items));
        }
        let statuses = [
            (Status::All, "All progress"),
            (Status::New, "Not started"),
            (Status::Started, "In progress"),
            (Status::Complete, "Completed"),
            #[cfg(not(target_family = "wasm"))]
            (Status::Saved, "Bookmarked"),
        ];
        let label = statuses
            .iter()
            .find(|(status, _)| *status == selected.status)
            .unwrap()
            .1;
        controls = controls.child(action_menu(
            cx,
            "course-progress",
            label.into(),
            statuses
                .into_iter()
                .map(|(status, name)| {
                    (
                        name.to_owned(),
                        status == selected.status,
                        Change::Status(status).into(),
                    )
                })
                .collect(),
        ));
        let kinds = [
            (Kind::All, "All types"),
            (Kind::Courses, "Courses"),
            (Kind::Projects, "Projects"),
        ];
        #[cfg(target_os = "macos")]
        let kinds = if viewport().inner() >= 980. {
            mac::kit::segments(
                cx,
                "course-types",
                kinds
                    .into_iter()
                    .map(|(kind, label)| {
                        (
                            label,
                            label.to_owned(),
                            selected.kind == kind,
                            Change::Kind(kind).into(),
                        )
                    })
                    .collect(),
            )
        } else {
            course_kind_menu(cx, kinds, selected.kind)
        };
        #[cfg(not(target_os = "macos"))]
        let kinds = if viewport().inner() < 890. {
            course_kind_menu(cx, kinds, selected.kind)
        } else {
            row()
                .gap(px(space::TINY))
                .children(kinds.into_iter().map(|(kind, name)| {
                    chip(
                        cx,
                        if kind == Kind::All { "All" } else { name },
                        kind == selected.kind,
                        Change::Kind(kind).into(),
                    )
                }))
        };
        let clear = selected.kind != Kind::All
            || selected.status != Status::All
            || !self.category.is_empty()
            || !self.query(cx).is_empty();
        let search = search_field(
            self.search,
            "Search courses and lessons",
            if compact {
                COMPACT_CONTROL
            } else {
                layout::SEARCH
            },
        );
        let mut page_view = col().gap(px(look().space(if compact {
            space::TINY
        } else {
            space::SM
        })));
        let inline_controls = viewport().inner() >= (if compact { 740. } else { 890. });
        if inline_controls {
            page_view = page_view.child(
                row()
                    .gap(px(if compact { space::XS } else { space::MD }))
                    .child(search.flex_1().min_w_0())
                    .child(controls)
                    .child(kinds),
            )
        } else {
            page_view = page_view.child(search).child(
                row()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .flex_wrap()
                    .justify_between()
                    .child(controls)
                    .child(kinds),
            )
        }
        if all == 0 {
            return page_view.child(self.no_matches(cx, "courses"));
        }
        self.page_of(
            cx,
            all,
            clear,
            page_view,
            Paging {
                noun: if saved { "bookmarks" } else { "results" },
                filters: None,
            },
            |slice| {
                let grouped = cfg!(target_os = "macos") && !scoped && query_empty;
                let mut list = col().gap(px(look().space(space::SM)));
                let mut group = None;
                let mut panel = card().overflow_hidden();
                for (i, r) in rows[slice].iter().copied().enumerate() {
                    if grouped && group != Some(r.path.id.as_str()) {
                        if group.is_some() {
                            list = list.child(panel);
                            panel = card().overflow_hidden();
                        }
                        group = Some(r.path.id.as_str());
                        let current = preferred.as_deref() == group;
                        panel = panel.child(
                            row()
                                .gap(px(space::SM))
                                .bg(material::fill(Level::Tile))
                                .px(px(look().space(space::MD)))
                                .py(px(space::XS))
                                .when(viewport().inner() >= 560., |v| {
                                    v.child(artwork::subject(&r.path.id, 64.))
                                })
                                .child(
                                    title(r.path.title.clone(), ty::ROW_TITLE)
                                        .min_w_0()
                                        .flex_1(),
                                )
                                .when(current, |v| {
                                    v.child(tag("route", "Current path", colors().soft))
                                }),
                        );
                    }
                    if i > 0 || grouped {
                        panel = panel.child(rule());
                    }
                    let course = self.course_row(cx, r, scoped, preferred.as_deref(), query_empty);
                    #[cfg(target_os = "macos")]
                    let course = mac::motion::settle(
                        (
                            SharedString::from(format!(
                                "courses-{}-{}-{}",
                                selected.status as usize, selected.kind as usize, selected.page
                            )),
                            i,
                        ),
                        i,
                        course,
                    );
                    panel = panel.child(course);
                }
                if grouped { list.child(panel) } else { panel }
            },
        )
    }
    pub fn page_of(
        &self,
        cx: &Cx,
        all: usize,
        clear: bool,
        mut page_view: Div,
        paging: Paging<'_>,
        render: impl FnOnce(std::ops::Range<usize>) -> Div,
    ) -> Div {
        let selected = self.selection;
        let pages = all.div_ceil(PER_PAGE);
        let page = selected.page.min(pages.saturating_sub(1));
        let start = page * PER_PAGE;
        let end = (start + PER_PAGE).min(all);
        let compact = compact_catalog();
        let numbered =
            cfg!(target_os = "macos") && viewport().inner() >= 820. && paging.filters.is_none();
        let pager = || {
            #[cfg(target_os = "macos")]
            if numbered {
                return mac::kit::pages(cx, page, pages);
            }
            row()
                .items_center()
                .gap(px(if compact { space::TINY } else { space::XS }))
                .when(page > 0, |v| {
                    let previous = button(
                        cx,
                        "",
                        "chevron-left",
                        Change::Results(page.saturating_sub(1)).into(),
                        false,
                    )
                    .aria_label("Previous page");
                    v.child(if compact {
                        previous.w(px(COMPACT_CONTROL)).h(px(COMPACT_CONTROL))
                    } else {
                        previous
                    })
                })
                .child(action_menu(
                    cx,
                    "course-pages",
                    if compact {
                        format!("{}/{}", page + 1, pages)
                    } else {
                        format!("Page {} of {pages}", page + 1)
                    },
                    (0..pages)
                        .map(|n| {
                            (
                                format!(
                                    "{} – {}  ·  Page {}",
                                    n * PER_PAGE + 1,
                                    ((n + 1) * PER_PAGE).min(all),
                                    n + 1
                                ),
                                page == n,
                                Change::Results(n).into(),
                            )
                        })
                        .collect(),
                ))
                .when(page + 1 < pages, |v| {
                    let next = button(
                        cx,
                        "",
                        "chevron-right",
                        Change::Results(page + 1).into(),
                        false,
                    )
                    .aria_label("Next page");
                    v.child(if compact {
                        next.w(px(COMPACT_CONTROL)).h(px(COMPACT_CONTROL))
                    } else {
                        next
                    })
                })
        };
        let result_count = row()
            .items_center()
            .gap(px(if compact { space::XS } else { space::SM }))
            .child(txt(
                if compact {
                    format!("{}–{end} of {all}", start + 1)
                } else {
                    format!("{}–{end} of {all} {}", start + 1, paging.noun)
                },
                if compact { ty::META } else { ty::CONTROL },
                colors().soft,
            ))
            .when(clear, |v| {
                let clear_button = button(
                    cx,
                    if compact { "" } else { "Clear" },
                    "x",
                    Change::Clear.into(),
                    false,
                )
                .aria_label("Clear filters");
                v.child(if compact {
                    clear_button.w(px(COMPACT_CONTROL)).h(px(COMPACT_CONTROL))
                } else {
                    clear_button
                })
            });
        let summary = if let Some(filters) = paging.filters {
            row()
                .pt(px(2.))
                .items_center()
                .gap(px(space::XS))
                .justify_between()
                .flex_wrap()
                .child(filters)
                .child(
                    row()
                        .items_center()
                        .gap(px(space::XS))
                        .child(result_count)
                        .when(pages > 1, |v| v.child(pager())),
                )
        } else {
            row()
                .items_center()
                .gap(px(if compact { space::XS } else { space::SM }))
                .justify_between()
                .flex_wrap()
                .child(result_count)
                .when(pages > 1, |v| v.child(pager()))
        };
        page_view = page_view.child(summary);
        page_view
            .child(render(start..end))
            .when(pages > 1 && !compact && !numbered, |v| {
                v.child(
                    row()
                        .justify_end()
                        .when(page > 0, |v| {
                            v.child(link(cx, "Previous page", Change::Results(page - 1).into()))
                        })
                        .gap(px(space::MD))
                        .when(page + 1 < pages, |v| {
                            v.child(button(
                                cx,
                                "Next page",
                                "arrow-right",
                                Change::Results(page + 1).into(),
                                false,
                            ))
                        }),
                )
            })
    }
    fn course_row(
        &self,
        cx: &Cx,
        r: &Match<'_>,
        scoped: bool,
        preferred: Option<&str>,
        query_empty: bool,
    ) -> Div {
        let (m, c) = (r.path, r.course);
        #[cfg(target_os = "macos")]
        if self.selection.status == Status::Saved
            && let Some(lesson) = r.hit
        {
            let locked = self.progress.prerequisite(m, lesson).is_some();
            let action = if locked {
                Destination::Syllabus(m, c)
            } else {
                Destination::Study(m, lesson)
            };
            let verb = if locked {
                "View prerequisite"
            } else {
                "Open lesson"
            };
            let control = tap(
                cx,
                format!("{verb} · {} · {}", lesson.title, c.title),
                self.host.destination(action),
            )
            .flex()
            .items_center()
            .gap(px(space::SM))
            .w_full()
            .px(px(space::MD))
            .py(px(space::SM))
            .hover(|v| v.bg(rgb(colors().hover)))
            .child(icon(
                if locked { "lock" } else { "book-open" },
                mark::MEDIUM,
                colors().soft,
            ))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(title(lesson.title.clone(), ty::SMALL_TITLE))
                    .child(txt(c.title.clone(), ty::META, colors().soft)),
            )
            .when(!compact_catalog(), |v| {
                v.child(txt(verb, ty::CONTROL, colors().soft))
            })
            .child(icon("chevron-right", mark::SMALL, colors().soft));
            return div().child(control);
        }
        let (symbol, color) = emblem(&m.id);
        let compact = compact_catalog();
        let dense_progress = compact && viewport().inner() < 740.;
        let context = if scoped || (cfg!(target_os = "macos") && query_empty) {
            &c.section
        } else {
            &m.title
        };
        let separator = if compact { " · " } else { "  ·  " };
        let info = if cfg!(target_os = "macos") && viewport().inner() > 420. {
            let kind = course_kind(&m.id, &c.id, c.project);
            let lessons = count(r.total, "lesson", "lessons");
            if context.eq_ignore_ascii_case(kind)
                || c.title
                    .get(..kind.len())
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(kind))
            {
                format!("{context}{separator}{lessons}")
            } else {
                format!("{context}{separator}{kind}{separator}{lessons}")
            }
        } else if cfg!(target_os = "macos") {
            format!(
                "{} of {}{separator}{context}{separator}{}{separator}{}",
                r.index + 1,
                m.courses.len(),
                course_kind(&m.id, &c.id, c.project),
                count(r.total, "lesson", "lessons")
            )
        } else {
            format!(
                "{context}{separator}{}{separator}{}",
                course_kind(&m.id, &c.id, c.project),
                count(r.total, "lesson", "lessons")
            )
        };
        let syllabus = self.host.destination(Destination::Syllabus(m, c));
        let next = r.hit.unwrap_or(r.next);
        let locked = self.progress.prerequisite(m, next).is_some();
        let action = if locked {
            "Locked"
        } else if r.hit.is_some() {
            "Open lesson"
        } else if r.completed == r.total {
            "Review"
        } else if r.started {
            "Continue"
        } else {
            "Start"
        };
        let heading = row()
            .gap(px(space::XS))
            .min_w_0()
            .child({
                let heading = title(c.title.clone(), ty::SMALL_TITLE).min_w_0().truncate();
                if compact {
                    heading.line_height(relative(1.12))
                } else {
                    heading
                }
            })
            .child(icon("chevron-right", mark::SMALL, colors().soft));
        let mut details = col()
            .min_w_0()
            .flex_1()
            .gap(px(if compact { space::XXS } else { space::TINY }))
            .child(heading)
            .child({
                let info_line = txt(info.clone(), ty::META, colors().soft)
                    .min_w_0()
                    .truncate();
                if compact {
                    info_line.line_height(relative(1.15))
                } else {
                    info_line
                }
            });
        if let Some(l) = r.hit {
            let mut lesson = row().items_center().gap(px(space::XS)).min_w_0().child(
                txt(
                    format!("Lesson  ·  {}", l.title),
                    ty::CONTROL,
                    colors().accent,
                )
                .min_w_0()
                .truncate(),
            );
            if r.lesson_hit_count > 1 {
                lesson = lesson.child(
                    txt(
                        format!("+{} more", r.lesson_hit_count - 1),
                        ty::META,
                        colors().soft,
                    )
                    .flex_none(),
                );
            }
            details = details.child(lesson)
        }
        let match_summary = if r.lesson_hit_count > 1 {
            format!(
                " · {}",
                count(r.lesson_hit_count, "lesson match", "lesson matches")
            )
        } else {
            String::new()
        };
        let name = tap(
            cx,
            format!("View syllabus · {} · {info}{match_summary}", c.title),
            syllabus,
        )
        .flex()
        .items_center()
        .gap(px(if compact { space::SM } else { space::MD }))
        .min_w_0()
        .flex_1()
        .when(viewport().inner() > 420., |v| {
            v.child(
                material::surface(row(), Level::Well)
                    .size(px(if compact || cfg!(target_os = "macos") {
                        COMPACT_ROW_ICON
                    } else {
                        layout::CALL_TO_ACTION
                    }))
                    .justify_center()
                    .flex_none()
                    .border_color(rgb(mix(colors().edge, color, 22)))
                    .rounded(px(look().corner(radius::CHIP)))
                    .when(cfg!(target_os = "macos"), |v| material::enamel(v, color))
                    .when(cfg!(target_os = "macos") && !c.project, |v| {
                        v.child(material::number(
                            format!("{:02}", r.index + 1),
                            ty::CONTROL,
                            color,
                        ))
                    })
                    .when(!cfg!(target_os = "macos") || c.project, |v| {
                        v.child(icon(
                            if c.project { "hammer" } else { symbol },
                            if compact { mark::MEDIUM } else { mark::LARGE },
                            color,
                        ))
                    }),
            )
        })
        .child(details);
        let action_button = button(
            cx,
            action,
            if locked {
                "lock"
            } else if r.hit.is_some() {
                "arrow-right"
            } else if r.completed == r.total {
                "rotate-ccw"
            } else {
                "play"
            },
            if locked {
                self.host.destination(Destination::Syllabus(m, c))
            } else {
                self.host.destination(Destination::Study(m, next))
            },
            cfg!(target_os = "macos")
                && !locked
                && r.hit.is_none()
                && r.completed < r.total
                && preferred == Some(m.id.as_str())
                && lessons(m)
                    .iter()
                    .find(|l| !self.progress.done(m, l))
                    .is_some_and(|step| step.id == next.id),
        )
        .when(
            !cfg!(target_os = "macos") && r.started && r.completed < r.total,
            |v| v.border_color(rgb(colors().selected_edge)),
        )
        .aria_label(format!("{action} · {}", next.title));
        let action_button = if compact || cfg!(target_os = "macos") {
            action_button.h(px(if cfg!(target_os = "macos") {
                34.
            } else {
                COMPACT_CONTROL
            }))
        } else {
            action_button
        };
        let progress = if dense_progress {
            row()
                .w_full()
                .items_center()
                .gap(px(space::XS))
                .child(
                    material::number(
                        format!("{}/{}", r.completed, r.total),
                        ty::META,
                        if r.completed == r.total {
                            colors().green
                        } else {
                            colors().soft
                        },
                    )
                    .flex_none(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(bar(r.completed, r.total, true)),
                )
                .child(action_button.flex_none())
        } else {
            row()
                .gap(px(space::MD))
                .child(
                    col()
                        .gap(px(space::XXS))
                        .w(px(layout::COURSE_PROGRESS))
                        .child(material::number(
                            format!("{} / {} done", r.completed, r.total),
                            ty::META,
                            if r.completed == r.total {
                                colors().green
                            } else {
                                colors().soft
                            },
                        ))
                        .child(bar(r.completed, r.total, true)),
                )
                .child(row().justify_end().w(px(135.)).child(action_button))
        };
        let line = if viewport().inner() < 740. {
            col()
                .gap(px(if compact { space::TINY } else { space::SM }))
                .child(name.flex_none())
                .child(progress.justify_between())
        } else {
            row().gap(px(space::XL)).child(name).child(progress)
        };
        line.px(px(look().space(if compact || cfg!(target_os = "macos") {
            space::SM
        } else {
            space::LG
        })))
        .py(px(look().space(if compact {
            space::TINY
        } else if cfg!(target_os = "macos") {
            space::XS
        } else {
            space::SM
        })))
        .when(r.started && r.completed < r.total, |v| {
            v.bg(material::fill(Level::Tile))
        })
        .hover(|h| h.bg(rgb(colors().hover)))
    }
    pub fn syllabus(&self, id: &str, course: &str, explained_lock: Option<&str>, cx: &Cx) -> Div {
        let Some(m) = self.modules.iter().find(|m| m.id == id) else {
            return self.courses(cx);
        };
        let Some(c) = m.courses.iter().find(|c| c.id == course) else {
            return self.map(id, cx);
        };
        let ls: Vec<_> = c.chapters.iter().flat_map(|h| &h.lessons).collect();
        let next = ls
            .iter()
            .find(|l| !self.progress.done(m, l))
            .unwrap_or(&ls[0]);
        let n = ls.iter().filter(|l| self.progress.done(m, l)).count();
        let required = self.progress.prerequisite(m, next);
        let compact = viewport().inner() < 720.;
        let cramped = viewport().height < 600.;
        let dense = compact || cramped || cfg!(target_os = "macos");
        let heading = if dense {
            col()
                .gap(px(space::XXS))
                .child(detail_title(c.title.clone(), true))
                .child(detail_copy(c.description.clone(), true, 2))
        } else {
            intro(&c.title, &c.description)
        };
        let mut v = col()
            .gap(px(look().space(if cramped || cfg!(target_os = "macos") {
                space::XS
            } else if compact {
                space::SM
            } else {
                space::LG
            })))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(self.host.back_link(cx, Some(m)))
                    .when(self.host.link_to_path(), |v| {
                        v.child(link(
                            cx,
                            "View path",
                            self.host.destination(Destination::Browse(m)),
                        ))
                    }),
            )
            .child(if cfg!(target_os = "macos") && !compact {
                row()
                    .gap(px(space::MD))
                    .child(heading.flex_1().min_w_0())
                    .child(artwork::subject(&m.id, 116.))
            } else {
                heading
            })
            .when(cfg!(target_os = "macos"), |v| {
                let position = m
                    .courses
                    .iter()
                    .position(|course| course.id == c.id)
                    .unwrap()
                    + 1;
                v.child(detail_meta(
                    format!(
                        "{} · {} of {} in path · {}",
                        m.title,
                        position,
                        m.courses.len(),
                        if c.project { "Project" } else { "Course" }
                    ),
                    dense,
                ))
            })
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(if dense { space::XS } else { space::SM }))
                    .child(
                        txt(
                            if compact {
                                format!("{} chapters · {n}/{} complete", c.chapters.len(), ls.len())
                            } else {
                                format!(
                                    "{} chapters    ·    {n} of {} lessons completed",
                                    c.chapters.len(),
                                    ls.len()
                                )
                            },
                            if dense { ty::META } else { ty::BODY },
                            colors().soft,
                        )
                        .flex_1()
                        .min_w_0(),
                    )
                    .child({
                        let action_button = button(
                            cx,
                            if required.is_some() {
                                "Go to prerequisite"
                            } else if n == ls.len() {
                                "Review"
                            } else if n == 0
                                && !(cfg!(target_os = "macos")
                                    && ls.iter().any(|l| self.progress.started(m, l)))
                            {
                                "Start learning"
                            } else {
                                "Continue learning"
                            },
                            "play",
                            self.host
                                .destination(Destination::Study(m, required.unwrap_or(next))),
                            true,
                        )
                        .flex_none();
                        if dense {
                            action_button.h(px(if cfg!(target_os = "macos") {
                                34.
                            } else {
                                COMPACT_CONTROL
                            }))
                        } else {
                            action_button
                        }
                    }),
            )
            .child({
                #[cfg(target_os = "macos")]
                {
                    mac::kit::progress(
                        "course-completion",
                        c.title.clone(),
                        n,
                        ls.len(),
                        colors().green,
                    )
                }
                #[cfg(not(target_os = "macos"))]
                {
                    bar(n, ls.len(), true)
                }
            })
            .when_some(required, |v, l| {
                v.child(
                    row()
                        .gap(px(space::SM))
                        .child(icon("lock", mark::SMALL, colors().soft))
                        .child(
                            txt(
                                format!("Complete “{}” to continue this path.", l.title),
                                ty::BODY,
                                colors().soft,
                            )
                            .flex_1()
                            .min_w_0(),
                        ),
                )
            });
        if cfg!(target_os = "macos") {
            v = col().gap(px(look().space(space::SM))).child(
                material::surface(v, Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .p(px(look().space(space::MD))),
            );
        }
        let padding = look().space(if compact || cfg!(target_os = "macos") {
            space::MD
        } else {
            space::LG
        });
        let row_y = if cramped || cfg!(target_os = "macos") {
            space::TINY
        } else if compact {
            space::XS
        } else {
            space::SM
        };
        for (i, h) in c.chapters.iter().enumerate() {
            let mut panel = card().overflow_hidden();
            let header = row()
                .when(cfg!(target_os = "macos"), |v| {
                    v.bg(material::fill(Level::Tile))
                })
                .px(px(padding))
                .py(px(row_y))
                .gap(px(space::SM));
            #[cfg(target_os = "macos")]
            let completed = h
                .lessons
                .iter()
                .filter(|l| self.progress.done(m, l))
                .count();
            #[cfg(target_os = "macos")]
            let header = header.child(mac::kit::ring(
                ("chapter-progress", i),
                &h.title,
                completed,
                h.lessons.len(),
                24.,
            ));
            #[cfg(target_os = "macos")]
            let progress = format!("{completed} of {} complete", h.lessons.len());
            #[cfg(not(target_os = "macos"))]
            let progress = count(h.lessons.len(), "lesson", "lessons");
            panel = panel.child(
                header
                    .child(
                        title(
                            if cfg!(target_os = "macos") {
                                format!("Chapter {} · {}", i + 1, h.title)
                            } else {
                                format!("{}.   {}", i + 1, h.title)
                            },
                            if compact || cfg!(target_os = "macos") {
                                ty::ROW_TITLE
                            } else {
                                ty::CARD_TITLE
                            },
                        )
                        .min_w_0()
                        .flex_1(),
                    )
                    .child(txt(progress, ty::CONTROL, colors().soft).flex_none()),
            );
            for (j, l) in h.lessons.iter().enumerate() {
                if let Some(prerequisite) = self.progress.prerequisite(m, l) {
                    let expanded = explained_lock == Some(l.id.as_str());
                    let toggle = Change::ShowPrerequisite((!expanded).then(|| l.id.clone()));
                    let label = format!(
                        "{} is locked. Complete “{}” first.",
                        l.title, prerequisite.title
                    );
                    panel = panel.child(rule()).child(
                        tap(cx, label, toggle.into())
                            .aria_expanded(expanded)
                            .px(px(padding))
                            .py(px(row_y))
                            .hover(|s| s.bg(rgb(colors().hover)))
                            .child(
                                row()
                                    .gap(px(space::SM))
                                    .child(icon("lock", mark::SMALL, colors().soft))
                                    .child(
                                        txt(
                                            format!("{}.{}    {}", i + 1, j + 1, l.title),
                                            if cfg!(target_os = "macos") {
                                                ty::BODY
                                            } else {
                                                ty::READING
                                            },
                                            colors().soft,
                                        )
                                        .flex_1()
                                        .min_w_0(),
                                    )
                                    .child(txt("Locked", ty::CONTROL, colors().soft))
                                    .child(icon(
                                        if expanded {
                                            "chevron-up"
                                        } else {
                                            "chevron-down"
                                        },
                                        mark::SMALL,
                                        colors().soft,
                                    )),
                            ),
                    );
                    if expanded {
                        // Only this second action may fetch a lesson. Resolve it from
                        // current progress so a sync cannot leave stale guidance.
                        let action = format!("Open “{}” first", prerequisite.title);
                        let disclosure = tap(
                            cx,
                            action.clone(),
                            self.host.destination(Destination::Study(m, prerequisite)),
                        )
                        .bg(material::fill(Level::Selected))
                        .px(px(padding))
                        .py(px(space::SM))
                        .hover(|s| s.bg(rgb(colors().hover)))
                        .child(
                            row()
                                .gap(px(space::SM))
                                .child(icon("book-open", mark::SMALL, colors().accent))
                                .child(txt(action, ty::BODY, colors().ink).flex_1().min_w_0())
                                .child(icon("arrow-right", mark::SMALL, colors().accent)),
                        );
                        #[cfg(target_os = "macos")]
                        let disclosure =
                            material::reveal(("prerequisite", j), div().child(disclosure));
                        panel = panel.child(disclosure);
                    }
                    continue;
                }
                let kind = || {
                    txt(
                        self.host.exercise(l).0,
                        if compact { ty::META } else { ty::CONTROL },
                        colors().soft,
                    )
                };
                let name = txt(
                    format!("{}.{}    {}", i + 1, j + 1, l.title),
                    if cfg!(target_os = "macos") {
                        ty::BODY
                    } else {
                        ty::READING
                    },
                    colors().ink,
                );
                panel = panel.child(rule()).child(
                    tap(
                        cx,
                        l.title.clone(),
                        self.host.destination(Destination::Study(m, l)),
                    )
                    .when(
                        cfg!(target_os = "macos") && !self.progress.done(m, l) && l.id == next.id,
                        |v| v.bg(material::fill(Level::Selected)),
                    )
                    .px(px(padding))
                    .py(px(row_y))
                    .hover(|s| s.bg(rgb(colors().hover)))
                    .child(
                        row()
                            .gap(px(space::SM))
                            .child(jewel(
                                self.progress.done(m, l),
                                l.id == next.id,
                                mark::SMALL as f32,
                            ))
                            .child(
                                col()
                                    .min_w_0()
                                    .flex_1()
                                    .child(name)
                                    .when(compact, |v| v.child(kind())),
                            )
                            .when(!compact, |v| v.child(kind().flex_none()))
                            .when(!cfg!(target_os = "macos"), |v| {
                                v.child(
                                    txt(
                                        format!("{} XP", self.host.exercise(l).1),
                                        ty::META,
                                        colors().xp(),
                                    )
                                    .flex_none(),
                                )
                            })
                            .when(
                                cfg!(target_os = "macos")
                                    && !self.progress.done(m, l)
                                    && l.id == next.id,
                                |v| v.child(txt("Next", ty::CONTROL, colors().ink).flex_none()),
                            ),
                    ),
                )
            }
            v = v.child(panel)
        }
        #[cfg(target_os = "macos")]
        if let Some(following) = m
            .courses
            .iter()
            .position(|item| item.id == c.id)
            .and_then(|i| m.courses.get(i + 1))
        {
            let step = following
                .chapters
                .iter()
                .flat_map(|h| &h.lessons)
                .find(|l| !self.progress.done(m, l))
                .or_else(|| following.chapters.iter().flat_map(|h| &h.lessons).next());
            let prerequisite = step.and_then(|l| self.progress.prerequisite(m, l));
            v = v.child(rule()).child(
                col()
                    .gap(px(space::XS))
                    .child(txt(
                        if following.project {
                            "Next project"
                        } else {
                            "Next course"
                        },
                        ty::CONTROL,
                        colors().soft,
                    ))
                    .child(title(following.title.clone(), ty::ROW_TITLE))
                    .when_some(prerequisite, |panel, l| {
                        panel.child(txt(
                            format!("Complete {} first", l.title),
                            ty::BODY,
                            colors().soft,
                        ))
                    })
                    .child(link(
                        cx,
                        "View syllabus",
                        self.host.destination(Destination::Syllabus(m, following)),
                    )),
            );
        }
        v
    }
}

pub(super) const PRACTICE_FILTERS: [&str; 9] = [
    "",
    "Missed",
    "Due",
    "Started",
    "Unfinished",
    "Bookmarks",
    "Code",
    "Labs",
    "History",
];

pub(super) struct QueueRow {
    #[cfg(target_os = "macos")]
    pub bookmark: (String, bool),
    pub title: String,
    pub meta: String,
    pub status: &'static str,
    pub done: bool,
    pub due: bool,
    pub action: Act,
}

pub(super) struct QueueOffer {
    pub title: String,
    pub course: String,
    pub exercise: &'static str,
    pub heading: String,
    pub reason: String,
    pub label: &'static str,
    pub symbol: &'static str,
    pub color: u32,
    pub action: Act,
}

fn practice_offer(cx: &Cx, offer: &QueueOffer) -> Stateful<Div> {
    let cramped = viewport().height < 600.;
    let QueueOffer {
        heading,
        reason,
        label: action,
        symbol,
        color,
        ..
    } = offer;
    let color = *color;
    let narrow = viewport().inner() < 600.;
    let compact = narrow && compact_practice_queue();
    let (padding, line_gap) = if compact {
        (space::TINY, 0.)
    } else if cramped {
        (space::XXS, space::TINY)
    } else {
        (space::SM, space::XXS)
    };
    let meta = format!("{reason}  ·  {}  ·  {}", offer.course, offer.exercise);
    tap(
        cx,
        format!("{action} · {} · {meta}", offer.title),
        offer.action.clone(),
    )
    .rounded(px(look().corner(radius::CARD)))
    .border_1()
    .border_color(rgb(mix(colors().edge, color, 26)))
    .bg(material::fill(Level::Selected))
    .hover(|v| v.bg(rgb(colors().hover)).border_color(rgb(color)))
    .px(px(look().space(if cramped {
        space::MD
    } else {
        space::LG
    })))
    .py(px(padding))
    .child(
        row()
            .gap(px(look().space(if cramped {
                space::SM
            } else {
                space::MD
            })))
            .child(icon(symbol, mark::MEDIUM, color))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(line_gap))
                    .when(compact, |v| {
                        v.child(
                            txt(
                                if cfg!(target_os = "macos") {
                                    format!("{heading} · {}", offer.course)
                                } else {
                                    offer.course.clone()
                                },
                                ty::LABEL,
                                colors().soft,
                            )
                            .line_height(relative(1.15))
                            .truncate(),
                        )
                    })
                    .when(!cramped, |v| v.child(cap(heading.clone())))
                    .child(
                        title(
                            offer.title.clone(),
                            if cramped {
                                ty::SMALL_TITLE
                            } else {
                                ty::ROW_TITLE
                            },
                        )
                        .w_full()
                        .min_w_0(),
                    )
                    .child(
                        txt(
                            if narrow {
                                format!("{reason}  ·  {}", offer.exercise)
                            } else {
                                meta
                            },
                            if cramped { ty::META } else { ty::CONTROL },
                            colors().soft,
                        )
                        .min_w_0()
                        .when(compact, |v| v.line_height(relative(1.15))),
                    ),
            )
            .when(compact, |v| {
                let label = if *action == "Start lesson" {
                    "Start"
                } else {
                    *action
                };
                v.child(txt(label, ty::META, color).flex_none())
            })
            .when(narrow && !compact, |v| {
                v.child(icon("arrow-right", mark::MEDIUM, color))
            })
            .when(!narrow, |v| {
                v.child(tag("arrow-right", *action, color).flex_none())
            }),
    )
}

impl<P: Progress> View<'_, P> {
    fn practice_subject_items(&self) -> Vec<(String, bool, Act)> {
        let categories: BTreeSet<_> = self.modules.iter().map(|m| m.category.clone()).collect();
        std::iter::once((
            "All subjects".into(),
            self.category.is_empty(),
            Change::Category(String::new()).into(),
        ))
        .chain(
            categories
                .into_iter()
                .map(|c| (c.clone(), self.category == c, Change::Category(c).into())),
        )
        .collect()
    }
    fn practice_subject_menu(&self, cx: &Cx) -> impl IntoElement + use<P> {
        let label = if self.category.is_empty() {
            "All subjects"
        } else {
            self.category
        };
        action_menu(
            cx,
            "subjects",
            label.to_owned(),
            self.practice_subject_items(),
        )
    }
    fn practice_category_bar(&self, cx: &Cx) -> Div {
        row().flex_wrap().gap(px(space::XS)).children(
            self.practice_subject_items()
                .into_iter()
                .map(|(label, selected, action)| chip(cx, &label, selected, action)),
        )
    }
    fn exercise_menu_items(&self, filter: &str) -> Vec<(String, bool, Act)> {
        PRACTICE_FILTERS
            .into_iter()
            .map(|name| {
                (
                    if name.is_empty() {
                        "All exercises"
                    } else {
                        name
                    }
                    .to_owned(),
                    filter == name,
                    Change::PracticeFilter(name.into()).into(),
                )
            })
            .collect()
    }
    fn exercise_menu(&self, cx: &Cx, filter: &str) -> impl IntoElement + use<P> {
        let label = if filter.is_empty() {
            "All exercises".into()
        } else {
            filter.to_owned()
        };
        action_menu(cx, "exercises", label, self.exercise_menu_items(filter))
    }
    fn compact_practice_filters(&self, cx: &Cx, filter: &str) -> Div {
        let subject_label = if self.category.is_empty() {
            "Subjects".to_owned()
        } else {
            self.category.to_owned()
        };
        let exercise_label = if filter.is_empty() {
            "Exercises".into()
        } else {
            filter.to_owned()
        };
        row()
            .items_center()
            .gap(px(space::TINY))
            .child(action_menu(
                cx,
                "subjects",
                subject_label,
                self.practice_subject_items(),
            ))
            .child(action_menu(
                cx,
                "exercises",
                exercise_label,
                self.exercise_menu_items(filter),
            ))
    }

    pub fn practice(
        &self,
        cx: &Cx,
        filter: &str,
        count: usize,
        offer: Option<&QueueOffer>,
        quick: Option<Div>,
        row_at: impl Fn(usize) -> QueueRow,
    ) -> Div {
        let filter_buttons = PRACTICE_FILTERS.into_iter().map(|name| {
            let label = if name.is_empty() { "All" } else { name };
            chip(
                cx,
                label,
                name == filter,
                Change::PracticeFilter(name.into()).into(),
            )
        });
        let description = if cfg!(target_os = "macos") {
            "Retry missed work, review completed lessons or try the next available exercise."
        } else {
            "Practice completed lessons or try the next task in each path. Pass a task to unlock the following lesson."
        };
        let page_title = if cfg!(target_os = "macos") {
            "Practice"
        } else {
            "Practice queue"
        };
        let cramped = viewport().height < 600.;
        let wide = look().modern()
            && viewport().inner() >= 840.
            && viewport().height >= layout::COMPACT_HEIGHT;
        let heading = if cramped {
            col()
                .gap(px(space::XXS))
                .child(
                    title(page_title, ty::SECTION)
                        .line_height(relative(1.14))
                        .min_w_0(),
                )
                .child(
                    txt(
                        if cfg!(target_os = "macos") {
                            description
                        } else {
                            "Practice completed lessons or unlock the next task."
                        },
                        ty::CONTROL,
                        colors().soft,
                    )
                    .line_height(relative(1.3))
                    .max_w(px(layout::SUMMARY_WIDTH)),
                )
        } else {
            intro(page_title, description)
        };
        let mut view = col()
            .gap(px(look().space(if cramped {
                space::TINY
            } else {
                space::MD
            })))
            .child(heading)
            .children(quick);
        if let Some(offer) = offer {
            view = view.child(practice_offer(cx, offer));
        }
        let search_height = if cramped {
            COMPACT_CONTROL
        } else {
            layout::SEARCH
        };
        if wide {
            #[cfg(target_os = "macos")]
            let filters = mac::kit::segments(
                cx,
                "practice-filters",
                PRACTICE_FILTERS
                    .into_iter()
                    .map(|name| {
                        let label = if name.is_empty() { "All" } else { name };
                        (
                            label,
                            format!("{label} exercises"),
                            name == filter,
                            Change::PracticeFilter(name.into()).into(),
                        )
                    })
                    .collect(),
            );
            #[cfg(not(target_os = "macos"))]
            let filters = row().child(
                row()
                    .flex_wrap()
                    .p(px(space::TINY))
                    .gap(px(space::TINY))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .when(pills(), |v| v.rounded_full())
                    .bg(material::fill(Level::Frame))
                    .children(filter_buttons),
            );
            view = view
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(
                            search_field(self.search, "Search exercises", layout::SEARCH)
                                .flex_1()
                                .min_w_0(),
                        )
                        .child(self.practice_subject_menu(cx)),
                )
                .child(filters);
        } else if compact_practice_queue() {
            view = view.child(search_field(self.search, "Search exercises", search_height));
        } else {
            view = view
                .child(search_field(self.search, "Search exercises", search_height))
                .child(
                    if viewport().inner() < 740. || viewport().height < layout::COMPACT_HEIGHT {
                        row()
                            .gap(px(space::XS))
                            .flex_wrap()
                            .child(self.practice_subject_menu(cx))
                            .child(self.exercise_menu(cx, filter))
                    } else {
                        col()
                            .gap(px(space::SM))
                            .child(self.practice_category_bar(cx))
                            .child(
                                row()
                                    .gap(px(space::XS))
                                    .flex_wrap()
                                    .children(filter_buttons),
                            )
                    },
                );
        }
        if count == 0 {
            if compact_practice_queue() {
                view = view.child(self.compact_practice_filters(cx, filter));
            }
            let searching = !self.query(cx).is_empty();
            let clear = clear_results(searching, !filter.is_empty() || !self.category.is_empty());
            let (heading, detail) = if let Some((_, detail)) = clear.filter(|_| searching) {
                ("No matching exercises", detail)
            } else {
                match filter {
                    "Missed" if cfg!(target_family = "wasm") => (
                        "No missed exercises here",
                        "After an incorrect answer, choose Retry later to save it for practice. Submit a correct answer to clear it.",
                    ),
                    "Missed" => (
                        "No missed exercises here",
                        "A submitted mistake stays in Practice until you submit a correct answer.",
                    ),
                    "History" if cfg!(target_family = "wasm") => (
                        "No practice history here",
                        "Submit a correct answer or choose Retry later to record an exercise.",
                    ),
                    "History" => (
                        "No practice history here",
                        "Submit an exercise to record your practice.",
                    ),
                    "Due" => (
                        "No reviews due here",
                        "Clear filters to find another exercise to practice.",
                    ),
                    _ => match clear {
                        Some((_, detail)) => ("No matching exercises", detail),
                        None => (
                            "No exercises available",
                            "Choose another installed path to study.",
                        ),
                    },
                }
            };
            return view.child(
                card()
                    .p(px(space::LG))
                    .gap(px(space::SM))
                    .child(title(heading, ty::CARD_TITLE))
                    .child(txt(detail, ty::BODY, colors().soft))
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(space::SM))
                            .when_some(clear, |v, (label, _)| {
                                v.child(button(
                                    cx,
                                    label,
                                    "rotate-ccw",
                                    Change::Clear.into(),
                                    false,
                                ))
                            })
                            .when(clear.is_none(), |v| {
                                v.child(link(
                                    cx,
                                    "My paths",
                                    self.host.destination(Destination::Paths),
                                ))
                            }),
                    ),
            );
        }
        let clear = !filter.is_empty()
            || !self.category.is_empty()
            || !self.search.read(cx).value().is_empty();
        self.page_of(
            cx,
            count,
            clear,
            view,
            catalog::Paging {
                noun: "exercises",
                filters: compact_practice_queue()
                    .then(|| self.compact_practice_filters(cx, filter)),
            },
            |range| {
                let mut queue = col()
                    .gap(px(if look().modern() {
                        layout::RULE
                    } else {
                        look().space(space::MD)
                    }))
                    .when(look().modern() && count > 0, |v| {
                        v.bg(rgb(colors().edge))
                            .border_1()
                            .border_color(rgb(colors().strong_edge))
                            .overflow_hidden()
                            .rounded(px(look().corner(radius::CONTROL)))
                    });
                for index in range {
                    let entry = row_at(index);
                    let status = entry.status;
                    let open = tap(
                        cx,
                        format!("{status} · {}", entry.title),
                        entry.action.clone(),
                    )
                    .rounded(px(look().corner(radius::CONTROL)))
                    .border_1()
                    .border_color(rgb(colors().edge))
                    .bg(material::fill(Level::Frame))
                    .when(!look().modern(), |v| {
                        v.hover(|v| v.border_color(rgb(colors().accent)))
                    })
                    .when(look().modern(), |v| {
                        v.rounded(px(0.))
                            .border_0()
                            .hover(|v| v.bg(rgb(colors().hover)))
                    })
                    .py(px(if look().modern() {
                        if cramped { space::TINY } else { space::XS }
                    } else {
                        space::SM
                    }))
                    .px(px(look().space(if cramped {
                        space::MD
                    } else {
                        space::LG
                    })))
                    .child(
                        row()
                            .when(cramped, |v| v.items_center())
                            .gap(px(look().space(if cramped {
                                space::SM
                            } else {
                                space::MD
                            })))
                            .child(jewel(entry.done, entry.due, mark::SMALL as f32))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        title(
                                            entry.title.clone(),
                                            if look().modern() {
                                                ty::BODY
                                            } else {
                                                ty::ROW_TITLE
                                            },
                                        )
                                        .min_w_0()
                                        .truncate()
                                        .when(cramped, |v| v.line_height(relative(1.12))),
                                    )
                                    .child(
                                        txt(entry.meta.clone(), ty::META, colors().soft)
                                            .min_w_0()
                                            .truncate()
                                            .when(cramped, |v| v.line_height(relative(1.15))),
                                    ),
                            )
                            .child(
                                txt(
                                    if cramped && viewport().inner() < 520. {
                                        match status {
                                            "Review due" => "Due",
                                            "Completed" => "Done",
                                            _ => status,
                                        }
                                    } else {
                                        status
                                    },
                                    if cramped { ty::META } else { ty::CONTROL },
                                    match status {
                                        "Completed" => colors().green,
                                        "Review due" => colors().flame,
                                        "Continue" => colors().ink,
                                        _ => colors().soft,
                                    },
                                )
                                .flex_none(),
                            )
                            .child(icon(
                                "chevron-right",
                                if cramped { mark::SMALL } else { mark::MEDIUM },
                                colors().soft,
                            )),
                    );
                    #[cfg(target_os = "macos")]
                    let open = {
                        let (key, saved) = entry.bookmark;
                        let hint = if saved {
                            "Remove bookmark"
                        } else {
                            "Bookmark exercise"
                        };
                        let toggle = tap(
                            cx,
                            format!("{hint} · {}", entry.title),
                            Act::PracticeBookmark(key),
                        )
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .mr(px(space::XS))
                        .rounded(px(look().corner(radius::CONTROL)))
                        .hover(|v| v.bg(rgb(colors().hover)))
                        .tooltip(move |w, cx| {
                            gpui_component::tooltip::Tooltip::new(hint).build(w, cx)
                        })
                        .child(icon(
                            if saved { "bookmark-check" } else { "bookmark" },
                            mark::MEDIUM,
                            if saved { colors().flame } else { colors().soft },
                        ));
                        #[cfg(feature = "visual-tests")]
                        let toggle = if index == 0 {
                            smoke::companion::probe(toggle, "practice-bookmark")
                        } else {
                            toggle
                        };
                        row()
                            .bg(material::fill(Level::Frame))
                            .child(open.min_w_0().flex_1())
                            .child(toggle)
                    };
                    queue = queue.child(open);
                }
                #[cfg(target_os = "macos")]
                let queue = div().child(mac::motion::settle(
                    SharedString::from(format!("practice-{filter}-{}", self.selection.page)),
                    0,
                    queue,
                ));
                queue
            },
        )
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::clear_results;

    #[test]
    fn reset_action_names_only_the_removable_criteria() {
        for (searching, filtering, expected) in [
            (false, false, None),
            (true, false, Some("Clear search")),
            (false, true, Some("Clear filters")),
            (true, true, Some("Clear search and filters")),
        ] {
            assert_eq!(
                clear_results(searching, filtering).map(|(label, _)| label),
                expected
            );
        }
    }
}
