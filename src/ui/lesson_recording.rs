//! The recording launcher is shared; each host supplies its playback actions.
use super::*;

pub(super) fn controls(
    cx: &Cx,
    video: bool,
    play: Act,
    save: Option<Act>,
    note: &'static str,
) -> Div {
    col()
        .gap(px(space::XS))
        .bg(rgb(colors().panel))
        .border_1()
        .border_color(rgb(colors().edge))
        .rounded(px(look().corner(radius::CONTROL)))
        .p(px(space::SM))
        .child(
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .child(key_button(
                    cx,
                    if video { "Play video" } else { "Play audio" },
                    "play",
                    play,
                    true,
                ))
                .when_some(save, |v, action| {
                    v.child(key_button(cx, "Save a copy…", "download", action, false))
                }),
        )
        .child(txt(note, ty::META, colors().soft))
}
