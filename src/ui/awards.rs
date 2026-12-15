use super::*;
use hall_pass::achievements::{Achievements, Tier, Track};
use insignia::{Finish, badge};

// Five badge buttons, focus borders, space between targets and card insets.
const TRACK_MIN_WIDTH: f32 = 336.;
const CERTIFICATE_INLINE: f32 = 720.;

#[derive(Clone, Copy)]
struct Medal {
    track: Track,
    tier: Tier,
    index: usize,
    color: u32,
}

impl Medal {
    fn label(self) -> String {
        format!("{} · {}", self.track.title, self.tier.name)
    }

    fn status(self) -> String {
        if self.tier.unlocked() {
            "Unlocked".into()
        } else {
            format!("Locked · {} to go", self.tier.remaining)
        }
    }

    fn image(self, side: f32) -> Div {
        let state = if self.tier.unlocked() {
            Finish::Earned
        } else if self.track.earned() == self.index {
            Finish::Next
        } else {
            Finish::Locked
        };
        badge(self.track.symbol, self.index, state, side)
    }
    fn details(self) -> Div {
        let earned = self.tier.unlocked();
        col()
            .gap(px(space::XS))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(self.image(layout::TRACK))
                    .child(title(self.label(), ty::SMALL_TITLE).flex_1().min_w_0()),
            )
            .child(tag(
                if earned { "badge-check" } else { "lock" },
                self.status(),
                if earned { colors().green } else { colors().ink },
            ))
            .child(bar(self.track.count, self.tier.goal, earned))
            .child(txt(
                self.track.progress(self.tier),
                ty::CONTROL,
                colors().ink,
            ))
            .child(txt(self.track.instruction, ty::CONTROL, colors().soft))
    }

    fn button(self, i: usize, selection: Entity<Option<usize>>, open: bool) -> Stateful<Div> {
        let earned = self.tier.unlocked();
        let stamp = row()
            .relative()
            .justify_center()
            .size(px(layout::BADGE))
            .child(self.image(layout::BADGE))
            .child(
                row()
                    .absolute()
                    .bottom_0()
                    .right_0()
                    .rounded_full()
                    .bg(rgb(colors().deep))
                    .child(icon(
                        if earned { "circle-check" } else { "lock" },
                        mark::SMALL,
                        if earned {
                            colors().green
                        } else {
                            colors().soft
                        },
                    )),
            );
        col()
            .id(("medal", i))
            .tab_index(0)
            .role(Role::Button)
            .aria_label(self.label())
            .aria_expanded(open)
            .aria_description(format!(
                "{}. {}. {}",
                self.status(),
                self.track.progress(self.tier),
                self.track.instruction
            ))
            .items_center()
            .flex_none()
            .cursor_pointer()
            .gap(px(space::TINY))
            .py(px(space::TINY))
            .rounded(px(look().corner(radius::CHIP)))
            .border_1()
            .border_color(if open {
                rgb(self.color).into()
            } else {
                transparent_black()
            })
            .when(open, |v| v.bg(material::fill(Level::Selected)))
            .active(|v| v.bg(material::fill(Level::Well)).opacity(0.88))
            .focus_visible(|s| s.border_color(rgb(colors().accent)))
            .hover(move |s| s.bg(rgb(colors().hover)).border_color(rgb(self.color)))
            .when(!open, |v| v.tooltip(move |_, cx| cx.new(|_| self).into()))
            .on_click(move |_, _, cx| {
                selection.update(cx, |state, cx| {
                    *state = (*state != Some(i)).then_some(i);
                    cx.notify();
                });
            })
            .child(stamp)
            .child(txt(
                self.tier.name,
                ty::LABEL,
                if earned { self.color } else { colors().soft },
            ))
            .child(material::number(
                self.tier.goal.to_string(),
                ty::LABEL,
                colors().ink,
            ))
    }
}

impl Render for Medal {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "visual-tests")]
        smoke::TOOLTIP.set(Some((
            self.track.title,
            self.tier.name,
            self.tier.remaining,
        )));
        material::surface(col(), Level::Floating)
            .rounded(px(look().corner(radius::CARD)))
            .border_color(rgb(self.color))
            .p(px(look().space(space::MD)))
            .w(px(layout::SIDEBAR))
            .child(self.details())
    }
}

#[derive(IntoElement)]
struct MedalCard(Track);
impl RenderOnce for MedalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let track = self.0;
        let selection =
            window.use_keyed_state(format!("pinned-{}", track.title), cx, |_, _| None::<usize>);
        let selected = *selection.read(cx);
        let tiers = track.tiers();
        let earned = track.earned();
        let current = tiers[earned.min(tiers.len() - 1)];
        let summary = if earned == tiers.len() {
            format!("All earned  ·  {} {}", track.count, track.unit)
        } else {
            format!(
                "{} / {} {}  ·  {} next",
                track.count,
                current.goal,
                track.goal_unit(current.goal),
                current.name
            )
        };
        let medals = std::array::from_fn::<_, 5, _>(|i| Medal {
            track,
            tier: tiers[i],
            index: i,
            color: colors().medals[i],
        });
        let buttons = row().justify_between().children(
            medals
                .iter()
                .enumerate()
                .map(|(i, m)| m.button(i, selection.clone(), selected == Some(i))),
        );
        #[cfg(feature = "visual-tests")]
        let buttons = buttons.when(track.title == "Scholar", |row| {
            row.on_children_prepainted(move |bounds, _, _| {
                smoke::MEDAL.set(Some((bounds[2].center(), selected)));
            })
        });
        card()
            .id(track.title)
            .flex_1()
            .min_w_0()
            .p(px(look().space(space::SM)))
            .gap(px(space::SM))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(badge(track.symbol, 0, Finish::Emblem, layout::TRACK))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::TINY))
                            .child(
                                row()
                                    .gap(px(space::XS))
                                    .child(title(track.title, ty::ROW_TITLE).flex_1().min_w_0())
                                    .child(material::number(
                                        format!("{earned}/{}", tiers.len()),
                                        ty::META,
                                        if earned > 0 {
                                            colors().ink
                                        } else {
                                            colors().soft
                                        },
                                    )),
                            )
                            .child(txt(summary, ty::META, colors().soft))
                            .child(bar(track.count, current.goal, true)),
                    ),
            )
            .child(
                material::surface(col(), Level::Well)
                    .rounded(px(look().corner(radius::CONTROL)))
                    .px(px(space::XS))
                    .child(buttons),
            )
            .when_some(selected, |v, i| v.child(rule()).child(medals[i].details()))
    }
}

impl Hall {
    pub fn awards(&self, cx: &Cx) -> Div {
        let p = &self.p;
        let collection = Achievements::from_profile(p);
        let columns = viewport().columns(TRACK_MIN_WIDTH, layout::CHAPTER_COLUMNS);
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
            for group in collection.tracks.chunks(columns) {
                view = view.child(
                    row()
                        .items_stretch()
                        .gap(px(look().space(space::MD)))
                        .children(group.iter().copied().map(MedalCard))
                        .children((group.len()..columns).map(|_| div().flex_1().min_w_0())),
                );
            }
            return view;
        }
        let certificates = row()
            .gap(px(space::SM))
            .mt(px(space::SM))
            .child(self.item(3, mark::DIPLOMA))
            .child(title("Certificates", ty::SECTION));
        let privacy = "Pass every exercise in an eligible path to earn a personal certificate of completion. Your name and certificates stay on this device.";
        view = view
            .child(certificates)
            .child(txt(privacy, ty::BODY, colors().soft));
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
                            format!("Completed {date}   ·   {id}"),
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
    line("For completing all exercises in", 79., 17., ink.clone());
    line(label, 64., 26., ink.clone());
    line(&format!("{id}   /   {date}"), 38., 14., ink);
    line(
        "Personal record of study    ·    Locally issued",
        27.,
        13.,
        gold,
    );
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
