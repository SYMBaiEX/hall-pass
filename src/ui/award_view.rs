//! Shared medal gallery and certificate progress. Each host owns its export dialog.
use super::*;
pub(super) const CERTIFICATE_INLINE: f32 = 720.;

pub(super) struct Awards<'a> {
    pub collection: &'a achievements::Achievements,
    pub xp: usize,
    pub count: usize,
    pub certs: bool,
    pub profile: Act,
    pub awards: Act,
    pub certificates: Act,
}

impl Awards<'_> {
    pub fn render(
        self,
        cx: &Cx,
        journey: impl FnOnce() -> Div,
        records: impl FnOnce(Div) -> Div,
    ) -> Div {
        let Self {
            collection,
            xp,
            count,
            certs,
            profile,
            awards,
            certificates,
        } = self;
        let stacked = viewport().inner() < CERTIFICATE_INLINE;
        let height_constrained = viewport().height < layout::COMPACT_HEIGHT;
        let compact = stacked && height_constrained;
        let certificate_page = cfg!(target_os = "macos") && certs;
        let heading = title(
            if certificate_page {
                "Certificates"
            } else {
                "Achievements"
            },
            if compact { ty::SECTION } else { ty::PAGE },
        );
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
            format!("Level {}  ·  {} XP", achievements::level_for_xp(xp), xp),
            ty::BODY,
            colors().soft,
        );
        let profile = link(cx, "Profile", profile).flex_none();
        let heading = if certificate_page {
            row().justify_between().child(heading).child(profile)
        } else if stacked {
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

        let page_gap = look().space(if compact { space::SM } else { space::MD });
        let header_gap = if compact {
            look().space(space::TINY)
        } else {
            page_gap
        };
        #[cfg(target_os = "macos")]
        let tabs = row()
            .child(mac::kit::segments(
                cx,
                "achievements-view",
                vec![
                    ("Medals", "Medals and weekly quests".into(), !certs, awards),
                    (
                        "Certificates",
                        format!("Certificates, {count} earned"),
                        certs,
                        certificates,
                    ),
                ],
            ))
            .when(certs, |v| {
                v.child(txt(format!("{count} earned"), ty::CONTROL, colors().soft))
            });
        #[cfg(not(target_os = "macos"))]
        let tabs = row().child(chip(cx, "Medals", !certs, awards)).child(chip(
            cx,
            &format!("Certificates  ·  {}", count),
            certs,
            certificates,
        ));
        let tabs = tabs.flex_wrap().gap(px(space::SM)).when(!certs, |v| {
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
        let view = col()
            .gap(px(page_gap))
            .child(col().gap(px(header_gap)).child(heading).child(tabs));
        if certs {
            let gap = if compact && count == 0 {
                look().space(space::XS)
            } else {
                page_gap
            };
            return view.child(records(col().gap(px(gap))));
        }
        let medals = medals::grid(collection);
        if height_constrained && !cfg!(target_os = "macos") {
            view.child(medals).child(journey())
        } else {
            view.child(journey()).child(medals)
        }
    }
}

pub(super) fn progress(cx: &Cx, name: &str, n: usize, total: usize, destination: Act) -> Div {
    let stacked = viewport().inner() < CERTIFICATE_INLINE;
    let title_width = (viewport().inner() * 0.36).clamp(250., 360.);
    let summary = row()
        .gap(px(space::SM))
        .when(!stacked, |v| v.w(px(title_width)).flex_none())
        .child(icon("award", mark::MEDIUM, colors().accent))
        .child(title(name.to_owned(), ty::ROW_TITLE).flex_1().min_w_0());
    let open = row()
        .flex_none()
        .items_center()
        .gap(px(space::TINY))
        .child(txt("Open path", ty::CONTROL, colors().accent).font_weight(FontWeight::MEDIUM))
        .child(icon("chevron-right", mark::SMALL, colors().accent));
    let progress = row()
        .gap(px(look().space(space::MD)))
        .when(!stacked, |v| v.flex_1().min_w_0())
        .when(stacked, |v| v.w_full())
        .child(material::number(format!("{n} / {}", total), ty::CONTROL, colors().soft).flex_none())
        .child(
            div()
                .flex_1()
                .min_w(px(layout::CERT_PROGRESS))
                .child(goal_bar(
                    ("certificate-goal", next_id()),
                    name,
                    n,
                    total,
                    true,
                )),
        )
        .child(open);
    let line = if stacked { col() } else { row() };

    let row = tap(
        cx,
        format!(
            "Open path · {} · {} of {} exercises complete",
            name, n, total
        ),
        destination,
    )
    .w_full()
    .child(line.gap(px(space::SM)).child(summary).child(progress));
    div().child(
        material::surface(row, Level::Panel)
            .p(px(look().space(space::MD)))
            .rounded(px(look().corner(radius::CARD)))
            .hover(|v| {
                v.bg(material::fill(Level::Tile))
                    .border_color(rgb(colors().selected_edge))
            }),
    )
}
