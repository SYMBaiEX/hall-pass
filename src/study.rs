//! A suggested route across the official modules. Content, grades and credit
//! still belong to their original modules, including when visited directly.
use crate::{Lesson, Library, Module};

mod plan;
pub use plan::{PLAN, Stage};

/// Keep the stage order, but number only the stages the learner can actually open.
pub fn installed_stages(lib: &Library) -> impl Iterator<Item = &'static Stage> + '_ {
    PLAN.iter().filter(|stage| stage.iter(lib).next().is_some())
}

fn section<'a>(
    key: &'static str,
    lib: &'a Library,
) -> impl Iterator<Item = (&'a Module, &'a Lesson)> {
    let (path, unit) = plan::selector(key);
    lib.modules
        .iter()
        .find(|m| m.id.strip_prefix("org.hallpass.") == Some(path))
        .into_iter()
        .flat_map(move |m| {
            m.courses
                .iter()
                .filter(move |c| plan::covers(unit, &c.id))
                .flat_map(move |c| {
                    c.chapters
                        .iter()
                        .flat_map(|h| &h.lessons)
                        .map(move |l| (m, l))
                })
        })
}

impl Stage {
    /// Cross-subject titles and checkpoints apply only with all paths present.
    pub fn fully_installed(&self, lib: &Library) -> bool {
        self.sections
            .split_whitespace()
            .all(|key| section(key, lib).next().is_some())
    }

    pub fn iter<'a>(
        &self,
        lib: &'a Library,
    ) -> impl Iterator<Item = (&'a Module, &'a Lesson)> + use<'a> {
        self.sections
            .split_whitespace()
            .flat_map(move |key| section(key, lib))
    }
    pub fn lessons<'a>(&self, lib: &'a Library) -> Vec<(&'a Module, &'a Lesson)> {
        self.iter(lib).collect()
    }
}

pub fn route(lib: &Library) -> impl Iterator<Item = (&Module, &Lesson)> {
    PLAN.iter().flat_map(move |stage| stage.iter(lib))
}
