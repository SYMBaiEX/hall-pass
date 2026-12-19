//! Map Cloud account totals to the same profile as the Mac, including uninstalled courses.
use super::*;

impl Workspace {
    pub(super) fn profile_identity(&self, cx: &Cx) -> Div {
        let medals = &self.stats.journey.medals;
        let xp = self.progress["rewards"]["xp"].as_u64().unwrap_or_default() as usize;
        let (tier, _) = achievements::league_for_xp(xp);
        let identity = profile_view::Identity {
            name: self.progress["name"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            xp,
            streak: self.progress["streak"].as_u64().unwrap_or_default() as usize,
            record: medals.tracks[1].count,
            completed: self.stats.lessons_passed(),
            coding: medals.tracks[2].count,
            credentials: self.progress["certificates"].as_u64().unwrap_or_default() as usize,
        };
        col()
            .gap(px(look().space(space::MD)))
            .child(profile_view::heading(
                cx,
                medals,
                None,
                Act::Nav(Nav::To(Page::Achievements)),
            ))
            .child(identity.render(
                |side| {
                    row()
                        .flex_none()
                        .size(px(side))
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(colors().control_top))
                        .child(icon("user-round", (side * 0.53) as u16, colors().ink))
                },
                insignia::badge(
                    "shield",
                    tier,
                    insignia::Finish::Emblem,
                    f32::from(mark::MEDIUM),
                ),
                None,
            ))
    }
    pub(super) fn profile_goal(&self, cx: &Cx) -> Div {
        let goal = self.progress["goal"].as_u64().unwrap_or(3) as u8;
        profile_view::weekly_goal(cx, goal, |n| Act::Nav(Nav::Goal(usize::from(n))))
    }

    pub(super) fn profile_activity(&self, cx: &Cx) -> Div {
        let days = serde_json::from_value::<Vec<profile_view::CalendarDay>>(
            self.progress["activity"].clone(),
        )
        .unwrap_or_default();
        profile_view::calendar(&days, cx, Act::Nav(Nav::To(Page::Courses)), true)
    }
}
