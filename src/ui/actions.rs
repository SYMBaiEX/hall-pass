use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResetDecision {
    Prompt,
    Replace,
}

fn reset_decision(current: &str, initial: &str, confirmed: bool) -> ResetDecision {
    if current == initial || confirmed {
        ResetDecision::Replace
    } else {
        ResetDecision::Prompt
    }
}

fn import_practice_for_actor(
    requested: &str,
    active: &str,
    library: &Library,
    profile: &mut Profile,
    bytes: &[u8],
) -> anyhow::Result<(usize, usize)> {
    anyhow::ensure!(
        requested == active,
        "The active profile changed. Choose the file again from the intended profile."
    );
    handoff::import(library, profile, bytes)
}

impl Hall {
    pub(super) fn sync(&mut self, cx: &mut Cx) {
        if self.refresh {
            return;
        }
        self.refresh = true;
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_executor()
                .spawn(async { Registry::sync() })
                .await;
            this.update(cx, |s, cx| {
                s.refresh = false;
                match r {
                    Ok(data) => {
                        s.catalog = data;
                        s.catalog_error = None;
                    }
                    Err(e) => s.catalog_error = Some(e.to_string()),
                };
                cx.notify()
            })
            .ok();
        })
        .detach();
    }
    fn can_grade(&self) -> bool {
        matches!(&self.page, Page::Study(key) if *key == self.p.active
            && self.lib.prerequisite(&self.p, key, self.p.in_plan).is_none())
    }
    fn execute(&mut self, submit: bool, w: &mut Window, cx: &mut Cx) {
        if !self.can_grade() {
            return;
        }
        if self.busy {
            return;
        }
        let Some((_, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        if l.exercise.portfolio() {
            self.check_portfolio(submit, cx);
            return;
        }
        let e = l.exercise.clone();
        let input = if e.code() {
            self.editor.read(cx).value()
        } else {
            self.entry.read(cx).value()
        }
        .to_string();
        self.busy = true;
        self.submitting = submit;
        self.report = None;
        self.celebration = None;
        self.show_solution = false;
        self.epoch += 1;
        let epoch = self.epoch;
        let submitted_main = submit && e.code() && self.tab == 0;
        let results_tab = e.files.len() + 2;
        cx.spawn_in(w, async move |this, cx| {
            let (r, input) = cx
                .background_executor()
                .spawn(async move { (evaluate(&e, &input), input) })
                .await;
            cx.update(|w, cx| {
                this.update(cx, |s, cx| {
                    if epoch != s.epoch {
                        return;
                    }
                    s.busy = false;
                    s.submitting = false;
                    // A short split pane cannot show the editor and retry controls
                    // together. Keep Run and any file the learner switched to in place.
                    if submitted_main
                        && !r.pass
                        && s.tab == 0
                        && !navigation_tokens::stacked()
                        && viewport().height < layout::COMPACT_HEIGHT
                    {
                        if s.editor.read(cx).focus_handle(cx).is_focused(w) {
                            w.focus(&s.focus, cx);
                        }
                        s.tab = results_tab;
                    }
                    s.finish_check(r, submit, &input, cx);
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }
    pub(super) fn finish_check(&mut self, r: Report, submit: bool, input: &str, cx: &mut Cx) {
        if !self.can_grade() {
            return;
        }
        let Some((m, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        self.show_next_step = false;
        let n = if submit {
            let p = &mut self.p;
            let day = today();
            let before = r.pass.then(|| achievements::Journey::from_profile(p, day));
            let counts = (p.projects.len(), p.courses.len(), p.chests.len());
            let first_today = r.pass && !p.passed_on(&p.active, day);
            let attempts = p.history.len();
            let xp = p.submit(m, l, r.pass, day);
            self.show_next_step = first_today && p.history.len() > attempts;
            if r.pass && (l.exercise.code() || l.exercise.portfolio()) {
                p.record_portfolio(m, l, input);
            }
            self.celebration = before.and_then(|old| {
                let milestone = if p.projects.len() > counts.0 {
                    "Project complete"
                } else if p.courses.len() > counts.1 {
                    "Course complete"
                } else if p.chests.len() > counts.2 {
                    "Chapter complete"
                } else {
                    "Lesson complete"
                };
                celebration::Celebration::earned(
                    xp,
                    p,
                    old,
                    milestone,
                    day,
                    self.chat.name(look().crew.selected),
                )
            });
            xp
        } else {
            0
        };
        if let Some(tab) = lesson::separate_results(
            &l.exercise,
            cfg!(target_os = "ios") && navigation_tokens::stacked(),
        ) {
            self.tab = tab;
        }
        self.insight.checked(&l.exercise, input, &r);
        self.report = Some((r, submit, n));
        if !self.save() {
            self.show_next_step = false;
            self.celebration = None;
        } else if let Some(reward) = &self.celebration {
            reward.schedule(cx);
        }
        cx.notify();
    }

    fn active_answer(&self, e: &Exercise, cx: &Cx) -> String {
        if e.portfolio() {
            self.writing.read(cx).value().to_string()
        } else if e.code() {
            self.editor.read(cx).value().to_string()
        } else {
            self.entry.read(cx).value().to_string()
        }
    }

    pub(super) fn focus_answer(&mut self, w: &mut Window, cx: &mut Cx) {
        self.show_task = true;
        let Some((_, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let e = &l.exercise;
        if e.portfolio() {
            self.tab = 0;
            self.writing.update(cx, |s, cx| s.focus(w, cx));
        } else if e.code() {
            self.tab = 0;
            self.editor.update(cx, |s, cx| s.focus(w, cx));
        } else if matches!(e.kind.as_str(), "answer" | "hash" | "sig" | "mine") {
            if cfg!(target_os = "ios") && navigation_tokens::stacked() {
                self.report = None;
            }
            self.entry.update(cx, |s, cx| s.focus(w, cx));
        } else {
            w.focus(&self.focus, cx);
        }
    }

    fn reset_answer(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some((_, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let initial = practice::initial(&l.exercise).to_owned();
        let current = self.active_answer(&l.exercise, cx);
        let code = l.exercise.code();
        let portfolio = l.exercise.portfolio();
        let confirmed = self.confirm == self.p.active;
        match reset_decision(&current, &initial, confirmed) {
            ResetDecision::Prompt => {
                self.confirm = self.p.active.clone();
                w.focus(&self.reset_focus, cx);
                cx.notify();
            }
            ResetDecision::Replace => {
                self.confirm.clear();
                if portfolio {
                    self.writing
                        .update(cx, |s, cx| s.set_value(initial.clone(), w, cx));
                } else if code {
                    self.editor
                        .update(cx, |s, cx| s.set_value(initial.clone(), w, cx));
                } else {
                    self.entry
                        .update(cx, |s, cx| s.set_value(initial.clone(), w, cx));
                }
                self.tab = 0;
                self.focus_answer(w, cx);
                self.changed(initial, cx);
            }
        }
    }

    pub(super) fn act(&mut self, a: Act, w: &mut Window, cx: &mut Cx) {
        use Act::*;
        #[cfg(target_os = "macos")]
        if self.finder.open
            && matches!(
                a,
                PickPractice(_)
                    | PickNote(_)
                    | OpenWorkshop
                    | Settings(appearance::Change::OpenTab(_))
            )
        {
            self.toggle_finder(w, cx);
        }
        if self.finder.open && !matches!(a, Finder | Pick(_) | SearchCourses(_)) {
            return;
        }
        if self.settings.open && !matches!(a, Settings(_) | Motion | Large) {
            return;
        }
        if self.installing.is_some()
            && matches!(a, Install(_) | Remove(_) | ConfirmRemove(_) | Import)
        {
            self.msg = "Wait for the current installation to finish, then try again.".into();
            cx.notify();
            return;
        }
        #[cfg(target_os = "macos")]
        let a = if self.workshop_open && matches!(a, Back | CloseWorkshop) {
            if !self.close_workshop(w, cx) {
                return;
            }
            // Command-K opened the workshop on top of another page.
            Back
        } else {
            a
        };
        #[cfg(target_os = "macos")]
        if matches!(&self.page, Page::Study(_)) && self.lesson_stage != mac::Stage::Exercise {
            // Keyboard shortcuts from a reading page can open an exercise,
            // but must never submit, check, or change a hidden answer.
            if matches!(a, Run(_) | File(_) | Input(_) | Review(_, _) | Reset) {
                self.change_stage(mac::Stage::Exercise, w, cx);
                return;
            }
            if matches!(a, Notebook | ShowTask(true) | EditAnswer) {
                self.change_stage(mac::Stage::Exercise, w, cx);
            }
        }
        if matches!(a, Run(_) | File(_)) {
            self.show_task = true;
        }
        #[cfg(target_os = "ios")]
        if matches!(a, Run(_) | File(_) | ShowTask(_) | Notebook | SaveName)
            && w.insets().ime.bottom > px(0.)
        {
            w.focus(&self.focus, cx);
            w.dismiss_virtual_keyboard();
        }
        if !matches!(a, Music(_)) && self.player.open {
            self.close_player(w, cx);
        }
        if self.sidebar.drawer && !matches!(a, ToggleSidebar) {
            self.toggle_sidebar(w, cx);
        }
        match a {
            #[cfg(target_os = "macos")]
            LessonStage(stage) => self.change_stage(stage, w, cx),
            #[cfg(target_os = "macos")]
            TryPump => {
                if self.lesson_stage == mac::Stage::Overview && matches!(self.page, Page::Study(_))
                {
                    self.reader_session.pump.advance();
                }
            }
            #[cfg(target_os = "macos")]
            ExamplePart(part) => self.show_example_part(part, w, cx),
            #[cfg(target_os = "macos")]
            PredictStep => self.predict_step(w, cx),
            #[cfg(target_os = "macos")]
            OpenWorkshop => {
                if !self.workshop_open {
                    let position = (self.page == Page::Shop).then(|| self.scroll.offset());
                    if self.page != Page::Shop {
                        self.go(Page::Shop, w, cx);
                    }
                    self.workshop
                        .get_or_insert_with(|| mac::workshop::Studio::new(w, cx))
                        .explore_position = position;
                    self.workshop_open = true;
                    self.scroll.set_offset(Point::default());
                }
                w.focus(&self.focus, cx);
            }
            #[cfg(target_os = "macos")]
            CloseWorkshop => {}
            #[cfg(target_os = "macos")]
            Workshop(action) => {
                if self.workshop_open {
                    self.workshop_action(action, w, cx);
                }
            }
            Chat(choice) => self.chat_choice(choice, w, cx),
            GuideDraft(text) => {
                self.chat.composer.update(cx, |s, cx| {
                    let draft = s.value();
                    let value = if draft.is_empty() {
                        text
                    } else {
                        format!("{draft}\n{text}")
                    };
                    s.set_value(value, w, cx);
                    s.focus(w, cx);
                });
                self.chat.show_latest();
            }
            ToggleSidebar => self.toggle_sidebar(w, cx),
            Music(control) => self.music(control, w, cx),
            ShowTask(active) => self.show_task = active,
            Settings(change) => self.customize(change, w, cx),
            Primer => self.primer_open = Some(!self.primer_open.unwrap_or(look().primers)),
            Bridge(i) => {
                self.bridge = (self.bridge != Some(i)).then_some(i);
                self.answer_visible = false;
            }
            BridgeAnswer => self.answer_visible = !self.answer_visible,
            ResumeStudy(key) => {
                // A suggestion after review returns to the learner's path, outside the review queue.
                let page = Page::Study(key.clone());
                let plan = self.p.resume_position().1;
                if self.blocked(&page, plan, cx) {
                    return;
                }
                self.flush_draft();
                self.p.end_practice();
                self.queue = if plan { self.plan_queue() } else { Vec::new() };
                self.p.in_plan = self.queue.contains(&key);
                self.go(page, w, cx);
            }
            QuestReview(key) => {
                let page = Page::Study(key.clone());
                if self.blocked(&page, false, cx) {
                    return;
                }
                self.p.begin_practice();
                self.queue = vec![key];
                self.go(page, w, cx);
            }
            Go(page) => {
                if let Page::Study(key) = &page
                    && !matches!(self.page, Page::Study(_))
                {
                    let plan = self.page == Page::Plan
                        || (matches!(self.page, Page::Home | Page::Guide | Page::Awards)
                            && self.p.in_plan);
                    if self.blocked(&page, plan, cx) {
                        return;
                    }
                    self.queue = if plan {
                        self.plan_queue()
                    } else if self.page == Page::Practice {
                        self.p.begin_practice();
                        self.filtered(cx)
                    } else {
                        Vec::new()
                    };
                    self.p.in_plan = plan && self.queue.contains(key);
                }
                self.go(page, w, cx)
            }
            Back => self.revisit(false, w, cx),
            Forward => self.revisit(true, w, cx),
            Finder => self.toggle_finder(w, cx),
            #[cfg(target_os = "macos")]
            PickNote(key) => {
                let target = Page::Study(key);
                if self.page != target {
                    if self.blocked(&target, false, cx) {
                        return;
                    }
                    self.p.end_practice();
                    self.queue.clear();
                    self.p.in_plan = false;
                    self.go(target, w, cx);
                }
                self.open_lesson_note(w, cx);
            }
            #[cfg(target_os = "macos")]
            PickPractice(filter) => {
                self.go(Page::Practice, w, cx);
                self.clear_filters(String::new(), w, cx);
                self.filter = filter.into();
                w.focus(&self.focus, cx);
            }
            Pick(dest) => {
                self.toggle_finder(w, cx);
                if self.blocked(&dest, false, cx) {
                    return;
                }
                if dest != self.page && matches!(dest, Page::Study(_)) {
                    self.p.end_practice();
                    self.queue.clear();
                    self.p.in_plan = false;
                }
                self.go(dest, w, cx);
            }
            BrowsePath(id) => {
                let query = self.query(cx);
                let saved = cfg!(target_os = "macos")
                    && self.page == Page::Paths
                    && self.selection.status == catalog::Status::Saved;
                self.go(Page::Map(id), w, cx);
                self.clear_filters(query, w, cx);
                if saved {
                    self.selection.status = catalog::Status::Saved;
                }
            }
            SearchCourses(query) => {
                if self.finder.open {
                    self.toggle_finder(w, cx);
                }
                self.go(Page::Courses, w, cx);
                self.clear_filters(query, w, cx);
                self.search.update(cx, |s, cx| s.focus(w, cx));
            }
            ClearFilters => {
                self.clear_filters(String::new(), w, cx);
                // The Clear button disappears. Restore a live Browse focus
                // target so keyboard shortcuts still reach the page.
                #[cfg(target_os = "macos")]
                w.focus(&self.focus, cx);
            }
            ShowPrerequisite(id) => self.explained_lock = id,
            Kind(kind) => {
                self.selection.kind = kind;
                self.reset_results();
            }
            Status(status) => {
                self.selection.status = status;
                self.reset_results();
            }
            Results(page) => {
                self.reset_results();
                self.selection.page = page;
            }
            Filter(x) => {
                self.filter = x;
                self.reset_results();
            }
            Category(x) => {
                self.category = x;
                self.reset_results();
            }
            Level(x) => {
                self.difficulty = x;
                self.reset_results();
            }
            Input(x) => {
                if self.can_grade()
                    && let Some((_, _, _, l)) = self.lib.lookup(&self.p.active)
                    && l.exercise.kind == "pick"
                {
                    if !l.exercise.options.contains(&x)
                        || (self.report.is_some() && self.entry.read(cx).value().as_str() == x)
                    {
                        return;
                    }
                    let result = evaluate(&l.exercise, &x);
                    self.insight.checked(&l.exercise, &x, &result);
                    self.show_hint = !result.pass && !l.exercise.hint.trim().is_empty();
                    self.entry.update(cx, |s, cx| s.set_value(x.clone(), w, cx));
                    self.changed(x, cx);
                    // Only an explicit submission can enter the learner's history.
                    self.report = Some((result, false, 0));
                    return;
                }
                if self.review.is_empty() {
                    self.entry.update(cx, |s, cx| s.set_value(x.clone(), w, cx));
                } else {
                    self.writing
                        .update(cx, |s, cx| s.set_value(x.clone(), w, cx));
                }
                self.changed(x, cx)
            }
            Review(index, met) => {
                if let Some(mark) = self.review.get_mut(index) {
                    *mark = Some(met);
                    self.report = None;
                    self.celebration = None;
                    self.tab = 1;
                }
            }
            ImportPractice => {
                // Both the picker and the file read can outlive a profile switch.
                let actor = self.cloud.active_actor.clone();
                Self::import_json(
                    cx,
                    "Add missing drafts, notes and bookmarks",
                    move |s, bytes| {
                        if s.read_error || s.busy {
                            s.msg = "Wait until your work can be saved before importing.".into();
                            return;
                        }
                        let old = s.p.clone();
                        match bytes.and_then(|b| {
                            import_practice_for_actor(
                                &actor,
                                &s.cloud.active_actor,
                                &s.lib,
                                &mut s.p,
                                &b,
                            )
                        }) {
                            Ok((added, skipped)) => {
                                if s.save() {
                                    s.msg = format!(
                                        "Added {added} items · Skipped {skipped} existing or incompatible items"
                                    );
                                } else {
                                    s.p = old;
                                }
                            }
                            Err(e) => s.msg = format!("Practice import failed · {e}"),
                        }
                    },
                )
            }
            ExportPractice => self.export_practice(cx),
            WeeklyGoal(days) => {
                self.p.weekly_goal = days.clamp(1, 7);
                self.save();
            }
            ExportPortfolio => self.export_portfolio(cx),
            ToggleGuide => self.show_guide = !self.show_guide,
            GuideSection(i) => {
                if !self.guide_sections.insert(i) {
                    self.guide_sections.remove(&i);
                }
            }
            Notebook => self.toggle_notebook(w, cx),
            AppendDraft => {
                if let Some(nb) = &self.notebook
                    && !self.busy
                    && let Some((_, _, _, lesson)) = self.lib.lookup(&self.p.active)
                    && lesson.exercise.kind == "py"
                {
                    let draft = self.editor.read(cx).value();
                    nb.append(&lesson.exercise, draft.as_str(), w, cx);
                }
            }
            Run(submit) if self.notebook.is_some() => {
                if !submit {
                    self.experiment(cx)
                }
            }
            Run(submit) => self.execute(submit, w, cx),
            Reset => self.reset_answer(w, cx),
            EditAnswer => self.focus_answer(w, cx),
            #[cfg(target_os = "macos")]
            PracticeBookmark(key) => {
                if self.page == Page::Practice && self.lib.lookup(&key).is_some() {
                    if !self.p.bookmarks.remove(&key) {
                        self.p.bookmarks.insert(key);
                    }
                    self.save();
                }
            }
            Bookmark => {
                if !self.p.bookmarks.remove(&self.p.active) {
                    self.p.bookmarks.insert(self.p.active.clone());
                }
                self.save();
            }
            Notes => {
                self.show_notes = !self.show_notes;
                #[cfg(target_os = "macos")]
                if self.show_notes {
                    self.notes.update(cx, |field, cx| field.focus(w, cx));
                } else if self.notes.read(cx).focus_handle(cx).is_focused(w) {
                    w.focus(&self.focus, cx);
                }
            }
            Narrate => {
                self.speech_error = false;
                if self.reading.take().is_some() {
                    self.narration.stop();
                } else if let Some((_, _, _, lesson)) = self.lib.lookup(&self.p.active) {
                    if self.narration.start(&lesson.exercise.task).is_err() {
                        self.speech_error = true;
                    } else {
                        self.reading = Some(cx.spawn(async move |this, cx| {
                            loop {
                                cx.background_executor()
                                    .timer(Duration::from_millis(250))
                                    .await;
                                let running = this.update(cx, |s, cx| {
                                    if s.narration.playing() {
                                        return true;
                                    }
                                    s.reading = None;
                                    cx.notify();
                                    false
                                });
                                if !matches!(running, Ok(true)) {
                                    break;
                                }
                            }
                        }));
                    }
                }
            }
            Hint => self.show_hint = !self.show_hint,
            ExploreAnswer(action) => {
                if self
                    .report
                    .as_ref()
                    .is_some_and(|(report, _, _)| report.pass)
                {
                    self.insight.activate(action);
                }
            }
            Solution => {
                if !self
                    .lib
                    .lookup(&self.p.active)
                    .is_some_and(|(m, _, _, l)| self.p.done(m, l))
                {
                    return;
                }
                self.show_solution = !self.show_solution;
                if !self.review.is_empty() {
                    self.show_task = !self.show_solution;
                }
            }
            Overview(n) => self.overview_tab = n,
            File(n) => {
                if !self.review.is_empty() {
                    self.confirm.clear();
                    self.show_solution = false;
                    self.report = None;
                    self.celebration = None;
                }
                self.tab = n;
            }
            Large => {
                #[cfg(target_os = "macos")]
                self.settings.remember(self.p.large, self.p.reduce_motion);
                self.p.large = !self.p.large;
                self.save();
            }
            Link(url) => {
                if offline() {
                    cx.write_to_clipboard(ClipboardItem::new_string(url));
                    self.msg = "Offline mode · Source link copied for later.".to_owned()
                } else {
                    cx.open_url(&url)
                }
            }
            Refresh => self.sync(cx),
            #[cfg(not(target_os = "ios"))]
            OpenFolder => {
                if let Err(e) =
                    std::fs::create_dir_all(local()).and_then(|_| open::that_detached(local()))
                {
                    self.msg = format!("Couldn’t open the Modules folder · {e}");
                }
            }
            Dismiss => {
                let canceling_reset = self.confirm == self.p.active;
                self.msg.clear();
                self.confirm.clear();
                if canceling_reset {
                    self.focus_answer(w, cx);
                }
            }
            Motion => {
                #[cfg(target_os = "macos")]
                self.settings.remember(self.p.large, self.p.reduce_motion);
                self.p.reduce_motion = !self.p.reduce_motion;
                self.save();
            }
            RetrySave => {
                // The attempt and any earned XP are already in the profile.
                if self.can_retry_save() {
                    self.save();
                }
            }
            SaveName => {
                self.p.name = self.name.read(cx).value().trim().chars().take(60).collect();
                if self.save() {
                    self.name
                        .update(cx, |s, cx| s.set_value(self.p.name.clone(), w, cx));
                    self.msg = "Profile saved on this device.".into();
                }
            }
            Sample(state) => self.sample.apply(state, &self.scroll),
            Recall(action) => {
                if self.page == Page::Practice {
                    self.recall.apply(action);
                    self.scroll.set_offset(Point::default());
                }
            }
            Details(id) => {
                self.expanded_listing = (self.expanded_listing.as_ref() != Some(&id)).then_some(id);
            }
            Remove(id) => self.confirm = id,
            ConfirmRemove(id) => {
                if self.confirm != id {
                    return;
                }
                self.confirm.clear();
                self.msg = self
                    .lib
                    .remove(&local(), &id)
                    .map(|_| "Removed from your library. Your progress stays here.".into())
                    .unwrap_or_else(|e| format!("Couldn’t remove this path · {e:#}"));
                self.reload();
            }
            Install(checksum) => {
                // Bind the click to the exact package shown, even if a refresh
                // finishes between drawing the card and receiving the event.
                let Some(entry) = self
                    .catalog
                    .entries
                    .iter()
                    .find(|e| e.sha256 == checksum)
                    .cloned()
                else {
                    self.msg =
                        "The listing changed. Check the new version before installing.".into();
                    cx.notify();
                    return;
                };
                self.failed_install = None;
                self.installing = Some(entry.id.clone());
                self.confirm.clear();
                cx.spawn(async move |this, cx| {
                    // Network, digest, validation and indexing all run away from GPUI.
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let data = entry.fetch_current()?;
                            let message =
                                Library::scan().install_listing(&local(), &entry, &data)?;
                            Ok::<_, anyhow::Error>((message, Library::scan()))
                        })
                        .await;
                    this.update(cx, |v, cx| {
                        let installing = v.installing.take();
                        match result {
                            Ok((message, library)) => {
                                v.replace(library);
                                v.msg = message;
                            }
                            Err(e) => {
                                v.failed_install = installing;
                                v.msg = format!("Couldn’t install this path · {e:#}");
                            }
                        }
                        cx.notify()
                    })
                    .ok();
                })
                .detach();
            }
            #[cfg(target_os = "ios")]
            Template => ios_files::export(
                cx,
                ios_files::Action::Share,
                "my-course.json".into(),
                || Ok(include_bytes!("../../templates/starter.json").to_vec()),
            ),
            #[cfg(not(target_os = "ios"))]
            Template => {
                let rx = cx.prompt_for_new_path(
                    &dirs::document_dir().unwrap_or_else(home),
                    Some("my-course.json"),
                );
                cx.spawn(async move |this, cx| {
                    let Ok(Ok(Some(path)))=rx.await else {return};
                    let result = if path.extension().is_some_and(|v| v=="json") {
                        atomic(&path, include_bytes!("../../templates/starter.json"))
                    } else {
                        Err(anyhow::anyhow!("Use the .json file extension"))
                    };
                    this.update(cx, |s,cx| {
                        s.msg=match result {
                            Ok(()) => {
                                cx.reveal_path(&path);
                                "Starter saved. Edit the ID and lesson in a text editor, then choose Import module.".into()
                            }
                            Err(e) => e.to_string()
                        };
                        cx.notify()
                    }).ok();
                }).detach();
            }
            Import => Self::import_json(cx, "Import module", Self::install),
            Export(id) => self.certificate(&id, cx),
            SaveAsset(id, play) => self.save_asset(&id, play, cx),
        }
        cx.notify()
    }
    fn import_json(
        cx: &mut Cx,
        _prompt: &'static str,
        apply: impl FnOnce(&mut Hall, anyhow::Result<Vec<u8>>) + 'static,
    ) {
        #[cfg(not(target_os = "ios"))]
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(_prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            #[cfg(target_os = "ios")]
            let path = ios_files::pick_json().await;
            #[cfg(not(target_os = "ios"))]
            let path = match picker.await {
                Ok(files) => files.map(|paths| paths.and_then(|p| p.into_iter().next())),
                Err(_) => return,
            };
            let data = match path {
                Ok(None) => return,
                Ok(Some(path)) => {
                    cx.background_executor()
                        .spawn(async move { read(&path) })
                        .await
                }
                Err(error) => Err(error),
            };
            let _ = this.update(cx, |s, cx| {
                apply(s, data);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn install(&mut self, data: anyhow::Result<Vec<u8>>) {
        self.reload();
        self.msg = data
            .and_then(|d| self.lib.install(&local(), &d))
            .unwrap_or_else(|e| format!("Import failed • {e:#}"));
        self.reload();
    }
}

#[cfg(test)]
mod tests {
    use super::{ResetDecision, reset_decision};

    #[test]
    fn delayed_practice_import_only_updates_the_original_actor() -> anyhow::Result<()> {
        use hall_pass::{Library, Profile, handoff};

        let module = hall_pass::parse(include_bytes!("../../templates/starter.json"), false)?;
        let lesson = module.ordered().next().unwrap();
        let mut source = Profile::default();
        source.set_draft(&module, lesson, "my answer".into());
        source
            .notes
            .insert(module.uid(lesson), "private note".into());
        let library = Library {
            modules: vec![module],
            ..Default::default()
        };
        let bytes = serde_json::to_vec(&handoff::export(&library, &source))?;
        let actor = "a".repeat(64);
        let other = "b".repeat(64);
        let mut destination = Profile::default();
        for (requested, active) in [
            (actor.as_str(), "local"),
            ("local", actor.as_str()),
            (actor.as_str(), other.as_str()),
        ] {
            assert!(
                super::import_practice_for_actor(
                    requested,
                    active,
                    &library,
                    &mut destination,
                    &bytes,
                )
                .is_err()
            );
            assert_eq!(destination, Profile::default());
        }
        super::import_practice_for_actor(&actor, &actor, &library, &mut destination, &bytes)?;
        assert_eq!(destination.drafts, source.drafts);
        assert_eq!(destination.notes, source.notes);
        Ok(())
    }

    #[test]
    fn recovery_reset_prompts_only_for_exactly_changed_input() {
        let initial = "fn main() {\n    println!(\"start\");\n}\n";
        assert_eq!(
            reset_decision(initial, initial, false),
            ResetDecision::Replace
        );

        let edited = "fn main() {\n        println!(\"mine\");  \n}\n\ntrailing draft";
        assert_eq!(
            reset_decision(edited, initial, false),
            ResetDecision::Prompt
        );
        assert_eq!(
            edited,
            "fn main() {\n        println!(\"mine\");  \n}\n\ntrailing draft"
        );
        assert_eq!(
            reset_decision(edited, initial, false),
            ResetDecision::Prompt
        );

        assert_eq!(
            reset_decision(edited, initial, true),
            ResetDecision::Replace
        );
    }
}
