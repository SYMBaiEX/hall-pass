use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Editor, EditorState, Input, InputEvent, InputState, Textarea, TextareaState},
};
use hall_pass::{grade::*, registry::*, *};
use std::{borrow::Cow, sync::Arc, time::Duration};
mod appearance;
mod tokens;
#[cfg(target_os = "macos")]
mod updates;
mod viewport;
mod wisp;
use gpui_component::scroll::ScrollableElement;
use tokens::{color::*, colors, effect, layout, look, mark, radius, space, ty};
use viewport::{Viewport, viewport};
mod ambient;
mod artwork;
mod components;
mod insignia;
mod material;
use material::Level;
mod desk;
mod orbit;
mod shared;
mod surfaces;
use components::*;
mod chrome;
mod header;
use chrome::stone;
mod actions;
mod awards;
mod celebration;
mod cloud;
mod dashboard;
mod dashboard_native;
mod dashboard_week;
mod discovery;
mod exercise;
mod figure;
mod finder;
mod journey;
mod lesson;
mod library;
mod market;
mod medals;
mod music;
mod narration;
mod navigation;
mod navigation_tokens;
mod notebook;
mod plugins;
mod portfolio;
mod profile;
mod profile_tokens;
mod reader;
mod sidebar;
mod sidebar_art;
#[cfg(feature = "visual-tests")]
mod smoke;
actions!(
    hall,
    [
        Quit,
        RunCheck,
        SubmitAnswer,
        OpenSettings,
        CloseSettings,
        ToggleSidebar,
        OpenFinder,
        FindHere,
        GoBack
    ]
);
pub fn run() {
    gpui_platform::application()
        .with_assets(gpui_kit_assets::AllAssets)
        .run(|cx| {
            gpui_component::init(cx);
            #[cfg(target_os = "macos")]
            ambient::sync_motion(cx);

            cx.text_system()
                .add_fonts(vec![
                    Cow::Borrowed(include_bytes!("../../Vendor/Alegreya/Alegreya.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Bold.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Italic.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Medium.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Regular.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-SemiBold.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/GeistMono/GeistMono-Bold.ttf")),
                    Cow::Borrowed(include_bytes!(
                        "../../Vendor/GeistMono/GeistMono-Medium.ttf"
                    )),
                    Cow::Borrowed(include_bytes!(
                        "../../Vendor/GeistMono/GeistMono-Regular.ttf"
                    )),
                    Cow::Borrowed(include_bytes!(
                        "../../Vendor/GeistMono/GeistMono-SemiBold.ttf"
                    )),
                ])
                .unwrap();
            cx.bind_keys([
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-,"
                    } else {
                        "ctrl-,"
                    },
                    OpenSettings,
                    None,
                ),
                KeyBinding::new("escape", CloseSettings, Some("Appearance")),
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-k"
                    } else {
                        "ctrl-k"
                    },
                    OpenFinder,
                    None,
                ),
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-f"
                    } else {
                        "ctrl-f"
                    },
                    FindHere,
                    Some("Browse"),
                ),
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-["
                    } else {
                        "alt-left"
                    },
                    GoBack,
                    None,
                ),
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-alt-s"
                    } else {
                        "ctrl-alt-s"
                    },
                    ToggleSidebar,
                    None,
                ),
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("ctrl-q", Quit, None),
            ]);
            let (run, submit) = if cfg!(target_os = "macos") {
                ("cmd-enter", "cmd-shift-enter")
            } else {
                ("ctrl-enter", "ctrl-shift-enter")
            };
            cx.bind_keys([
                KeyBinding::new(run, RunCheck, Some("Workspace")),
                KeyBinding::new(submit, SubmitAnswer, Some("Workspace")),
            ]);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            let screen = cx
                .primary_display()
                .map(|d| d.bounds().size)
                .unwrap_or(size(px(1440.), px(930.)));
            let bounds = Bounds::centered(
                None,
                size(
                    px(layout::WINDOW_WIDTH).min(screen.width - px(36.)),
                    px(layout::WINDOW_HEIGHT).min(screen.height - px(95.)),
                ),
                cx,
            );
            #[cfg(feature = "visual-tests")]
            let bounds = if std::env::var_os("HALL_PASS_COMPACT").is_some() {
                Bounds::centered(None, size(px(1030.), px(640.)), cx)
            } else {
                bounds
            };
            let opts = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(layout::MIN_WIDTH), px(layout::MIN_HEIGHT))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Hall Pass".into()),
                    appears_transparent: cfg!(target_os = "macos"),
                    traffic_light_position: Some(point(px(18.), px(25.))),
                }),
                ..Default::default()
            };
            cx.open_window(opts, |w, cx| {
                let ui = cx.new(|cx| Hall::new(w, cx));
                let stage = cx.new(|cx| ambient::Stage::new(ui, w, cx));
                cx.new(|cx| Root::new(stage, w, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
            #[cfg(target_os = "macos")]
            updates::start(cx);
        })
}
type Cx<'a> = Context<'a, Hall>;
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Page {
    Home,
    Paths,
    Plan,
    Map(String),
    Courses,
    Syllabus(String, String),
    Guide,
    Practice,
    Awards,
    Certificates,
    Profile,
    Shop,
    Study(String),
}
#[derive(Default)]
struct BrowseFilters {
    selection: discovery::Selection,
    query: String,
    filter: String,
    category: String,
    difficulty: String,
}

#[derive(Clone)]
enum Act {
    Chat(wisp::Choice),
    GuideDraft(String),
    ToggleSidebar,
    Music(music::Control),
    Settings(appearance::Change),
    Primer,
    ShowTask(bool),
    Bridge(usize),
    BridgeAnswer,
    Go(Page),
    QuestReview(String),
    ResumeStudy(String),
    Back,
    Finder,
    Pick(Page),
    SearchCourses(String),
    BrowsePath(String),
    ClearFilters,
    Kind(discovery::Kind),
    Status(discovery::Status),
    Results(usize),
    Filter(String),
    Category(String),
    Level(String),
    Input(String),
    Review(usize, bool),
    ExportPortfolio,
    ExportPractice,
    ImportPractice,
    WeeklyGoal(u8),
    Run(bool),
    ToggleGuide,
    GuideSection(usize),
    Notebook,
    AppendDraft,
    Reset,
    EditAnswer,
    Bookmark,
    Narrate,
    Hint,
    Notes,
    Solution,
    File(usize),
    Overview(usize),
    Large,
    Link(String),
    Refresh,
    Import,
    Template,
    Install(String),
    Details(String),
    OpenFolder,
    Remove(String),
    ConfirmRemove(String),
    Export(String),
    SaveAsset(String, bool),
    Dismiss,
    SaveName,
    Motion,
}
struct Visit {
    offset: Point<Pixels>,
    page: Page,
    queue: Vec<String>,
    practice: bool,
    plan: bool,
}
impl Page {
    fn browsable(&self) -> bool {
        matches!(
            self,
            Self::Courses | Self::Paths | Self::Map(_) | Self::Practice | Self::Shop
        )
    }
}

mod key_controls;
use key_controls::*;

struct Hall {
    chat: wisp::Chat,
    landmarks: wisp::Landmarks,
    settings: appearance::Settings,
    focus: FocusHandle,
    primer_open: Option<bool>,
    bridge: Option<usize>,
    answer_visible: bool,
    lib: Library,
    p: Profile,
    page: Page,
    trail: Vec<Visit>,
    scroll: ScrollHandle,

    index: discovery::Index,
    finder: finder::Finder,
    selection: discovery::Selection,
    last_query: String,
    catalog: Registry,
    msg: String,
    search: Entity<InputState>,
    name: Entity<InputState>,
    entry: Entity<InputState>,
    notes: Entity<TextareaState>,
    writing: Entity<TextareaState>,
    review: Vec<Option<bool>>,
    editor: Entity<EditorState>,
    report: Option<(Report, bool, u16)>,
    show_next_step: bool,
    celebration: Option<celebration::Celebration>,
    player: music::Player,
    plugins: plugins::Plugins,
    sidebar: sidebar::Sidebar,
    busy: bool,
    submitting: bool,
    refresh: bool,
    installing: Option<String>,
    expanded_listing: Option<String>,
    catalog_error: Option<String>,
    epoch: u64,
    tab: usize,
    overview_tab: usize,
    show_guide: bool,
    guide_sections: std::collections::BTreeSet<usize>,
    show_hint: bool,
    narration: narration::Narration,
    reading: Option<Task<()>>,
    speech_error: bool,
    show_notes: bool,
    show_solution: bool,
    show_task: bool,
    filter: String,
    category: String,
    difficulty: String,
    browsing: std::collections::HashMap<Page, BrowseFilters>,
    confirm: String,
    reset_focus: FocusHandle,
    read_error: bool,
    save_error: bool,
    cloud: cloud::CloudUi,
    draft_save: Option<Task<()>>,
    queue: Vec<String>,
    notebook: Option<notebook::Notebook>,
    notebook_subscription: Option<Subscription>,
    subscriptions: Vec<Subscription>,
    grain: Arc<Image>,
    sprite: Arc<RenderImage>,
}
impl Hall {
    fn new(w: &mut Window, cx: &mut Cx) -> Self {
        cx.on_release(|s, _| s.flush_draft()).detach();
        cx.on_app_quit(|s, _| {
            s.flush_draft();
            std::future::ready(())
        })
        .detach();
        #[cfg(feature = "visual-tests")]
        smoke::install_fixtures();
        let lib = Library::scan();
        let page = if lib.modules.is_empty() {
            Page::Shop
        } else {
            Page::Home
        };
        let record = Profile::load(&home().join("progress.json"));
        let msg = record
            .as_ref()
            .err()
            .map(|e| {
                format!("Could not read progress.json. Saving paused to preserve your file. {e}")
            })
            .unwrap_or_default();
        let read_error = record.is_err();
        let mut p = record.unwrap_or_default();
        // A new learner starts at the first prerequisite. A selected path
        // or any submission history always wins over this initial suggestion.
        if !read_error && p.active.is_empty() && p.history.is_empty() {
            p.in_plan = true;
        }
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search by name or topic…"));
        let name = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value(p.name.clone())
                .placeholder("Name on your certificate")
        });
        cx.subscribe(&search, |s, field, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                let text = field.read(cx).value().to_string();
                if s.last_query != text {
                    s.last_query = text;
                    s.reset_results();
                }
                cx.notify()
            }
        })
        .detach();
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let cloud = cloud::CloudUi::new(&p);
        let mut view = Self {
            landmarks: Default::default(),
            settings: appearance::Settings::new(w, cx),
            chat: wisp::Chat::new(w, cx),
            focus,
            primer_open: None,
            bridge: None,
            answer_visible: false,
            index: discovery::Index::new(&lib),
            lib,
            p,
            page,
            trail: vec![],
            scroll: ScrollHandle::new(),

            finder: finder::Finder::new(w, cx),
            selection: Default::default(),
            last_query: String::new(),
            msg,
            catalog: Registry::cached(),
            search,
            name,
            entry: cx.new(|cx| InputState::new(w, cx)),
            notes: cx.new(|cx| TextareaState::new(w, cx)),
            writing: cx.new(|cx| TextareaState::new(w, cx)),
            review: vec![],
            editor: cx.new(|cx| EditorState::new(w, cx)),
            report: None,
            show_next_step: false,
            celebration: None,
            player: music::Player::new(w, cx),
            plugins: plugins::Plugins::load(),
            sidebar: sidebar::Sidebar::new(cx),
            busy: false,
            submitting: false,
            refresh: false,
            installing: None,
            expanded_listing: None,
            catalog_error: None,
            epoch: 0,
            tab: 0,
            overview_tab: 0,
            show_guide: false,
            guide_sections: [0].into(),
            show_hint: false,
            narration: narration::Narration::default(),
            reading: None,
            speech_error: false,
            show_notes: false,
            show_solution: false,
            show_task: false,
            filter: String::new(),
            category: String::new(),
            difficulty: String::new(),
            browsing: Default::default(),
            confirm: String::new(),
            reset_focus: cx.focus_handle(),
            read_error,
            save_error: false,
            cloud,
            draft_save: None,
            queue: vec![],
            subscriptions: vec![],
            notebook: None,
            notebook_subscription: None,
            grain: stone(),
            sprite: chrome::sprites(),
        };
        view.bootstrap_cloud(w, cx);
        const REFRESH_INTERVAL: Duration = Duration::from_secs(15 * 60);
        let mut mark = stamp(&local());
        let linked = checkout().map(|path| path.join("catalog.json"));
        let uses_remote = linked.is_none();
        let modified = move || linked.as_ref()?.metadata().ok()?.modified().ok();
        let mut catalog_stamp = modified();
        let mut day = today();
        let mut next_sync = std::time::Instant::now();
        if uses_remote
            && !offline()
            && !view.catalog.entries.is_empty()
            && let Ok(modified) = Registry::cache().metadata().and_then(|m| m.modified())
            && let Ok(age) = modified.elapsed()
        {
            next_sync += REFRESH_INTERVAL.saturating_sub(age);
        }
        if uses_remote && !offline() && next_sync <= std::time::Instant::now() {
            next_sync += REFRESH_INTERVAL;
            view.sync(cx);
        } else if !uses_remote && view.catalog.entries.is_empty() {
            view.sync(cx);
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                #[cfg(target_os = "macos")]
                if this.update(cx, |_, cx| ambient::sync_motion(cx)).is_err() {
                    break;
                }
                let updated = modified();
                let due = uses_remote && !offline() && std::time::Instant::now() >= next_sync;
                if this
                    .update(cx, |s, cx| {
                        s.cloud_tick(cx);
                        if !s.refresh && (due || updated != catalog_stamp) {
                            next_sync = std::time::Instant::now() + REFRESH_INTERVAL;
                            catalog_stamp = updated;
                            s.sync(cx);
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
                let new = cx
                    .background_executor()
                    .spawn(async { stamp(&local()) })
                    .await;
                if new != mark {
                    let lib = cx
                        .background_executor()
                        .spawn(async { Library::scan() })
                        .await;
                    if this
                        .update(cx, |v, cx| {
                            if v.installing.is_none() {
                                mark = new;
                                v.replace(lib);
                                cx.notify()
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                } else if day != today() {
                    day = today();
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                } else if this.upgrade().is_none() {
                    break;
                }
            }
        })
        .detach();
        #[cfg(target_os = "macos")]
        view.resume_music_remote(w, cx);
        #[cfg(feature = "visual-tests")]
        if std::env::var_os("HALL_PASS_SMOKE").is_some() {
            smoke::start(w, cx)
        }
        view
    }
    // A bounded window, not a trailing debounce. Continuous typing still saves.
    fn schedule_draft(&mut self, cx: &mut Cx) {
        if self.draft_save.is_some() {
            return;
        }
        self.draft_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let _ = this.update(cx, |s, cx| {
                if !s.save() {
                    cx.notify();
                }
            });
        }));
    }

    fn flush_draft(&mut self) {
        if self.draft_save.is_some() {
            self.save();
        }
    }

    fn save(&mut self) -> bool {
        self.draft_save = None;
        if self.cloud.using_cloud() {
            return self.save_cloud_partition();
        }
        if self.read_error {
            if self.msg.is_empty() {
                self.msg = "Saving paused to preserve the unreadable progress.json file.".into();
            }
            return false;
        }
        match self.p.save(&home().join("progress.json")) {
            Ok(()) => {
                if self.save_error && self.msg.starts_with("Progress could not be saved") {
                    self.msg.clear();
                }
                self.save_error = false;
                self.mirror_local_save();
                true
            }
            Err(e) => {
                self.save_error = true;
                self.msg = format!("Progress could not be saved • {e}");
                false
            }
        }
    }
    fn replace(&mut self, new: Library) {
        if let Page::Study(key) = &self.page {
            let changed = match (self.lib.lookup(key), new.lookup(key)) {
                (Some((a, _, _, l)), Some((b, _, _, n))) => {
                    a.version != b.version
                        || serde_json::to_vec(l).ok() != serde_json::to_vec(n).ok()
                }
                _ => true,
            };
            if changed || new.prerequisite(&self.p, key, self.p.in_plan).is_some() {
                self.reset_workspace();
                self.p.end_practice();
                self.trail.clear();
                self.queue.clear();
                self.page = Page::Home;
                self.msg = "The open module changed. Resume from the dashboard.".into()
            }
        }
        // Installation changes the plan's visible stage numbering.
        self.bridge = None;
        self.answer_visible = false;
        self.index = discovery::Index::new(&new);
        self.lib = new;
    }
    fn reload(&mut self) {
        self.replace(Library::scan())
    }
    fn reset_workspace(&mut self) {
        self.reading = None;
        self.narration.stop();
        self.speech_error = false;
        self.primer_open = None;
        self.show_task = false;
        self.show_hint = false;
        self.show_notes = false;
        self.show_solution = false;
        self.tab = 0;
        self.review.clear();
        self.confirm.clear();
        self.report = None;
        self.celebration = None;
        self.epoch += 1;
        self.busy = false;
        self.submitting = false;
        self.subscriptions.clear();
        self.notebook = None;
        self.notebook_subscription = None;
    }
    fn blocked(&mut self, page: &Page, plan: bool, cx: &mut Cx) -> bool {
        if let Page::Study(key) = page
            && let Some((_, required)) = self.lib.prerequisite(&self.p, key, plan)
        {
            self.msg = format!("Locked · Complete “{}” first.", required.title);
            cx.notify();
            return true;
        }
        false
    }
    fn go(&mut self, page: Page, w: &mut Window, cx: &mut Cx) {
        if self.blocked(&page, self.p.in_plan, cx) {
            return;
        }
        if self.page == page {
            return;
        }
        self.flush_draft();
        // Share one search field, but keep each browser's filters for the session.
        if self.page.browsable() {
            self.browsing.insert(
                self.page.clone(),
                BrowseFilters {
                    selection: self.selection,
                    query: self.search.read(cx).value().to_string(),
                    filter: self.filter.clone(),
                    category: self.category.clone(),
                    difficulty: self.difficulty.clone(),
                },
            );
        }
        if page.browsable() {
            let saved = self.browsing.remove(&page).unwrap_or_default();
            self.selection = saved.selection;
            self.last_query = saved.query.clone();
            self.search.update(cx, |s, cx| {
                s.set_placeholder(
                    match &page {
                        Page::Paths => "Find a path by subject, course or lesson",
                        Page::Courses | Page::Map(_) => "Search courses, chapters and lessons",
                        Page::Practice => "Find a practice exercise",
                        _ => "Search by name or topic…",
                    },
                    w,
                    cx,
                );
                s.set_value(saved.query, w, cx);
            });
            self.filter = saved.filter;
            self.category = saved.category;
            self.difficulty = saved.difficulty;
        }
        if !matches!((&self.page, &page), (Page::Study(_), Page::Study(_))) {
            let study = matches!(self.page, Page::Study(_));
            self.trail.push(Visit {
                offset: self.scroll.offset(),
                page: self.page.clone(),
                queue: if study {
                    std::mem::take(&mut self.queue)
                } else {
                    vec![]
                },
                practice: study && self.p.practice_origin.is_some(),
                plan: study && self.p.in_plan,
            });
            if self.trail.len() > 64 {
                self.trail.remove(0);
            }
        }
        if page == Page::Home {
            self.trail.clear()
        }
        if !self.read_error && !self.save_error {
            self.msg = if self.submitting {
                "Navigation canceled your submission. Return to the exercise to submit again."
                    .into()
            } else {
                String::new()
            }
        }
        self.scroll = ScrollHandle::new();
        w.focus(&self.focus, cx);
        self.reset_workspace();
        self.page = page;
        if self.page == Page::Guide {
            self.chat.resume(w, cx);
        }
        if let Page::Study(id) = &self.page {
            let Some((m, _, _, l)) = self.lib.lookup(id) else {
                self.p.end_practice();
                self.queue.clear();
                self.trail.clear();
                self.page = Page::Home;
                return;
            };
            self.p.active = id.clone();
            let key = m.credit(l);
            let e = &l.exercise;
            let initial = self
                .p
                .drafts
                .get(&key)
                .cloned()
                .unwrap_or_else(|| practice::initial(e).to_owned());
            let lang = e.editor_language();
            if e.portfolio() {
                self.review.resize(e.options.len(), None);
                self.writing = cx.new(|cx| {
                    TextareaState::new(w, cx)
                        .placeholder("Begin your draft…")
                        .default_value(initial)
                });
                self.subscriptions.push(cx.subscribe(
                    &self.writing,
                    |s, field, ev: &InputEvent, cx| {
                        if matches!(ev, InputEvent::Change) {
                            s.changed(field.read(cx).value().to_string(), cx)
                        }
                    },
                ));
            } else {
                self.entry = cx.new(|cx| {
                    InputState::new(w, cx)
                        .default_value(initial.clone())
                        .placeholder("Enter your answer…")
                });
                self.editor = cx.new(|cx| {
                    EditorState::new(w, cx)
                        .language(lang)
                        .line_number(true)
                        .default_value(initial)
                });
                self.subscriptions.push(cx.subscribe(
                    &self.entry,
                    |s, field, ev: &InputEvent, cx| {
                        if matches!(ev, InputEvent::Change) {
                            s.changed(field.read(cx).value().to_string(), cx)
                        }
                    },
                ));
                self.subscriptions.push(cx.subscribe(
                    &self.editor,
                    |s, field, ev: &InputEvent, cx| {
                        if matches!(ev, InputEvent::Change) {
                            s.changed(field.read(cx).value().to_string(), cx)
                        }
                    },
                ));
            }
            self.notes = cx.new(|cx| {
                TextareaState::new(w, cx)
                    .rows(4)
                    .placeholder("Write a private note…")
                    .default_value(self.p.notes.get(id).cloned().unwrap_or_default())
            });
            self.subscriptions
                .push(cx.subscribe(&self.notes, |s, field, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change) {
                        s.p.notes
                            .insert(s.p.active.clone(), field.read(cx).value().to_string());
                        s.schedule_draft(cx);
                        cx.notify();
                    }
                }));
            self.save();
        } else {
            self.p.end_practice();
            self.queue.clear();
        }
    }
    fn changed(&mut self, value: String, cx: &mut Cx) {
        // If a split workspace narrows while editing, keep the active draft visible.
        self.show_task = true;
        self.review.fill(None);
        self.confirm.clear();
        if !self.review.is_empty() {
            self.tab = 0;
        }
        if let Some((m, _, _, l)) = self.lib.lookup(&self.p.active) {
            self.p.set_draft(m, l, value);
            self.schedule_draft(cx);
        }
        self.epoch += 1;
        self.busy = false;
        self.submitting = false;
        self.report = None;
        self.celebration = None;
        cx.notify()
    }
}
impl Render for Hall {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        #[cfg(feature = "visual-tests")]
        {
            smoke::FOREGROUND.set(smoke::FOREGROUND.get() + 1);
            smoke::VISIBLE_FRAME.set(w.is_visible());
        }
        self.process_cloud_switch(w, cx);
        Viewport::update(w.viewport_size());
        self.landmarks.clear();
        reset_ids();
        let extent = self
            .sidebar
            .extent(w, self.p.reduce_motion || cx.reduce_motion(), cx);
        let docked = sidebar::docked();
        let width = if docked { sidebar::width(extent) } else { 0. };
        let header = self.header(cx);
        let content = Viewport::with_sidebar(width, || self.frame(cx));
        let body = div()
            .flex()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(width > 0., |v| {
                v.child(
                    div()
                        .flex_none()
                        .w(px(width))
                        .h_full()
                        .overflow_hidden()
                        .opacity(extent)
                        .child(self.sidebar_panel(cx)),
                )
            })
            .child(content.flex_1().min_w_0().w_auto())
            .when(!docked && extent > 0., |v| {
                v.child(self.sidebar_drawer(extent, cx))
            });
        col()
            .relative()
            .size_full()
            .when(look().modern(), |v| v.font_family(ty::SANS))
            .track_focus(&self.focus)
            .when(self.sidebar.drawer, |v| {
                v.capture_key_down(cx.listener(Self::sidebar_key))
            })
            .on_action(cx.listener(|s, _: &ToggleSidebar, w, cx| s.act(Act::ToggleSidebar, w, cx)))
            .when(self.player.open, |v| {
                v.capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                    if e.keystroke.key == "escape" {
                        if s.player.browser_visible() {
                            s.player.back_to_music();
                            cx.notify();
                        } else {
                            s.close_player(w, cx)
                        }
                        cx.stop_propagation();
                    }
                }))
            })
            .on_action(cx.listener(|s, _: &OpenFinder, w, cx| s.act(Act::Finder, w, cx)))
            .on_action(cx.listener(|s, _: &GoBack, w, cx| {
                if !s.trail.is_empty() {
                    s.act(Act::Back, w, cx)
                }
            }))
            .when(
                self.page.browsable()
                    && !self.settings.open
                    && !self.finder.open
                    && !self.sidebar.drawer,
                |v| {
                    v.key_context("Browse")
                        .on_action(cx.listener(|s, _: &FindHere, w, cx| {
                            s.scroll.set_offset(Point::default());
                            s.search.update(cx, |field, cx| {
                                field.focus(w, cx);
                                field.select_all(w, cx)
                            });
                            cx.notify()
                        }))
                },
            )
            .on_action(cx.listener(|s, _: &OpenSettings, w, cx| {
                s.act(Act::Settings(appearance::Change::Toggle), w, cx)
            }))
            .child(header)
            .child(body)
            .child(self.study_bar(w, cx))
            .when(self.player.open, |v| v.child(self.player_panel(w, cx)))
            .when(self.finder.open, |v| v.child(self.finder_panel(cx)))
            .when(self.cloud_needs_overlay(), |v| {
                v.child(self.cloud_overlay(cx))
            })
    }
}
impl Hall {
    fn frame(&self, cx: &Cx) -> Div {
        let notice = if self.read_error && !self.cloud.using_cloud() {
            "Could not read progress.json. Progress and drafts cannot be saved until the file is restored.".into()
        } else if self.save_error {
            "Could not save progress or drafts. Check the space and permissions in your Hall Pass folder.".into()
        } else if !self.msg.is_empty() {
            self.msg.clone()
        } else if !self.lib.errors.is_empty() && self.page != Page::Shop {
            format!(
                "{} module issue(s) • See Marketplace for details",
                self.lib.errors.len()
            )
        } else {
            String::new()
        };
        let mut root = col()
            .relative()
            .size_full()
            .text_color(rgb(colors().ink))
            .text_size(px(if self.p.large { ty::ANSWER } else { ty::BODY } as f32))
            .line_height(relative(ty::LEADING))
            .when(look().texture && !look().modern(), |v| {
                v.child(
                    img(self.grain.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Fill),
                )
            });
        if !notice.is_empty() {
            root = root.child(
                row()
                    .px(px(look().space(space::LG)))
                    .gap(px(space::XS))
                    .py(px(space::XS))
                    .bg(material::fill(Level::Selected))
                    .justify_between()
                    .child(
                        div()
                            .id("notice-text")
                            .role(Role::Status)
                            .aria_label(notice.clone())
                            .flex_1()
                            .min_w_0()
                            .max_h(px(viewport().height * 0.20))
                            .overflow_y_scroll()
                            .child(txt(notice, ty::CONTROL, colors().accent)),
                    )
                    .when(!self.save_error && !self.read_error, |v| {
                        v.child(if self.msg.is_empty() {
                            key_button(cx, "Inspect", "arrow-right", Act::Go(Page::Shop), false)
                        } else {
                            key_button(cx, "Close", "x", Act::Dismiss, false)
                        })
                    }),
            )
        }
        if let Page::Study(id) = &self.page {
            let workspace = root.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .key_context("Workspace")
                    .on_action(cx.listener(|s, _: &RunCheck, w, cx| s.act(Act::Run(false), w, cx)))
                    .on_action(
                        cx.listener(|s, _: &SubmitAnswer, w, cx| s.act(Act::Run(true), w, cx)),
                    )
                    .child(self.study(id, viewport().height - layout::STUDY_BAR, cx)),
            );
            return workspace;
        }
        let panel = match &self.page {
            Page::Home => self.dashboard(cx),
            Page::Paths => self.paths(cx),
            Page::Plan => self.study_plan(cx),
            Page::Map(id) => self.map(id, cx),
            Page::Courses => self.courses(cx),
            Page::Syllabus(id, c) => self.syllabus(id, c, cx),
            Page::Guide => self.guide_page(cx),
            Page::Practice => self.practice(cx),
            Page::Shop => self.market(cx),
            Page::Awards | Page::Certificates => self.awards(cx),
            Page::Profile => self.profile(cx),
            _ => div(),
        };
        if self.page == Page::Guide && self.chat.full_height() {
            return root.child(
                col().flex_1().min_h_0().items_center().child(
                    panel
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .max_w(px(layout::CONTENT))
                        .px(px(viewport().gutter()))
                        .py(px(if viewport().height < 600. {
                            space::XS
                        } else {
                            space::LG
                        })),
                ),
            );
        }
        root.child(
            col()
                .flex_1()
                .min_h_0()
                .items_center()
                .child(
                    panel
                        .flex_none()
                        .w_full()
                        .max_w(px(layout::CONTENT))
                        .px(px(viewport().gutter()))
                        .pt(px(viewport().top()))
                        .pb(px(layout::PAGE_BOTTOM)),
                )
                .id(SharedString::from(format!("scroll-{:?}", self.page)))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .vertical_scrollbar(&self.scroll),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::activation_press;
    use gpui::Modifiers;

    #[test]
    fn keyboard_activation_is_once_per_unmodified_press() {
        assert!(activation_press("enter", Modifiers::default(), false));
        assert!(activation_press("space", Modifiers::default(), false));
        assert!(!activation_press("enter", Modifiers::default(), true));
        assert!(!activation_press("space", Modifiers::default(), true));
        assert!(!activation_press("tab", Modifiers::default(), false));

        let shifted = Modifiers {
            shift: true,
            ..Default::default()
        };
        assert!(!activation_press("enter", shifted, false));

        let controlled = Modifiers {
            control: true,
            ..Default::default()
        };
        assert!(!activation_press("space", controlled, false));
    }
}
