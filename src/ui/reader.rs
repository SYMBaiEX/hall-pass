#[cfg(not(target_family = "wasm"))]
use super::figure::{Kind, figure};
use super::*;
#[cfg(not(target_family = "wasm"))]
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

    fn text_block(&mut self, page: Div, blocks: &mut usize) -> Div {
        if self.text.is_empty() {
            return page;
        }
        *blocks += 1;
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
    let mut blocks = 0usize;
    let mut lists = Vec::new();
    let (mut bold, mut ital) = (0i32, 0i32);
    let mut fence = None;
    for ev in Parser::new_ext(body, Options::ENABLE_MATH) {
        match ev {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                page = line.text_block(page, &mut blocks);
                fence = match lang.trim() {
                    "tex" | "latex" | "math" => Some(Kind::Formula),
                    "mermaid" => Some(Kind::Diagram),
                    _ => None,
                };
            }
            Event::InlineMath(s) | Event::DisplayMath(s) => {
                page = line
                    .text_block(page, &mut blocks)
                    .child(figure(Kind::Formula, &s, large));
                blocks += 1;
            }
            Event::Start(Tag::Heading { .. } | Tag::CodeBlock(_)) => {
                page = line.text_block(page, &mut blocks);
            }
            Event::End(TagEnd::Heading(level)) => {
                let (size, before) = match level {
                    pulldown_cmark::HeadingLevel::H1 | pulldown_cmark::HeadingLevel::H2 => {
                        (ty::SECTION, space::SM)
                    }
                    _ => (ty::CARD_TITLE, space::XS),
                };
                page = page.child(
                    div()
                        .when(blocks > 0, |v| v.mt(px(look().space(before))))
                        .font_family(look().display())
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(size as f32))
                        .line_height(relative(ty::DISPLAY_LEADING))
                        .child(line.take()),
                );
                blocks += 1;
            }
            Event::End(TagEnd::CodeBlock) => {
                page = page.child(match fence.take() {
                    Some(kind) => figure(kind, &line.text, large),
                    None if look().modern() => example(line.text.trim_end_matches('\n'), large),
                    None => block(line.text.trim_end_matches('\n')),
                });
                blocks += 1;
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
                page = line.text_block(page, &mut blocks);
                line.text
                    .push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                if let Some(Some(n)) = lists.last_mut() {
                    line.text.push_str(&format!("{n}.  "));
                    *n += 1;
                } else {
                    line.text.push_str("•  ");
                }
            }
            Event::End(TagEnd::Item | TagEnd::Paragraph) => {
                page = line.text_block(page, &mut blocks)
            }
            Event::HardBreak | Event::SoftBreak => line.text.push('\n'),
            Event::Rule => {
                page = line.text_block(page, &mut blocks).child(rule());
                blocks += 1;
            }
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
    line.text_block(page, &mut blocks)
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn example(text: &str, large: bool) -> Div {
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

#[cfg(target_family = "wasm")]
enum Kind {
    Formula,
    Diagram,
}
#[cfg(target_family = "wasm")]
fn figure(_: Kind, text: &str, _: bool) -> Div {
    block(text)
}
#[cfg(target_family = "wasm")]
pub(super) fn example(text: &str, _: bool) -> Div {
    block(text)
}
