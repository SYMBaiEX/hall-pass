use super::*;
use achievements::{Achievements, Tier, Track};
use insignia::{Finish, badge};

// Five badge buttons, focus borders, space between targets and card insets.
const TRACK_MIN_WIDTH: f32 = 336.;

#[derive(Clone, Copy)]
struct Medal {
    track: Track,
    tier: Tier,
    index: usize,
    color: u32,
}

// GPUI can retain a visible tooltip across a redraw. Read the latest
// medal values from the card while keeping the button and focus IDs stable.
struct CardState {
    pinned: Option<usize>,
    medals: std::cell::Cell<[Medal; 5]>,
}

fn activation_key(key: &str, modifiers: Modifiers) -> bool {
    matches!(key, "enter" | "space") && modifiers == Modifiers::default()
}

fn next_pin(pinned: Option<usize>, index: usize) -> Option<usize> {
    (pinned != Some(index)).then_some(index)
}

fn quiet_text() -> u32 {
    mix(colors().soft, colors().ink, 62)
}

impl CardState {
    fn toggle(&mut self, index: usize) {
        self.pinned = next_pin(self.pinned, index);
    }
}

struct MedalTooltip(Entity<CardState>, usize);

impl Medal {
    fn label(self) -> String {
        format!("{} · {}", self.track.title, self.tier.name)
    }

    fn next(self) -> bool {
        !self.tier.unlocked() && self.track.earned() == self.index
    }

    fn status(self) -> String {
        if self.tier.unlocked() {
            "Unlocked".into()
        } else if self.next() {
            format!("Next · {} to go", self.tier.remaining)
        } else {
            format!("Locked · {} to go", self.tier.remaining)
        }
    }

    fn finish(self) -> Finish {
        if self.tier.unlocked() {
            Finish::Earned
        } else if self.next() {
            Finish::Next
        } else {
            Finish::Locked
        }
    }

    fn image(self, side: f32) -> Div {
        badge(self.track.symbol, self.index, self.finish(), side)
    }
    fn marker(self) -> (&'static str, u32) {
        if self.tier.unlocked() {
            ("circle-check", colors().green)
        } else if self.next() {
            ("target", self.color)
        } else {
            ("lock", quiet_text())
        }
    }

    fn details(self) -> Div {
        let earned = self.tier.unlocked();
        let (marker, shade) = self.marker();
        col()
            .gap(px(space::SM))
            .child(
                row()
                    .items_center()
                    .gap(px(space::SM))
                    .child(self.image(layout::TRACK))
                    .child(title(self.label(), ty::SMALL_TITLE).flex_1().min_w_0()),
            )
            .child(tag(marker, self.status(), shade))
            .child(goal_bar(
                "medal-detail",
                &self.label(),
                self.track.count,
                self.tier.goal,
                earned,
            ))
            .child(
                col()
                    .gap(px(space::TINY))
                    .child(txt(
                        self.track.progress(self.tier),
                        ty::CONTROL,
                        colors().ink,
                    ))
                    .child(txt(self.track.instruction, ty::CONTROL, quiet_text())),
            )
    }

    fn button(self, i: usize, selection: Entity<CardState>, open: bool) -> Stateful<Div> {
        let key_selection = selection.clone();
        let finish = self.finish();
        let unlocked = finish == Finish::Earned;
        let next = finish == Finish::Next;
        let square = cfg!(target_os = "macos");
        let highlighted = unlocked || (next && !square);
        let (marker, shade) = self.marker();
        let edge = if open || unlocked {
            self.color
        } else if next && !square {
            mix(colors().edge, self.color, 76)
        } else {
            colors().edge
        };
        let fill = mix(colors().panel, self.color, if unlocked { 14 } else { 10 });
        let stamp = if square {
            badge(
                self.track.symbol,
                self.index,
                if unlocked {
                    Finish::Earned
                } else {
                    Finish::Locked
                },
                36.,
            )
        } else {
            self.image(layout::BADGE)
        }
        .when(!highlighted, |v| {
            v.opacity(if square { 0.72 } else { 0.68 })
        });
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
            .when(square, |v| v.size(px(48.)).justify_center())
            .when(!square, |v| {
                v.w(px(layout::BADGE + space::SM)).py(px(space::XS))
            })
            .cursor_pointer()
            .gap(px(space::XS))
            .rounded(px(look().corner(radius::CHIP)))
            .border_1()
            .border_color(rgb(edge))
            .when(highlighted && !open, move |v| v.bg(rgb(fill)))
            .when(open, |v| v.bg(material::fill(Level::Selected)))
            .active(|v| v.bg(material::fill(Level::Well)).opacity(0.88))
            .focus_visible(|s| s.border_color(rgb(colors().accent)))
            .hover(move |s| s.bg(rgb(colors().hover)).border_color(rgb(self.color)))
            .when(!open, |v| {
                let card = selection.clone();
                v.tooltip(move |_, cx| cx.new(|_| MedalTooltip(card.clone(), i)).into())
            })
            .on_click(move |_, _, cx| {
                selection.update(cx, |state, cx| {
                    state.toggle(i);
                    cx.notify();
                });
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let modifiers = event.keystroke.modifiers;
                if activation_key(key, modifiers) {
                    cx.stop_propagation();
                    window.prevent_default();
                    if activation_press(key, modifiers, event.is_held) {
                        key_selection.update(cx, |state, cx| {
                            state.toggle(i);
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
            .child(stamp)
            .when(!square, |v| {
                v.child(txt(
                    self.tier.name,
                    ty::LABEL,
                    if highlighted {
                        self.color
                    } else {
                        quiet_text()
                    },
                ))
                .child(
                    row()
                        .items_center()
                        .gap(px(space::TINY))
                        .child(icon(marker, mark::SMALL, shade))
                        .child(material::number(
                            self.tier.goal.to_string(),
                            ty::LABEL,
                            if highlighted {
                                colors().ink
                            } else {
                                quiet_text()
                            },
                        )),
                )
            })
    }
}

impl Render for MedalTooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let medal = self.0.read(cx).medals.get()[self.1];
        #[cfg(feature = "visual-tests")]
        smoke::TOOLTIP.set(Some((
            medal.track.title,
            medal.tier.name,
            medal.tier.remaining,
        )));
        material::surface(col(), Level::Floating)
            .rounded(px(look().corner(radius::CARD)))
            .border_color(rgb(medal.color))
            .p(px(look().space(space::MD)))
            .w(px(layout::SIDEBAR))
            .child(medal.details())
    }
}

#[derive(IntoElement)]
struct MedalCard(Track);
impl RenderOnce for MedalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let track = self.0;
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
        let selection =
            window.use_keyed_state(format!("pinned-{}", track.title), cx, |_, _| CardState {
                pinned: None,
                medals: std::cell::Cell::new(medals),
            });
        let state = selection.read(cx);
        state.medals.set(medals);
        let selected = state.pinned;
        let buttons = row()
            .justify_between()
            .flex_wrap()
            .gap(px(space::XS))
            .children(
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
                    .child(badge(
                        track.symbol,
                        0,
                        Finish::Emblem,
                        if cfg!(target_os = "macos") {
                            40.
                        } else {
                            layout::TRACK
                        },
                    ))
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
                            .child(goal_bar(
                                "track-progress",
                                track.title,
                                track.count,
                                current.goal,
                                true,
                            )),
                    ),
            )
            .child(
                material::surface(col(), Level::Well)
                    .rounded(px(look().corner(radius::CONTROL)))
                    .px(px(space::XS))
                    .py(px(space::TINY))
                    .child(buttons),
            )
            .when_some(selected, |v, i| {
                v.child(rule()).child(material::reveal(
                    SharedString::from(format!("medal-{}-{i}", track.title)),
                    medals[i].details(),
                ))
            })
    }
}

pub fn grid(collection: &Achievements) -> Div {
    let columns = viewport().columns(
        if cfg!(target_os = "macos") {
            318.
        } else {
            TRACK_MIN_WIDTH
        },
        layout::CHAPTER_COLUMNS,
    );
    let mut view = col().gap(px(look().space(space::MD)));
    for (index, group) in collection.tracks.chunks(columns).enumerate() {
        let line = row()
            .items_stretch()
            .gap(px(look().space(space::MD)))
            .children(group.iter().copied().map(MedalCard))
            .children((group.len()..columns).map(|_| div().flex_1().min_w_0()));
        view = view.child(material::settle_row(("medal-row", index), index, line));
    }
    view
}

#[cfg(test)]
mod tests {
    use super::next_pin;

    #[test]
    fn pinning_toggles_open_closed_and_between_medals() {
        assert_eq!(next_pin(None, 2), Some(2));
        assert_eq!(next_pin(Some(2), 2), None);
        assert_eq!(next_pin(Some(1), 2), Some(2));
    }

    #[cfg(feature = "visual-tests")]
    mod keyboard {
        use super::super::{CardState, Medal};
        use gpui::{
            AppContext, Context, Entity, KeyUpEvent, Keystroke, Render, TestAppContext, Window,
        };
        use hall_pass::achievements::Journey;

        struct Harness {
            medal: Medal,
            selection: Entity<CardState>,
        }

        impl Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
                self.medal.button(
                    2,
                    self.selection.clone(),
                    self.selection.read(cx).pinned == Some(2),
                )
            }
        }

        #[gpui::test]
        fn enter_and_space_toggle_the_focused_medal(cx: &mut TestAppContext) {
            let track = Journey::default().medals.tracks[0];
            let tiers = track.tiers();
            let medals = std::array::from_fn::<_, 5, _>(|index| Medal {
                track,
                tier: tiers[index],
                index,
                color: super::super::colors().medals[index],
            });
            let medal = medals[2];
            let (view, cx) = cx.add_window_view(move |_, cx| {
                let selection = cx.new(|_| CardState {
                    pinned: None,
                    medals: std::cell::Cell::new(medals),
                });
                Harness { medal, selection }
            });
            let selection = view.read_with(cx, |harness, _| harness.selection.clone());

            cx.update(|window, cx| {
                window.draw(cx).clear(cx);
                window.focus_next(cx);
                assert!(window.focused(cx).is_some());
            });

            for key in ["enter", "space"] {
                for expected in [Some(2), None] {
                    cx.simulate_keystrokes(key);
                    cx.simulate_event(KeyUpEvent {
                        keystroke: Keystroke::parse(key).unwrap(),
                    });
                    assert_eq!(
                        selection.read_with(cx, |state, _| state.pinned),
                        expected,
                        "a full {key} press should toggle the focused medal once"
                    );
                }
            }
        }
    }
}
