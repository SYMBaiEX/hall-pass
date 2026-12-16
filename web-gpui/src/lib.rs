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
};
use grade::{hash, quantum};
use practice::{Act, Fields as Hall};
use shared::LessonHeading;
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
#[path = "../../src/check_answer.rs"]
mod check_answer;
mod icons;
mod practice;
#[path = "../../src/ui/reader.rs"]
mod reader;
use material::{Level, surface};

#[derive(Deserialize)]
struct Path {
    slug: String,
    id: String,
    title: String,
    courses: Vec<Course>,
}
#[derive(Deserialize)]
struct Course {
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
    id: String,
    title: String,
    revision: String,
}
struct Workspace {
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
        practice: None,
        generation: 0,
        large: progress["large"] == true,
        paths,
        progress,
        path: 0,
        course: 0,
        lesson: 0,
    };
    for (p, path) in view.paths.iter().enumerate() {
        for (c, course) in path.courses.iter().enumerate() {
            if let Some(i) = course
                .chapters
                .iter()
                .flat_map(|ch| &ch.lessons)
                .position(|l| view.progress["last"] == l.id)
            {
                (view.path, view.course, view.lesson) = (p, c, i);
            }
        }
    }
    gpui_platform::single_threaded_web()
        .with_assets(icons::Icons)
        .run(move |cx| {
            gpui_component::init(cx);
            tokens::install(look(), cx);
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
                let view = cx.new(|_| view);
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
        let v = viewport();
        let c = colors();
        let path = &self.paths[self.path];
        let course = &path.courses[self.course];
        let lessons: Vec<_> = course
            .chapters
            .iter()
            .enumerate()
            .flat_map(|(n, ch)| ch.lessons.iter().map(move |l| (n, ch, l)))
            .collect();
        let (n, ch, lesson) = lessons[self.lesson];
        let done: Vec<_> = lessons
            .iter()
            .map(|(_, _, l)| {
                self.progress["completed"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|id| id == &l.id))
                    && (self.progress["versions"][&l.id].is_null()
                        || self.progress["versions"][&l.id] == l.revision)
            })
            .collect();
        let button = |id: &'static str, label: &'static str| {
            row()
                .id(id)
                .px(px(space::MD))
                .h(px(layout::ACTION))
                .rounded(px(radius::CONTROL))
                .bg(rgb(c.panel))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(c.lift)))
                .text_size(px(ty::CONTROL as f32))
                .text_color(rgb(c.ink))
                .child(label)
        };
        let link = lesson.id.clone();
        let action = button(
            "go",
            if done[self.lesson] {
                "Review lesson"
            } else {
                "Open lesson"
            },
        )
        .bg(rgb(c.accent))
        .hover(|s| s.opacity(0.85))
        .text_color(rgb(c.deep))
        .on_click(cx.listener(move |this, _, _, cx| this.open(link.clone(), cx)));
        let lead = LessonHeading {
            path: &path.title,
            lesson: &lesson.title,
            chapter_number: n + 1,
            chapter: &ch.title,
            at: self.lesson,
            total: lessons.len(),
            area: v.inner(),
        }
        .render(
            None,
            action,
            cap(if done[self.lesson] { "COMPLETED" } else { "" }),
        );
        let hero = surface(row(), Level::Hero)
            .flex_none()
            .p(px(space::XL))
            .rounded(px(radius::FEATURE))
            .child(lead)
            .when(v.inner() > 680., |a| {
                a.child(orbit::dial(
                    v.inner() * 0.31,
                    done.clone(),
                    self.lesson,
                    true,
                ))
            });
        let mut paths = row().flex_wrap().gap(px(space::XS));
        for (i, p) in self.paths.iter().enumerate() {
            paths = paths.child(
                surface(
                    row().id(("path", i)),
                    if i == self.path {
                        Level::Selected
                    } else {
                        Level::Tile
                    },
                )
                .cursor_pointer()
                .hover(|s| s.bg(rgb(c.lift)))
                .rounded(px(radius::CONTROL))
                .gap(px(space::XS))
                .px(px(space::SM))
                .py(px(space::XS))
                .child(artwork::subject(&p.id, 44.))
                .child(txt(p.title.clone(), ty::META, c.ink))
                .on_click(cx.listener(move |this, _, _, cx| {
                    (this.path, this.course, this.lesson) = (i, 0, 0);
                    cx.notify()
                })),
            );
        }
        let narrow = v.inner() < 650.;
        let mut courses = col()
            .when(!narrow, |a| a.flex_1())
            .min_w_0()
            .gap(px(space::XS))
            .child(cap(format!("COURSES  /  {}", path.courses.len())));
        for (i, item) in path.courses.iter().enumerate() {
            courses = courses.child(
                entry("course", i, &item.title, i == self.course, false).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.course = i;
                        this.lesson = 0;
                        cx.notify()
                    },
                )),
            );
        }
        let mut steps = col()
            .when(!narrow, |a| a.flex_1())
            .min_w_0()
            .gap(px(space::XS))
            .child(cap(format!("LESSONS  /  {}", lessons.len())));
        for (i, (_, _, l)) in lessons.iter().enumerate() {
            let id = l.id.clone();
            steps = steps.child(
                entry("lesson", i, &l.title, i == self.lesson, done[i]).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.lesson = i;
                        this.open(id.clone(), cx)
                    },
                )),
            );
        }
        col()
            .size_full()
            .bg(rgb(c.bg))
            .font_family(ty::SANS)
            .child(
                row()
                    .px(px(v.gutter()))
                    .py(px(space::SM))
                    .gap(px(space::XS))
                    .flex_none()
                    .child(artwork::brand(mark::COURSE as f32))
                    .child(title("Hall Pass", ty::CARD_TITLE).flex_1())
                    .child(button("dashboard", "Dashboard").on_click(|_, _, _| go("/dashboard")))
                    .child(button("settings", "Settings").on_click(|_, _, _| go("/settings"))),
            )
            .child(
                div().id("workspace").flex_1().overflow_y_scroll().child(
                    col()
                        .max_w(px(layout::CONTENT))
                        .mx_auto()
                        .p(px(v.gutter()))
                        .gap(px(space::LG))
                        .child(hero)
                        .child(paths)
                        .child(
                            div()
                                .flex()
                                .when(narrow, |a| a.flex_col())
                                .gap(px(space::LG))
                                .child(courses)
                                .child(steps),
                        ),
                ),
            )
    }
}
fn entry(kind: &'static str, i: usize, name: &str, active: bool, done: bool) -> Stateful<Div> {
    let c = colors();
    surface(
        row(),
        if active {
            Level::Selected
        } else {
            Level::Panel
        },
    )
    .id((kind, i))
    .gap(px(space::SM))
    .p(px(space::SM))
    .rounded(px(radius::CONTROL))
    .cursor_pointer()
    .hover(|s| s.bg(rgb(c.lift)))
    .child(material::number(
        format!("{:02}", i + 1),
        ty::META,
        if done { c.green } else { c.soft },
    ))
    .child(txt(name.to_owned(), ty::BODY, c.ink).flex_1())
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
