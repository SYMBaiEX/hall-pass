//! Local library adapter for the shared discovery index and GPUI catalog.
use super::*;
pub use catalog::{Kind, Selection, Status};

pub struct Index(pub(super) catalog::Index);
impl Index {
    pub fn new(lib: &Library) -> Self {
        Self(catalog::Index::new(&lib.modules, |l| &l.body))
    }
}

impl catalog::Progress for (&Library, &Profile) {
    fn done(&self, m: &Module, l: &Lesson) -> bool {
        self.1.done(m, l)
    }
    fn started(&self, m: &Module, l: &Lesson) -> bool {
        (self.1.active.split_once('/') == Some((&m.id, &l.id)) && !self.1.done(m, l))
            || self.1.started(m, l)
    }
    fn saved(&self, m: &Module, l: &Lesson) -> bool {
        self.1.bookmarks.contains(&m.uid(l))
    }
    fn prerequisite(&self, m: &Module, l: &Lesson) -> Option<&Lesson> {
        self.0
            .prerequisite(self.1, &m.uid(l), false)
            .map(|(_, l)| l)
    }
}

impl Hall {
    #[cfg(feature = "visual-tests")]
    pub fn results(&self, cx: &Cx) -> Vec<catalog::Match<'_>> {
        let path = match &self.page {
            Page::Map(id) => id,
            _ => &self.category,
        };
        self.index.0.search(
            &self.lib.modules,
            &(&self.lib, &self.p),
            &self.query(cx),
            path,
            self.selection,
        )
    }
    pub fn reset_results(&mut self) {
        self.recall.clear();
        self.selection.page = 0;
        self.scroll.set_offset(Point::default());
    }
    pub fn clear_filters(&mut self, query: String, w: &mut Window, cx: &mut Cx) {
        self.selection = Selection::default();
        self.filter.clear();
        self.category.clear();
        self.difficulty.clear();
        self.last_query = query.clone();
        self.search.update(cx, |s, cx| s.set_value(query, w, cx));
        self.reset_results();
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Selection, Status, catalog};
    use hall_pass::{Library, Profile, date, parse};

    fn fixture() -> Library {
        let mut path = parse(include_bytes!("../../templates/starter.json"), false).unwrap();
        let mut project = path.courses[0].clone();
        project.project = true;
        project.title = "Measurement project".into();
        project.id = "project".into();
        let lesson = &mut project.chapters[0].lessons[0];
        lesson.id = "review".into();
        lesson.exercise.id = "review-measurements".into();
        lesson.title = "Contrast two data sets".into();
        path.courses.push(project);
        Library {
            modules: vec![path],
            ..Default::default()
        }
    }

    #[test]
    fn metadata_and_full_text_search_agree_on_catalog_and_progress() {
        let library = fixture();
        let modules = &library.modules;
        let path = &modules[0];
        let full = catalog::Index::new(modules, |lesson| &lesson.body);
        let metadata = catalog::Index::new(modules, |_| "");
        let mut learner = Profile::default();
        let first = &path.courses[0].chapters[0].lessons[0];
        learner.submit(path, first, true, date("2026-12-15").unwrap());
        let progress = (&library, &learner);
        for index in [&metadata, &full] {
            let results = index.search(modules, &progress, "", "", Selection::default());
            assert_eq!(results.len(), 2);
            assert_eq!(results[0].course.id, "project");
            assert_eq!(results[1].completed, 1);
            let search = Selection {
                kind: Kind::Projects,
                status: Status::New,
                page: 0,
            };
            let matches = index.search(modules, &progress, "contrast sets", &path.id, search);
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].hit.unwrap().id, "review");
            assert!(
                index
                    .search(modules, &progress, "contrast", "missing", search)
                    .is_empty()
            );
            assert!(
                index
                    .search(modules, &progress, "logger", "", search)
                    .is_empty()
            );
        }
        let reading = |index: &catalog::Index| {
            index
                .search(
                    modules,
                    &progress,
                    "spaced five minutes",
                    "",
                    Selection::default(),
                )
                .len()
        };
        assert_eq!(reading(&metadata), 0);
        assert_eq!(reading(&full), 2);
    }

    #[test]
    fn metadata_search_tolerates_empty_installs_and_keeps_prerequisites() {
        let empty = Library::default();
        let profile = Profile::default();
        assert!(
            catalog::Index::new(&[], |_| "")
                .search(&[], &(&empty, &profile), "", "", Selection::default())
                .is_empty()
        );
        let library = fixture();
        let modules = &library.modules;
        let progress = (&library, &profile);
        let search = catalog::Index::new(modules, |_| "");
        let results = search.search(modules, &progress, "", "", Selection::default());
        assert_eq!(results[0].course.id, "time");
        assert_eq!(
            catalog::Progress::prerequisite(&progress, results[1].path, results[1].next)
                .unwrap()
                .id,
            "elapsed"
        );
    }
}
