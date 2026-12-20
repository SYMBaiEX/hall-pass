//! Browser adapter for the shared Hall Pass GPUI views.
#![allow(dead_code)]
use gpui::{prelude::*, *};
use serde::Deserialize;
use std::{borrow::Cow, sync::Arc};
use wasm_bindgen::prelude::wasm_bindgen;

#[path = "../../src/ui/appearance.rs"]
mod appearance;
#[path = "../../src/ui/artwork.rs"]
mod artwork;
#[path = "../../src/ui/material.rs"]
mod material;
#[path = "../../src/ui/orbit.rs"]
mod orbit;
#[path = "../../src/ui/shared.rs"]
mod shared;
#[path = "../../src/ui/tokens.rs"]
mod tokens;
#[path = "../../src/ui/viewport.rs"]
mod viewport;
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Editor, EditorState, Input, InputEvent, InputState, Textarea, TextareaState},
    scroll::ScrollableElement,
};
use grade::{hash, quantum};
use practice::{Act, Fields as Hall};
#[path = "../../src/ui/award_view.rs"]
mod award_view;
#[path = "../../src/ui/catalog.rs"]
mod catalog;
#[path = "../../src/ui/dashboard.rs"]
mod dashboard;
#[path = "../../src/ui/dashboard_week.rs"]
mod dashboard_week;
#[path = "../../src/ui/desk.rs"]
mod desk;
#[path = "../../src/ui/experiment.rs"]
mod experiment;
#[path = "../../src/ui/figure.rs"]
mod figure;
#[path = "../../src/ui/finder.rs"]
mod finder;
#[path = "../../src/ui/fonts.rs"]
mod fonts;
mod guide;
#[path = "../../src/ui/header.rs"]
mod header;
#[path = "../../src/ui/lesson_panes.rs"]
mod lesson_panes;
#[path = "../../src/ui/lesson_tools.rs"]
mod lesson_tools;
#[path = "../../src/ui/lesson_twist.rs"]
mod lesson_twist;
mod market_host;
#[path = "../../src/market_query.rs"]
mod market_query;
#[path = "../../src/ui/market_view.rs"]
mod market_view;
#[path = "../../src/ui/notebook.rs"]
mod notebook;
#[path = "../../src/study/plan.rs"]
mod plan;
mod plan_home;
mod profile_host;
#[path = "../../src/ui/profile_tokens.rs"]
mod profile_tokens;
#[path = "../../src/ui/profile_view.rs"]
mod profile_view;
#[path = "../../src/ui/recall.rs"]
mod recall;
#[path = "../../src/ui/sampler.rs"]
mod sampler;
mod shell;
#[path = "../../src/ui/sidebar_art.rs"]
mod sidebar_art;
#[path = "../../src/ui/study_plan.rs"]
mod study_plan;
use shell::{Nav, Page};
use tokens::color::{ACCENTS, DARK_SCRIM, Palette, swatch_ink};

use std::time::Duration;
use tokens::{effect, mark};
type Cx<'a> = Context<'a, Workspace>;
use reader as lesson;
#[path = "../../src/ui/components.rs"]
mod components;
use components::*;
#[path = "../../src/ui/key_controls.rs"]
mod key_controls;
use key_controls::*;
#[path = "../../src/ui/exercise.rs"]
mod exercise_view;
#[path = "../../src/ui/navigation_tokens.rs"]
mod navigation_tokens;
#[path = "../../src/ui/surfaces.rs"]
mod surfaces;
fn evaluate(e: &Exercise, s: &str) -> grade::Report {
    grade::evaluate_with(e, s, |_, _| {
        anyhow::bail!("Code requires the browser runner")
    })
}
use tokens::{color::mix, colors, layout, look, radius, space, ty};
use viewport::{Viewport, viewport};
#[path = "../../src/achievements.rs"]
mod achievements;
mod icons;
#[path = "../../src/ui/insignia.rs"]
mod insignia;
#[path = "../../src/ui/journey.rs"]
mod journey;
#[path = "../../src/ui/medals.rs"]
mod medals;
mod practice;
#[path = "../../src/ui/reader.rs"]
mod reader;
#[path = "../../src/review_schedule.rs"]
mod review_schedule;
use material::{Level, surface};

#[derive(Deserialize)]
struct Path {
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    certificate: bool,
    #[serde(default)]
    difficulty: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    minutes: u32,
    #[serde(default)]
    prerequisites: Vec<String>,

    slug: String,
    description: String,
    id: String,
    title: String,
    courses: Vec<Course>,
}
#[derive(Deserialize)]
struct Course {
    #[serde(default)]
    description: String,
    #[serde(default)]
    section: String,
    #[serde(default)]
    project: bool,
    id: String,
    title: String,
    chapters: Vec<Chapter>,
}
#[derive(Deserialize)]
struct Chapter {
    title: String,
    lessons: Vec<Lesson>,
}
#[derive(Deserialize)]
struct Lesson {
    #[serde(default)]
    kind: String,
    xp: usize,
    id: String,
    title: String,
    revision: String,
    #[serde(default, rename = "exerciseId")]
    exercise_id: String,
}
struct Workspace {
    market: market_host::Market,
    catalog_search: Option<Entity<InputState>>,
    catalog_filters: catalog::Filters,
    catalog_index: catalog::Index,
    study: plan_home::Study,
    overview_tab: usize,
    settings_tab: usize,
    accent_hex: Option<Entity<InputState>>,
    page: Page,
    drawer: bool,
    collapsed: bool,
    finder: Option<finder::Finder>,
    stats: shell::Stats,
    guide: guide::Guide,
    notice: String,

    practice: Option<practice::Practice>,
    recall: recall::State,
    generation: usize,
    large: bool,
    paths: Vec<Path>,
    progress: serde_json::Value,
    path: usize,
    course: usize,
    lesson: usize,
}
fn go(url: &str) {
    let _ = web_sys::window().unwrap().location().assign(url);
}

#[wasm_bindgen]
pub fn start(catalog: &str, state: &str, listings: &str) -> Result<(), String> {
    gpui_platform::web_init();
    let paths: Vec<Path> = serde_json::from_str(catalog).map_err(|e| e.to_string())?;
    let progress: serde_json::Value = serde_json::from_str(state).map_err(|e| e.to_string())?;
    let mut market = market_host::Market::default();
    market.listings = serde_json::from_str(listings).map_err(|e| e.to_string())?;
    let mut view = Workspace {
        market,
        catalog_search: None,
        catalog_filters: Default::default(),
        catalog_index: catalog::Index::new(&paths, |_| ""),
        study: Default::default(),
        overview_tab: 0,
        settings_tab: 0,
        accent_hex: None,
        practice: None,
        recall: Default::default(),
        page: Page::Dashboard,
        drawer: false,
        collapsed: false,
        finder: None,
        stats: Default::default(),
        guide: Default::default(),
        notice: String::new(),
        generation: 0,
        large: progress["large"] == true,
        paths,
        progress,
        path: 0,
        course: 0,
        lesson: 0,
    };
    view.refresh();
    view.restore_path();
    gpui_platform::single_threaded_web()
        .with_assets(icons::Icons)
        .run(move |cx| {
            gpui_component::init(cx);
            // The WASM input keymap already binds Ctrl+A; macOS browsers send Meta+A.
            cx.bind_keys([KeyBinding::new(
                "cmd-a",
                gpui_component::input::SelectAll,
                Some("Input"),
            )]);
            let theme = serde_json::from_value::<appearance::Appearance>(
                view.progress["appearance"].clone(),
            )
            .ok()
            .filter(|a| a.valid())
            .unwrap_or_default();
            tokens::install(theme, cx);
            cx.text_system().add_fonts(fonts::families()).unwrap();
            cx.open_window(WindowOptions::default(), move |w, cx| {
                let view = cx.new(|cx| {
                    view.init_shell(w, cx);
                    view
                });
                cx.new(|cx| Root::new(view, w, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    Ok(())
}
impl Workspace {
    fn status_bar(&self, cx: &Cx) -> Div {
        let width = viewport().width;
        // workspace.html reserves 160px for the sync pill plus its right inset.
        let reserve = 178.;
        let show_download = width >= 380.;
        let number = |key: &str| self.progress[key].as_u64().unwrap_or_default() as usize;
        let metrics = desk::StudyMetrics {
            stars: number("dailyStars"),
            streak: number("streak"),
            xp: self.progress["rewards"]["xp"].as_u64().unwrap_or_default() as usize,
            lessons_today: number("lessonsToday"),
            xp_today: number("xpToday"),
        };
        desk::study_bar_frame(reserve)
            .when(show_download, |bar| {
                bar.child(link(cx, "Desktop app", Act::Nav(Nav::External("/desktop"))))
            })
            .child(div().flex_1())
            .child(desk::study_metrics(
                cx,
                metrics,
                width - reserve - if show_download { 96. } else { 24. },
            ))
    }
}

impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Viewport::update(w.viewport_size());
        reset_ids();
        if let Some(state) = &mut self.practice {
            state.prepare(self.large, self.progress["reduceMotion"] == true, w, cx);
            return col()
                .capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                    let mods = e.keystroke.modifiers;
                    if e.keystroke.key == "enter"
                        && (mods.control || mods.platform)
                        && !mods.alt
                        && !mods.shift
                        && s.practice.as_ref().is_some_and(|p| p.lab_open())
                    {
                        cx.stop_propagation();
                        w.prevent_default();
                        if !e.is_held {
                            s.act(Act::Run, w, cx);
                        }
                    }
                }))
                .size_full()
                .font_family(ty::SANS)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(self.reader(self.practice.as_ref().unwrap(), cx)),
                )
                .child(self.status_bar(cx));
        }
        if self.page == Page::Guide && !self.drawer {
            self.guide.frame(w, cx);
        }
        self.shell(cx)
    }
}

#[path = "../../src/exercise.rs"]
mod exercise;
use exercise::Exercise;
#[path = "../../src/grade.rs"]
mod grade;

// Execution happens in the browser sandbox. Scoring stays in the desktop grader.
#[wasm_bindgen]
pub fn assess(json: &str, input: &str, actual: String) -> Result<String, String> {
    let e: Exercise = serde_json::from_str(json).map_err(|err| err.to_string())?;
    let report = grade::evaluate_with(&e, input, |_, _| Ok(actual));
    let mut output = report.output;
    match e.kind.as_str() {
        "hash" => output.push_str(&format!(
            "\nOriginal {}\nEdited {}",
            grade::hash("Hall Pass"),
            grade::hash(input)
        )),
        "pair" | "circuit" => {
            if let Some(v) = grade::quantum(input, e.kind == "pair") {
                let width = if e.kind == "pair" { 2 } else { 1 };
                for (i, a) in v.iter().enumerate() {
                    output.push_str(&format!(
                        "\n|{i:0width$b}⟩    {a:+.4}    {:.1}%",
                        100. * a * a
                    ));
                }
            }
        }
        _ => {}
    }
    Ok(serde_json::json!({"pass":report.pass,"output":output,"label":e.label()}).to_string())
}
