//! Local authoring model. Opening a module makes a distinct draft; opening a
//! workshop draft restores its identity. Both save paths create new files.
use crate::content::{self, Chapter, Course, Exercise, Lesson, Module};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ui) struct Document {
    module: Module,
    selected: (usize, usize, usize),
    text: MetadataText,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    choice_text: BTreeMap<String, String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetadataText {
    minutes: String,
    objectives: String,
    prerequisites: String,
}

impl MetadataText {
    fn from_module(module: &Module) -> Self {
        Self {
            minutes: if module.minutes == 0 {
                String::new()
            } else {
                module.minutes.to_string()
            },
            objectives: module.objectives.join("\n"),
            prerequisites: module.prerequisites.join("\n"),
        }
    }

    fn minutes_value(&self) -> Result<u32> {
        if self.minutes.trim().is_empty() {
            Ok(0)
        } else {
            self.minutes
                .trim()
                .parse()
                .context("Enter estimated minutes as a whole number")
        }
    }

    fn matches(&self, module: &Module) -> bool {
        self.minutes_value().unwrap_or_default() == module.minutes
            && (self.objectives == module.objectives.join("\n")
                || lines(&self.objectives) == module.objectives)
            && (self.prerequisites == module.prerequisites.join("\n")
                || lines(&self.prerequisites) == module.prerequisites)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    workshop: u16,
    document: Document,
}

#[derive(Serialize)]
struct DraftSnapshot<'a> {
    workshop: u16,
    document: &'a Document,
}

#[derive(Clone)]
pub(in crate::ui) struct Fields {
    pub module_id: String,
    pub module_title: String,
    pub module_description: String,
    pub author: String,
    pub license: String,
    pub category: String,
    pub difficulty: String,
    pub objectives: String,
    pub prerequisites: String,
    pub minutes: String,
    pub course_title: String,
    pub course_description: String,
    pub course_section: String,
    pub project: bool,
    pub chapter_title: String,
    pub lesson_title: String,
    pub primer: String,
    pub body: String,
    pub example: String,
    pub task: String,
    pub solution: String,
    pub hint: String,
    pub feedback: String,
    pub short_answer: bool,
    pub choice: bool,
    pub line_choices: bool,
    pub options: String,
    pub exercise_kind: String,
}

fn draft_id() -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!(
        "local.workshop.draft-{time}-{}-{sequence}",
        std::process::id()
    )
}

fn blank_lesson(id: String, exercise: String) -> Lesson {
    Lesson {
        id,
        title: String::new(),
        body: String::new(),
        primer: String::new(),
        example: String::new(),
        assets: Vec::new(),
        sources: Vec::new(),
        exercise: Exercise {
            id: exercise,
            kind: "answer".into(),
            task: String::new(),
            solution: String::new(),
            hint: String::new(),
            feedback: String::new(),
            xp: 10,
            options: Vec::new(),
            min_words: 0,
            max_words: 0,
            starter: String::new(),
            files: BTreeMap::new(),
            tests: String::new(),
            expected: String::new(),
            compare_oracle: false,
        },
    }
}

fn blank_chapter(id: String, lesson: Lesson) -> Chapter {
    Chapter {
        id,
        title: String::new(),
        lessons: vec![lesson],
    }
}

fn blank_course(id: String, chapter: Chapter) -> Course {
    Course {
        id,
        title: String::new(),
        section: String::new(),
        description: String::new(),
        project: false,
        chapters: vec![chapter],
    }
}

fn next_id<'a>(prefix: &str, values: impl Iterator<Item = &'a str>) -> String {
    let ids: HashSet<_> = values.collect();
    let mut number = ids.len() + 1;
    loop {
        let id = format!("{prefix}-{number}");
        if !ids.contains(id.as_str()) {
            return id;
        }
        number += 1;
    }
}

fn move_selected<T>(items: &mut Vec<T>, selected: &mut usize, delta: isize) -> bool {
    let Some(next) = selected
        .checked_add_signed(delta)
        .filter(|&index| index < items.len())
    else {
        return false;
    };
    if next == *selected {
        return false;
    }
    let item = items.remove(*selected);
    items.insert(next, item);
    *selected = next;
    true
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Document {
    pub(in crate::ui) fn new() -> Self {
        let date = chrono::Local::now().date_naive().to_string();
        let version = semver::Version::parse(content::APP).expect("application SemVer");
        Self {
            module: Module {
                format: 1,
                id: draft_id(),
                version: "0.1.0".into(),
                requires: format!("^{}.{}", version.major, version.minor),
                title: String::new(),
                description: String::new(),
                author: String::new(),
                license: String::new(),
                category: String::new(),
                difficulty: "Beginner".into(),
                tags: Vec::new(),
                objectives: Vec::new(),
                prerequisites: Vec::new(),
                minutes: 0,
                published: date.clone(),
                revised: date,
                dependencies: BTreeMap::new(),
                assets: Vec::new(),
                certificate: false,
                courses: vec![blank_course(
                    "course-1".into(),
                    blank_chapter(
                        "chapter-1".into(),
                        blank_lesson("lesson-1".into(), "exercise-1".into()),
                    ),
                )],
            },
            selected: (0, 0, 0),
            text: MetadataText::default(),
            choice_text: BTreeMap::new(),
        }
    }

    pub(super) fn starter() -> Result<Self> {
        Self::open_bytes(include_bytes!("../../../../templates/starter.json"))
    }

    pub(in crate::ui) fn open(path: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        File::open(path)
            .context("Could not open the selected course file")?
            .take(content::MAX + 1)
            .read_to_end(&mut bytes)
            .context("Could not read the selected course file")?;
        Self::open_bytes(&bytes)
    }

    fn open_bytes(bytes: &[u8]) -> Result<Self> {
        let is_draft = content::decode::<serde_json::Value>(bytes)
            .context("Could not read a Hall Pass module or workshop draft")?
            .get("workshop")
            .is_some();
        if is_draft {
            let draft: DraftFile =
                content::decode(bytes).context("Could not read this workshop draft")?;
            ensure!(draft.workshop == 1, "Unsupported workshop draft version");
            let mut document = draft.document;
            ensure!(
                document.module.format == 1,
                "Open a Hall Pass format 1 module"
            );
            ensure!(
                document.module.id.starts_with("local.workshop.")
                    && content::namespace(&document.module.id),
                "This workshop draft has an invalid module id"
            );
            ensure!(
                document.text.matches(&document.module),
                "Workshop draft metadata does not match its module"
            );
            ensure!(
                !document.module.courses.is_empty()
                    && document
                        .module
                        .courses
                        .iter()
                        .all(|course| !course.chapters.is_empty()
                            && course
                                .chapters
                                .iter()
                                .all(|chapter| !chapter.lessons.is_empty())),
                "Workshop draft is missing a course, chapter or lesson"
            );
            for (id, raw) in &document.choice_text {
                let mut matches = document.module.ordered().filter(|lesson| &lesson.id == id);
                let lesson = matches
                    .next()
                    .context("Workshop draft refers to a missing choice lesson")?;
                ensure!(
                    matches.next().is_none()
                        && lesson.exercise.kind == "pick"
                        && (raw == &lesson.exercise.options.join("\n")
                            || lines(raw) == lesson.exercise.options),
                    "Workshop draft choice text does not match its exercise"
                );
            }
            let (c, h, l) = document.selected;
            ensure!(
                document.select(c, h, l),
                "Workshop draft has an invalid lesson selection"
            );
            return Ok(document);
        }
        // Native modules may also need repair. Decode typed data without
        // evaluating exercises; the native parser will validate at export.
        let mut module: Module =
            content::decode(bytes).context("Could not read a Hall Pass module")?;
        ensure!(module.format == 1, "Open a Hall Pass format 1 module");
        // This is a separate draft, even if the selected file used a reserved
        // official id. Keep every other original field and all exercise kinds.
        module.id = draft_id();
        let text = MetadataText::from_module(&module);
        let mut document = Self {
            module,
            selected: (0, 0, 0),
            text,
            choice_text: BTreeMap::new(),
        };
        document.ensure_structure();
        Ok(document)
    }

    fn ensure_structure(&mut self) {
        // Invalid empty containers can be repaired in the editor without
        // discarding any of the selected file's existing material.
        if self.module.courses.is_empty() {
            self.module.courses.push(blank_course(
                "course-1".into(),
                blank_chapter(
                    "chapter-1".into(),
                    blank_lesson("lesson-1".into(), "exercise-1".into()),
                ),
            ));
        }
        for c in 0..self.module.courses.len() {
            if self.module.courses[c].chapters.is_empty() {
                let chapter = self.new_chapter();
                self.module.courses[c].chapters.push(chapter);
            }
            for h in 0..self.module.courses[c].chapters.len() {
                if self.module.courses[c].chapters[h].lessons.is_empty() {
                    let lesson = self.new_lesson();
                    self.module.courses[c].chapters[h].lessons.push(lesson);
                }
            }
        }
    }

    pub(in crate::ui) fn module(&self) -> &Module {
        &self.module
    }

    pub(in crate::ui) fn selection(&self) -> (usize, usize, usize) {
        self.selected
    }

    pub(in crate::ui) fn select(&mut self, course: usize, chapter: usize, lesson: usize) -> bool {
        if self
            .module
            .courses
            .get(course)
            .and_then(|c| c.chapters.get(chapter))
            .and_then(|h| h.lessons.get(lesson))
            .is_none()
        {
            return false;
        }
        self.selected = (course, chapter, lesson);
        true
    }

    pub(in crate::ui) fn snapshot(&self) -> Fields {
        let (c, h, l) = self.selected;
        let module = &self.module;
        let course = &module.courses[c];
        let chapter = &course.chapters[h];
        let lesson = &chapter.lessons[l];
        let exercise = &lesson.exercise;
        Fields {
            module_id: module.id.clone(),
            module_title: module.title.clone(),
            module_description: module.description.clone(),
            author: module.author.clone(),
            license: module.license.clone(),
            category: module.category.clone(),
            difficulty: module.difficulty.clone(),
            objectives: self.text.objectives.clone(),
            prerequisites: self.text.prerequisites.clone(),
            minutes: self.text.minutes.clone(),
            course_title: course.title.clone(),
            course_description: course.description.clone(),
            course_section: course.section.clone(),
            project: course.project,
            chapter_title: chapter.title.clone(),
            lesson_title: lesson.title.clone(),
            primer: lesson.primer.clone(),
            body: lesson.body.clone(),
            example: lesson.example.clone(),
            task: exercise.task.clone(),
            solution: exercise.solution.clone(),
            hint: exercise.hint.clone(),
            feedback: exercise.feedback.clone(),
            short_answer: exercise.kind == "answer",
            choice: exercise.kind == "pick",
            line_choices: exercise.kind == "pick"
                && exercise.options.iter().all(|value| {
                    !value.contains(['\r', '\n']) && value.trim() == value && !value.is_empty()
                }),
            options: self
                .choice_text
                .get(&lesson.id)
                .cloned()
                .unwrap_or_else(|| exercise.options.join("\n")),
            exercise_kind: exercise.label().into(),
        }
    }

    pub(in crate::ui) fn apply(&mut self, fields: Fields) -> Result<()> {
        let (c, h, l) = self.selected;
        let lesson = &self.module.courses[c].chapters[h].lessons[l];
        let changed_options = lesson.exercise.kind == "pick"
            && fields.options
                != self
                    .choice_text
                    .get(&lesson.id)
                    .cloned()
                    .unwrap_or_else(|| lesson.exercise.options.join("\n"));
        if changed_options {
            ensure!(
                self.module
                    .ordered()
                    .filter(|item| item.id == lesson.id)
                    .count()
                    == 1,
                "Remove the duplicate lesson id before editing its choices"
            );
        }
        self.text.minutes = fields.minutes;
        let minutes = self.text.minutes_value().unwrap_or_default();
        let module = &mut self.module;
        module.title = fields.module_title;
        module.description = fields.module_description;
        module.author = fields.author;
        module.license = fields.license;
        module.category = fields.category;
        module.difficulty = fields.difficulty;
        module.minutes = minutes;
        // Keeping unchanged lists as-is preserves unusual original formatting,
        // including values with embedded newlines and intentionally empty rows.
        if fields.objectives != self.text.objectives {
            module.objectives = lines(&fields.objectives);
            self.text.objectives = fields.objectives;
        }
        if fields.prerequisites != self.text.prerequisites {
            module.prerequisites = lines(&fields.prerequisites);
            self.text.prerequisites = fields.prerequisites;
        }
        let course = &mut module.courses[c];
        course.title = fields.course_title;
        course.description = fields.course_description;
        course.section = fields.course_section;
        course.project = fields.project;
        let chapter = &mut course.chapters[h];
        chapter.title = fields.chapter_title;
        let lesson = &mut chapter.lessons[l];
        lesson.title = fields.lesson_title;
        lesson.primer = fields.primer;
        lesson.body = fields.body;
        lesson.example = fields.example;
        lesson.exercise.task = fields.task;
        lesson.exercise.hint = fields.hint;
        lesson.exercise.feedback = fields.feedback;
        // Only the two authorable exercise types expose their solutions.
        // Other exercises retain their original rubrics, files and settings.
        if matches!(lesson.exercise.kind.as_str(), "answer" | "pick") {
            lesson.exercise.solution = fields.solution;
        }
        if changed_options {
            lesson.exercise.options = lines(&fields.options);
            if fields.options == lesson.exercise.options.join("\n") {
                self.choice_text.remove(&lesson.id);
            } else {
                self.choice_text.insert(lesson.id.clone(), fields.options);
            }
        }
        Ok(())
    }

    fn new_lesson(&self) -> Lesson {
        blank_lesson(
            next_id(
                "lesson",
                self.module.ordered().map(|lesson| lesson.id.as_str()),
            ),
            next_id(
                "exercise",
                self.module
                    .ordered()
                    .map(|lesson| lesson.exercise.id.as_str()),
            ),
        )
    }

    fn new_chapter(&self) -> Chapter {
        let ids = self
            .module
            .courses
            .iter()
            .flat_map(|course| &course.chapters)
            .map(|chapter| chapter.id.as_str());
        blank_chapter(next_id("chapter", ids), self.new_lesson())
    }

    fn check_lesson_limit(&self) -> Result<()> {
        ensure!(
            self.module.ordered().count() < 2000,
            "Split modules over 2000 lessons"
        );
        Ok(())
    }

    fn insert_lesson(&mut self, lesson: Lesson) {
        let (c, h, l) = self.selected;
        self.module.courses[c].chapters[h]
            .lessons
            .insert(l + 1, lesson);
        self.selected = (c, h, l + 1);
    }

    pub(in crate::ui) fn add_lesson(&mut self) -> Result<()> {
        self.check_lesson_limit()?;
        let lesson = self.new_lesson();
        self.insert_lesson(lesson);
        Ok(())
    }

    pub(in crate::ui) fn add_choice_lesson(&mut self) -> Result<()> {
        self.check_lesson_limit()?;
        let mut lesson = self.new_lesson();
        lesson.exercise.kind = "pick".into();
        self.insert_lesson(lesson);
        Ok(())
    }

    pub(in crate::ui) fn duplicate_lesson(&mut self) -> Result<()> {
        self.check_lesson_limit()?;
        let (c, h, l) = self.selected;
        let mut lesson = self.module.courses[c].chapters[h].lessons[l].clone();
        let raw = self.choice_text.get(&lesson.id).cloned();
        let fresh = self.new_lesson();
        lesson.id = fresh.id;
        lesson.exercise.id = fresh.exercise.id;
        if let Some(raw) = raw {
            self.choice_text.insert(lesson.id.clone(), raw);
        }
        self.insert_lesson(lesson);
        Ok(())
    }

    pub(in crate::ui) fn remove_selected_lesson(&mut self) -> Result<()> {
        ensure!(
            self.module.ordered().count() > 1,
            "Keep at least one lesson in the module"
        );
        let (c, h, l) = self.selected;
        let lessons = &mut self.module.courses[c].chapters[h].lessons;
        let removed = lessons.remove(l);
        self.choice_text.remove(&removed.id);
        if !lessons.is_empty() {
            self.selected = (c, h, l.min(lessons.len() - 1));
            return Ok(());
        }
        let chapters = &mut self.module.courses[c].chapters;
        chapters.remove(h);
        if !chapters.is_empty() {
            self.selected = if h < chapters.len() {
                (c, h, 0)
            } else {
                (c, h - 1, chapters[h - 1].lessons.len() - 1)
            };
            return Ok(());
        }
        self.module.courses.remove(c);
        self.selected = if c < self.module.courses.len() {
            (c, 0, 0)
        } else {
            let chapters = &self.module.courses[c - 1].chapters;
            let h = chapters.len() - 1;
            (c - 1, h, chapters[h].lessons.len() - 1)
        };
        Ok(())
    }

    pub(in crate::ui) fn add_chapter(&mut self) -> Result<()> {
        self.check_lesson_limit()?;
        let chapter = self.new_chapter();
        let (c, _, _) = self.selected;
        let chapters = &mut self.module.courses[c].chapters;
        self.selected = (c, chapters.len(), 0);
        chapters.push(chapter);
        Ok(())
    }

    pub(in crate::ui) fn add_course(&mut self) -> Result<()> {
        self.check_lesson_limit()?;
        ensure!(
            self.module.courses.len() < 50,
            "Split modules over 50 courses"
        );
        let id = next_id(
            "course",
            self.module.courses.iter().map(|course| course.id.as_str()),
        );
        let chapter = self.new_chapter();
        let course = blank_course(id, chapter);
        self.selected = (self.module.courses.len(), 0, 0);
        self.module.courses.push(course);
        Ok(())
    }

    pub(super) fn move_course(&mut self, delta: isize) {
        move_selected(&mut self.module.courses, &mut self.selected.0, delta);
    }

    pub(super) fn move_chapter(&mut self, delta: isize) {
        let chapters = &mut self.module.courses[self.selected.0].chapters;
        move_selected(chapters, &mut self.selected.1, delta);
    }

    pub(in crate::ui) fn move_lesson(&mut self, delta: isize) -> bool {
        let (c, h, _) = self.selected;
        let lessons = &mut self.module.courses[c].chapters[h].lessons;
        move_selected(lessons, &mut self.selected.2, delta)
    }

    pub(in crate::ui) fn guidance(&self) -> Vec<String> {
        let mut guidance = Vec::new();
        let module = &self.module;
        if module.description.trim().is_empty()
            || module.objectives.iter().all(|item| item.trim().is_empty())
        {
            guidance.push("Describe who this course is for, why it matters and what a learner will be able to do.".into());
        }
        if let Some(first) = module.ordered().next() {
            if first.primer.trim().is_empty() {
                guidance.push("Introduce the first principle and the context behind it before asking the learner to apply it.".into());
            }
            if first.example.trim().is_empty() {
                guidance.push(
                    "Give the opening lesson a worked example with a visible step and result."
                        .into(),
                );
            }
        }
        let (c, h, l) = self.selected;
        let lesson = &module.courses[c].chapters[h].lessons[l];
        if lesson.title.trim().is_empty() || lesson.body.trim().is_empty() {
            guidance.push(
                "Name this lesson and explain the idea in your own words before the exercise."
                    .into(),
            );
        }
        if lesson.exercise.task.trim().is_empty() || lesson.exercise.solution.trim().is_empty() {
            guidance.push(
                "Give one concrete exercise and define what counts as the correct response.".into(),
            );
        }
        if lesson.exercise.kind == "pick" && !(2..=12).contains(&lesson.exercise.options.len()) {
            guidance.push("Enter two to twelve distinct choices, one per line.".into());
        }
        if lesson.exercise.kind == "pick"
            && !lesson.exercise.options.contains(&lesson.exercise.solution)
        {
            guidance.push("Choose the correct answer from the current choices.".into());
        }
        if lesson.exercise.hint.trim().is_empty() || lesson.exercise.feedback.trim().is_empty() {
            guidance.push(
                "Write a hint that points to the next step and feedback that explains the result."
                    .into(),
            );
        }
        if !module.courses.iter().any(|course| course.project) {
            guidance.push("Consider an optional final project where learners combine the skills they have practiced.".into());
        }
        guidance
    }

    fn editor_location(&self, error: &anyhow::Error) -> Option<String> {
        let details = format!("{error:#}");
        // The native validator identifies its failing records by kind and id.
        // Use exact tokens to distinguish lesson-1 from lesson-10.
        let tokens: Vec<_> = details.split_whitespace().collect();
        let refers_to = |kind: &str, id: &str| {
            tokens.windows(2).any(|pair| {
                pair[0] == kind && pair[1].trim_matches(['\'', '"', ',', ':', ';', '.']) == id
            })
        };
        for (i, course) in self.module.courses.iter().enumerate() {
            for (j, chapter) in course.chapters.iter().enumerate() {
                for (k, lesson) in chapter.lessons.iter().enumerate() {
                    if refers_to("lesson", &lesson.id) || refers_to("exercise", &lesson.exercise.id)
                    {
                        return Some(format!(
                            "Lesson editor, course {} / chapter {} / lesson {}{}",
                            i + 1,
                            j + 1,
                            k + 1,
                            if lesson.title.trim().is_empty() {
                                String::new()
                            } else {
                                format!(" ({})", lesson.title)
                            }
                        ));
                    }
                }
                if refers_to("chapter", &chapter.id) {
                    return Some(format!(
                        "Path details, course {} / chapter {}",
                        i + 1,
                        j + 1
                    ));
                }
            }
            if refers_to("course", &course.id) {
                return Some(format!("Path details, course {}", i + 1));
            }
        }
        None
    }

    pub(super) fn export_bytes(&self) -> Result<Vec<u8>> {
        let module = &self.module;
        let missing = [
            ("module title", &module.title),
            ("purpose and context", &module.description),
            ("author", &module.author),
            ("license", &module.license),
            ("category", &module.category),
            ("difficulty", &module.difficulty),
        ];
        for (label, value) in missing {
            ensure!(
                !value.trim().is_empty(),
                "Path details — fill in the {label}"
            );
        }
        ensure!(
            module.objectives.iter().any(|item| !item.trim().is_empty()),
            "Path details — add at least one learning objective"
        );
        ensure!(
            self.text
                .minutes_value()
                .context("Path details — estimated minutes")?
                > 0,
            "Path details — enter the estimated total course minutes"
        );
        let bytes = serde_json::to_vec_pretty(module).context("Could not prepare the module")?;
        // Use the exact import rules; validation never runs a code exercise.
        if let Err(error) = content::parse(&bytes, false) {
            let location = self.editor_location(&error);
            return Err(
                error.context(location.unwrap_or_else(|| "Check the module requirements".into()))
            );
        }
        Ok(bytes)
    }

    pub(super) fn draft_bytes(&self) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec_pretty(&DraftSnapshot {
            workshop: 1,
            document: self,
        })
        .context("Could not prepare the workshop draft")?;
        ensure!(
            bytes.len() as u64 <= content::MAX,
            "Workshop draft exceeds 16 MiB; split long modules or reduce assets"
        );
        Ok(bytes)
    }

    pub(super) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
        ensure!(
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json")),
            "Use the .json file extension"
        );
        // Publish a complete file at once and leave existing drafts and exports intact.
        let folder = path.parent().context("Choose a folder for this file")?;
        let mut file = tempfile::NamedTempFile::new_in(folder)
            .context("Could not create a temporary file in the selected folder")?;
        file.write_all(bytes)
            .and_then(|_| file.as_file().sync_all())
            .context("Could not finish writing the file")?;
        file.persist_noclobber(path)
            .map_err(|e| e.error)
            .context("Choose a new file name. Existing files are never replaced")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish_selected(document: &mut Document, title: &str) {
        let mut fields = document.snapshot();
        fields.module_title = "Test module".into();
        fields.module_description = "Synthetic authoring fixture".into();
        fields.author = "Test author".into();
        fields.license = "MIT".into();
        fields.category = "Test".into();
        fields.minutes = "12".into();
        fields.objectives = "Test objective".into();
        fields.course_title = "Test course".into();
        fields.course_description = "Test description".into();
        fields.course_section = "Test section".into();
        fields.chapter_title = "Test chapter".into();
        fields.lesson_title = title.into();
        fields.body = "Test body".into();
        fields.task = "Test task".into();
        fields.solution = "1".into();
        fields.hint = "Test hint".into();
        fields.feedback = "Test feedback".into();
        document.apply(fields).unwrap();
    }

    #[test]
    fn failed_export_names_editor_position_and_leaves_draft_intact() {
        let mut document = Document::new();
        let error = document.export_bytes().unwrap_err();
        assert!(format!("{error:#}").contains("Path details"));
        finish_selected(&mut document, "First");
        document.add_lesson().unwrap();
        finish_selected(&mut document, "Second");
        let mut fields = document.snapshot();
        fields.solution.clear();
        document.apply(fields).unwrap();
        let before = document.draft_bytes().unwrap();
        let error = document.export_bytes().unwrap_err();
        let detail = format!("{error:#}");
        assert!(detail.contains("Lesson editor, course 1 / chapter 1 / lesson 2 (Second)"));
        assert!(detail.contains("solution"));
        assert_eq!(document.draft_bytes().unwrap(), before);
    }

    #[test]
    fn unfinished_draft_round_trip_preserves_identity_text_order_and_selection() {
        let mut document = Document::new();
        let id = document.module.id.clone();
        let mut fields = document.snapshot();
        fields.minutes = "about 12 ".into();
        fields.objectives = "  First thought\n\nSecond thought\n".into();
        fields.prerequisites = "\nStill thinking ".into();
        fields.lesson_title = "First draft".into();
        fields.body = "Unfinished\n".into();
        document.apply(fields).unwrap();
        document.add_lesson().unwrap();
        let mut fields = document.snapshot();
        fields.lesson_title = "Second draft".into();
        document.apply(fields).unwrap();
        assert!(document.move_lesson(-1));
        assert_eq!(document.selection(), (0, 0, 0));

        let bytes = document.draft_bytes().unwrap();
        assert!(content::parse(&bytes, false).is_err());
        let reopened = Document::open_bytes(&bytes).unwrap();
        assert_eq!(reopened.module.id, id);
        assert_eq!(reopened.selection(), document.selection());
        assert_eq!(reopened.snapshot().minutes, "about 12 ");
        assert_eq!(
            reopened.snapshot().objectives,
            "  First thought\n\nSecond thought\n"
        );
        assert_eq!(reopened.snapshot().prerequisites, "\nStill thinking ");
        assert_eq!(reopened.snapshot().lesson_title, "Second draft");
        assert_eq!(
            reopened.module.courses[0].chapters[0].lessons[1].body,
            "Unfinished\n"
        );
        assert_eq!(
            serde_json::to_value(&reopened.module).unwrap(),
            serde_json::to_value(&document.module).unwrap()
        );
        assert!(reopened.export_bytes().is_err());
    }

    #[test]
    fn reopened_draft_can_be_finished_and_exported_as_an_installable_module() {
        let mut document = Document::new();
        document.add_chapter().unwrap();
        let mut reopened = Document::open_bytes(&document.draft_bytes().unwrap()).unwrap();
        assert_eq!(reopened.selection(), (0, 1, 0));
        finish_selected(&mut reopened, "Second");
        assert!(reopened.select(0, 0, 0));
        finish_selected(&mut reopened, "First");
        assert!(reopened.export_bytes().is_ok());

        let bytes = reopened.export_bytes().unwrap();
        let package = content::parse(&bytes, false).unwrap();
        assert_eq!(package.id, document.module.id);
        assert_eq!(package.ordered().count(), 2);
        assert!(
            semver::VersionReq::parse(&package.requires)
                .unwrap()
                .matches(&semver::Version::parse(content::APP).unwrap())
        );
        let separate = Document::open_bytes(&bytes).unwrap();
        assert_ne!(separate.module.id, package.id);
        let mut expected = package;
        expected.id = separate.module.id.clone();
        assert_eq!(
            serde_json::to_value(&separate.module).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
    }

    #[test]
    fn imported_exercise_and_metadata_survive_draft_without_conversion() {
        let mut source = Document::new().module;
        source.id = "org.hallpass.fixture".into();
        source.objectives = vec!["Original\ntext".into(), "".into()];
        source.tags.push("Original tag".into());
        let exercise = &mut source.courses[0].chapters[0].lessons[0].exercise;
        exercise.kind = "py".into();
        exercise.solution = "Original solution".into();
        exercise.starter = "Original starter".into();
        exercise.tests = "Original tests".into();
        exercise.expected = "Original expected".into();
        exercise
            .files
            .insert("fixture".into(), "Original file".into());
        let mut document = Document::open_bytes(&serde_json::to_vec(&source).unwrap()).unwrap();
        assert_ne!(document.module.id, source.id);
        let mut fields = document.snapshot();
        assert!(!fields.short_answer);
        fields.solution = "Do not reinterpret this exercise".into();
        fields.options = "Do not reinterpret these options".into();
        document.apply(fields).unwrap();
        let reopened = Document::open_bytes(&document.draft_bytes().unwrap()).unwrap();
        source.id = document.module.id.clone();
        assert_eq!(
            serde_json::to_value(&reopened.module).unwrap(),
            serde_json::to_value(&source).unwrap()
        );
    }

    #[test]
    fn reordering_whole_courses_and_chapters_keeps_the_selected_lesson() {
        let mut document = Document::new();
        finish_selected(&mut document, "First course");
        document.add_course().unwrap();
        finish_selected(&mut document, "First chapter");
        document.add_chapter().unwrap();
        finish_selected(&mut document, "Sibling");
        document.add_lesson().unwrap();
        finish_selected(&mut document, "Selected");
        let original = document.draft_bytes().unwrap();

        document.move_chapter(-1);
        document.move_course(-1);
        document.move_chapter(-1);
        document.move_course(-1);
        let mut reopened = Document::open_bytes(&document.draft_bytes().unwrap()).unwrap();
        assert_eq!(reopened.selection(), (0, 0, 1));
        assert_eq!(reopened.snapshot().lesson_title, "Selected");
        let titles: Vec<_> = reopened
            .module
            .ordered()
            .map(|lesson| lesson.title.as_str())
            .collect();
        assert_eq!(
            titles,
            ["Sibling", "Selected", "First chapter", "First course"]
        );

        reopened.move_course(1);
        reopened.move_chapter(1);
        assert_eq!(reopened.draft_bytes().unwrap(), original);
    }

    #[test]
    fn choice_copy_remove_and_draft_round_trip_preserve_sequence_and_exercises() {
        let mut document = Document::new();
        finish_selected(&mut document, "First");
        document.add_choice_lesson().unwrap();
        finish_selected(&mut document, "Choice");
        let mut fields = document.snapshot();
        assert!(fields.choice && !fields.short_answer);
        fields.options = "  Yes\n\nNo  \n".into();
        fields.solution = "Yes".into();
        document.apply(fields).unwrap();
        let source = document.module.courses[0].chapters[0].lessons[1].clone();

        document.add_lesson().unwrap();
        finish_selected(&mut document, "Last");
        assert!(document.select(0, 0, 1));
        document.duplicate_lesson().unwrap();
        assert_eq!(document.selection(), (0, 0, 2));
        let copy = &document.module.courses[0].chapters[0].lessons[2];
        assert_ne!(copy.id, source.id);
        assert_ne!(copy.exercise.id, source.exercise.id);
        let mut expected = source.clone();
        expected.id = copy.id.clone();
        expected.exercise.id = copy.exercise.id.clone();
        assert_eq!(
            serde_json::to_value(copy).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        assert_eq!(document.snapshot().options, "  Yes\n\nNo  \n");

        let mut fields = document.snapshot();
        fields.options = "Yes\nNo\nMaybe".into();
        fields.solution = "No".into();
        document.apply(fields).unwrap();
        let mut reopened = Document::open_bytes(&document.draft_bytes().unwrap()).unwrap();
        assert_eq!(reopened.selection(), (0, 0, 2));
        assert_eq!(reopened.snapshot().solution, "No");
        assert_eq!(reopened.snapshot().options, "Yes\nNo\nMaybe");
        assert_eq!(
            serde_json::to_value(&reopened.module.courses[0].chapters[0].lessons[1]).unwrap(),
            serde_json::to_value(&source).unwrap()
        );

        reopened.remove_selected_lesson().unwrap();
        assert_eq!(reopened.snapshot().lesson_title, "Last");
        reopened.add_chapter().unwrap();
        reopened.remove_selected_lesson().unwrap();
        assert_eq!(reopened.module.courses[0].chapters.len(), 1);
        reopened.add_course().unwrap();
        reopened.remove_selected_lesson().unwrap();
        assert_eq!(reopened.module.courses.len(), 1);
        let package = content::parse(&reopened.export_bytes().unwrap(), false).unwrap();
        assert_eq!(
            package
                .ordered()
                .map(|lesson| lesson.title.as_str())
                .collect::<Vec<_>>(),
            vec!["First", "Choice", "Last"]
        );
        assert_eq!(
            package.courses[0].chapters[0].lessons[1].exercise.options,
            ["Yes", "No"]
        );
        assert!(reopened.select(0, 0, 2));
        reopened.remove_selected_lesson().unwrap();
        reopened.remove_selected_lesson().unwrap();
        assert!(reopened.remove_selected_lesson().is_err());
        assert_eq!(reopened.module.ordered().count(), 1);
    }

    #[test]
    fn saving_a_draft_and_export_cannot_overwrite_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("draft.json");
        let second = dir.path().join("module.json");
        let document = Document::starter().unwrap();
        Document::write_new(&first, &document.draft_bytes().unwrap()).unwrap();
        let original = std::fs::read(&first).unwrap();
        assert!(Document::write_new(&first, &document.export_bytes().unwrap()).is_err());
        assert_eq!(std::fs::read(&first).unwrap(), original);
        let reopened = Document::open(&first).unwrap();
        assert_eq!(reopened.module.id, document.module.id);
        Document::write_new(&second, &reopened.export_bytes().unwrap()).unwrap();
        assert!(Document::write_new(&second, &reopened.draft_bytes().unwrap()).is_err());
        let module = content::parse(&std::fs::read(&second).unwrap(), false).unwrap();
        assert_eq!(module.id, document.module.id);
        assert_eq!(dir.path().read_dir().unwrap().count(), 2);
    }

    #[test]
    fn malformed_draft_is_not_silently_repaired_or_treated_as_module() {
        let document = Document::new();
        let mut draft: serde_json::Value =
            serde_json::from_slice(&document.draft_bytes().unwrap()).unwrap();
        draft["document"]["selected"] = serde_json::json!([0, 0, 99]);
        assert!(Document::open_bytes(&serde_json::to_vec(&draft).unwrap()).is_err());
        draft["document"]["selected"] = serde_json::json!([0, 0, 0]);
        draft["document"]["unknown"] = serde_json::json!("preserve or reject");
        assert!(Document::open_bytes(&serde_json::to_vec(&draft).unwrap()).is_err());
    }
}
