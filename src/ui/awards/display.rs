//! Personal practice records. The preview and the saved PDF use the same fields and artwork.
use super::*;
use chrono::NaiveDate;

#[derive(Clone, Hash)]
pub(super) struct Record {
    student: String,
    label: String,
    id: String,
    date: NaiveDate,
}

impl Record {
    pub(super) fn new(p: &Profile, id: &str, date: NaiveDate) -> Self {
        let student = if p.name.trim().is_empty() {
            "Learner"
        } else {
            &p.name
        };
        Self {
            student: student.to_owned(),
            label: p
                .certificate_titles
                .get(id)
                .map(String::as_str)
                .unwrap_or(id)
                .to_owned(),
            id: id.to_owned(),
            date,
        }
    }

    pub(super) fn pdf(&self) -> anyhow::Result<Vec<u8>> {
        certificate::make_pdf(&self.student, &self.label, &self.id, self.date)
    }

    fn image(self) -> Option<Arc<RenderImage>> {
        let map = certificate::thumbnail(&self.student, &self.label, &self.id, self.date).ok()?;
        // GPUI's native texture format is BGRA, tiny-skia's pixels are premultiplied RGBA.
        let pixels = map
            .pixels()
            .iter()
            .flat_map(|pixel| {
                let c = pixel.demultiply();
                [c.blue(), c.green(), c.red(), c.alpha()]
            })
            .collect();
        let image = image::RgbaImage::from_raw(map.width(), map.height(), pixels)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    }
}

#[derive(Default)]
struct Preview {
    image: Option<Arc<RenderImage>>,
    expanded: bool,
}

impl Preview {
    // Keep a personal image only while its row is mounted. Repaint on a name or title change.
    fn load(record: Record, cx: &mut Context<Self>) -> Self {
        cx.on_release(|preview, cx| {
            if let Some(image) = preview.image.take() {
                cx.drop_image(image, None)
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let image = cx
                .background_executor()
                .spawn(async move { record.image() })
                .await;
            let _ = this.update(cx, |preview, cx| {
                preview.image = image;
                cx.notify();
            });
        })
        .detach();
        Self::default()
    }
}

/// Show the same engraving before the first award without creating a credential
/// or letting the sample reach the export action.
#[cfg(target_os = "macos")]
#[derive(IntoElement)]
struct SampleSheet;

#[cfg(target_os = "macos")]
impl RenderOnce for SampleSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preview = window.use_keyed_state("sample-sheet", cx, |_, cx| {
            Preview::load(
                Record {
                    student: "Sample Learner".into(),
                    label: "Computer Science · v1.2.0".into(),
                    id: "org.hallpass.cs".into(),
                    date: NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(),
                },
                cx,
            )
        });
        let width = if viewport().inner() < CERTIFICATE_INLINE {
            102.
        } else {
            186.
        };
        row()
            .flex_none()
            .justify_center()
            .w(px(width))
            .h(px(width * 210. / 297.))
            .when_some(preview.read(cx).image.clone(), |v, sheet| {
                v.child(material::reveal(
                    "sample-arrival",
                    div()
                        .size_full()
                        .shadow(vec![material::shade(4., 9., 0., 115)])
                        .child(img(sheet).size_full().object_fit(ObjectFit::Contain)),
                ))
            })
    }
}

#[derive(IntoElement)]
struct Earned {
    record: Record,
    width: f32,
    save: Stateful<Div>,
}

impl RenderOnce for Earned {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            record,
            width,
            save,
        } = self;
        let key = gpui::hash(&record);
        let preview = window.use_keyed_state(("certificate", key), cx, |_, cx| {
            Preview::load(record.clone(), cx)
        });
        let state = preview.read(cx);
        let expanded = state.expanded;
        let beside = expanded && width >= layout::SUMMARY_WIDTH;
        let vertical = (expanded && !beside) || width < CERTIFICATE_INLINE;
        let padding = look().space(space::LG);
        let c = colors();
        let side_actions = width >= layout::SUMMARY_WIDTH && !beside;
        let mut actions = if side_actions {
            col().flex_none()
        } else {
            row().flex_wrap()
        }
        .gap(px(space::SM))
        .child(save);
        // Reserve the sheet's full footprint while the worker prepares the image.
        let w = if beside {
            // Leave room for the header, study bar and name reminder, and
            // keep enough width for the record and both controls alongside.
            let fit = (viewport().height - 430.) * 297. / 210.;
            fit.clamp(400., 850.).min(width - 3. * padding - 290.)
        } else if expanded {
            (width - 2. * padding - space::XS).min(740.)
        } else {
            (width * 0.24).clamp(224., 286.)
        };
        let sheet = row()
            .flex_none()
            .justify_center()
            .w(px(w))
            .h(px(w * 210. / 297.));
        let paper = if let Some(image) = state.image.clone() {
            let label = if expanded { "Close preview" } else { "Preview" };
            let toggle = interactive(("preview", key), format!("{label} · {}", record.label))
                .aria_expanded(expanded)
                .on_click(move |_, _, cx| {
                    preview.update(cx, |state, cx| {
                        state.expanded = !state.expanded;
                        cx.notify();
                    })
                });
            actions = actions.child(styled_button(
                toggle,
                label,
                if expanded { "x" } else { "search" },
                false,
            ));
            sheet
                .shadow(vec![
                    material::shade(2., 4., 0., 110),
                    material::shade(7., 15., -4., 150),
                ])
                .child(img(image).size_full().object_fit(ObjectFit::Contain))
        } else {
            sheet.child(badge("ribbon", 2, Finish::Earned, layout::TRACK))
        };
        #[cfg(feature = "visual-tests")]
        let actions = actions.when(record.id == "edu.fieldnotes", |v| {
            v.on_children_prepainted(move |bounds, _, _| {
                smoke::CERT_PREVIEW.set(bounds.get(1).map(|button| (button.center(), expanded)));
            })
        });
        #[cfg(target_os = "macos")]
        let paper = if expanded {
            material::reveal(("earned-sheet", key), paper)
        } else {
            paper.into_any_element()
        };
        let (subject, code) = certificate::title_and_code(&record.label, &record.id);
        let text = col()
            .min_w_0()
            .when(side_actions, |v| v.flex_1())
            .gap(px(space::XS))
            .child(tag(
                "circle-check",
                format!("Completed {}", record.date.format("%-d %B %Y")),
                c.soft,
            ))
            .child(title(subject.to_owned(), ty::SECTION))
            .child(txt(format!("Awarded to {}", record.student), ty::BODY, c.ink).truncate())
            .child(material::number(code, ty::META, c.soft).truncate());
        let details = if side_actions { row() } else { col() }
            .min_w_0()
            .when(!vertical, |v| v.flex_1())
            .gap(px(space::SM))
            .child(text)
            .child(actions);
        let line = if vertical {
            col()
                .child(details)
                .child(row().justify_center().child(paper))
        } else {
            row().child(paper).child(details)
        };
        material::surface(line, Level::Hero)
            .p(px(padding))
            .gap(px(padding))
            .rounded(px(look().corner(radius::CARD)))
    }
}

pub(super) fn collection(mut view: Div, hall: &Hall, cx: &Cx) -> Div {
    let p = &hall.p;
    let empty = p.credentials.is_empty();
    let eligible = hall
        .lib
        .modules
        .iter()
        .any(|m| m.certificate && !p.credentials.contains_key(&m.id));
    let heading = if empty {
        "Earn your first certificate"
    } else {
        "Certificates of completion"
    };
    let compact = viewport().height < layout::COMPACT_HEIGHT;
    let compact_hero = compact && empty;
    let narrow = viewport().inner() < CERTIFICATE_INLINE;
    let heading_size = if compact { ty::ROW_TITLE } else { ty::SECTION };
    let body_size = if compact { ty::CONTROL } else { ty::BODY };
    let credit_size = if compact { ty::META } else { ty::CONTROL };
    let intro = col()
        .min_w_0()
        .gap(px(if compact_hero {
            space::TINY * 0.5
        } else {
            space::TINY
        }))
        .when(narrow, |v| {
            v.pr(px(if compact_hero {
                space::TINY
            } else if compact {
                space::SM
            } else {
                mark::DIPLOMA + space::XS
            }))
        })
        .child(title(heading, heading_size))
        .when(empty, |v| {
            v.child(txt(
                if compact {
                    "Complete an eligible path to earn a personalized PDF."
                } else {
                    "Pass every exercise in an eligible path to earn a PDF with your name on it."
                },
                body_size,
                colors().ink,
            ))
        })
        .child(txt(
            if compact {
                "No academic credit; verified assessments are separate."
            } else {
                "Self-reported practice earns no academic credit. Verified assessments are separate."
            },
            credit_size,
            colors().soft,
        ));
    let sample = cfg!(target_os = "macos") && empty && viewport().inner() >= 420.;
    let heading = row()
        .gap(px(if compact_hero {
            space::XS
        } else if compact {
            space::SM
        } else {
            space::MD
        }))
        .when(!sample, |v| {
            v.child(hall.item(
                3,
                if compact_hero {
                    mark::DIPLOMA * 0.54
                } else if compact {
                    mark::DIPLOMA * 0.72
                } else {
                    mark::DIPLOMA
                },
            ))
        })
        .child(intro.flex_1());
    #[cfg(target_os = "macos")]
    let heading = heading.when(sample, |v| v.child(SampleSheet));
    view = view.child(if empty {
        material::surface(heading, Level::Hero)
            .p(px(look().space(if compact {
                space::SM
            } else {
                space::LG
            })))
            .rounded(px(look().corner(radius::CARD)))
            .when(!eligible, |v| {
                v.child(link(cx, "Browse paths", Act::Go(Page::Shop)))
            })
    } else {
        heading.mt(px(space::SM))
    });
    #[cfg(target_os = "macos")]
    if !empty && p.name.trim().is_empty() {
        view = view.child(
            row()
                .flex_wrap()
                .gap(px(space::SM))
                .child(txt(
                    "Your PDF will say “Learner” until you add your name.",
                    ty::CONTROL,
                    colors().soft,
                ))
                .child(link(cx, "Edit profile", Act::Go(Page::Profile))),
        );
    }
    let mut earned: Vec<_> = p.credentials.iter().collect();
    earned.sort_by_key(|(_, date)| std::cmp::Reverse(**date));
    for (id, date) in earned {
        let record = Record::new(p, id, *date);
        let save = button(cx, "Save PDF…", "download", Act::Export(id.clone()), true)
            .aria_label(format!("Save PDF for {}", record.label));
        view = view.child(Earned {
            record,
            width: viewport().inner(),
            save,
        });
    }
    view.when(eligible, |v| {
        v.child(title("Eligible paths", ty::ROW_TITLE))
    })
}

#[cfg(test)]
mod tests {
    use super::{NaiveDate, Profile, Record};

    #[test]
    fn preview_tracks_the_learner_and_retains_the_earned_path_title() {
        let id = "example.fieldnotes";
        let mut profile = Profile::default();
        let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let old = Record::new(&profile, id, date);
        assert_eq!(old.student, "Learner");
        assert_eq!(old.label, id);
        profile
            .certificate_titles
            .insert(id.to_owned(), "Field Notes · v1.0.0".into());
        profile.name = "Mara".into();
        let award = Record::new(&profile, id, date);
        assert_eq!(award.label, "Field Notes · v1.0.0");
        assert!(award.pdf().unwrap().starts_with(b"%PDF-"));
        let image = award.clone().image().expect("real certificate thumbnail");
        assert_eq!(image.as_bytes(0).unwrap().len(), 1188 * 840 * 4);
        profile.name = "Sam".into();
        assert_ne!(
            gpui::hash(&award),
            gpui::hash(&Record::new(&profile, id, date))
        );
    }
}
