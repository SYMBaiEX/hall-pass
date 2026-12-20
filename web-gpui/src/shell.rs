// Browser navigation adapter. Only lesson metadata enters the shell. The reader
// requests a single lesson after the same access check as the HTML edition.
use super::*;
#[path = "catalog_host.rs"]
mod catalog_host;
use std::collections::{HashMap, HashSet};
use wasm_bindgen::{JsValue, closure::Closure};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = hpHistory)]
    fn history(page: &str, slug: &str, course: usize, lesson: &str);
    #[wasm_bindgen(js_name = hpListen)]
    fn listen(callback: &JsValue, repaint: &JsValue, finder: &JsValue);
    #[wasm_bindgen(js_name = hpPreference)]
    fn preference(key: &str, value: &str) -> bool;
    #[wasm_bindgen(js_name=hpSignOut)]
    async fn sign_out() -> bool;
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Plan,
    Paths,
    PathMap,
    Courses,
    Practice,
    Guide,
    Marketplace,
    Achievements,
    Certificates,
    Settings,
    Profile,
    Lessons,
}
use Page::*;
fn pages() -> impl Iterator<Item = (Page, &'static str)> {
    desk::SECTIONS.into_iter().chain([
        (Settings, "Settings"),
        (Profile, "Profile"),
        (Lessons, "Lessons"),
        (PathMap, "Path"),
    ])
}
impl Page {
    fn name(self) -> &'static str {
        pages().find(|(p, _)| *p == self).expect("routable page").1
    }
}
pub type Position = (usize, usize, usize);
#[derive(Clone)]
pub enum Nav {
    To(Page),
    DismissNotice,
    Market(market_host::Change),
    Toggle,
    Path(usize),
    Browse(usize),
    Catalog(catalog::Change),
    Finder,
    SearchCourses(String),
    Syllabus(usize, usize),
    Course(usize),
    Open(Position),
    Overview(usize),
    Warmup(Position),
    PlanHint,
    TogglePlanGuide,
    PlanSection(usize),
    ToggleVoice,
    Crew(guide::Crew),
    Goal(usize),
    SignOut,
    External(&'static str),
}
fn to(p: Page) -> Act {
    Act::Nav(Nav::To(p))
}
impl Course {
    pub(super) fn lessons(&self) -> impl Iterator<Item = &Lesson> {
        self.chapters.iter().flat_map(|h| &h.lessons)
    }
}
impl Path {
    fn lessons(&self) -> impl Iterator<Item = &Lesson> {
        self.courses.iter().flat_map(Course::lessons)
    }
}
#[derive(Default)]
pub struct Stats {
    pub(super) plan: plan_home::Route,
    pub(super) journey: achievements::Journey,
    done: HashSet<String>,
    positions: HashMap<String, Position>,
    pub(super) front: Vec<Option<(usize, usize)>>,
    xp: usize,
    counts: Vec<(usize, usize)>,
}
impl Stats {
    pub fn from_progress(paths: &[Path], progress: &serde_json::Value) -> Self {
        let mut stats = Self::default();
        let ids: HashSet<_> = progress["completed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str())
            .collect();
        for (p, path) in paths.iter().enumerate() {
            let mut front = None;
            let (mut n, mut total) = (0, 0);
            for (c, course) in path.courses.iter().enumerate() {
                for (i, l) in course.lessons().enumerate() {
                    total += 1;
                    stats.positions.insert(l.id.clone(), (p, c, i));
                    if ids.contains(l.id.as_str())
                        && progress["versions"][&l.id]
                            .as_str()
                            .is_none_or(|v| v == l.revision)
                    {
                        stats.done.insert(l.id.clone());
                        n += 1;
                    } else if front.is_none() {
                        front = Some((c, i))
                    }
                }
            }
            stats.front.push(front);
            stats.counts.push((n, total));
        }
        // The path list contains only this browser's installs. Account totals
        // also include valid credits earned on other devices.
        stats.xp = progress["rewards"]["xp"].as_u64().unwrap_or_default() as usize;
        stats.journey = Self::journey_for(progress);
        stats.plan = plan_home::Route::new(paths, &stats);
        stats
    }
    pub(super) fn journey_for(progress: &serde_json::Value) -> achievements::Journey {
        let facts = &progress["rewards"];
        achievements::Journey::new(
            serde_json::from_value(facts["counts"].clone()).unwrap_or_default(),
            serde_json::from_value(facts["week"].clone()).unwrap_or_default(),
            progress["dailyStars"].as_u64().unwrap_or_default() as usize,
        )
    }
    pub(super) fn available(&self, (p, c, i): Position) -> bool {
        self.front[p].is_none_or(|f| (c, i) <= f)
    }
    pub(super) fn lessons_passed(&self) -> usize {
        self.journey.medals.tracks[0].count
    }
    pub(super) fn done(&self, l: &Lesson) -> bool {
        self.done.contains(&l.id)
    }
}
impl Workspace {
    pub fn refresh(&mut self) {
        self.stats = Stats::from_progress(&self.paths, &self.progress)
    }
    pub(super) fn quest_plan(&self) -> achievements::QuestPlan {
        let facts = &self.progress["rewards"];
        let review = facts["reviewId"]
            .as_str()
            .and_then(|id| self.quest_target(id))
            .filter(|(l, _)| self.stats.done(l))
            .map(|(l, _)| l.id.clone());
        let first = |p: usize| {
            let (c, i) = self.stats.front.get(p).copied().flatten()?;
            self.paths[p].courses[c]
                .lessons()
                .nth(i)
                .map(|l| l.id.clone())
        };
        let next = first(self.path).or_else(|| {
            if review.is_some() {
                return None;
            }
            (0..self.paths.len()).find_map(first)
        });
        self.stats
            .journey
            .plan(facts["todayCounted"] == true, next, review)
    }
    pub(super) fn quest_target(&self, id: &str) -> Option<(&Lesson, Act)> {
        let pos @ (p, c, i) = self.locate(id).filter(|&pos| self.stats.available(pos))?;
        let lesson = self.paths[p].courses[c].lessons().nth(i)?;
        Some((lesson, Act::Nav(Nav::Open(pos))))
    }
    fn locate(&self, id: &str) -> Option<Position> {
        self.stats.positions.get(id).copied()
    }
    pub fn restore_path(&mut self) {
        self.guide.restore(&self.progress);
        self.study.active = self.progress["inPlan"] == true && self.stats.plan.current().is_some();
        self.collapsed = self.progress["collapsed"] == true;
        self.path = self.progress["path"]
            .as_str()
            .and_then(|s| self.paths.iter().position(|p| p.slug == s))
            .or_else(|| self.locate(self.progress["last"].as_str()?).map(|t| t.0))
            .unwrap_or(0);
        self.resume();
    }
    fn set_plan(&mut self, active: bool) {
        if self.study.active != active {
            self.study.active = active;
            preference("inPlan", if active { "1" } else { "0" });
        }
    }
    fn in_plan(&self) -> bool {
        self.page == Plan || (self.page == Dashboard && self.study.active)
    }
    fn can_open(&self, pos: Position) -> bool {
        self.stats.available(pos) && (!self.in_plan() || self.stats.plan.available(pos))
    }
    fn dashboard_prerequisite(&self, pos: Position) -> Option<&str> {
        if self.can_open(pos) {
            return None;
        }
        let (p, c, i) = if self.in_plan() && !self.stats.plan.available(pos) {
            self.stats.plan.current()?
        } else {
            let (course, lesson) = self.stats.front[pos.0]?;
            (pos.0, course, lesson)
        };
        Some(self.paths[p].courses[c].lessons().nth(i)?.title.as_str())
    }
    fn destination(&self, page: Page) -> Page {
        if self.paths.is_empty()
            && matches!(page, Dashboard | Plan | Paths | PathMap | Courses | Lessons)
        {
            Marketplace
        } else {
            page
        }
    }
    fn resume(&mut self) {
        if self.paths.is_empty() {
            return;
        }
        if self.study.active
            && self.page == Dashboard
            && let Some(pos) = self
                .stats
                .plan
                .current()
                .filter(|&p| self.stats.available(p))
        {
            (self.path, self.course, self.lesson) = pos;
            return;
        }
        // A completed path opens the last lesson the learner was reviewing,
        // just like Library::next on Mac. A different path starts at its first lesson.
        (self.course, self.lesson) = self.stats.front[self.path]
            .or_else(|| {
                let (p, c, i) = self.locate(self.progress["last"].as_str()?)?;
                (p == self.path).then_some((c, i))
            })
            .unwrap_or((0, 0))
    }
    fn route(&mut self, s: &str, cx: &mut Cx) {
        self.guide.interrupt();
        let mut parts = s.split('/');
        let name = parts.next().unwrap_or_default();
        let slug = parts.next().unwrap_or_default();
        let n = parts
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let id = parts.next().unwrap_or_default();
        self.page = pages()
            .find(|(_, t)| *t == name)
            .map(|t| t.0)
            .unwrap_or(Dashboard);
        self.page = self.destination(self.page);
        if self.page == Practice && !id.is_empty() && self.catalog_filters.queue_origin.is_none() {
            self.catalog_filters.queue_origin = Some((self.path, self.course, self.lesson));
            self.catalog_filters.queue_order = self.practice_positions(cx);
        }
        let returning_to_queue = self.page == Practice && id.is_empty();
        if returning_to_queue && let Some(pos) = self.catalog_filters.queue_origin.take() {
            (self.path, self.course, self.lesson) = pos;
            self.catalog_filters.queue_order.clear();
        } else if let Some(p) = self.paths.iter().position(|path| path.slug == slug) {
            self.path = p;
            self.resume();
            if self.page == Lessons && n < self.paths[p].courses.len() {
                self.course = n;
            }
        }
        self.drawer = false;
        if self.practice.take().is_some() {
            practice::cancel();
            self.generation += 1
        }
        if !id.is_empty()
            && let Some(pos) = self.locate(id).filter(|p| self.can_open(*p))
        {
            if self.page != Practice {
                self.set_plan(self.in_plan());
            }
            (self.path, self.course, self.lesson) = pos;
            self.open(id.to_string(), cx)
        }
        cx.notify()
    }
    pub fn init_shell(&mut self, w: &mut Window, cx: &mut Cx) {
        self.accent_hex = Some(cx.new(|cx| InputState::new(w, cx).placeholder("#RRGGBB")));
        self.sync_accent(w, cx);
        self.init_catalog(w, cx);
        self.init_market(w, cx);
        self.finder = Some(finder::Finder::new(w, cx));
        let initial = self.progress["route"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        self.route(&initial, cx);
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        let cb = Closure::wrap(Box::new(move |s: String, state: String, library: String| {
            let _ = weak.update(&mut app, |v, cx| {
                if !library.is_empty()
                    && let Ok(paths) = serde_json::from_str::<Vec<Path>>(&library)
                {
                    v.paths = paths;
                    v.catalog_index = catalog::Index::new(&v.paths, |_| "");
                    v.catalog_filters = Default::default();
                    v.study = Default::default();
                    v.path = 0;
                    v.course = 0;
                    v.lesson = 0;
                    v.market.confirm = None;
                }
                if let Ok(progress) = serde_json::from_str(&state) {
                    v.progress = progress;
                    v.large = v.progress["large"] == true;
                    v.refresh();
                    if !library.is_empty() {
                        v.restore_path();
                    }
                }
                v.route(&s, cx)
            });
        }) as Box<dyn FnMut(String, String, String)>);
        // Motion changes should only invalidate paint. Reloading a route would
        // reset a lesson in progress or move focus out of an active field.
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        let repaint = Closure::wrap(Box::new(move || {
            let _ = weak.update(&mut app, |_, cx| cx.notify());
        }) as Box<dyn FnMut()>);
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        let window = w.window_handle();
        let finder = Closure::wrap(Box::new(move || {
            let _ = window.update(&mut app, |_, w, cx| {
                let _ = weak.update(cx, |v, cx| {
                    if v.practice.is_none() {
                        v.navigate(Nav::Finder, w, cx);
                    }
                });
            });
        }) as Box<dyn FnMut()>);
        listen(cb.as_ref(), repaint.as_ref(), finder.as_ref());
        finder.forget();
        repaint.forget();
        cb.forget();
    }
    pub fn leave_reader(&mut self, cx: &mut Cx) {
        if self.page == Practice {
            if let Some(pos) = self.catalog_filters.queue_origin.take() {
                (self.path, self.course, self.lesson) = pos;
            }
            self.catalog_filters.queue_order.clear();
        } else if self.page != Lessons {
            self.resume()
        }
        self.record_route("");
        cx.notify()
    }
    pub fn next_lesson(&self) -> Option<Position> {
        if self.page == Practice {
            let current = (self.path, self.course, self.lesson);
            let order = &self.catalog_filters.queue_order;
            let index = order.iter().position(|&p| p == current)?;
            return order
                .get(index + 1)
                .copied()
                .filter(|&p| self.stats.available(p));
        }
        if self.in_plan() {
            return self
                .stats
                .plan
                .next((self.path, self.course, self.lesson))
                .filter(|&p| self.stats.available(p));
        }
        let p = self.path;
        let c = self.course;
        let pos = if self.paths[p].courses[c]
            .lessons()
            .nth(self.lesson + 1)
            .is_some()
        {
            (p, c, self.lesson + 1)
        } else if c + 1 < self.paths[p].courses.len() {
            (p, c + 1, 0)
        } else {
            return None;
        };
        self.stats.available(pos).then_some(pos)
    }
    fn record_route(&self, id: &str) {
        history(
            self.page.name(),
            self.paths.get(self.path).map_or("", |p| &p.slug),
            self.course,
            id,
        )
    }
    pub fn navigate(&mut self, nav: Nav, w: &mut Window, cx: &mut Cx) {
        if !matches!(nav, Nav::ToggleVoice) {
            self.guide.interrupt();
        }
        self.notice.clear();
        let mut id = String::new();
        self.drawer = false;
        // Finder overlays the current page. A direct lesson pick leaves plan
        // mode but still has to pass the installed path's prerequisite check.
        if self.finder.as_ref().is_some_and(|f| f.open) && !matches!(nav, Nav::Finder) {
            self.toggle_finder(w, cx);
            if matches!(nav, Nav::Open(_)) {
                self.page = Lessons;
                self.set_plan(false);
            }
        }
        match nav {
            Nav::DismissNotice => {
                cx.notify();
                return;
            }
            Nav::Finder => {
                self.toggle_finder(w, cx);
                cx.notify();
                return;
            }
            Nav::Warmup(pos) => {
                self.toggle_preview(pos, cx);
                cx.notify();
                return;
            }
            Nav::PlanHint => {
                self.toggle_plan_hint();
                cx.notify();
                return;
            }
            Nav::TogglePlanGuide => {
                self.study.show_guide = !self.study.show_guide;
                cx.notify();
                return;
            }
            Nav::PlanSection(i) => {
                if !self.study.guide_sections.insert(i) {
                    self.study.guide_sections.remove(&i);
                }
                cx.notify();
                return;
            }
            Nav::Overview(index) => {
                self.overview_tab = index;
                cx.notify();
                return;
            }
            Nav::Toggle => {
                if desk::docked() {
                    self.collapsed = !self.collapsed;
                    preference("collapsed", if self.collapsed { "1" } else { "0" });
                } else {
                    self.drawer = true
                }
                cx.notify();
                return;
            }
            Nav::Market(change) => return self.market_action(change, w, cx),
            Nav::To(page) => {
                if matches!(page, Paths | Courses | PathMap | Practice) && page != self.page {
                    self.catalog_change(catalog::Change::Clear, w, cx);
                }
                self.page = self.destination(page);
                self.resume();
            }
            Nav::Catalog(change) => return self.catalog_change(change, w, cx),
            Nav::SearchCourses(q) => {
                self.page = self.destination(Courses);
                if self.page == Courses {
                    self.catalog_filters = Default::default();
                    self.catalog_search.as_ref().unwrap().update(cx, |f, cx| {
                        f.set_value(q, w, cx);
                        f.focus(w, cx)
                    });
                }
            }
            Nav::Browse(p) => {
                self.catalog_filters = Default::default();
                self.set_plan(false);
                self.path = p;
                self.page = PathMap;
                self.resume();
            }
            Nav::Syllabus(p, c) => {
                self.catalog_filters.explained_lock = None;
                self.path = p;
                self.course = c;
                self.page = Lessons;
            }
            Nav::Path(p) => {
                self.set_plan(false);
                self.path = p;
                self.resume();
                self.page = Dashboard
            }
            Nav::Course(c) => {
                self.course = c;
                self.page = Lessons
            }
            Nav::Open(pos) => {
                if self.page == Practice && self.practice.is_none() {
                    self.catalog_filters.queue_origin = Some((self.path, self.course, self.lesson));
                    self.catalog_filters.queue_order = self.practice_positions(cx);
                }
                if !self.can_open(pos) {
                    if self.page == Dashboard {
                        self.notice = self
                            .dashboard_prerequisite(pos)
                            .map(|title| format!("Locked · Complete “{title}” first."))
                            .unwrap_or_else(|| "Locked · Check your study plan.".into());
                        cx.notify();
                    }
                    return;
                }
                if self.page != Practice {
                    self.set_plan(self.in_plan());
                }
                (self.path, self.course, self.lesson) = pos;
                id = self.paths[self.path].courses[self.course]
                    .lessons()
                    .nth(self.lesson)
                    .unwrap()
                    .id
                    .clone();
                self.open(id.clone(), cx)
            }
            Nav::ToggleVoice => {
                guide::toggle_sound();
                cx.notify();
                return;
            }
            Nav::Crew(crew) => {
                self.guide.crew = crew;
                self.save("crew", &serde_json::to_string(&crew).unwrap(), cx);
                return;
            }
            Nav::Goal(n) => {
                self.progress["goal"] = n.into();
                self.save("goal", &n.to_string(), cx);
                return;
            }
            Nav::SignOut => {
                self.notice = "Signing out…".into();
                cx.notify();
                cx.spawn(async move |this, cx| {
                    if !sign_out().await {
                        let _ = this.update(cx, |v, cx| {
                            v.notice =
                                "Could not sign out. Check your connection and retry.".into();
                            cx.notify()
                        });
                    }
                })
                .detach();
                return;
            }
            Nav::External(url) => {
                go(url);
                return;
            }
        }
        self.record_route(&id);
        cx.notify()
    }
    fn sync_accent(&self, w: &mut Window, cx: &mut Cx) {
        let value = appearance::hex_text(appearance::accent_source(look()));
        self.accent_hex
            .as_ref()
            .unwrap()
            .update(cx, |input, cx| input.set_value(value, w, cx));
    }
    pub fn customize(&mut self, change: appearance::Change, w: &mut Window, cx: &mut Cx) {
        use appearance::Change;
        self.notice.clear();
        let a = match change {
            Change::Tab(i) => {
                self.settings_tab = i;
                cx.notify();
                return;
            }
            Change::Apply(a) => a,
            Change::Hex => {
                let Some(accent) =
                    appearance::parse_hex(&self.accent_hex.as_ref().unwrap().read(cx).value())
                else {
                    self.notice = "Use six hex digits, for example #8EC5FC.".into();
                    cx.notify();
                    return;
                };
                look().with_accent(accent)
            }
            _ => return,
        };
        tokens::install(a, cx);
        self.sync_accent(w, cx);
        self.save("appearance", &serde_json::to_string(&a).unwrap(), cx);
        w.refresh();
    }
    pub fn save(&mut self, key: &str, value: &str, cx: &mut Cx) {
        if !preference(key, value) {
            self.notice = "Browser storage is unavailable. Changes apply only until reload.".into()
        }
        cx.notify()
    }
    fn sidebar(&self, cx: &Cx) -> Stateful<Div> {
        let current = if self.page == PathMap {
            Paths
        } else if self.page == Lessons {
            Courses
        } else {
            self.page
        };

        desk::navigation(
            desk::SECTIONS.iter().position(|(p, _)| *p == current),
            desk::SECTIONS.iter().map(|&(p, route)| {
                let label = desk::section_label(route);
                (label, tap(cx, label, to(p)))
            }),
        )
        .when(
            !self.paths.is_empty() && desk::docked() && viewport().height >= 780.,
            |panel| {
                let (n, all) = self.stats.counts[self.path];
                panel.child(div().flex_1()).child(desk::current_path(
                    cx,
                    &self.paths[self.path].title,
                    n,
                    all,
                    to(PathMap),
                ))
            },
        )
    }
    pub fn shell(&self, cx: &Cx) -> Div {
        let c = colors();
        let wide = desk::docked();
        let finder_open = self.finder.as_ref().is_some_and(|f| f.open);
        guide::begin_frame(finder_open || (self.drawer && !wide));
        let dock = wide && !self.collapsed;
        let small = viewport().width < 550.;
        let xp = self.stats.xp;
        let expanded = dock || !wide && self.drawer;
        let accessory =
            (!matches!(self.page, Guide | Settings) && !self.drawer && viewport().width >= 380.)
                .then(|| {
                    tap(cx, "Visit guide", to(Guide))
                        .flex_none()
                        .child(self.guide.actor(if small { 38. } else { 50. }, 0))
                        .into_any_element()
                });
        let header = header::Header {
            toggle: tap(
                cx,
                if expanded {
                    "Collapse sidebar"
                } else {
                    "Expand sidebar"
                },
                Act::Nav(Nav::Toggle),
            )
            .aria_expanded(expanded),
            search: tap(cx, "Find in Hall Pass", Act::Nav(Nav::Finder)),
            shortcut: None,
            home: to(Dashboard),
            accessory,
            settings: tap(cx, "Settings", to(Settings)),
            profile: to(Profile),
            profile_active: self.page == Profile,
            avatar: header::initials_avatar(
                self.progress["name"].as_str().unwrap_or_default(),
                header::avatar_side(),
            )
            .into_any_element(),
            xp,
            reduced_motion: self.progress["reduceMotion"] == true,
        }
        .render(cx);
        let body = Viewport::with_sidebar(if dock { desk::OPEN } else { 0. }, || {
            let content = if self.page == Marketplace {
                self.market_page(cx)
            } else if self.page == Dashboard {
                self.dashboard(cx)
            } else {
                self.library(cx)
            };
            div()
                .id(("page", self.page as usize))
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_y_scroll()
                .when(self.page == Marketplace, |v| {
                    v.track_scroll(&self.market.scroll)
                })
                .when(
                    matches!(self.page, Paths | Courses | PathMap | Practice),
                    |page| page.track_scroll(&self.catalog_filters.scroll),
                )
                .child(
                    col()
                        .max_w(px(layout::CONTENT))
                        .mx_auto()
                        .px(px(viewport().gutter()))
                        .py(px(viewport().top()))
                        .gap(px(space::LG))
                        .child(content),
                )
        });
        col()
            .relative()
            .size_full()
            .bg(rgb(c.bg))
            .font_family(ty::SANS)
            .text_color(rgb(c.ink))
            .child(header)
            .when(self.page == Dashboard && !self.notice.is_empty(), |v| {
                v.child(
                    row()
                        .px(px(space::MD))
                        .gap(px(space::XS))
                        .bg(rgb(c.selected))
                        .child(
                            txt(self.notice.clone(), ty::CONTROL, c.ink)
                                .id("dashboard-notice")
                                .role(Role::Status)
                                .aria_label(self.notice.clone())
                                .flex_1()
                                .min_w_0(),
                        )
                        .child(button(
                            cx,
                            "Close",
                            "x",
                            Act::Nav(Nav::DismissNotice),
                            false,
                        )),
                )
            })
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .when(dock, |a| a.child(self.sidebar(cx)))
                    .child(body),
            )
            .child(self.status_bar(cx))
            .when(self.drawer && !wide, |r| {
                r.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(rgba(0x000000a0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|v, _, _, cx| {
                                v.drawer = false;
                                cx.notify()
                            }),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left_0()
                        .child(self.sidebar(cx)),
                )
            })
            .when(finder_open, |r| r.child(self.finder_panel(cx)))
    }
    fn dashboard(&self, cx: &Cx) -> Div {
        let (p, c) = (self.path, self.course);
        let path = &self.paths[p];
        let course = &path.courses[c];
        let stage = self.active_stage();
        let pos = (p, c, self.lesson);
        let lesson = course.lessons().nth(self.lesson).expect("current lesson");
        let started = self.progress["last"]
            .as_str()
            .and_then(|id| self.locate(id))
            .is_some_and(|(previous, ..)| previous == p)
            || path
                .courses
                .iter()
                .flat_map(|course| course.lessons())
                .any(|step| {
                    self.stats.done(step)
                        || self.progress["queue"][&step.id]["started"] == true
                        || self.progress["queue"][&step.id]["missed"] == true
                });
        let retry =
            !self.stats.done(lesson) && self.progress["queue"][&lesson.id]["missed"] == true;
        dashboard::Dashboard {
            path_title: &path.title,
            path_id: &path.id,
            course: c,
            at: self.lesson,
            lessons: course
                .lessons()
                .map(|step| dashboard::Step {
                    id: &step.id,
                    title: &step.title,
                    done: self.stats.done(step),
                    xp: step.xp,
                })
                .collect(),
            chapters: dashboard::chapters(
                course
                    .chapters
                    .iter()
                    .map(|v| (v.title.as_str(), v.lessons.len())),
            ),
            courses: path
                .courses
                .iter()
                .enumerate()
                .map(|(index, v)| dashboard::CourseRow {
                    id: &v.id,
                    title: &v.title,
                    section: &v.section,
                    project: v.project,
                    done: v.lessons().filter(|l| self.stats.done(l)).count(),
                    total: v.lessons().count(),
                    syllabus: Act::Nav(Nav::Course(index)),
                })
                .collect(),
            started,
            retry,
            stage,
            warmup: stage.map(|(index, ..)| self.plan_warmup(index, pos, cx)),
            bridge_open: stage.is_some() && self.preview_open(pos),
            landmark: None,
            reduce_motion: self.progress["reduceMotion"] == true,
            overview_tab: self.overview_tab,
            overview: |index| Act::Nav(Nav::Overview(index)),
            plan: to(Plan),
            paths: to(Paths),
            map: to(PathMap),
            awards: to(Achievements),
            open: &|i| Act::Nav(Nav::Open((p, c, i))),
            prerequisite: &|i| self.dashboard_prerequisite((p, c, i)),
            week: &|two| self.dashboard_week(cx, two),
            journey: &|| self.rewards(cx),
        }
        .render(cx)
    }

    fn rewards(&self, cx: &Cx) -> Div {
        journey::panel(
            &self.stats.journey,
            self.guide.crew.selected.name(),
            self.guide.portrait(),
            &self.quest_plan(),
            |id| self.quest_target(id).map(|(l, act)| (l.title.clone(), act)),
            cx,
        )
    }
    fn library(&self, cx: &Cx) -> Div {
        let c = colors();
        let mut body = col()
            .gap(px(12.))
            .when(
                !matches!(
                    self.page,
                    Guide
                        | Practice
                        | Profile
                        | Plan
                        | Paths
                        | Courses
                        | PathMap
                        | Lessons
                        | Achievements
                        | Certificates
                ),
                |a| a.child(title(self.page.name(), ty::PAGE)),
            )
            .when(!self.notice.is_empty(), |a| {
                a.child(
                    txt(self.notice.clone(), ty::BODY, c.xp())
                        .id("workspace-notice")
                        .role(Role::Status)
                        .aria_label(self.notice.clone()),
                )
            });
        let line = |label: String, detail: String, action: Option<Act>, symbol: &str| {
            let enabled = action.is_some();
            let item = match action {
                Some(a) => tap(cx, label.clone(), a),
                None => div().id(("locked", next_id())),
            };
            surface(item, Level::Panel)
                .flex()
                .items_center()
                .gap(px(14.))
                .p(px(16.))
                .rounded(px(radius::CONTROL))
                .when(enabled, |a| a.hover(|h| h.bg(rgb(c.hover))))
                .child(icon(symbol, 19, c.soft))
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(5.))
                        .child(title(label, ty::BODY))
                        .child(txt(detail, ty::CONTROL, c.soft)),
                )
                .when(enabled, |a| a.child(icon("chevron-right", 16, c.soft)))
        };
        let out = |u| Act::Nav(Nav::External(u));
        match self.page {
            Marketplace => unreachable!(),
            Paths | PathMap | Courses | Lessons => body = body.child(self.catalog(cx)),
            Practice => body = body.child(self.practice_queue(cx)),
            Settings => {
                body = body
                    .child(self.profile_goal(cx))
                    .child(rule())
                    .child(
                        row().flex_wrap().gap(px(space::XS)).children(
                            ["Colors", "Type & layout", "Workspace", "Dashboard", "Guide"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, label)| {
                                    chip(
                                        cx,
                                        label,
                                        self.settings_tab == i,
                                        Act::Settings(appearance::Change::Tab(i)),
                                    )
                                }),
                        ),
                    )
                    .child(match self.settings_tab {
                        1 => appearance::controls::typography_panel(self.large, cx),
                        2 => col()
                            .gap(px(space::MD))
                            .child(title("Workspace", ty::SECTION))
                            .child(appearance::controls::workspace_layout(cx)),
                        3 => appearance::controls::home_panel(cx),
                        4 => col()
                            .gap(px(space::MD))
                            .child(
                                row()
                                    .justify_between()
                                    .child(title("Your guide", ty::CARD_TITLE))
                                    .child(link(cx, "Open guide", to(Guide))),
                            )
                            .child(self.guide.preferences(cx)),
                        _ => appearance::controls::palette_panel(
                            self.accent_hex.as_ref().unwrap(),
                            cx,
                        ),
                    })
                    .child(rule())
                    .child(line(
                        "Account preferences".into(),
                        "Display name, profile photo and focus timer".into(),
                        Some(out("/settings")),
                        "settings",
                    ));
            }
            Profile => {
                body = body
                    .child(self.profile_identity(cx))
                    .child(self.profile_goal(cx))
                    .child(self.dashboard_week(cx, false))
                    .child(self.profile_activity(cx))
                    .child(line(
                        "Sign out".into(),
                        format!(
                            "{} · Sync your practice before signing out.",
                            self.progress["providerLabel"]
                                .as_str()
                                .unwrap_or("Hall Pass")
                        ),
                        Some(Act::Nav(Nav::SignOut)),
                        "arrow-right",
                    ))
                    .child(line(
                        "Account".into(),
                        "Manage your profile or sign out".into(),
                        Some(out("/profile")),
                        "user",
                    ))
                    .child(line(
                        "Preferences".into(),
                        "Appearance and study settings".into(),
                        Some(to(Settings)),
                        "settings",
                    ));
            }
            Plan => body = body.child(self.study_plan(cx)),
            Guide => body = body.child(self.guide_page(cx)),
            Achievements | Certificates => {
                body = body.child(
                    award_view::Awards {
                        collection: &self.stats.journey.medals,
                        xp: self.stats.xp,
                        count: self.progress["certificates"].as_u64().unwrap_or(0) as usize,
                        certs: self.page == Certificates,
                        profile: to(Profile),
                        awards: to(Achievements),
                        certificates: to(Certificates),
                    }
                    .render(
                        cx,
                        || self.rewards(cx),
                        |list| {
                            let mut list = list.child(line(
                                "View and print certificates".into(),
                                "Preview a certificate or save an earned copy as a PDF.".into(),
                                Some(out("/certificates")),
                                "award",
                            ));
                            for (i, m) in
                                self.paths.iter().enumerate().filter(|(_, m)| m.certificate)
                            {
                                let (n, total) = self.stats.counts[i];
                                list = list.child(award_view::progress(
                                    cx,
                                    &m.title,
                                    n,
                                    total,
                                    Act::Nav(Nav::Path(i)),
                                ));
                            }
                            list
                        },
                    ),
                );
            }
            Dashboard => unreachable!(),
        }
        body
    }
}
