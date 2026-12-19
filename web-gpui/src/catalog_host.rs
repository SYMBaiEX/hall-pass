//! Browser actions and progress for the same cards, lists and syllabus as Mac.
//! The catalog only contains installed modules. Never fetch an exercise to browse.
use super::*;
use catalog::{Change, Destination, Progress};

impl From<Change> for Act {
    fn from(change: Change) -> Self {
        Act::Nav(Nav::Catalog(change))
    }
}

impl Progress for &Workspace {
    fn done(&self, _: &Path, lesson: &Lesson) -> bool {
        self.stats.done(lesson)
    }
    fn started(&self, _: &Path, lesson: &Lesson) -> bool {
        self.progress["last"].as_str() == Some(lesson.id.as_str())
    }
    fn prerequisite(&self, _: &Path, lesson: &Lesson) -> Option<&Lesson> {
        let pos = self.locate(&lesson.id)?;
        if self.stats.available(pos) {
            return None;
        }
        let (course, index) = self.stats.front[pos.0]?;
        self.paths[pos.0].courses[course].lessons().nth(index)
    }
}

impl catalog::Host for Workspace {
    fn destination(&self, target: Destination<'_>) -> Act {
        let path_index = |m: &Path| {
            self.paths
                .iter()
                .position(|p| p.id == m.id)
                .expect("installed path")
        };
        match target {
            Destination::Plan => to(Plan),
            Destination::Paths => to(Paths),
            Destination::Marketplace => to(Marketplace),
            Destination::SearchCourses(q) => Act::Nav(Nav::SearchCourses(q)),
            Destination::Browse(m) => Act::Nav(Nav::Browse(path_index(m))),
            Destination::Syllabus(m, course) => {
                let c = m
                    .courses
                    .iter()
                    .position(|v| v.id == course.id)
                    .expect("installed course");
                Act::Nav(Nav::Syllabus(path_index(m), c))
            }
            Destination::Study(_, lesson) => Act::Nav(Nav::Open(
                self.locate(&lesson.id).expect("installed lesson"),
            )),
        }
    }

    fn back_link(&self, cx: &Cx, path: Option<&Path>) -> Stateful<Div> {
        if path.is_some() {
            catalog::back(cx, "Back to courses", to(Courses))
        } else {
            catalog::back(cx, "All paths", to(Paths))
        }
    }

    fn link_to_path(&self) -> bool {
        true
    }

    fn exercise(&self, lesson: &Lesson) -> (&'static str, usize) {
        (Exercise::kind_label(&lesson.kind), lesson.xp)
    }
}

impl Workspace {
    pub(super) fn init_catalog(&mut self, w: &mut Window, cx: &mut Cx) {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search library"));
        cx.subscribe(&search, |v, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                v.catalog_filters.selection.page = 0;
                v.catalog_filters.scroll.set_offset(Point::default());
                cx.notify();
            }
        })
        .detach();
        self.catalog_search = Some(search);
    }

    pub(super) fn catalog_change(&mut self, change: Change, w: &mut Window, cx: &mut Cx) {
        let filters = &mut self.catalog_filters;
        filters.selection.page = 0;
        filters.scroll.set_offset(Point::default());
        match change {
            Change::Kind(k) => filters.selection.kind = k,
            Change::Status(s) => filters.selection.status = s,
            Change::Category(id) => filters.category = id,
            Change::Results(n) => filters.selection.page = n,
            Change::Clear => {
                filters.selection = Default::default();
                filters.category.clear();
                self.catalog_search
                    .as_ref()
                    .unwrap()
                    .update(cx, |f, cx| f.set_value("", w, cx))
            }
        }
        cx.notify()
    }

    pub(super) fn catalog(&self, cx: &Cx) -> Div {
        let Some(path) = self.paths.get(self.path) else {
            return col().child(link(cx, "Browse the Marketplace", to(Marketplace)));
        };
        let catalog = catalog::View {
            host: self,
            progress: self,
            modules: &self.paths,
            index: &self.catalog_index,
            search: self.catalog_search.as_ref().unwrap(),
            category: &self.catalog_filters.category,
            selection: self.catalog_filters.selection,
            scoped: (self.page == PathMap).then_some(&path.id),
        };
        match self.page {
            Paths => catalog.paths(cx),
            Courses => catalog.courses(cx),
            PathMap => catalog.map(&path.id, cx),
            Lessons => catalog.syllabus(&path.id, &path.courses[self.course].id, cx),
            _ => unreachable!("catalog page"),
        }
    }
}
