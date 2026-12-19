use super::*;
use award_view::CERTIFICATE_INLINE;
use insignia::{Finish, badge};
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
        award_view::Awards {
            collection,
            xp: p.xp(),
            count: p.credentials.len(),
            certs: self.page == Page::Certificates,
            profile: Act::Go(Page::Profile),
            awards: Act::Go(Page::Awards),
            certificates: Act::Go(Page::Certificates),
        }
        .render(
            cx,
            || self.journey_panel(&progress, cx),
            |list| {
                let mut certificates = display::collection(list, self, cx);
                for m in &self.lib.modules {
                    if !m.certificate || p.credentials.contains_key(&m.id) {
                        continue;
                    }
                    let ls = m.path();
                    let n = p.count(m, &ls);
                    certificates = certificates.child(award_view::progress(
                        cx,
                        &m.title,
                        n,
                        ls.len(),
                        Act::Go(Page::Map(m.id.clone())),
                    ));
                }
                certificates
            },
        )
    }
    pub fn certificate(&mut self, id: &str, cx: &mut Cx) {
        let Some(date) = self.p.credentials.get(id) else {
            return;
        };
        let record = display::Record::new(&self.p, id, *date);
        #[cfg(target_os = "ios")]
        ios_files::export(
            cx,
            ios_files::Action::Share,
            format!("{id}-certificate.pdf"),
            move || record.pdf(),
        );
        #[cfg(not(target_os = "ios"))]
        let rx = cx.prompt_for_new_path(
            &dirs::download_dir().unwrap_or_else(home),
            Some(&format!("{id}-certificate.pdf")),
        );
        #[cfg(not(target_os = "ios"))]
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
