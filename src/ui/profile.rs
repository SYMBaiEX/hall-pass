use super::profile_tokens as pt;
use super::*;
use gpui_component::tooltip::Tooltip;
use hall_pass::achievements::Achievements;

impl Hall {
    pub fn profile(&self, cx: &Cx) -> Div {
        let p = &self.p;
        let awards = Achievements::from_profile(p);
        let end = today();
        let narrow = viewport().columns(pt::RECORD_WIDTH, 2) == 1;
        let short = viewport().height < layout::COMPACT_HEIGHT;
        let compact = short && narrow;
        let guide_clearance = layout::BADGE + look().space(space::LG);
        let certificate_copy = col()
            .min_w_0()
            .gap(px(space::TINY))
            .child(
                txt("Certificate name", ty::CONTROL, colors().ink)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when(!short, |v| {
                v.child(txt(
                    "Shown on your profile and certificates.",
                    ty::META,
                    colors().soft,
                ))
            });
        let certificate_controls = row()
            .flex_wrap()
            .items_center()
            .gap(px(space::XS))
            .when(narrow, |v| v.w_full())
            .when(short, |v| v.pr(px(guide_clearance)))
            .child(
                div()
                    .when(narrow, |v| v.flex_1().min_w(px(220.)))
                    .when(!narrow, |v| v.flex_none().w(px(layout::NAME_INPUT)))
                    .child(Input::new(&self.name).aria_label("Certificate name")),
            )
            .child(button(
                cx,
                if compact { "Save" } else { "Save name" },
                "check",
                Act::SaveName,
                false,
            ));
        let edit = if narrow {
            col()
                .gap(px(look().space(space::SM)))
                .child(certificate_copy)
                .child(certificate_controls)
        } else {
            row()
                .items_center()
                .justify_between()
                .gap(px(look().space(space::LG)))
                .child(certificate_copy.flex_1())
                .child(certificate_controls.flex_none())
        };

        let hero = profile_view::Identity {
            name: p.name.clone(),
            xp: p.xp(),
            streak: p.streak(end),
            record: p.record,
            completed: p.completed.len(),
            coding: p.coding.len(),
            credentials: p.credentials.len(),
        }
        .render(
            |size| self.item(0, size),
            insignia::league(p, mark::MEDIUM),
            Some(edit),
        );
        let mut topics = learning::mastery(&self.lib, p);
        topics.retain(|t| t.retries + t.due > 0);
        topics.sort_by_key(|t| std::cmp::Reverse((t.retries, t.due)));
        let motion = if p.reduce_motion {
            "Enable motion"
        } else {
            "Reduce motion"
        };
        let motion = button(cx, motion, "sparkle", Act::Motion, false).tooltip(|w, cx| {
            Tooltip::new("Toggle background, progress and celebration motion").build(w, cx)
        });
        let cloud = self.cloud_controls(cx);
        let completed_work = if narrow && p.courses.is_empty() && p.projects.is_empty() {
            Self::empty_finished(cx)
        } else {
            div()
                .flex()
                .when(narrow, |v| v.flex_col())
                .gap(px(look().space(space::MD)))
                .child(self.finished(false, narrow, cx))
                .child(self.finished(true, narrow, cx))
        };
        col()
            .gap(px(look().space(if short {
                space::SM
            } else {
                space::MD
            })))
            .child(profile_view::heading(cx, &awards, Some(motion), Act::Go(Page::Awards)))
            .child(hero)
            .child(cloud)
            .when(!p.portfolios.is_empty(), |page| {
                let content = row()
                    .gap(px(look().space(space::SM)))
                    .when(!narrow, |v| v.flex_1().min_w_0())
                    .child(icon("book-open", mark::COURSE, colors().accent))
                    .child(
                        col().flex_1().min_w_0().gap(px(space::XS))
                            .child(title(
                                format!("My portfolio   ·   {}", count(p.portfolios.len(), "submission", "submissions")),
                                ty::CARD_TITLE,
                            ))
                            .child(txt(
                                "Save submitted code and self-reviewed writing as Markdown. Check for private details before sharing.",
                                ty::CONTROL,
                                colors().soft,
                            )),
                    );
                let export = button(cx, "Export portfolio…", "download", Act::ExportPortfolio, false);
                let body = if narrow {
                    col().child(content).child(row().justify_end().child(export))
                } else {
                    row().child(content).child(export)
                };
                page.child(card().p(px(look().space(space::MD))).child(body.gap(px(look().space(space::SM)))))
            })
            .child(profile_view::weekly_goal(cx, p.goal(), Act::WeeklyGoal))
            .child(card().p(px(look().space(space::MD))).child(
                col().gap(px(space::SM))
                    .child(title("Take your practice with you",ty::CARD_TITLE))
                    .child(txt("Save a private JSON file with your drafts, notes, saved lessons, progress, medal count and study settings. Import adds missing drafts, notes and bookmarks. Existing work and grades stay unchanged.",ty::CONTROL,colors().soft))
                    .child(row().flex_wrap().gap(px(space::XS)).child(button(cx,"Save practice file…","download", Act::ExportPractice,false)).child(button(cx,"Import practice…","upload",Act::ImportPractice,false)))
            ))
            .when(!topics.is_empty(), |page| {
                let mut review=col().gap(px(space::SM))
                    .child(title("Topics to revisit",ty::CARD_TITLE));
                for topic in topics.into_iter().take(3){
                    let label=format!("{}   ·   {} of {} passed   ·   {} due   ·   {} missed",topic.name,topic.completed,topic.total,topic.due,topic.retries);
                    review=review.child(row().flex_wrap().gap(px(space::SM)).justify_between()
                        .child(txt(label,ty::CONTROL,colors().soft))
                        .child(link(cx,"Review lesson",Act::Go(Page::Study(topic.key)))));
                }
                page.child(card().p(px(look().space(space::MD))).child(review))
            })
            .child(profile_view::calendar(
                &p.activity(end)
                    .into_iter()
                    .map(|day| profile_view::CalendarDay {
                        date: day.date,
                        submissions: day.submissions,
                        passed: day.passed,
                    })
                    .collect::<Vec<_>>(),
                cx,
                Act::Go(Page::Courses),
                false,
            ))
            .child(completed_work)
    }

    fn empty_finished(cx: &Cx) -> Div {
        let empty_row = |symbol, shade, label, detail| {
            row()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(look().corner(radius::CHIP)))
                .bg(material::fill(Level::Well))
                .px(px(space::SM))
                .py(px(space::XS))
                .child(icon(symbol, mark::MEDIUM, shade))
                .child(
                    txt(label, ty::CONTROL, colors().ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_none(),
                )
                .child(
                    txt(detail, ty::META, colors().soft)
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                )
                .child(txt("0", ty::CONTROL, shade).flex_none())
        };
        card()
            .min_w_0()
            .p(px(look().space(space::MD)))
            .gap(px(space::SM))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(icon("trophy", mark::LARGE, colors().accent))
                    .child(title("Completed work", ty::CARD_TITLE).flex_1().min_w_0())
                    .child(txt("0", ty::ANSWER, colors().accent)),
            )
            .child(empty_row(
                "book-open",
                colors().lilac,
                "Courses",
                "Pass every exercise in a course",
            ))
            .child(empty_row(
                "hammer",
                colors().accent,
                "Projects",
                "Finish a project",
            ))
            .child(
                row()
                    .justify_end()
                    .child(link(cx, "Browse courses", Act::Go(Page::Courses))),
            )
    }

    fn finished(&self, projects: bool, stacked: bool, cx: &Cx) -> Div {
        let (records, label, symbol, shade) = if projects {
            (
                &self.p.projects,
                "Completed projects",
                "hammer",
                colors().accent,
            )
        } else {
            (
                &self.p.courses,
                "Completed courses",
                "book-open",
                colors().lilac,
            )
        };
        let mut list = card()
            .when(!stacked, |v| v.flex_1())
            .min_w_0()
            .p(px(look().space(space::MD)))
            .gap(px(space::SM))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(icon(symbol, mark::LARGE, shade))
                    .child(title(label, ty::CARD_TITLE).flex_1().min_w_0())
                    .child(txt(records.len().to_string(), ty::ANSWER, shade)),
            );
        if records.is_empty() {
            let note = if projects {
                "Finish a project to add it here."
            } else {
                "Pass every exercise in a course to add it here."
            };
            let note = txt(note, ty::CONTROL, colors().soft);
            let browse = link(cx, "Browse courses", Act::Go(Page::Courses));
            if stacked {
                return list.child(col().gap(px(space::XS)).child(note).child(browse));
            }
            return list.child(
                row()
                    .justify_between()
                    .gap(px(space::XS))
                    .child(note.flex_1().min_w_0())
                    .child(browse.flex_none()),
            );
        }
        for key in records {
            let (module, course) = key.split_once("/course/").unwrap_or(("", key));
            let available = self
                .lib
                .modules
                .iter()
                .find(|m| m.id == module)
                .and_then(|m| {
                    m.courses
                        .iter()
                        .find(|c| c.id == course && c.project == projects)
                        .map(|c| (m, c))
                });
            if let Some((m, c)) = available {
                let destination = Act::Go(Page::Syllabus(m.id.clone(), c.id.clone()));
                list = list.child(
                    tap(cx, c.title.clone(), destination)
                        .rounded(px(look().corner(radius::CHIP)))
                        .p(px(space::XS))
                        .hover(|v| v.bg(rgb(colors().hover)))
                        .child(
                            row()
                                .gap(px(space::SM))
                                .child(icon("circle-check", mark::MEDIUM, colors().green))
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            txt(c.title.clone(), ty::BODY, colors().ink)
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(txt(m.title.clone(), ty::META, colors().soft)),
                                )
                                .child(icon("chevron-right", mark::MEDIUM, colors().soft)),
                        ),
                );
            } else {
                let name = self
                    .p
                    .course_titles
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| course.replace('-', " "));
                list = list.child(
                    row()
                        .gap(px(space::SM))
                        .p(px(space::XS))
                        .child(icon("circle-check", mark::MEDIUM, colors().green))
                        .child(txt(name, ty::BODY, colors().ink).flex_1().min_w_0())
                        .child(txt("Module unavailable", ty::META, colors().soft).flex_none()),
                );
            }
        }
        list
    }
}

impl Hall {
    pub(super) fn export_practice(&mut self, cx: &mut Cx) {
        let document = handoff::export(&self.lib, &self.p).to_string();
        self.save_document(document, "Hall-Pass-practice.json", "json", cx);
    }

    pub(super) fn export_portfolio(&mut self, cx: &mut Cx) {
        if self.p.portfolios.is_empty() {
            self.msg = "Submit a program or self-reviewed piece first.".into();
            return;
        }
        let document = self.p.portfolio_markdown();
        self.save_document(document, "Hall-Pass-portfolio.md", "md", cx);
    }

    pub(super) fn save_document(
        &self,
        document: String,
        name: &'static str,
        ext: &'static str,
        cx: &mut Cx,
    ) {
        #[cfg(target_os = "ios")]
        {
            debug_assert!(name.ends_with(ext));
            ios_files::export(cx, ios_files::Action::Share, name.into(), move || {
                Ok(document.into_bytes())
            });
        }
        #[cfg(not(target_os = "ios"))]
        let rx = cx.prompt_for_new_path(&dirs::download_dir().unwrap_or_else(home), Some(name));
        #[cfg(not(target_os = "ios"))]
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let result = if path.extension().is_some_and(|v| v == ext) {
                    atomic(&path, document.as_bytes())
                } else {
                    Err(anyhow::anyhow!("Use the .{ext} file extension"))
                };
                this.update(cx, |s, cx| {
                    s.msg = result
                        .map(|_| format!("Saved to {}", path.display()))
                        .unwrap_or_else(|e| e.to_string());
                    cx.notify()
                })
                .ok();
            }
        })
        .detach()
    }
}
