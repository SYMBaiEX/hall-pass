//! A short list of destinations, scoped to the local library.
use super::*;

pub struct Finder {
    pub open: bool,
    pub(super) input: Entity<InputState>,
    previous: Option<FocusHandle>,
    selected: usize,
    scroll: ScrollHandle,
}
impl Finder {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let input =
            cx.new(|cx| InputState::new(w, cx).placeholder("Find a lesson, course, path or page"));
        cx.subscribe(&input, |s, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                s.finder.selected = 0;
                s.finder.scroll.set_offset(Point::default());
                cx.notify();
            }
        })
        .detach();
        Self {
            input,
            open: false,
            previous: None,
            selected: 0,
            scroll: ScrollHandle::new(),
        }
    }
}

struct Entry {
    label: String,
    detail: String,
    symbol: &'static str,
    action: Act,
}
impl Entry {
    fn new(label: &str, detail: &str, symbol: &'static str, page: Page) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
            symbol,
            action: Act::Pick(page),
        }
    }
}
impl Hall {
    pub fn toggle_finder(&mut self, w: &mut Window, cx: &mut Cx) {
        let f = &mut self.finder;
        f.open = !f.open;
        if f.open {
            f.previous = w.focused(cx);
            f.input.update(cx, |s, cx| {
                s.set_value("", w, cx);
                s.focus(w, cx)
            });
            f.selected = 0;
            f.scroll.set_offset(Point::default());
        } else {
            w.focus(&f.previous.take().unwrap_or_else(|| self.focus.clone()), cx);
        }
    }
    fn destinations(&self, cx: &Cx) -> Vec<Entry> {
        let q = self.finder.input.read(cx).value().trim().to_lowercase();
        let mut entries = Vec::new();
        for (label, symbol, page) in [
            ("Dashboard", "house", Page::Home),
            ("Learning paths", "route", Page::Paths),
            ("Courses", "book-open", Page::Courses),
            ("Study plan", "list-tree", Page::Plan),
            ("Guide", "sparkles", Page::Guide),
            ("Practice", "list-checks", Page::Practice),
            ("Marketplace", "package-open", Page::Shop),
            ("Achievements", "award", Page::Awards),
            ("Certificates", "award", Page::Certificates),
            ("Profile", "user", Page::Profile),
        ] {
            if label.to_lowercase().contains(&q) {
                entries.push(Entry::new(label, "Page", symbol, page));
            }
        }
        if q.is_empty() {
            return entries;
        }
        for m in &self.lib.modules {
            if m.title.to_lowercase().contains(&q) || m.category.to_lowercase() == q {
                entries.push(Entry::new(
                    &m.title,
                    "Path",
                    "route",
                    Page::Map(m.id.clone()),
                ));
            }
        }
        let matches = self
            .index
            .search(&self.lib, &self.p, &q, "", Default::default());
        for r in matches {
            if let Some(l) = r.hit {
                if self
                    .lib
                    .prerequisite(&self.p, &r.path.uid(l), false)
                    .is_some()
                {
                    entries.push(Entry::new(
                        &l.title,
                        &format!("Locked · View {}", r.course.title),
                        "lock",
                        Page::Syllabus(r.path.id.clone(), r.course.id.clone()),
                    ));
                    continue;
                }
                entries.push(Entry::new(
                    &l.title,
                    &format!("Lesson  ·  {}", r.course.title),
                    "file-text",
                    Page::Study(r.path.uid(l)),
                ));
            } else {
                entries.push(Entry::new(
                    &r.course.title,
                    &format!("{}  ·  {}", course_label(r.path, r.course), r.path.title),
                    "book-open",
                    Page::Syllabus(r.path.id.clone(), r.course.id.clone()),
                ));
            }
            if entries.len() >= 8 {
                break;
            }
        }
        entries.truncate(8);
        entries.push(Entry {
            label: if entries.is_empty() {
                "No matches · Browse all courses"
            } else {
                "See all course results"
            }
            .into(),
            detail: String::new(),
            symbol: "search",
            action: Act::SearchCourses(if entries.is_empty() { String::new() } else { q }),
        });
        entries
    }
    pub fn find_key(&mut self, ev: &KeyDownEvent, w: &mut Window, cx: &mut Cx) {
        let key = ev.keystroke.key.as_str();
        if key == "escape" {
            self.act(Act::Finder, w, cx);
        } else if self.finder.input.read(cx).focus_handle(cx).is_focused(w)
            && matches!(key, "up" | "down" | "enter")
        {
            let items = self.destinations(cx);
            let n = items.len();
            let i = self.finder.selected.min(n - 1);
            if key == "enter" {
                self.act(items[i].action.clone(), w, cx);
            } else {
                self.finder.selected = if key == "down" {
                    (i + 1) % n
                } else {
                    (i + n - 1) % n
                };
                self.finder.scroll.scroll_to_item(self.finder.selected);
                cx.notify();
            }
        } else {
            return;
        }
        w.prevent_default();
        cx.stop_propagation();
    }
    pub fn finder_panel(&self, cx: &Cx) -> Div {
        let entries = self.destinations(cx);
        let selected = self.finder.selected.min(entries.len() - 1);
        let modal = material::surface(col(), Level::Floating)
            .rounded(px(look().corner(radius::CARD)))
            .occlude()
            .tab_group()
            .w(px(610_f32.min(viewport().width - 2. * space::MD)))
            .max_h(px(viewport().height - 2. * space::XL))
            .overflow_hidden()
            .border_color(rgb(colors().strong_edge))
            .child(
                row()
                    .flex_none()
                    .p(px(space::MD))
                    .gap(px(space::SM))
                    .child(icon("search", mark::LARGE, colors().soft))
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(&self.finder.input)
                                .appearance(false)
                                .cleanable(true)
                                .aria_label("Find in Hall Pass"),
                        ),
                    )
                    .child(button(cx, "Esc", "", Act::Finder, false).aria_label("Close finder")),
            )
            .child(rule())
            .child(
                col()
                    .min_h_0()
                    .max_h(px(425.))
                    .id("finder-items")
                    .overflow_y_scroll()
                    .track_scroll(&self.finder.scroll)
                    .children(entries.into_iter().enumerate().map(|(i, r)| {
                        let active = i == selected;
                        tap(cx, format!("{} {}", r.label, r.detail), r.action)
                            .aria_selected(active)
                            .flex()
                            .items_center()
                            .flex_none()
                            .gap(px(space::MD))
                            .px(px(space::LG))
                            .py(px(space::SM))
                            .when(active, |v| v.bg(material::fill(Level::Selected)))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .child(icon(r.symbol, mark::MEDIUM, colors().soft))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        txt(r.label, ty::BODY, colors().ink)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .when(!r.detail.is_empty(), |v| {
                                        v.child(txt(r.detail, ty::META, colors().soft))
                                    }),
                            )
                            .when(active, |v| {
                                v.child(icon("corner-down-left", mark::MEDIUM, colors().ink))
                            })
                    }))
                    .vertical_scrollbar(&self.finder.scroll),
            )
            .child(rule())
            .child(
                txt(
                    "↑ ↓   Navigate         Enter   Open         Esc   Close",
                    ty::META,
                    colors().soft,
                )
                .flex_none()
                .p(px(space::SM)),
            );
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .capture_key_down(cx.listener(Self::find_key))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(rgba(DARK_SCRIM))
                    .id("dismiss-finder")
                    .on_click(cx.listener(|s, _, w, cx| s.act(Act::Finder, w, cx))),
            )
            .child(modal)
    }
}
