//! Derive medals from persistent learner records. Viewing the collection never grants credit.
#[cfg(not(target_family = "wasm"))]
use crate::Profile;
use serde::Deserialize;
use std::sync::LazyLock;

pub const XP_PER_LEVEL: usize = 150;

pub fn level_for_xp(xp: usize) -> usize {
    1 + xp / XP_PER_LEVEL
}

/// Keep the dashboard shield and league name on the same progression curve.
pub fn league_for_xp(xp: usize) -> (usize, &'static str) {
    match level_for_xp(xp) {
        1..=3 => (0, "Bronze League"),
        4..=8 => (1, "Silver League"),
        9..=16 => (2, "Gold League"),
        _ => (3, "Sapphire League"),
    }
}

const TIER_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Track {
    pub title: &'static str,
    pub symbol: &'static str,
    pub unit: &'static str,
    pub instruction: &'static str,
    #[serde(skip)]
    pub count: usize,
    goals: [usize; TIER_COUNT],
}

#[derive(Clone, Copy, Debug)]
pub struct Tier {
    pub name: &'static str,
    pub goal: usize,
    pub remaining: usize,
}

impl Tier {
    pub fn unlocked(self) -> bool {
        self.remaining == 0
    }
}

impl Track {
    pub fn tiers(self) -> [Tier; TIER_COUNT] {
        std::array::from_fn(|i| Tier {
            name: RULES.tiers[i],
            goal: self.goals[i],
            remaining: self.goals[i].saturating_sub(self.count),
        })
    }

    pub fn earned(self) -> usize {
        self.goals.partition_point(|goal| *goal <= self.count)
    }

    pub fn goal_unit(self, goal: usize) -> &'static str {
        if goal == 1 {
            match self.unit {
                "lessons reviewed" => "lesson reviewed",
                plural => plural.strip_suffix('s').unwrap_or(plural),
            }
        } else {
            self.unit
        }
    }

    pub fn progress(self, tier: Tier) -> String {
        if self.unit == "levels" {
            format!(
                "Level {}  ·  Goal {} ({} XP)",
                self.count,
                tier.goal,
                tier.goal.saturating_sub(1) * XP_PER_LEVEL
            )
        } else {
            format!(
                "Goal {} {}  ·  Current {}",
                tier.goal,
                self.goal_unit(tier.goal),
                self.count
            )
        }
    }
}

#[derive(Clone, Debug)]
pub struct Achievements {
    pub tracks: [Track; 9],
}

impl Achievements {
    pub fn earned(&self) -> usize {
        self.tracks.iter().map(|t| t.earned()).sum()
    }

    pub fn total(&self) -> usize {
        self.tracks.len() * TIER_COUNT
    }

    fn from_counts(counts: [usize; 9]) -> Self {
        let mut tracks = RULES.tracks;
        for (track, count) in tracks.iter_mut().zip(counts) {
            track.count = count;
        }
        Self { tracks }
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn from_profile(p: &Profile) -> Self {
        Journey::from_profile(p, crate::today()).medals
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Rank {
    pub symbol: &'static str,
    pub tier: usize,
    pub name: &'static str,
    pub goal: usize,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Quest {
    pub title: &'static str,
    pub hint: &'static str,
    pub finished: &'static str,
    pub paused: &'static str,
    pub goal: usize,
    #[serde(skip)]
    pub count: usize,
}

#[derive(Deserialize)]
struct Guidance {
    tomorrow: &'static str,
    empty: &'static str,
    complete: &'static str,
    combine: &'static str,
    review: &'static str,
    both: &'static str,
    star: &'static str,
    day: &'static str,
    limit: &'static str,
    rest: &'static str,
}

#[derive(Deserialize)]
#[serde(bound(deserialize = "'de: 'static"))]
struct Rules {
    guidance: Guidance,
    tiers: [&'static str; TIER_COUNT],
    tracks: [Track; 9],
    ranks: [Rank; 8],
    quests: [Quest; 3],
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    serde_json::from_str(include_str!("rewards.json")).expect("valid bundled study rewards")
});

/// Rebuilt from the practice ledger. No separate mutable counter or XP grant.
#[derive(Clone, Debug)]
pub struct Journey {
    pub medals: Achievements,
    pub quests: [Quest; 3],
    pub rank: usize,
    pub stars: usize,
}

/// An action is a navigation target, never another source of credit.
#[derive(Clone, Debug)]
pub struct QuestStep {
    pub id: Option<String>,
    pub hint: &'static str,
    pub label: &'static str,
}

pub struct QuestPlan {
    pub steps: [QuestStep; 3],
    pub suggestion: QuestStep,
}

impl Journey {
    pub fn plan(&self, counted: bool, next: Option<String>, review: Option<String>) -> QuestPlan {
        let tips = &RULES.guidance;
        let lesson = next.as_ref().or(review.as_ref());
        let action = |id: Option<&String>, hint| QuestStep {
            id: id.cloned(),
            hint,
            label: if id.is_some() && id == review.as_ref() {
                "Review"
            } else {
                "Study"
            },
        };
        let steps = std::array::from_fn(|i| {
            let q = self.quests[i];
            let target = if i == 2 { review.as_ref() } else { lesson };
            if q.count == q.goal {
                action(None, q.finished)
            } else if (i == 0 && counted) || (i == 1 && self.stars >= 3) {
                action(None, q.paused)
            } else if target.is_some() {
                action(target, q.hint)
            } else if i != 2 {
                action(None, tips.empty)
            } else {
                action(None, if counted { tips.tomorrow } else { q.paused })
            }
        });
        let [day, star, again] = steps.each_ref().map(|s| s.id.is_some());
        let (id, hint) = match (day, star, again) {
            (true, true, true) => (review.as_ref(), tips.combine),
            (_, _, true) => (review.as_ref(), tips.review),
            (true, true, _) => (lesson, tips.both),
            (_, true, _) => (lesson, tips.star),
            (true, _, _) => (lesson, tips.day),
            _ if self.completed() == 3 => (None, tips.complete),
            _ if self.stars >= 3 => (None, tips.limit),
            _ => (None, tips.rest),
        };
        QuestPlan {
            steps,
            suggestion: action(id, hint),
        }
    }
}

impl Default for Journey {
    fn default() -> Self {
        Self::new([0; 9], [0; 3], 0)
    }
}

impl Journey {
    pub fn new(counts: [usize; 9], week: [usize; 3], stars: usize) -> Self {
        let mut quests = RULES.quests;
        for (quest, value) in quests.iter_mut().zip(week) {
            quest.count = value.min(quest.goal);
        }
        Self {
            medals: Achievements::from_counts(counts),
            rank: Self::rank_for(counts[0]),
            quests,
            stars,
        }
    }
    pub fn ranks() -> &'static [Rank] {
        &RULES.ranks
    }
    pub fn rank_for(lessons: usize) -> usize {
        RULES.ranks.partition_point(|r| r.goal <= lessons) - 1
    }
    pub fn current(&self) -> Rank {
        RULES.ranks[self.rank]
    }
    pub fn next(&self) -> Option<Rank> {
        RULES.ranks.get(self.rank + 1).copied()
    }
    pub fn completed(&self) -> usize {
        self.quests.iter().filter(|q| q.count == q.goal).count()
    }
    pub fn milestones(&self, before: &Self, name: &str) -> Vec<String> {
        let mut events = Vec::new();
        if self.rank > before.rank {
            events.push(format!("{name} reached {} rank", self.current().name));
        }
        if self.stars == 3 && before.stars < 3 {
            events.push("All 3 daily stars earned".into());
        }
        for (q, old) in self.quests.iter().zip(before.quests) {
            if q.count == q.goal && old.count < q.goal {
                events.push(format!("Quest complete  ·  {}", q.title));
            }
        }
        if self.completed() == 3 && before.completed() < 3 {
            events.push("All weekly quests complete".into());
        }
        events
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn from_profile(p: &Profile, today: chrono::NaiveDate) -> Self {
        use chrono::Datelike;
        use std::collections::{HashMap, HashSet};
        let weekday = today.weekday().num_days_from_monday() as i64;
        let mut days: [HashSet<&String>; 7] = Default::default();
        let mut dates = HashMap::new();
        for (id, day, passed) in &p.history {
            if !passed {
                continue;
            }
            let (first, last) = dates.entry(id).or_insert((*day, *day));
            *first = (*first).min(*day);
            *last = (*last).max(*day);
            let age = (today - *day).num_days();
            if (0..=weekday).contains(&age) {
                days[age as usize].insert(id);
            }
        }
        let mut reviewed: HashSet<_> = p.recalled.iter().collect();
        let mut this_week = 0;
        for (id, (first, last)) in dates {
            if first < last {
                reviewed.insert(id);
                if days
                    .iter()
                    .enumerate()
                    .any(|(age, set)| set.contains(id) && (today - first).num_days() > age as i64)
                {
                    this_week += 1;
                }
            }
        }
        Self::new(
            [
                p.completed.len(),
                p.record,
                p.coding.len(),
                p.chests.len(),
                p.courses.len(),
                p.projects.len(),
                p.level(),
                p.days.len(),
                reviewed.len(),
            ],
            [
                days.iter()
                    .enumerate()
                    .filter(|(age, day)| {
                        !day.is_empty()
                            || (*age as i64 <= weekday
                                && p.days
                                    .contains(&(today - chrono::Duration::days(*age as i64))))
                    })
                    .count(),
                days.iter().map(|day| day.len().min(3)).sum(),
                this_week,
            ],
            days[0].len().min(3),
        )
    }
}
