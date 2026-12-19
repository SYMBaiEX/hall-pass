//! UIKit accessibility for GPUI's Metal view. GPUI 0.3 sends complete AccessKit
//! trees in physical pixels. Only publicly labelled, visible nodes are exposed.
use gpui::accesskit::{Action, Node, NodeId, Rect, Role, Toggled, TreeUpdate};
use std::collections::HashMap;

// Kept in sync with the flags in ios_access.m.
const BUTTON: u32 = 1;
const LINK: u32 = 2;
const HEADER: u32 = 4;
const SELECTED: u32 = 8;
const DISABLED: u32 = 16;
const INPUT: u32 = 32;
const ADJUSTABLE: u32 = 64;

#[derive(Debug, PartialEq)]
struct Item {
    id: NodeId,
    label: String,
    value: String,
    bounds: Rect,
    flags: u32,
    scroll: Option<NodeId>,
}

fn items(tree: &TreeUpdate) -> Vec<Item> {
    let Some(root) = tree.tree.as_ref().map(|tree| tree.root) else {
        return vec![];
    };
    let nodes: HashMap<_, _> = tree.nodes.iter().map(|(id, n)| (*id, n)).collect();
    // A modal drawn after the workspace owns navigation while it is open.
    let root = tree
        .nodes
        .iter()
        .rev()
        .find(|(_, n)| !n.is_hidden() && matches!(n.role(), Role::Dialog | Role::AlertDialog))
        .map_or(root, |(id, _)| *id);
    let mut result = Vec::new();
    let mut stack = vec![(root, None::<Rect>, None::<NodeId>, false)];
    while let Some((id, clip, mut scroll, inside_control)) = stack.pop() {
        let Some(&node) = nodes.get(&id) else {
            continue;
        };
        if node.is_hidden() {
            continue;
        }
        let role = node.role();
        let bounds = node
            .bounds()
            .map(|b| clip.map_or(b, |clip| b.intersect(clip)));
        if bounds.is_some_and(|b| b.is_empty()) {
            continue;
        }
        let clip = if node.clips_children()
            || matches!(role, Role::ScrollView | Role::Main | Role::Dialog)
        {
            bounds.or(clip)
        } else {
            clip
        };
        if node.supports_action(Action::ScrollDown) || node.supports_action(Action::ScrollUp) {
            scroll = Some(id);
        }
        let mut suppress_children = inside_control || role == Role::PasswordInput;
        if let Some(bounds) = bounds
            && let Some(item) = describe(node, id, bounds, scroll)
            && (!inside_control || item.flags & (BUTTON | LINK | INPUT | ADJUSTABLE) != 0)
        {
            // Do not read every word inside an already labelled control twice.
            suppress_children |=
                item.flags & (BUTTON | LINK | INPUT | ADJUSTABLE) != 0 || role == Role::Status;
            result.push(item);
        }
        stack.extend(
            node.children()
                .iter()
                .rev()
                .map(|id| (*id, clip, scroll, suppress_children)),
        );
    }
    result
}

fn describe(node: &Node, id: NodeId, bounds: Rect, scroll: Option<NodeId>) -> Option<Item> {
    let mut flags = match node.role() {
        Role::Link => LINK,
        Role::Heading => HEADER,
        Role::Button
        | Role::DefaultButton
        | Role::RadioButton
        | Role::Tab
        | Role::CheckBox
        | Role::Switch
        | Role::MenuItem => BUTTON,
        Role::TextInput
        | Role::SearchInput
        | Role::MultilineTextInput
        | Role::PasswordInput
        | Role::EmailInput
        | Role::NumberInput
        | Role::PhoneNumberInput
        | Role::UrlInput => INPUT,
        Role::Slider
            if node.supports_action(Action::Increment)
                && node.supports_action(Action::Decrement) =>
        {
            ADJUSTABLE
        }
        Role::Label | Role::Status | Role::Alert | Role::Paragraph => 0,
        _ if node.supports_action(Action::Click) => BUTTON,
        _ => return None,
    };
    // GPUI routes Click through the original node's center. An exposed edge
    // must not activate the header or footer covering that center.
    if flags & (BUTTON | LINK) != 0
        && let Some(original) = node.bounds()
    {
        let center = gpui::accesskit::Point::new(
            (original.x0 + original.x1) / 2.,
            (original.y0 + original.y1) / 2.,
        );
        if !bounds.contains(center) {
            return None;
        }
    }
    let value = if node.role() == Role::PasswordInput {
        ""
    } else {
        node.value().unwrap_or("")
    };
    let label = node
        .label()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| node.placeholder())
        .unwrap_or(value)
        .trim();
    if label.is_empty() {
        return None;
    }
    if node.is_disabled() {
        flags |= DISABLED;
    }
    if node.is_selected() == Some(true) || node.toggled() == Some(Toggled::True) {
        flags |= SELECTED;
    }
    let value = match (value, node.is_expanded()) {
        ("", Some(true)) => "Expanded",
        ("", Some(false)) => "Collapsed",
        (v, _) if v.trim() == label => "",
        (v, _) => v,
    };
    Some(Item {
        id,
        bounds,
        flags,
        scroll,
        label: label.into(),
        value: value.into(),
    })
}

#[cfg(target_os = "ios")]
pub(in crate::ui) fn install() {
    gpui_platform_ios::ios::set_accessibility_factory(native::create);
}

#[cfg(target_os = "ios")]
mod native {
    use super::*;
    use gpui::{
        A11yCallbacks,
        accesskit::{ActionRequest, TreeId},
    };
    use gpui_platform_ios::ios::AccessibilityAdapter;
    use std::{
        cell::{Cell, RefCell},
        ffi::c_void,
    };

    unsafe extern "C" {
        fn hp_ax_open(
            view: *mut c_void,
            ctx: *const c_void,
            action: extern "C" fn(*const c_void, u64, u32),
        ) -> bool;
        fn hp_ax_begin(view: *mut c_void);
        fn hp_ax_item(
            view: *mut c_void,
            id: u64,
            scroll: u64,
            flags: u32,
            label: *const u8,
            label_len: usize,
            value: *const u8,
            value_len: usize,
            x: f64,
            y: f64,
            width: f64,
            height: f64,
        );
        fn hp_ax_finish(view: *mut c_void);
        fn hp_ax_close(view: *mut c_void);
    }

    struct Bridge {
        view: *mut c_void,
        callbacks: A11yCallbacks,
        active: Cell<bool>,
        last: RefCell<(f32, Vec<Item>)>,
    }

    extern "C" fn action(ctx: *const c_void, id: u64, kind: u32) {
        let action = match kind {
            1 => Action::Click,
            2 => Action::Focus,
            3 => Action::Increment,
            4 => Action::Decrement,
            5 => Action::ScrollUp,
            6 => Action::ScrollDown,
            _ => return,
        };
        // Only called synchronously on the UIKit thread while Bridge is alive.
        let callbacks = unsafe { &*ctx.cast::<A11yCallbacks>() };
        (callbacks.action)(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: NodeId(id),
            data: None,
        });
    }

    pub(super) fn create(
        view: *mut c_void,
        callbacks: A11yCallbacks,
    ) -> Box<dyn AccessibilityAdapter> {
        let bridge = Box::new(Bridge {
            view,
            callbacks,
            active: Cell::new(false),
            last: RefCell::default(),
        });
        // The box keeps the callback address stable until hp_ax_close.
        if unsafe { hp_ax_open(view, std::ptr::from_ref(&bridge.callbacks).cast(), action) } {
            bridge.activate();
        }
        bridge
    }

    impl AccessibilityAdapter for Bridge {
        fn activate(&self) {
            if !self.active.replace(true) {
                (self.callbacks.activation)();
            }
        }

        fn update(&self, tree: TreeUpdate, scale: f32) {
            let next = (scale, items(&tree));
            if *self.last.borrow() == next {
                return;
            }
            let scale = f64::from(scale);
            // The platform owns the view. UIKit copies each UTF-8 slice in this call.
            unsafe {
                hp_ax_begin(self.view);
                for item in &next.1 {
                    let b = item.bounds;
                    hp_ax_item(
                        self.view,
                        item.id.0,
                        item.scroll.map_or(0, |id| id.0),
                        item.flags,
                        item.label.as_ptr(),
                        item.label.len(),
                        item.value.as_ptr(),
                        item.value.len(),
                        b.x0 / scale,
                        b.y0 / scale,
                        b.width() / scale,
                        b.height() / scale,
                    );
                }
                hp_ax_finish(self.view);
            }
            self.last.replace(next);
        }
    }

    impl Drop for Bridge {
        fn drop(&mut self) {
            // Invalidate any retained UIKit elements before dropping their context.
            unsafe {
                hp_ax_close(self.view);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::accesskit::{Tree, TreeId};

    fn tree(nodes: Vec<(u64, Node)>) -> TreeUpdate {
        TreeUpdate {
            tree: Some(Tree::new(NodeId(1))),
            tree_id: TreeId::ROOT,
            nodes: nodes.into_iter().map(|(id, n)| (NodeId(id), n)).collect(),
            focus: NodeId(1),
        }
    }

    fn control(label: &str) -> Node {
        let mut node = Node::new(Role::Button);
        node.set_label(label);
        node.add_action(Action::Click);
        node.set_bounds(Rect::new(8., 8., 212., 96.));
        node
    }

    #[test]
    fn scroll_region_clips_text_and_exposes_one_item_per_control() {
        let mut content = Node::new(Role::ScrollView);
        content.set_bounds(Rect::new(0., 0., 220., 92.));
        content.add_action(Action::ScrollDown);
        content.set_children([NodeId(2), NodeId(4)]);
        let mut start = control("Start lesson");
        start.set_selected(true);
        start.push_child(NodeId(3));
        let mut title = Node::new(Role::Label);
        title.set_value("Start");
        title.set_bounds(Rect::new(15., 20., 70., 54.));
        let mut below = control("Next lesson");
        below.set_bounds(Rect::new(8., 120., 212., 208.));
        let visible = items(&tree(vec![
            (3, title),
            (2, start),
            (4, below),
            (1, content),
        ]));
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].label, "Start lesson");
        assert_eq!(visible[0].flags, BUTTON | SELECTED);
        assert_eq!(visible[0].scroll, Some(NodeId(1)));
        assert_eq!(visible[0].bounds.y1, 92.);
    }

    #[test]
    fn scrollable_dialog_keeps_scroll_actions_inside_the_modal() {
        let mut window = Node::new(Role::Window);
        window.add_action(Action::ScrollDown);
        window.set_children([NodeId(2), NodeId(3)]);
        let mut modal = Node::new(Role::Dialog);
        modal.set_bounds(Rect::new(0., 0., 220., 80.));
        modal.add_action(Action::ScrollDown);
        modal.add_action(Action::ScrollUp);
        modal.set_children([NodeId(4), NodeId(5)]);
        let mut below = control("Keep separate");
        below.set_bounds(Rect::new(8., 100., 212., 140.));
        let visible = items(&tree(vec![
            (2, control("Behind")),
            (4, control("Merge device progress")),
            (5, below),
            (3, modal),
            (1, window),
        ]));
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].scroll, Some(NodeId(3)));
        assert_eq!(visible[0].bounds.y1, 80.);
    }

    #[test]
    fn dialog_suppresses_background_and_hidden_actions() {
        let mut window = Node::new(Role::Window);
        window.set_children([NodeId(2), NodeId(3)]);
        let mut modal = Node::new(Role::Dialog);
        modal.set_children([NodeId(4), NodeId(5)]);
        let mut hidden = control("Hidden");
        hidden.set_hidden();
        let visible = items(&tree(vec![
            (2, control("Behind")),
            (4, hidden),
            (5, control("Close")),
            (3, modal),
            (1, window),
        ]));
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].label, "Close");
    }

    #[test]
    fn disabled_controls_keep_their_state_and_covered_buttons_are_not_actionable() {
        let mut button = control("Check answer");
        button.set_disabled();
        let id = NodeId(1);
        let full = button.bounds().unwrap();
        assert_eq!(
            describe(&button, id, full, None).unwrap().flags,
            BUTTON | DISABLED
        );
        let sliver = Rect::new(8., 8., 212., 15.);
        assert!(describe(&button, id, sliver, None).is_none());
    }

    #[test]
    fn password_fields_never_expose_entered_text() {
        let mut input = Node::new(Role::PasswordInput);
        input.set_placeholder("Password");
        input.set_value("private");
        input.set_bounds(Rect::new(10., 10., 300., 70.));
        let visible = items(&tree(vec![(1, input)]));
        assert_eq!(visible[0].label, "Password");
        assert!(visible[0].value.is_empty());
    }
}
