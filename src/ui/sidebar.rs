//! Persistent desktop navigation and a temporary drawer on smaller windows.
use super::*;
use std::time::Instant;

use desk::OPEN;
const FADE: f32 = 0.235;
const SECTIONS: [(Page, &str); 8] = [
    (Page::Home, "Dashboard"),
    (Page::Plan, "Study plan"),
    (Page::Paths, "Paths"),
    (Page::Courses, "Courses"),
    (Page::Guide, "Guide"),
    (Page::Shop, "Marketplace"),
    (Page::Awards, "Achievements"),
    (Page::Certificates, "Certificates"),
];

pub fn docked() -> bool {
    viewport().width >= OPEN + navigation_tokens::SPLIT
}
pub fn width(extent: f32) -> f32 {
    (OPEN * extent).round()
}

fn navigation_focus(control: Stateful<Div>) -> Stateful<Div> {
    let c = colors();
    control.focus_visible(move |v| {
        let ring = |width, color| BoxShadow {
            color: rgb(color).into(),
            spread_radius: px(width),
            ..material::shade(0., 0., 0., 0)
        };
        v.shadow(vec![
            ring(layout::RULE, c.deep),
            ring(layout::INDICATOR, c.accent),
        ])
    })
}

struct Fade {
    start: Instant,
    from: f32,
    docked: bool,
}

pub struct Sidebar {
    pub drawer: bool,
    pub toggle: FocusHandle,
    fade: Option<Fade>,
    before: Option<FocusHandle>,
    links: [FocusHandle; SECTIONS.len()],
    close: FocusHandle,
}
impl Sidebar {
    pub fn new(cx: &Cx) -> Self {
        Self {
            drawer: false,
            toggle: cx.focus_handle(),
            fade: None,
            before: None,
            links: std::array::from_fn(|_| cx.focus_handle()),
            close: cx.focus_handle(),
        }
    }
    pub fn expanded(&self) -> bool {
        if docked() {
            !look().sidebar_collapsed
        } else {
            self.drawer
        }
    }
    fn sample(&self) -> f32 {
        let end = if self.expanded() { 1. } else { 0. };
        if let Some(f) = &self.fade
            && f.docked == docked()
        {
            let t = (f.start.elapsed().as_secs_f32() / FADE).min(1.);
            return f.from + (end - f.from) * t * t * (3. - 2. * t);
        }
        end
    }
    pub fn extent(&mut self, w: &mut Window, reduced: bool, cx: &mut Cx) -> f32 {
        if docked() && self.drawer {
            self.drawer = false;
            self.restore(w, cx);
        }
        if self.fade.as_ref().is_some_and(|f| {
            reduced || f.docked != docked() || f.start.elapsed().as_secs_f32() >= FADE
        }) {
            self.fade = None;
        }
        if self.fade.is_some() {
            w.request_animation_frame()
        }
        self.sample()
    }
    fn restore(&mut self, w: &mut Window, cx: &mut Cx) {
        if let Some(handle) = self.before.take() {
            w.focus(&handle, cx);
        }
    }
}

impl Hall {
    fn current_section(&self) -> Option<usize> {
        let page = match self.page {
            Page::Map(_) => &Page::Paths,
            Page::Syllabus(..) => &Page::Courses,
            Page::Study(_) if self.p.in_plan => &Page::Plan,
            Page::Study(_) if !self.queue.is_empty() => &Page::Guide,
            Page::Practice => &Page::Guide,
            Page::Study(_) => &Page::Courses,
            _ => &self.page,
        };
        SECTIONS.iter().position(|(p, _)| p == page)
    }
    pub fn toggle_sidebar(&mut self, w: &mut Window, cx: &mut Cx) {
        let from = self.sidebar.sample();
        if docked() {
            if self.sidebar.links.iter().any(|h| h.is_focused(w)) {
                w.focus(&self.sidebar.toggle, cx);
            }
            let a = self.settings.a;
            self.customize(
                appearance::Change::Apply(appearance::Appearance {
                    sidebar_collapsed: !a.sidebar_collapsed,
                    ..a
                }),
                w,
                cx,
            );
        } else {
            self.sidebar.drawer = !self.sidebar.drawer;
            if self.sidebar.drawer {
                self.sidebar.before = w.focused(cx);
                w.focus(&self.sidebar.links[self.current_section().unwrap_or(0)], cx);
            } else {
                self.sidebar.restore(w, cx);
            }
        }
        self.sidebar.fade = Some(Fade {
            start: Instant::now(),
            from,
            docked: docked(),
        });
        cx.notify();
    }

    pub fn sidebar_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Cx) {
        let count = SECTIONS.len();
        let link = self
            .sidebar
            .links
            .iter()
            .position(|link| link.is_focused(w));
        let close = self.sidebar.close.is_focused(w);
        let key = e.keystroke.key.as_str();
        match key {
            "escape" => {
                self.toggle_sidebar(w, cx);
                cx.stop_propagation();
                w.prevent_default();
                return;
            }
            "enter" | "space" => {
                cx.stop_propagation();
                w.prevent_default();
                if !activation_press(key, e.keystroke.modifiers, e.is_held) {
                    return;
                }
                if close {
                    self.toggle_sidebar(w, cx);
                } else if let Some(index) = link {
                    self.act(Act::Go(SECTIONS[index].0.clone()), w, cx);
                }
                return;
            }
            "up" | "down" | "tab" | "home" | "end" => {}
            _ => return,
        }
        let next = match key {
            "up" => link.map_or(count - 1, |index| (index + count - 1) % count),
            "down" => link.map_or(0, |index| (index + 1) % count),
            "home" => 0,
            "end" => count - 1,
            "tab" => {
                let current = if close {
                    0
                } else {
                    link.map(|index| index + 1).unwrap_or(0)
                };
                let stops = count + 1;
                if e.keystroke.modifiers.shift {
                    (current + stops - 1) % stops
                } else {
                    (current + 1) % stops
                }
            }
            _ => unreachable!(),
        };
        if key == "tab" && next == 0 {
            w.focus(&self.sidebar.close, cx);
        } else {
            let index = if key == "tab" { next - 1 } else { next };
            w.focus(&self.sidebar.links[index], cx);
        }
        cx.stop_propagation();
        w.prevent_default();
    }

    pub fn sidebar_panel(&self, cx: &Cx) -> impl IntoElement + use<> {
        let c = colors();
        let dock = docked();
        let current = self.current_section();
        let mut panel = desk::navigation(
            current,
            SECTIONS.into_iter().enumerate().map(|(i, (page, name))| {
                let stop = match page {
                    Page::Plan => Some(wisp::Stop::Plan),
                    Page::Guide => Some(wisp::Stop::Guide),
                    _ => None,
                };
                let button = tap(cx, name, Act::Go(page))
                    .when_some(stop, |b, stop| b.child(self.landmarks.mark(stop)))
                    .track_focus(&self.sidebar.links[i]);
                (name, navigation_focus(button))
            }),
        );
        if dock && viewport().height >= 780. {
            let key = if self.p.active.is_empty() {
                self.lib.next(&self.p)
            } else {
                Some(self.p.active.clone())
            };
            if let Some((module, _, _, _)) = key.as_deref().and_then(|id| self.lib.lookup(id)) {
                let path = module.path();
                let total = path.len();
                let count = self.p.count(module, &path);
                let name = module.title.clone();
                let label = format!("Open {name} path · {count} of {total} lessons complete");
                panel = panel.child(div().flex_1()).child(
                    tap(cx, label, Act::Go(Page::Map(module.id.clone())))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .w(px(OPEN - 21.))
                        .rounded(px(look().corner(radius::CONTROL)))
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(c.edge))
                        .bg(material::fill(Level::Well))
                        .hover(|h| h.border_color(rgb(c.selected_edge)))
                        .tooltip(move |w, cx| {
                            gpui_component::tooltip::Tooltip::new(format!("Open {name}"))
                                .build(w, cx)
                        })
                        .child(
                            div()
                                .flex_none()
                                .h(px(48.))
                                .overflow_hidden()
                                .child(div().mt(px(-12.)).child(sidebar_art::scene())),
                        )
                        .child(
                            col()
                                .gap(px(space::XXS))
                                .px(px(space::SM))
                                .py(px(space::XS))
                                .child(
                                    row()
                                        .gap(px(space::XS))
                                        .child(
                                            txt(module.title.clone(), ty::CONTROL, c.ink)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .flex_1()
                                                .min_w_0()
                                                .truncate(),
                                        )
                                        .child(icon("arrow-up-right", mark::SMALL, c.ink)),
                                )
                                .child(
                                    row()
                                        .items_center()
                                        .gap(px(space::XS))
                                        .child(
                                            txt(format!("{count} / {total}"), ty::META, c.soft)
                                                .flex_none()
                                                .whitespace_nowrap(),
                                        )
                                        .child(
                                            div().flex_1().min_w_0().child(bar(count, total, true)),
                                        ),
                                ),
                        ),
                );
            }
        }
        panel
    }

    pub fn sidebar_drawer(&self, extent: f32, cx: &Cx) -> Div {
        let c = colors();
        let close = navigation_focus(
            tap(cx, "Close navigation", Act::ToggleSidebar).track_focus(&self.sidebar.close),
        )
        .flex()
        .items_center()
        .justify_center()
        .size(px(layout::ACTION))
        .rounded(px(look().corner(radius::CONTROL)))
        .when(pills(), |v| v.rounded_full())
        .border_1()
        .border_color(rgb(c.control_edge))
        .bg(grad(c.control_top, c.control_bottom))
        .shadow(material::contact())
        .hover(move |h| {
            h.bg(grad(c.control_hover, c.control_top))
                .border_color(rgb(c.selected_edge))
        })
        .tooltip(move |w, cx| {
            gpui_component::tooltip::Tooltip::new("Close navigation").build(w, cx)
        })
        .child(icon("x", mark::MEDIUM, c.ink));
        div()
            .absolute()
            .inset_0()
            .occlude()
            .opacity(extent)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(rgba(DARK_SCRIM))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| {
                            if s.sidebar.drawer {
                                s.toggle_sidebar(w, cx)
                            }
                            cx.stop_propagation();
                        }),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .h_full()
                    .left(px(-24. * (1. - extent)))
                    .occlude()
                    .shadow_lg()
                    .child(self.sidebar_panel(cx)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(OPEN + space::SM - 24. * (1. - extent)))
                    .top(px(10.))
                    .child(close),
            )
    }
}
