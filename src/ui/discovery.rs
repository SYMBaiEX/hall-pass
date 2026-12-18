//! Offline discovery shared by Paths, Courses and the keyboard finder.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[default]
    All,
    Courses,
    Projects,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    #[default]
    All,
    New,
    Started,
    Complete,
    Saved,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub kind: Kind,
    pub status: Status,
    pub page: usize,
}

pub struct Match<'a> {
    pub path: &'a Module,
    pub course: &'a Course,
    pub index: usize,
    pub completed: usize,
    pub total: usize,
    pub started: bool,
    pub next: &'a Lesson,
    pub hit: Option<&'a Lesson>,
    pub lesson_hit_count: usize,
    pub rank: u8,
}

struct Unit {
    title: String,
    details: String,
    lessons: Vec<(String, String)>,
}
struct Subject {
    title: String,
    courses: Vec<Unit>,
}
pub struct Index(Vec<Subject>);
impl Index {
    pub fn new(lib: &Library) -> Self {
        Self(
            lib.modules
                .iter()
                .map(|m| Subject {
                    title: format!("{} {}", m.title, m.category).to_lowercase(),
                    courses: m
                        .courses
                        .iter()
                        .map(|c| Unit {
                            title: c.title.to_lowercase(),
                            details: format!(
                                "{} {} {}",
                                c.section,
                                c.description,
                                c.chapters
                                    .iter()
                                    .map(|h| h.title.as_str())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                            .to_lowercase(),
                            lessons: c
                                .lessons()
                                .iter()
                                .map(|l| (l.title.to_lowercase(), l.body.to_lowercase()))
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
        )
    }

    pub fn search<'a>(
        &self,
        lib: &'a Library,
        p: &Profile,
        query: &str,
        path: &str,
        selection: Selection,
    ) -> Vec<Match<'a>> {
        let terms: Vec<_> = query.split_whitespace().collect();
        let phrase = terms.join(" ");
        let mut results = Vec::new();
        for (m, subject) in lib.modules.iter().zip(&self.0) {
            if !path.is_empty() && m.id != path {
                continue;
            }
            for (index, (course, unit)) in m.courses.iter().zip(&subject.courses).enumerate() {
                if matches!(
                    (selection.kind, course.project),
                    (Kind::Courses, true) | (Kind::Projects, false)
                ) {
                    continue;
                }
                let Some((rank, lesson)) = unit.find(&terms, &phrase, subject) else {
                    continue;
                };
                let lessons = course.lessons();
                let completed = p.count(m, &lessons);
                let total = lessons.len();
                let active = lessons
                    .iter()
                    .copied()
                    .find(|l| p.active.split_once('/') == Some((&m.id, &l.id)) && !p.done(m, l));
                let started =
                    completed > 0 || active.is_some() || lessons.iter().any(|l| p.started(m, l));
                let saved = || {
                    lessons
                        .iter()
                        .copied()
                        .find(|l| p.bookmarks.contains(&m.uid(l)))
                };
                let include = match selection.status {
                    Status::All => true,
                    Status::Complete => completed == total,
                    Status::Started => started && completed < total,
                    Status::New => !started,
                    Status::Saved => saved().is_some(),
                };
                if !include {
                    continue;
                }
                let next = lessons
                    .iter()
                    .copied()
                    .find(|l| !p.done(m, l))
                    .unwrap_or(lessons[0]);
                let mut add = |hit, lesson_hit_count| {
                    results.push(Match {
                        path: m,
                        course,
                        index,
                        completed,
                        total,
                        started,
                        next,
                        hit,
                        lesson_hit_count,
                        rank,
                    });
                };
                let expand = selection.status == Status::Saved || rank == 2;
                let hits: Vec<_> = if expand {
                    lessons
                        .iter()
                        .zip(&unit.lessons)
                        .filter_map(|(l, (title, body))| {
                            if selection.status == Status::Saved && !p.bookmarks.contains(&m.uid(l))
                            {
                                return None;
                            }
                            if rank == 2 && !named(title, &terms) {
                                return None;
                            }
                            if rank == 5 && !contains(body, &phrase) {
                                return None;
                            }
                            Some(*l)
                        })
                        .collect()
                } else {
                    lesson.map(|i| lessons[i]).into_iter().collect()
                };
                if hits.is_empty() {
                    if !expand {
                        add(None, 0);
                    }
                } else {
                    let lesson_hit_count = hits.len();
                    for hit in hits {
                        add(Some(hit), lesson_hit_count);
                    }
                }
            }
        }
        // Rank first, then put actionable work ahead of locked material. Locked
        // courses precede project checkpoints, and completed units remain
        // available as review at the end.
        results.sort_by_key(|r| {
            let stage: u8 = if r.completed == r.total {
                3
            } else if lib.prerequisite(p, &r.path.uid(r.next), false).is_none() {
                0
            } else if r.course.project {
                2
            } else {
                1
            };
            (r.rank, stage, r.index)
        });
        results
    }
}
// Do not match a short subject like "AI" inside "chain" or "training".
fn contains(text: &str, term: &str) -> bool {
    if term.len() <= 2 {
        text.split(|c: char| !c.is_alphanumeric())
            .any(|word| word == term)
    } else {
        text.contains(term)
    }
}
fn named(text: &str, terms: &[&str]) -> bool {
    terms.iter().all(|term| contains(text, term))
}
impl Unit {
    fn find(&self, terms: &[&str], phrase: &str, subject: &Subject) -> Option<(u8, Option<usize>)> {
        if terms.is_empty() {
            return Some((0, None));
        }
        if named(&self.title, terms) {
            return Some((1, None));
        }
        if self.lessons.iter().any(|(name, _)| named(name, terms)) {
            return Some((2, None));
        }
        if named(&subject.title, terms) {
            return Some((3, None));
        }
        if terms.iter().all(|term| {
            contains(&self.title, term)
                || contains(&subject.title, term)
                || contains(&self.details, term)
        }) {
            return Some((4, None));
        }
        // A phrase in the reading is weaker evidence than a chapter title.
        self.lessons
            .iter()
            .position(|(_, body)| contains(body, phrase))
            .map(|i| (5, Some(i)))
    }
}
impl Hall {
    pub fn results(&self, cx: &Cx) -> Vec<Match<'_>> {
        let path = match &self.page {
            Page::Map(id) => id,
            _ => &self.category,
        };
        self.index
            .search(&self.lib, &self.p, &self.query(cx), path, self.selection)
    }
    pub fn reset_results(&mut self) {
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
