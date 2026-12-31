//! Local course authoring, separate from the installed library and its progress.
use super::*;
use std::{collections::BTreeMap, sync::Arc};
#[path = "workshop/document.rs"]
mod document;
use document::{Document, Fields};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Section {
    Path,
    Lesson,
    Preview,
}

#[derive(Clone, Copy)]
pub(in crate::ui) enum Action {
    New,
    Starter,
    Open,
    ReplaceNew,
    ReplaceStarter,
    ReplaceOpen,
    CancelReplace,
    Section(Section),
    Select(usize, usize, usize),
    AddCourse,
    AddChapter,
    AddLesson,
    AddChoiceLesson,
    DuplicateLesson,
    RequestRemoveLesson,
    CancelRemoveLesson,
    RemoveLesson,
    ChooseSolution(usize),
    MoveLesson(isize),
    MoveChapter(isize),
    MoveCourse(isize),
    ToggleProject,
    ToggleSequence,
    PreviewOpening,
    PreviewRead,
    PreviewExercise,
    PreviewExample,
    PreviewChoice(usize),
    RevealHint,
    RevealAnswer,
    Validate,
    SaveDraft,
    Export,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::ui) enum PreviewStage {
    Opening,
    Reading,
    Exercise,
}

enum FieldInput {
    Single(Entity<InputState>),
    Multi(Entity<TextareaState>),
}

impl FieldInput {
    fn value(&self, cx: &Cx) -> String {
        match self {
            Self::Single(state) => state.read(cx).value().to_string(),
            Self::Multi(state) => state.read(cx).value().to_string(),
        }
    }

    fn render(&self, label: &'static str, height: f32, busy: bool) -> Div {
        let field = col()
            .min_w_0()
            .gap(px(space::TINY))
            .child(txt(label, ty::CONTROL, colors().ink).font_weight(FontWeight::MEDIUM));
        match self {
            Self::Single(state) => field.child(
                Input::new(state)
                    .disabled(busy)
                    .aria_label(label)
                    .h(px(37.))
                    .border_1()
                    .border_color(rgb(colors().strong_edge))
                    .bg(rgb(colors().deep)),
            ),
            Self::Multi(state) => field.child(
                Textarea::new(state)
                    .disabled(busy)
                    .aria_label(label)
                    .h(px(height.max(72.)))
                    .border_1()
                    .border_color(rgb(colors().strong_edge))
                    .bg(rgb(colors().deep)),
            ),
        }
    }
}

struct Editors {
    inputs: BTreeMap<&'static str, FieldInput>,
    _subscriptions: Vec<Subscription>,
}

impl Editors {
    fn new(fields: &Fields, w: &mut Window, cx: &mut Cx) -> Self {
        let mut inputs = BTreeMap::new();
        macro_rules! single {
            ($($name:ident),+ $(,)?) => {$(
                // A single-line control discards tabs and newlines even if nobody
                // edits it. Preserve imported text by choosing a multiline control.
                let value = fields.$name.clone();
                let input = if value.contains(['\n', '\r', '\t']) {
                    FieldInput::Multi(cx.new(|cx| TextareaState::new(w, cx).default_value(value)))
                } else {
                    FieldInput::Single(cx.new(|cx| InputState::new(w, cx).default_value(value)))
                };
                inputs.insert(stringify!($name), input);
            )+};
        }
        macro_rules! multi {
            ($($name:ident),+ $(,)?) => {$(
                inputs.insert(stringify!($name), FieldInput::Multi(cx.new(|cx| {
                    TextareaState::new(w, cx).default_value(fields.$name.clone())
                })));
            )+};
        }
        single!(
            module_title,
            author,
            license,
            category,
            difficulty,
            minutes,
            course_title,
            course_section,
            chapter_title,
            lesson_title
        );
        if fields.short_answer {
            single!(solution);
        }
        multi!(
            module_description,
            objectives,
            prerequisites,
            course_description,
            primer,
            body,
            example,
            task,
            hint,
            feedback
        );
        if fields.line_choices {
            multi!(options);
        }
        let mut subscriptions = Vec::new();
        if let Some(FieldInput::Multi(options)) = inputs.get("options") {
            subscriptions.push(cx.subscribe(options, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        for key in ["module_title", "lesson_title"] {
            match &inputs[key] {
                FieldInput::Single(title) => {
                    subscriptions.push(cx.subscribe(title, |_, _, event, cx| {
                        if matches!(event, InputEvent::Change) {
                            cx.notify();
                        }
                    }))
                }
                FieldInput::Multi(title) => {
                    subscriptions.push(cx.subscribe(title, |_, _, event, cx| {
                        if matches!(event, InputEvent::Change) {
                            cx.notify();
                        }
                    }))
                }
            }
        }
        Self {
            inputs,
            _subscriptions: subscriptions,
        }
    }

    fn read(&self, mut fields: Fields, cx: &Cx) -> Fields {
        macro_rules! value {
            ($($name:ident),+ $(,)?) => {$(
                fields.$name = self.inputs[stringify!($name)].value(cx);
            )+};
        }
        value!(
            module_title,
            module_description,
            author,
            license,
            category,
            difficulty,
            objectives,
            prerequisites,
            minutes,
            course_title,
            course_description,
            course_section,
            chapter_title,
            lesson_title,
            primer,
            body,
            example,
            task,
            hint,
            feedback
        );
        // Choice solutions are exact option strings. Only an explicit menu
        // selection changes them, never the text from a different editor.
        if fields.short_answer {
            fields.solution = self.inputs["solution"].value(cx);
        }
        if let Some(options) = self.inputs.get("options") {
            fields.options = options.value(cx);
        }
        fields
    }

    fn field(&self, key: &'static str, label: &'static str, height: f32, busy: bool) -> Div {
        self.inputs[key].render(label, height, busy)
    }
}

pub(in crate::ui) struct Studio {
    /// Present only when the author came from the Explore list.
    pub(in crate::ui) explore_position: Option<Point<Pixels>>,
    document: Option<Document>,
    editors: Option<Editors>,
    scope: Arc<()>,
    opened_from: Option<String>,
    section: Section,
    sequence_open: bool,
    remove_pending: bool,
    replacing: Option<Action>,
    busy: bool,
    message: Option<(bool, String)>,
    hint: bool,
    answer: bool,
    preview_stage: PreviewStage,
    preview_part: usize,
    preview_choice: Option<usize>,
    preview_input: Entity<InputState>,
}

impl Studio {
    pub(in crate::ui) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        Self {
            explore_position: None,
            document: None,
            editors: None,
            scope: Arc::new(()),
            opened_from: None,
            section: Section::Lesson,
            sequence_open: false,
            remove_pending: false,
            replacing: None,
            busy: false,
            message: None,
            hint: false,
            answer: false,
            preview_stage: PreviewStage::Opening,
            preview_part: 1,
            preview_choice: None,
            preview_input: cx.new(|cx| InputState::new(w, cx).placeholder("Enter an answer…")),
        }
    }

    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn snapshot(&self) -> (bool, Section) {
        (self.document.is_some(), self.section)
    }

    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn preview_stage(&self) -> PreviewStage {
        self.preview_stage
    }

    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn selected_lesson(&self) -> (usize, &Lesson) {
        let doc = self.document.as_ref().unwrap();
        let (c, h, l) = doc.selection();
        let lessons = &doc.module().courses[c].chapters[h].lessons;
        (lessons.len(), &lessons[l])
    }

    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn enter_choices(&self, text: &'static str, w: &mut Window, cx: &mut Cx) {
        let FieldInput::Multi(field) = &self.editors.as_ref().unwrap().inputs["options"] else {
            panic!("Expected a choice editor");
        };
        field.update(cx, |state, cx| state.set_value(text, w, cx));
    }

    #[cfg(feature = "visual-tests")]
    pub(in crate::ui) fn check_imported_text(w: &mut Window, cx: &mut Cx) {
        // Both answers would pass a membership check after a lossy conversion.
        // Exercise the actual GPUI controls before applying this snapshot.
        let mut source = Document::starter().unwrap().module().clone();
        let lesson = &mut source.courses[0].chapters[0].lessons[0];
        lesson.title = "Read\ncarefully".into();
        lesson.exercise.kind = "pick".into();
        lesson.exercise.options = vec!["A\nB".into(), "AB".into()];
        lesson.exercise.solution = "A\nB".into();
        let path = home().join("workshop-import.json");
        assert!(home().join(".test-profile").is_file());
        std::fs::write(&path, serde_json::to_vec(&source).unwrap()).unwrap();
        let mut copy = Document::open(&path).unwrap();
        let fields = copy.snapshot();
        let editors = Editors::new(&fields, w, cx);
        copy.apply(editors.read(fields, cx)).unwrap();
        copy.export_bytes().unwrap();
        let current = copy.module().ordered().next().unwrap();
        assert_eq!(current.title, "Read\ncarefully");
        assert_eq!(current.exercise.solution, "A\nB");
        assert_eq!(current.exercise.options, ["A\nB", "AB"]);
    }

    fn set_document(
        &mut self,
        document: Document,
        source: Option<String>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        self.scope = Arc::new(());
        self.document = Some(document);
        self.opened_from = source;
        self.section = Section::Path;
        self.sequence_open = false;
        self.remove_pending = false;
        self.message = None;
        self.replacing = None;
        self.reload_editors(w, cx);
    }

    fn reload_editors(&mut self, w: &mut Window, cx: &mut Cx) {
        self.editors = self
            .document
            .as_ref()
            .map(|document| Editors::new(&document.snapshot(), w, cx));
        self.reset_preview(w, cx);
    }

    fn reset_preview(&mut self, w: &mut Window, cx: &mut Cx) {
        self.hint = false;
        self.answer = false;
        self.preview_stage = PreviewStage::Opening;
        self.preview_part = 1;
        self.preview_choice = None;
        self.preview_input = cx.new(|cx| InputState::new(w, cx).placeholder("Enter an answer…"));
    }

    fn commit(&mut self, cx: &Cx) -> anyhow::Result<()> {
        if let (Some(document), Some(editors)) = (&mut self.document, &self.editors) {
            let fields = editors.read(document.snapshot(), cx);
            document.apply(fields)?;
        }
        Ok(())
    }

    // Validate and serialize a single snapshot off the UI thread. Large modules
    // can contain a full library of diagrams. The save dialog must refer to the
    // same bytes that passed validation, even if the draft changes afterwards.
    fn prepare(&mut self, action: Action, cx: &mut Cx) {
        let Some(copy) = self.document.clone() else {
            return;
        };
        self.busy = true;
        let scope = Arc::downgrade(&self.scope);
        let draft = matches!(action, Action::SaveDraft);
        cx.spawn(async move |this, cx| {
            let prepared = cx.background_executor().spawn(async move {
                if draft { copy.draft_bytes() } else { copy.export_bytes() }
            }).await;
            let Ok(Some((picker, bytes))) = this.update(cx, |s, cx| {
                let studio = s.workshop.as_mut().filter(|editor| scope.ptr_eq(&Arc::downgrade(&editor.scope)))?;
                studio.busy = false;
                cx.notify();
                let bytes = match prepared {
                    Ok(_) if matches!(action, Action::Validate) => {
                        studio.message = Some((false, "Ready to export. Your draft passes the module checks.".into()));
                        return None;
                    }
                    Ok(data) => data,
                    Err(error) => {
                        let detail = if draft {
                            format!("Could not save this draft. {error:#}. Your work is still open.")
                        } else {
                            format!("Module needs changes. {error:#}. Your work is still open. Save a draft to keep it while you make corrections.")
                        };
                        studio.message = Some((true, detail));
                        return None;
                    }
                };
                if !s.workshop_open {
                    studio.message = Some((false, "Save cancelled. Your draft remains open.".into()));
                    return None;
                }
                let name = if draft { "my-course.hallpass-draft.json" } else { "my-course.json" };
                studio.busy = true;
                let picker = cx.prompt_for_new_path(&dirs::document_dir().unwrap_or_else(home), Some(name));
                Some((picker, bytes))
            }) else { return };
            let result = match picker.await {
                Ok(Ok(Some(path))) if scope.strong_count() != 0 => {
                    cx.background_executor().spawn(async move {
                        Document::write_new(&path, &bytes).map(|_| {
                            if draft {
                                format!("Draft saved to {}. Choose Open draft or module to keep editing.", path.display())
                            } else {
                                format!("Exported {}. Import this file from Explore to study it.", path.display())
                            }
                        })
                    }).await
                }
                Ok(Ok(Some(_))) => return,
                Ok(Ok(None)) => Ok("Save cancelled. Your draft remains open.".into()),
                Ok(Err(error)) => Err(anyhow::anyhow!("Could not save the file. {error}")),
                Err(_) => Err(anyhow::anyhow!("The save dialog closed unexpectedly.")),
            };
            this.update(cx, |s, cx| {
                if let Some(studio) = s.workshop.as_mut().filter(|editor| scope.ptr_eq(&Arc::downgrade(&editor.scope))) {
                    studio.busy = false;
                    studio.message = Some(match result {
                        Ok(message) => (false, message),
                        Err(error) => (true, format!("{error:#}. Your draft remains open; choose Save draft or Export module to try again.")),
                    });
                    cx.notify();
                }
            }).ok();
        }).detach();
    }

    fn notice(&self) -> Option<Stateful<Div>> {
        self.message.as_ref().map(|(failed, message)| {
            txt(
                message.clone(),
                ty::CONTROL,
                if *failed { colors().red } else { colors().soft },
            )
            .id("workshop-result")
            .role(Role::Status)
            .aria_label(message.clone())
        })
    }

    pub(in crate::ui) fn render_sized(&self, cx: &Cx, large: bool) -> Div {
        let wide = viewport().inner() >= 760.;
        let action = |label, symbol, action, primary| {
            button(cx, label, symbol, Act::Workshop(action), primary)
        };
        let back = key_tap(cx, "Back to learning", Act::CloseWorkshop)
            .flex()
            .items_center()
            .gap(px(space::XS))
            .min_h(px(34.))
            .child(icon("arrow-left", mark::SMALL, colors().soft))
            .child(txt(
                if wide { "Back to learning" } else { "Back" },
                ty::CONTROL,
                colors().soft,
            ));
        let mut page = col()
            .min_w_0()
            .gap(px(if wide { space::MD } else { space::SM }));
        let Some(document) = &self.document else {
            return page.child(row().justify_between().child(title("Course workshop", ty::SECTION)).child(back)).child(
                material::surface(col(), material::Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .p(px(space::XL)).gap(px(space::MD))
                    .child(title("Build your first lesson", ty::SECTION))
                    .child(txt("Start with a working lesson about time intervals. Edit one explanation, open Learner preview, then build on the lesson in the Course sequence.", ty::BODY, colors().soft).max_w(px(580.)))
                    .child(row().flex_wrap().gap(px(space::XS))
                        .child(action("Use example lesson", "book-open", Action::Starter, true))
                        .child(action("Blank draft", "plus", Action::New, false))
                        .child(action("Open draft or module", "folder-open", Action::Open, false)))
                    .child(txt("Save draft keeps unfinished work in an editable JSON file. Export module checks the content and creates a separate file you can import from Explore. Save before quitting or switching accounts.", ty::CONTROL, colors().soft))
                    .children(self.notice())
                    .when(self.busy, |v| v.child(txt("Preparing the file…", ty::CONTROL, colors().soft))),
            );
        };
        let editors = self.editors.as_ref().expect("open workshop has editors");
        let name = editors.inputs["module_title"].value(cx);
        page = page.child(
            row()
                .justify_between()
                .items_start()
                .gap(px(space::SM))
                .child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .gap(px(space::TINY))
                        .child(title(
                            if name.trim().is_empty() {
                                "Untitled draft".into()
                            } else {
                                name
                            },
                            ty::SECTION,
                        ))
                        .when(wide || self.section != Section::Preview, |v| {
                            v.child(txt("Course workshop", ty::META, colors().soft))
                        })
                        .when_some(self.opened_from.as_ref(), |v, source| {
                            v.child(txt(
                                format!("Opened from {source}"),
                                ty::META,
                                colors().soft,
                            ))
                        }),
                )
                .child(back),
        );
        if let Some(replacement) = self.replacing {
            let label = match replacement {
                Action::ReplaceOpen => "Choose another file",
                Action::ReplaceStarter => "Use example lesson",
                _ => "Create new draft",
            };
            page = page.child(card().p(px(space::MD)).gap(px(space::SM))
                .child(title("Replace the current draft?", ty::ROW_TITLE))
                .child(txt("Save a draft first if you want to keep this version. Replacing it discards unsaved work.", ty::CONTROL, colors().soft))
                .child(row().flex_wrap().gap(px(space::XS))
                    .child(action("Keep draft", "", Action::CancelReplace, false))
                    .child(action(label, "", replacement, true))));
        }
        let tabs = kit::segments(
            cx,
            "workshop-section",
            [
                ("Path details", Section::Path),
                ("Lesson editor", Section::Lesson),
                ("Learner preview", Section::Preview),
            ]
            .into_iter()
            .map(|(label, section)| {
                (
                    label,
                    label.to_owned(),
                    self.section == section,
                    Act::Workshop(Action::Section(section)),
                )
            })
            .collect(),
        );
        let tools = row()
            .flex_wrap()
            .gap(px(space::XS))
            .child(action_menu(
                cx,
                "workshop-file-menu",
                "File".into(),
                vec![
                    ("New draft".into(), false, Act::Workshop(Action::New)),
                    (
                        "Use example lesson".into(),
                        false,
                        Act::Workshop(Action::Starter),
                    ),
                    (
                        "Open draft or module".into(),
                        false,
                        Act::Workshop(Action::Open),
                    ),
                    (
                        "Validate module".into(),
                        false,
                        Act::Workshop(Action::Validate),
                    ),
                ],
            ))
            .child(action("Save draft…", "save", Action::SaveDraft, true))
            .child(action("Export module", "download", Action::Export, false));
        page = page
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(space::XS))
                    .child(tabs)
                    .child(tools),
            )
            .child(txt(
                if wide || self.section != Section::Preview {
                    "Save drafts before quitting or switching accounts. Export checks and creates a separate module."
                } else {
                    "Save drafts before quitting or switching accounts."
                },
                ty::META,
                colors().soft,
            ))
            .children(self.notice())
            .when(self.busy, |v| {
                v.child(txt("Preparing the file…", ty::CONTROL, colors().soft))
            })
            .child(rule());
        if self.section == Section::Preview {
            return page.child(material::reveal(
                "workshop-preview",
                self.preview(document, cx, large),
            ));
        }
        let editor = match self.section {
            Section::Path => self.path_form(editors, &document.snapshot(), cx),
            Section::Lesson => self.lesson_form(editors, document, cx),
            Section::Preview => unreachable!(),
        };
        if wide {
            return page.child(
                row()
                    .items_start()
                    .gap(px(space::XL))
                    .child(self.sequence(document, cx).w(px(242.)).flex_none())
                    .child(editor.flex_1().min_w_0()),
            );
        }
        let (_, chapter, lesson) = document.selection();
        let current = editors.inputs["lesson_title"].value(cx);
        let label = if current.trim().is_empty() {
            "Untitled lesson".to_owned()
        } else {
            current
        };
        page.child(
            row()
                .justify_between()
                .gap(px(space::XS))
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .child(txt(
                            format!("Chapter {} · Lesson {}", chapter + 1, lesson + 1),
                            ty::META,
                            colors().soft,
                        ))
                        .child(
                            txt(label, ty::CONTROL, colors().ink)
                                .font_weight(FontWeight::MEDIUM)
                                .truncate(),
                        ),
                )
                .child(
                    action(
                        if self.sequence_open {
                            "Hide sequence"
                        } else {
                            "Show sequence"
                        },
                        if self.sequence_open {
                            "chevron-up"
                        } else {
                            "chevron-down"
                        },
                        Action::ToggleSequence,
                        false,
                    )
                    .aria_expanded(self.sequence_open),
                ),
        )
        .when(self.sequence_open, |v| {
            v.child(self.sequence(document, cx)).child(rule())
        })
        .child(editor)
    }

    fn sequence(&self, doc: &Document, cx: &Cx) -> Div {
        let (current_course, current_chapter, current_lesson) = doc.selection();
        let action =
            |label, symbol, action| button(cx, label, symbol, Act::Workshop(action), false);
        let tree_row = |label: String, selected: bool, context: bool, indent: f32, action| {
            key_tap(cx, label.clone(), Act::Workshop(action))
                .aria_selected(selected)
                .flex()
                .items_center()
                .min_w_0()
                .min_h(px(34.))
                .px(px(space::XS))
                .pl(px(indent))
                .rounded(px(radius::CONTROL))
                .hover(|v| v.bg(rgb(colors().hover)))
                .when(selected, |v| {
                    v.bg(rgb(colors().selected))
                        .border_1()
                        .border_color(rgb(colors().strong_edge))
                })
                .child(
                    txt(
                        label,
                        ty::CONTROL,
                        if selected || context {
                            colors().ink
                        } else {
                            colors().soft
                        },
                    )
                    .when(selected || context, |v| v.font_weight(FontWeight::SEMIBOLD))
                    .flex_1()
                    .min_w_0(),
                )
        };
        let mut list = col()
            .min_w_0()
            .gap(px(space::XXS))
            .child(title("Course sequence", ty::ROW_TITLE));
        for (i, course) in doc.module().courses.iter().enumerate() {
            let selected = i == current_course;
            let label = format!(
                "{}  {}",
                i + 1,
                if course.title.is_empty() {
                    "Untitled course"
                } else {
                    &course.title
                }
            );
            if course
                .chapters
                .first()
                .and_then(|h| h.lessons.first())
                .is_some()
            {
                list = list.child(tree_row(
                    label,
                    false,
                    selected,
                    space::XS,
                    Action::Select(i, 0, 0),
                ));
            } else {
                list = list.child(txt(label, ty::CONTROL, colors().soft));
            }
            if !selected {
                continue;
            }
            for (j, chapter) in course.chapters.iter().enumerate() {
                let selected = j == current_chapter;
                let label = if chapter.title.is_empty() {
                    "Untitled chapter"
                } else {
                    &chapter.title
                };
                if !chapter.lessons.is_empty() {
                    list = list.child(tree_row(
                        label.to_owned(),
                        false,
                        selected,
                        space::LG,
                        Action::Select(i, j, 0),
                    ));
                } else {
                    list = list.child(txt(label.to_owned(), ty::CONTROL, colors().soft));
                }
                if !selected {
                    continue;
                }
                for (k, lesson) in chapter.lessons.iter().enumerate() {
                    let label = format!(
                        "{}. {}",
                        k + 1,
                        if lesson.title.is_empty() {
                            "Untitled lesson"
                        } else {
                            &lesson.title
                        }
                    );
                    list = list.child(tree_row(
                        label,
                        k == current_lesson,
                        false,
                        space::XL,
                        Action::Select(i, j, k),
                    ));
                }
            }
        }
        let courses = &doc.module().courses;
        let chapters = &courses[current_course].chapters;
        let lesson_count = chapters[current_chapter].lessons.len();
        let mut moves = Vec::new();
        if current_chapter > 0 {
            moves.push((
                "Move chapter earlier".into(),
                false,
                Act::Workshop(Action::MoveChapter(-1)),
            ));
        }
        if current_chapter + 1 < chapters.len() {
            moves.push((
                "Move chapter later".into(),
                false,
                Act::Workshop(Action::MoveChapter(1)),
            ));
        }
        if current_course > 0 {
            moves.push((
                "Move course earlier".into(),
                false,
                Act::Workshop(Action::MoveCourse(-1)),
            ));
        }
        if current_course + 1 < courses.len() {
            moves.push((
                "Move course later".into(),
                false,
                Act::Workshop(Action::MoveCourse(1)),
            ));
        }
        list.child(rule())
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XXS))
                    .child(action_menu(
                        cx,
                        "workshop-add-lesson",
                        "Add lesson".into(),
                        vec![
                            (
                                "Short answer".into(),
                                false,
                                Act::Workshop(Action::AddLesson),
                            ),
                            (
                                "Multiple choice".into(),
                                false,
                                Act::Workshop(Action::AddChoiceLesson),
                            ),
                            (
                                "Copy this lesson".into(),
                                false,
                                Act::Workshop(Action::DuplicateLesson),
                            ),
                        ],
                    ))
                    .child(action("Add chapter", "plus", Action::AddChapter))
                    .child(action("Add course", "plus", Action::AddCourse)),
            )
            .when(lesson_count > 1 || !moves.is_empty(), |v| {
                v.child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XXS))
                        .when(!moves.is_empty(), |v| {
                            v.child(action_menu(
                                cx,
                                "workshop-reorder",
                                "Reorder chapters or courses".into(),
                                moves,
                            ))
                        })
                        .when(current_lesson > 0, |v| {
                            v.child(action("Move earlier", "chevron-up", Action::MoveLesson(-1)))
                        })
                        .when(current_lesson + 1 < lesson_count, |v| {
                            v.child(action("Move later", "chevron-down", Action::MoveLesson(1)))
                        }),
                )
            })
            .when(doc.module().ordered().nth(1).is_some(), |v| {
                if self.remove_pending {
                    let course = &doc.module().courses[current_course];
                    let chapter = &course.chapters[current_chapter];
                    let detail = if chapter.lessons.len() == 1 && course.chapters.len() == 1 {
                        "This also removes its empty chapter and course."
                    } else if chapter.lessons.len() == 1 {
                        "This also removes its empty chapter."
                    } else {
                        "The selected lesson will be removed from this draft."
                    };
                    v.child(
                        col()
                            .gap(px(space::XS))
                            .child(txt(detail, ty::CONTROL, colors().soft))
                            .child(
                                row()
                                    .flex_wrap()
                                    .gap(px(space::XS))
                                    .child(action("Cancel", "", Action::CancelRemoveLesson))
                                    .child(action(
                                        "Remove lesson",
                                        "trash-2",
                                        Action::RemoveLesson,
                                    )),
                            ),
                    )
                } else {
                    v.child(link(
                        cx,
                        "Remove lesson…",
                        Act::Workshop(Action::RequestRemoveLesson),
                    ))
                }
            })
    }

    fn path_form(&self, edit: &Editors, fields: &Fields, cx: &Cx) -> Div {
        col().min_w_0().gap(px(space::MD))
            .child(title("Path details", ty::SECTION))
            .child(txt("Explain who the path is for and what a learner will be able to do. Start with an achievable outcome.", ty::BODY, colors().soft))
            .child(edit.field("module_title", "Path title", 37., self.busy))
            .child(edit.field("module_description", "Purpose and context", 96., self.busy))
            .child(edit.field("objectives", "Learning objectives (one per line)", 96., self.busy))
            .child(edit.field("prerequisites", "Prerequisites (one per line, if needed)", 74., self.busy))
            .child(edit.field("author", "Author", 37., self.busy))
            .child(edit.field("license", "License", 37., self.busy))
            .child(edit.field("category", "Subject", 37., self.busy))
            .child(edit.field("difficulty", "Difficulty (Beginner, Intermediate, Advanced or Mixed)", 37., self.busy))
            .child(edit.field("minutes", "Estimated minutes", 37., self.busy))
            .child(txt(format!("Module ID  {}", fields.module_id), ty::META, colors().soft))
            .child(rule())
            .child(title("Selected course and chapter", ty::ROW_TITLE))
            .child(edit.field("course_title", "Course title", 37., self.busy))
            .child(edit.field("course_section", "Section", 37., self.busy))
            .child(edit.field("course_description", "Course purpose or project", 96., self.busy))
            .child(chip(cx, "Project course", fields.project, Act::Workshop(Action::ToggleProject)))
            .child(edit.field("chapter_title", "Chapter title", 37., self.busy))
    }

    fn lesson_form(&self, edit: &Editors, doc: &Document, cx: &Cx) -> Div {
        let fields = doc.snapshot();
        let mut form = col().min_w_0().gap(px(space::MD))
            .child(title("Lesson editor", ty::SECTION))
            .child(edit.field("lesson_title", "Lesson title", 37., self.busy))
            .child(edit.field("primer", "First principles (optional)", 96., self.busy))
            .child(txt("Introduce the idea simply. Give a brief reason it matters or where it came from, then build the fundamentals.", ty::CONTROL, colors().soft))
            .child(edit.field("body", "Explanation", 192., self.busy))
            .child(edit.field("example", "Worked example", 126., self.busy))
            .child(txt("Leave a blank line between steps. Learners can predict what happens before they reveal the next one.", ty::CONTROL, colors().soft))
            .child(rule())
            .child(title("Practice exercise", ty::ROW_TITLE))
            .child(edit.field("task", "Learner task", 110., self.busy));
        form = if fields.short_answer {
            form.child(edit.field("solution", "Expected answer", 37., self.busy))
        } else if fields.choice {
            let options = edit.inputs.get("options").map(|entry| entry.value(cx));
            let answer = fields.solution;
            let (course, chapter, lesson) = doc.selection();
            let existing = &doc.module().courses[course].chapters[chapter].lessons[lesson]
                .exercise
                .options;
            let values: Vec<String> =
                if let Some(options) = options.filter(|options| options != &fields.options) {
                    options
                        .lines()
                        .map(str::trim)
                        .filter(|line| !line.is_empty())
                        .map(str::to_owned)
                        .collect()
                } else {
                    existing.clone()
                };
            let selected = values.iter().any(|value| value == &answer);
            let menu = values
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    (
                        label.clone(),
                        label == &answer,
                        Act::Workshop(Action::ChooseSolution(index)),
                    )
                })
                .collect();
            form = form
                .child(if !fields.line_choices {
                    col().gap(px(space::XS))
                        .child(txt("These choices include line breaks or spacing. You can select an answer here and edit the original formatting in the module file.", ty::CONTROL, colors().soft))
                        .children(existing.iter().enumerate().map(|(index, option)| txt(format!("{}. {}", index+1, option), ty::BODY, colors().ink)))
                } else {
                    edit.field("options", "Answer choices (one per line)", 110., self.busy)
                })
                .child(
                    txt("Correct answer", ty::CONTROL, colors().ink)
                        .font_weight(FontWeight::MEDIUM),
                );
            if values.is_empty() {
                form.child(txt(
                    "Add choices above, then choose the correct answer.",
                    ty::CONTROL,
                    colors().soft,
                ))
            } else {
                form.child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .child(action_menu(
                            cx,
                            "workshop-correct-answer",
                            "Choose correct answer".into(),
                            menu,
                        ))
                        .child(
                            txt(
                                if selected {
                                    answer
                                } else {
                                    "No valid choice selected".into()
                                },
                                ty::CONTROL,
                                if selected {
                                    colors().green
                                } else {
                                    colors().accent
                                },
                            )
                            .flex_1()
                            .min_w_0(),
                        ),
                )
            }
        } else {
            form.child(txt(format!("Existing {} exercise. Its answer, options, tests and code are preserved by this draft.", fields.exercise_kind), ty::CONTROL, colors().soft))
        };
        form.child(edit.field("hint", "Hint", 86., self.busy))
            .child(edit.field("feedback", "Explanation after answering", 110., self.busy))
            .child(txt("Make the feedback explain why the answer works. For a project, break the first task into a small, testable step.", ty::CONTROL, colors().soft))
    }

    fn preview(&self, doc: &Document, cx: &Cx, large: bool) -> Div {
        let (course, chapter, lesson) = doc.selection();
        let m = doc.module();
        let c = &m.courses[course];
        let h = &c.chapters[chapter];
        let l = &h.lessons[lesson];
        let e = &l.exercise;
        let palette = colors();
        let content = |body: &str, empty| {
            if body.trim().is_empty() {
                txt(
                    empty,
                    if large { ty::READING_LARGE } else { ty::BODY },
                    palette.soft,
                )
            } else {
                reader::rich(body, large)
            }
        };
        let action = |label, symbol, action, primary| {
            button(cx, label, symbol, Act::Workshop(action), primary)
        };
        let wide = viewport().inner() >= 760.;
        let mut view = col()
            .min_w_0()
            .gap(px(if wide { space::LG } else { space::SM }))
            .when(wide, |v| {
                v.child(
                    row()
                        .flex_wrap()
                        .justify_between()
                        .gap(px(space::SM))
                        .child(title("Learner preview", ty::SECTION))
                        .child(action(
                            "Return to lesson editor",
                            "pencil",
                            Action::Section(Section::Lesson),
                            false,
                        )),
                )
            })
            .child(txt(
                "Preview only. No answer checking, code execution or recorded progress.",
                ty::CONTROL,
                palette.soft,
            ))
            .child(
                row().flex_wrap().gap(px(space::XS)).children(
                    [
                        ("Opening", PreviewStage::Opening, Action::PreviewOpening),
                        ("Reading", PreviewStage::Reading, Action::PreviewRead),
                        ("Exercise", PreviewStage::Exercise, Action::PreviewExercise),
                    ]
                    .into_iter()
                    .map(|(label, stage, action)| {
                        chip(
                            cx,
                            label,
                            self.preview_stage == stage,
                            Act::Workshop(action),
                        )
                    }),
                ),
            );
        match self.preview_stage {
            PreviewStage::Opening if l.title.trim().is_empty() || l.body.trim().is_empty() => {
                view = view.child(col().max_w(px(620.)).gap(px(space::MD))
                    .child(title("Opening needs a title and explanation", ty::ROW_TITLE))
                    .child(txt("Write these in the lesson editor to preview how a learner will begin. You can still inspect reading and practice.", ty::BODY, palette.soft))
                    .child(row().flex_wrap().gap(px(space::XS))
                        .child(action("Start reading", "arrow-right", Action::PreviewRead, true))
                        .child(action("Go to exercise", "", Action::PreviewExercise, false))));
            }
            PreviewStage::Opening => {
                view = view.child(super::orientation::opening(
                    m,
                    c,
                    h,
                    l,
                    cx,
                    Act::Workshop(Action::PreviewRead),
                    Act::Workshop(Action::PreviewExercise),
                    large,
                    None,
                ));
            }
            PreviewStage::Reading => {
                let example = super::lesson::Example::at(&l.example, self.preview_part);
                view = view.child(
                    col()
                        .max_w(px(740.))
                        .min_w_0()
                        .gap(px(space::LG))
                        .child(title(
                            if l.title.trim().is_empty() {
                                "Untitled lesson".into()
                            } else {
                                l.title.clone()
                            },
                            ty::PAGE,
                        ))
                        .when(!l.primer.trim().is_empty(), |v| {
                            v.child(title("First principles", ty::ROW_TITLE))
                                .child(reader::rich(&l.primer, large))
                        })
                        .child(content(&l.body, "Add an explanation in the lesson editor."))
                        .when(!l.example.trim().is_empty(), |v| {
                            v.child(title("Worked example", ty::ROW_TITLE))
                                .child(example.render(e.code(), large))
                                .when(self.preview_part < example.total, |v| {
                                    v.child(row().child(action(
                                        "Next step",
                                        "arrow-right",
                                        Action::PreviewExample,
                                        false,
                                    )))
                                })
                        })
                        .child(row().child(action(
                            "Go to exercise",
                            "arrow-right",
                            Action::PreviewExercise,
                            true,
                        ))),
                );
            }
            PreviewStage::Exercise => {
                let mut exercise = col()
                    .max_w(px(740.))
                    .min_w_0()
                    .gap(px(space::MD))
                    .child(title("Your task", ty::ROW_TITLE))
                    .child(content(
                        &e.task,
                        "Add a task to give the learner something to try.",
                    ));
                if e.kind == "answer" {
                    exercise = exercise.child(
                        Input::new(&self.preview_input)
                            .aria_label("Answer")
                            .h(px(40.)),
                    );
                } else if e.kind == "pick" && !e.options.is_empty() {
                    exercise =
                        exercise.children(e.options.iter().enumerate().map(|(index, label)| {
                            key_tap(
                                cx,
                                label.clone(),
                                Act::Workshop(Action::PreviewChoice(index)),
                            )
                            .aria_selected(self.preview_choice == Some(index))
                            .flex()
                            .items_center()
                            .min_w_0()
                            .min_h(px(40.))
                            .p(px(space::MD))
                            .rounded(px(radius::CONTROL))
                            .border_1()
                            .border_color(rgb(if self.preview_choice == Some(index) {
                                palette.accent
                            } else {
                                palette.edge
                            }))
                            .when(self.preview_choice == Some(index), |v| {
                                v.bg(rgb(palette.selected))
                            })
                            .hover(|v| v.bg(rgb(palette.hover)))
                            .child(txt(label.clone(), ty::BODY, palette.ink).flex_1().min_w_0())
                        }));
                } else if e.code() {
                    exercise = exercise.child(txt("Read-only starter code. Run and submission controls belong to the installed lesson.", ty::CONTROL, palette.soft))
                        .child(preview_code("Starter code", &e.starter, large))
                        .children(e.files.iter().map(|(name, body)| preview_code(name, body, large)));
                } else {
                    exercise = exercise.child(txt(format!("{} exercise. Its interactive runtime is available in the installed lesson.", e.label()), ty::CONTROL, palette.soft));
                }
                view = view.child(exercise
                    .child(row().flex_wrap().gap(px(space::XS))
                        .child(action(if self.hint { "Hide hint" } else { "Get a hint" }, "", Action::RevealHint, false))
                        .child(action(if self.answer { "Hide feedback" } else { "Preview feedback" }, "", Action::RevealAnswer, true)))
                    .when(self.hint, |v| v.child(content(&e.hint, "No hint written yet.")))
                    .when(self.answer, |v| v.child(txt("Authored feedback", ty::CONTROL, palette.accent).font_weight(FontWeight::SEMIBOLD))
                        .when(matches!(e.kind.as_str(), "answer" | "pick"), |v| v.child(txt(format!("Expected answer: {}", e.solution), ty::CONTROL, palette.soft)))
                        .child(content(&e.feedback, "No feedback written yet. Explain the first useful step of the reasoning.")))
                    .child(row().child(action("Back to reading", "arrow-left", Action::PreviewRead, false))));
            }
        }
        view.child(rule()).child(
            col()
                .gap(px(space::XS))
                .child(title("Before you export", ty::ROW_TITLE))
                .children(
                    doc.guidance()
                        .into_iter()
                        .map(|advice| txt(advice, ty::CONTROL, palette.soft)),
                ),
        )
    }
}

fn preview_code(name: &str, body: &str, large: bool) -> Div {
    col()
        .min_w_0()
        .gap(px(space::XS))
        .child(txt(name.to_owned(), ty::CONTROL, colors().soft))
        .child(
            div()
                .id(SharedString::from(format!("workshop-code-{name}")))
                .w_full()
                .min_w_0()
                .max_h(px(240.))
                .overflow_y_scroll()
                .border_1()
                .border_color(rgb(colors().edge))
                .bg(material::fill(material::Level::Well))
                .rounded(px(radius::CONTROL))
                .child(
                    div().w_full().min_w_0().overflow_x_scrollbar().child(
                        mono(body.to_owned())
                            .whitespace_nowrap()
                            .p(px(space::SM))
                            .text_size(px(if large {
                                ty::READING_LARGE as f32
                            } else {
                                ty::CONTROL as f32
                            })),
                    ),
                ),
        )
}

impl Hall {
    pub(in crate::ui) fn workshop_action(&mut self, action: Action, w: &mut Window, cx: &mut Cx) {
        let Some(studio) = self.workshop.as_mut() else {
            return;
        };
        if studio.busy {
            return;
        }
        if matches!(
            action,
            Action::Section(_)
                | Action::Select(..)
                | Action::AddLesson
                | Action::AddChoiceLesson
                | Action::DuplicateLesson
                | Action::RemoveLesson
                | Action::AddCourse
                | Action::AddChapter
                | Action::New
                | Action::Starter
                | Action::PreviewOpening
                | Action::PreviewRead
                | Action::PreviewExercise
                | Action::Validate
                | Action::SaveDraft
                | Action::Export
        ) {
            self.scroll.set_offset(Point::default());
        }
        studio.message = None;
        if matches!(
            action,
            Action::RequestRemoveLesson | Action::CancelRemoveLesson
        ) {
            studio.remove_pending = matches!(action, Action::RequestRemoveLesson);
            cx.notify();
            return;
        }
        if matches!(action, Action::RemoveLesson) && !studio.remove_pending {
            return;
        }
        studio.remove_pending = false;
        if matches!(action, Action::ToggleSequence) {
            studio.sequence_open = !studio.sequence_open;
            cx.notify();
            return;
        }
        if matches!(
            action,
            Action::PreviewOpening
                | Action::PreviewRead
                | Action::PreviewExercise
                | Action::PreviewExample
                | Action::PreviewChoice(_)
                | Action::RevealHint
                | Action::RevealAnswer
        ) {
            match action {
                Action::PreviewOpening => studio.preview_stage = PreviewStage::Opening,
                Action::PreviewRead => studio.preview_stage = PreviewStage::Reading,
                Action::PreviewExercise => studio.preview_stage = PreviewStage::Exercise,
                Action::PreviewExample => {
                    studio.preview_part = studio.preview_part.saturating_add(1)
                }
                Action::PreviewChoice(index) => {
                    studio.preview_choice = Some(index);
                    studio.answer = false;
                }
                Action::RevealHint => studio.hint = !studio.hint,
                Action::RevealAnswer => studio.answer = !studio.answer,
                _ => {}
            }
            cx.notify();
            return;
        }
        if matches!(action, Action::New | Action::Starter | Action::Open)
            && studio.document.is_some()
        {
            studio.replacing = Some(match action {
                Action::Starter => Action::ReplaceStarter,
                Action::Open => Action::ReplaceOpen,
                _ => Action::ReplaceNew,
            });
            cx.notify();
            return;
        }
        match action {
            Action::CancelReplace => {
                studio.replacing = None;
            }
            Action::New | Action::ReplaceNew => studio.set_document(Document::new(), None, w, cx),
            Action::Starter | Action::ReplaceStarter => match Document::starter() {
                Ok(document) => {
                    studio.set_document(document, None, w, cx);
                    studio.section = Section::Lesson;
                }
                Err(error) => studio.message = Some((true, format!("{error:#}"))),
            },
            Action::Open | Action::ReplaceOpen => {
                studio.busy = true;
                studio.replacing = None;
                let scope = Arc::downgrade(&studio.scope);
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some("Open a draft or module".into()),
                });
                cx.spawn_in(w, async move |this, cx| {
                    let result = match picker.await {
                        Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                            Some(path) if scope.strong_count() != 0 => Some(
                                cx.background_executor()
                                    .spawn(async move {
                                        let source = path
                                            .file_name()
                                            .map(|name| name.to_string_lossy().into_owned());
                                        Document::open(&path).map(|document| (document, source))
                                    })
                                    .await,
                            ),
                            Some(_) => return,
                            None => None,
                        },
                        Ok(Ok(None)) => None,
                        Ok(Err(error)) => {
                            Some(Err(anyhow::anyhow!("Could not open the file: {error}")))
                        }
                        Err(_) => {
                            Some(Err(anyhow::anyhow!("The file dialog closed unexpectedly.")))
                        }
                    };
                    if let Some(this) = this.upgrade() {
                        this.update_in(cx, |s, w, cx| {
                            if let Some(studio) = s
                                .workshop
                                .as_mut()
                                .filter(|studio| scope.ptr_eq(&Arc::downgrade(&studio.scope)))
                            {
                                studio.busy = false;
                                if let Some(result) = result {
                                    match result {
                                        Ok((document, source)) => {
                                            studio.set_document(document, source, w, cx)
                                        }
                                        Err(error) => {
                                            studio.message = Some((true, format!("{error:#}")))
                                        }
                                    }
                                }
                            }
                            cx.notify();
                        })
                        .ok();
                    }
                })
                .detach();
            }
            _ => {
                if let Err(error) = studio.commit(cx) {
                    studio.message = Some((true, format!("{error:#}")));
                    cx.notify();
                    return;
                }
                studio.replacing = None;
                let Some(document) = studio.document.as_mut() else {
                    return;
                };
                let result = match action {
                    Action::Section(section) => {
                        studio.section = section;
                        Ok(())
                    }
                    Action::Select(i, j, k) => {
                        if document.select(i, j, k) {
                            studio.section = Section::Lesson;
                            studio.sequence_open = false;
                            studio.reload_editors(w, cx);
                        }
                        Ok(())
                    }
                    Action::AddCourse => document.add_course(),
                    Action::AddChapter => document.add_chapter(),
                    Action::AddLesson => document.add_lesson(),
                    Action::AddChoiceLesson => document.add_choice_lesson(),
                    Action::DuplicateLesson => document.duplicate_lesson(),
                    Action::RemoveLesson => document.remove_selected_lesson(),
                    Action::ChooseSolution(index) => {
                        let (course, chapter, lesson) = document.selection();
                        if let Some(answer) = document.module().courses[course].chapters[chapter]
                            .lessons[lesson]
                            .exercise
                            .options
                            .get(index)
                            .cloned()
                        {
                            let mut fields = document.snapshot();
                            fields.solution = answer;
                            document.apply(fields)
                        } else {
                            Err(anyhow::anyhow!(
                                "Choose an answer from the current options."
                            ))
                        }
                    }
                    Action::MoveLesson(delta) => {
                        if document.move_lesson(delta) {
                            studio.reload_editors(w, cx);
                        }
                        Ok(())
                    }
                    Action::MoveChapter(delta) => {
                        document.move_chapter(delta);
                        Ok(())
                    }
                    Action::MoveCourse(delta) => {
                        document.move_course(delta);
                        Ok(())
                    }
                    Action::ToggleProject => {
                        let mut fields = document.snapshot();
                        fields.project = !fields.project;
                        document.apply(fields)
                    }
                    Action::Validate | Action::SaveDraft | Action::Export => {
                        studio.prepare(action, cx);
                        Ok(())
                    }
                    _ => Ok(()),
                };
                if let Err(error) = result {
                    studio.message = Some((true, format!("{error:#}")));
                } else if matches!(
                    action,
                    Action::AddCourse
                        | Action::AddChapter
                        | Action::AddLesson
                        | Action::AddChoiceLesson
                        | Action::DuplicateLesson
                        | Action::RemoveLesson
                ) {
                    studio.section = Section::Lesson;
                    studio.sequence_open = false;
                    studio.reload_editors(w, cx);
                }
            }
        }
        cx.notify();
    }
}
