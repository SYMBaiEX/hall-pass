use super::*;

fn activation_key(key: &str, modifiers: &Modifiers) -> bool {
    matches!(key, "enter" | "space") && *modifiers == Modifiers::default()
}

pub(super) fn activation_press(key: &str, modifiers: Modifiers, held: bool) -> bool {
    activation_key(key, &modifiers) && !held
}

// Use this only for controls without an on_click handler. GPUI's click
// handler already activates a focused control on Enter/Space key release.
pub(super) fn key_operable(cx: &Cx, control: Stateful<Div>, act: Act) -> Stateful<Div> {
    control.on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
        if activation_key(e.keystroke.key.as_str(), &e.keystroke.modifiers) {
            cx.stop_propagation();
            w.prevent_default();
            if activation_press(e.keystroke.key.as_str(), e.keystroke.modifiers, e.is_held) {
                s.act(act.clone(), w, cx)
            }
        }
    }))
}

pub(super) fn key_button(
    cx: &Cx,
    label: &str,
    symbol: &str,
    act: Act,
    primary: bool,
) -> Stateful<Div> {
    button(cx, label, symbol, act, primary)
}

pub(super) fn key_chip(cx: &Cx, label: &str, selected: bool, act: Act) -> Stateful<Div> {
    chip(cx, label, selected, act)
}

pub(super) fn key_tap(cx: &Cx, label: impl Into<SharedString>, act: Act) -> Stateful<Div> {
    tap(cx, label, act)
}
