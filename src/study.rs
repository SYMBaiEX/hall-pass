//! A suggested route across the official modules. Content, grades and credit
//! still belong to their original modules, including when visited directly.
use crate::{Lesson, Library, Module};

pub struct Stage {
    pub title: &'static str,
    pub checkpoint: &'static str,
    pub sections: &'static str,
}

// Selectors name an entire official path, a course, or an authored CS/GE unit.
// Their order is instructional. The coverage test catches renamed or omitted units.
pub const PLAN: &[Stage] = &[
    Stage {
        title: "Read evidence and write your first program",
        sections: "ge01 web/python cs01",
        checkpoint: "Check a claim with units and write a Python function without copying an example. If fractions slow you down, repeat the wayfinding project with new counts.",
    },
    Stage {
        title: "Learn to explain a result",
        sections: "ge02 ge03 ge04 ge05 ge00",
        checkpoint: "Read a conflicting account generously. Write a claim, point to a specific observation, and explain what would change your mind.",
    },
    Stage {
        title: "Develop a programmer’s toolkit",
        sections: "web/linux web/nightlog web/git web/objects web/functional cs02 cs03",
        checkpoint: "Trace a function on paper, debug it, then explain how a set differs from a list. Predict a rate of change and check it numerically.",
    },
    Stage {
        title: "Investigate the physical world",
        sections: "ge06 ge07",
        checkpoint: "Recalculate one result after changing a measurement. Include units, the uncertainty and an alternative explanation in a lab report.",
    },
    Stage {
        title: "Prove what a program does",
        sections: "cs04 cs05 web/algorithms web/skyroute cs11 cs06",
        checkpoint: "Build a machine and an interpreter. Defend a loop invariant for every iteration, show termination, then try to break the implementation with boundary cases.",
    },
    Stage {
        title: "Interpret a public decision",
        sections: "ge08 ge09 ge10 ge11",
        checkpoint: "Weigh competing documents, revise an interpretation and defend an allocation. Present the same evidence in words and a second medium.",
    },
    Stage {
        title: "Build reliable applications",
        sections: "cs07 web/javascript web/typescript web/http web/sql web/dashboard cs08 web/services web/docker web/kubernetes web/nightshift",
        checkpoint: "Show what a request changes in storage. Explain how a retry can change the outcome, then reproduce your reasoning with a local test.",
    },
    Stage {
        title: "Design and test systems",
        sections: "cs14 cs15 cs16 cs17 cs09 cs18",
        checkpoint: "Run a simulated workload, measure the bottleneck and defend a design tradeoff. Show one change that makes the interface easier to use.",
    },
    Stage {
        title: "Measure before modeling",
        sections: "cs12 cs13 cs10",
        checkpoint: "Compute and check a gradient. Separate training and evaluation data, choose a baseline, and specify a comparison before running it.",
    },
    Stage {
        title: "Build learning systems",
        sections: "ai cs19 cs20",
        checkpoint: "Train a small model without an API. Inspect errors, check gradients and compare performance on examples your model did not train on.",
    },
    Stage {
        title: "Direct and evaluate AI tools",
        sections: "vibe-coding agentic-engineering",
        checkpoint: "Write an acceptance test before proposing a change. Use saved examples to decide when an agent should stop and seek review.",
    },
    Stage {
        title: "Defend your own AI application",
        sections: "cs21",
        checkpoint: "Build Dawn Dispatch, evaluate your feature under a fixed budget and defend a release decision. Save your work in Profile and explain a revision in your own words.",
    },
];

impl Stage {
    pub fn lessons<'a>(&self, lib: &'a Library) -> Vec<(&'a Module, &'a Lesson)> {
        let mut lessons = Vec::new();
        for key in self.sections.split_whitespace() {
            let (path, unit) = if key.starts_with("cs") {
                ("cs", key)
            } else if key.starts_with("ge") {
                ("general", key)
            } else {
                key.split_once('/').unwrap_or((key, ""))
            };
            let id = format!("org.hallpass.{path}");
            if let Some(m) = lib.modules.iter().find(|m| m.id == id) {
                for c in &m.courses {
                    if unit.is_empty()
                        || c.id == unit
                        || c.id
                            .split_once('-')
                            .is_some_and(|(prefix, _)| prefix == unit)
                    {
                        lessons.extend(c.lessons().into_iter().map(|l| (m, l)));
                    }
                }
            }
        }
        lessons
    }
}
