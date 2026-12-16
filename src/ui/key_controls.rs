use super::*;
pub(super) fn activation_press(key: &str, modifiers: Modifiers, held: bool) -> bool {
    matches!(key, "enter" | "space") && modifiers == Modifiers::default() && !held
}

pub(super) fn key_operable(cx: &Cx, control: Stateful<Div>, act: Act) -> Stateful<Div> {
    control.on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
        let activation = matches!(e.keystroke.key.as_str(), "enter" | "space")
            && e.keystroke.modifiers == Modifiers::default();
        if activation {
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
    let control = button(cx, label, symbol, act.clone(), primary);
    key_operable(cx, control, act)
}

pub(super) fn key_chip(cx: &Cx, label: &str, selected: bool, act: Act) -> Stateful<Div> {
    let control = chip(cx, label, selected, act.clone());
    key_operable(cx, control, act)
}

pub(super) fn key_tap(cx: &Cx, label: impl Into<SharedString>, act: Act) -> Stateful<Div> {
    let control = tap(cx, label, act.clone());
    key_operable(cx, control, act)
}
