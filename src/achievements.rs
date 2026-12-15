//! Derive medals from persistent learner records. Viewing the collection never grants credit.
use crate::{Profile, XP_PER_LEVEL};
use std::collections::HashMap;

const TIERS: [&str; 5] = ["Bronze", "Silver", "Gold", "Crystal", "Master"];

#[derive(Clone, Copy, Debug)]
pub struct Track {
    pub title: &'static str,
    pub symbol: &'static str,
    pub unit: &'static str,
    pub instruction: &'static str,
    pub count: usize,
    goals: [usize; TIERS.len()],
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
    pub fn tiers(self) -> [Tier; TIERS.len()] {
        std::array::from_fn(|i| Tier {
            name: TIERS[i],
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

#[derive(Debug)]
pub struct Achievements {
    pub tracks: [Track; 9],
}

impl Achievements {
    pub fn earned(&self) -> usize {
        self.tracks.iter().map(|t| t.earned()).sum()
    }

    pub fn total(&self) -> usize {
        self.tracks.len() * TIERS.len()
    }

    pub fn from_profile(p: &Profile) -> Self {
        // Reviewing a lesson on multiple dates earns one credit for that lesson.
        // Repeated attempts in one sitting cannot increase this count.
        let mut reviews = HashMap::new();
        for (id, day, pass) in &p.history {
            if *pass {
                let (first, reviewed) = reviews.entry(id).or_insert((day, false));
                *reviewed |= *first != day;
            }
        }
        let reviewed = reviews.values().filter(|(_, again)| *again).count();
        Self {
            tracks: [
                Track {
                    title: "Scholar",
                    symbol: "graduation-cap",
                    unit: "lessons",
                    instruction: "Pass a new lesson with Submit. Each lesson counts once, including project steps.",
                    count: p.completed.len(),
                    goals: [1, 10, 50, 150, 300],
                },
                Track {
                    title: "Daily ritual",
                    symbol: "flame",
                    unit: "consecutive days",
                    instruction: "Submit a passing answer each day. Your longest streak keeps its medals after a break.",
                    count: p.record,
                    goals: [2, 5, 10, 30, 100],
                },
                Track {
                    title: "Code artisan",
                    symbol: "code-xml",
                    unit: "coding exercises",
                    instruction: "Use Run to test your work. Submit a passing solution to a new Python, JavaScript, TypeScript or SQL exercise.",
                    count: p.coding.len(),
                    goals: [1, 5, 20, 50, 100],
                },
                Track {
                    title: "Chapter chests",
                    symbol: "package-open",
                    unit: "chapters",
                    instruction: "Pass every exercise in a chapter to open its chest. Both courses and projects count.",
                    count: p.chests.len(),
                    goals: [1, 5, 15, 40, 80],
                },
                Track {
                    title: "Pathfinder",
                    symbol: "compass",
                    unit: "courses",
                    instruction: "Finish all chapters of a course. Guided projects earn Builder medals separately.",
                    count: p.courses.len(),
                    goals: [1, 3, 6, 12, 24],
                },
                Track {
                    title: "Builder",
                    symbol: "hammer",
                    unit: "projects",
                    instruction: "Choose a project from Learning paths and pass every step of the build.",
                    count: p.projects.len(),
                    goals: [1, 2, 4, 6, 10],
                },
                Track {
                    title: "Level up",
                    symbol: "crown",
                    unit: "levels",
                    instruction: "Earn XP the first time you pass each exercise. Your XP carries across all paths.",
                    count: p.level(),
                    goals: [2, 4, 9, 17, 30],
                },
                Track {
                    title: "Field journal",
                    symbol: "calendar-days",
                    unit: "study days",
                    instruction: "Pass at least one exercise on each study day. Days can be weeks apart and reviews count too.",
                    count: p.days.len(),
                    goals: [1, 7, 30, 90, 180],
                },
                Track {
                    title: "Recall",
                    symbol: "book-check",
                    unit: "lessons reviewed",
                    instruction: "Pass a lesson, then pass it again on a different day. Each lesson earns one review credit.",
                    count: reviewed,
                    goals: [1, 5, 15, 30, 60],
                },
            ],
        }
    }
}
