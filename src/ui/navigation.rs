use super::{navigation_tokens as nav, *};
use gpui_component::{
    button::Button,
    menu::{DropdownMenu, PopupMenuItem},
    tooltip::Tooltip,
};
use std::collections::HashSet;

struct Destination {
    label: String,
    uid: String,
    current: bool,
}

enum MenuEntry {
    #[cfg(target_os = "macos")]
    Bookmark(String, bool),
    Separator,
    Heading(String),
    Target(Destination),
}

fn destination_item(hall: &WeakEntity<Hall>, dest: &Destination) -> PopupMenuItem {
    let hall = hall.clone();
    let uid = dest.uid.clone();
    PopupMenuItem::new(dest.label.clone())
        .checked(dest.current)
        .on_click(move |_, w, app| {
            let _ = hall.update(app, |s, cx| {
                if s.p.active != uid && s.lib.lookup(&uid).is_some() {
                    s.act(Act::Go(Page::Study(uid.clone())), w, cx);
                }
            });
        })
}

fn selector(
    cx: &Cx,
    name: &'static str,
    label: String,
    detail: String,
    width: f32,
    choices: Vec<MenuEntry>,
) -> impl IntoElement + use<> {
    let hall = cx.weak_entity();
    let available =
        viewport().height - layout::STUDY_BAR - viewport().header() - nav::bar_height() - space::MD;
    let menu_width = nav::MENU_WIDTH.min(viewport().inner());
    Button::new(name)
        .accessibility_label(format!("Select {name} · {detail}"))
        .tooltip(detail)
        .label(label)
        .dropdown_caret(true)
        .w(px(width))
        .h(px(control_height()))
        .bg(rgb(colors().deep))
        .text_color(rgb(colors().ink))
        .border_color(rgb(colors().edge))
        .dropdown_menu(move |menu, _, _| {
            let mut menu = menu
                .accessibility_label(name)
                .min_w(px(menu_width))
                .max_w(px(menu_width))
                .max_h(px(available.clamp(NAV_TARGET, nav::MENU_HEIGHT)))
                .scrollable(true);
            for entry in &choices {
                let item = match entry {
                    #[cfg(target_os = "macos")]
                    MenuEntry::Bookmark(key, saved) => {
                        let hall = hall.clone();
                        let key = key.clone();
                        let label = if *saved {
                            "Remove lesson bookmark"
                        } else {
                            "Bookmark this lesson"
                        };
                        PopupMenuItem::new(label).on_click(move |_, w, app| {
                            let _ = hall.update(app, |s, cx| {
                                if matches!(&s.page, Page::Study(active) if active == &key) {
                                    s.act(Act::Bookmark, w, cx);
                                }
                            });
                        })
                    }
                    MenuEntry::Separator => PopupMenuItem::separator(),
                    MenuEntry::Heading(label) => PopupMenuItem::label(label.clone()),
                    MenuEntry::Target(dest) => destination_item(&hall, dest),
                };
                menu = menu.item(item);
            }
            menu
        })
}

const COMPACT_OUTLINE: f32 = 620.;
const NAV_TARGET: f32 = 44.;
const COMPACT_BAR: f32 = NAV_TARGET + 2.;

const COMPACT_PICKER_MAX: f32 = 320.;
const COMPACT_PICKER_MIN: f32 = 176.;
const COMPACT_SYLLABUS_LABEL_MIN: f32 = 560.;
const COMPACT_SYLLABUS_WIDTH: f32 = 104.;
const MEDIUM_PICKER_MAX: f32 = 360.;
const MEDIUM_PICKER_MIN: f32 = 240.;
const MEDIUM_TOOLBAR_CHROME: f32 = 340.;

fn control_height() -> f32 {
    if viewport().width < COMPACT_OUTLINE {
        NAV_TARGET
    } else {
        layout::ACTION
    }
}

fn compact_chrome(has_previous: bool, syllabus_label: bool) -> f32 {
    let navigation_actions = if has_previous { 3. } else { 2. } * NAV_TARGET;
    let syllabus = if syllabus_label {
        COMPACT_SYLLABUS_WIDTH
    } else {
        NAV_TARGET
    };
    let children = if has_previous { 6. } else { 5. };
    space::XS * 2. + space::XXS * (children - 1.) + navigation_actions + syllabus
}

fn compact_picker_width(width: f32, has_previous: bool, syllabus_label: bool) -> f32 {
    let available = width - compact_chrome(has_previous, syllabus_label);
    let minimum = if width < layout::MIN_WIDTH {
        NAV_TARGET
    } else {
        COMPACT_PICKER_MIN
    };
    available.clamp(minimum, COMPACT_PICKER_MAX)
}

fn medium_picker_width(width: f32) -> f32 {
    (width - MEDIUM_TOOLBAR_CHROME).clamp(MEDIUM_PICKER_MIN, MEDIUM_PICKER_MAX)
}

fn nav_icon(cx: &Cx, label: &'static str, symbol: &str, act: Act) -> Stateful<Div> {
    tap(cx, label, act)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(look().corner(radius::CONTROL)))
        .size(px(control_height()))
        .bg(rgb(colors().control_bottom))
        .hover(|v| v.bg(rgb(colors().control_hover)))
        .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
        .child(icon(symbol, mark::MEDIUM, colors().ink))
}

fn dot_range(current: usize, count: usize) -> std::ops::Range<usize> {
    let start = current
        .saturating_sub(nav::DOT_LIMIT / 2)
        .min(count.saturating_sub(nav::DOT_LIMIT));
    start..(start + nav::DOT_LIMIT).min(count)
}

// Only the two neighbors need owned keys. Borrow the unlocked lesson IDs
// for the toolbar rather than allocating every UID on each reader repaint.
struct LessonRoute<'a> {
    pos: usize,
    total_steps: usize,
    previous: Option<String>,
    following: Option<String>,
    allowed: HashSet<&'a str>,
}

impl<'a> LessonRoute<'a> {
    fn queued(seq: &'a [String], pos: usize, limit: usize, m: &Module) -> Self {
        let visible = &seq[..limit.min(seq.len())];
        Self {
            pos,
            total_steps: seq.len(),
            previous: pos.checked_sub(1).map(|i| seq[i].clone()),
            following: seq
                .get(pos + 1)
                .filter(|key| visible.contains(key))
                .cloned(),
            allowed: visible
                .iter()
                .filter_map(|id| {
                    let (module, lesson) = id.split_once('/')?;
                    (module == m.id).then_some(lesson)
                })
                .collect(),
        }
    }

    fn course(p: &Profile, m: &'a Module, current: &Lesson) -> Self {
        let path = m.path();
        let pos = path.iter().position(|v| v.id == current.id).unwrap_or(0);
        let limit = path.iter().take_while(|v| p.done(m, v)).count() + 1;
        Self {
            pos,
            total_steps: path.len(),
            previous: pos.checked_sub(1).map(|i| m.uid(path[i])),
            following: path
                .get(pos + 1)
                .filter(|_| pos + 1 < limit)
                .map(|v| m.uid(v)),
            allowed: path.iter().take(limit).map(|v| v.id.as_str()).collect(),
        }
    }
}

impl Hall {
    pub(super) fn lesson_toolbar(
        &self,
        m: &Module,
        c: &Course,
        h: &Chapter,
        l: &Lesson,
        cx: &Cx,
    ) -> (Div, (&'static str, Act)) {
        // Keep the selected plan or practice order stable after successful submissions.
        let uid = m.uid(l);
        let queued = self.queue.iter().position(|id| id == &uid);
        let practicing = queued.is_some();
        let planned = practicing && self.p.in_plan;
        let route = if let Some(pos) = queued {
            let limit = if planned {
                study::route(&self.lib)
                    .take_while(|(path, step)| self.p.done(path, step))
                    .count()
                    + 1
            } else {
                self.queue.len()
            };
            LessonRoute::queued(&self.queue, pos, limit, m)
        } else {
            LessonRoute::course(&self.p, m, l)
        };
        let LessonRoute {
            pos,
            total_steps,
            previous,
            following,
            allowed,
        } = route;
        let next = if let Some(k) = following.filter(|_| self.p.done(m, l)) {
            ("Next", Act::Go(Page::Study(k)))
        } else if planned {
            ("Study plan", Act::Go(Page::Plan))
        } else if practicing {
            let label = match self.trail.last().map(|v| &v.page) {
                Some(Page::Home | Page::Awards) => "Back to quests",
                Some(Page::Guide) => "Back to guide",
                Some(Page::Practice) => "Practice queue",
                _ => "Back",
            };
            (label, Act::Back)
        } else {
            ("Path overview", Act::Go(Page::Map(m.id.clone())))
        };
        let width = viewport().width;
        let compact_outline = width < COMPACT_OUTLINE;
        let combined_outline = width < nav::SPLIT || cfg!(target_os = "macos");
        let mut chapters = vec![];
        let mut lessons = vec![];
        let mut outline = vec![];
        #[cfg(target_os = "macos")]
        if width < 500. {
            outline.push(MenuEntry::Bookmark(
                uid.clone(),
                self.p.bookmarks.contains(&uid),
            ));
        }
        let mut chapter_number = 1;
        let mut lesson_number = 1;
        let mut current = 0;
        let mut dots = vec![];
        for (n, chapter) in c.chapters.iter().enumerate() {
            let selected = chapter.id == h.id;
            let mut first = None;
            let mut resume = None;
            let mut done = 0;
            let mut total = 0;
            let mut chapter_lessons = vec![];
            for (i, lesson) in chapter.lessons.iter().enumerate() {
                if !allowed.contains(lesson.id.as_str()) {
                    continue;
                }
                let key = m.uid(lesson);
                let passed = self.p.done(m, lesson);
                total += 1;
                first.get_or_insert_with(|| key.clone());
                if passed {
                    done += 1;
                } else {
                    resume.get_or_insert_with(|| key.clone());
                }
                let status = if passed { " · Complete" } else { "" };
                let active = key == uid;
                if combined_outline {
                    let saved = if cfg!(target_os = "macos") && self.p.bookmarks.contains(&key) {
                        " · Saved"
                    } else {
                        ""
                    };
                    let note = if cfg!(target_os = "macos")
                        && self
                            .p
                            .notes
                            .get(&key)
                            .is_some_and(|note| !note.trim().is_empty())
                    {
                        " · Notes"
                    } else {
                        ""
                    };
                    chapter_lessons.push(Destination {
                        uid: key.clone(),
                        label: format!("{}. {}{status}{saved}{note}", i + 1, lesson.title),
                        current: active,
                    });
                }
                if !selected {
                    continue;
                }
                chapter_number = n + 1;
                if active {
                    lesson_number = i + 1;
                    current = lessons.len();
                }
                lessons.push(Destination {
                    uid: key,
                    label: format!("{}. {}{status}", i + 1, lesson.title),
                    current: active,
                });
                dots.push(passed);
            }
            if let Some(target) = resume.or(first) {
                chapters.push(Destination {
                    label: format!("{}. {}   ·   {done}/{total}", n + 1, chapter.title),
                    uid: if selected { uid.clone() } else { target },
                    current: selected,
                });
            }
            if combined_outline && !chapter_lessons.is_empty() {
                if !outline.is_empty() {
                    outline.push(MenuEntry::Separator);
                }
                outline.push(MenuEntry::Heading(format!(
                    "Chapter {} · {}   ·   {done}/{total}",
                    n + 1,
                    chapter.title
                )));
                outline.extend(chapter_lessons.into_iter().map(MenuEntry::Target));
            }
        }

        // On Mac the same four waypoints stay under the pointer when moving
        // between reading, a worked example and an exercise. The outline
        // retains chapter jumps without repeating the page title.
        #[cfg(target_os = "macos")]
        if self.lesson_stage != mac::Stage::Exercise
            || (!l.exercise.portfolio() && self.notebook.is_none())
        {
            let compact = width < 850.;
            let show_bookmark = width >= 500.;
            let available = if compact { width - 237. } else { width - 627. };
            let available = if show_bookmark {
                available - control_height() - space::XS
            } else {
                available
            };
            let line = format!(
                "{}  ·  Lesson {} of {}",
                h.title,
                lesson_number,
                h.lessons.len()
            );
            let menu = selector(
                cx,
                "outline",
                line,
                format!("{} · {} · {}", c.title, h.title, l.title),
                available.clamp(122., 385.),
                outline,
            );
            let route = row()
                .min_w_0()
                .gap(px(space::XS))
                .child(nav_icon(cx, "Back", "arrow-left", Act::Back))
                .child(nav_icon(
                    cx,
                    "Course syllabus",
                    "book-open",
                    Act::Go(Page::Syllabus(m.id.clone(), c.id.clone())),
                ))
                .child(menu)
                .when(show_bookmark, |v| {
                    let (label, glyph) = if self.p.bookmarks.contains(&uid) {
                        ("Remove lesson bookmark", "bookmark-check")
                    } else {
                        ("Bookmark this lesson", "bookmark")
                    };
                    v.child(nav_icon(cx, label, glyph, Act::Bookmark))
                })
                .child(div().flex_1().min_w_0())
                .when_some(previous, |v, key| {
                    v.child(nav_icon(
                        cx,
                        "Previous lesson",
                        "chevron-left",
                        Act::Go(Page::Study(key)),
                    ))
                })
                .when(next.0 == "Next", |v| {
                    v.child(nav_icon(cx, "Next lesson", "chevron-right", next.1.clone()))
                })
                .when((planned || practicing) && next.0 != "Next", |v| {
                    v.child(nav_icon(cx, next.0, "list", next.1.clone()))
                });
            let steps = self.stage_tabs(l, cx);
            let bar = if compact {
                col().child(route.h(px(44.))).child(steps.justify_center())
            } else {
                row()
                    .child(route.flex_1())
                    .child(steps)
                    .h(px(nav::bar_height()))
            };
            return (
                bar.flex_none()
                    .px(px(space::SM))
                    .border_b_1()
                    .border_color(rgb(colors().edge)),
                next,
            );
        }

        let visible = dot_range(current, lessons.len());
        let mut track = row().relative().flex_none().when(visible.len() > 1, |v| {
            v.child(
                div()
                    .absolute()
                    .left(px(nav::DOT_HIT / 2.))
                    .right(px(nav::DOT_HIT / 2.))
                    .top(px((layout::ACTION - layout::INDICATOR) / 2.))
                    .h(px(layout::INDICATOR))
                    .bg(rgb(colors().strong_edge)),
            )
        });
        for i in visible {
            let dest = &lessons[i];
            let active = dest.current;
            let text = format!("{}{}", dest.label, if active { " · Current" } else { "" });
            let target = dest.uid.clone();
            let dot = div()
                .id(("lesson-dot", i))
                .tab_index(0)
                .role(Role::Button)
                .aria_label(text.clone())
                .tooltip(move |w, cx| Tooltip::new(text.clone()).build(w, cx))
                .flex()
                .items_center()
                .justify_center()
                .w(px(nav::DOT_HIT))
                .h(px(layout::ACTION))
                .rounded(px(look().corner(radius::CHIP)))
                .focus_visible(|v| v.border_1().border_color(rgb(colors().accent)))
                .when(!active, |v| {
                    v.cursor_pointer()
                        .hover(|v| v.bg(rgb(colors().hover)))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.act(Act::Go(Page::Study(target.clone())), w, cx)
                        }))
                })
                .child(jewel(
                    dots[i],
                    active,
                    if active { nav::CURRENT_DOT } else { nav::DOT },
                ));
            track = track.child(dot);
        }
        let narrow = nav::stacked();
        let compact = width < nav::FULL_TOOLBAR;
        let inset = if compact {
            space::XS
        } else {
            look().space(space::MD)
        };
        let gap = if compact { space::XXS } else { space::SM };
        let course = format!("Syllabus · {}", c.title);
        let position = if planned {
            "Plan  "
        } else if practicing {
            "Queue  "
        } else {
            ""
        };
        let count_label = if narrow && compact_outline {
            format!("{}/{}", pos + 1, total_steps)
        } else {
            format!("{position}{} / {}", pos + 1, total_steps)
        };
        let count = txt(count_label, ty::META, colors().soft)
            .whitespace_nowrap()
            .flex_none();
        let compact_syllabus_label = compact_outline && width >= COMPACT_SYLLABUS_LABEL_MIN;
        let mut syllabus_control = tap(
            cx,
            course.clone(),
            Act::Go(Page::Syllabus(m.id.clone(), c.id.clone())),
        )
        .tooltip(move |w, cx| Tooltip::new(course.clone()).build(w, cx))
        .flex()
        .items_center()
        .gap(px(space::XS))
        .h(px(control_height()))
        .rounded(px(look().corner(radius::CHIP)))
        .hover(|v| v.bg(rgb(colors().hover)))
        .child(icon("book-open", mark::MEDIUM, colors().accent));
        if compact_outline {
            syllabus_control = syllabus_control
                .flex_none()
                .w(px(if compact_syllabus_label {
                    COMPACT_SYLLABUS_WIDTH
                } else {
                    control_height()
                }))
                .justify_center();
            if compact_syllabus_label {
                syllabus_control =
                    syllabus_control.child(txt("Syllabus", ty::CONTROL, colors().ink));
            }
        } else {
            syllabus_control = syllabus_control.flex_1().min_w_0().child(
                txt(c.title.clone(), ty::CONTROL, colors().ink)
                    .truncate()
                    .flex_1()
                    .min_w_0(),
            );
        }
        let mut bar = row()
            .flex_none()
            .min_w_0()
            .px(px(inset))
            .h(px(if compact {
                COMPACT_BAR
            } else {
                nav::bar_height()
            }))
            .gap(px(gap))
            .border_b_1()
            .border_color(rgb(colors().edge))
            .bg(rgb(colors().panel))
            .child(nav_icon(cx, "Back", "arrow-left", Act::Back))
            .child(syllabus_control)
            .when(!compact, |bar| bar.child(track));
        let position_context = if planned {
            "Study plan"
        } else if practicing {
            "Practice queue"
        } else {
            "Course progress"
        };
        let outline_detail = format!(
            "{position_context} · {} of {} · {}",
            pos + 1,
            total_steps,
            l.title
        );
        if compact_outline {
            bar = bar.child(selector(
                cx,
                "outline",
                l.title.clone(),
                outline_detail,
                compact_picker_width(width, pos > 0, compact_syllabus_label),
                outline,
            ));
        } else if combined_outline {
            bar = bar.child(selector(
                cx,
                "outline",
                format!("Ch. {chapter_number} · L{lesson_number}  {}", l.title),
                outline_detail,
                medium_picker_width(width),
                outline,
            ));
        } else {
            let chapter_label = format!("Ch. {chapter_number}  {}", h.title);
            let chapter_detail = chapter_label.clone();
            let lesson_label = format!("L{lesson_number}  {}", l.title);
            let lesson_detail = lesson_label.clone();
            bar = bar
                .child(selector(
                    cx,
                    "chapter",
                    chapter_label,
                    chapter_detail,
                    nav::CHAPTER,
                    chapters.into_iter().map(MenuEntry::Target).collect(),
                ))
                .child(selector(
                    cx,
                    "lesson",
                    lesson_label,
                    lesson_detail,
                    nav::LESSON,
                    lessons.into_iter().map(MenuEntry::Target).collect(),
                ));
        }
        if compact_outline {
            bar = bar.child(div().flex_1().min_w_0());
        }
        if let Some(key) = previous {
            let previous = Act::Go(Page::Study(key));
            if compact {
                bar = bar.child(nav_icon(cx, "Previous", "chevron-left", previous));
            } else {
                bar = bar.child(chip(cx, "Previous", false, previous));
            }
        }
        if narrow {
            bar = bar.child(nav_icon(cx, next.0, "chevron-right", next.1.clone()));
            let (read, work) = if self.notebook.is_some() {
                ("Lesson", "Python lab")
            } else if l.exercise.portfolio() {
                let preview = self.tab == 1 && !self.writing.read(cx).value().is_empty();
                let read = if self.show_solution {
                    "Model"
                } else if preview {
                    "Preview"
                } else {
                    "Lesson"
                };
                let work = if self.tab == 1 { "Review" } else { "Write" };
                (read, work)
            } else {
                ("Lesson", "Exercise")
            };
            let switcher = lesson_panes::switcher(cx, read, work, self.show_task, count);
            bar = col().flex_none().child(bar).child(switcher);
        } else {
            bar = bar
                .child(count)
                .child(link(cx, next.0, next.1.clone()).flex_none());
        }
        if viewport().editing_landscape() {
            bar = div().hidden();
        }
        (bar, next)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        COMPACT_OUTLINE, COMPACT_PICKER_MIN, MEDIUM_PICKER_MIN, MEDIUM_TOOLBAR_CHROME,
        compact_chrome, compact_picker_width, dot_range, layout, medium_picker_width, nav,
    };

    #[test]
    fn lesson_neighbors_respect_locks_and_queued_subject_boundaries() {
        use super::LessonRoute;
        use hall_pass::{Module, Profile, today};
        let mut m: Module =
            serde_json::from_str(include_str!("../../templates/starter.json")).unwrap();
        let lessons = &mut m.courses[0].chapters[0].lessons;
        let mut other = lessons[0].clone();
        other.id = "next".into();
        other.exercise.id = "next-check".into();
        lessons.truncate(1);
        lessons.push(other);
        let first = m.ordered().next().unwrap();
        let second = m.ordered().nth(1).unwrap();
        let mut p = Profile::default();
        let start = LessonRoute::course(&p, &m, first);
        assert_eq!((start.pos, start.total_steps), (0, 2));
        assert!(start.previous.is_none() && start.following.is_none());
        assert_eq!(start.allowed, [first.id.as_str()].into());
        p.submit(&m, first, true, today());
        assert_eq!(
            LessonRoute::course(&p, &m, first).following,
            Some(m.uid(second))
        );
        let end = LessonRoute::course(&p, &m, second);
        assert_eq!(end.previous, Some(m.uid(first)));
        assert!(end.following.is_none());
        let queue = [m.uid(first), "other/next".into(), m.uid(second)];
        let plan = LessonRoute::queued(&queue, 0, 2, &m);
        assert_eq!(plan.following.as_deref(), Some("other/next"));
        assert_eq!(plan.allowed, [first.id.as_str()].into());
        assert!(LessonRoute::queued(&queue, 0, 1, &m).following.is_none());
        let review = LessonRoute::queued(&queue, 2, queue.len(), &m);
        assert_eq!(review.previous.as_deref(), Some("other/next"));
        assert_eq!(review.allowed.len(), 2);
        assert!(review.following.is_none());
    }

    #[test]
    fn compact_outline_leaves_room_for_back_syllabus_and_both_arrows() {
        for width in layout::MIN_WIDTH as usize..COMPACT_OUTLINE as usize {
            for has_previous in [false, true] {
                for syllabus_label in [false, true] {
                    let picker = compact_picker_width(width as f32, has_previous, syllabus_label);
                    assert!(picker >= COMPACT_PICKER_MIN);
                    assert!(picker + compact_chrome(has_previous, syllabus_label) <= width as f32);
                }
            }
        }
    }

    #[test]
    fn phone_outline_keeps_both_arrows_inside_the_viewport() {
        for width in 320..layout::MIN_WIDTH as usize {
            for previous in [false, true] {
                let picker = compact_picker_width(width as f32, previous, false);
                assert!(picker >= 90.);
                assert!(picker + compact_chrome(previous, false) <= width as f32);
            }
        }
    }

    #[test]
    fn medium_outline_leaves_room_for_back_syllabus_and_both_arrows() {
        for width in COMPACT_OUTLINE as usize..nav::SPLIT as usize {
            let picker = medium_picker_width(width as f32);
            assert!(picker >= MEDIUM_PICKER_MIN);
            assert!(picker + MEDIUM_TOOLBAR_CHROME <= width as f32);
        }
    }
    #[test]
    fn long_chapters_keep_the_current_lesson_visible() {
        for n in [1, 5, 8, 2000] {
            for i in 0..n {
                let range = dot_range(i, n);
                assert!(range.contains(&i));
                assert_eq!(range.len(), n.min(nav::DOT_LIMIT));
                assert!(range.end <= n);
            }
        }
    }
}
