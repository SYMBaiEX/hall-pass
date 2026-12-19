// Browser navigation adapter. Only lesson metadata enters the shell. The reader
// requests a single lesson after the same access check as the HTML edition.
use super::*;
use std::collections::HashSet;
use wasm_bindgen::{JsValue, closure::Closure};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = hpHistory)]
    fn history(page: &str, slug: &str, course: usize, lesson: &str);
    #[wasm_bindgen(js_name = hpListen)]
    fn listen(callback: &JsValue, repaint: &JsValue);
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
    Courses,
    Guide,
    Marketplace,
    Achievements,
    Certificates,
    Search,
    Settings,
    Profile,
    Lessons,
}
use Page::*;
fn pages() -> impl Iterator<Item = (Page, &'static str)> {
    desk::SECTIONS.into_iter().chain([
        (Search, "Search"),
        (Settings, "Settings"),
        (Profile, "Profile"),
        (Lessons, "Lessons"),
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
    Toggle,
    Path(usize),
    Course(usize),
    Open(Position),
    Overview(usize),
    Warmup(Position),
    PlanHint,
    Theme(appearance::Scheme),
    Topic(usize),
    ToggleVoice,
    Crew(guide::Crew),
    Goal(usize),
    Large(bool),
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
    front: Vec<Option<(usize, usize)>>,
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
        for path in paths {
            let mut front = None;
            let (mut n, mut total) = (0, 0);
            for (c, course) in path.courses.iter().enumerate() {
                for (i, l) in course.lessons().enumerate() {
                    total += 1;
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
            let (c, i) = self.stats.front[p]?;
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
        self.paths.iter().enumerate().find_map(|(p, path)| {
            path.courses.iter().enumerate().find_map(|(c, course)| {
                course.lessons().position(|l| l.id == id).map(|i| (p, c, i))
            })
        })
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
    fn resume(&mut self) {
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
        guide::stop_speech();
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
        if let Some(p) = self.paths.iter().position(|path| path.slug == slug) {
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
            self.set_plan(self.in_plan());
            (self.path, self.course, self.lesson) = pos;
            self.open(id.to_string(), cx)
        }
        cx.notify()
    }
    pub fn init_shell(&mut self, w: &mut Window, cx: &mut Cx) {
        let field = cx.new(|cx| InputState::new(w, cx).placeholder("Search lessons by title…"));
        cx.subscribe(&field, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        self.finder = Some(field);
        let initial = self.progress["route"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        self.route(&initial, cx);
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        let cb = Closure::wrap(Box::new(move |s: String, state: String| {
            let _ = weak.update(&mut app, |v, cx| {
                if let Ok(progress) = serde_json::from_str(&state) {
                    v.progress = progress;
                    v.refresh();
                }
                v.route(&s, cx)
            });
        }) as Box<dyn FnMut(String, String)>);
        // Motion changes should only invalidate paint. Reloading a route would
        // reset a lesson in progress or move focus out of an active field.
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        let repaint = Closure::wrap(Box::new(move || {
            let _ = weak.update(&mut app, |_, cx| cx.notify());
        }) as Box<dyn FnMut()>);
        listen(cb.as_ref(), repaint.as_ref());
        repaint.forget();
        cb.forget();
    }
    pub fn leave_reader(&mut self, cx: &mut Cx) {
        if self.page != Lessons {
            self.resume()
        }
        self.record_route("");
        cx.notify()
    }
    pub fn next_lesson(&self) -> Option<Position> {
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
            &self.paths[self.path].slug,
            self.course,
            id,
        )
    }
    fn speak_topic(&self) {
        match self.guide.topic {
            0 => guide::speak(self.quest_plan().suggestion.hint),
            1 => guide::speak(&format!("{} lessons passed", self.stats.lessons_passed())),
            _ => guide::speak("Try something different"),
        }
    }
    pub fn navigate(&mut self, nav: Nav, w: &mut Window, cx: &mut Cx) {
        if !matches!(nav, Nav::ToggleVoice) {
            guide::stop_speech();
        }
        self.notice.clear();
        let mut id = String::new();
        self.drawer = false;
        match nav {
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
            Nav::To(Marketplace) => return go("/curriculum?marketplace=1"),
            Nav::To(page) => {
                self.page = page;
                self.resume();
                if page == Guide {
                    self.speak_topic();
                }
                if page == Search {
                    self.finder
                        .as_ref()
                        .unwrap()
                        .update(cx, |f, cx| w.focus(&f.focus_handle(cx), cx))
                }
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
                if !self.can_open(pos) {
                    return;
                }
                self.set_plan(self.in_plan());
                (self.path, self.course, self.lesson) = pos;
                id = self.paths[self.path].courses[self.course]
                    .lessons()
                    .nth(self.lesson)
                    .unwrap()
                    .id
                    .clone();
                self.open(id.clone(), cx)
            }
            Nav::Topic(i) => {
                self.guide.topic = i;
                self.speak_topic();
                cx.notify();
                return;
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
            Nav::Large(large) => {
                self.large = large;
                self.save("large", if large { "1" } else { "0" }, cx);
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
            Nav::Theme(scheme) => {
                tokens::install(appearance::Appearance { scheme, ..look() }, cx);
                self.save(
                    "scheme",
                    serde_json::to_value(scheme).unwrap().as_str().unwrap(),
                    cx,
                );
                cx.notify();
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
    fn save(&mut self, key: &str, value: &str, cx: &mut Cx) {
        if !preference(key, value) {
            self.notice = "Browser storage is unavailable. Changes apply only until reload.".into()
        }
        cx.notify()
    }
    fn sidebar(&self, cx: &Cx) -> Stateful<Div> {
        let current = if self.page == Lessons {
            Courses
        } else {
            self.page
        };
        let (n, all) = self.stats.counts[self.path];
        desk::navigation(
            desk::SECTIONS.iter().position(|(p, _)| *p == current),
            desk::SECTIONS
                .iter()
                .map(|&(p, label)| (label, tap(cx, label, to(p)))),
        )
        .when(desk::docked() && viewport().height >= 780., |panel| {
            panel.child(div().flex_1()).child(desk::current_path(
                cx,
                &self.paths[self.path].title,
                n,
                all,
                to(Courses),
            ))
        })
    }
    pub fn shell(&self, cx: &Cx) -> Div {
        let c = colors();
        let wide = desk::docked();
        guide::begin_frame(self.drawer && !wide);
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
            search: tap(cx, "Find in Hall Pass", to(Search)),
            shortcut: None,
            home: to(Dashboard),
            accessory,
            settings: tap(cx, "Settings", to(Settings)),
            profile: to(Profile),
            profile_active: self.page == Profile,
            avatar: div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(if small { 34. } else { mark::USER }))
                .child(icon("user", mark::LARGE, c.soft))
                .into_any_element(),
            xp,
            reduced_motion: self.progress["reduceMotion"] == true,
        }
        .render(cx);
        let body = Viewport::with_sidebar(if dock { desk::OPEN } else { 0. }, || {
            let content = if self.page == Dashboard {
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
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .when(dock, |a| a.child(self.sidebar(cx)))
                    .child(body),
            )
            .child(
                row()
                    .flex_none()
                    .h(px(42.))
                    .px(px(18.))
                    .gap(px(12.))
                    .border_t_1()
                    .border_color(rgb(c.edge))
                    .bg(material::fill(Level::Frame))
                    .child(link(cx, "Mac app", Act::Nav(Nav::External("/desktop"))))
                    .child(div().flex_1())
                    .when(!small, |r| {
                        r.child(tag(
                            "circle-check",
                            format!("{} lessons passed", self.stats.lessons_passed()),
                            c.soft,
                        ))
                    })
                    .child(tag(
                        "zap",
                        format!(
                            "{} XP to level {}",
                            achievements::XP_PER_LEVEL - xp % achievements::XP_PER_LEVEL,
                            achievements::level_for_xp(xp) + 1
                        ),
                        c.xp(),
                    )),
            )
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
    }
    fn dashboard(&self, cx: &Cx) -> Div {
        let (p, c) = (self.path, self.course);
        let path = &self.paths[p];
        let course = &path.courses[c];
        let stage = self.active_stage();
        let pos = (p, c, self.lesson);
        dashboard::Dashboard {
            path_title: &path.title,
            path_id: &path.id,
            course: c,
            at: self.lesson,
            lessons: course
                .lessons()
                .map(|step| dashboard::Step {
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
            started: self.progress["last"]
                .as_str()
                .and_then(|s| self.locate(s))
                .is_some(),
            stage,
            warmup: stage.map(|(index, ..)| self.plan_warmup(index, pos, cx)),
            bridge_open: stage.is_some() && self.preview_open(pos),
            landmark: None,
            reduce_motion: self.progress["reduceMotion"] == true,
            overview_tab: self.overview_tab,
            overview: |index| Act::Nav(Nav::Overview(index)),
            plan: to(Plan),
            paths: to(Paths),
            map: to(Courses),
            awards: to(Achievements),
            open: &|i| Act::Nav(Nav::Open((p, c, i))),
            available: &|i, _| self.can_open((p, c, i)),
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
        let p = self.path;
        let path = &self.paths[p];
        let course = &path.courses[self.course];
        let heading = match self.page {
            Lessons => course.title.clone(),
            Courses => path.title.clone(),
            Profile => self.progress["name"]
                .as_str()
                .unwrap_or("Profile")
                .to_string(),
            page => page.name().to_string(),
        };
        let mut body = col()
            .gap(px(12.))
            .when(self.page != Guide, |a| a.child(title(heading, ty::PAGE)))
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
            Paths | Marketplace => {
                if self.page == Marketplace {
                    body = body.child(link(
                        cx,
                        "Browse and install paths",
                        out("/curriculum?marketplace=1"),
                    ))
                }
                let cols = viewport().columns(330., 2);
                for (j, chunk) in self.paths.chunks(cols).enumerate() {
                    let mut r = div().flex().gap(px(12.));
                    for (k, m) in chunk.iter().enumerate() {
                        let i = j * cols + k;
                        let (n, total) = self.stats.counts[i];
                        r = r.child(
                            surface(
                                tap(cx, m.title.clone(), Act::Nav(Nav::Path(i))),
                                if i == p {
                                    Level::Selected
                                } else {
                                    Level::Panel
                                },
                            )
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .p(px(20.))
                            .rounded(px(radius::CARD))
                            .gap(px(12.))
                            .hover(|h| h.bg(rgb(c.hover)))
                            .child(
                                row()
                                    .justify_between()
                                    .child(artwork::subject(&m.id, 94.))
                                    .child(icon("arrow-right", 20, c.soft)),
                            )
                            .child(title(m.title.clone(), ty::SECTION))
                            .child(txt(m.description.clone(), ty::BODY, c.soft).flex_1())
                            .child(cap(format!(
                                "{} COURSES   /   {n} OF {total} LESSONS",
                                m.courses.len()
                            )))
                            .child(bar(n, total, true)),
                        );
                    }
                    body = body.child(r)
                }
            }
            Courses => {
                body = body.child(link(cx, "Switch path", to(Paths)));
                for (j, unit) in path.courses.iter().enumerate() {
                    let n = unit.lessons().filter(|l| self.stats.done(l)).count();
                    let locked = !self.stats.available((p, j, 0));
                    body = body.child(line(
                        format!("{:02}    {}", j + 1, unit.title),
                        format!(
                            "{n} of {} lessons{}",
                            unit.lessons().count(),
                            if locked {
                                "   ·   Finish the previous courses first"
                            } else {
                                ""
                            }
                        ),
                        Some(Act::Nav(Nav::Course(j))),
                        if locked { "lock" } else { "book-open" },
                    ))
                }
            }
            Lessons => {
                body = body.child(link(cx, "All courses", to(Courses)));
                let mut i = 0;
                for chapter in &course.chapters {
                    body =
                        body.child(title(chapter.title.clone(), ty::CARD_TITLE).mt(px(space::MD)));
                    for l in &chapter.lessons {
                        let done = self.stats.done(l);
                        let pos = (p, self.course, i);
                        let locked = !self.stats.available(pos);
                        body = body.child(line(
                            l.title.clone(),
                            if locked {
                                "Finish earlier lessons to unlock".into()
                            } else if done {
                                "Review".into()
                            } else {
                                format!("Next lesson   ·   +{} XP", l.xp)
                            },
                            (!locked).then_some(Act::Nav(Nav::Open(pos))),
                            if locked {
                                "lock"
                            } else if done {
                                "circle-check"
                            } else {
                                "play"
                            },
                        ));
                        i += 1
                    }
                }
            }
            Search => {
                let input = self.finder.as_ref().unwrap();
                let q = input.read(cx).value().trim().to_lowercase();
                body = body.child(Input::new(input).aria_label("Find lessons"));
                let mut hits = 0;
                'search: for (a, m) in self.paths.iter().enumerate() {
                    for (b, unit) in m.courses.iter().enumerate() {
                        for (i, l) in unit.lessons().enumerate() {
                            if !l.title.to_lowercase().contains(&q) {
                                continue;
                            }
                            let pos = (a, b, i);
                            let locked = !self.stats.available(pos);
                            body = body.child(line(
                                l.title.clone(),
                                format!(
                                    "{}   /   {}{}",
                                    m.title,
                                    unit.title,
                                    if locked { "   ·   Locked" } else { "" }
                                ),
                                (!locked).then_some(Act::Nav(Nav::Open(pos))),
                                if locked { "lock" } else { "book-open" },
                            ));
                            hits += 1;
                            if hits == 24 {
                                body = body.child(txt(
                                    "Refine your search to narrow these matches.",
                                    ty::BODY,
                                    c.soft,
                                ));
                                break 'search;
                            }
                        }
                    }
                }
                if hits == 0 {
                    body = body.child(txt(
                        "No lessons found. Try a shorter title.",
                        ty::BODY,
                        c.soft,
                    ))
                }
            }
            Settings => {
                body = body
                    .child(title("Appearance", ty::SECTION))
                    .child(row().flex_wrap().gap(px(8.)).children(
                        appearance::Scheme::ALL.map(|s| {
                            chip(cx, s.label(), s == look().scheme, Act::Nav(Nav::Theme(s)))
                        }),
                    ))
                    .child(title("Weekly study goal", ty::CARD_TITLE).mt(px(14.)))
                    .child(row().flex_wrap().gap(px(8.)).children((1..=7).map(|n| {
                        chip(
                            cx,
                            &match n {
                                1 => "1 day".to_owned(),
                                _ => format!("{n} days"),
                            },
                            self.progress["goal"].as_u64().unwrap_or(3) == n as u64,
                            Act::Nav(Nav::Goal(n)),
                        )
                    })))
                    .child(title("Lesson text", ty::CARD_TITLE).mt(px(14.)))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(chip(
                                cx,
                                "Standard",
                                !self.large,
                                Act::Nav(Nav::Large(false)),
                            ))
                            .child(chip(cx, "Large", self.large, Act::Nav(Nav::Large(true)))),
                    )
                    .child(
                        row()
                            .justify_between()
                            .mt(px(14.))
                            .child(title("Your guide", ty::CARD_TITLE))
                            .child(link(cx, "Open guide", to(Guide))),
                    )
                    .child(self.guide.preferences(cx))
                    .child(line(
                        "Account preferences".into(),
                        "Display name, profile photo and focus timer".into(),
                        Some(out("/settings")),
                        "settings",
                    ));
            }
            Profile => {
                body = body
                    .child(self.dashboard_week(cx, false))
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
            Guide => {
                let mut answer = col().gap(px(14.));
                match self.guide.topic {
                    0 => {
                        let step = self.quest_plan().suggestion;
                        answer = answer
                            .child(title("What should I study next?", ty::SECTION))
                            .child(txt(step.hint, ty::BODY, c.soft));
                        if let Some((l, action)) =
                            step.id.as_deref().and_then(|id| self.quest_target(id))
                        {
                            answer = answer.child(line(
                                l.title.clone(),
                                step.label.into(),
                                Some(action),
                                "play",
                            ));
                        } else if let Some((c, i)) = self.stats.front[p] {
                            let l = path.courses[c].lessons().nth(i).unwrap();
                            answer = answer.child(line(
                                l.title.clone(),
                                "Continue your path".into(),
                                Some(Act::Nav(Nav::Open((p, c, i)))),
                                "play",
                            ));
                        }
                        answer = answer.child(link(cx, "View all paths", to(Paths)));
                    }
                    1 => {
                        answer = answer
                            .child(title(
                                format!("{} lessons passed", self.stats.lessons_passed()),
                                ty::SECTION,
                            ))
                            .child(self.dashboard_week(cx, false));
                    }
                    _ => {
                        answer = answer
                            .child(title("Try something different", ty::SECTION))
                            .child(line(
                                "Find a topic".into(),
                                "Search your library and revisit earlier lessons.".into(),
                                Some(to(Search)),
                                "search",
                            ))
                            .child(line(
                                "Plan my studies".into(),
                                "Follow the stages for your installed paths.".into(),
                                Some(to(Plan)),
                                "route",
                            ))
                    }
                }
                answer = answer.child(link(
                    cx,
                    &format!("Chat with {} on Mac", self.guide.crew.selected.name()),
                    out("/desktop"),
                ));
                body = body.child(self.guide.show(cx, answer)).child(link(
                    cx,
                    &format!(
                        "Rank {}  ·  {}  ·  View quests",
                        self.stats.journey.rank + 1,
                        self.stats.journey.current().name
                    ),
                    to(Achievements),
                ))
            }
            Achievements | Certificates => {
                if self.page == Certificates {
                    body = body
                        .child(txt(
                            "Pass every exercise in an eligible path. Sync your practice to the same profile on Mac to save a PDF.",
                            ty::BODY,
                            c.soft,
                        ))
                        .child(txt(
                            "Certificates record self-reported practice. Verified assessments are separate.",
                            ty::BODY,
                            c.soft,
                        ))
                        .child(link(cx, "Preview a Mac certificate", out("/certificates")))
                } else {
                    let j = &self.stats.journey;
                    body = body
                        .child(self.rewards(cx))
                        .child(
                            row()
                                .flex_wrap()
                                .gap(px(space::MD))
                                .child(title(
                                    format!(
                                        "{} / {} medals earned",
                                        j.medals.earned(),
                                        j.medals.total()
                                    ),
                                    ty::SECTION,
                                ))
                                .child(txt(
                                    "Select a medal to see how to earn it.",
                                    ty::CONTROL,
                                    c.soft,
                                ))
                                .child(link(cx, "Visit guide", to(Guide))),
                        )
                        .child(medals::grid(&j.medals))
                        .child(self.dashboard_week(cx, false))
                        .child(title("Path progress", ty::SECTION));
                }
                for (i, m) in self.paths.iter().enumerate() {
                    let (n, total) = self.stats.counts[i];
                    let courses = m
                        .courses
                        .iter()
                        .filter(|u| u.lessons().all(|l| self.stats.done(l)))
                        .count();
                    body = body.child(line(
                        m.title.clone(),
                        format!("{n} of {total} lessons   ·   {courses} courses complete"),
                        Some(Act::Nav(Nav::Path(i))),
                        if n == total { "trophy" } else { "target" },
                    ))
                }
            }
            Dashboard => unreachable!(),
        }
        body
    }
}
