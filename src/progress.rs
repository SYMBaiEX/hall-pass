//! Local learning record. Only submitted attempts enter history. Rewards use stable IDs.
use crate::{Exercise, Lesson, Module, atomic};
use anyhow::Result;
use chrono::{Days, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::ErrorKind,
    path::Path,
};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct PracticeOrigin {
    active: String,
    in_plan: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct MissedEvidence {
    pub exercise: String,
    pub digest: String,
    pub date: NaiveDate,
}

/// The normalized exercise identity used for missed attempts and authored explanations.
pub fn fingerprint(e: &Exercise) -> String {
    let encoded = serde_json::to_vec(e).unwrap_or_default();
    format!("{:x}", Sha256::digest(encoded))
}

/// A competing draft retained in this account's snapshot until reviewed.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct DraftConflict {
    pub lesson: String,
    pub credit: String,
    pub text: String,
    pub from_device: bool,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub active: String,
    pub in_plan: bool,
    /// Practice edits and submissions belong to the open exercise. Dashboard
    /// resume still belongs to the route the learner left to practice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub practice_origin: Option<PracticeOrigin>,
    #[serde(default = "default_goal")]
    pub weekly_goal: u8,
    pub large: bool,
    pub reduce_motion: bool,
    pub completed: BTreeMap<String, NaiveDate>,
    pub points: BTreeMap<String, u16>,
    pub days: BTreeSet<NaiveDate>,
    pub bookmarks: BTreeSet<String>,
    pub notes: BTreeMap<String, String>,
    pub drafts: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub draft_conflicts: BTreeMap<String, DraftConflict>,
    // A queued resolution must not erase the alternate until the server agrees.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub draft_choices: BTreeMap<String, String>,
    // Cursor pages can arrive before a newer local edit has left the queue.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub deferred_heads: BTreeMap<String, serde_json::Value>,
    pub experiments: BTreeMap<String, String>,
    pub portfolios: BTreeMap<String, Vec<crate::WorkSample>>,
    pub reviews: BTreeMap<String, (NaiveDate, u64)>,
    pub history: Vec<(String, NaiveDate, bool)>,
    // Undated review evidence survives the rolling limit on synchronized dates.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub recalled: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub missed: BTreeMap<String, MissedEvidence>,
    pub credentials: BTreeMap<String, NaiveDate>,
    pub record: usize,
    pub coding: BTreeSet<String>,
    pub courses: BTreeSet<String>,
    pub projects: BTreeSet<String>,
    pub chests: BTreeSet<String>,
    pub certificate_titles: BTreeMap<String, String>,
    pub course_titles: BTreeMap<String, String>,
}
pub fn default_goal() -> u8 {
    3
}
impl Profile {
    pub fn goal(&self) -> u8 {
        if self.weekly_goal == 0 {
            default_goal()
        } else {
            self.weekly_goal.min(7)
        }
    }
}
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}
pub use crate::achievements::XP_PER_LEVEL;
pub const ACTIVITY_DAYS: usize = 365;

/// A local calendar day, including retries and failed submissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StudyDay {
    pub date: NaiveDate,
    pub submissions: usize,
    pub passed: usize,
}

impl Profile {
    pub fn load(file: &Path) -> Result<Self> {
        let source = match File::open(file) {
            Ok(source) => source,
            Err(e) if e.kind() == ErrorKind::NotFound && !file.is_symlink() => {
                return Ok(Self::default());
            }
            Err(e) => return Err(e.into()),
        };
        let mut profile: Self = serde_json::from_reader(source)?;
        // A cold launch opens the dashboard, outside the transient queue.
        profile.end_practice();
        Ok(profile)
    }
    pub fn save(&self, file: &Path) -> Result<()> {
        atomic(file, &serde_json::to_vec(self)?)
    }
    pub fn begin_practice(&mut self) {
        if self.practice_origin.is_none() {
            self.practice_origin = Some(PracticeOrigin {
                active: self.active.clone(),
                in_plan: self.in_plan,
            });
        }
        self.in_plan = false;
    }
    pub fn end_practice(&mut self) {
        if let Some(origin) = self.practice_origin.take() {
            self.active = origin.active;
            self.in_plan = origin.in_plan;
        }
    }
    pub fn resume_position(&self) -> (&str, bool) {
        match &self.practice_origin {
            Some(origin) => (&origin.active, origin.in_plan),
            None => (&self.active, self.in_plan),
        }
    }
    pub fn set_draft(&mut self, m: &Module, l: &Lesson, text: String) {
        let key = m.credit(l);
        if text == crate::practice::initial(&l.exercise) {
            self.drafts.remove(&key);
        } else {
            self.drafts.insert(key, text);
        }
    }
    /// Older profiles can contain a saved copy of a reset starter.
    pub fn started(&self, m: &Module, l: &Lesson) -> bool {
        !self.done(m, l)
            && self.drafts.get(&m.credit(l)).is_some_and(|text| {
                !text.trim().is_empty() && text != crate::practice::initial(&l.exercise)
            })
    }
    pub fn done(&self, m: &Module, l: &Lesson) -> bool {
        self.completed.contains_key(&m.credit(l))
    }
    pub fn passed_on(&self, id: &str, day: NaiveDate) -> bool {
        self.history
            .iter()
            .rev()
            .any(|(key, date, passed)| *passed && *date == day && key == id)
    }

    /// Count different successful lessons, including reviews, once per local day.
    pub fn daily_stars(&self, day: NaiveDate) -> usize {
        let mut ids = BTreeSet::new();
        for (uid, date, passed) in self.history.iter().rev() {
            if *passed && *date == day {
                ids.insert(uid);
                if ids.len() == 3 {
                    break;
                }
            }
        }
        ids.len()
    }

    pub fn xp(&self) -> usize {
        self.points.values().map(|&x| x as usize).sum()
    }
    pub fn level(&self) -> usize {
        crate::achievements::level_for_xp(self.xp())
    }
    /// Return the last 365 local dates in order, including the supplied date.
    /// Empty days are explicit so offline gaps and leap days align with weekdays.
    pub fn activity(&self, through: NaiveDate) -> Vec<StudyDay> {
        let first = through
            .checked_sub_days(Days::new((ACTIVITY_DAYS - 1) as u64))
            .unwrap_or(NaiveDate::MIN);
        let mut days = (0..=(through - first).num_days())
            .map(|index| StudyDay {
                date: first + Days::new(index as u64),
                submissions: 0,
                passed: 0,
            })
            .collect::<Vec<_>>();
        for (_, date, passed) in &self.history {
            if (first..=through).contains(date) {
                let day = &mut days[(*date - first).num_days() as usize];
                day.submissions += 1;
                day.passed += usize::from(*passed);
            }
        }
        days
    }
    pub fn count(&self, m: &Module, ls: &[&Lesson]) -> usize {
        ls.iter().filter(|l| self.done(m, l)).count()
    }
    pub fn streak(&self, mut d: NaiveDate) -> usize {
        if !self.days.contains(&d) {
            d = d - Days::new(1)
        }
        let mut n = 0;
        while self.days.contains(&d) {
            n += 1;
            d = d - Days::new(1)
        }
        n
    }
    pub fn due(&self, m: &Module, l: &Lesson) -> bool {
        self.reviews
            .get(&m.credit(l))
            .is_some_and(|(d, _)| *d <= today())
    }
    pub fn miss_matches(&self, m: &Module, l: &Lesson, date: NaiveDate) -> bool {
        self.missed.get(&m.uid(l)).is_some_and(|miss| {
            miss.date == date
                && miss.exercise == m.credit(l)
                && miss.digest == fingerprint(&l.exercise)
        })
    }
    pub fn unresolved_miss(&self, m: &Module, l: &Lesson) -> bool {
        let key = m.uid(l);
        self.history
            .iter()
            .rev()
            .find(|(k, _, _)| k == &key)
            .is_some_and(|(_, date, pass)| !*pass && self.miss_matches(m, l, *date))
    }
    pub(crate) fn schedule_review(&mut self, credit: &str, uid: &str) {
        let Some(first) = self.completed.get(credit).copied() else {
            return;
        };
        // Replay the successful dates following the last failed attempt. This
        // gives delayed synchronized reviews the same schedule as in-order ones.
        let dates = self
            .history
            .iter()
            .rev()
            .filter(|(id, date, _)| id == uid && *date >= first)
            .take_while(|(_, _, passed)| *passed)
            .map(|(_, date, _)| *date)
            .collect();
        if let Some(interval) = crate::review_schedule::replay(dates) {
            self.reviews.insert(credit.to_owned(), interval);
        }
    }

    // A final missing credit may arrive days after the learner actually finished.
    // Issue once, from first-pass dates, and keep the earned edition through updates.
    pub(crate) fn award_certificate<S: AsRef<str>>(
        &mut self,
        id: &str,
        title: &str,
        version: &str,
        credits: impl Iterator<Item = Option<S>>,
    ) {
        if self.credentials.contains_key(id) {
            return;
        }
        let mut latest = None;
        for credit in credits {
            let Some(&day) = credit.and_then(|key| self.completed.get(key.as_ref())) else {
                return;
            };
            latest = latest.max(Some(day));
        }
        if let Some(day) = latest {
            self.credentials.insert(id.to_owned(), day);
            self.certificate_titles
                .entry(id.to_owned())
                .or_insert_with(|| format!("{title}   ·   v{version}"));
        }
    }

    pub fn submit(&mut self, m: &Module, l: &Lesson, pass: bool, date: NaiveDate) -> u16 {
        // Never record a grade against a later step or a detached lesson.
        let Some(step) = m
            .ordered()
            .find(|step| step.id == l.id || !self.done(m, step))
        else {
            return 0;
        };
        if step.id != l.id || step.exercise.id != l.exercise.id {
            return 0;
        }
        let l = step;
        let id = m.credit(l);
        let uid = m.uid(l);
        let mut earned = 0;
        self.history.push((uid.clone(), date, pass));
        if pass {
            self.missed.remove(&uid);
            self.days.insert(date);
            self.record = self.record.max(self.streak(date));
            if !self.completed.contains_key(&id) {
                earned = l.exercise.xp;
                self.points.insert(id.clone(), earned);
                self.completed.insert(id.clone(), date);
            }
            self.schedule_review(&id, &uid);
            if l.exercise.code() {
                self.coding.insert(m.credit(l));
            }
            for course in &m.courses {
                for h in &course.chapters {
                    if h.lessons.iter().all(|l| self.done(m, l)) {
                        self.chests.insert(format!("{}/chapter/{}", m.id, h.id));
                    }
                }
                if course.lessons().iter().all(|l| self.done(m, l)) {
                    let badges = if course.project {
                        &mut self.projects
                    } else {
                        &mut self.courses
                    };
                    let key = format!("{}/course/{}", m.id, course.id);
                    badges.insert(key.clone());
                    self.course_titles
                        .entry(key)
                        .or_insert_with(|| course.title.clone());
                }
            }
            if m.certificate {
                self.award_certificate(
                    &m.id,
                    &m.title,
                    &m.version,
                    m.ordered().map(|l| Some(m.credit(l))),
                );
            }
        } else {
            self.missed.insert(
                uid,
                MissedEvidence {
                    exercise: id.clone(),
                    digest: fingerprint(&l.exercise),
                    date,
                },
            );
            self.reviews.insert(id, (date, 0));
        }
        earned
    }
    pub fn league_index(&self) -> usize {
        crate::achievements::league_for_xp(self.xp()).0
    }

    pub fn league(&self) -> &'static str {
        crate::achievements::league_for_xp(self.xp()).1
    }
}
