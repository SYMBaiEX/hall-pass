use super::*;
use insignia::{Finish, badge};
const CERTIFICATE_INLINE: f32 = 720.;
mod certificate;
mod display;

impl Hall {
    pub(super) fn quest_target(&self, key: &str) -> Option<(String, Act)> {
        let (m, _, _, lesson) = self.lib.lookup(key)?;
        let action = if self.p.done(m, lesson) {
            Act::QuestReview(key.to_owned())
        } else if self.p.practice_origin.is_some() && matches!(self.page, Page::Study(_)) {
            Act::ResumeStudy(key.to_owned())
        } else {
            Act::Go(Page::Study(key.to_owned()))
        };
        Some((lesson.title.clone(), action))
    }
    pub(super) fn journey_panel(&self, progress: &achievements::Journey, cx: &Cx) -> Div {
        let plan = learning::quest_plan(&self.lib, &self.p, today(), progress);
        let crew = look().crew;
        journey::panel(
            progress,
            self.chat.name(crew.selected),
            self.guide_image(crew),
            &plan,
            |key| self.quest_target(key),
            cx,
        )
    }
    pub fn awards(&self, cx: &Cx) -> Div {
        let p = &self.p;
        let progress = achievements::Journey::from_profile(p, today());
        let collection = &progress.medals;
        #[cfg(feature = "visual-tests")]
        smoke::SCHOLAR_COUNT.set(Some((
            collection.tracks[0].count,
            smoke::VISIBLE_FRAME.get(),
        )));
        let stacked = viewport().inner() < CERTIFICATE_INLINE;
        let height_constrained = viewport().height < layout::COMPACT_HEIGHT;
        let compact = stacked && height_constrained;
        let heading = title("Achievements", if compact { ty::SECTION } else { ty::PAGE });
        let medal_count = tag(
            "trophy",
            format!(
                "{} / {} medals earned",
                collection.earned(),
                collection.total()
            ),
            colors().accent,
        );
        let level = txt(
            format!("Level {}  ·  {} XP", p.level(), p.xp()),
            ty::BODY,
            colors().soft,
        );
        let profile = link(cx, "Profile", Act::Go(Page::Profile)).flex_none();
        let heading = if stacked {
            col()
                .gap(px(space::TINY))
                .child(row().justify_between().child(heading).child(profile))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .justify_between()
                        .child(medal_count)
                        .child(level),
                )
        } else {
            row()
                .gap(px(look().space(space::MD)))
                .child(heading)
                .child(medal_count)
                .child(div().flex_1())
                .child(level)
                .child(profile)
        };
        let certs = self.page == Page::Certificates;
        let page_gap = look().space(if compact { space::SM } else { space::MD });
        let header_gap = if compact {
            look().space(space::TINY)
        } else {
            page_gap
        };
        let tabs = row()
            .flex_wrap()
            .gap(px(space::SM))
            .child(chip(cx, "Medals", !certs, Act::Go(Page::Awards)))
            .child(chip(
                cx,
                &format!("Certificates  ·  {}", p.credentials.len()),
                certs,
                Act::Go(Page::Certificates),
            ))
            .when(!certs, |v| {
                v.child(txt(
                    if compact {
                        "Select a medal."
                    } else {
                        "Select a medal to see how to earn it."
                    },
                    ty::CONTROL,
                    colors().soft,
                ))
            });
        let mut view = col()
            .gap(px(page_gap))
            .child(col().gap(px(header_gap)).child(heading).child(tabs));
        if !certs {
            let medals = medals::grid(collection);
            let journey = self.journey_panel(&progress, cx);
            view = if height_constrained {
                view.child(medals).child(journey)
            } else {
                view.child(journey).child(medals)
            };
            return view;
        }
        let certificate_gap = if compact && p.credentials.is_empty() {
            look().space(space::XS)
        } else {
            page_gap
        };
        let mut certificates = display::collection(col().gap(px(certificate_gap)), self, cx);
        for m in &self.lib.modules {
            if !m.certificate || p.credentials.contains_key(&m.id) {
                continue;
            }
            let ls = m.path();
            let n = p.count(m, &ls);
            let title_width = (viewport().inner() * 0.36).clamp(250., 360.);
            let summary = row()
                .gap(px(space::SM))
                .when(!stacked, |v| v.w(px(title_width)).flex_none())
                .child(icon("award", mark::MEDIUM, colors().accent))
                .child(title(m.title.clone(), ty::ROW_TITLE).flex_1().min_w_0());
            let open = row()
                .flex_none()
                .items_center()
                .gap(px(space::TINY))
                .child(
                    txt("Open path", ty::CONTROL, colors().accent).font_weight(FontWeight::MEDIUM),
                )
                .child(icon("chevron-right", mark::SMALL, colors().accent));
            let progress = row()
                .gap(px(look().space(space::MD)))
                .when(!stacked, |v| v.flex_1().min_w_0())
                .when(stacked, |v| v.w_full())
                .child(
                    material::number(format!("{n} / {}", ls.len()), ty::CONTROL, colors().soft)
                        .flex_none(),
                )
                .child(div().flex_1().min_w(px(layout::CERT_PROGRESS)).child(bar(
                    n,
                    ls.len(),
                    true,
                )))
                .child(open);
            let line = if stacked { col() } else { row() };
            let destination = Act::Go(Page::Map(m.id.clone()));
            let row = tap(
                cx,
                format!(
                    "Open path · {} · {} of {} exercises complete",
                    m.title,
                    n,
                    ls.len()
                ),
                destination,
            )
            .w_full()
            .child(line.gap(px(space::SM)).child(summary).child(progress));
            certificates = certificates.child(
                material::surface(row, Level::Panel)
                    .p(px(look().space(space::MD)))
                    .rounded(px(look().corner(radius::CARD)))
                    .hover(|v| {
                        v.bg(material::fill(Level::Tile))
                            .border_color(rgb(colors().selected_edge))
                    }),
            );
        }
        view.child(certificates)
    }
    pub fn certificate(&mut self, id: &str, cx: &mut Cx) {
        let Some(date) = self.p.credentials.get(id) else {
            return;
        };
        let record = display::Record::new(&self.p, id, *date);
        let rx = cx.prompt_for_new_path(
            &dirs::download_dir().unwrap_or_else(home),
            Some(&format!("{id}-certificate.pdf")),
        );
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let destination = path.clone();
                let r = cx
                    .background_executor()
                    .spawn(async move {
                        anyhow::ensure!(
                            destination.extension().is_some_and(|v| v == "pdf"),
                            "Use the .pdf file extension"
                        );
                        atomic(&destination, &record.pdf()?)
                    })
                    .await;
                this.update(cx, |s, cx| {
                    s.msg = r
                        .map(|_| format!("Certificate saved to {}", path.display()))
                        .unwrap_or_else(|e| e.to_string());
                    cx.notify()
                })
                .ok();
            }
        })
        .detach()
    }
}
