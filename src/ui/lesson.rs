use super::figure::{Kind, figure};
use super::{navigation_tokens as nav, *};
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui_component::clipboard::Clipboard;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

#[derive(Default)]
struct Passage {
    text: String,
    styles: Vec<(std::ops::Range<usize>, HighlightStyle)>,
    code_fonts: Vec<(std::ops::Range<usize>, SharedString)>,
}

impl Passage {
    fn take(&mut self) -> StyledText {
        StyledText::new(std::mem::take(&mut self.text))
            .with_highlights(std::mem::take(&mut self.styles))
            .with_font_family_overrides(std::mem::take(&mut self.code_fonts))
    }

    fn text_block(&mut self, page: Div) -> Div {
        if self.text.is_empty() {
            return page;
        }
        page.child(div().min_w_0().child(self.take()))
    }
}

pub(super) fn rich(body: &str, large: bool) -> Div {
    let size = if large {
        ty::READING_LARGE
    } else {
        ty::READING
    };
    let mut page = col()
        .min_w_0()
        .gap(px(space::SM))
        .text_size(px(size as f32))
        .when(look().serif, |v| {
            v.font_family(ty::DISPLAY_FONT)
                .text_size(px(size as f32 + 2.))
        })
        .line_height(relative(look().leading as f32 / 100.));
    let mut line = Passage::default();
    let mut lists = Vec::new();
    let (mut bold, mut ital) = (0i32, 0i32);
    let mut fence = None;
    for ev in Parser::new_ext(body, Options::ENABLE_MATH) {
        match ev {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                page = line.text_block(page);
                fence = match lang.trim() {
                    "tex" | "latex" | "math" => Some(Kind::Formula),
                    "mermaid" => Some(Kind::Diagram),
                    _ => None,
                };
            }
            Event::InlineMath(s) | Event::DisplayMath(s) => {
                page = line
                    .text_block(page)
                    .child(figure(Kind::Formula, &s, large));
            }
            Event::Start(Tag::Heading { .. } | Tag::CodeBlock(_)) => {
                page = line.text_block(page);
            }
            Event::End(TagEnd::Heading(level)) => {
                let size = match level {
                    pulldown_cmark::HeadingLevel::H1 | pulldown_cmark::HeadingLevel::H2 => {
                        ty::SECTION
                    }
                    _ => ty::CARD_TITLE,
                };
                page = page.child(
                    div()
                        .font_family(look().display())
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(size as f32))
                        .line_height(relative(ty::DISPLAY_LEADING))
                        .child(line.take()),
                );
            }
            Event::End(TagEnd::CodeBlock) => {
                page = page.child(match fence.take() {
                    Some(kind) => figure(kind, &line.text, large),
                    None if look().modern() => example(line.text.trim_end_matches('\n'), large),
                    None => block(line.text.trim_end_matches('\n')),
                });
                line = Passage::default();
            }
            Event::Start(Tag::Strong) => bold += 1,
            Event::End(TagEnd::Strong) => bold -= 1,
            Event::Start(Tag::Emphasis) => ital += 1,
            Event::End(TagEnd::Emphasis) => ital -= 1,
            Event::Start(Tag::List(start)) => lists.push(start),
            Event::End(TagEnd::List(_)) => {
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                page = line.text_block(page);
                line.text
                    .push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                if let Some(Some(n)) = lists.last_mut() {
                    line.text.push_str(&format!("{n}.  "));
                    *n += 1;
                } else {
                    line.text.push_str("•  ");
                }
            }
            Event::End(TagEnd::Item | TagEnd::Paragraph) => page = line.text_block(page),
            Event::HardBreak | Event::SoftBreak => line.text.push('\n'),
            Event::Rule => page = line.text_block(page).child(rule()),
            Event::Text(ref s)
            | Event::Code(ref s)
            | Event::InlineHtml(ref s)
            | Event::Html(ref s) => {
                let from = line.text.len();
                line.text.push_str(s);
                let literal = matches!(ev, Event::Code(_));
                if literal && from != line.text.len() {
                    line.code_fonts
                        .push((from..line.text.len(), look().mono().into()));
                }
                if (bold > 0 || ital > 0 || literal) && from != line.text.len() {
                    line.styles.push((
                        from..line.text.len(),
                        HighlightStyle {
                            color: Some(
                                rgb(if literal {
                                    colors().code
                                } else {
                                    colors().accent
                                })
                                .into(),
                            ),
                            background_color: literal.then(|| rgb(colors().lift).into()),
                            font_weight: (bold > 0).then_some(FontWeight::BOLD),
                            font_style: (ital > 0).then_some(FontStyle::Italic),
                            ..Default::default()
                        },
                    ));
                }
            }
            _ => {}
        }
    }
    line.text_block(page)
}

fn example(text: &str, large: bool) -> Div {
    let size = if large { ty::READING } else { ty::CONTROL };
    let content: SharedString = text.to_owned().into();
    col()
        .w_full()
        .min_w_0()
        .bg(material::fill(Level::Well))
        .rounded(px(look().corner(radius::CONTROL)))
        .border_1()
        .border_color(rgb(colors().edge))
        .child(
            row()
                .justify_between()
                .px(px(space::SM))
                .py(px(space::XXS))
                .when(look().modern(), |v| {
                    v.gap(px(space::XS))
                        .child(icon("code-xml", mark::MEDIUM, colors().soft))
                })
                .child(cap("EXAMPLE").when(look().modern(), |v| v.flex_1()))
                .child(
                    Clipboard::new(("copy-example", next_id()))
                        .accessibility_label("Copy example")
                        .tooltip("Copy example")
                        .label("Copy")
                        .value(content.clone()),
                ),
        )
        .child(rule())
        .child(
            mono(content)
                .min_w_0()
                .text_size(px(size as f32))
                .p(px(space::SM)),
        )
}

pub(super) fn block(body: &str) -> Div {
    div()
        .min_w_0()
        .p(px(look().space(space::MD)))
        .rounded(px(look().corner(radius::CONTROL)))
        .bg(material::fill(Level::Well))
        .border_1()
        .border_color(rgb(colors().edge))
        .child(mono(body.to_owned()).min_w_0())
}
impl Hall {
    pub fn study(&self, id: &str, height: f32, cx: &Cx) -> Div {
        let Some((m, c, h, l)) = self.lib.lookup(id) else {
            return div();
        };
        let e = &l.exercise;
        let (nav, next) = self.lesson_toolbar(m, c, h, l, cx);
        let narrow = nav::stacked();
        let short = nav::work_height() < 450.;
        let compact = nav::read_width() < 510.;
        let reading = if self.p.large {
            ty::READING_LARGE
        } else {
            ty::READING
        };
        let mut left = col()
            .flex_none()
            .min_w_0()
            .p(px(nav::inset(nav::read_width())))
            .gap(px(nav::gap()))
            .child(
                row()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .when(!compact && c.project, |row| {
                        row.child(txt(course_label(m, c), ty::META, colors().accent))
                            .child(div().flex_1())
                    })
                    .child(chip(
                        cx,
                        if self.p.bookmarks.contains(id) {
                            "Bookmarked"
                        } else {
                            "Bookmark"
                        },
                        self.p.bookmarks.contains(id),
                        Act::Bookmark,
                    ))
                    .child(chip(cx, "My notes", self.show_notes, Act::Notes))
                    .when(cfg!(target_os = "macos"), |v| {
                        v.child(chip(
                            cx,
                            "Python lab",
                            self.notebook.is_some(),
                            Act::Notebook,
                        ))
                    }),
            );
        if self.show_notes {
            left = left
                .child(Textarea::new(&self.notes).h(px(layout::NOTES)))
                .child(txt(
                    "Private notes save on this device.",
                    ty::META,
                    colors().soft,
                ))
        }
        left = left.child(title(l.title.clone(), nav::heading_size()).min_w_0());
        if !l.primer.is_empty() {
            let expanded = self.primer_open.unwrap_or(look().primers);
            left = left.child(
                col()
                    .gap(px(space::SM))
                    .border_l_2()
                    .border_color(rgb(colors().lilac))
                    .bg(rgb(colors().panel))
                    .p(px(space::SM))
                    .child(
                        tap(cx, "First principles", Act::Primer)
                            .flex()
                            .items_center()
                            .gap(px(space::XS))
                            .child(icon("book-open", mark::MEDIUM, colors().lilac))
                            .child(
                                txt("First principles", ty::BODY, colors().lilac)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .flex_1(),
                            )
                            .child(icon(
                                if expanded {
                                    "chevron-up"
                                } else {
                                    "chevron-down"
                                },
                                mark::MEDIUM,
                                colors().soft,
                            )),
                    )
                    .when(expanded, |v| v.child(rich(&l.primer, self.p.large))),
            );
        }
        if e.portfolio() {
            left = self.task(left, e, cx).child(rule());
        }
        left = left.child(rich(&l.body, self.p.large));
        let has_media = l.assets.iter().any(|id| {
            m.assets
                .iter()
                .any(|a| &a.id == id && matches!(a.kind.as_str(), "mp4" | "wav"))
        });
        if !has_media && !l.example.is_empty() {
            left = left.child(example(&l.example, self.p.large))
        }
        for a in l
            .assets
            .iter()
            .filter_map(|id| m.assets.iter().find(|a| a.id == *id))
        {
            let mut item = col().gap(px(space::XS));
            match a.kind.as_str() {
                "mp4" | "wav" => {
                    let video = a.kind == "mp4";
                    item = item
                        .bg(rgb(colors().panel))
                        .border_1()
                        .border_color(rgb(colors().edge))
                        .rounded(px(look().corner(radius::CONTROL)))
                        .p(px(space::SM));
                    item = item
                        .child(
                            row()
                                .flex_wrap()
                                .gap(px(space::XS))
                                .child(button(
                                    cx,
                                    if video { "Play video" } else { "Play audio" },
                                    "play",
                                    Act::SaveAsset(a.id.clone(), true),
                                    true,
                                ))
                                .child(button(
                                    cx,
                                    "Save a copy…",
                                    "download",
                                    Act::SaveAsset(a.id.clone(), false),
                                    false,
                                )),
                        )
                        .child(txt(
                            "Opens in your local media player.",
                            ty::META,
                            colors().soft,
                        ))
                }
                "png" => {
                    if let Ok(b) = STANDARD.decode(&a.data) {
                        item = item.child(
                            img(Arc::new(Image::from_bytes(ImageFormat::Png, b)))
                                .w_full()
                                .max_h(px(layout::FIGURE_MAX))
                                .object_fit(ObjectFit::Contain),
                        )
                    }
                }
                "diagram" => item = item.child(block(&a.data)),
                _ => item = item.child(rich(&a.data, self.p.large)),
            }
            left = left.child(item.child(txt(a.caption.clone(), ty::CONTROL, colors().soft)))
        }
        if has_media && !l.example.is_empty() {
            left = left.child(example(&l.example, self.p.large));
        }
        if !e.portfolio() {
            left = self.task(left, e, cx);
        }
        if narrow && self.notebook.is_none() {
            left = left.child(row().child(button(
                cx,
                if e.portfolio() {
                    "Open writing studio"
                } else {
                    "Open exercise"
                },
                "arrow-right",
                Act::ShowTask(true),
                true,
            )));
        }
        if !l.sources.is_empty() {
            left = left.child(rule()).child(cap("SOURCES"));
        }
        for src in &l.sources {
            let name = url::Url::parse(&src.url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_default();
            let label = format!("{name}   ·   Checked {}   {}", src.checked, src.revision);
            left = left.child(
                tap(cx, label.clone(), Act::Link(src.url.clone()))
                    .flex()
                    .items_center()
                    .gap(px(space::XS))
                    .min_w_0()
                    .hover(|link| link.bg(rgb(colors().hover)))
                    .child(txt(label, ty::CONTROL, colors().soft).flex_1().min_w_0())
                    .child(icon("chevron-right", mark::SMALL, colors().soft)),
            )
        }
        if self.notebook.is_some() {
            return self.lesson_panes(id, nav, left, self.notebook_view(e, height, cx));
        }
        if e.portfolio() {
            return self.writing_studio(m, l, nav, next, left, cx);
        }
        let earned = self.p.done(m, l);
        let mut right = col()
            .flex_none()
            .min_w_0()
            .gap(px(nav::gap()))
            .p(px(nav::inset(nav::work_width())))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(title(
                        e.label().to_owned(),
                        if short { ty::ROW_TITLE } else { ty::CARD_TITLE },
                    ))
                    .when((short || narrow) && !self.on_results_tab(e), |row| {
                        row.when_some(self.report.as_ref(), |row, (r, sent, _)| {
                            let (symbol, message, color) = match (r.pass, sent) {
                                (true, true) => ("circle-check", "Submitted", colors().green),
                                (true, false) => ("circle-check", "Passed", colors().green),
                                _ => ("circle-x", "Try again", colors().red),
                            };
                            row.child(tag(symbol, message, color))
                        })
                    })
                    .child(tag(
                        if earned { "circle-check" } else { "sparkles" },
                        if earned {
                            "Completed".into()
                        } else {
                            format!("{} XP", e.xp)
                        },
                        if earned {
                            colors().green
                        } else {
                            colors().xp()
                        },
                    )),
            )
            .when(narrow && !e.code(), |v| {
                v.child(rich(&e.task, self.p.large))
            });
        let results = self.on_results_tab(e);
        if !results {
            right = right.child(if e.code() {
                self.code(e, nav::editor_height(), None, cx)
            } else {
                self.lab(e, cx)
            });
        }
        let compact_actions = nav::work_width() < 432.;
        let controls = row()
            .gap(px(space::XS))
            .flex_wrap()
            .child(button(
                cx,
                if self.busy { "Checking…" } else { "Submit" },
                "check",
                Act::Run(true),
                true,
            ))
            .child(button(
                cx,
                "Run",
                if compact_actions { "" } else { "play" },
                Act::Run(false),
                false,
            ))
            .child(
                button(
                    cx,
                    "Reset",
                    if nav::work_width() < 490. {
                        ""
                    } else {
                        "rotate-ccw"
                    },
                    Act::Reset,
                    false,
                )
                .bg(material::fill(Level::Well))
                .shadow(vec![])
                .hover(|v| v.border_color(rgb(colors().red))),
            )
            .child(
                button(
                    cx,
                    if self.show_solution && nav::work_width() < 490. {
                        "Hide"
                    } else if self.show_solution {
                        "Hide solution"
                    } else {
                        "Solution"
                    },
                    if compact_actions { "" } else { "eye" },
                    Act::Solution,
                    false,
                )
                .bg(material::fill(if self.show_solution {
                    Level::Selected
                } else {
                    Level::Well
                }))
                .shadow(vec![])
                .aria_expanded(self.show_solution)
                .hover(|v| v.border_color(rgb(colors().lilac))),
            );
        // In a short window Results brings the same comparison above the fold.
        // No second assessment is triggered, and the draft stays in its editor.
        let (before, after) = if self.on_results_tab(e) {
            (None, Some(controls))
        } else {
            (Some(controls), None)
        };
        right = right.children(before);
        let mut solution = col().gap(px(space::SM));
        if self.show_solution {
            let answer = match e.kind.as_str() {
                "order" => col().gap(px(space::XS)).children(
                    e.solution
                        .split('~')
                        .enumerate()
                        .map(|(i, item)| txt(format!("{}.  {item}", i + 1), reading, colors().ink)),
                ),
                "pick" => txt(e.solution.clone(), reading, colors().ink),
                _ => block(&e.solution),
            };
            solution = solution
                .child(cap("ONE SOLUTION"))
                .child(answer)
                .child(rich(&e.feedback, self.p.large))
        }
        if let Some((r, submitted, xp)) = &self.report {
            let color = if r.pass { colors().green } else { colors().red };
            let status = match (r.pass, submitted, xp) {
                (true, true, 0) => "Review complete".into(),
                (true, true, _) => format!("Complete   ·   +{xp} XP"),
                (true, false, _) => "Passed   ·   Submit to record".into(),
                _ => "Try again".into(),
            };
            let mut info = card()
                .when(look().modern(), |v| {
                    v.border_color(rgb(mix(colors().edge, color, 24)))
                })
                .gap(px(space::SM))
                .p(px(look().space(space::MD)))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .justify_between()
                        .child(tag(
                            if r.pass { "circle-check" } else { "circle-x" },
                            status,
                            color,
                        ))
                        .when(r.pass && *submitted, |v| {
                            v.child(button(cx, next.0, "arrow-right", next.1, false))
                        }),
                );
            if let Some(reward) = &self.celebration {
                info = info.children(reward.receipt());
            }
            if let Some(diff) = &r.comparison {
                info = info.child(comparison(diff, *submitted));
            } else if !r.output.is_empty() {
                info = info.child(mono(r.output.clone()))
            }
            if r.pass {
                info = info.child(rich(&e.feedback, self.p.large))
            } else if *submitted {
                info = info.child(rich(&e.hint, self.p.large).text_color(rgb(colors().accent)))
            }
            if *submitted && r.pass && self.p.credentials.contains_key(&m.id) {
                info = info.child(link(cx, "View certificate", Act::Go(Page::Certificates)))
            }
            right = right.child(if results {
                self.code(
                    e,
                    nav::editor_height(),
                    Some(info.when(look().modern(), |v| v.border_0().bg(rgba(0)))),
                    cx,
                )
            } else {
                info
            })
        } else if results {
            right = right.child(self.code(e, nav::editor_height(), None, cx));
        } else if !self.show_solution {
            right = right.child(rule()).child(txt(
                "Run checks your work. Submit records the result and awards XP on your first pass.",
                ty::CONTROL,
                colors().soft,
            ))
        }
        right = right
            .children(after)
            .when(self.show_solution, |v| v.child(solution));
        if narrow && e.code() {
            right = self.task(right, e, cx);
        }
        self.lesson_panes(id, nav, left, right)
    }
    pub(super) fn lesson_panes(&self, id: &str, nav: Div, left: Div, right: Div) -> Div {
        let single = nav::stacked();
        let left_open = !single || !self.show_task;
        let right_open = !single || self.show_task;
        let reading = col()
            .min_w_0()
            .min_h_0()
            .when(!single, |v| {
                v.w(relative(look().share()))
                    .when(look().reverse, |v| v.border_l_1())
                    .when(!look().reverse, |v| v.border_r_1())
                    .border_color(rgb(colors().edge))
            })
            .when(single, |v| v.flex_1())
            .when(!left_open, |v| v.hidden())
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .child(left.w_full().max_w(px(nav::READING_MAX)))
                    .overflow_y_scrollbar()
                    .id(SharedString::from(format!("lesson-{id}"))),
            );
        let work = col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgba(colors().workspace_overlay))
            .when(!right_open, |v| v.hidden())
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .child(right.w_full().max_w(px(
                        if !self.review.is_empty() && self.notebook.is_none() {
                            nav::DRAFT_MAX
                        } else {
                            nav::LAB_MAX
                        },
                    )))
                    .overflow_y_scrollbar()
                    .id(SharedString::from(format!(
                        "lab-{id}-{}-{}",
                        self.tab,
                        self.notebook.is_some()
                    ))),
            );
        col().flex_1().min_h_0().min_w_0().child(nav).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(look().reverse && !single, |v| v.flex_row_reverse())
                .child(reading)
                .child(work),
        )
    }
    fn task(&self, mut left: Div, e: &Exercise, cx: &Cx) -> Div {
        left = left
            .child(rule())
            .child(title("Your task", ty::CARD_TITLE).text_color(rgb(colors().accent)))
            .child(rich(&e.task, self.p.large))
            .child(row().child(button(
                cx,
                if self.show_hint {
                    "Hide hint"
                } else {
                    "Get a hint"
                },
                "lightbulb",
                Act::Hint,
                false,
            )));
        if self.show_hint {
            left = left.child(
                div()
                    .bg(material::fill(Level::Selected))
                    .border_l_2()
                    .border_color(rgb(colors().accent))
                    .px(px(look().space(space::MD)))
                    .py(px(space::SM))
                    .child(rich(&e.hint, self.p.large)),
            )
        }
        left
    }

    pub fn save_asset(&mut self, id: &str, play: bool, cx: &mut Cx) {
        let Some((m, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let Some(a) = m.assets.iter().find(|a| {
            a.id == id && l.assets.contains(&a.id) && matches!(a.kind.as_str(), "mp4" | "wav")
        }) else {
            return;
        };
        let Ok(bytes) = STANDARD.decode(&a.data) else {
            return;
        };
        let ext = a.kind.clone();
        if play {
            let path = home()
                .join("Media")
                .join(format!("{}.{ext}", digest(&bytes)));
            self.msg = atomic(&path, &bytes)
                .and_then(|_| Ok(open::that_detached(&path)?))
                .map(|_| format!("Opened {id} in the local player."))
                .unwrap_or_else(|e| {
                    format!("Could not play {id}. Save a copy to choose another player. {e}")
                });
            cx.notify();
            return;
        }
        let rx = cx.prompt_for_new_path(
            &dirs::download_dir().unwrap_or_else(home),
            Some(&format!("{id}.{ext}")),
        );
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(p))) = rx.await {
                let r = if p.extension().is_some_and(|s| s == ext.as_str()) {
                    atomic(&p, &bytes)
                } else {
                    Err(anyhow::anyhow!("Use the .{ext} file extension"))
                };
                this.update(cx, |v, cx| {
                    v.msg = r
                        .map(|_| format!("Saved to {}", p.display()))
                        .unwrap_or_else(|e| e.to_string());
                    cx.notify()
                })
                .ok();
            }
        })
        .detach()
    }
}
fn comparison(diff: &Comparison, submitted: bool) -> Div {
    let expected = diff.expected.split('\n').collect::<Vec<_>>();
    let actual = diff.actual.split('\n').collect::<Vec<_>>();
    let total = expected.len().max(actual.len());
    let matched = expected.iter().zip(&actual).filter(|(x, y)| x == y).count();
    let action = if submitted {
        "Submission"
    } else {
        "Run output"
    };
    let unit = if total == 1 { "line" } else { "lines" };
    let summary = txt(
        format!("{action}   ·   {matched} of {total} {unit} matched"),
        ty::META,
        colors().soft,
    );
    let cell_space = nav::work_width()
        - 2. * nav::inset(nav::work_width())
        - 2. * look().space(space::MD)
        - 2. * space::SM
        - mark::MEDIUM as f32;
    let cell_limit = (cell_space / (ty::CONTROL as f32 * 1.3)).min(20.) as usize;
    if total > 50
        || expected
            .iter()
            .chain(&actual)
            .any(|s| s.chars().count() > cell_limit)
    {
        return col()
            .gap(px(space::XS))
            .child(summary)
            .child(cap("EXPECTED"))
            .child(mono(diff.expected.clone()))
            .child(cap("ACTUAL"))
            .child(mono(if diff.actual.is_empty() {
                "(no output)".to_owned()
            } else {
                diff.actual.clone()
            }));
    }
    let mut table = col().gap(px(space::XS)).child(summary).child(rule()).child(
        row()
            .gap(px(space::SM))
            .child(div().w(px(mark::MEDIUM as f32)))
            .child(cap("EXPECTED").flex_1())
            .child(cap("ACTUAL").flex_1()),
    );
    for i in 0..total {
        let (a, b) = (expected.get(i), actual.get(i));
        let ok = a == b;
        let color = if ok { colors().green } else { colors().red };
        let visible = |s: Option<&&str>| match s {
            None => "—".to_owned(),
            Some(&"") => "(empty)".to_owned(),
            Some(v) if !ok && v.trim() != *v => format!("“{v}”"),
            Some(v) => (*v).to_owned(),
        };
        table = table.child(
            row()
                .gap(px(space::SM))
                .when(look().modern(), |v| {
                    v.rounded(px(look().corner(radius::CHIP)))
                        .bg(rgb(colors().signal(ok)))
                        .p(px(space::XS))
                })
                .child(icon(if ok { "check" } else { "x" }, mark::MEDIUM, color))
                .child(mono(visible(a)).flex_1().min_w_0())
                .child(mono(visible(b)).text_color(rgb(color)).flex_1().min_w_0()),
        )
    }
    table
}
