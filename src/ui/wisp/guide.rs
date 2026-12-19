//! The guide borrows the same surfaces and interactive controls as the workspace.
use super::*;

// The visible workspace already excludes the IME and safe areas. Keep the
// floating conversation above the dock as the keyboard changes height.
fn docked_chat(screen: V) -> (f32, f32, f32, f32) {
    let gutter = space::SM;
    let available = (screen.1 - layout::STUDY_BAR).max(0.);
    let width = (screen.0 - 2. * gutter).clamp(0., 520.);
    let height = (available - 2. * gutter).clamp(0., 508.);
    (
        (screen.0 - width) * 0.5,
        (available - height - gutter).max(0.),
        width,
        height,
    )
}

impl Stop {
    pub(super) fn copy(self) -> (&'static str, &'static str) {
        match self {
            Self::Lesson => (
                "Your next lesson",
                "Start here to open the next exercise. Hall Pass saves your work as you go.",
            ),
            Self::Sidebar => (
                "Your workspace",
                "Use this button to open or hide the sidebar and move between courses.",
            ),
            Self::Plan => (
                "Study plan",
                "Follow the suggested lessons in order. Your plan keeps track of what comes next.",
            ),
            Self::Guide => (
                "Your guide",
                "Ask about your next lesson, take a quick quiz or change my name and colors.",
            ),
            Self::Search => (
                "Find a lesson",
                if cfg!(target_os = "ios") {
                    "Tap Search and type a topic. Tap any result to open it."
                } else if cfg!(target_os = "macos") {
                    "Press ⌘K and type a topic. Pick a lesson with the arrow keys and press Return."
                } else {
                    "Press Ctrl+K and type a topic. Pick a lesson with the arrow keys and press Enter."
                },
            ),
            Self::Settings => (
                "Make it yours",
                "Set your theme and reading size. Choose your companion under Guide.",
            ),
        }
    }
}

impl Companion {
    fn control(label: &'static str, cmd: Command, primary: bool, cx: &Wcx) -> Stateful<Div> {
        let base = interactive(label, label);
        let control = if label == "Close guide" {
            base.flex()
                .items_center()
                .justify_center()
                .size(px(space::LG))
                .rounded(px(look().corner(radius::CONTROL)))
                .hover(|v| v.bg(rgb(colors().control_hover)))
                .child(icon("x", mark::SMALL, colors().soft))
        } else {
            let symbol = match label {
                "Search" => "search",
                "Shrink" => "chevron-down",
                "Next" => "arrow-right",
                "Back" => "arrow-left",
                "Finish" => "check",
                _ => "",
            };
            if matches!(label, "Search" | "Shrink") {
                styled_button(base, "", symbol, primary)
                    .size(px(space::LG))
                    .gap(px(0.))
                    .px(px(0.))
                    .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(label).build(w, cx))
            } else {
                styled_button(base, label, symbol, primary)
                    .h(px(layout::ACTION))
                    .px(px(space::SM))
            }
        };
        let control = control
            .on_click(cx.listener(move |s, _, w, cx| s.command(cmd, w, cx)))
            .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space")
                    && e.keystroke.modifiers == Modifiers::default()
                {
                    cx.stop_propagation();
                    w.prevent_default();
                    if !e.is_held {
                        s.command(cmd, w, cx)
                    }
                }
            }));
        #[cfg(feature = "visual-tests")]
        let control = control.relative().child(
            canvas(
                move |b, _, _| smoke::companion::remember(label, b.center()),
                |_, _, _, _| (),
            )
            .absolute()
            .inset_0(),
        );
        control
    }

    fn compact_control(
        label: &'static str,
        cmd: Command,
        primary: bool,
        cx: &Wcx,
    ) -> Stateful<Div> {
        Self::control(label, cmd, primary, cx)
            .h(px(space::LG))
            .px(px(space::XXS))
    }

    pub(super) fn card(&self, stops: &[(Stop, Bounds<Pixels>)], screen: V, at: V, cx: &Wcx) -> Div {
        let c = colors();
        let pad = look().space(space::MD);
        let width = self.panel_width(screen).min(screen.0 - 2. * space::SM);
        let x = if at.0 + width + GUIDE_GAP + space::SM <= screen.0 {
            at.0 + GUIDE_GAP
        } else {
            at.0 - width - GUIDE_GAP
        };
        let x = x.clamp(space::SM, (screen.0 - width - space::SM).max(space::SM));
        let y = (at.1 - 100.).clamp(
            68.,
            (screen.1
                - if self.hall.read(cx).p.large {
                    340.
                } else {
                    286.
                })
            .max(68.),
        );
        let mut header = row()
            .gap(px(space::XS))
            .child(icon("sparkles", mark::SMALL, c.accent));
        let mut buttons = row().gap(px(space::XS)).flex_wrap();
        let name = self.hall.read(cx).chat.name(look().crew.selected);

        let (heading, description) = if let Panel::Tour(stop) = self.panel {
            let i = stops.iter().position(|(k, _)| *k == stop).unwrap_or(0);
            header = header
                .child(cap(format!(
                    "{}   /   {} OF {}",
                    name.to_uppercase(),
                    i + 1,
                    stops.len()
                )))
                .children((0..stops.len()).map(|n| {
                    div()
                        .w(px(space::SM))
                        .h(px(layout::INDICATOR))
                        .rounded(px(look().corner(radius::CONTROL)))
                        .bg(rgb(if n <= i { c.accent } else { c.control_edge }))
                }));
            buttons = buttons
                .child(Self::control("Exit", Command::Close, false, cx))
                .child(div().flex_1())
                .when(i > 0, |v| {
                    v.child(Self::control(
                        "Back",
                        Command::Visit(stops[i - 1].0),
                        false,
                        cx,
                    ))
                })
                .child(if let Some((next, _)) = stops.get(i + 1) {
                    Self::control("Next", Command::Visit(*next), true, cx)
                } else {
                    Self::control("Finish", Command::Close, true, cx)
                });
            stop.copy()
        } else {
            let touch = cfg!(target_os = "ios");
            let docked = touch && compact_study(screen);
            let (x, top, width, height) = if docked {
                docked_chat(screen)
            } else {
                let height = (screen.1 - layout::STUDY_BAR - space::MD).clamp(0., 488.);
                let top = (at.1 - height * 0.68).clamp(
                    space::XS,
                    (screen.1 - height - space::XS - layout::STUDY_BAR).max(space::XS),
                );
                (x, top, width, height)
            };
            header = header
                .gap(px(space::TINY))
                .child(
                    txt(name.to_owned(), ty::ROW_TITLE, c.ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .min_w_0()
                        .flex_1()
                        .truncate(),
                )
                .when_some(stops.first(), |v, (stop, _)| {
                    v.child(
                        Self::compact_control(
                            if touch { "Tour" } else { "Take a tour" },
                            Command::Visit(*stop),
                            true,
                            cx,
                        )
                        .when(touch, |c| c.h(px(44.)).px(px(space::SM))),
                    )
                })
                .child(
                    Self::compact_control("Open Guide", Command::OpenGuide, false, cx)
                        .when(touch, |c| c.h(px(44.)).px(px(space::SM))),
                )
                .when(!touch, |v| {
                    v.child(Self::control("Search", Command::Find, false, cx))
                        .child(Self::control("Shrink", Command::Rest, false, cx))
                })
                .child(
                    Self::control("Close guide", Command::Close, false, cx)
                        .when(touch, |c| c.size(px(44.))),
                );
            let chat = if cfg!(target_os = "ios") {
                self.chat_view.clone().into_any_element()
            } else {
                self.chat_view
                    .clone()
                    .cached(StyleRefinement::default().size_full())
                    .into_any_element()
            };
            return material::surface(col(), Level::Floating)
                .absolute()
                .left(px(x))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .p(px(space::XS))
                .gap(px(space::XS))
                .occlude()
                .when(look().modern(), |v| v.font_family(ty::SANS))
                .rounded(px(look().corner(radius::CARD)))
                .when(!docked || height >= 190., |v| v.child(header.flex_none()))
                .child(div().flex_1().min_h_0().child(chat));
        };
        material::surface(col(), Level::Floating)
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .p(px(pad))
            .gap(px(look().space(space::XS)))
            .occlude()
            .when(look().modern(), |v| v.font_family(ty::SANS))
            .rounded(px(look().corner(radius::CARD)))
            .child(row().justify_between().child(header).child(Self::control(
                "Close guide",
                Command::Close,
                false,
                cx,
            )))
            .child(title(heading.to_owned(), ty::CARD_TITLE))
            .child(
                txt(
                    description,
                    if self.hall.read(cx).p.large {
                        ty::ANSWER
                    } else {
                        ty::BODY
                    },
                    c.soft,
                )
                .line_height(relative(look().leading as f32 / 100.))
                .id("wisp-status")
                .role(Role::Status),
            )
            .child(buttons.mt(px(space::XS)))
    }
}

#[cfg(test)]
mod tests {
    use super::{V, docked_chat, layout, space};

    #[test]
    fn chat_stays_inside_visible_workspace_during_keyboard_transitions() {
        for width in [320., 375., 402., 744., 852.] {
            for height in [168., 250., 381., 424., 690., 842.] {
                let (x, top, w, h) = docked_chat(V(width, height, 0.));
                assert!(x >= space::SM && x + w <= width - space::SM);
                assert!(top >= space::SM && h > 0.);
                assert!(top + h <= height - layout::STUDY_BAR - space::SM);
            }
        }
    }
}
