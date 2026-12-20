//! The same companion and quest panel on Mac and in the Wasm workspace.
use super::*;
use achievements::Journey;
use std::collections::{HashMap, HashSet};

#[cfg(not(target_family = "wasm"))]
fn action_target(action: &Act) -> Option<&str> {
    match action {
        Act::QuestReview(key) | Act::ResumeStudy(key) => Some(key.as_str()),
        Act::Go(Page::Study(key)) => Some(key.as_str()),
        _ => None,
    }
}

fn recommendation_key(step: &achievements::QuestStep, resolved: &(String, Act)) -> String {
    // The browser resolves the exact step ID to a position. Desktop actions
    // can redirect to a different lesson and carry the resolved ID.
    #[cfg(not(target_family = "wasm"))]
    if let Some(target) = action_target(&resolved.1) {
        return target.to_owned();
    }
    step.id.clone().unwrap_or_else(|| resolved.0.clone())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RecommendationRole {
    Standalone,
    Primary(usize),
    Duplicate,
    Unresolved,
}

fn recommendation_roles(
    suggestion_key: Option<&str>,
    quest_keys: &[Option<String>],
) -> (usize, Vec<RecommendationRole>) {
    let mut counts = HashMap::new();
    for key in quest_keys.iter().flatten() {
        *counts.entry(key.clone()).or_insert(0) += 1;
    }
    let guide_count = suggestion_key
        .and_then(|key| counts.get(key))
        .copied()
        .unwrap_or_default();
    let mut claimed = HashSet::new();
    let roles = quest_keys
        .iter()
        .map(|key| {
            let Some(key) = key.as_deref() else {
                return RecommendationRole::Unresolved;
            };
            if suggestion_key == Some(key) {
                return RecommendationRole::Duplicate;
            }
            if !claimed.insert(key.to_owned()) {
                return RecommendationRole::Duplicate;
            }
            match counts.get(key).copied().unwrap_or_default() {
                count if count > 1 => RecommendationRole::Primary(count),
                _ => RecommendationRole::Standalone,
            }
        })
        .collect();
    (guide_count, roles)
}

fn quest_count_note(count: usize) -> String {
    format!(
        "Counts toward {count} weekly quest{}",
        if count == 1 { "" } else { "s" }
    )
}

fn action_row(
    lesson: String,
    label: &str,
    action: Act,
    quest_count: Option<usize>,
    cx: &Cx,
) -> Div {
    let compact = viewport().inner() < 430.;
    let mut copy = col()
        .gap(px(space::XS))
        .min_w_0()
        .when(!compact, |v| v.flex_1())
        .child(title(lesson, ty::CONTROL));
    if let Some(count) = quest_count {
        copy = copy.child(txt(quest_count_note(count), ty::META, colors().soft));
    }
    row()
        .gap(px(space::SM))
        .items_center()
        .when(compact, |v| v.flex_col().items_start())
        .child(copy)
        .child(button(cx, label, "book-open", action, false))
}

fn step_view(
    step: &achievements::QuestStep,
    resolved: Option<(String, Act)>,
    role: RecommendationRole,
    cx: &Cx,
) -> Div {
    let c = colors();
    let detail = col()
        .gap(px(space::XS))
        .child(txt(step.hint, ty::CONTROL, c.soft));
    match (resolved, role) {
        (Some((lesson, action)), RecommendationRole::Standalone) => {
            detail.child(action_row(lesson, step.label, action, None, cx))
        }
        (Some((lesson, action)), RecommendationRole::Primary(count)) => {
            detail.child(action_row(lesson, step.label, action, Some(count), cx))
        }
        _ => detail,
    }
}

fn guidance_view(
    name: &str,
    step: &achievements::QuestStep,
    resolved: Option<(String, Act)>,
    quest_count: usize,
    cx: &Cx,
) -> Div {
    let role = if quest_count > 0 {
        RecommendationRole::Primary(quest_count)
    } else {
        RecommendationRole::Standalone
    };
    col()
        .flex_none()
        .gap(px(space::XS))
        .child(title(format!("Next with {name}"), ty::ROW_TITLE))
        .child(step_view(step, resolved, role, cx))
}

pub fn guidance(
    name: &str,
    step: &achievements::QuestStep,
    resolve: impl Fn(&str) -> Option<(String, Act)>,
    cx: &Cx,
) -> Div {
    let resolved = step.id.as_deref().and_then(resolve);
    guidance_view(name, step, resolved, 0, cx)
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
    let suggestion_resolution = plan.suggestion.id.as_deref().and_then(&resolve);
    let suggestion_key = suggestion_resolution
        .as_ref()
        .map(|resolved| recommendation_key(&plan.suggestion, resolved));
    let mut quest_keys = Vec::with_capacity(plan.steps.len());
    let mut quest_resolutions = Vec::with_capacity(plan.steps.len());
    for step in &plan.steps {
        let resolved = step.id.as_deref().and_then(&resolve);
        let key = resolved
            .as_ref()
            .map(|resolved| recommendation_key(step, resolved));
        quest_keys.push(key);
        quest_resolutions.push(resolved);
    }
    let (guide_quest_count, roles) = recommendation_roles(suggestion_key.as_deref(), &quest_keys);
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
        .child(goal_bar(
            "companion-rank",
            "Rank progress",
            progress,
            goal,
            true,
        ))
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
            guide_quest_count,
            cx,
        ));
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
    for ((((q, step), resolved), role), symbol) in j
        .quests
        .iter()
        .zip(&plan.steps)
        .zip(quest_resolutions)
        .zip(roles)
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
                        .child(goal_bar(symbol, q.title, q.count, q.goal, true)),
                ),
        );
        quests = quests.child(step_view(step, resolved, role, cx));
    }
    div()
        .flex()
        .flex_none()
        .gap(px(space::MD))
        .when(stacked, |v| v.flex_col())
        .child(guide)
        .child(quests)
}

fn activation_key(key: &str, modifiers: Modifiers) -> bool {
    matches!(key, "enter" | "space") && modifiers == Modifiers::default()
}

fn next_pin(pinned: Option<usize>, index: usize) -> Option<usize> {
    (pinned != Some(index)).then_some(index)
}

#[cfg(feature = "visual-tests")]
fn press_enter(window: &mut Window, cx: &mut App) {
    let keystroke = Keystroke::parse("enter").expect("valid keystroke");
    assert!(window.dispatch_keystroke(keystroke.clone(), cx));
    assert!(
        !window
            .dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx)
            .propagate
    );
}

#[cfg(feature = "visual-tests")]
fn check_keyboard_activation(window: &mut Window, focus: FocusHandle) {
    thread_local! {
        static STARTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if std::env::var("HALL_PASS_SMOKE").as_deref() != Ok("quests") || STARTED.get() {
        return;
    }
    STARTED.set(true);
    window.on_next_frame(move |window, cx| {
        focus.focus(window, cx);
        press_enter(window, cx);
        window.on_next_frame(|window, cx| {
            window
                .render_to_image()
                .unwrap()
                .save(home().join("after-journey-crests-keyboard.png"))
                .unwrap();
            press_enter(window, cx);
            window.blur(cx);
        });
    });
}

#[derive(IntoElement)]
struct RankStrip {
    lessons: usize,
    current: usize,
}

impl RenderOnce for RankStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected = window.use_keyed_state("companion-ranks", cx, |_, _| None::<usize>);
        let focus_handles = window.use_keyed_state("companion-rank-focus", cx, |_, cx| {
            Journey::ranks()
                .iter()
                .map(|_| cx.focus_handle().tab_index(0).tab_stop(true))
                .collect::<Vec<_>>()
        });
        let pinned = *selected.read(cx);
        let c = colors();
        let mut hint = String::from("All six guides share your rank. Select a crest for details.");
        let mut strip = row().justify_between().flex_wrap();
        for (i, rank) in Journey::ranks().iter().enumerate() {
            let open = pinned == Some(i);
            let selection = selected.clone();
            let key_selection = selected.clone();
            let focus = focus_handles.read(cx)[i].clone();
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
                    .track_focus(&focus)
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
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let modifiers = event.keystroke.modifiers;
                        if activation_key(key, modifiers) {
                            cx.stop_propagation();
                            window.prevent_default();
                            if activation_press(key, modifiers, event.is_held) {
                                key_selection.update(cx, |value, cx| {
                                    *value = next_pin(*value, i);
                                    cx.notify();
                                });
                            }
                        }
                    })
                    .capture_key_up(move |event: &KeyUpEvent, window, cx| {
                        if activation_key(event.keystroke.key.as_str(), event.keystroke.modifiers) {
                            cx.stop_propagation();
                            window.prevent_default();
                        }
                    })
                    .on_click(move |_, _, cx| {
                        selection.update(cx, |value, cx| {
                            *value = next_pin(*value, i);
                            cx.notify();
                        })
                    })
                    .child(insignia::badge(rank.symbol, rank.tier, finish, 26.)),
            );
        }
        #[cfg(feature = "visual-tests")]
        {
            let handles = focus_handles.read(cx);
            if let Some(focus) = handles
                .get(self.current)
                .or_else(|| handles.first())
                .cloned()
            {
                check_keyboard_activation(window, focus);
            }
        }
        col()
            .gap(px(space::XS))
            .child(strip)
            .child(txt(hint, ty::META, c.soft))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Act, Page, RecommendationRole, next_pin, quest_count_note, recommendation_key,
        recommendation_roles,
    };

    fn step(id: Option<&str>) -> crate::achievements::QuestStep {
        crate::achievements::QuestStep {
            id: id.map(str::to_owned),
            hint: "hint",
            label: "Study",
        }
    }

    #[test]
    fn recommendation_keys_follow_the_resolved_lesson_target() {
        let step = step(Some("lesson-a"));
        let study = (
            String::from("Shared title"),
            Act::Go(Page::Study(String::from("lesson-a"))),
        );
        let review = (
            String::from("Shared title"),
            Act::QuestReview(String::from("lesson-a")),
        );
        let resume = (
            String::from("Shared title"),
            Act::ResumeStudy(String::from("lesson-a")),
        );
        let other = (
            String::from("Shared title"),
            Act::Go(Page::Study(String::from("lesson-b"))),
        );

        assert_eq!(recommendation_key(&step, &study), "lesson-a");
        assert_eq!(
            recommendation_key(&step, &study),
            recommendation_key(&step, &review)
        );
        assert_eq!(
            recommendation_key(&step, &review),
            recommendation_key(&step, &resume)
        );
        assert_ne!(
            recommendation_key(&step, &study),
            recommendation_key(&step, &other)
        );
    }

    #[test]
    fn guide_matches_collapse_every_duplicate_quest() {
        let keys = vec![
            Some(String::from("lesson-a")),
            Some(String::from("lesson-a")),
            Some(String::from("lesson-b")),
            None,
        ];

        let (guide_count, roles) = recommendation_roles(Some("lesson-a"), &keys);

        assert_eq!(guide_count, 2);
        assert_eq!(
            roles,
            vec![
                RecommendationRole::Duplicate,
                RecommendationRole::Duplicate,
                RecommendationRole::Standalone,
                RecommendationRole::Unresolved,
            ]
        );
    }

    #[test]
    fn repeated_quests_without_a_guide_match_keep_one_primary_row() {
        let keys = vec![
            Some(String::from("lesson-a")),
            Some(String::from("lesson-a")),
            Some(String::from("lesson-b")),
        ];

        let (guide_count, roles) = recommendation_roles(None, &keys);

        assert_eq!(guide_count, 0);
        assert_eq!(
            roles,
            vec![
                RecommendationRole::Primary(2),
                RecommendationRole::Duplicate,
                RecommendationRole::Standalone,
            ]
        );
    }

    #[test]
    fn quest_count_notes_pluralize_weekly_quests() {
        assert_eq!(quest_count_note(1), "Counts toward 1 weekly quest");
        assert_eq!(quest_count_note(2), "Counts toward 2 weekly quests");
    }

    #[test]
    fn pinning_toggles_open_closed_and_between_ranks() {
        assert_eq!(next_pin(None, 2), Some(2));
        assert_eq!(next_pin(Some(2), 2), None);
        assert_eq!(next_pin(Some(1), 2), Some(2));
    }

    #[cfg(feature = "visual-tests")]
    mod keyboard {
        use super::super::RankStrip;
        use gpui::{
            Context, IntoElement, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext,
            Window,
        };

        struct StripTest;

        impl Render for StripTest {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                RankStrip {
                    lessons: 1,
                    current: 1,
                }
            }
        }

        fn crest_accessibility(cx: &mut VisualTestContext) -> (usize, String) {
            cx.update(|window, _| {
                let json = window.debug_a11y_tree_json().expect("accessibility tree");
                let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
                let nodes = tree["nodes"].as_object().unwrap();
                let open = nodes
                    .values()
                    .filter(|node| node["aria"]["expanded"].as_bool() == Some(true))
                    .count();
                let focus = tree["gpui_focus"].as_str().unwrap_or_default();
                let focus_label = nodes
                    .get(focus)
                    .and_then(|node| node["aria"]["label"].as_str())
                    .unwrap_or_default()
                    .to_owned();
                (open, focus_label)
            })
        }

        #[gpui::test]
        fn rank_crests_toggle_with_unmodified_enter_and_space(cx: &mut TestAppContext) {
            let (_, cx) = cx.add_window_view(|_, _| StripTest);
            cx.simulate_accessibility_activation();
            cx.update(|window, cx| {
                window.activate_window();
                window.focus_next(cx);
            });
            cx.run_until_parked();

            let (open, focused) = crest_accessibility(cx);
            assert_eq!(open, 0);
            assert!(focused.contains("lesson"), "unexpected focus: {focused}");

            cx.simulate_keystrokes("ctrl-enter");
            let (open, _) = crest_accessibility(cx);
            assert_eq!(open, 0);

            for key in ["enter", "space"] {
                for expected in [1, 0] {
                    cx.simulate_keystrokes(key);
                    cx.simulate_event(KeyUpEvent {
                        keystroke: Keystroke::parse(key).unwrap(),
                    });
                    let (open, after_key) = crest_accessibility(cx);
                    assert_eq!(open, expected, "a full {key} press should toggle once");
                    assert_eq!(after_key, focused);
                }
            }
        }
    }
}
