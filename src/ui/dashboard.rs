//! Shared by the native app and Cloud. The hosts supply progress and actions,
//! keeping all layout, content decisions and interaction states in this view.
use super::*;
#[cfg(any(target_os = "ios", target_family = "wasm"))]
use material::number;
use material::{Level, fill as finish, surface};

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
thread_local! {
    pub(super) static LOCKED_CHAPTER: std::cell::Cell<Option<Point<Pixels>>> = const { std::cell::Cell::new(None) };
}

pub(super) struct Step<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub done: bool,
    pub xp: usize,
}

pub(super) struct ChapterRow<'a> {
    title: &'a str,
    lessons: std::ops::Range<usize>,
}

pub(super) fn chapters<'a>(parts: impl Iterator<Item = (&'a str, usize)>) -> Vec<ChapterRow<'a>> {
    let mut offset = 0;
    parts
        .map(|(title, len)| {
            let start = offset;
            offset += len;
            ChapterRow {
                title,
                lessons: start..offset,
            }
        })
        .collect()
}

pub(super) struct CourseRow<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub section: &'a str,
    pub project: bool,
    pub done: usize,
    pub total: usize,
    pub syllabus: Act,
}

pub(super) struct Dashboard<'a> {
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub path_menu: AnyElement,
    #[cfg(target_os = "macos")]
    pub practice_links: Vec<AnyElement>,
    #[cfg(any(target_os = "ios", target_family = "wasm"))]
    pub path_title: &'a str,
    pub path_id: &'a str,
    pub course: usize,
    pub at: usize,
    pub lessons: Vec<Step<'a>>,
    pub chapters: Vec<ChapterRow<'a>>,
    pub courses: Vec<CourseRow<'a>>,
    pub started: bool,
    pub retry: bool,
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub purpose: &'a str,
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub upcoming_project: Option<&'a str>,
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub current_started: bool,
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub last_completed: Option<&'a str>,
    #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
    pub large: bool,
    pub stage: Option<(usize, usize, &'a str)>,
    pub warmup: Option<Div>,
    pub bridge_open: bool,
    pub landmark: Option<AnyElement>,
    pub reduce_motion: bool,
    pub overview_tab: usize,
    pub overview: fn(usize) -> Act,
    pub plan: Act,
    pub paths: Act,
    pub map: Act,
    pub awards: Act,
    pub open: &'a dyn Fn(usize) -> Act,
    pub prerequisite: &'a dyn Fn(usize) -> Option<&'a str>,
    pub week: &'a dyn Fn(bool) -> Div,
    pub journey: &'a dyn Fn() -> Div,
}

// Let headings own the available line. Actions move below them before either
// side needs to truncate, and keep their intrinsic width for hit testing.
pub(super) fn heading_actions(heading: Div, actions: Div, stacked: bool) -> Div {
    if stacked {
        col().gap(px(space::XS)).child(heading).child(actions)
    } else {
        row()
            .gap(px(space::SM))
            .child(heading.flex_1().min_w_0())
            .child(actions.flex_none())
    }
}

#[cfg(any(test, target_os = "ios", target_family = "wasm"))]
fn previous_completed<'a>(lessons: &[Step<'a>], at: usize) -> Option<&'a str> {
    lessons
        .get(..at)?
        .iter()
        .rev()
        .find(|step| step.done)
        .map(|step| step.title)
}

fn lesson_action_label(completed: bool, started: bool, retry: bool) -> &'static str {
    if completed {
        "Review path"
    } else if retry {
        "Retry lesson"
    } else if started {
        "Continue learning"
    } else {
        "Start learning"
    }
}

impl Dashboard<'_> {
    pub(super) fn render(self, cx: &Cx) -> Div {
        let ls = &self.lessons;
        let c = &self.courses[self.course];
        let at = self.at;
        let l = &ls[at];
        let ch = self
            .chapters
            .iter()
            .position(|v| v.lessons.contains(&at))
            .expect("current lesson belongs to a chapter");
        let h = &self.chapters[ch];
        let n = c.done;
        let completed: usize = self.courses.iter().map(|v| v.done).sum();
        let path_total: usize = self.courses.iter().map(|v| v.total).sum();
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let first = at.saturating_sub(2).min(ls.len().saturating_sub(5));
        let stage = self.stage;
        let width = viewport().inner();
        let narrow = width < 620.;
        let desktop_home = cfg!(not(any(target_os = "ios", target_family = "wasm")));
        let sidebar = look().rewards && width >= if desktop_home { 930. } else { 900. };
        let page_size = if width < 800. { ty::SECTION } else { ty::PAGE };
        let chapters = if desktop_home {
            viewport().columns(368., usize::from(look().chapters))
        } else {
            viewport().columns(280., usize::from(look().chapters))
        };
        #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
        let started = self.current_started || self.last_completed.is_some() || completed > 0;
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let started = self.started || n > 0;
        let start_label =
            lesson_action_label(completed == path_total, started, self.retry && !l.done);
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let area = if sidebar {
            width - layout::SIDEBAR - space::MD
        } else {
            width
        };
        let short_height = viewport().height < layout::COMPACT_HEIGHT;
        let compact_hero = narrow && short_height;
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let squeezed_hero = short_height && width < 900.;
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let dial = |compact: bool| {
            let width = if narrow {
                (area * 0.27).clamp(108., 150.)
            } else if compact {
                (area * 0.18).clamp(112., 150.)
            } else {
                (area * 0.39).max(170.)
            };
            if let Some(art) = sampler::lesson_art(l.id, width) {
                return col()
                    .flex_none()
                    .items_center()
                    .gap(px(space::XS))
                    .child(art)
                    .when(look().rewards && n > 0, |v| {
                        v.child(txt(
                            format!("{n} of {} complete", ls.len()),
                            ty::META,
                            colors().soft,
                        ))
                    });
            }
            orbit::dial(
                width,
                ls.iter().map(|l| l.done).collect(),
                at,
                self.reduce_motion,
            )
        };
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let visual = if compact_hero || desktop_home {
            None
        } else {
            Some(dial(squeezed_hero))
        };
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let compact_metadata = || {
            if narrow {
                format!(
                    "{}  /  LESSON {:02} OF {:02}  /  CHAPTER {}",
                    self.path_title.to_uppercase(),
                    at + 1,
                    ls.len(),
                    ch + 1,
                )
            } else {
                format!(
                    "{}  /  LESSON {:02} OF {:02}  /  CHAPTER {}  ·  {}",
                    self.path_title.to_uppercase(),
                    at + 1,
                    ls.len(),
                    ch + 1,
                    h.title.to_uppercase(),
                )
            }
        };
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let practiced = previous_completed(ls, at).map(|title| {
            txt(format!("Practiced · {title}"), ty::META, colors().soft)
                .min_w_0()
                .max_w_full()
        });
        #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
        let active = {
            let available = if sidebar {
                width - layout::SIDEBAR - space::MD
            } else {
                width
            };
            let roomy = available >= 500.;
            let purpose = self.purpose;
            let (symbol, tone) = emblem(self.path_id);
            let continuity = if l.done {
                None
            } else if self.retry {
                Some("Your previous attempt is kept.".to_owned())
            } else if self.current_started {
                Some("Your draft is ready to continue.".to_owned())
            } else {
                self.last_completed
                    .map(|last| format!("Previous completed lesson · {last}"))
            };
            let context = col()
                .flex_1()
                .min_w_0()
                .gap(px(space::XS))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(
                            material::surface(row(), Level::Well)
                                .size(px(30.))
                                .flex_none()
                                .justify_center()
                                .rounded(px(look().corner(9.)))
                                .map(|v| material::enamel(v, tone))
                                .child(icon(symbol, mark::MEDIUM, tone)),
                        )
                        .child(
                            txt(c.title.to_owned(), ty::CONTROL, colors().soft)
                                .flex_1()
                                .min_w_0(),
                        ),
                )
                .child(title(
                    l.title.to_owned(),
                    if available > 850. {
                        ty::PAGE
                    } else {
                        ty::SECTION
                    },
                ))
                .child(txt(
                    format!(
                        "Chapter {} · {}   /   Lesson {} of {}",
                        ch + 1,
                        h.title,
                        at + 1,
                        ls.len()
                    ),
                    ty::META,
                    colors().soft,
                ))
                .when(!purpose.trim().is_empty(), |v| {
                    v.child(
                        txt(
                            purpose.to_owned(),
                            if self.large {
                                ty::READING_LARGE
                            } else {
                                ty::BODY
                            },
                            colors().ink,
                        )
                        .max_w(px(640.))
                        .mt(px(space::XXS)),
                    )
                })
                .when_some(continuity, |v, text| {
                    v.child(txt(text, ty::CONTROL, colors().soft))
                });
            let action = button(cx, start_label, "arrow-right", (self.open)(at), true)
                .relative()
                .children(self.landmark)
                .min_h(px(layout::ACTION));
            #[cfg(feature = "visual-tests")]
            let action = smoke::companion::probe(action, start_label);
            let art = roomy.then(|| {
                let size = (available * 0.24).clamp(104., 228.);
                sampler::lesson_art(l.id, size).unwrap_or_else(|| {
                    if look().dots && n > 0 {
                        orbit::dial(
                            size,
                            ls.iter().map(|step| step.done).collect(),
                            at,
                            self.reduce_motion,
                        )
                    } else {
                        artwork::subject(self.path_id, size)
                    }
                })
            });
            let mut actions = row()
                .flex_wrap()
                .gap(px(space::SM))
                .items_center()
                .child(action);
            if look().dots {
                if at > 0 && (self.prerequisite)(at - 1).is_none() {
                    actions = actions.child(link(cx, "Previous lesson", (self.open)(at - 1)));
                }
                if at + 1 < ls.len() && (self.prerequisite)(at + 1).is_none() {
                    actions = actions.child(link(cx, "Next lesson", (self.open)(at + 1)));
                }
            }
            #[cfg(target_os = "macos")]
            let actions = actions.children(self.practice_links);
            surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .p(px(look().space(if narrow { space::MD } else { space::LG })))
                .min_w_0()
                .gap(px(space::SM))
                .when(sidebar, |v| v.flex_1())
                .child(
                    row()
                        .items_center()
                        .gap(px(space::MD))
                        .child(context)
                        .children(art),
                )
                .child(actions)
                .when(look().dots && (2..=24).contains(&h.lessons.len()), |v| {
                    let mut track = row().gap(px(space::TINY));
                    for (i, step) in ls[h.lessons.clone()].iter().enumerate() {
                        let current = h.lessons.start + i == at;
                        let fill = if step.done {
                            colors().green
                        } else if current {
                            tone
                        } else {
                            colors().strong_edge
                        };
                        track = track.child(div().flex_1().h(px(4.)).rounded_full().bg(rgb(fill)));
                    }
                    v.child(track.mt(px(space::TINY)))
                })
                .when_some(self.upcoming_project, |v, name| {
                    v.child(
                        row()
                            .gap(px(space::XS))
                            .child(icon("hammer", mark::SMALL, colors().soft))
                            .child(
                                txt(
                                    format!(
                                        "Project ahead · {}",
                                        name.strip_prefix("Guided Project: ").unwrap_or(name)
                                    ),
                                    ty::META,
                                    colors().soft,
                                )
                                .flex_1()
                                .min_w_0(),
                            ),
                    )
                })
                .children(self.warmup)
        };
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        let active = if look().modern() {
            let action = button(cx, start_label, "arrow-right", (self.open)(at), true)
                .relative()
                .children(self.landmark)
                .h(px(if squeezed_hero {
                    layout::ACTION
                } else {
                    layout::ACTIVE_NODE
                }))
                .px(px(if squeezed_hero { space::LG } else { space::XL }));
            #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
            let action = smoke::companion::probe(action, start_label);
            let tint = if l.done {
                colors().green
            } else {
                colors().xp()
            };
            let reward = if !look().rewards {
                txt(
                    if n == 0 {
                        String::new()
                    } else {
                        format!("{n} of {} lessons complete", ls.len())
                    },
                    ty::CONTROL,
                    colors().soft,
                )
            } else {
                tag(
                    if l.done { "circle-check" } else { "sparkles" },
                    if l.done {
                        "Completed".into()
                    } else {
                        format!("+{} XP", l.xp)
                    },
                    tint,
                )
            };
            let steps = ls.iter().enumerate().skip(first).take(5).map(|(i, step)| {
                let action = (i == at || (self.prerequisite)(i).is_none()).then(|| (self.open)(i));
                (i, step.title, step.done, i > 0 && ls[i - 1].done, action)
            });
            let active_panel = if squeezed_hero {
                let metadata = compact_metadata();
                let context = col()
                    .min_w_0()
                    .flex_1()
                    .gap(px(space::XS))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::XS))
                            .when(!narrow, |v| {
                                v.child(icon("book-open", mark::SMALL, colors().soft))
                            })
                            .child(cap(metadata).flex_1().min_w_0().truncate()),
                    )
                    .child(
                        title(
                            l.title.to_owned(),
                            if narrow { ty::CARD_TITLE } else { ty::SECTION },
                        )
                        .min_w_0()
                        .truncate(),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(space::SM))
                            .child(action)
                            .child(reward),
                    );
                let node_height = layout::ACTION - space::XS;
                let mut rail = row()
                    .items_center()
                    .h(px(layout::ACTION))
                    .gap(px(space::XS));
                for (position, (i, step_title, done, connected, target)) in steps.enumerate() {
                    if position > 0 {
                        rail = rail.child(div().flex_1().h(px(layout::RULE)).rounded_full().bg(
                            rgb(if connected {
                                colors().green
                            } else {
                                colors().edge
                            }),
                        ));
                    }
                    let selected = i == at;
                    let Some(target) = target else {
                        rail = rail.child(
                            row()
                                .h(px(node_height))
                                .px(px(space::TINY))
                                .items_center()
                                .justify_center()
                                .child(icon("lock", mark::SMALL, colors().soft)),
                        );
                        continue;
                    };
                    let tint = if done {
                        colors().green
                    } else if selected {
                        colors().ink
                    } else {
                        colors().soft
                    };
                    let content = row()
                        .items_center()
                        .gap(px(space::TINY))
                        .when(done, |v| {
                            v.child(icon("check", mark::SMALL, colors().green))
                        })
                        .when(selected && !done, |v| {
                            v.child(icon("play", mark::SMALL, colors().ink))
                        })
                        .child(number(format!("{:02}", i + 1), ty::LABEL, tint));
                    rail = rail.child(
                        tap(cx, step_title.to_owned(), target)
                            .flex_none()
                            .h(px(node_height))
                            .px(px(space::SM))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(colors().deep))
                            .border_1()
                            .border_color(rgb(if selected {
                                colors().accent
                            } else {
                                colors().strong_edge
                            }))
                            .hover(|v| v.border_color(rgb(colors().accent)))
                            .child(content),
                    );
                }
                surface(col(), Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .when(sidebar, |v| v.flex_1())
                    .min_w_0()
                    .px(px(look().space(if narrow { space::MD } else { space::LG })))
                    .py(px(look().space(space::SM)))
                    .gap(px(look().space(space::SM)))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::MD))
                            .child(context)
                            .when_some(visual, |v, visual| v.child(visual)),
                    )
                    .when(look().dots, |v| v.child(rail))
            } else {
                let lead = shared::LessonHeading {
                    path: self.path_title,
                    lesson: l.title,
                    at,
                    total: ls.len(),
                    chapter_number: ch + 1,
                    chapter: h.title,
                    area,
                }
                .render(
                    Some(icon("book-open", mark::SMALL, colors().soft).into_any_element()),
                    action,
                    reward,
                );
                desk::active_lesson(cx, lead, visual, sidebar, narrow, at, steps)
            };
            active_panel.children(practiced).children(self.warmup)
        } else {
            let mut rail = row()
                .relative()
                .justify_between()
                .px(px(space::SM))
                .h(px(if squeezed_hero {
                    layout::ACTION
                } else {
                    layout::TRACK
                }))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .rounded_full()
                        .h(px(layout::TRACK_LINE))
                        .bg(rgb(colors().deep))
                        .border_1()
                        .border_color(rgb(colors().edge)),
                );
            for (i, v) in ls.iter().enumerate().skip(first).take(5) {
                let selected = i == at;
                let done = v.done;
                let d = if squeezed_hero {
                    if selected {
                        layout::ACTION
                    } else {
                        layout::ACTION - space::XS
                    }
                } else if selected {
                    layout::ACTIVE_NODE
                } else {
                    layout::NODE
                };
                let (top, bot) = if selected || done {
                    (colors().reward_top, colors().reward_bottom)
                } else {
                    (colors().orb_top, colors().orb_bottom)
                };
                if !selected && (self.prerequisite)(i).is_some() {
                    rail = rail.child(
                        row()
                            .size(px(d))
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(colors().deep))
                            .child(icon("lock", mark::SMALL, colors().soft)),
                    );
                    continue;
                }
                let node = tap(cx, v.title.to_owned(), (self.open)(i))
                    .flex()
                    .size(px(d))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .bg(rgb(colors().deep))
                    .border_1()
                    .border_color(rgb(if selected || done {
                        colors().accent
                    } else {
                        colors().strong_edge
                    }))
                    .hover(|x| x.border_color(rgb(colors().accent)))
                    .when(selected, |d| {
                        d.shadow(vec![BoxShadow {
                            inset: false,
                            color: rgba(colors().glow_amber).into(),
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(effect::NODE_GLOW),
                            spread_radius: px(layout::INDICATOR),
                        }])
                    })
                    .child(
                        row()
                            .size(px(d - space::XS))
                            .rounded_full()
                            .justify_center()
                            .border_1()
                            .border_color(rgb(if selected || done {
                                colors().reward_top
                            } else {
                                colors().orb_top
                            }))
                            .bg(grad(top, bot))
                            .child(
                                title(
                                    (i + 1).to_string(),
                                    if selected {
                                        ty::CARD_TITLE
                                    } else {
                                        ty::SMALL_TITLE
                                    },
                                )
                                .text_color(rgb(
                                    if selected || done {
                                        colors().on_primary
                                    } else {
                                        colors().ink
                                    },
                                )),
                            ),
                    );
                rail = rail.child(node)
            }
            let reward = if !look().rewards {
                txt(
                    if n == 0 {
                        String::new()
                    } else {
                        format!("{n} of {} lessons complete", ls.len())
                    },
                    ty::CONTROL,
                    colors().soft,
                )
            } else {
                tag(
                    "sparkles",
                    if l.done {
                        "Completed".to_owned()
                    } else {
                        format!("+{} XP", l.xp)
                    },
                    colors().accent,
                )
            }
            .flex_none();
            let metadata = if squeezed_hero {
                compact_metadata()
            } else {
                format!(
                    "{}   /   LESSON {} OF {}",
                    self.path_title.to_uppercase(),
                    at + 1,
                    ls.len()
                )
            };
            let action = button(cx, start_label, "play", (self.open)(at), true)
                .relative()
                .children(self.landmark)
                .when(squeezed_hero, |v| v.h(px(layout::ACTION)));
            #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
            let action = smoke::companion::probe(action, start_label);
            let context = col()
                .min_w_0()
                .flex_1()
                .gap(px(look().space(if squeezed_hero {
                    space::XS
                } else {
                    space::SM
                })))
                .child(if narrow && !squeezed_hero {
                    col()
                        .min_w_0()
                        .child(cap(self.path_title.to_uppercase()))
                        .child(cap(format!("LESSON {} OF {}", at + 1, ls.len())))
                } else {
                    cap(metadata).truncate()
                })
                .child(title(
                    l.title.to_owned(),
                    if squeezed_hero {
                        if narrow { ty::CARD_TITLE } else { ty::SECTION }
                    } else if area < 640. {
                        ty::SECTION
                    } else {
                        page_size
                    },
                ))
                .when(!squeezed_hero, |v| {
                    v.child(txt(
                        format!("Chapter {}   ·   {}", ch + 1, h.title),
                        ty::BODY,
                        colors().soft,
                    ))
                })
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::SM))
                        .child(action)
                        .child(reward),
                );
            surface(col(), Level::Hero)
                .rounded(px(look().corner(radius::CARD)))
                .when(sidebar, |v| v.flex_1())
                .min_w_0()
                .px(px(look().space(if narrow {
                    space::MD
                } else if squeezed_hero {
                    space::LG
                } else {
                    space::XXL
                })))
                .py(px(look().space(if squeezed_hero {
                    space::SM
                } else if narrow {
                    space::MD
                } else {
                    space::XL
                })))
                .gap(px(look().space(if squeezed_hero {
                    space::XS
                } else if narrow {
                    space::SM
                } else {
                    space::MD
                })))
                .child(
                    row()
                        .gap(px(space::MD))
                        .child(context)
                        .when_some(visual, |v, visual| v.child(visual)),
                )
                .when(look().dots, |v| v.child(rail))
                .children(practiced)
                .children(self.warmup)
        };
        let mut chapter_grid = col().gap(px(space::SM));
        for (r, group) in self.chapters.chunks(chapters).enumerate() {
            let mut line = div().flex().gap(px(space::SM));
            for (i, v) in group.iter().enumerate() {
                let chapter = r * chapters + i + 1;
                let total = v.lessons.len();
                let current = ch + 1 == chapter;
                let count = ls[v.lessons.clone()].iter().filter(|s| s.done).count();
                let target = if current {
                    at
                } else {
                    v.lessons
                        .clone()
                        .find(|&i| !ls[i].done)
                        .unwrap_or(v.lessons.start)
                };
                let done = count == total;

                let required = (self.prerequisite)(target);
                let locked = required.is_some();
                let state = match (current, done) {
                    _ if locked => "Locked",
                    (true, true) => "Review",
                    (true, _) => "Current",
                    (_, true) => "Complete",
                    _ if count > 0 => "Started",
                    _ => "Available",
                };
                let tint = if done {
                    colors().green
                } else if current {
                    colors().accent
                } else {
                    colors().soft
                };
                let mut label = format!(
                    "Chapter {chapter}, {}, {state}, {count} of {total} lessons completed",
                    v.title
                );
                let hint = required.map(|title| format!("Complete “{title}” first."));
                if let Some(hint) = &hint {
                    label.push_str(". ");
                    label.push_str(hint);
                }
                let button = tap(cx, label, (self.open)(target)).when_some(hint, |button, hint| {
                    button.tooltip(move |w, cx| {
                        gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                    })
                });
                #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                let button = button.when(chapter == 2 && locked, |v| {
                    v.relative().child(
                        canvas(
                            |bounds, _, _| LOCKED_CHAPTER.set(Some(bounds.center())),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                });
                if desktop_home {
                    let badge = material::surface(row(), Level::Well)
                        .when(current && !done, |v| {
                            let tone = emblem(self.path_id).1;
                            material::enamel(v, tone)
                        })
                        .size(px(34.))
                        .flex_none()
                        .justify_center()
                        .rounded(px(look().corner(10.)))
                        .child(if done {
                            div().child(icon("circle-check", mark::MEDIUM, colors().green))
                        } else {
                            material::number(format!("{chapter:02}"), ty::CONTROL, tint)
                        });
                    line = line.child(
                        surface(
                            button,
                            if current {
                                Level::Selected
                            } else {
                                Level::Panel
                            },
                        )
                        .rounded(px(look().corner(radius::CONTROL)))
                        .flex_1()
                        .min_w_0()
                        .px(px(space::SM))
                        .py(px(space::XS))
                        .hover(|v| {
                            v.bg(rgb(colors().hover))
                                .border_color(rgb(colors().selected_edge))
                        })
                        .child(
                            row()
                                .gap(px(space::SM))
                                .child(badge)
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .child(title(v.title.to_owned(), ty::CONTROL))
                                        .child(txt(
                                            format!("{state}  ·  {count} of {total} lessons"),
                                            ty::META,
                                            tint,
                                        )),
                                )
                                .when(current && width > 520., |v| {
                                    v.child(div().w(px(68.)).child(bar(count, total, true)))
                                })
                                .child(icon(
                                    if locked { "lock" } else { "chevron-right" },
                                    mark::SMALL,
                                    colors().soft,
                                )),
                        ),
                    );
                    continue;
                }
                line = line.child(
                    surface(
                        button,
                        if current {
                            Level::Selected
                        } else if done {
                            Level::Tile
                        } else {
                            Level::Well
                        },
                    )
                    .flex()
                    .flex_col()
                    .justify_between()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XS))
                    .px(px(look().space(space::MD)))
                    .py(px(look().space(space::SM)))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .when(current, |v| {
                        v.border_color(rgb(mix(colors().selected_edge, colors().accent, 45)))
                    })
                    .hover(|v| v.border_color(rgb(colors().accent)).bg(finish(Level::Tile)))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(icon(
                                if locked {
                                    "lock"
                                } else if done {
                                    "circle-check"
                                } else if current {
                                    "play"
                                } else {
                                    "book-open"
                                },
                                mark::SMALL,
                                tint,
                            ))
                            .child(
                                txt(format!("Chapter {chapter}  ·  {state}"), ty::META, tint)
                                    .flex_1()
                                    .min_w_0()
                                    .truncate(),
                            )
                            .child(txt(
                                if count > 0 {
                                    format!("{count} of {total}")
                                } else {
                                    format!(
                                        "{total} {}",
                                        if total == 1 { "lesson" } else { "lessons" }
                                    )
                                },
                                ty::META,
                                colors().soft,
                            )),
                    )
                    .child(
                        title(
                            v.title.to_owned(),
                            if look().modern() {
                                ty::ANSWER
                            } else {
                                ty::SMALL_TITLE
                            },
                        )
                        .flex_1(),
                    )
                    .when(count > 0, |v| v.child(bar(count, total, current))),
                );
            }
            for _ in group.len()..chapters {
                line = line.child(
                    div()
                        .flex_1()
                        .px(px(look().space(space::MD)))
                        .py(px(look().space(space::SM))),
                )
            }
            chapter_grid = chapter_grid.child(line)
        }
        let mut bottom = col().gap(px(space::SM)).child(
            row()
                .justify_between()
                .child(title("Path overview", ty::SECTION))
                .when(look().modern() && width >= 620., |v| {
                    v.child(txt(
                        format!("{completed} / {} lessons", path_total),
                        ty::META,
                        colors().soft,
                    ))
                })
                .child(link(cx, "Full curriculum", self.map.clone())),
        );
        let mut section = "";
        for v in &self.courses {
            if section != v.section {
                section = v.section;
                bottom = bottom.child(if desktop_home {
                    title(section.to_owned(), ty::CONTROL)
                } else {
                    cap(section.to_uppercase())
                })
            }
            let (k, total) = (v.done, v.total);
            if desktop_home {
                bottom = bottom.child(
                    surface(
                        tap(cx, v.title.to_owned(), v.syllabus.clone()),
                        if v.id == c.id {
                            Level::Selected
                        } else {
                            Level::Panel
                        },
                    )
                    .rounded(px(look().corner(radius::CONTROL)))
                    .px(px(space::SM))
                    .min_h(px(40.))
                    .py(px(space::XS))
                    .hover(|v| v.bg(rgb(colors().hover)))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::SM))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(title(v.title.to_owned(), ty::CONTROL))
                                    .child(txt(
                                        course_kind(self.path_id, v.id, v.project),
                                        ty::META,
                                        colors().soft,
                                    )),
                            )
                            .when(!narrow, |v| {
                                v.child(div().w(px(90.)).child(bar(k, total, true)))
                            })
                            .child(txt(format!("{k} of {total}"), ty::META, colors().soft))
                            .child(icon("chevron-right", mark::SMALL, colors().soft)),
                    ),
                );
                continue;
            }
            bottom = bottom.child(
                tap(cx, v.title.to_owned(), v.syllabus.clone())
                    .bg(rgb(colors().panel))
                    .border_1()
                    .border_color(rgb(colors().edge))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .px(px(look().space(space::MD)))
                    .py(px(space::SM))
                    .hover(|s| {
                        s.border_color(rgb(if look().modern() {
                            colors().selected_edge
                        } else {
                            colors().accent
                        }))
                    })
                    .child(
                        row()
                            .gap(px(look().space(if narrow { space::XS } else { space::MD })))
                            .child(jewel(k == total, c.id == v.id, mark::MEDIUM as f32))
                            .child(icon(
                                if v.project { "hammer" } else { "book-open" },
                                mark::LARGE,
                                if v.project {
                                    colors().accent
                                } else {
                                    if look().modern() {
                                        colors().soft
                                    } else {
                                        colors().lilac
                                    }
                                },
                            ))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(txt(
                                        course_kind(self.path_id, v.id, v.project),
                                        ty::LABEL,
                                        colors().soft,
                                    ))
                                    .child(title(v.title.to_owned(), ty::ROW_TITLE))
                                    .when(narrow, |v| {
                                        v.child(div().pt(px(space::XS)).child(bar(k, total, false)))
                                    }),
                            )
                            .child(
                                txt(format!("{k} / {total}"), ty::CONTROL, colors().soft)
                                    .flex_none(),
                            )
                            .when(!narrow, |v| {
                                v.child(
                                    div()
                                        .w(px(layout::COURSE_PROGRESS))
                                        .flex_none()
                                        .child(bar(k, total, false)),
                                )
                            })
                            .child(icon("chevron-right", mark::SMALL, colors().soft)),
                    ),
            )
        }
        let target = ls[h.lessons.clone()].iter().filter(|v| v.done).count();
        let small = col()
            .when(sidebar && !look().modern(), |v| {
                v.w(px(layout::SIDEBAR)).flex_none()
            })
            .gap(px(space::SM))
            .child(title("Next reward", ty::SECTION))
            .child(
                card()
                    .p(px(look().space(space::MD)))
                    .gap(px(space::SM))
                    .child(
                        row()
                            .gap(px(space::SM))
                            .child(insignia::badge(
                                "package-open",
                                0,
                                insignia::Finish::Emblem,
                                mark::CHEST,
                            ))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(title("Chapter chest", ty::ROW_TITLE))
                                    .child(txt(
                                        format!("Finish {}", h.title),
                                        ty::CONTROL,
                                        colors().soft,
                                    )),
                            ),
                    )
                    .child(bar(target, h.lessons.len(), true))
                    .child(link(cx, "View achievements", self.awards.clone())),
            );
        let heading = if desktop_home {
            col()
                .gap(px(space::TINY))
                .child(title("Home", if narrow { ty::SECTION } else { ty::PAGE }))
                .when_some(stage, |v, (i, total, stage_title)| {
                    v.child(txt(
                        format!("Study plan · Stage {} of {total} · {stage_title}", i + 1),
                        ty::CONTROL,
                        colors().soft,
                    ))
                })
        } else if let Some((i, total, stage_title)) = stage {
            col()
                .gap(px(space::TINY))
                .child(cap(format!("Study plan   ·   Stage {} of {total}", i + 1)))
                .child(title(
                    stage_title.to_owned(),
                    if look().modern() {
                        ty::SECTION
                    } else {
                        page_size
                    },
                ))
        } else {
            title(
                if self.started {
                    "Pick up where you left off"
                } else {
                    "Your first lesson"
                },
                if compact_hero {
                    ty::CARD_TITLE
                } else {
                    page_size
                },
            )
        };
        let count = txt(
            if desktop_home && n == 0 {
                format!("{} lessons", ls.len())
            } else {
                format!("{n} / {} lessons", ls.len())
            },
            ty::CONTROL,
            colors().soft,
        )
        .flex_none();
        let syllabus = link(cx, "View syllabus", c.syllabus.clone()).flex_none();
        let course = title(
            if desktop_home {
                "Chapter outline".into()
            } else {
                c.title.to_owned()
            },
            if look().modern() {
                ty::CARD_TITLE
            } else {
                ty::SECTION
            },
        );
        let course_heading = if width < if desktop_home { 480. } else { 760. } {
            col()
                .gap(px(space::XS))
                .child(course)
                .child(row().justify_between().child(count).child(syllabus))
        } else {
            row()
                .gap(px(space::SM))
                .child(
                    row()
                        .flex_1()
                        .min_w_0()
                        .gap(px(space::SM))
                        .child(course.min_w_0())
                        .child(count),
                )
                .child(syllabus)
        };
        let compact_heading = compact_hero;
        let actions = |compact: bool| {
            row()
                .gap(px(look().space(if compact {
                    space::MD
                } else {
                    space::LG
                })))
                .when(narrow && !compact, |v| v.justify_between())
                .child(if compact {
                    styled_button(
                        tap(cx, "Study plan", self.plan.clone()),
                        "Study plan",
                        "route",
                        false,
                    )
                    .h(px(layout::ACTION - space::TINY))
                    .px(px(space::SM))
                } else {
                    button(cx, "Study plan", "route", self.plan.clone(), false)
                })
                .child(link(cx, "Switch path", self.paths.clone()))
        };
        let masthead = if desktop_home {
            let actions = row().flex_wrap().gap(px(space::SM)).child(link(
                cx,
                "Study plan",
                self.plan.clone(),
            ));
            #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
            let actions = actions.child(self.path_menu);
            heading_actions(
                heading,
                actions,
                width < 480. || (stage.is_some() && width < 620.),
            )
        } else if let Some((i, total, stage_title)) = stage.filter(|_| compact_heading) {
            col()
                .gap(px(space::XS))
                .child(
                    row()
                        .gap(px(space::SM))
                        .child(
                            cap(format!("PLAN / STAGE {} / {total}", i + 1))
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .child(actions(true).flex_none()),
                )
                .child(
                    title(stage_title.to_owned(), ty::ROW_TITLE)
                        .min_w_0()
                        .truncate(),
                )
        } else {
            let stacked = narrow && !(compact_heading && width >= 440.);
            heading_actions(heading, actions(compact_heading), stacked)
        };
        let mut page = col()
            .gap(px(look().space(if desktop_home {
                space::MD
            } else if compact_hero {
                space::XS
            } else if narrow {
                space::SM
            } else {
                space::LG
            })))
            .child(masthead)
            .child(if sidebar {
                div()
                    .flex()
                    .when(self.bridge_open, |v| v.items_start())
                    .gap(px(look().space(space::MD)))
                    .child(active)
                    .child((self.week)(false).w(px(layout::SIDEBAR)).flex_none())
            } else {
                active
            });
        let chapters_view = col()
            .gap(px(space::MD))
            .child(course_heading)
            .child(chapter_grid);
        if (desktop_home || look().modern()) && look().overview {
            let index = self.overview_tab.min(if look().rewards { 2 } else { 1 });
            let compact = width < 620.;
            #[cfg(target_os = "macos")]
            let tabs = mac::kit::overview(cx, index, look().rewards, self.overview);
            #[cfg(not(target_os = "macos"))]
            let tabs = row()
                .gap(px(if compact { space::TINY } else { space::SM }))
                .children(
                    [
                        (if desktop_home { "Course" } else { "Chapters" }, "layers"),
                        (
                            if desktop_home {
                                "Path"
                            } else {
                                "Path overview"
                            },
                            "route",
                        ),
                        (if desktop_home { "Progress" } else { "Rewards" }, "award"),
                    ]
                    .into_iter()
                    .take(if look().rewards { 3 } else { 2 })
                    .enumerate()
                    .map(|(i, (name, symbol))| {
                        if desktop_home {
                            chip(cx, name, index == i, (self.overview)(i)).aria_selected(index == i)
                        } else {
                            surfaces::tab(
                                cx,
                                name,
                                if width < 490. { "" } else { symbol },
                                index == i,
                                (self.overview)(i),
                                compact,
                            )
                        }
                    }),
                );
            let inner = match index {
                1 => bottom,
                2 => col()
                    .gap(px(space::MD))
                    .when(desktop_home && !l.done, |v| {
                        v.child(txt(
                            format!("Current lesson · {} XP", l.xp),
                            ty::CONTROL,
                            colors().soft,
                        ))
                    })
                    .child((self.journey)())
                    .child(small),
                _ => chapters_view,
            };
            let panel = if desktop_home {
                col()
                    .gap(px(space::SM))
                    .child(tabs)
                    .child(material::reveal(("home-view", index), inner))
            } else {
                surfaces::panel(
                    "overview",
                    tabs,
                    index,
                    inner.p(px(look().space(if compact {
                        space::SM
                    } else {
                        space::LG
                    }))),
                    colors().panel,
                    self.reduce_motion,
                )
            };
            page = page.child(panel);
            if !sidebar && look().rewards {
                page = page.child((self.week)(width >= 700.));
            }
            return page;
        }
        page = page.child(chapters_view);
        if desktop_home {
            if look().rewards && !sidebar {
                page = page.child((self.week)(width >= 700.));
            }
            return page;
        }
        if sidebar {
            if look().overview {
                page = page.child(rule()).child(
                    div()
                        .flex()
                        .gap(px(look().space(space::XL)))
                        .child(bottom.flex_1().min_w_0())
                        .child(small),
                );
            }
        } else {
            if look().rewards {
                let rewards = if look().overview && !narrow {
                    div()
                        .flex()
                        .gap(px(space::MD))
                        .child((self.week)(false).flex_1().min_w_0())
                        .child(small.flex_1().min_w_0())
                } else {
                    col()
                        .gap(px(space::MD))
                        .child((self.week)(width >= 700.))
                        .when(look().overview, |v| v.child(small))
                };
                page = page.child(rewards);
            }
            if look().overview {
                page = page.child(rule()).child(bottom);
            }
        }
        page
    }
}

pub(super) fn warmup(cx: &Cx, i: usize, toggle: Act, body: Option<Div>) -> Div {
    let open = body.is_some();
    col()
        .gap(px(space::SM))
        .child(rule())
        .child(
            tap(cx, format!("Warm-up for stage {}", i + 1), toggle)
                .flex()
                .items_center()
                .gap(px(space::XS))
                .hover(|v| v.bg(rgb(colors().hover)))
                .child(icon(
                    "lightbulb",
                    mark::MEDIUM,
                    if look().modern() {
                        colors().soft
                    } else {
                        colors().lilac
                    },
                ))
                .child(
                    txt(
                        "Warm-up   ·   Work through an example",
                        ty::BODY,
                        if look().modern() {
                            colors().soft
                        } else {
                            colors().lilac
                        },
                    )
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(icon(
                    if open { "chevron-up" } else { "chevron-down" },
                    mark::MEDIUM,
                    colors().soft,
                )),
        )
        .children(body)
}

pub(super) fn warmup_content(
    cx: &Cx,
    example: &str,
    task: &str,
    hint: &str,
    large: bool,
    show_hint: bool,
    reveal: Act,
) -> Div {
    col()
        .gap(px(space::SM))
        .child(lesson::rich(example, large))
        .child(cap("TRY IT   /   UNGRADED"))
        .child(lesson::rich(task, large))
        .child(row().child(chip(
            cx,
            if show_hint {
                "Hide hint"
            } else {
                "Show a hint"
            },
            show_hint,
            reveal,
        )))
        .when(show_hint, |v| {
            v.child(lesson::rich(hint, large).text_color(rgb(colors().green)))
        })
}

#[cfg(test)]
mod tests {
    use super::{Step, lesson_action_label, previous_completed};

    #[test]
    fn practiced_names_the_previous_completed_lesson_in_course_order() {
        let steps = [
            Step {
                id: "first",
                title: "First",
                done: true,
                xp: 10,
            },
            Step {
                id: "second",
                title: "Second",
                done: false,
                xp: 10,
            },
            Step {
                id: "third",
                title: "Third",
                done: true,
                xp: 10,
            },
            Step {
                id: "fourth",
                title: "Fourth",
                done: false,
                xp: 10,
            },
        ];
        assert_eq!(previous_completed(&steps, 0), None);
        assert_eq!(previous_completed(&steps, 1), Some("First"));
        assert_eq!(previous_completed(&steps, 2), Some("First"));
        assert_eq!(previous_completed(&steps, 3), Some("Third"));
        assert_eq!(previous_completed(&steps, 9), None);
    }

    #[test]
    fn current_lesson_action_reflects_the_path_and_pending_retry() {
        assert_eq!(lesson_action_label(false, false, false), "Start learning");
        assert_eq!(lesson_action_label(false, true, false), "Continue learning");
        assert_eq!(lesson_action_label(false, false, true), "Retry lesson");
        assert_eq!(lesson_action_label(false, true, true), "Retry lesson");
        assert_eq!(lesson_action_label(true, true, true), "Review path");
    }
}
