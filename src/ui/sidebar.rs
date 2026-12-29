//! Persistent desktop navigation and a temporary drawer on smaller windows.
use super::*;
use std::time::Instant;

use desk::{OPEN, SECTIONS};
const FADE: f32 = 0.235;
pub fn docked() -> bool {
    desk::docked()
}
pub fn width(extent: f32) -> f32 {
    let rail = if cfg!(target_os = "ios") {
        0.
    } else {
        desk::RAIL
    };
    (rail + (OPEN - rail) * extent).round()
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
    #[cfg(target_os = "macos")]
    velocity: f32,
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
    #[cfg(target_os = "macos")]
    pub(super) fn settled(&self) -> bool {
        self.fade.is_none() && !self.drawer
    }
    pub fn expanded(&self) -> bool {
        if docked() {
            !look().sidebar_collapsed
        } else {
            self.drawer
        }
    }
    fn sample(&self) -> (f32, f32) {
        let end = if self.expanded() { 1. } else { 0. };
        if let Some(f) = &self.fade
            && f.docked == docked()
        {
            let seconds = f.start.elapsed().as_secs_f32();
            #[cfg(target_os = "macos")]
            return mac::motion::panel(f.from, f.velocity, end, seconds);
            #[cfg(not(target_os = "macos"))]
            {
                let t = (seconds / FADE).min(1.);
                return (f.from + (end - f.from) * t * t * (3. - 2. * t), 0.);
            }
        }
        (end, 0.)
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
        self.sample().0
    }
    fn restore(&mut self, w: &mut Window, cx: &mut Cx) {
        if let Some(handle) = self.before.take() {
            w.focus(&handle, cx);
        }
    }
}

impl Hall {
    fn sidebar_items(&self, cx: &Cx) -> Vec<(&'static str, Stateful<Div>)> {
        SECTIONS
            .into_iter()
            .enumerate()
            .map(|(i, (page, name))| {
                let name = desk::section_label(name);
                let stop = match page {
                    Page::Plan => Some(wisp::Stop::Plan),
                    Page::Guide => Some(wisp::Stop::Guide),
                    _ => None,
                };
                let button = tap(cx, name, Act::Go(page))
                    .when_some(stop, |b, stop| b.child(self.landmarks.mark(stop)))
                    .track_focus(&self.sidebar.links[i]);
                #[cfg(feature = "visual-tests")]
                let button = if matches!(SECTIONS[i].0, Page::Practice) {
                    smoke::companion::probe(button, "sidebar-practice")
                } else {
                    button
                };
                (name, navigation_focus(button))
            })
            .collect()
    }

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
        let (from, _velocity) = self.sidebar.sample();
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
            #[cfg(target_os = "macos")]
            velocity: _velocity,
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

    // Keep focus order and destination labels identical in all three sizes.
    fn desktop_list(
        &self,
        cx: &Cx,
        short: bool,
        height: f32,
        rail: bool,
        drawer: bool,
        extent: f32,
    ) -> Div {
        use material::Level;
        let c = colors();
        let current = self.current_section();
        let items = self.sidebar_items(cx);
        let mut list = col().w_full().gap(px(3.));
        for (i, (name, button)) in items.into_iter().enumerate() {
            if i % 3 == 0 {
                if short || (rail && !cfg!(target_os = "macos")) {
                    if i > 0 {
                        list = list.child(div().h(px(3.)).flex_none());
                    }
                } else {
                    // Collapse the space above the icons along with the panel.
                    let open = if drawer && i == 0 { 39. } else { 30. };
                    let closed = if i == 0 { 0. } else { 3. };
                    list = list.child(
                        row()
                            .overflow_hidden()
                            .opacity(extent)
                            .h(px(closed + (open - closed) * extent))
                            .flex_none()
                            .px(px(space::XS))
                            .child(
                                txt(["Study", "Library", "Progress"][i / 3], ty::META, c.soft)
                                    .font_weight(FontWeight::SEMIBOLD),
                            ),
                    );
                }
            }
            let active = current == Some(i);
            let color = if active { c.ink } else { c.soft };
            // The engraving set has its own stable order shared with Cloud.
            let art = [0, 1, 4, 2, 3, 5, 6, 7, 8][i];
            let total = match SECTIONS[i].0 {
                Page::Paths => Some(self.lib.modules.len()),
                Page::Courses => Some(self.lib.modules.iter().map(|m| m.courses.len()).sum()),
                _ => None,
            };
            let glyph = if art == 4 {
                div().child(img(self.guide_image(look().crew)).size(px(26.)))
            } else if art == 8 {
                div().child(icon("list-checks", 20, color))
            } else {
                sidebar_art::icon(art, active, 21.)
            };
            let button = button
                .aria_selected(active)
                .flex()
                .flex_none()
                .items_center()
                .h(px(height))
                .rounded(px(look().corner(10.)))
                .when(rail, |v| {
                    v.justify_center().tooltip(move |w, cx| {
                        gpui_component::tooltip::Tooltip::new(name).build(w, cx)
                    })
                })
                .when(drawer && short && i == 0, |v| {
                    v.mr(px(layout::ACTION + space::XS))
                })
                .when(active, |v| {
                    material::surface(v, Level::Selected).shadow(material::contact())
                })
                .when(!active, |v| {
                    v.border_1()
                        .border_color(rgba(0))
                        // The focus ring also paints behind the button.
                        .focus(|v| v.bg(rgb(c.nav)))
                        .hover(|v| v.bg(rgb(c.hover)).border_color(rgb(c.edge)))
                })
                .child(row().flex_none().w(px(38.)).justify_center().child(glyph))
                .when(!rail, |v| {
                    v.child(
                        txt(name, ty::CONTROL, color)
                            .whitespace_nowrap()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            }),
                    )
                    .when_some(total, |v, count| {
                        v.child(div().flex_1()).child(
                            material::surface(row(), Level::Well)
                                .rounded(px(look().corner(6.)))
                                .min_w(px(24.))
                                .justify_center()
                                .px(px(space::XXS))
                                .mr(px(space::XS))
                                .child(material::number(count.to_string(), ty::LABEL, color)),
                        )
                    })
                    .when(active && total.is_none(), |v| {
                        v.child(div().flex_1())
                            .child(icon("chevron-right", mark::SMALL, color))
                            .pr(px(space::XS))
                    })
                });
            list = list.child(button);
        }
        list
    }

    fn navigation(&self, cx: &Cx, close: Option<Stateful<Div>>, extent: f32) -> Stateful<Div> {
        if cfg!(target_os = "ios") {
            return match close {
                None => desk::navigation(self.current_section(), self.sidebar_items(cx)),
                Some(close) => {
                    desk::drawer_navigation(self.current_section(), self.sidebar_items(cx), close)
                }
            };
        }
        let (short, height) = desk::navigation_rows();
        let rail = close.is_none() && extent <= 0.;
        let spacing = if cfg!(target_os = "macos") && close.is_none() {
            extent
        } else {
            1.
        };
        let links = self.desktop_list(cx, short, height, rail, close.is_some(), spacing);
        let frame = desk::navigation_frame(short).when(rail, |v| v.w(px(desk::RAIL)));
        if let Some(close) = close {
            frame
                .relative()
                .child(shared::scroll_pane(
                    links.flex_1().min_h_0(),
                    "drawer-navigation",
                ))
                .child(div().absolute().top(px(10.)).right(px(10.)).child(close))
        } else {
            frame.child(links)
        }
    }

    pub fn sidebar_panel(&self, extent: f32, cx: &Cx) -> impl IntoElement + use<> {
        let dock = docked();
        let mut panel = self.navigation(cx, None, extent);
        if dock && extent > 0. && viewport().height >= 780. {
            let key = if self.lib.lookup(&self.p.active).is_none() {
                self.lib.next(&self.p)
            } else {
                Some(self.p.active.clone())
            };
            if let Some((module, _, _, _)) = key.as_deref().and_then(|id| self.lib.lookup(id)) {
                let (total, count) = module.ordered().fold((0, 0), |(total, count), l| {
                    let completed = count < self.p.completed.len() && self.p.done(module, l);
                    (total + 1, count + usize::from(completed))
                });

                panel = panel.child(div().flex_1()).child(desk::current_path(
                    cx,
                    &module.title,
                    count,
                    total,
                    Act::Go(Page::Map(module.id.clone())),
                ));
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
        .when(!cfg!(target_os = "macos") && pills(), |v| v.rounded_full())
        .border_1()
        .border_color(rgb(c.control_edge))
        .when(cfg!(target_os = "macos"), |v| v.bg(rgb(c.control_top)))
        .when(!cfg!(target_os = "macos"), |v| {
            v.bg(grad(c.control_top, c.control_bottom))
                .shadow(material::contact())
        })
        .hover(move |h| {
            let h = h.border_color(rgb(c.selected_edge));
            if cfg!(target_os = "macos") {
                h.bg(rgb(c.hover))
            } else {
                h.bg(grad(c.control_hover, c.control_top))
            }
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
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(px(-24. * (1. - extent)))
                    .occlude()
                    .shadow_lg()
                    .child(self.navigation(cx, Some(close), extent)),
            )
    }
}
