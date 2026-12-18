use super::*;
use insignia::{Finish, badge};
const CERTIFICATE_INLINE: f32 = 720.;
const PRACTICE_RECORD: &str = "Self-reported practice    ·    No academic credit";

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
        let heading = title("Achievements", ty::PAGE);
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
        let mut view = col().gap(px(look().space(space::MD))).child(heading).child(
            row()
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
                        "Select a medal to see how to earn it.",
                        ty::CONTROL,
                        colors().soft,
                    ))
                }),
        );
        if !certs {
            view = view
                .child(self.journey_panel(&progress, cx))
                .child(medals::grid(collection));
            return view;
        }
        let certificates = row()
            .gap(px(space::SM))
            .mt(px(space::SM))
            .child(self.item(3, mark::DIPLOMA))
            .child(title("Certificates", ty::SECTION));
        let requirements = "Pass every exercise in an eligible path to save a personal PDF on this Mac. Certificates record self-reported practice. Verified assessments are separate.";
        view = view
            .child(certificates)
            .child(txt(requirements, ty::BODY, colors().soft));
        for (id, date) in &p.credentials {
            let summary = row()
                .gap(px(space::SM))
                .when(!stacked, |v| v.flex_1().min_w_0())
                .child(badge("ribbon", 2, Finish::Earned, layout::TRACK))
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .child(title(
                            p.certificate_titles.get(id).unwrap_or(id).clone(),
                            ty::ROW_TITLE,
                        ))
                        .child(txt(
                            format!("Practice completed {date}   ·   {id}"),
                            ty::CONTROL,
                            colors().soft,
                        )),
                );
            let export = button(cx, "Save PDF…", "download", Act::Export(id.clone()), true);
            let line = if stacked {
                col()
                    .child(summary)
                    .child(row().justify_end().child(export))
            } else {
                row().child(summary).child(export)
            };
            view = view.child(
                card()
                    .p(px(look().space(space::MD)))
                    .child(line.gap(px(space::SM))),
            );
        }
        for m in &self.lib.modules {
            if !m.certificate || p.credentials.contains_key(&m.id) {
                continue;
            }
            let ls = m.path();
            let n = p.count(m, &ls);
            let summary = row()
                .gap(px(space::SM))
                .when(!stacked, |v| v.flex_1().min_w_0())
                .child(icon("lock", mark::MEDIUM, colors().soft))
                .child(title(m.title.clone(), ty::ROW_TITLE).flex_1().min_w_0());
            let progress = row()
                .gap(px(look().space(space::MD)))
                .child(txt(format!("{n} / {}", ls.len()), ty::CONTROL, colors().soft).flex_none())
                .child(
                    div()
                        .when(stacked, |v| v.flex_1().min_w_0())
                        .when(!stacked, |v| v.w(px(layout::CERT_PROGRESS)))
                        .child(bar(n, ls.len(), true)),
                )
                .child(link(cx, "Open path", Act::Go(Page::Map(m.id.clone()))).flex_none());
            let line = if stacked { col() } else { row() };
            view = view.child(
                card()
                    .p(px(look().space(space::MD)))
                    .child(line.gap(px(space::SM)).child(summary).child(progress)),
            );
        }
        view
    }
    pub fn certificate(&mut self, id: &str, cx: &mut Cx) {
        let Some(date) = self.p.credentials.get(id) else {
            return;
        };
        let student = if self.p.name.is_empty() {
            "Learner"
        } else {
            &self.p.name
        };
        let label = self
            .p
            .certificate_titles
            .get(id)
            .map(String::as_str)
            .unwrap_or(id);
        let pdf = make_pdf(student, label, id, &date.to_string());
        let rx = cx.prompt_for_new_path(
            &dirs::download_dir().unwrap_or_else(home),
            Some(&format!("{id}-certificate.pdf")),
        );
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let r = pdf.and_then(|b| {
                    anyhow::ensure!(
                        path.extension().is_some_and(|v| v == "pdf"),
                        "Use the .pdf file extension"
                    );
                    atomic(&path, &b)
                });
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
fn make_pdf(student: &str, label: &str, id: &str, date: &str) -> anyhow::Result<Vec<u8>> {
    use printpdf::{Color, Line, Mm, PdfDocument, Point, Rgb};
    let (doc, page, layer) = PdfDocument::new(
        "Hall Pass | Certificate of completion",
        Mm(297.),
        Mm(210.),
        "Certificate",
    );
    let layer = doc.get_page(page).get_layer(layer);
    let font = doc.add_external_font(std::io::Cursor::new(
        include_bytes!("../../Vendor/Alegreya/Alegreya.ttf").as_slice(),
    ))?;
    let print_color = |[r, g, b]: [f32; 3]| Color::Rgb(Rgb::new(r, g, b, None));
    let gold = print_color(PRINT_GOLD);
    let ink = print_color(PRINT_INK);
    layer.set_outline_color(gold.clone());
    for margin in [10., 12.] {
        let corners = [
            (margin, margin),
            (297. - margin, margin),
            (297. - margin, 210. - margin),
            (margin, 210. - margin),
        ];
        layer.add_line(Line {
            points: corners
                .map(|(x, y)| (Point::new(Mm(x), Mm(y)), false))
                .to_vec(),
            is_closed: true,
        })
    }
    let line = |s: &str, y: f32, max: f32, c: Color| {
        layer.set_fill_color(c);
        let t = s
            .chars()
            .filter(|ch| !ch.is_control())
            .take(110)
            .collect::<String>();
        layer.use_text(
            &t,
            max.min(820. / t.chars().count().max(1) as f32),
            Mm(27.),
            Mm(y),
            &font,
        )
    };
    line("H A L L    P A S S", 174., 18., gold.clone());
    line("Certificate of Completion", 146., 43., ink.clone());
    line("Awarded to", 119., 17., ink.clone());
    line(student, 100., 34., gold.clone());
    line(
        "For completing the practice exercises in",
        79.,
        17.,
        ink.clone(),
    );
    line(label, 64., 26., ink.clone());
    line(&format!("{id}   /   {date}"), 38., 14., ink);
    line(PRACTICE_RECORD, 27., 13., gold);
    Ok(doc.save_to_bytes()?)
}
#[cfg(test)]
mod tests {
    use super::make_pdf;
    #[test]
    fn generates_a_pdf_with_the_bundled_font() {
        let pdf = make_pdf(
            "Sample Learner",
            "Field Notes · v1.0.0",
            "edu.fieldnotes",
            "2026-12-15",
        )
        .unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.len() > 1024);
    }
}
