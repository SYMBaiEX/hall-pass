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
#[path = "../../src/ui/dashboard.rs"]
mod dashboard;
#[path = "../../src/ui/dashboard_week.rs"]
mod dashboard_week;
#[path = "../../src/ui/desk.rs"]
mod desk;
mod guide;
#[path = "../../src/ui/header.rs"]
mod header;
#[path = "../../src/study/plan.rs"]
mod plan;
mod plan_home;
mod shell;
#[path = "../../src/ui/sidebar_art.rs"]
mod sidebar_art;
use shell::{Nav, Page};
use tokens::color::Palette;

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
use material::{Level, surface};

#[derive(Deserialize)]
struct Path {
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
    xp: usize,
    id: String,
    title: String,
    revision: String,
}
struct Workspace {
    study: plan_home::Study,
    overview_tab: usize,
    page: Page,
    drawer: bool,
    collapsed: bool,
    finder: Option<Entity<InputState>>,
    stats: shell::Stats,
    guide: guide::Guide,
    notice: String,

    practice: Option<practice::Practice>,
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
pub fn start(catalog: &str, state: &str) -> Result<(), String> {
    gpui_platform::web_init();
    let paths: Vec<Path> = serde_json::from_str(catalog).map_err(|e| e.to_string())?;
    let progress: serde_json::Value = serde_json::from_str(state).map_err(|e| e.to_string())?;
    let mut view = Workspace {
        study: Default::default(),
        overview_tab: 0,
        practice: None,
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
            let mut theme = look();
            theme.scheme =
                serde_json::from_value(view.progress["scheme"].clone()).unwrap_or_default();
            tokens::install(theme, cx);
            cx.text_system()
                .add_fonts(vec![
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Regular.ttf")),
                    Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-SemiBold.ttf")),
                    Cow::Borrowed(include_bytes!(
                        "../../Vendor/GeistMono/GeistMono-Medium.ttf"
                    )),
                ])
                .unwrap();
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
impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Viewport::update(w.viewport_size());
        reset_ids();
        if let Some(state) = &mut self.practice {
            state.prepare(self.large, w, cx);
            return self.reader(self.practice.as_ref().unwrap(), cx);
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
