//! Desktop and Cloud quick switcher, scoped to installed paths.
use super::*;
use catalog::{Destination, Host, Progress};

#[cfg(not(target_family = "wasm"))]
use super::Hall as FinderHost;
#[cfg(target_family = "wasm")]
use super::Workspace as FinderHost;

fn toggle_action() -> Act {
    #[cfg(not(target_family = "wasm"))]
    {
        Act::Finder
    }
    #[cfg(target_family = "wasm")]
    {
        Act::Nav(Nav::Finder)
    }
}

pub struct Finder {
    pub open: bool,
    pub(super) input: Entity<InputState>,
    previous: Option<FocusHandle>,
    selected: usize,
    scroll: ScrollHandle,
    last_results_height: std::cell::Cell<f32>,
}
impl Finder {
    #[cfg(feature = "visual-tests")]
    pub(super) fn assert_selection_visible(&self) {
        let bounds = self.scroll.bounds();
        let row = self
            .scroll
            .bounds_for_item(self.selected)
            .expect("selected Finder result");
        let offset = self.scroll.offset().y;
        assert!(
            row.top() + offset >= bounds.top() && row.bottom() + offset <= bounds.bottom(),
            "selected result {:?} at {:?} outside {:?}",
            row,
            offset,
            bounds
        );
    }

    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let input = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe(&input, |s, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                let finder = s.finder_mut();
                finder.selected = 0;
                finder.scroll.set_offset(Point::default());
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
            last_results_height: std::cell::Cell::new(0.),
        }
    }
}

// Keep single-term substring matching, but allow word prefixes in any order
// for longer queries. Short terms like "ai" should not match inside "chain".
fn multiword_match(query: &str, fields: &[&str]) -> bool {
    let mut terms = query.split_whitespace();
    terms.clone().nth(1).is_some()
        && terms.all(|term| {
            fields
                .iter()
                .any(|field| field.split_whitespace().any(|word| word.starts_with(term)))
        })
}

fn path_match(title: &str, category: &str, query: &str) -> bool {
    let title = title.to_lowercase();
    let category = category.to_lowercase();
    title.contains(query) || category == query || multiword_match(query, &[&title, &category])
}

// Use the sidebar name in results, while still accepting earlier page names.
fn page_match(page: &Page, alias: &'static str, query: &str) -> Option<&'static str> {
    let label = desk::SECTIONS
        .iter()
        .find(|(route, _)| route == page)
        .map(|(_, name)| desk::section_label(name))
        .unwrap_or(alias);
    let name = label.to_lowercase();
    let alias = alias.to_lowercase();
    (name.contains(query) || alias.contains(query) || multiword_match(query, &[&name, &alias]))
        .then_some(label)
}

#[cfg(target_os = "macos")]
fn workshop_match(query: &str) -> bool {
    let keywords = [
        "workshop",
        "author",
        "authoring",
        "create",
        "creation",
        "draft",
        "course",
        "courses",
    ];
    let terms: Vec<_> = query
        .split_whitespace()
        .filter(|term| !matches!(*term, "a" | "the" | "new" | "my"))
        .collect();
    !terms.is_empty()
        && terms.iter().all(|term| {
            term.len() >= 3 && keywords.iter().any(|keyword| keyword.starts_with(*term))
        })
}

#[cfg(target_os = "macos")]
fn practice_matches(query: &str) -> Vec<Entry> {
    // Don't crowd out course hits for broad queries such as "practice" or "code".
    let terms: Vec<_> = query.split_whitespace().collect();
    if !terms.iter().any(|t| t.len() >= 3) {
        return Vec::new();
    }
    [
        (
            "Bookmarks",
            "Saved exercises",
            "bookmarks saved favorites",
            "bookmark",
        ),
        ("Due", "Review due", "due review scheduled", "clock"),
        (
            "Missed",
            "Retry missed exercises",
            "retry missed mistakes incorrect",
            "rotate-ccw",
        ),
        (
            "History",
            "Practice history",
            "history submissions attempts recent",
            "clock",
        ),
        ("Started", "Started exercises", "started progress", "play"),
        (
            "Unfinished",
            "Unfinished exercises",
            "unfinished incomplete",
            "circle",
        ),
        ("Code", "Coding exercises", "code coding", "code"),
        ("Labs", "Practice labs", "labs", "flask-conical"),
    ]
    .into_iter()
    .filter_map(|(filter, label, aliases, icon)| {
        if matches!(filter, "Code" | "Labs") && terms.len() == 1 {
            return None;
        }
        let specific = terms.iter().any(|term| {
            aliases
                .split_whitespace()
                .any(|word| word.starts_with(*term))
        });
        let matches = specific
            && terms.iter().copied().all(|term| {
                ["practice", "exercises"]
                    .into_iter()
                    .chain(aliases.split_whitespace())
                    .any(|word| word.starts_with(term))
            });
        matches.then(|| Entry::new(label, "Practice", icon, Act::PickPractice(filter)))
    })
    .collect()
}

#[cfg(target_os = "macos")]
fn setting_matches(query: &str) -> Vec<Entry> {
    let panels = [
        (
            "Colors",
            "Theme, accent and hex color",
            "palette",
            "colour dark light evergreen",
        ),
        (
            "Type & layout",
            "Spacing, corners, lesson text and line height",
            "type",
            "font size large compact serif rounded square interface texture grain",
        ),
        (
            "Workspace",
            "Reduce motion, editor, examples, music and updates",
            "panels-top-left",
            "animation accessibility reading width assignment pane",
        ),
        (
            "Home",
            "Chapters, streak, rewards and XP",
            "layout-dashboard",
            "dashboard columns overview level",
        ),
        (
            "Ambient",
            "Background glow, intensity and speed",
            "orbit",
            "tint animated",
        ),
        (
            "Guide",
            "Companion, color and reply sounds",
            "sparkles",
            "wisp mute voice audio mascot",
        ),
        (
            "Chat",
            "Provider, model and reasoning effort",
            "message-circle",
            "chatgpt codex ollama lm studio ai",
        ),
        (
            "Shortcuts",
            "Keyboard commands for navigation and lessons",
            "list-checks",
            "keys hotkeys",
        ),
    ];
    let terms: Vec<_> = query.split_whitespace().collect();
    if terms.is_empty() || !terms.iter().any(|t| t.len() >= 3) {
        return vec![];
    }
    panels
        .iter()
        .enumerate()
        .filter_map(|(i, (name, detail, symbol, aliases))| {
            let keywords = format!("settings preferences {name} {detail} {aliases}").to_lowercase();
            terms
                .iter()
                .all(|t| keywords.split_whitespace().any(|word| word.starts_with(t)))
                .then(|| {
                    Entry::new(
                        &format!("Settings · {name}"),
                        detail,
                        symbol,
                        Act::Settings(appearance::Change::OpenTab(i)),
                    )
                })
        })
        .collect()
}

fn course_link(
    query: String,
    has_courses: bool,
    no_matches: bool,
) -> (&'static str, &'static str, String) {
    if has_courses {
        ("See all course results", "", query)
    } else {
        let detail = if no_matches { "No matches" } else { "" };
        ("Browse all courses", detail, String::new())
    }
}

struct Entry {
    label: String,
    detail: String,
    symbol: &'static str,
    action: Act,
}
impl Entry {
    fn new(label: &str, detail: &str, symbol: &'static str, action: Act) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
            symbol,
            action,
        }
    }
}

const RESULTS_MAX: f32 = 425.;

fn compact_finder(height: f32) -> bool {
    height < 520.
}
fn dense_finder(height: f32) -> bool {
    height < 480.
}
fn input_padding(height: f32) -> f32 {
    if dense_finder(height) {
        space::XS
    } else if compact_finder(height) {
        space::SM
    } else {
        space::MD
    }
}
fn footer_padding(height: f32) -> f32 {
    if compact_finder(height) {
        space::XXS
    } else {
        space::SM
    }
}
fn row_padding(height: f32) -> f32 {
    if dense_finder(height) {
        space::TINY
    } else {
        space::XS
    }
}
fn input_height(height: f32) -> f32 {
    layout::ACTION + 2. * input_padding(height)
}
fn footer_height(height: f32) -> f32 {
    ty::META as f32 * ty::LEADING + 2. * footer_padding(height)
}
fn compact_row_height(height: f32) -> f32 {
    (ty::BODY as f32 + ty::META as f32) * ty::LEADING + 2. * row_padding(height)
}
fn modal_chrome(height: f32) -> f32 {
    input_height(height) + footer_height(height) + 4. * layout::RULE
}
fn modal_bounds(height: f32, header: f32) -> (f32, f32) {
    // A landscape keyboard may leave less space than the desktop chrome.
    // Finder already blocks the underlying toolbar and footer.
    if height < layout::MIN_HEIGHT {
        return (space::TINY, (height - space::TINY).max(space::TINY));
    }
    let inset = if compact_finder(height) {
        space::XS
    } else {
        space::XL
    };
    let top = header + inset;
    let bottom = (height - layout::STUDY_BAR - inset).max(top);
    (top, bottom)
}
fn modal_height(height: f32, header: f32) -> f32 {
    let (top, bottom) = modal_bounds(height, header);
    bottom - top
}
fn results_height(height: f32, header: f32) -> f32 {
    let available = (modal_height(height, header) - modal_chrome(height)).clamp(0., RESULTS_MAX);
    if height < layout::MIN_HEIGHT {
        available
    } else if compact_finder(height) {
        let row = compact_row_height(height);
        let rows = (available / row).floor() - 1.;
        if rows >= 1. { row * rows } else { available }
    } else {
        available
    }
}

impl FinderHost {
    // The browser creates inputs when the GPUI window opens.
    fn finder(&self) -> &Finder {
        #[cfg(target_family = "wasm")]
        {
            self.finder.as_ref().expect("finder initialized")
        }
        #[cfg(not(target_family = "wasm"))]
        {
            &self.finder
        }
    }

    fn finder_mut(&mut self) -> &mut Finder {
        #[cfg(target_family = "wasm")]
        {
            self.finder.as_mut().expect("finder initialized")
        }
        #[cfg(not(target_family = "wasm"))]
        {
            &mut self.finder
        }
    }

    pub fn toggle_finder(&mut self, w: &mut Window, cx: &mut Cx) {
        let f = self.finder_mut();
        f.open = !f.open;
        if f.open {
            f.previous = w.focused(cx);
            let prompt = if viewport().width < 450. {
                "Find in Hall Pass"
            } else {
                if cfg!(target_os = "macos") {
                    "Search Hall Pass · Type “notes” for private notes"
                } else {
                    "Find a lesson, course, path or page"
                }
            };
            f.input.update(cx, |s, cx| {
                s.set_placeholder(prompt, w, cx);
                s.set_value("", w, cx);
                s.focus(w, cx)
            });
            f.selected = 0;
            f.scroll.set_offset(Point::default());
        } else {
            let previous = f.previous.take();
            #[cfg(not(target_family = "wasm"))]
            let previous = previous.or_else(|| Some(self.focus.clone()));
            if let Some(handle) = previous {
                w.focus(&handle, cx);
            } else {
                w.blur(cx);
            }
        }
    }
    fn finder_destination(&self, destination: Destination<'_>) -> Act {
        #[cfg(target_family = "wasm")]
        {
            self.destination(destination)
        }
        // Native picks must also dismiss the overlay and leave a practice queue.
        #[cfg(not(target_family = "wasm"))]
        match self.destination(destination) {
            Act::Go(page) => Act::Pick(page),
            Act::BrowsePath(id) => Act::Pick(Page::Map(id)),
            action => action,
        }
    }

    // Only show personal writing after an explicit notes query. Ordinary
    // course searches can be projected in class or shared on a call.
    #[cfg(target_os = "macos")]
    fn note_entries(&self, query: &str) -> Vec<Entry> {
        let terms: Vec<_> = query.split_whitespace().collect();
        let mut rows = Vec::new();
        for (key, text) in &self.p.notes {
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            let Some((path, course, _, lesson)) = self.lib.lookup(key) else {
                continue;
            };
            if self.lib.prerequisite(&self.p, key, false).is_some()
                && !matches!(&self.page, Page::Study(active) if active == key)
            {
                continue;
            }
            let preview = if terms.is_empty() {
                text.lines().next().unwrap_or_default()
            } else {
                let title =
                    format!("{} {} {}", path.title, course.title, lesson.title).to_lowercase();
                let body = text.to_lowercase();
                if !terms
                    .iter()
                    .all(|term| title.contains(*term) || body.contains(*term))
                {
                    continue;
                }
                text.lines()
                    .find(|line| {
                        let line = line.to_lowercase();
                        terms.iter().any(|term| line.contains(*term))
                    })
                    .unwrap_or_else(|| text.lines().next().unwrap_or_default())
            };
            let preview: String = preview.trim().chars().take(120).collect();
            rows.push(Entry::new(
                &lesson.title,
                &format!("{} · {preview}", course.title),
                "notebook-pen",
                Act::PickNote(key.clone()),
            ));
        }
        rows.sort_by(|a, b| a.label.cmp(&b.label));
        if rows.is_empty() {
            if terms.is_empty()
                && let Page::Study(key) = &self.page
            {
                rows.push(Entry::new(
                    "Write a note",
                    "Current lesson",
                    "notebook-pen",
                    Act::PickNote(key.clone()),
                ));
                return rows;
            }
            let (label, detail) = if terms.is_empty() {
                ("Browse courses", "Open a lesson and press ⇧⌘N to write one")
            } else {
                ("Search courses instead", "No matching lesson notes")
            };
            rows.push(Entry::new(
                label,
                detail,
                "book-open",
                Act::SearchCourses(query.into()),
            ));
        }
        rows
    }

    fn destinations(&self, cx: &Cx) -> Vec<Entry> {
        #[cfg(target_family = "wasm")]
        use Page::{Achievements, Dashboard, Marketplace};
        #[cfg(not(target_family = "wasm"))]
        use Page::{Awards as Achievements, Home as Dashboard, Shop as Marketplace};
        let q = self.finder().input.read(cx).value().trim().to_lowercase();
        #[cfg(target_os = "macos")]
        if let Some(rest) = q.strip_prefix("notes")
            && (rest.is_empty() || rest.starts_with(char::is_whitespace) || rest.starts_with(':'))
        {
            return self.note_entries(rest.trim_start_matches(':').trim());
        }
        let mut entries = Vec::new();
        for (alias, symbol, page) in [
            ("Dashboard", "house", Dashboard),
            ("Learning paths", "route", Page::Paths),
            ("Courses", "book-open", Page::Courses),
            ("Study plan", "list-tree", Page::Plan),
            ("Guide", "sparkles", Page::Guide),
            ("Practice", "list-checks", Page::Practice),
            ("Marketplace", "package-open", Marketplace),
            ("Achievements", "award", Achievements),
            ("Certificates", "award", Page::Certificates),
            ("Profile", "user", Page::Profile),
        ] {
            if let Some(label) = page_match(&page, alias, &q) {
                #[cfg(target_family = "wasm")]
                let action = Act::Nav(Nav::To(page));
                #[cfg(not(target_family = "wasm"))]
                let action = Act::Pick(page);
                entries.push(Entry::new(label, "Page", symbol, action));
            }
        }
        if q.is_empty() {
            return entries;
        }
        #[cfg(target_os = "macos")]
        entries.extend(setting_matches(&q));
        #[cfg(target_os = "macos")]
        if !self.lib.modules.is_empty() {
            entries.extend(practice_matches(&q));
        }
        #[cfg(target_os = "macos")]
        if workshop_match(&q) {
            entries.push(Entry::new(
                "Course workshop",
                "Create or edit a course draft",
                "pencil",
                Act::OpenWorkshop,
            ));
        }
        #[cfg(target_family = "wasm")]
        let (modules, index, progress) = (&self.paths, &self.catalog_index, self);
        #[cfg(not(target_family = "wasm"))]
        let (modules, index, progress) = (&self.lib.modules, &self.index.0, (&self.lib, &self.p));
        if modules.is_empty() {
            entries.push(Entry::new(
                "Browse Marketplace",
                "No installed paths",
                "package-open",
                self.finder_destination(Destination::Marketplace),
            ));
            return entries;
        }
        for m in modules {
            if path_match(&m.title, &m.category, &q) {
                entries.push(Entry::new(
                    &m.title,
                    "Path",
                    "route",
                    self.finder_destination(Destination::Browse(m)),
                ));
            }
        }
        let courses = index.search(modules, &progress, &q, "", Default::default());
        let has_courses = !courses.is_empty();
        for r in courses {
            if entries.len() >= 8 {
                break;
            }
            let syllabus = || self.finder_destination(Destination::Syllabus(r.path, r.course));
            let entry = if let Some(l) = r.hit {
                if progress.prerequisite(r.path, l).is_some() {
                    Entry::new(
                        &l.title,
                        &format!("Locked · View {}", r.course.title),
                        "lock",
                        syllabus(),
                    )
                } else {
                    Entry::new(
                        &l.title,
                        &format!("Lesson  ·  {}", r.course.title),
                        "file-text",
                        self.finder_destination(Destination::Study(r.path, l)),
                    )
                }
            } else {
                let kind = course_kind(&r.path.id, &r.course.id, r.course.project);
                Entry::new(
                    &r.course.title,
                    &format!("{kind}  ·  {}", r.path.title),
                    "book-open",
                    syllabus(),
                )
            };
            entries.push(entry);
        }
        entries.truncate(8);
        let (label, detail, query) = course_link(q, has_courses, entries.is_empty());
        entries.push(Entry::new(
            label,
            detail,
            "search",
            self.finder_destination(Destination::SearchCourses(query)),
        ));
        entries
    }
    pub fn find_key(&mut self, ev: &KeyDownEvent, w: &mut Window, cx: &mut Cx) {
        let key = ev.keystroke.key.as_str();
        if key == "escape" {
            self.act(toggle_action(), w, cx);
        } else if self.finder().input.read(cx).focus_handle(cx).is_focused(w)
            && matches!(key, "up" | "down" | "enter")
        {
            let items = self.destinations(cx);
            let n = items.len();
            let i = self.finder().selected.min(n - 1);
            if key == "enter" {
                self.act(items[i].action.clone(), w, cx);
            } else {
                self.finder_mut().selected = if key == "down" {
                    (i + 1) % n
                } else {
                    (i + n - 1) % n
                };
                let f = self.finder();
                f.scroll.scroll_to_item(f.selected);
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
        let selected = self.finder().selected.min(entries.len() - 1);
        let touch = cfg!(target_os = "ios");
        let view = viewport();
        let height = view.height;
        let header = view.header();
        // A resize can hide the selected result. Only reveal it on layout
        // changes so a normal redraw never fights manual scrolling.
        let finder = self.finder();
        let results_limit = results_height(height, header);
        if finder.last_results_height.replace(results_limit) != results_limit {
            finder.scroll.scroll_to_item(selected);
        }
        let compact = compact_finder(height);
        let (modal_top, modal_bottom) = modal_bounds(height, header);
        let modal = material::surface(col(), Level::Floating)
            .rounded(px(look().corner(radius::CARD)))
            .occlude()
            .tab_group()
            .w(px(610_f32.min(view.width - 2. * space::MD)))
            .max_h(px(modal_height(height, header)))
            .overflow_hidden()
            .border_color(rgb(colors().strong_edge))
            .child(
                row()
                    .flex_none()
                    .p(px(input_padding(height)))
                    .gap(px(space::SM))
                    .child(icon("search", mark::LARGE, colors().soft))
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(&self.finder().input)
                                .appearance(false)
                                .cleanable(true)
                                .aria_label("Find in Hall Pass"),
                        ),
                    )
                    .child(
                        button(
                            cx,
                            if touch { "Close" } else { "Esc" },
                            "",
                            toggle_action(),
                            false,
                        )
                        .aria_label("Close finder"),
                    ),
            )
            .child(rule())
            .child(
                col()
                    .min_h_0()
                    .max_h(px(results_limit))
                    .id("finder-items")
                    .map(|v| {
                        #[cfg(target_family = "wasm")]
                        return v;
                        #[cfg(not(target_family = "wasm"))]
                        accessible_scroll(v, &self.finder().scroll)
                    })
                    .overflow_y_scroll()
                    .track_scroll(&self.finder().scroll)
                    .children(entries.into_iter().enumerate().map(|(i, r)| {
                        let active = i == selected;
                        tap(cx, format!("{} {}", r.label, r.detail), r.action)
                            .aria_selected(active)
                            .flex()
                            .items_center()
                            .flex_none()
                            .when(compact, |v| v.h(px(compact_row_height(height))))
                            .gap(px(if compact { space::SM } else { space::MD }))
                            .px(px(if compact { space::MD } else { space::LG }))
                            .py(px(if compact { 0. } else { space::SM }))
                            .when(active, |v| v.bg(material::fill(Level::Selected)))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .child(icon(r.symbol, mark::MEDIUM, colors().soft))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        txt(r.label, ty::BODY, colors().ink)
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .when(!r.detail.is_empty(), |v| {
                                        v.child(txt(r.detail, ty::META, colors().soft).truncate())
                                    }),
                            )
                            .when(active && !touch, |v| {
                                v.child(icon("corner-down-left", mark::MEDIUM, colors().ink))
                            })
                    }))
                    .vertical_scrollbar(&self.finder().scroll),
            )
            .child(rule())
            .child(
                txt(
                    if touch {
                        "Tap a result to open it."
                    } else if view.width < 390. {
                        "↑ ↓ Move     Enter Open     Esc Close"
                    } else {
                        "↑ ↓   Navigate         Enter   Open         Esc   Close"
                    },
                    ty::META,
                    colors().soft,
                )
                .flex_none()
                .px(px(space::SM))
                .py(px(footer_padding(height))),
            );
        div()
            .absolute()
            .inset_0()
            .occlude()
            .capture_key_down(cx.listener(Self::find_key))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(rgba(DARK_SCRIM))
                    .id("dismiss-finder")
                    .on_click(cx.listener(|s, _, w, cx| s.act(toggle_action(), w, cx))),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(modal_top))
                    .w_full()
                    .h(px(modal_bottom - modal_top))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(material::reveal("quick-finder", modal)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        RESULTS_MAX, compact_row_height, layout, modal_bounds, modal_chrome, modal_height,
        results_height,
    };

    #[cfg(target_os = "macos")]
    #[test]
    fn find_settings_by_name_or_control() {
        for (q, expected) in [
            ("motion", 2),
            ("line height", 1),
            ("chat settings", 6),
            ("reasoning effort", 6),
            ("guide sound", 5),
            ("keyboard", 7),
        ] {
            let items = super::setting_matches(q);
            assert!(
                matches!(items[0].action, super::Act::Settings(super::appearance::Change::OpenTab(i)) if i == expected)
            );
        }
        assert!(super::setting_matches("bg").is_empty());
        assert_eq!(super::setting_matches("settings").len(), 8);
    }

    #[test]
    fn finder_matches_path_words_and_category_in_any_order() {
        let matches = |query| super::path_match("Supply Chain Basics", "Business", query);
        assert!(matches("bas   supp"));
        assert!(matches("bus chain"));
        assert!(matches("upply"));
        assert!(matches("business"));
        assert!(!matches("ai basics"));
        assert!(!matches("chain algebra"));
    }

    #[test]
    fn finder_only_forwards_queries_with_course_results() {
        use super::course_link;
        assert_eq!(
            course_link("binary".into(), true, false),
            ("See all course results", "", "binary".into())
        );
        assert_eq!(
            course_link("settings".into(), false, false),
            ("Browse all courses", "", String::new())
        );
        assert_eq!(
            course_link("missing".into(), false, true),
            ("Browse all courses", "No matches", String::new())
        );
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn finder_accepts_both_sidebar_and_earlier_page_names() {
        use super::{Page, page_match};
        assert_eq!(
            page_match(&Page::Plan, "Study plan", "pla  stu"),
            Some("Study plan")
        );
        for (page, alias, label) in [
            (Page::Home, "Dashboard", "Home"),
            (Page::Paths, "Learning paths", "My paths"),
            (Page::Courses, "Courses", "My courses"),
            (Page::Shop, "Marketplace", "Explore"),
            (Page::Profile, "Profile", "Profile"),
        ] {
            for term in [alias, label] {
                assert_eq!(page_match(&page, alias, &term.to_lowercase()), Some(label));
            }
            assert_eq!(page_match(&page, alias, "binary search"), None);
        }
    }

    #[test]
    fn finder_keeps_a_tappable_result_above_a_landscape_keyboard() {
        for height in 145..layout::MIN_HEIGHT as usize {
            let height = height as f32;
            let results = results_height(height, layout::SHORT_HEADER);
            assert!(results >= compact_row_height(height));
            assert!(results + modal_chrome(height) <= height);
        }
    }

    #[test]
    fn modal_bounds_clear_the_window_chrome_at_supported_heights() {
        for height in layout::MIN_HEIGHT as usize..=1200 {
            let height = height as f32;
            for header in [layout::SHORT_HEADER, layout::HEADER] {
                let (top, bottom) = modal_bounds(height, header);
                assert!(top > header, "{height} starts at {top} under {header}");
                assert!(
                    bottom <= height - layout::STUDY_BAR,
                    "{height} ends at {bottom}"
                );
                assert!(bottom >= top);
            }
        }
    }

    #[test]
    fn results_stay_inside_the_safe_modal_height() {
        for height in layout::MIN_HEIGHT as usize..=1200 {
            let height = height as f32;
            for header in [layout::SHORT_HEADER, layout::HEADER] {
                let total = modal_chrome(height) + results_height(height, header);
                assert!(
                    total <= modal_height(height, header) + 0.001,
                    "{height} with a {header} px header yields a {total} px modal"
                );
            }
        }
    }

    #[test]
    fn compact_minimum_window_keeps_four_result_rows_visible() {
        assert_eq!(
            results_height(layout::MIN_HEIGHT, layout::SHORT_HEADER),
            4. * compact_row_height(layout::MIN_HEIGHT)
        );
    }

    #[test]
    fn compact_windows_reserve_a_row_so_the_footer_stays_visible() {
        for height in layout::MIN_HEIGHT as usize..520 {
            let height = height as f32;
            for header in [layout::SHORT_HEADER, layout::HEADER] {
                let used = modal_chrome(height) + results_height(height, header);
                let clearance = modal_height(height, header) - used;
                assert!(
                    clearance + 0.001 >= compact_row_height(height),
                    "{height} with a {header} px header leaves {clearance} px below the footer"
                );
            }
        }
    }

    #[test]
    fn roomy_windows_keep_the_full_results_height() {
        assert_eq!(
            results_height(layout::WINDOW_HEIGHT, layout::HEADER),
            RESULTS_MAX
        );
    }
}
