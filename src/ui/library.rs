//! Local actions and data for the shared library, plus native practice.
use super::*;
use catalog::back;
pub(super) use catalog::tile_rows;
use std::collections::BTreeSet;

impl From<catalog::Change> for Act {
    fn from(change: catalog::Change) -> Self {
        use catalog::Change::*;
        match change {
            Category(id) => Self::Category(id),
            ShowPrerequisite(id) => Self::ShowPrerequisite(id),
            Kind(k) => Self::Kind(k),
            Status(s) => Self::Status(s),
            Results(n) => Self::Results(n),
            Clear => Self::ClearFilters,
            PracticeFilter(filter) => Self::Filter(filter),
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
            None => self.back_to(
                cx,
                if cfg!(target_os = "macos") {
                    "My paths"
                } else {
                    "All paths"
                },
                Page::Paths,
            ),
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
    #[cfg(target_os = "macos")]
    fn current_path(&self) -> Option<String> {
        let next = self.lib.next(&self.p)?;
        self.lib
            .lookup(&next)
            .map(|(module, _, _, _)| module.id.clone())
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
                _ => "Search paths",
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
        self.library_view()
            .syllabus(id, course, self.explained_lock.as_deref(), cx)
    }
    fn back_to(&self, cx: &Cx, label: &str, page: Page) -> Stateful<Div> {
        let (text, act) = match self.trail.last().map(|v| &v.page) {
            Some(Page::Courses) => ("Back to courses", Act::Back),
            Some(Page::Paths) => (
                if cfg!(target_os = "macos") {
                    "Back to my paths"
                } else {
                    "All paths"
                },
                Act::Back,
            ),
            Some(Page::Home) => (
                if cfg!(target_os = "macos") {
                    "Back to home"
                } else {
                    "Dashboard"
                },
                Act::Back,
            ),
            Some(Page::Practice) => ("Practice", Act::Back),
            Some(Page::Shop) => (
                if cfg!(target_os = "macos") {
                    "Back to Explore"
                } else {
                    "Marketplace"
                },
                Act::Back,
            ),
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
    pub fn filtered(&self, cx: &Cx) -> Vec<String> {
        practice::available(
            &self.lib,
            &self.p,
            &self.query(cx),
            &self.category,
            &self.filter,
        )
    }
    fn practice_offer(&self, offer: &practice::Recommendation) -> Option<catalog::QueueOffer> {
        let (_, c, _, l) = self.lib.lookup(offer.key())?;
        let (heading, reason, action, symbol, color) = match offer {
            practice::Recommendation::RetryMissed { count, .. } => (
                format!("Retry missed · {count}"),
                if cfg!(target_os = "macos") {
                    "Try your most recent missed answer again"
                } else {
                    "Try your most recent miss again"
                }
                .to_owned(),
                "Start retry",
                "rotate-ccw",
                colors().flame,
            ),
            practice::Recommendation::ReviewDue { since, .. } => {
                let when = if *since < today() {
                    format!("Overdue since {since}")
                } else if cfg!(target_os = "macos") {
                    "Ready to review today".to_owned()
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
        Some(catalog::QueueOffer {
            title: l.title.clone(),
            course: c.title.clone(),
            exercise: l.exercise.label(),
            heading,
            reason,
            label: action,
            symbol,
            color,
            action: Act::Go(Page::Study(offer.key().to_owned())),
        })
    }
    pub fn practice(&self, cx: &Cx) -> Div {
        if self.lib.modules.is_empty() {
            return self.empty_library("Practice", cx);
        }
        let keys = self.filtered(cx);
        let offer = practice::recommend_from(&self.lib, &self.p, &keys)
            .and_then(|offer| self.practice_offer(&offer));
        let row_at = |index: usize| {
            let key = &keys[index];
            let (m, c, _, l) = self.lib.lookup(key).unwrap();
            let status = if self.p.due(m, l) {
                "Review due"
            } else if self.p.done(m, l) {
                "Completed"
            } else if self.p.started(m, l) {
                "Continue"
            } else {
                "Start"
            };
            let separator = " · ";
            let mut meta = format!("{}{separator}{}", c.title, l.exercise.label());
            if self.filter == "History"
                && let Some((_, d, ok)) = self.p.history.iter().rev().find(|(k, _, _)| k == key)
            {
                let result = match (*ok, l.exercise.portfolio(), self.p.miss_matches(m, l, *d)) {
                    (true, true, _) => "Self-assessed",
                    (true, false, _) => "Pass",
                    (false, _, true) => "Retry",
                    (false, _, false) => "Past miss",
                };
                meta += &format!("{separator}{d}{separator}{result}")
            }
            catalog::QueueRow {
                #[cfg(target_os = "macos")]
                bookmark: (key.clone(), self.p.bookmarks.contains(key)),
                title: l.title.clone(),
                meta,
                status,
                done: self.p.done(m, l),
                due: self.p.due(m, l),
                action: Act::Go(Page::Study(key.clone())),
            }
        };
        // The same filtered queue owns eligibility. A completion alone cannot
        // open a removed, edited or newly locked exercise.
        let entries: Vec<_> = keys
            .iter()
            .filter_map(|key| {
                let (m, _, _, l) = self.lib.lookup(key)?;
                if !self.p.done(m, l) {
                    return None;
                }
                let revision = lesson_twist::native_revision(&m.id, &l.id, &l.exercise);
                if revision.is_empty() || self.lib.prerequisite(&self.p, key, false).is_some() {
                    return None;
                }
                Some(recall::Entry {
                    lesson: l.id.clone(),
                    exercise: l.exercise.id.clone(),
                    revision: revision.into(),
                    path: m.id.clone(),
                    title: l.title.clone(),
                    due: self.p.due(m, l),
                    open: Act::Go(Page::Study(key.clone())),
                })
            })
            .collect();
        let quick = recall::render(&self.recall, &entries, cx);
        self.library_view()
            .practice(cx, &self.filter, keys.len(), offer.as_ref(), quick, row_at)
    }
}
