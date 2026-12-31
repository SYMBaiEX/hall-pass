use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Editor, EditorState, Input, InputEvent, InputState, Textarea, TextareaState},
};
use hall_pass::{grade::*, registry::*, *};
use std::{sync::Arc, time::Duration};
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
#[cfg(target_os = "macos")]
mod mac;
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
mod award_view;
mod awards;
mod catalog;
mod celebration;
mod cloud;
mod dashboard;
mod dashboard_native;
mod dashboard_week;
mod discovery;
mod exercise;
mod experiment;
mod figure;
mod finder;
mod fonts;
#[cfg(target_os = "ios")]
mod ios_files;
mod journey;
mod lesson;
mod lesson_panes;
mod lesson_tools;
mod lesson_twist;
mod library;
mod market;
mod market_view;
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
mod profile_view;
mod reader;
mod recall;
mod sampler;
mod sidebar;
mod sidebar_art;
#[cfg(feature = "visual-tests")]
mod smoke;
mod study_plan;
actions!(
    hall,
    [
        Quit,
        RunCheck,
        SubmitAnswer,
        OpenLessonNote,
        OpenSettings,
        CloseSettings,
        ToggleSidebar,
        OpenFinder,
        FindHere,
        GoBack,
        GoForward
    ]
);
pub fn run() {
    #[cfg(target_os = "ios")]
    chrome::ios_access::install();
    #[cfg(target_os = "macos")]
    let (application, fonts) = {
        // The small Guide surface uses the same font IDs, fallback fonts and
        // CoreText rasterizer as the window that shaped the transcript.
        let platform = gpui_platform::current_platform(false);
        let fonts = platform.text_system();
        (Application::with_platform(platform), fonts)
    };
    #[cfg(not(target_os = "macos"))]
    let application = gpui_platform::application();
    application
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            #[cfg(target_os = "macos")]
            cx.set_global(wisp::InkFonts(fonts));
            // UIKit doesn't expose desktop font families through font-kit. Register
            // a GPUI fallback before the component library probes the system fonts.
            #[cfg(target_os = "ios")]
            cx.text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
                    "../../ios/Fonts/NotoSans-Regular.ttf"
                ))])
                .unwrap();
            gpui_component::init(cx);
            #[cfg(target_os = "macos")]
            ambient::sync_motion(cx, false);

            cx.text_system().add_fonts(fonts::families()).unwrap();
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
                #[cfg(target_os = "macos")]
                KeyBinding::new("cmd-]", GoForward, None),
                KeyBinding::new(
                    if cfg!(target_os = "macos") {
                        "cmd-alt-s"
                    } else {
                        "ctrl-alt-s"
                    },
                    ToggleSidebar,
                    None,
                ),
                #[cfg(not(target_os = "ios"))]
                KeyBinding::new("cmd-q", Quit, None),
                #[cfg(not(target_os = "ios"))]
                KeyBinding::new("ctrl-q", Quit, None),
            ]);
            #[cfg(target_os = "macos")]
            cx.bind_keys([KeyBinding::new(
                "cmd-shift-n",
                OpenLessonNote,
                Some("Workspace"),
            )]);
            let (run, submit) = if cfg!(target_os = "macos") {
                ("cmd-enter", "cmd-shift-enter")
            } else {
                ("ctrl-enter", "ctrl-shift-enter")
            };
            cx.bind_keys([
                KeyBinding::new(run, RunCheck, Some("Workspace")),
                KeyBinding::new(submit, SubmitAnswer, Some("Workspace")),
            ]);
            #[cfg(not(target_os = "ios"))]
            cx.on_action(|_: &Quit, cx| cx.quit());
            #[cfg(not(target_os = "ios"))]
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            #[cfg(target_os = "ios")]
            let opts = WindowOptions::default();
            #[cfg(not(target_os = "ios"))]
            let opts = desktop_window_options(cx);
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
#[cfg(not(target_os = "ios"))]
fn desktop_window_options(cx: &App) -> WindowOptions {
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
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(layout::MIN_WIDTH), px(layout::MIN_HEIGHT))),
        titlebar: Some(TitlebarOptions {
            title: Some("Hall Pass".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(18.), px(25.))),
        }),
        ..Default::default()
    }
}

fn workspace_size(w: &Window) -> Size<Pixels> {
    if cfg!(target_os = "ios") {
        w.fully_visible_bounds().size
    } else {
        w.viewport_size()
    }
}

fn modal_layer(id: &'static str, content: impl IntoElement) -> AnyElement {
    if cfg!(target_os = "ios") {
        div()
            .absolute()
            .inset_0()
            .id(id)
            .role(Role::Dialog)
            .child(content)
            .into_any_element()
    } else {
        content.into_any_element()
    }
}

// Resolve the handle during render so it survives redraws and remains scoped
// to the pane's element ID (including the current lesson or settings tab).
#[derive(IntoElement)]
struct ScrollRegion {
    element: Stateful<Div>,
    role: Role,
}

fn scroll_region(element: Stateful<Div>) -> AnyElement {
    if cfg!(target_os = "ios") {
        ScrollRegion {
            element,
            role: Role::ScrollView,
        }
        .into_any_element()
    } else {
        element.overflow_y_scroll().into_any_element()
    }
}

impl RenderOnce for ScrollRegion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = Element::id(&self.element).expect("scroll region needs an ID");
        let handle = window
            .use_keyed_state((id, "accessible-scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        accessible_scroll(self.element, &handle)
            .role(self.role)
            .overflow_y_scroll()
            .track_scroll(&handle)
            .vertical_scrollbar(&handle)
    }
}

fn accessible_scroll(mut element: Stateful<Div>, scroll: &ScrollHandle) -> Stateful<Div> {
    if cfg!(target_os = "ios") {
        element = element.role(Role::ScrollView);
        for (action, direction) in [
            (AccessibleAction::ScrollDown, -1.),
            (AccessibleAction::ScrollUp, 1.),
        ] {
            let scroll = scroll.clone();
            element = element.on_a11y_action(action, move |_, window, _| {
                let mut offset = scroll.offset();
                let page = scroll.bounds().size.height * 0.85;
                offset.y = (offset.y + page * direction).clamp(-scroll.max_offset().y, px(0.));
                scroll.set_offset(offset);
                window.refresh();
            });
        }
    }
    element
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
    #[cfg(target_os = "macos")]
    LessonStage(mac::Stage),
    #[cfg(target_os = "macos")]
    TryPump,
    #[cfg(target_os = "macos")]
    ExamplePart(usize),
    #[cfg(target_os = "macos")]
    PredictStep,
    #[cfg(target_os = "macos")]
    OpenWorkshop,
    #[cfg(target_os = "macos")]
    CloseWorkshop,
    #[cfg(target_os = "macos")]
    Workshop(mac::workshop::Action),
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
    Forward,
    Finder,
    Pick(Page),
    #[cfg(target_os = "macos")]
    PickPractice(&'static str),
    #[cfg(target_os = "macos")]
    PickNote(String),
    SearchCourses(String),
    BrowsePath(String),
    ClearFilters,
    ShowPrerequisite(Option<String>),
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
    #[cfg(target_os = "macos")]
    PracticeBookmark(String),
    Narrate,
    Hint,
    ExploreAnswer(lesson_twist::Action),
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
    Sample(sampler::State),
    Recall(recall::Action),
    #[cfg(not(target_os = "ios"))]
    OpenFolder,
    Remove(String),
    ConfirmRemove(String),
    Export(String),
    SaveAsset(String, bool),
    Dismiss,
    RetrySave,
    SaveName,
    Motion,
}
struct Visit {
    #[cfg(target_os = "macos")]
    notes_open: bool,
    // Keep just the positions, never prediction text, subscriptions or images.
    #[cfg(target_os = "macos")]
    reading_offsets: [Point<Pixels>; 3],
    #[cfg(target_os = "macos")]
    lesson_stage: mac::Stage,
    #[cfg(target_os = "macos")]
    example_part: usize,
    show_task: bool,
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

fn draft_needs_flush(scheduled: bool, save_failed: bool) -> bool {
    // The timer is consumed even if its write fails.
    scheduled || save_failed
}

#[cfg(any(target_os = "ios", test))]
fn resume_exercise(
    profile: &Profile,
    module: &Module,
    lesson: &Lesson,
    previous_pane: Option<bool>,
) -> bool {
    previous_pane.unwrap_or_else(|| profile.started(module, lesson))
}

struct Hall {
    #[cfg(target_os = "macos")]
    lesson_stage: mac::Stage,
    #[cfg(target_os = "macos")]
    example_part: usize,
    #[cfg(target_os = "macos")]
    workshop: Option<mac::workshop::Studio>,
    #[cfg(target_os = "macos")]
    workshop_open: bool,
    #[cfg(target_os = "macos")]
    reader_session: mac::ReaderSession,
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
    forward: Vec<Visit>,
    scroll: ScrollHandle,

    index: discovery::Index,
    finder: finder::Finder,
    selection: discovery::Selection,
    explained_lock: Option<String>,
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
    insight: lesson_twist::Insight,
    show_next_step: bool,
    celebration: Option<celebration::Celebration>,
    player: music::Player,
    plugins: plugins::Plugins,
    sidebar: sidebar::Sidebar,
    #[cfg(target_os = "macos")]
    panels: mac::Panels,
    busy: bool,
    submitting: bool,
    refresh: bool,
    installing: Option<String>,
    failed_install: Option<String>,
    expanded_listing: Option<String>,
    sample: sampler::State,
    recall: recall::State,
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
        // UIKit may suspend the process before the pending draft timer runs.
        #[cfg(target_os = "ios")]
        {
            let hall = cx.weak_entity();
            cx.on_app_lifecycle(move |phase, cx| {
                use AppLifecyclePhase::{Background, Disconnected, Inactive};
                if matches!(phase, Inactive | Background | Disconnected) {
                    let _ = hall.update(cx, |s, cx| {
                        s.flush_draft();
                        cx.notify();
                    });
                }
            })
            .detach();
        }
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
        // On Mac, committing to a subject means following that path. The
        // cross-subject route starts only when the learner opens a plan step.
        if !cfg!(target_os = "macos") && !read_error && p.active.is_empty() && p.history.is_empty()
        {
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
            #[cfg(target_os = "macos")]
            lesson_stage: Default::default(),
            #[cfg(target_os = "macos")]
            example_part: 1,
            #[cfg(target_os = "macos")]
            workshop: None,
            #[cfg(target_os = "macos")]
            workshop_open: false,
            #[cfg(target_os = "macos")]
            reader_session: Default::default(),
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
            forward: vec![],
            scroll: ScrollHandle::new(),

            finder: finder::Finder::new(w, cx),
            selection: Default::default(),
            explained_lock: None,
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
            insight: Default::default(),
            show_next_step: false,
            celebration: None,
            player: music::Player::new(w, cx),
            plugins: plugins::Plugins::load(),
            sidebar: sidebar::Sidebar::new(cx),
            #[cfg(target_os = "macos")]
            panels: mac::Panels::new(cx),
            busy: false,
            submitting: false,
            refresh: false,
            installing: None,
            failed_install: None,
            expanded_listing: None,
            sample: sampler::State::default(),
            recall: Default::default(),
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
                if this
                    .update(cx, |h, cx| ambient::sync_motion(cx, h.p.reduce_motion))
                    .is_err()
                {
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
                let was_paused = s.saving_paused();
                if !s.save() || was_paused {
                    cx.notify();
                }
            });
        }));
    }

    fn flush_draft(&mut self) {
        if draft_needs_flush(self.draft_save.is_some(), self.save_error) {
            self.save();
        }
    }

    fn save(&mut self) -> bool {
        profile::clear_export_notice(&mut self.msg);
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
        self.forward.clear();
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
        #[cfg(target_os = "macos")]
        {
            self.reader_session = Default::default();
        }
        self.cloud.open_draft = Default::default();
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
        self.insight = Default::default();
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
    fn take_visit(&mut self) -> Visit {
        let study = matches!(self.page, Page::Study(_));
        Visit {
            #[cfg(target_os = "macos")]
            notes_open: self.show_notes,
            #[cfg(target_os = "macos")]
            reading_offsets: [
                self.reader_session.overview_scroll.offset(),
                self.reader_session.reading_scroll.offset(),
                self.reader_session.example_scroll.offset(),
            ],
            #[cfg(target_os = "macos")]
            lesson_stage: self.lesson_stage,
            #[cfg(target_os = "macos")]
            example_part: self.example_part,
            show_task: self.show_task,
            offset: self.scroll.offset(),
            page: self.page.clone(),
            queue: if study {
                std::mem::take(&mut self.queue)
            } else {
                vec![]
            },
            practice: study && self.p.practice_origin.is_some(),
            plan: study && self.p.in_plan,
        }
    }

    fn revisit(&mut self, forward: bool, w: &mut Window, cx: &mut Cx) {
        let history = if forward {
            &mut self.forward
        } else {
            &mut self.trail
        };
        let Some(visit) = history.pop() else {
            if !forward {
                self.go(Page::Home, w, cx);
            }
            return;
        };
        if self.blocked(&visit.page, visit.plan, cx) {
            return;
        }
        let old = self.take_visit();
        if forward {
            self.trail.push(old);
        } else if cfg!(target_os = "macos") {
            self.forward.push(old);
        }
        let study = matches!(visit.page, Page::Study(_));
        if study {
            if visit.practice {
                self.p.begin_practice();
            }
            self.queue = visit.queue;
            self.p.in_plan = visit.plan;
        }
        self.go_with_pane(visit.page, Some(visit.show_task), w, cx);
        #[cfg(target_os = "macos")]
        if study && matches!(self.page, Page::Study(_)) {
            let [overview, reading, example] = visit.reading_offsets;
            self.reader_session.overview_scroll.set_offset(overview);
            self.reader_session.reading_scroll.set_offset(reading);
            self.reader_session.example_scroll.set_offset(example);
            self.show_notes = visit.notes_open;
            self.lesson_stage = visit.lesson_stage;
            self.example_part = visit.example_part;
            self.show_task = visit.show_task;
        }
        self.scroll.set_offset(visit.offset);
    }

    fn go(&mut self, page: Page, w: &mut Window, cx: &mut Cx) {
        self.go_with_pane(page, None, w, cx);
    }
    fn go_with_pane(
        &mut self,
        page: Page,
        _previous_pane: Option<bool>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if self.blocked(&page, self.p.in_plan, cx) {
            return;
        }
        #[cfg(target_os = "macos")]
        if self.workshop_open {
            self.close_workshop(w, cx);
        }
        if self.page == page {
            return;
        }
        if self.page == Page::Practice {
            self.recall.clear();
        }
        profile::clear_export_notice(&mut self.msg);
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
        // Replaying a visit already moved the current page to the opposite stack.
        if _previous_pane.is_none() {
            self.forward.clear();
            if !matches!((&self.page, &page), (Page::Study(_), Page::Study(_))) {
                let visit = self.take_visit();
                self.trail.push(visit);
                if self.trail.len() > 64 {
                    self.trail.remove(0);
                }
            }
            if page == Page::Home {
                self.trail.clear()
            }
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
        self.explained_lock = None;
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
            #[cfg(target_os = "macos")]
            {
                self.lesson_stage = mac::entry_stage(&self.p, m, l);
                self.show_task = self.lesson_stage == mac::Stage::Exercise;
                self.example_part = 1;
            }
            #[cfg(target_os = "ios")]
            {
                // Choose a pane only on entry. A resize, keyboard change or
                // autosave must never undo an explicit switch to the lesson.
                self.show_task = resume_exercise(&self.p, m, l, _previous_pane);
            }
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
                // Choice taps already update the draft and its private check together.
                // Subscribing to this hidden field would clear that result a second time.
                if e.kind != "pick" {
                    self.subscriptions.push(cx.subscribe(
                        &self.entry,
                        |s, field, ev: &InputEvent, cx| {
                            if matches!(ev, InputEvent::Change) {
                                s.changed(field.read(cx).value().to_string(), cx)
                            }
                        },
                    ));
                }
                self.subscriptions.push(cx.subscribe(
                    &self.editor,
                    |s, field, ev: &InputEvent, cx| {
                        if matches!(ev, InputEvent::Change) {
                            s.edit_draft(
                                field.read(cx).value().to_string(),
                                cfg!(target_os = "macos"),
                                cx,
                            )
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
        self.edit_draft(value, false, cx);
    }

    fn edit_draft(&mut self, value: String, editor: bool, cx: &mut Cx) {
        // The editor notifies its own view on every keystroke. Only invalidate
        // the surrounding panels when an edit also changes their visible state.
        let mut local = editor
            && matches!(&self.page, Page::Study(id) if id == &self.p.active)
            && self.notebook.is_none()
            && self.tab == 0
            && self.show_task
            && self.review.is_empty()
            && self.confirm.is_empty()
            && !self.busy
            && !self.submitting
            && self.report.is_none()
            && self.celebration.is_none();
        // If a split workspace narrows while editing, keep the active draft visible.
        self.show_task = true;
        self.review.fill(None);
        self.confirm.clear();
        if !self.review.is_empty() {
            self.tab = 0;
        }
        if let Some((m, _, _, l)) = self.lib.lookup(&self.p.active) {
            local = local && l.exercise.code() && (self.p.done(m, l) || self.p.started(m, l));
            if self.cloud.open_draft.edit(&mut self.p, m, l, value) {
                local = false;
                self.msg = "Editing a separate copy. Choose which draft to keep in Profile.".into();
            }
            // Clearing the draft or restoring starter text can change navigation.
            local = local && (self.p.done(m, l) || self.p.started(m, l));
            self.schedule_draft(cx);
        } else {
            local = false;
        }
        self.epoch += 1;
        self.busy = false;
        self.submitting = false;
        self.report = None;
        self.celebration = None;
        if !local {
            cx.notify();
        }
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
        Viewport::update(workspace_size(w));
        #[cfg(target_os = "ios")]
        Viewport::set_keyboard_visible(w.insets().ime.bottom > px(0.));
        reset_ids();
        let extent = self
            .sidebar
            .extent(w, self.p.reduce_motion || cx.reduce_motion(), cx);
        let docked = sidebar::docked();
        let width = if docked { sidebar::width(extent) } else { 0. };
        #[cfg(target_os = "macos")]
        let panels = self.panels.configure(self, w);
        #[cfg(target_os = "macos")]
        let cached =
            panels.filter(|_| docked && self.sidebar.settled() && self.celebration.is_none());
        #[cfg(target_os = "macos")]
        if cached.is_some() {
            self.landmarks.clear_lesson();
        } else {
            self.landmarks.clear();
        }
        #[cfg(not(target_os = "macos"))]
        self.landmarks.clear();
        let header = || self.header(cx).into_any_element();
        let content = || {
            Viewport::with_sidebar(width, || self.frame(cx))
                .flex_1()
                .min_w_0()
                .w_auto()
                .into_any_element()
        };
        let sidebar = || self.sidebar_panel(extent, cx).into_any_element();
        let player = || self.study_bar(w, cx).into_any_element();
        #[cfg(target_os = "macos")]
        let (header, content, sidebar, player) = (
            cached.map_or_else(header, mac::Panels::header),
            panels.map_or_else(content, |parts| parts.page(width)),
            (width > 0.).then(|| cached.map_or_else(sidebar, mac::Panels::sidebar)),
            cached.map_or_else(player, mac::Panels::player),
        );
        #[cfg(not(target_os = "macos"))]
        let (header, content, sidebar, player) =
            (header(), content(), (width > 0.).then(sidebar), player());
        let body = div()
            .flex()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .when_some(sidebar, |v, sidebar| {
                v.child(
                    div()
                        .flex_none()
                        .w(px(width))
                        .h_full()
                        .overflow_hidden()
                        .when(cfg!(target_os = "ios"), |v| v.opacity(extent))
                        .child(sidebar),
                )
            })
            .child(content)
            .when(!docked && extent > 0., |v| {
                v.child(modal_layer(
                    "sidebar-layer",
                    self.sidebar_drawer(extent, cx),
                ))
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
            .on_action(cx.listener(|s, _: &GoForward, w, cx| {
                if !s.forward.is_empty() {
                    s.act(Act::Forward, w, cx);
                }
            }))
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
            .child(player)
            .when(self.player.open, |v| {
                v.child(modal_layer("player-layer", self.player_panel(w, cx)))
            })
            .when(self.finder.open, |v| {
                v.child(modal_layer("finder-layer", self.finder_panel(cx)))
            })
            .when(self.cloud_needs_overlay(), |v| {
                v.child(modal_layer("account-layer", self.cloud_overlay(cx)))
            })
    }
}
impl Hall {
    fn saving_paused(&self) -> bool {
        self.save_error || (self.read_error && !self.cloud.using_cloud())
    }

    fn can_retry_save(&self) -> bool {
        self.save_error && (!self.read_error || self.cloud.using_cloud())
    }

    fn frame(&self, cx: &Cx) -> Div {
        let notice = if self.saving_paused() {
            profile::paused_notice(&self.msg, self.read_error && !self.cloud.using_cloud())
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
                    .when(self.can_retry_save(), |v| {
                        v.child(key_button(cx, "Retry save", "", Act::RetrySave, true))
                    })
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
                    .map(|view| {
                        #[cfg(not(target_os = "macos"))]
                        return view;
                        #[cfg(target_os = "macos")]
                        view.on_action(cx.listener(|s, _: &OpenLessonNote, w, cx| {
                            if !s.finder.open
                                && !s.settings.open
                                && !s.player.open
                                && !s.workshop_open
                            {
                                s.open_lesson_note(w, cx);
                            }
                        }))
                    })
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
            #[cfg(target_os = "macos")]
            Page::Shop if self.workshop_open => self
                .workshop
                .as_ref()
                .map(|studio| studio.render_sized(cx, self.p.large))
                .unwrap_or_else(div),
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
                .map(|v| accessible_scroll(v, &self.scroll))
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
    fn lifecycle_flush_retries_failed_autosave_without_a_timer() -> anyhow::Result<()> {
        use hall_pass::{Profile, cloud::store};

        let home = tempfile::tempdir()?;
        let dir = home.path().join("cloud");
        let actor = "a".repeat(64);
        let mut profile = Profile::default();
        profile.drafts.insert("lesson".into(), "cloud text".into());
        hall_pass::cloud::bridge::preserve_device_draft(&mut profile, "lesson", "my edit");

        // A file temporarily prevents the store from opening its directory.
        std::fs::write(&dir, b"busy")?;
        let failed = store::save(&dir, &actor, &profile, &[]).is_err();
        assert!(failed);
        std::fs::rename(&dir, home.path().join("unblocked"))?;
        if super::draft_needs_flush(false, failed) {
            store::save(&dir, &actor, &profile, &[])?;
        }
        assert_eq!(store::load(&dir, &actor)?, Some(profile));
        assert!(super::draft_needs_flush(true, false));
        assert!(!super::draft_needs_flush(false, false));
        Ok(())
    }

    #[test]
    fn ios_resumes_only_unfinished_drafts_unless_reading_was_chosen() {
        let module =
            hall_pass::parse(include_bytes!("../../templates/starter.json"), false).unwrap();
        let lesson = module.ordered().next().unwrap();
        let mut profile = hall_pass::Profile::default();
        let resume = |profile: &hall_pass::Profile, pane| {
            super::resume_exercise(profile, &module, lesson, pane)
        };
        assert!(!resume(&profile, None));
        assert!(resume(&profile, Some(true)));
        profile.set_draft(&module, lesson, "partial answer".into());
        assert!(resume(&profile, None));
        assert!(!resume(&profile, Some(false)));
        profile.set_draft(
            &module,
            lesson,
            hall_pass::practice::initial(&lesson.exercise).into(),
        );
        assert!(!resume(&profile, None));
        profile.set_draft(&module, lesson, "recorded answer".into());
        profile.submit(
            &module,
            lesson,
            true,
            hall_pass::date("2026-12-19").unwrap(),
        );
        assert!(!resume(&profile, None));
    }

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
