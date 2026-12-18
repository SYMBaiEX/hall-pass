//! The same companion and quest panel on Mac and in the Wasm workspace.
use super::*;
use achievements::Journey;

fn recommendation_key(
    step: &achievements::QuestStep,
    resolved: &(String, Act),
) -> (String, std::mem::Discriminant<Act>) {
    let lesson = step.id.clone().unwrap_or_else(|| resolved.0.clone());
    (lesson, std::mem::discriminant(&resolved.1))
}

fn step_view(
    step: &achievements::QuestStep,
    resolved: Option<(String, Act)>,
    duplicate_note: Option<String>,
    cx: &Cx,
) -> Div {
    let c = colors();
    let detail = col()
        .gap(px(space::XS))
        .child(txt(step.hint, ty::CONTROL, c.soft));
    match (resolved, duplicate_note) {
        (Some((lesson, action)), None) => detail.child(
            row()
                .gap(px(space::SM))
                .when(viewport().inner() < 430., |v| v.flex_col().items_start())
                .child(
                    title(lesson, ty::CONTROL)
                        .min_w_0()
                        .when(viewport().inner() >= 430., |v| v.flex_1()),
                )
                .child(button(cx, step.label, "book-open", action, false)),
        ),
        (Some((lesson, _)), Some(note)) => detail.child(
            row()
                .gap(px(space::SM))
                .child(icon("sparkles", 15, c.soft))
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(title(lesson, ty::CONTROL))
                        .child(txt(note, ty::META, c.soft)),
                ),
        ),
        _ => detail,
    }
}

fn guidance_view(
    name: &str,
    step: &achievements::QuestStep,
    resolved: Option<(String, Act)>,
    cx: &Cx,
) -> Div {
    col()
        .flex_none()
        .gap(px(space::XS))
        .child(title(format!("Next with {name}"), ty::ROW_TITLE))
        .child(step_view(step, resolved, None, cx))
}

pub fn guidance(
    name: &str,
    step: &achievements::QuestStep,
    resolve: impl Fn(&str) -> Option<(String, Act)>,
    cx: &Cx,
) -> Div {
    let resolved = step.id.as_deref().and_then(|id| resolve(id));
    guidance_view(name, step, resolved, cx)
}

pub fn panel(
    j: &Journey,
    name: &str,
    portrait: Arc<RenderImage>,
    plan: &achievements::QuestPlan,
    resolve: impl Fn(&str) -> Option<(String, Act)>,
    cx: &Cx,
) -> Div {
    let c = colors();
    let stacked = viewport().inner() < 810.;
    let rank = j.current();
    let lessons = j.medals.tracks[0].count;
    let (progress, goal, hint) = match j.next() {
        Some(next) => {
            let left = next.goal - lessons;
            (
                lessons - rank.goal,
                next.goal - rank.goal,
                format!(
                    "{left} more {} to {}",
                    if left == 1 { "lesson" } else { "lessons" },
                    next.name
                ),
            )
        }
        None => (1, 1, format!("{lessons} lessons passed  ·  Highest rank")),
    };
    let suggestion_resolution = plan.suggestion.id.as_deref().and_then(|id| resolve(id));
    let suggestion_key = suggestion_resolution
        .as_ref()
        .map(|resolved| recommendation_key(&plan.suggestion, resolved));
    let guide = card()
        .p(px(space::MD))
        .gap(px(space::SM))
        .justify_center()
        .when(!stacked, |v| v.flex_1().min_w_0())
        .child(
            row()
                .gap(px(space::MD))
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .size(px(86.))
                        .child(img(portrait).size_full())
                        .child(div().absolute().bottom_0().right_0().child(insignia::badge(
                            rank.symbol,
                            rank.tier,
                            insignia::Finish::Emblem,
                            32.,
                        ))),
                )
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(space::XS))
                        .child(cap(format!("COMPANION   /   RANK {:02}", j.rank + 1)))
                        .child(title(name.to_owned(), ty::SECTION))
                        .child(txt(rank.name, ty::BODY, c.xp())),
                ),
        )
        .child(bar(progress, goal, true))
        .child(title(hint, ty::CONTROL))
        .child(RankStrip {
            lessons,
            current: j.rank,
        })
        .child(rule())
        .child(guidance_view(
            name,
            &plan.suggestion,
            suggestion_resolution,
            cx,
        ));
    let mut recommendations = std::collections::HashSet::new();
    let mut quests = card()
        .p(px(space::MD))
        .gap(px(space::SM))
        .when(!stacked, |v| v.flex_1().min_w_0())
        .child(
            row()
                .gap(px(space::SM))
                .flex_wrap()
                .justify_between()
                .child(title("Weekly quests", ty::ROW_TITLE))
                .child(txt(
                    format!("{} / 3   ·   Resets Monday", j.completed()),
                    ty::META,
                    c.soft,
                )),
        );
    for ((q, step), symbol) in
        j.quests
            .iter()
            .zip(&plan.steps)
            .zip(["flame", "sparkles", "book-open"])
    {
        let done = q.count == q.goal;
        quests = quests.child(rule()).child(
            row()
                .gap(px(space::SM))
                .child(icon(
                    if done { "circle-check" } else { symbol },
                    19,
                    if done { c.green } else { c.soft },
                ))
                .child(col().flex_1().min_w_0().child(title(q.title, ty::CONTROL)))
                .child(
                    col()
                        .flex_none()
                        .w(px(50.))
                        .gap(px(4.))
                        .child(txt(
                            format!("{} / {}", q.count, q.goal),
                            ty::CONTROL,
                            if done { c.green } else { c.ink },
                        ))
                        .child(bar(q.count, q.goal, true)),
                ),
        );
        let resolved = step.id.as_deref().and_then(|id| resolve(id));
        let key = resolved
            .as_ref()
            .map(|resolved| recommendation_key(step, resolved));
        let duplicate_note = key.as_ref().and_then(|key| {
            if suggestion_key.as_ref() == Some(key) {
                Some(format!(
                    "Same lesson as Next with {name} — progress counts here."
                ))
            } else if recommendations.contains(key) {
                Some(String::from(
                    "Already recommended above — progress counts here.",
                ))
            } else {
                None
            }
        });
        if let Some(key) = key {
            recommendations.insert(key);
        }
        quests = quests.child(step_view(step, resolved, duplicate_note, cx));
    }
    div()
        .flex()
        .flex_none()
        .gap(px(space::MD))
        .when(stacked, |v| v.flex_col())
        .child(guide)
        .child(quests)
}

#[derive(IntoElement)]
struct RankStrip {
    lessons: usize,
    current: usize,
}

impl RenderOnce for RankStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected = window.use_keyed_state("companion-ranks", cx, |_, _| None::<usize>);
        let pinned = *selected.read(cx);
        let c = colors();
        let mut hint = String::from("All six guides share your rank. Select a crest for details.");
        let mut strip = row().justify_between().flex_wrap();
        for (i, rank) in Journey::ranks().iter().enumerate() {
            let open = pinned == Some(i);
            let selection = selected.clone();
            let unlocked = self.lessons >= rank.goal;
            let detail = format!(
                "{}  ·  {} {}  ·  {}",
                rank.name,
                rank.goal,
                if rank.goal == 1 { "lesson" } else { "lessons" },
                if unlocked { "Unlocked" } else { "Locked" }
            );
            if open {
                hint = detail.clone();
            }
            let finish = if unlocked {
                insignia::Finish::Earned
            } else if i == self.current + 1 {
                insignia::Finish::Next
            } else {
                insignia::Finish::Locked
            };
            strip = strip.child(
                row()
                    .id(("rank", i))
                    .role(Role::Button)
                    .tab_index(0)
                    .aria_label(detail)
                    .aria_expanded(open)
                    .cursor_pointer()
                    .justify_center()
                    .size(px(32.))
                    .rounded(px(radius::CHIP))
                    .border_1()
                    .border_color(if open {
                        rgb(c.xp()).into()
                    } else {
                        transparent_black()
                    })
                    .focus_visible(|v| v.border_color(rgb(c.accent)))
                    .hover(move |v| v.bg(rgb(c.hover)))
                    .on_click(move |_, _, cx| {
                        selection.update(cx, |value, cx| {
                            *value = (!open).then_some(i);
                            cx.notify();
                        })
                    })
                    .child(insignia::badge(rank.symbol, rank.tier, finish, 26.)),
            );
        }
        col()
            .gap(px(space::XS))
            .child(strip)
            .child(txt(hint, ty::META, c.soft))
    }
}
