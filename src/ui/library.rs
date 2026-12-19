//! Local actions and data for the shared library, plus native practice.
use super::*;
pub(super) use catalog::tile_rows;
use catalog::{COMPACT_CONTROL, back, compact_practice_queue, intro};
use std::collections::BTreeSet;

impl From<catalog::Change> for Act {
    fn from(change: catalog::Change) -> Self {
        use catalog::Change::*;
        match change {
            Category(id) => Self::Category(id),
            Kind(k) => Self::Kind(k),
            Status(s) => Self::Status(s),
            Results(n) => Self::Results(n),
            Clear => Self::ClearFilters,
        }
    }
}
impl catalog::Host for Hall {
    fn destination(&self, target: catalog::Destination<'_>) -> Act {
        use catalog::Destination::*;
        match target {
            Plan => Act::Go(Page::Plan),
            Paths => Act::Go(Page::Paths),
            Marketplace => Act::Go(Page::Shop),
            SearchCourses(q) => Act::SearchCourses(q),
            Browse(m) => Act::BrowsePath(m.id.clone()),
            Syllabus(m, c) => Act::Go(Page::Syllabus(m.id.clone(), c.id.clone())),
            Study(m, l) => Act::Go(Page::Study(m.uid(l))),
        }
    }
    fn back_link(&self, cx: &Cx, path: Option<&Module>) -> Stateful<Div> {
        match path {
            Some(m) => self.back_to(cx, &m.title, Page::Map(m.id.clone())),
            None => self.back_to(cx, "All paths", Page::Paths),
        }
    }
    fn link_to_path(&self) -> bool {
        !self
            .trail
            .last()
            .is_some_and(|v| matches!(v.page, Page::Map(_)))
    }
    fn exercise(&self, l: &Lesson) -> (&'static str, usize) {
        (l.exercise.label(), l.exercise.xp as usize)
    }
}

impl Hall {
    fn library_view(&self) -> catalog::View<'_, (&Library, &Profile)> {
        catalog::View {
            host: self,
            progress: (&self.lib, &self.p),
            index: &self.index.0,
            modules: &self.lib.modules,
            search: &self.search,
            category: &self.category,
            selection: self.selection,
            scoped: match &self.page {
                Page::Map(id) => Some(id),
                _ => None,
            },
        }
    }
    pub(super) fn find(&self, cx: &Cx) -> Div {
        self.find_height(cx, layout::SEARCH)
    }
    fn find_height(&self, _cx: &Cx, height: f32) -> Div {
        catalog::search_field(
            &self.search,
            match self.page {
                Page::Practice => "Search exercises",
                _ => "Search marketplace",
            },
            height,
        )
    }
    pub(super) fn query(&self, cx: &Cx) -> String {
        self.search.read(cx).value().trim().to_lowercase()
    }
    pub fn paths(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Learning paths", cx);
        }
        self.library_view().paths(cx)
    }
    pub fn courses(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Courses", cx);
        }
        self.library_view().courses(cx)
    }
    pub fn map(&self, id: &str, cx: &Cx) -> Div {
        self.library_view().map(id, cx)
    }
    pub fn syllabus(&self, id: &str, course: &str, cx: &Cx) -> Div {
        self.library_view().syllabus(id, course, cx)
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
        self.library_view().page_of(
            cx,
            list.len(),
            clear,
            view,
            catalog::Paging {
                noun: "exercises",
                filters: compact_practice_queue().then(|| self.compact_practice_filters(cx)),
            },
            |range| {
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
                        let result =
                            match (*ok, l.exercise.portfolio(), self.p.miss_matches(m, l, *d)) {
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
            },
        )
    }
}
