//! Persistent desktop navigation and a temporary drawer on smaller windows.
use super::*;
use std::time::Instant;

const OPEN: f32 = 208.;
const FADE: f32 = 0.235;
const SECTIONS: [(Page, &str); 8] = [
    (Page::Home, "Dashboard"),
    (Page::Plan, "Study plan"),
    (Page::Paths, "Paths"),
    (Page::Courses, "Courses"),
    (Page::Practice, "Practice"),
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
}
impl Sidebar {
    pub fn new(cx: &Cx) -> Self {
        Self {
            drawer: false,
            toggle: cx.focus_handle(),
            fade: None,
            before: None,
            links: std::array::from_fn(|_| cx.focus_handle()),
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
            Page::Study(_) if !self.queue.is_empty() => &Page::Practice,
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
        let links = &self.sidebar.links;
        let index = links
            .iter()
            .position(|link| link.is_focused(w))
            .unwrap_or(0);
        let key = e.keystroke.key.as_str();
        let next = match key {
            "escape" => {
                self.toggle_sidebar(w, cx);
                cx.stop_propagation();
                return;
            }
            "enter" | "space" => {
                self.act(Act::Go(SECTIONS[index].0.clone()), w, cx);
                cx.stop_propagation();
                return;
            }
            "up" | "tab" if key == "up" || e.keystroke.modifiers.shift => {
                (index + links.len() - 1) % links.len()
            }
            "down" | "tab" => (index + 1) % links.len(),
            "home" => 0,
            "end" => links.len() - 1,
            _ => return,
        };
        w.focus(&links[next], cx);
        cx.stop_propagation();
    }

    pub fn sidebar_panel(&self, cx: &Cx) -> impl IntoElement + use<> {
        let c = colors();
        let dock = docked();
        let short = viewport().height < 565.;
        let current = self.current_section();
        let mut panel = col()
            .id("page-navigation")
            .tab_group()
            .role(Role::Navigation)
            .aria_label("Hall Pass")
            .flex_none()
            .h_full()
            .w(px(OPEN))
            .overflow_hidden()
            .bg(material::fill(Level::Frame))
            .border_r_1()
            .border_color(rgb(c.edge))
            .p(px(10.))
            .gap(px(if short { 3. } else { 5. }));
        for (i, (page, name)) in SECTIONS.into_iter().enumerate() {
            if i == 0 || i == 5 {
                panel = panel
                    .when(!short, |v| {
                        v.child(
                            row()
                                .flex_none()
                                .h(px(34.))
                                .pl(px(12.))
                                .when(i == 5, |r| r.mt(px(space::SM)))
                                .child(
                                    cap(if i == 0 { "LEARN" } else { "LIBRARY" })
                                        .whitespace_nowrap(),
                                )
                                .gap(px(space::SM))
                                .child(div().flex_1().mr(px(space::SM)).h(px(1.)).bg(rgb(c.edge))),
                        )
                    })
                    .when(short && i == 5, |v| v.child(rule().my(px(3.))));
            }
            let active = current == Some(i);
            let color = if active { c.ink } else { c.soft };
            let button = tap(cx, name, Act::Go(page))
                .track_focus(&self.sidebar.links[i])
                .aria_selected(active)
                .flex()
                .flex_none()
                .items_center()
                .h(px(if short { 35. } else { 41. }))
                .rounded(px(look().corner(radius::CONTROL)))
                .relative()
                .when(active, |v| {
                    material::surface(v, Level::Selected)
                        .bg(material::light(
                            mix(c.nav, c.accent, 17),
                            mix(c.nav, c.accent, 5),
                            110.,
                        ))
                        .child(
                            div()
                                .absolute()
                                .left(px(-1.))
                                .w(px(3.))
                                .h(px(16.))
                                .rounded_full()
                                .bg(rgb(c.accent)),
                        )
                })
                .when(!active, |v| {
                    v.border_1()
                        .border_color(rgba(0))
                        .hover(|h| h.bg(rgb(c.hover)).text_color(rgb(c.ink)))
                })
                .text_color(rgb(color))
                .child(
                    row()
                        .w(px(39.))
                        .flex_none()
                        .justify_center()
                        .child(sidebar_art::icon(i, active, if short { 22. } else { 25. })),
                )
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .pl(px(3.))
                        .text_size(px(ty::BODY as f32))
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .child(name),
                );
            panel = panel.child(button);
        }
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
                        .child(sidebar_art::scene())
                        .child(
                            col()
                                .gap(px(3.))
                                .px(px(space::SM))
                                .pb(px(space::SM))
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
                                        .child(icon("arrow-up-right", mark::SMALL, c.soft)),
                                )
                                .child(txt(format!("{count} of {total} lessons"), ty::META, c.soft))
                                .child(div().mt(px(4.)).child(bar(count, total, true))),
                        ),
                );
            }
        }
        panel
    }

    pub fn sidebar_drawer(&self, extent: f32, cx: &Cx) -> Div {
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
    }
}
