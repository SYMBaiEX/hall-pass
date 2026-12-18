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

fn selector(
    cx: &Cx,
    name: &'static str,
    label: String,
    width: f32,
    choices: Vec<Destination>,
) -> impl IntoElement + use<> {
    let hall = cx.weak_entity();
    let available =
        viewport().height - layout::STUDY_BAR - viewport().header() - nav::bar_height() - space::MD;
    Button::new(name)
        .accessibility_label(format!("Select {name} · {label}"))
        .tooltip(label.clone())
        .label(label)
        .dropdown_caret(true)
        .w(px(width))
        .h(px(layout::ACTION))
        .bg(rgb(colors().deep))
        .text_color(rgb(colors().ink))
        .border_color(rgb(colors().edge))
        .dropdown_menu(move |menu, _, _| {
            let mut menu = menu
                .accessibility_label(name)
                .min_w(px(nav::MENU_WIDTH))
                .max_w(px(nav::MENU_WIDTH))
                .max_h(px(nav::MENU_HEIGHT.min(available)))
                .scrollable(true);
            for dest in &choices {
                let uid = dest.uid.clone();
                let hall = hall.clone();
                menu = menu.item(
                    PopupMenuItem::new(dest.label.clone())
                        .checked(dest.current)
                        .on_click(move |_, w, app| {
                            let _ = hall.update(app, |s, cx| {
                                if s.p.active != uid && s.lib.lookup(&uid).is_some() {
                                    s.act(Act::Go(Page::Study(uid.clone())), w, cx);
                                }
                            });
                        }),
                );
            }
            menu
        })
}

fn picker_widths(width: f32) -> (f32, f32) {
    if width >= nav::SPLIT {
        return (nav::CHAPTER, nav::LESSON);
    }
    // Leave room for the syllabus, Back and both step buttons at 480px.
    let room = (width - 240.).min(nav::CHAPTER + nav::LESSON);
    let chapter = (room * 0.47).floor();
    (chapter, room - chapter)
}

fn nav_icon(cx: &Cx, label: &'static str, symbol: &str, act: Act) -> Stateful<Div> {
    tap(cx, label, act)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(look().corner(radius::CONTROL)))
        .size(px(layout::ACTION))
        .bg(rgb(colors().control_bottom))
        .hover(|v| v.bg(rgb(colors().control_hover)))
        .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
        .child(icon(symbol, mark::MEDIUM, colors().ink))
}

fn pane_tab(cx: &Cx, label: &'static str, task: bool, selected: bool) -> Stateful<Div> {
    let active = task == selected;
    let color = if active {
        colors().accent
    } else {
        colors().soft
    };
    tap(
        cx,
        if active {
            format!("{label} · selected")
        } else {
            label.to_owned()
        },
        Act::ShowTask(task),
    )
    .flex()
    .flex_none()
    .h_full()
    .items_center()
    .px(px(space::XS))
    .border_b_2()
    .border_color(rgb(if active {
        colors().accent
    } else {
        colors().panel
    }))
    .hover(|v| v.bg(rgb(colors().hover)))
    .child(txt(label, ty::BODY, color).font_weight(FontWeight::SEMIBOLD))
}

fn dot_range(current: usize, count: usize) -> std::ops::Range<usize> {
    let start = current
        .saturating_sub(nav::DOT_LIMIT / 2)
        .min(count.saturating_sub(nav::DOT_LIMIT));
    start..(start + nav::DOT_LIMIT).min(count)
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
        let practicing = self.queue.contains(&uid);
        let planned = practicing && self.p.in_plan;
        // Borrow the existing queue. A plan can contain hundreds of lessons.
        let path;
        let seq = if practicing {
            &self.queue
        } else {
            path = m.ordered().map(|step| m.uid(step)).collect::<Vec<_>>();
            &path
        };
        let limit = if planned {
            study::route(&self.lib)
                .take_while(|(path, step)| self.p.done(path, step))
                .count()
                + 1
        } else if practicing {
            seq.len()
        } else {
            m.ordered().take_while(|step| self.p.done(m, step)).count() + 1
        };
        let allowed: HashSet<_> = seq.iter().take(limit).map(String::as_str).collect();
        let pos = seq.iter().position(|id| id == &uid).unwrap_or(0);
        let next = if let Some(k) = seq
            .get(pos + 1)
            .filter(|k| allowed.contains(k.as_str()) && self.p.done(m, l))
        {
            ("Next", Act::Go(Page::Study(k.clone())))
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
        let mut chapters = vec![];
        let mut lessons = vec![];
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
            for (i, lesson) in chapter.lessons.iter().enumerate() {
                let key = m.uid(lesson);
                if !allowed.contains(key.as_str()) {
                    continue;
                }
                let passed = self.p.done(m, lesson);
                total += 1;
                first.get_or_insert_with(|| key.clone());
                if passed {
                    done += 1;
                } else {
                    resume.get_or_insert_with(|| key.clone());
                }
                if !selected {
                    continue;
                }
                chapter_number = n + 1;
                let active = key == uid;
                if active {
                    lesson_number = i + 1;
                    current = lessons.len();
                }
                let status = if passed { " · Complete" } else { "" };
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
        let width = viewport().width;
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
        let count = txt(
            format!("{position}{} / {}", pos + 1, seq.len()),
            ty::META,
            colors().soft,
        )
        .whitespace_nowrap()
        .flex_none();
        let (chapter_width, lesson_width) = picker_widths(width);
        let mut bar = row()
            .flex_none()
            .min_w_0()
            .px(px(inset))
            .h(px(nav::bar_height()))
            .gap(px(gap))
            .border_b_1()
            .border_color(rgb(colors().edge))
            .bg(rgb(colors().panel))
            .child(nav_icon(cx, "Back", "arrow-left", Act::Back))
            .child(
                tap(
                    cx,
                    course.clone(),
                    Act::Go(Page::Syllabus(m.id.clone(), c.id.clone())),
                )
                .tooltip(move |w, cx| Tooltip::new(course.clone()).build(w, cx))
                .flex()
                .items_center()
                .gap(px(space::XS))
                .flex_1()
                .min_w_0()
                .h(px(layout::ACTION))
                .rounded(px(look().corner(radius::CHIP)))
                .hover(|v| v.bg(rgb(colors().hover)))
                .child(icon("book-open", mark::MEDIUM, colors().accent))
                .child(
                    txt(
                        if width < 620. {
                            "Syllabus".to_owned()
                        } else {
                            c.title.clone()
                        },
                        ty::CONTROL,
                        colors().ink,
                    )
                    .truncate()
                    .flex_1()
                    .min_w_0(),
                ),
            )
            .when(!compact, |bar| bar.child(track))
            .child(selector(
                cx,
                "chapter",
                format!("Ch. {chapter_number}  {}", h.title),
                chapter_width,
                chapters,
            ))
            .child(selector(
                cx,
                "lesson",
                format!("L{lesson_number}  {}", l.title),
                lesson_width,
                lessons,
            ));
        if pos > 0 {
            let previous = Act::Go(Page::Study(seq[pos - 1].clone()));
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
            let switcher = row()
                .flex_none()
                .h(px(nav::SWITCHER))
                .px(px(space::SM))
                .gap(px(space::SM))
                .border_b_1()
                .border_color(rgb(colors().edge))
                .bg(rgb(colors().panel))
                .child(pane_tab(cx, read, false, self.show_task))
                .child(pane_tab(cx, work, true, self.show_task))
                .child(div().flex_1())
                .child(count);
            bar = col().flex_none().child(bar).child(switcher);
        } else {
            bar = bar
                .child(count)
                .child(link(cx, next.0, next.1.clone()).flex_none());
        }
        (bar, next)
    }
}

#[cfg(test)]
mod tests {
    use super::{dot_range, layout, nav, picker_widths};

    #[test]
    fn compact_bar_leaves_room_for_back_syllabus_and_both_arrows() {
        for width in layout::MIN_WIDTH as usize..nav::SPLIT as usize {
            let (chapter, lesson) = picker_widths(width as f32);
            assert!(chapter >= 110. && lesson >= 125.);
            assert!(chapter + lesson + 240. <= width as f32);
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
