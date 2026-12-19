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
const PAGES: [(Page, &str); 12] = [
    (Dashboard, "Dashboard"),
    (Plan, "Study plan"),
    (Paths, "Paths"),
    (Courses, "Courses"),
    (Guide, "Guide"),
    (Marketplace, "Marketplace"),
    (Achievements, "Achievements"),
    (Certificates, "Certificates"),
    (Search, "Search"),
    (Settings, "Settings"),
    (Profile, "Profile"),
    (Lessons, "Lessons"),
];
impl Page {
    fn name(self) -> &'static str {
        PAGES[self as usize].1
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
    fn lessons(&self) -> impl Iterator<Item = &Lesson> {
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
    fn available(&self, (p, c, i): Position) -> bool {
        self.front[p].is_none_or(|f| (c, i) <= f)
    }
    fn lessons_passed(&self) -> usize {
        self.journey.medals.tracks[0].count
    }
    fn done(&self, l: &Lesson) -> bool {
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
        self.collapsed = self.progress["collapsed"] == true;
        self.path = self.progress["path"]
            .as_str()
            .and_then(|s| self.paths.iter().position(|p| p.slug == s))
            .or_else(|| self.locate(self.progress["last"].as_str()?).map(|t| t.0))
            .unwrap_or(0);
        self.resume();
    }
    fn resume(&mut self) {
        (self.course, self.lesson) = self.stats.front[self.path].unwrap_or((0, 0))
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
        self.page = PAGES
            .iter()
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
            && let Some(pos) = self.locate(id).filter(|p| self.stats.available(*p))
        {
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
            Nav::Toggle => {
                if viewport().width >= 950. {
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
                self.path = p;
                self.resume();
                self.page = Dashboard
            }
            Nav::Course(c) => {
                self.course = c;
                self.page = Lessons
            }
            Nav::Open(pos) => {
                if !self.stats.available(pos) {
                    return;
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
            Some(current as usize),
            PAGES[..8]
                .iter()
                .map(|&(p, label)| (label, tap(cx, label, to(p)))),
        )
        .when(viewport().height >= 765., |panel| {
            panel.child(div().flex_1()).child(
                surface(tap(cx, "Change path", to(Paths)), Level::Well)
                    .flex()
                    .flex_col()
                    .rounded(px(radius::CARD))
                    .overflow_hidden()
                    .hover(|h| h.bg(rgb(colors().hover)))
                    .child(sidebar_art::scene())
                    .child(
                        col()
                            .p(px(12.))
                            .gap(px(6.))
                            .child(title(self.paths[self.path].title.clone(), ty::CONTROL))
                            .child(txt(
                                format!("{n} of {all} lessons"),
                                ty::META,
                                colors().soft,
                            ))
                            .child(bar(n, all, true)),
                    ),
            )
        })
    }
    pub fn shell(&self, cx: &Cx) -> Div {
        let c = colors();
        let wide = viewport().width >= 950.;
        guide::begin_frame(self.drawer && !wide);
        let dock = wide && !self.collapsed;
        let small = viewport().width < 550.;
        let xp = self.stats.xp;
        let tool = |label: &'static str, symbol: &str, act: Act| {
            tap(cx, label, act)
                .flex()
                .items_center()
                .justify_center()
                .size(px(38.))
                .rounded_full()
                .hover(|h| h.bg(rgb(c.hover)))
                .child(icon(symbol, 20, c.soft))
        };
        let header = row()
            .flex_none()
            .h(px(if small { 54. } else { 64. }))
            .gap(px(6.))
            .px(px(if small { 8. } else { 22. }))
            .bg(material::fill(Level::Frame))
            .border_b_1()
            .border_color(rgb(c.edge))
            .child(tool(
                "Toggle navigation",
                "panel-left",
                Act::Nav(Nav::Toggle),
            ))
            .child(tool("Search", "search", to(Search)))
            .child(
                tap(cx, "Dashboard", to(Dashboard))
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .ml(px(6.))
                    .child(artwork::brand(if small { 26. } else { 34. }))
                    .when(!small, |a| a.child(title("Hall Pass", ty::PAGE))),
            )
            .child(div().flex_1())
            .when(
                !matches!(self.page, Guide | Settings) && !self.drawer && viewport().width >= 380.,
                |bar| {
                    bar.child(
                        tap(cx, "Visit guide", to(Guide))
                            .flex_none()
                            .child(self.guide.actor(if small { 38. } else { 50. }, 0)),
                    )
                },
            )
            .child(tool("Settings", "settings", to(Settings)))
            .child(
                col()
                    .w(px(if small { 78. } else { 116. }))
                    .gap(px(4.))
                    .child(
                        row()
                            .justify_between()
                            .child(title(format!("Lv. {}", xp / 150 + 1), ty::META))
                            .child(txt(format!("{xp} XP"), ty::META, c.xp())),
                    )
                    .child(bar(xp % 150, 150, true)),
            )
            .child(
                tool("Profile", "user", to(Profile))
                    .bg(rgb(c.panel))
                    .border_1()
                    .border_color(rgb(c.edge)),
            );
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
                        format!("{} XP to level {}", 150 - xp % 150, xp / 150 + 2),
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
        let (p, c, i) = (self.path, self.course, self.lesson);
        let path = &self.paths[p];
        let course = &path.courses[c];
        let list = course.lessons().collect::<Vec<_>>();
        let lesson = list[i];
        let chapter = course
            .chapters
            .iter()
            .position(|h| h.lessons.iter().any(|l| l.id == lesson.id))
            .unwrap();
        let width = viewport().inner();
        let side = width >= 900.;
        let narrow = width < 620.;
        let area = if side {
            width - layout::SIDEBAR - space::MD
        } else {
            width
        };
        let done = self.stats.done(lesson);
        let (n, total) = self.stats.counts[p];
        let stage = plan::PLAN
            .iter()
            .enumerate()
            .find(|(_, stage)| matches_stage(stage, path, course));
        let label = if done {
            "Review lesson"
        } else if n == 0 {
            "Start learning"
        } else {
            "Continue learning"
        };
        let lead = LessonHeading {
            path: &path.title,
            lesson: &lesson.title,
            chapter_number: chapter + 1,
            chapter: &course.chapters[chapter].title,
            at: i,
            total: list.len(),
            area,
        }
        .render(
            Some(icon("book-open", mark::SMALL, colors().soft).into_any_element()),
            button(
                cx,
                label,
                "arrow-right",
                Act::Nav(Nav::Open((p, c, i))),
                true,
            )
            .h(px(layout::ACTIVE_NODE))
            .px(px(space::XL)),
            tag(
                if done { "circle-check" } else { "sparkles" },
                if done {
                    "Completed".into()
                } else {
                    format!("+{} XP", lesson.xp)
                },
                if done { colors().green } else { colors().xp() },
            ),
        );
        let dial = (area >= 580.).then(|| {
            orbit::dial(
                (area * 0.39).max(170.),
                list.iter().map(|l| self.stats.done(l)).collect(),
                i,
                true,
            )
        });
        let first = i.saturating_sub(2).min(list.len().saturating_sub(5));
        let steps = list.iter().enumerate().skip(first).take(5).map(|(j, l)| {
            (
                j,
                l.title.as_str(),
                self.stats.done(l),
                j > 0 && self.stats.done(list[j - 1]),
                self.stats
                    .available((p, c, j))
                    .then_some(Act::Nav(Nav::Open((p, c, j)))),
            )
        });
        let hero = desk::active_lesson(cx, lead, dial, side, narrow, i, steps).child(
            row()
                .pt(px(12.))
                .border_t_1()
                .border_color(rgb(colors().edge))
                .child(
                    txt(
                        format!("{n} of {total} lessons passed"),
                        ty::CONTROL,
                        colors().soft,
                    )
                    .flex_1(),
                )
                .child(link(cx, "Switch path", to(Paths))),
        );
        let intro = col()
            .min_w_0()
            .flex_1()
            .gap(px(6.))
            .child(cap(stage.map_or_else(
                || path.title.to_uppercase(),
                |(j, _)| format!("CS & AI     /     STAGE {} OF {}", j + 1, plan::PLAN.len()),
            )))
            .child(title(
                stage.map_or(&path.title[..], |(_, s)| s.title).to_string(),
                if narrow { ty::SECTION } else { ty::PAGE },
            ));
        let top = row().gap(px(space::MD)).child(intro).when(!narrow, |r| {
            r.child(button(cx, "Study plan", "route", to(Plan), false))
        });
        let mut grid = col().gap(px(10.));
        let mut start = 0;
        for group in course.chapters.chunks(viewport().columns(260., 3)) {
            let mut line = div().flex().gap(px(10.));
            for h in group {
                let count = h.lessons.iter().filter(|l| self.stats.done(l)).count();
                let at = if std::ptr::eq(h, &course.chapters[chapter]) {
                    i
                } else {
                    start
                };
                let locked = !self.stats.available((p, c, at));
                let tile = if locked {
                    div().id(("locked", start))
                } else {
                    tap(cx, h.title.clone(), Act::Nav(Nav::Open((p, c, at))))
                };
                line = line.child(
                    surface(
                        tile,
                        if at == i {
                            Level::Selected
                        } else {
                            Level::Panel
                        },
                    )
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .rounded(px(radius::CONTROL))
                    .p(px(16.))
                    .gap(px(10.))
                    .when(!locked, |t| t.hover(|s| s.bg(rgb(colors().hover))))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(icon(
                                if locked {
                                    "lock"
                                } else if at == i {
                                    "play"
                                } else {
                                    "book-open"
                                },
                                14,
                                colors().soft,
                            ))
                            .child(cap(if locked {
                                "LOCKED"
                            } else if at == i {
                                "CURRENT"
                            } else {
                                "REVIEW"
                            }))
                            .child(div().flex_1())
                            .child(cap(format!("{count} / {}", h.lessons.len()))),
                    )
                    .child(title(h.title.clone(), ty::BODY).flex_1())
                    .child(bar(count, h.lessons.len(), true)),
                );
                start += h.lessons.len();
            }
            grid = grid.child(line)
        }
        col()
            .gap(px(space::LG))
            .child(top)
            .child(
                div()
                    .flex()
                    .gap(px(space::MD))
                    .child(hero)
                    .when(side, |a| a.child(self.week(cx).w(px(layout::SIDEBAR)))),
            )
            .child(
                row()
                    .gap(px(space::MD))
                    .child(tag("layers", "Chapters", colors().ink))
                    .child(link(cx, "Path overview", to(Courses)))
                    .when(width > 390., |r| {
                        r.child(link(cx, "Rewards", to(Achievements)))
                    }),
            )
            .child(
                surface(col(), Level::Tile)
                    .p(px(16.))
                    .rounded(px(radius::CARD))
                    .gap(px(space::MD))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                title(course.title.clone(), ty::CARD_TITLE)
                                    .min_w_0()
                                    .flex_1(),
                            )
                            .child(link(cx, "Syllabus", Act::Nav(Nav::Course(c)))),
                    )
                    .child(grid),
            )
            .when(!side, |a| a.child(self.week(cx)))
    }
    fn week(&self, cx: &Cx) -> Div {
        let days = self.progress["week"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let n = days.iter().filter(|d| **d == true).count();
        let goal = self.progress["goal"].as_u64().unwrap_or(0);
        let c = colors();
        surface(col(), Level::Panel)
            .rounded(px(radius::CARD))
            .p(px(18.))
            .gap(px(14.))
            .justify_between()
            .child(
                row()
                    .gap(px(8.))
                    .child(icon("flame", 24, c.xp()))
                    .child(title(
                        format!(
                            "{} day streak",
                            self.progress["streak"].as_u64().unwrap_or(0)
                        ),
                        ty::CARD_TITLE,
                    )),
            )
            .child(
                row()
                    .justify_between()
                    .child(txt(
                        if goal > 0 {
                            format!("{n} of {goal} study days")
                        } else {
                            format!("{n} days this week")
                        },
                        ty::CONTROL,
                        c.soft,
                    ))
                    .child(link(cx, "Set goal", to(Settings))),
            )
            .child(
                row().justify_between().children(
                    ["M", "T", "W", "T", "F", "S", "S"]
                        .iter()
                        .enumerate()
                        .map(|(i, t)| {
                            col().gap(px(7.)).items_center().child(cap(*t)).child(icon(
                                if days.get(i).is_some_and(|d| *d == true) {
                                    "circle-check"
                                } else {
                                    "circle"
                                },
                                18,
                                if days.get(i).is_some_and(|d| *d == true) {
                                    c.green
                                } else {
                                    c.strong_edge
                                },
                            ))
                        }),
                ),
            )
            .child(
                row()
                    .justify_between()
                    .child(txt("Lessons passed", ty::BODY, c.soft))
                    .child(title(self.stats.lessons_passed().to_string(), ty::BODY)),
            )
            .child(daily_stars(
                self.progress["dailyStars"].as_u64().unwrap_or(0) as usize,
            ))
            .child(link(cx, "View achievements", to(Achievements)))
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
                    .child(row().flex_wrap().gap(px(8.)).children((0..=7).map(|n| {
                        chip(
                            cx,
                            &match n {
                                0 => "None".to_owned(),
                                1 => "1 day".to_owned(),
                                _ => format!("{n} days"),
                            },
                            self.progress["goal"].as_u64().unwrap_or(0) == n as u64,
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
                    ))
                    .child(line(
                        "Standard dashboard".into(),
                        "Use HTML controls and the standard reader.".into(),
                        Some(out("/dashboard?classic=1")),
                        "panel-left",
                    ));
            }
            Profile => {
                body = body
                    .child(self.week(cx))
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
            Plan => {
                body=body.child(txt("A guided route through computer science and AI. Each stage builds on the last.",ty::BODY,c.soft));
                let mut blocked = false;
                for (j, stage) in plan::PLAN.iter().enumerate() {
                    let mut next = None;
                    let mut n = 0;
                    let mut total = 0;
                    for key in stage.sections.split_whitespace() {
                        for (a, m) in self.paths.iter().enumerate() {
                            for (b, unit) in m.courses.iter().enumerate() {
                                if !matches_unit(key, m, unit) {
                                    continue;
                                }
                                for (i, l) in unit.lessons().enumerate() {
                                    total += 1;
                                    if self.stats.done(l) {
                                        n += 1
                                    } else if next.is_none() {
                                        next = Some((a, b, i))
                                    }
                                }
                            }
                        }
                    }
                    let action = next
                        .filter(|&pos| !blocked && self.stats.available(pos))
                        .map(|pos| Act::Nav(Nav::Open(pos)));
                    body = body.child(line(
                        format!("{:02}    {}", j + 1, stage.title),
                        format!("{n} of {total} lessons   ·   {}", stage.checkpoint),
                        action,
                        if n == total {
                            "circle-check"
                        } else if blocked {
                            "lock"
                        } else {
                            "play"
                        },
                    ));
                    blocked |= n != total;
                }
            }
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
                            .child(self.week(cx));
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
                                "Follow the twelve stages of the CS & AI plan.".into(),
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
                    let plan = self.quest_plan();
                    body = body
                        .child(journey::panel(
                            j,
                            self.guide.crew.selected.name(),
                            self.guide.portrait(),
                            &plan,
                            |id| self.quest_target(id).map(|(l, act)| (l.title.clone(), act)),
                            cx,
                        ))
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
                        .child(self.week(cx))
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
fn matches_stage(stage: &plan::Stage, path: &Path, course: &Course) -> bool {
    stage
        .sections
        .split_whitespace()
        .any(|key| matches_unit(key, path, course))
}
fn matches_unit(key: &str, path: &Path, course: &Course) -> bool {
    let (slug, unit) = plan::selector(key);
    slug == path.slug && plan::covers(unit, &course.id)
}
