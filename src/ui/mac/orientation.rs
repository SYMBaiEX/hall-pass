use super::*;

const INTRO_LIMIT: usize = 350;

// Preserve authored prose and stop on a complete sentence. Long passages and
// figures belong to the reader, where the whole argument remains available.
fn excerpt(body: &str, limit: usize) -> Option<&str> {
    let paragraph = body.split("\n\n").map(str::trim).find(|p| {
        !p.is_empty()
            && !p.starts_with(['#', '>', '-'])
            && !p.starts_with("~~~")
            && !p.starts_with("```")
    })?;
    if paragraph.chars().count() <= limit {
        return Some(paragraph);
    }
    let boundary = paragraph
        .char_indices()
        .take(limit)
        .filter(|(i, ch)| {
            matches!(*ch, '.' | '?' | '!') && paragraph[*i + 1..].starts_with(char::is_whitespace)
        })
        .last()
        .map(|(i, _)| i + 1)?;
    Some(&paragraph[..boundary])
}

fn approach(m: &Module, l: &Lesson) -> &'static str {
    match (m.id.as_str(), l.id.as_str()) {
        ("org.hallpass.general", "ge01-arithmetic-with-meaning") => {
            return "Each minute the pump takes out 2 litres. Predict where the water will be after three minutes, then add 1 litre back just once.";
        }
        ("org.hallpass.web", "python-hello-night-shift") => {
            return "Predict the operator’s first message. Run the starter, compare its output with your prediction, and then edit the program.";
        }
        ("org.hallpass.ai", "ml-first-what-makes-a-system-learn") => {
            return "Follow the weather station’s example on paper. Identify what it measures and what it reports before comparing the two systems.";
        }
        ("org.hallpass.cs", "cs01-algorithms-across-cultures") => {
            return "Try the written instructions on paper with a small starting number. Compare your result with someone following the same procedure.";
        }
        _ => {}
    }
    if l.exercise.code() {
        "Predict what the starter will do before running it. Change one thing at a time and compare the result."
    } else if l.exercise.portfolio() {
        "Start with a claim you can defend. Keep the evidence beside your draft and explain the connection."
    } else if l.exercise.lab() {
        "Change one setting, predict the result, then test it. A result that surprises you is worth investigating."
    } else if l.exercise.kind == "order" {
        "Ask what each step needs from the previous one. Explain the order before checking it."
    } else {
        "Work through the example in your own words before answering. Be able to explain why your answer makes sense."
    }
}

fn preparation(m: &Module, l: &Lesson) -> Option<String> {
    if l.primer.trim().is_empty() {
        return None;
    }
    // Starter descriptions refer to the actual exercises in these primers.
    let note = match (m.id.as_str(), l.id.as_str()) {
        ("org.hallpass.general", "ge01-arithmetic-with-meaning") => {
            "Refresh place value with pencils, bundles and boxes before counting water."
        }
        ("org.hallpass.web", "python-hello-night-shift") => {
            "Practice telling one space from two before you edit the program."
        }
        _ => return excerpt(&l.primer, 180).map(str::to_owned),
    };
    Some(note.to_owned())
}

fn upcoming_project<'a>(module: &'a Module, course: &Course) -> Option<&'a Course> {
    let index = module
        .courses
        .iter()
        .position(|item| item.id == course.id)?;
    module.courses[index + 1..].iter().find(|item| item.project)
}

fn history(l: &Lesson, introduction: &str) -> Option<String> {
    // The published history passage is already part of the lesson. Only
    // surface a brief, distinct paragraph marked by explicit historical dates.
    if l.sources.is_empty() {
        return None;
    }
    l.body
        .split("\n\n")
        .skip(1)
        .take(5)
        .map(str::trim)
        .find(|p| {
            !p.starts_with(['#', '>', '-'])
                && !p.starts_with("~~~")
                && !p.starts_with("```")
                && !introduction.contains(*p)
                && p.chars().count() <= 270
                && {
                    let lower = p.to_lowercase();
                    lower.contains("century,")
                        || lower.contains("century.")
                        || lower.contains("century ")
                        || lower.contains(" bce")
                        || lower.contains(" ce,")
                }
        })
        .map(str::to_owned)
}

fn continuation<'a>(
    m: &'a Module,
    c: &Course,
    h: &Chapter,
    l: &Lesson,
) -> Option<(&'a str, &'static str)> {
    let mut found = false;
    for course in &m.courses {
        for chapter in &course.chapters {
            for lesson in &chapter.lessons {
                if found {
                    let context = if course.id != c.id {
                        "Next in this path"
                    } else if chapter.id != h.id {
                        "Next chapter begins with"
                    } else {
                        "Next lesson"
                    };
                    return Some((lesson.title.as_str(), context));
                }
                found = course.id == c.id && chapter.id == h.id && lesson.id == l.id;
            }
        }
    }
    None
}

impl Pump {
    fn illustration(self, cx: &Cx, width: f32) -> Option<Div> {
        let litres = self.litres();
        let (label, status) = match self.0 {
            0 => ("Pump 2 L", "Start · 8 L".to_owned()),
            4 => ("Start over", "Refilled · 3 L".to_owned()),
            minute => (
                if minute == 3 { "Add 1 L" } else { "Pump 2 L" },
                format!("{minute} min · {litres} L"),
            ),
        };
        Some(
            col()
                .items_center()
                .flex_none()
                .gap(px(space::TINY))
                .child(sampler::tank_art(litres, width)?)
                .child(
                    txt(status.clone(), ty::CONTROL, colors().ink)
                        .id("intro-tank-level")
                        .role(Role::Status)
                        .aria_label(status),
                )
                .child(
                    key_button(cx, label, "", Act::TryPump, false).aria_label(if self.0 < 3 {
                        "Pump for one minute and remove two litres"
                    } else {
                        label
                    }),
                ),
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn opening(
    m: &Module,
    c: &Course,
    h: &Chapter,
    l: &Lesson,
    cx: &Cx,
    read: Act,
    practice: Act,
    large: bool,
    pump: Option<Pump>,
) -> Div {
    let palette = colors();
    let width = viewport().inner();
    let wide = width >= 760.;
    let inset = if wide { 32. } else { 14. };
    let reading = if large {
        ty::READING_LARGE
    } else {
        ty::READING
    };
    let introduction = excerpt(&l.body, INTRO_LIMIT).unwrap_or(c.description.as_str());
    let art_width = if wide {
        (width * 0.25).clamp(174., 230.)
    } else if width >= 500. {
        146.
    } else {
        108.
    };
    // The tank and detector illustrate the actual situation in these openings.
    // The sampler flower and search examples belong to other learning tasks.
    let art = match (m.id.as_str(), l.id.as_str()) {
        ("org.hallpass.general", "ge01-arithmetic-with-meaning") if width >= 440. => pump
            .and_then(|state| state.illustration(cx, art_width))
            .or_else(|| sampler::lesson_art(&l.id, art_width)),
        ("org.hallpass.ai", "ml-first-what-makes-a-system-learn") if width >= 440. => {
            sampler::lesson_art(&l.id, art_width)
        }
        _ => None,
    };
    let has_art = art.is_some();
    let heading = title(l.title.clone(), if wide { ty::HERO } else { ty::SECTION });
    let actions = row()
        .flex_wrap()
        .gap(px(space::SM))
        .child(button(cx, "Start reading", "arrow-right", read, true).min_h(px(40.)))
        .child(button(cx, "Go to exercise", "", practice, false).min_h(px(40.)));
    // Keep the introduction and the next action together. On wide screens the
    // illustration shares their group with the title, instead of making a
    // separate row whose height pushes the text apart.
    let text = col()
        .min_w_0()
        .max_w(px(660.))
        .gap(px(space::SM))
        .child(reader::rich(introduction, large))
        .child(actions);
    let hero = match art {
        Some(art) if wide => row()
            .items_center()
            .gap(px(32.))
            .child(
                col()
                    .min_w_0()
                    .flex_1()
                    .max_w(px(660.))
                    .gap(px(space::MD))
                    .child(heading)
                    .child(text),
            )
            .child(art),
        Some(art) => col().min_w_0().gap(px(space::SM)).child(heading).child(
            row()
                .items_start()
                .gap(px(space::SM))
                .child(text.flex_1())
                .child(art),
        ),
        None => col()
            .min_w_0()
            .gap(px(space::SM))
            .child(heading)
            .child(text),
    };

    let hero = material::surface(hero, Level::Hero)
        .rounded(px(look().corner(radius::CARD)))
        .p(px(if wide { space::LG } else { space::SM }));
    let mut guide = col()
        .min_w_0()
        .max_w(px(640.))
        .gap(px(space::XS))
        .child(
            row()
                .gap(px(space::XS))
                .child(icon("lightbulb", mark::MEDIUM, emblem(&m.id).1))
                .child(title("Try this first", ty::SMALL_TITLE)),
        )
        .child(txt(approach(m, l), reading, palette.ink));
    if let Some(note) = preparation(m, l) {
        guide = guide.child(
            col()
                .mt(px(space::SM))
                .gap(px(space::TINY))
                .child(txt("First principles", ty::META, palette.soft))
                .child(reader::rich(&note, large)),
        );
    }
    // These are published path requirements, not an inferred readiness test.
    if !m.prerequisites.is_empty() {
        guide = guide.child(
            col()
                .mt(px(space::SM))
                .gap(px(space::TINY))
                .child(txt("Path prerequisites", ty::META, palette.soft))
                .children(
                    m.prerequisites
                        .iter()
                        .map(|item| txt(item.clone(), reading, palette.soft)),
                ),
        );
    }
    if let Some(context) = history(l, introduction) {
        guide = guide.child(
            col()
                .mt(px(space::MD))
                .gap(px(space::XS))
                .child(title("Historical context", ty::SMALL_TITLE))
                .child(reader::rich(&context, large)),
        );
    }

    let mut arc = col()
        .min_w_0()
        .gap(px(space::XS))
        .child(
            row()
                .gap(px(space::XS))
                .child(icon(
                    if c.project { "hammer" } else { "book-open" },
                    mark::MEDIUM,
                    emblem(&m.id).1,
                ))
                .child(title(
                    if c.project {
                        "Project you’re building"
                    } else {
                        "Course goal"
                    },
                    ty::SMALL_TITLE,
                )),
        )
        .when(c.title != l.title, |v| {
            v.child(txt(c.title.clone(), reading, palette.ink))
        });
    if let Some(description) = excerpt(&c.description, 300)
        && description != introduction
    {
        arc = arc.child(txt(description.to_owned(), reading, palette.soft));
    }
    if let Some((next, relation)) = continuation(m, c, h, l) {
        arc = arc.child(
            col()
                .mt(px(space::SM))
                .gap(px(space::TINY))
                .child(txt(relation, ty::META, palette.soft))
                .child(title(next.to_owned(), ty::SMALL_TITLE)),
        );
    } else {
        arc = arc.child(txt(
            "This is the last lesson in the path’s listed sequence.",
            reading,
            palette.soft,
        ));
    }
    if !c.project
        && let Some(project) = upcoming_project(m, c)
    {
        let mut project_info = col()
            .mt(px(space::SM))
            .gap(px(space::TINY))
            .child(txt("Later in this path", ty::META, palette.soft))
            .child(title(project.title.clone(), ty::SMALL_TITLE));
        if let Some(description) = excerpt(&project.description, 200) {
            project_info = project_info.child(txt(description.to_owned(), reading, palette.soft));
        }
        arc = arc.child(project_info);
    }
    if let Some(source) = l.sources.first() {
        let host = url::Url::parse(&source.url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned));
        if let Some(host) = host {
            let reference = if source.revision.is_empty() {
                host
            } else {
                format!("{host} · {}", source.revision)
            };
            arc = arc.child(
                col()
                    .mt(px(space::MD))
                    .gap(px(space::TINY))
                    .child(txt("Reading source", ty::META, palette.soft))
                    .child(txt(reference, ty::META, palette.ink)),
            );
        }
    }

    let guide = material::surface(guide, Level::Panel)
        .rounded(px(look().corner(radius::CARD)))
        .p(px(space::MD));
    let arc = material::surface(arc, Level::Tile)
        .rounded(px(look().corner(radius::CARD)))
        .p(px(space::MD));
    let content = col()
        .w_full()
        .min_w_0()
        .max_w(px(1000.))
        .mx_auto()
        .px(px(inset))
        .py(px(if wide { 32. } else { 20. }))
        .gap(px(if wide { 22. } else { 16. }));
    if wide && !has_art {
        // A text-led opening gives the actual course or project its own
        // space beside the lesson instead of reserving a blank art column.
        content.child(
            row()
                .items_start()
                .gap(px(space::MD))
                .child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .gap(px(22.))
                        .child(hero)
                        .child(guide),
                )
                .child(arc.flex_1().max_w(px(320.))),
        )
    } else {
        let lower = if wide {
            row()
                .items_start()
                .gap(px(space::MD))
                .child(guide.flex_1())
                .child(arc.flex_1().max_w(px(340.)))
        } else {
            col().gap(px(space::MD)).child(guide).child(arc)
        };
        content.child(hero).child(lower)
    }
}
