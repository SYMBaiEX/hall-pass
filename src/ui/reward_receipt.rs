//! Reward calculation and receipt shared by the desktop and browser.
use super::*;
use achievements::{Journey, Track};
use insignia::Finish;

pub(super) struct Unlock {
    pub symbol: &'static str,
    pub tier: usize,
    pub name: String,
    pub reason: String,
}

impl Unlock {
    fn new(track: Track, tier: usize) -> Self {
        let medal = track.tiers()[tier];
        let n = medal.goal;
        let unit = track.goal_unit(n);
        let reason = match track.symbol {
            "graduation-cap" => format!("Passed {n} {unit}"),
            "flame" => format!("Studied {n} days in a row"),
            "code-xml" => format!("Solved {n} {unit}"),
            "crown" => format!("Reached level {n}"),
            "calendar-days" if n == 1 => "First day of study".into(),
            "calendar-days" => format!("Studied on {n} different days"),
            "book-check" if n == 1 => "Revisited a lesson on a later day".into(),
            "book-check" => format!("Reviewed {n} lessons on later days"),
            _ => format!("Completed {n} {unit}"),
        };
        Self {
            symbol: track.symbol,
            tier,
            name: format!("{}  ·  {}", track.title, medal.name),
            reason,
        }
    }
}

const RECEIPT_BADGE: f32 = 28.;
const RECEIPT_LINE: f32 = 18.;
const HIDDEN_LINE: f32 = 15.;
const SHOWN_MEDALS: usize = 2;
fn receipt_text(index: usize, m: &Unlock, size: f32, line: f32) -> Stateful<Div> {
    let c = colors();
    let separator = "  ·  ";
    let text = format!("{}{}{}", m.name, separator, m.reason);
    let text_end = text.len();
    let name_end = m.name.len();
    let reason_start = name_end + separator.len();
    div()
        .id(("receipt-text", index))
        .role(Role::Paragraph)
        .aria_label(format!("{}. {}", m.name, m.reason))
        .min_w_0()
        .text_size(px(size))
        .text_color(rgb(c.soft))
        .line_height(px(line))
        .child(StyledText::new(text).with_highlights(vec![
            (
                0..name_end,
                HighlightStyle {
                    color: Some(rgb(c.ink).into()),
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                },
            ),
            (
                reason_start..text_end,
                HighlightStyle {
                    color: Some(rgb(c.soft).into()),
                    ..Default::default()
                },
            ),
        ]))
}

fn medal_row(index: usize, m: &Unlock) -> Stateful<Div> {
    let badge = insignia::badge(m.symbol, m.tier, Finish::Earned, RECEIPT_BADGE);
    #[cfg(target_os = "macos")]
    let badge = if look().modern() && material::motion() {
        let key = SharedString::from(format!("earned-{}-{}-{index}", m.symbol, m.tier));
        let animation = Animation::new(Duration::from_millis(320)).with_easing(mac::motion::reveal);
        let stamp = badge.with_animation(key, animation, move |v, t| {
            let phase = ((t - index as f32 * 0.25) / (1. - index as f32 * 0.25)).max(0.);
            v.size(px(RECEIPT_BADGE * (0.8 + 0.2 * phase)))
        });
        row()
            .justify_center()
            .flex_none()
            .size(px(RECEIPT_BADGE))
            .child(stamp)
    } else {
        badge
    };
    row()
        .id(("receipt-medal", index))
        .role(Role::Group)
        .aria_label(format!("{}. {}", m.name, m.reason))
        .flex_none()
        .min_w_0()
        .gap(px(space::XS))
        .child(badge)
        .child(receipt_text(index, m, ty::CONTROL as f32, RECEIPT_LINE).flex_1())
}

fn more_row(hidden: &[Unlock]) -> Stateful<Div> {
    let count = hidden.len();
    let names = hidden
        .iter()
        .map(|m| format!("{}. {}", m.name, m.reason))
        .collect::<Vec<_>>()
        .join("; ");
    row()
        .id(("receipt-more-medals", count))
        .role(Role::Group)
        .aria_label(format!(
            "{} more {} unlocked: {}",
            count,
            if count == 1 { "reward" } else { "rewards" },
            names
        ))
        .flex_none()
        .min_w_0()
        .gap(px(space::XS))
        .child(
            row()
                .flex_none()
                .w(px(RECEIPT_BADGE))
                .h(px(RECEIPT_LINE))
                .justify_center()
                .child(icon("award", mark::SMALL, colors().soft)),
        )
        .child(
            col()
                .min_w_0()
                .flex_1()
                .gap(px(1.))
                .child(
                    txt(format!("+{count} more"), ty::META, colors().soft)
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(RECEIPT_LINE))
                        .truncate(),
                )
                .children(
                    hidden.iter().enumerate().map(|(i, m)| {
                        receipt_text(SHOWN_MEDALS + i, m, ty::META as f32, HIDDEN_LINE)
                    }),
                ),
        )
}

pub(super) fn unlocks(before: &Journey, after: &Journey, name: &str) -> Vec<Unlock> {
    let events = after.milestones(before, name);
    let mut medals: Vec<_> = before
        .medals
        .tracks
        .into_iter()
        .zip(after.medals.tracks)
        .flat_map(|(old, new)| (old.earned()..new.earned()).map(move |i| Unlock::new(new, i)))
        .collect();
    medals.extend(events.into_iter().map(|name| Unlock {
        symbol: after.current().symbol,
        tier: after.current().tier,
        name,
        reason: format!(
            "{}  ·  {} of 3 weekly quests",
            after.current().name,
            after.completed()
        ),
    }));
    medals
}

pub(super) fn receipt(medals: &[Unlock]) -> impl Iterator<Item = Stateful<Div>> + use<'_> {
    let visible = medals.len().min(SHOWN_MEDALS);
    let (shown, hidden) = medals.split_at(visible);
    shown
        .iter()
        .enumerate()
        .map(|(i, m)| medal_row(i, m))
        .chain((!hidden.is_empty()).then(|| more_row(hidden)))
}
