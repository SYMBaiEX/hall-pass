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
        self.progress["queue"][&lesson.id]["started"] == true
            || (!self.stats.done(lesson)
                && self.progress["last"].as_str() == Some(lesson.id.as_str()))
    }
    fn saved(&self, _: &Path, lesson: &Lesson) -> bool {
        self.progress["queue"][&lesson.id]["saved"] == true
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
                v.recall.clear();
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
        if !matches!(change, Change::ShowPrerequisite(_)) {
            self.recall.clear();
            filters.selection.page = 0;
            filters.scroll.set_offset(Point::default());
        }
        match change {
            Change::ShowPrerequisite(id) => filters.explained_lock = id,
            Change::Kind(k) => filters.selection.kind = k,
            Change::Status(s) => filters.selection.status = s,
            Change::Category(id) => filters.category = id,
            Change::PracticeFilter(filter) => filters.exercise = filter,
            Change::Results(n) => filters.selection.page = n,
            Change::Clear => {
                filters.selection = Default::default();
                filters.category.clear();
                filters.exercise.clear();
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
            Lessons => catalog.syllabus(
                &path.id,
                &path.courses[self.course].id,
                self.catalog_filters.explained_lock.as_deref(),
                cx,
            ),
            _ => unreachable!("catalog page"),
        }
    }
}

impl Workspace {
    pub(crate) fn mark_queue_saved(&mut self, id: &str, saved: bool) {
        self.progress["queue"][id]["saved"] = saved.into();
    }

    pub(crate) fn mark_queue_started(&mut self, id: &str, started: bool) {
        self.progress["queue"][id]["started"] = started.into();
    }

    pub(crate) fn mark_queue_missed(&mut self, id: &str, revision: &str, order: u64) {
        if let Some((p, c, i)) = self.locate(id) {
            if self.paths[p].courses[c]
                .lessons()
                .nth(i)
                .is_some_and(|l| l.revision == revision)
            {
                self.progress["queue"][id]["missed"] = true.into();
                self.progress["queue"][id]["missOrder"] = order.into();
            }
        }
    }

    fn queue_due(&self, facts: &serde_json::Value) -> Option<chrono::NaiveDate> {
        let today = self.progress["queueToday"]
            .as_str()?
            .parse::<chrono::NaiveDate>()
            .ok()?;
        let dates = facts["dates"]
            .as_array()?
            .iter()
            .filter_map(|value| value.as_str()?.parse::<chrono::NaiveDate>().ok())
            .filter(|date| *date <= today)
            .collect();
        let (due, _) = review_schedule::replay(dates)?;
        (due <= today).then_some(due)
    }

    pub(super) fn practice_positions(&self, cx: &Cx) -> Vec<Position> {
        let filter = self.catalog_filters.exercise.as_str();
        let category = &self.catalog_filters.category;
        let query = self
            .catalog_search
            .as_ref()
            .unwrap()
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let mut positions = Vec::new();
        for (p, path) in self.paths.iter().enumerate() {
            if !category.is_empty() && category != &path.category {
                continue;
            }
            for (c, course) in path.courses.iter().enumerate() {
                for (i, lesson) in course.lessons().enumerate() {
                    if !self.stats.available((p, c, i)) {
                        break;
                    }
                    let facts = &self.progress["queue"][&lesson.id];
                    let code = matches!(lesson.kind.as_str(), "py" | "js" | "ts" | "sql");
                    let done = self.stats.done(lesson);
                    let matched = match filter {
                        "Missed" => facts["missed"] == true,
                        "Due" => self.queue_due(facts).is_some(),
                        "Started" => !done && facts["started"] == true,
                        "Unfinished" => !done,
                        "Bookmarks" => facts["saved"] == true,
                        "Code" => code,
                        "Labs" => {
                            !code
                                && !matches!(
                                    lesson.kind.as_str(),
                                    "portfolio" | "pick" | "order" | "answer"
                                )
                        }
                        "History" => facts["latest"].is_string() || facts["missed"] == true,
                        _ => true,
                    };
                    let label = Exercise::kind_label(&lesson.kind);
                    if matched
                        && (query.is_empty()
                            || [
                                lesson.title.as_str(),
                                label,
                                &course.title,
                                &path.title,
                                &path.author,
                            ]
                            .iter()
                            .any(|value| value.to_lowercase().contains(&query)))
                    {
                        positions.push(((p, c, i), facts));
                    }
                }
            }
        }
        match filter {
            "Missed" => positions.sort_by_key(|(_, facts)| {
                std::cmp::Reverse(facts["missOrder"].as_u64().unwrap_or_default())
            }),
            "History" => positions.sort_by_key(|(_, facts)| {
                std::cmp::Reverse(
                    facts[if facts["missed"] == true {
                        "missOrder"
                    } else {
                        "latestAt"
                    }]
                    .as_u64()
                    .unwrap_or_default(),
                )
            }),
            _ => positions.sort_by_key(|(_, facts)| !self.queue_due(facts).is_some()),
        }
        positions
            .into_iter()
            .map(|(position, _)| position)
            .collect()
    }

    pub(super) fn practice_queue(&self, cx: &Cx) -> Div {
        if self.paths.is_empty() {
            return col()
                .gap(px(space::MD))
                .child(catalog::intro(
                    "Practice queue",
                    "Install a path to start practicing.",
                ))
                .child(link(cx, "Browse the Marketplace", to(Marketplace)));
        }
        let positions = self.practice_positions(cx);
        let lesson_at = |(p, c, i): Position| self.paths[p].courses[c].lessons().nth(i).unwrap();
        let facts_at = |pos| &self.progress["queue"][&lesson_at(pos).id];
        let row_at = |index: usize| {
            let pos = positions[index];
            let lesson = lesson_at(pos);
            let facts = facts_at(pos);
            let due = self.queue_due(facts).is_some();
            let done = self.stats.done(lesson);
            let status = if due {
                "Review due"
            } else if done {
                "Completed"
            } else if facts["started"] == true {
                "Continue"
            } else {
                "Start"
            };
            let course = &self.paths[pos.0].courses[pos.1];
            let mut meta = format!("{} · {}", course.title, Exercise::kind_label(&lesson.kind));
            if self.catalog_filters.exercise == "History" {
                if facts["missed"] == true {
                    meta += " · Retry";
                } else if let Some(date) = facts["latest"].as_str() {
                    let result = if lesson.kind == "portfolio" {
                        "Self-assessed"
                    } else {
                        "Pass"
                    };
                    meta += &format!(" · {} · {result}", date.get(..10).unwrap_or(date));
                }
            }
            catalog::QueueRow {
                title: lesson.title.clone(),
                meta,
                status,
                done,
                due,
                action: Act::Nav(Nav::Open(pos)),
            }
        };
        let retries = positions
            .iter()
            .copied()
            .filter(|&p| facts_at(p)["missed"] == true)
            .collect::<Vec<_>>();
        let recommended = retries
            .iter()
            .copied()
            .max_by_key(|&p| facts_at(p)["missOrder"].as_u64().unwrap_or_default())
            .map(|pos| {
                (
                    pos,
                    format!("Retry missed · {}", retries.len()),
                    "Try your most recent miss again".into(),
                    "Start retry",
                    "rotate-ccw",
                    colors().flame,
                )
            })
            .or_else(|| {
                positions
                    .iter()
                    .copied()
                    .find(|&p| self.queue_due(facts_at(p)).is_some())
                    .map(|pos| {
                        let since = self.queue_due(facts_at(pos)).unwrap();
                        (
                            pos,
                            "Review due".into(),
                            format!("Due since {since} · scheduled review"),
                            "Start review",
                            "rotate-ccw",
                            colors().accent,
                        )
                    })
            })
            .or_else(|| {
                let active = self.progress["last"]
                    .as_str()
                    .and_then(|id| self.locate(id));
                let same_course = |p: Position| active.is_some_and(|a| (p.0, p.1) == (a.0, a.1));
                positions
                    .iter()
                    .copied()
                    .find(|&p| {
                        same_course(p)
                            && !self.stats.done(lesson_at(p))
                            && facts_at(p)["started"] == true
                    })
                    .map(|p| {
                        (
                            p,
                            "Continue practice".into(),
                            "Resume your draft".into(),
                            "Continue",
                            "pencil",
                            colors().green,
                        )
                    })
                    .or_else(|| {
                        positions
                            .iter()
                            .copied()
                            .find(|&p| same_course(p) && !self.stats.done(lesson_at(p)))
                            .map(|p| {
                                (
                                    p,
                                    "Next in your course".into(),
                                    "First unfinished lesson".into(),
                                    "Start lesson",
                                    "play",
                                    colors().accent,
                                )
                            })
                    })
                    .or_else(|| {
                        positions
                            .iter()
                            .copied()
                            .find(|&p| !self.stats.done(lesson_at(p)))
                            .map(|p| {
                                (
                                    p,
                                    "Suggested practice".into(),
                                    "Next on your path".into(),
                                    "Start lesson",
                                    "play",
                                    colors().accent,
                                )
                            })
                    })
            });
        let offer = recommended.map(|(pos, heading, reason, label, symbol, color)| {
            let lesson = lesson_at(pos);
            catalog::QueueOffer {
                title: lesson.title.clone(),
                course: self.paths[pos.0].courses[pos.1].title.clone(),
                exercise: Exercise::kind_label(&lesson.kind),
                heading,
                reason,
                label,
                symbol,
                color,
                action: Act::Nav(Nav::Open(pos)),
            }
        });
        let view = catalog::View {
            host: self,
            progress: self,
            modules: &self.paths,
            index: &self.catalog_index,
            search: self.catalog_search.as_ref().unwrap(),
            category: &self.catalog_filters.category,
            selection: self.catalog_filters.selection,
            scoped: None,
        };
        let entries: Vec<_> = positions
            .iter()
            .filter_map(|&pos| {
                let l = lesson_at(pos);
                if !self.stats.done(l) || !self.stats.available(pos) {
                    return None;
                }
                lesson_twist::index(&self.paths[pos.0].id, &l.id, &l.exercise_id)?;
                Some(recall::Entry {
                    lesson: l.id.clone(),
                    exercise: l.exercise_id.clone(),
                    revision: l.revision.clone(),
                    path: self.paths[pos.0].id.clone(),
                    title: l.title.clone(),
                    due: self.queue_due(facts_at(pos)).is_some(),
                    open: Act::Nav(Nav::Open(pos)),
                })
            })
            .collect();
        view.practice(
            cx,
            &self.catalog_filters.exercise,
            positions.len(),
            offer.as_ref(),
            recall::render(&self.recall, &entries, cx),
            row_at,
        )
    }
}
