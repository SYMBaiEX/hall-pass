use super::*;
use std::collections::BTreeSet;

const PER_PAGE: usize = 8;
const COMPACT_CONTROL: f32 = 30.;
const COMPACT_ROW_ICON: f32 = 28.;

fn back(cx: &Cx, label: &str, action: Act) -> Stateful<Div> {
    tap(cx, label.to_owned(), action)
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
fn intro(heading: &str, subtitle: &str) -> Div {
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
fn compact_practice_queue() -> bool {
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
impl Hall {
    pub(super) fn find(&self, cx: &Cx) -> Div {
        self.find_height(cx, layout::SEARCH)
    }
    fn find_height(&self, _cx: &Cx, height: f32) -> Div {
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
                    Input::new(&self.search)
                        .appearance(false)
                        .cleanable(true)
                        .aria_label(match self.page {
                            Page::Paths => "Search paths",
                            Page::Courses | Page::Map(_) => "Search courses and lessons",
                            Page::Practice => "Search exercises",
                            _ => "Search marketplace",
                        }),
                ),
        )
    }
    pub(super) fn query(&self, cx: &Cx) -> String {
        self.search.read(cx).value().trim().to_lowercase()
    }
    pub fn paths(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Learning paths", cx);
        }
        let q = self.query(cx);
        let results = self.results(cx);
        let compact = compact_catalog();
        let mut paths = Vec::new();
        for m in &self.lib.modules {
            let hits = results
                .iter()
                .filter(|r| r.path.id == m.id)
                .collect::<Vec<_>>();
            let Some(first) = hits.first() else { continue };
            let path = m.path();
            let n = self.p.count(m, &path);
            let complete = n == path.len();
            let count_projects = m.courses.iter().filter(|c| c.project).count();
            let details = if q.is_empty() {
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
            let label = if complete {
                "Review"
            } else if n > 0 {
                "Continue"
            } else {
                "Explore"
            };
            let (symbol, color) = emblem(&m.id);
            let art_width = if compact { 88. } else { 104. };
            let tile = tap(
                cx,
                format!("{label} {} · {details}", m.title),
                Act::BrowsePath(m.id.clone()),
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
            .bg(material::fill(if n > 0 && !complete {
                Level::Selected
            } else {
                Level::Panel
            }))
            .border_1()
            .shadow(material::contact())
            .border_color(rgb(mix(colors().edge, color, 12)))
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
                            .when(n > 0, |v| {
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
                            .when(n == 0, |v| {
                                v.child(
                                    txt(
                                        if q.is_empty() {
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
                    .child(tag("arrow-right", label, colors().accent).flex_none()),
            );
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
                        "Learning paths",
                        if compact { ty::SECTION } else { ty::PAGE },
                    ))
                    .child(button(
                        cx,
                        "Study plan",
                        "route",
                        Act::Go(Page::Plan),
                        false,
                    )),
            )
            .child(
                row()
                    .gap(px(if compact { space::SM } else { space::MD }))
                    .child(
                        self.find_height(
                            cx,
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
                            Act::SearchCourses(q),
                        )
                        .flex_none(),
                    ),
            );
        if paths.is_empty() {
            page = page.child(self.no_matches(cx));
        }
        page.children(tile_rows_with_gap(
            paths,
            viewport().columns(layout::PATH_TILE_MIN, 2),
            if compact { space::SM } else { space::MD },
        ))
    }

    pub fn map(&self, id: &str, cx: &Cx) -> Div {
        let Some(m) = self.lib.modules.iter().find(|m| m.id == id) else {
            return self.paths(cx);
        };
        let lessons = m.path();
        let done = self.p.count(m, &lessons);
        let next = lessons
            .iter()
            .find(|l| !self.p.done(m, l))
            .unwrap_or(&lessons[0]);
        let action = if done == lessons.len() {
            "Review path"
        } else if done > 0 || m.uid(next) == self.p.active {
            "Continue path"
        } else {
            "Start path"
        };
        let compact = compact_catalog();
        let mut heading = col()
            .gap(px(if compact { space::XXS } else { space::SM }))
            .child(self.back_to(cx, "All paths", Page::Paths))
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .gap(px(if compact { space::XS } else { space::SM }))
                    .flex_wrap()
                    .child(detail_title(m.title.clone(), compact).flex_1())
                    .child({
                        let action_button =
                            button(cx, action, "play", Act::Go(Page::Study(m.uid(next))), true)
                                .flex_none();
                        if compact {
                            action_button.h(px(COMPACT_CONTROL))
                        } else {
                            action_button
                        }
                    }),
            )
            .child({
                let metadata = if compact {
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

    fn back_to(&self, cx: &Cx, label: &str, page: Page) -> Stateful<Div> {
        let (text, act) = match self.trail.last().map(|v| &v.page) {
            Some(Page::Courses) => ("Back to courses", Act::Back),
            Some(Page::Paths) => ("All paths", Act::Back),
            Some(Page::Home) => ("Dashboard", Act::Back),
            Some(Page::Practice) => ("Practice", Act::Back),
            Some(Page::Shop) => ("Marketplace", Act::Back),
            Some(Page::Study(_)) => ("Back to lesson", Act::Back),
            Some(Page::Plan) => ("Study plan", Act::Back),
            Some(Page::Map(_)) => (label, Act::Back),
            _ => (label, Act::Go(page)),
        };
        back(cx, text, act)
    }
    pub fn courses(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Courses", cx);
        }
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
                        "Courses",
                        if compact { ty::SECTION } else { ty::PAGE },
                    ))
                    .child(link(cx, "Explore paths", Act::Go(Page::Paths))),
            )
            .child(self.catalog_list(cx, false))
    }
    fn no_matches(&self, cx: &Cx) -> Div {
        card()
            .gap(px(space::SM))
            .p(px(space::LG))
            .child(title("No matches", ty::ROW_TITLE))
            .child(txt(
                "Try another topic or remove your filters.",
                ty::BODY,
                colors().soft,
            ))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(button(
                        cx,
                        "Clear filters",
                        "rotate-ccw",
                        Act::ClearFilters,
                        false,
                    ))
                    .child(link(cx, "Marketplace", Act::Go(Page::Shop))),
            )
    }
    fn catalog_list(&self, cx: &Cx, scoped: bool) -> Div {
        use discovery::{Kind, Status};
        let results = self.results(cx);
        let mut seen = BTreeSet::new();
        let rows = results
            .iter()
            .filter(|r| seen.insert((r.path.id.as_str(), r.course.id.as_str())))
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
                Act::Category(String::new()),
            )];
            let mut label = "All paths".to_owned();
            for m in &self.lib.modules {
                let active = m.id == self.category;
                if active {
                    label = m.title.clone();
                }
                items.push((m.title.clone(), active, Act::Category(m.id.clone())));
            }
            controls = controls.child(action_menu(cx, "course-paths", label, items));
        }
        let statuses = [
            (Status::All, "All progress"),
            (Status::New, "Not started"),
            (Status::Started, "In progress"),
            (Status::Complete, "Completed"),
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
                        Act::Status(status),
                    )
                })
                .collect(),
        ));
        let kind_label = [
            (Kind::All, "All types"),
            (Kind::Courses, "Courses"),
            (Kind::Projects, "Projects"),
        ]
        .iter()
        .find(|(kind, _)| *kind == selected.kind)
        .unwrap()
        .1;
        let kinds = if viewport().inner() < 890. {
            div().child(action_menu(
                cx,
                "course-kinds",
                kind_label.into(),
                [
                    (Kind::All, "All types"),
                    (Kind::Courses, "Courses"),
                    (Kind::Projects, "Projects"),
                ]
                .into_iter()
                .map(|(kind, name)| (name.to_owned(), kind == selected.kind, Act::Kind(kind)))
                .collect(),
            ))
        } else {
            row().gap(px(space::TINY)).children(
                [
                    (Kind::All, "All"),
                    (Kind::Courses, "Courses"),
                    (Kind::Projects, "Projects"),
                ]
                .map(|(kind, name)| chip(cx, name, kind == selected.kind, Act::Kind(kind))),
            )
        };
        let clear = selected.kind != Kind::All
            || selected.status != Status::All
            || !self.category.is_empty()
            || !self.query(cx).is_empty();
        let search = self.find_height(
            cx,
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
            return page_view.child(self.no_matches(cx));
        }
        self.page_of(cx, all, clear, page_view, |slice| {
            let mut list = card().overflow_hidden();
            for (i, r) in rows[slice].iter().copied().enumerate() {
                if i > 0 {
                    list = list.child(rule())
                }
                list = list.child(self.course_row(cx, r, scoped))
            }
            list
        })
    }
    fn page_of(
        &self,
        cx: &Cx,
        all: usize,
        clear: bool,
        mut page_view: Div,
        render: impl FnOnce(std::ops::Range<usize>) -> Div,
    ) -> Div {
        let selected = self.selection;
        let pages = all.div_ceil(PER_PAGE);
        let page = selected.page.min(pages.saturating_sub(1));
        let start = page * PER_PAGE;
        let end = (start + PER_PAGE).min(all);
        let compact = compact_catalog();
        let pager = || {
            row()
                .items_center()
                .gap(px(if compact { space::TINY } else { space::XS }))
                .when(page > 0, |v| {
                    let previous = button(
                        cx,
                        "",
                        "chevron-left",
                        Act::Results(page.saturating_sub(1)),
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
                                Act::Results(n),
                            )
                        })
                        .collect(),
                ))
                .when(page + 1 < pages, |v| {
                    let next = button(cx, "", "chevron-right", Act::Results(page + 1), false)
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
                    format!(
                        "{}–{end} of {all} {}",
                        start + 1,
                        if self.page == Page::Practice {
                            "exercises"
                        } else {
                            "results"
                        }
                    )
                },
                if compact { ty::META } else { ty::CONTROL },
                colors().soft,
            ))
            .when(clear, |v| {
                let clear_button = button(
                    cx,
                    if compact { "" } else { "Clear" },
                    "x",
                    Act::ClearFilters,
                    false,
                )
                .aria_label("Clear filters");
                v.child(if compact {
                    clear_button.w(px(COMPACT_CONTROL)).h(px(COMPACT_CONTROL))
                } else {
                    clear_button
                })
            });
        let compact_practice = self.page == Page::Practice && compact_practice_queue();
        let summary = if compact_practice {
            row()
                .pt(px(2.))
                .items_center()
                .gap(px(space::XS))
                .justify_between()
                .flex_wrap()
                .child(self.compact_practice_filters(cx))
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
            .when(pages > 1 && !compact, |v| {
                v.child(
                    row()
                        .justify_end()
                        .when(page > 0, |v| {
                            v.child(link(cx, "Previous page", Act::Results(page - 1)))
                        })
                        .gap(px(space::MD))
                        .when(page + 1 < pages, |v| {
                            v.child(button(
                                cx,
                                "Next page",
                                "arrow-right",
                                Act::Results(page + 1),
                                false,
                            ))
                        }),
                )
            })
    }
    fn course_row(&self, cx: &Cx, r: &discovery::Match<'_>, scoped: bool) -> Div {
        let (m, c) = (r.path, r.course);
        let (symbol, color) = emblem(&m.id);
        let compact = compact_catalog();
        let dense_progress = compact && viewport().inner() < 740.;
        let context = if scoped { &c.section } else { &m.title };
        let separator = if compact { " · " } else { "  ·  " };
        let info = format!(
            "{context}{separator}{}{separator}{}",
            course_label(m, c),
            count(r.total, "lesson", "lessons")
        );
        let syllabus = Act::Go(Page::Syllabus(m.id.clone(), c.id.clone()));
        let next = r.hit.unwrap_or(r.next);
        let locked = self
            .lib
            .prerequisite(&self.p, &m.uid(next), false)
            .is_some();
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
                    .size(px(if compact {
                        COMPACT_ROW_ICON
                    } else {
                        layout::CALL_TO_ACTION
                    }))
                    .justify_center()
                    .flex_none()
                    .border_color(rgb(mix(colors().edge, color, 22)))
                    .rounded(px(look().corner(radius::CHIP)))
                    .child(icon(
                        if c.project { "hammer" } else { symbol },
                        if compact { mark::MEDIUM } else { mark::LARGE },
                        color,
                    )),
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
                Act::Go(Page::Syllabus(m.id.clone(), c.id.clone()))
            } else {
                Act::Go(Page::Study(m.uid(next)))
            },
            false,
        )
        .when(r.started && r.completed < r.total, |v| {
            v.border_color(rgb(colors().selected_edge))
        })
        .aria_label(format!("{action} · {}", next.title));
        let action_button = if compact {
            action_button.h(px(COMPACT_CONTROL))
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
        line.px(px(look().space(if compact {
            space::SM
        } else {
            space::LG
        })))
        .py(px(look().space(if compact {
            space::TINY
        } else {
            space::SM
        })))
        .when(r.started && r.completed < r.total, |v| {
            v.bg(material::fill(Level::Tile))
        })
        .hover(|h| h.bg(rgb(colors().hover)))
    }
    fn categories(&self, extra: bool) -> BTreeSet<String> {
        let mut cats = self
            .lib
            .modules
            .iter()
            .map(|m| m.category.clone())
            .collect::<BTreeSet<_>>();
        if extra {
            cats.extend(self.catalog.entries.iter().map(|e| e.category.clone()))
        }
        cats
    }
    fn subject_menu_items(&self, extra: bool) -> Vec<(String, bool, Act)> {
        std::iter::once((
            "All subjects".into(),
            self.category.is_empty(),
            Act::Category(String::new()),
        ))
        .chain(
            self.categories(extra)
                .into_iter()
                .map(|c| (c.clone(), self.category == c, Act::Category(c))),
        )
        .collect()
    }
    pub(super) fn subject_menu(&self, cx: &Cx, extra: bool) -> impl IntoElement + use<> {
        let label = if self.category.is_empty() {
            "All subjects".to_owned()
        } else {
            self.category.clone()
        };
        action_menu(cx, "subjects", label, self.subject_menu_items(extra))
    }
    pub(super) fn category_bar(&self, cx: &Cx, extra: bool) -> Div {
        let cats = self.categories(extra);
        row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(chip(
                cx,
                "All subjects",
                self.category.is_empty(),
                Act::Category(String::new()),
            ))
            .children(
                cats.into_iter()
                    .map(|c| chip(cx, &c, self.category == c, Act::Category(c.clone()))),
            )
    }
    pub fn syllabus(&self, id: &str, course: &str, cx: &Cx) -> Div {
        let Some(m) = self.lib.modules.iter().find(|m| m.id == id) else {
            return self.courses(cx);
        };
        let Some(c) = m.courses.iter().find(|c| c.id == course) else {
            return self.map(id, cx);
        };
        let ls = c.lessons();
        let next = ls.iter().find(|l| !self.p.done(m, l)).unwrap_or(&ls[0]);
        let n = self.p.count(m, &ls);
        let required = self
            .lib
            .prerequisite(&self.p, &m.uid(next), false)
            .map(|(_, l)| l);
        let compact = viewport().inner() < 720.;
        let cramped = viewport().height < 600.;
        let dense = compact || cramped;
        let heading = if dense {
            col()
                .gap(px(space::XXS))
                .child(detail_title(c.title.clone(), true))
                .child(detail_copy(c.description.clone(), true, 2))
        } else {
            intro(&c.title, &c.description)
        };
        let mut v = col()
            .gap(px(look().space(if cramped {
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
                    .child(self.back_to(cx, &m.title, Page::Map(id.into())))
                    .when(
                        !self
                            .trail
                            .last()
                            .is_some_and(|v| matches!(v.page, Page::Map(_))),
                        |v| v.child(link(cx, "View path", Act::Go(Page::Map(id.into())))),
                    ),
            )
            .child(heading)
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
                            } else if n == 0 {
                                "Start learning"
                            } else {
                                "Continue learning"
                            },
                            "play",
                            Act::Go(Page::Study(m.uid(required.unwrap_or(next)))),
                            true,
                        )
                        .flex_none();
                        if dense {
                            action_button.h(px(COMPACT_CONTROL))
                        } else {
                            action_button
                        }
                    }),
            )
            .child(bar(n, ls.len(), true))
            .when_some(required, |v, l| {
                v.child(
                    row()
                        .gap(px(space::SM))
                        .child(icon("lock", mark::SMALL, colors().soft))
                        .child(txt(
                            format!("Complete “{}” to continue this path.", l.title),
                            ty::BODY,
                            colors().soft,
                        )),
                )
            });
        let padding = look().space(if compact { space::MD } else { space::LG });
        let row_y = if cramped {
            space::TINY
        } else if compact {
            space::XS
        } else {
            space::SM
        };
        for (i, h) in c.chapters.iter().enumerate() {
            let mut panel = card().overflow_hidden().child(
                row()
                    .px(px(padding))
                    .py(px(row_y))
                    .gap(px(space::SM))
                    .child(
                        title(
                            format!("{}.   {}", i + 1, h.title),
                            if compact {
                                ty::ROW_TITLE
                            } else {
                                ty::CARD_TITLE
                            },
                        )
                        .min_w_0()
                        .flex_1(),
                    )
                    .child(
                        txt(
                            count(h.lessons.len(), "lesson", "lessons"),
                            ty::CONTROL,
                            colors().soft,
                        )
                        .flex_none(),
                    ),
            );
            for (j, l) in h.lessons.iter().enumerate() {
                if self.lib.prerequisite(&self.p, &m.uid(l), false).is_some() {
                    panel = panel.child(rule()).child(
                        row()
                            .px(px(padding))
                            .py(px(row_y))
                            .gap(px(space::SM))
                            .child(icon("lock", mark::SMALL, colors().soft))
                            .child(
                                txt(
                                    format!("{}.{}    {}", i + 1, j + 1, l.title),
                                    ty::READING,
                                    colors().soft,
                                )
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(txt("Locked", ty::CONTROL, colors().soft)),
                    );
                    continue;
                }
                let kind = || {
                    txt(
                        l.exercise.label().to_owned(),
                        if compact { ty::META } else { ty::CONTROL },
                        colors().soft,
                    )
                };
                let name = txt(
                    format!("{}.{}    {}", i + 1, j + 1, l.title),
                    ty::READING,
                    colors().ink,
                );
                panel = panel.child(rule()).child(
                    tap(cx, l.title.clone(), Act::Go(Page::Study(m.uid(l))))
                        .px(px(padding))
                        .py(px(row_y))
                        .hover(|s| s.bg(rgb(colors().hover)))
                        .child(
                            row()
                                .gap(px(space::SM))
                                .child(jewel(
                                    self.p.done(m, l),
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
                                .child(
                                    txt(format!("{} XP", l.exercise.xp), ty::META, colors().xp())
                                        .flex_none(),
                                ),
                        ),
                )
            }
            v = v.child(panel)
        }
        v
    }
    pub fn filtered(&self, cx: &Cx) -> Vec<String> {
        practice::available(
            &self.lib,
            &self.p,
            &self.query(cx),
            &self.category,
            &self.filter,
        )
    }
    fn exercise_menu_items(&self) -> Vec<(String, bool, Act)> {
        practice::FILTERS
            .into_iter()
            .map(|name| {
                (
                    if name.is_empty() {
                        "All exercises"
                    } else {
                        name
                    }
                    .to_owned(),
                    self.filter == name,
                    Act::Filter(name.into()),
                )
            })
            .collect()
    }
    fn exercise_menu(&self, cx: &Cx) -> impl IntoElement + use<> {
        let label = if self.filter.is_empty() {
            "All exercises".into()
        } else {
            self.filter.clone()
        };
        action_menu(cx, "exercises", label, self.exercise_menu_items())
    }
    fn compact_practice_filters(&self, cx: &Cx) -> Div {
        let subject_label = if self.category.is_empty() {
            "Subjects".to_owned()
        } else {
            self.category.clone()
        };
        let exercise_label = if self.filter.is_empty() {
            "Exercises".into()
        } else {
            self.filter.clone()
        };
        row()
            .items_center()
            .gap(px(space::TINY))
            .child(action_menu(
                cx,
                "subjects",
                subject_label,
                self.subject_menu_items(false),
            ))
            .child(action_menu(
                cx,
                "exercises",
                exercise_label,
                self.exercise_menu_items(),
            ))
    }
    fn practice_offer(&self, cx: &Cx, offer: &practice::Recommendation) -> Option<Stateful<Div>> {
        let cramped = viewport().height < 600.;
        let (_, c, _, l) = self.lib.lookup(offer.key())?;
        let (heading, reason, action, symbol, color) = match offer {
            practice::Recommendation::RetryMissed { count, .. } => (
                format!("Retry missed · {count}"),
                "Try your most recent miss again".to_owned(),
                "Start retry",
                "rotate-ccw",
                colors().flame,
            ),
            practice::Recommendation::ReviewDue { since, .. } => {
                let when = if *since < today() {
                    format!("Overdue since {since}")
                } else {
                    "Returned today".to_owned()
                };
                (
                    "Review due".to_owned(),
                    format!("{when} · scheduled review"),
                    "Start review",
                    "rotate-ccw",
                    colors().accent,
                )
            }
            practice::Recommendation::ContinueCourse { .. } => (
                "Continue practice".to_owned(),
                "Resume your draft".to_owned(),
                "Continue",
                "pencil",
                colors().green,
            ),
            practice::Recommendation::NextInCourse { .. } => (
                "Next in your course".to_owned(),
                "First unfinished lesson".to_owned(),
                "Start lesson",
                "play",
                colors().accent,
            ),
            practice::Recommendation::Suggested { .. } => (
                "Suggested practice".to_owned(),
                "Next on your path".to_owned(),
                "Start lesson",
                "play",
                colors().accent,
            ),
        };
        let key = offer.key().to_owned();
        let meta = if viewport().inner() < 600. {
            format!("{reason}  ·  {}", l.exercise.label())
        } else {
            format!("{reason}  ·  {}  ·  {}", c.title, l.exercise.label())
        };
        Some(
            tap(
                cx,
                format!("{action} · {} · {meta}", l.title),
                Act::Go(Page::Study(key)),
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
            .py(px(if cramped { space::XXS } else { space::SM }))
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
                            .gap(px(if cramped { space::TINY } else { space::XXS }))
                            .when(!cramped, |v| v.child(cap(heading)))
                            .child(
                                title(
                                    l.title.clone(),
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
                                    meta,
                                    if cramped { ty::META } else { ty::CONTROL },
                                    colors().soft,
                                )
                                .min_w_0(),
                            ),
                    )
                    .when(viewport().inner() < 600., |v| {
                        v.child(icon("arrow-right", mark::MEDIUM, color))
                    })
                    .when(viewport().inner() >= 600., |v| {
                        v.child(tag("arrow-right", action, color).flex_none())
                    }),
            ),
        )
    }
    pub fn practice(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Practice", cx);
        }
        let list = self.filtered(cx);
        let filter_buttons = practice::FILTERS.into_iter().map(|name| {
            let label = if name.is_empty() { "All" } else { name };
            chip(cx, label, name == self.filter, Act::Filter(name.into()))
        });
        let description = "Practice completed lessons or try the next task in each path. Pass a task to unlock the following lesson.";
        let cramped = viewport().height < 600.;
        let wide = look().modern()
            && viewport().inner() >= 840.
            && viewport().height >= layout::COMPACT_HEIGHT;
        let offer = practice::recommend_from(&self.lib, &self.p, &list)
            .and_then(|offer| self.practice_offer(cx, &offer));
        let heading = if cramped {
            col()
                .gap(px(space::XXS))
                .child(
                    title("Practice queue", ty::SECTION)
                        .line_height(relative(1.14))
                        .min_w_0(),
                )
                .child(
                    txt(
                        "Practice completed lessons or unlock the next task.",
                        ty::CONTROL,
                        colors().soft,
                    )
                    .line_height(relative(1.3))
                    .max_w(px(layout::SUMMARY_WIDTH)),
                )
        } else {
            intro("Practice queue", description)
        };
        let mut view = col()
            .gap(px(look().space(if cramped {
                space::TINY
            } else {
                space::MD
            })))
            .child(heading);
        if let Some(offer) = offer {
            view = view.child(offer);
        }
        let search_height = if cramped {
            COMPACT_CONTROL
        } else {
            layout::SEARCH
        };
        if wide {
            view = view
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(self.find(cx).flex_1().min_w_0())
                        .child(self.subject_menu(cx, false)),
                )
                .child(
                    row().child(
                        row()
                            .flex_wrap()
                            .p(px(space::TINY))
                            .gap(px(space::TINY))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .when(pills(), |v| v.rounded_full())
                            .bg(material::fill(Level::Frame))
                            .children(filter_buttons),
                    ),
                );
        } else if compact_practice_queue() {
            view = view.child(self.find_height(cx, search_height));
        } else {
            view = view.child(self.find_height(cx, search_height)).child(
                if viewport().inner() < 740. || viewport().height < layout::COMPACT_HEIGHT {
                    row()
                        .gap(px(space::XS))
                        .flex_wrap()
                        .child(self.subject_menu(cx, false))
                        .child(self.exercise_menu(cx))
                } else {
                    col()
                        .gap(px(space::SM))
                        .child(self.category_bar(cx, false))
                        .child(
                            row()
                                .gap(px(space::XS))
                                .flex_wrap()
                                .children(filter_buttons),
                        )
                },
            );
        }
        if list.is_empty() {
            if compact_practice_queue() {
                view = view.child(self.compact_practice_filters(cx));
            }
            return view.child(
                card()
                    .p(px(space::LG))
                    .gap(px(space::SM))
                    .child(title("Nothing in this queue yet", ty::CARD_TITLE))
                    .child(txt(
                        if self.filter == "Missed" {
                            "No unresolved mistakes. Submit an exercise; a mistake stays here until a submitted pass clears it."
                        } else {
                            "Clear filters or choose another subject. Submitted mistakes become Retry missed; passed reviews return when due."
                        },
                        ty::BODY,
                        colors().soft,
                    ))
                    .child(row().child(button(
                        cx,
                        "Clear filters",
                        "rotate-ccw",
                        Act::ClearFilters,
                        false,
                    ))),
            );
        }
        let clear =
            !self.filter.is_empty() || !self.category.is_empty() || !self.query(cx).is_empty();
        self.page_of(cx, list.len(), clear, view, |range| {
            let mut queue = col()
                .gap(px(if look().modern() {
                    layout::RULE
                } else {
                    look().space(space::MD)
                }))
                .when(look().modern() && !list.is_empty(), |v| {
                    v.bg(rgb(colors().edge))
                        .border_1()
                        .border_color(rgb(colors().strong_edge))
                        .overflow_hidden()
                        .rounded(px(look().corner(radius::CONTROL)))
                });
            for key in list[range].iter().cloned() {
                let (m, c, _, l) = self.lib.lookup(&key).unwrap();
                let status = if self.p.due(m, l) {
                    "Review due"
                } else if self.p.done(m, l) {
                    "Completed"
                } else if self.p.started(m, l) {
                    "Continue"
                } else {
                    "Start"
                };
                let separator = if cramped { " · " } else { "   ·   " };
                let mut meta = format!("{}{separator}{}", c.title, l.exercise.label());
                if self.filter == "History"
                    && let Some((_, d, ok)) =
                        self.p.history.iter().rev().find(|(k, _, _)| k == &key)
                {
                    let result = match (*ok, l.exercise.portfolio(), self.p.miss_matches(m, l, *d))
                    {
                        (true, true, _) => "Self-assessed",
                        (true, false, _) => "Pass",
                        (false, _, true) => "Retry",
                        (false, _, false) => "Past miss",
                    };
                    meta += &format!("{separator}{d}{separator}{result}")
                }
                queue = queue.child(
                    tap(
                        cx,
                        format!("{status} · {}", l.title),
                        Act::Go(Page::Study(key)),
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
                            .child(jewel(
                                self.p.done(m, l),
                                self.p.due(m, l),
                                mark::SMALL as f32,
                            ))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        title(
                                            l.title.clone(),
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
                                        txt(meta, ty::META, colors().soft)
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
                    ),
                )
            }
            queue
        })
    }
}
