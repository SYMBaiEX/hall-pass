use super::figure::{Kind, figure, math_run};
use super::*;
#[cfg(not(target_family = "wasm"))]
use gpui_component::clipboard::Clipboard;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::ops::Range;

#[derive(Default)]
struct Passage {
    marker: Option<(usize, String)>,
    end: Option<(TextLayout, usize)>,
    text: String,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    code_fonts: Vec<(Range<usize>, SharedString)>,
    inline_math: Vec<(usize, String)>,
}

impl Passage {
    fn take(&mut self) -> StyledText {
        self.inline_math.clear();
        let len = self.text.len();
        let text = StyledText::new(std::mem::take(&mut self.text))
            .with_highlights(std::mem::take(&mut self.styles))
            .with_font_family_overrides(std::mem::take(&mut self.code_fonts));
        self.end = Some((text.layout().clone(), len));
        text
    }

    fn take_inline(&mut self, em: f32, leading: f32) -> Div {
        self.end = None;
        inline_flow(
            std::mem::take(&mut self.text),
            std::mem::take(&mut self.styles),
            std::mem::take(&mut self.code_fonts),
            std::mem::take(&mut self.inline_math),
            &mut self.end,
            em,
            leading,
        )
    }

    fn text_block(&mut self, page: Div, blocks: &mut usize, em: f32, leading: f32) -> Div {
        if self.text.is_empty() && self.inline_math.is_empty() {
            return page;
        }
        *blocks += 1;
        let content = if self.inline_math.is_empty() {
            div().min_w_0().child(self.take())
        } else {
            self.take_inline(em, leading)
        };
        if let Some((depth, marker)) = self.marker.take() {
            return page.child(
                row()
                    .min_w_0()
                    .items_start()
                    .pl(px(depth as f32 * em))
                    .gap(px(space::XS))
                    .child(
                        div()
                            .flex_none()
                            .text_color(rgb(colors().soft))
                            .child(marker),
                    )
                    .child(content.flex_1()),
            );
        }
        page.child(content)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum InlinePiece {
    Text(Range<usize>),
    Math(String),
}

fn inline_pieces(text: &str, math: &[(usize, String)]) -> Vec<InlinePiece> {
    let mut pieces = Vec::new();
    let mut cursor = 0usize;
    for (at, source) in math {
        let at = (*at).clamp(cursor, text.len());
        if at > cursor {
            pieces.push(InlinePiece::Text(cursor..at));
        }
        pieces.push(InlinePiece::Math(source.clone()));
        cursor = at;
    }
    if cursor < text.len() {
        pieces.push(InlinePiece::Text(cursor..text.len()));
    }
    pieces
}

fn advance_while(
    text: &str,
    mut pos: usize,
    end: usize,
    predicate: impl Fn(char) -> bool,
) -> usize {
    while pos < end {
        let Some(ch) = text[pos..end].chars().next() else {
            break;
        };
        if !predicate(ch) {
            break;
        }
        pos += ch.len_utf8();
    }
    pos
}

fn word_ranges(
    text: &str,
    range: Range<usize>,
    atomic: &[(Range<usize>, SharedString)],
) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut pos = range.start;
    while pos < range.end {
        let start = pos;
        pos = advance_while(text, pos, range.end, char::is_whitespace);
        let word = pos;
        loop {
            pos = advance_while(text, pos, range.end, |ch| !ch.is_whitespace());
            let end = atomic
                .iter()
                .filter_map(|(inside, _)| {
                    let end = inside.end.min(range.end);
                    (word < end && pos >= inside.start && end > pos).then_some(end)
                })
                .max();
            let Some(end) = end else { break };
            pos = end;
        }
        pos = advance_while(text, pos, range.end, char::is_whitespace);
        if pos == start {
            break;
        }
        words.push(start..pos);
    }
    words
}

fn clipped<T: Clone>(ranges: &[(Range<usize>, T)], outer: &Range<usize>) -> Vec<(Range<usize>, T)> {
    ranges
        .iter()
        .filter_map(|(inner, value)| {
            let start = inner.start.max(outer.start);
            let end = inner.end.min(outer.end);
            (start < end).then(|| (start - outer.start..end - outer.start, value.clone()))
        })
        .collect()
}

fn styled_slice(
    text: &str,
    range: Range<usize>,
    styles: &[(Range<usize>, HighlightStyle)],
    code_fonts: &[(Range<usize>, SharedString)],
) -> StyledText {
    StyledText::new(text[range.clone()].to_owned())
        .with_highlights(clipped(styles, &range))
        .with_font_family_overrides(clipped(code_fonts, &range))
}

fn math_fallback(source: &str) -> StyledText {
    let source = source.trim();
    let len = source.len();
    StyledText::new(source.to_owned())
        .with_highlights(vec![(
            0..len,
            HighlightStyle {
                color: Some(rgb(colors().code).into()),
                background_color: Some(rgb(colors().lift).into()),
                ..Default::default()
            },
        )])
        .with_font_family_overrides(vec![(0..len, look().mono().into())])
}

enum InlineMath {
    Raster(AnyElement),
    Fallback(StyledText),
}

fn inline_math_presentation(source: &str, em: f32, leading: f32) -> InlineMath {
    if let Some(run) = math_run(source, em, leading) {
        return InlineMath::Raster(run);
    }
    InlineMath::Fallback(math_fallback(source))
}

fn inline_math_element(source: &str, em: f32, leading: f32) -> AnyElement {
    match inline_math_presentation(source, em, leading) {
        InlineMath::Raster(run) => run,
        InlineMath::Fallback(text) => text.into_any_element(),
    }
}

fn inline_flow(
    text: String,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    code_fonts: Vec<(Range<usize>, SharedString)>,
    math: Vec<(usize, String)>,
    end: &mut Option<(TextLayout, usize)>,
    em: f32,
    leading: f32,
) -> Div {
    let mut lines = vec![Vec::new()];
    for piece in inline_pieces(&text, &math) {
        match piece {
            InlinePiece::Math(source) => {
                let line = lines.last_mut().expect("inline flow always has a line");
                line.push(inline_math_element(&source, em, leading));
                *end = None;
            }
            InlinePiece::Text(range) => {
                let mut start = range.start;
                while start < range.end {
                    let rest = &text[start..range.end];
                    let line_end = rest.find('\n').map(|n| start + n).unwrap_or(range.end);
                    let tokens = word_ranges(&text, start..line_end, &code_fonts)
                        .into_iter()
                        .map(|word| {
                            let len = word.len();
                            let token = styled_slice(&text, word, &styles, &code_fonts);
                            *end = Some((token.layout().clone(), len));
                            token.into_any_element()
                        });
                    lines
                        .last_mut()
                        .expect("inline flow always has a line")
                        .extend(tokens);
                    if line_end == range.end {
                        break;
                    }
                    lines.push(Vec::new());
                    start = line_end + '\n'.len_utf8();
                }
            }
        }
    }
    if end.is_none() && cfg!(target_os = "macos") {
        // Raster math has no text layout. A zero-width glyph after the formula
        // follows it onto the correct wrapped line.
        let anchor = StyledText::new("\u{200b}");
        *end = Some((anchor.layout().clone(), 0));
        lines.last_mut().unwrap().push(anchor.into_any_element());
    }
    col()
        .w_full()
        .min_w_0()
        .children(lines.into_iter().map(|mut children| {
            if children.is_empty() {
                children.push(StyledText::new(" ").into_any_element());
            }
            row()
                .w_full()
                .min_w_0()
                .flex_wrap()
                .items_end()
                .children(children)
                .into_any_element()
        }))
}

const FIRST_CHECK_SPLIT: &str = concat!(
    "Scroll this side to **Your task** below the example. Use **My notes** above for scratch work. ",
    "On the other side enter just the final number, with no letters or commas. ",
    "**Run** lets you check a guess. If you see **Try again**, use **Get a hint** and check which ",
    "amount repeats. You can edit and run again. When it passes, **Submit** records the completion ",
    "and earns points. Choose **Next** to continue."
);

/// The original first check describes a desktop split view and the old Run button.
/// Keep the bundled lesson intact and present instructions that work in both layouts.
pub(super) fn lesson_body(body: &str, large: bool) -> Div {
    if let Some(intro) = body.strip_suffix(FIRST_CHECK_SPLIT) {
        return rich(
            &format!(
                "{intro}Enter just the final number, without letters or commas. **Check** gives feedback. If you need a hint, think about which amount repeats. You can edit and check again. **Submit** records your practice. Choose **Next** to keep going."
            ),
            large,
        );
    }
    rich(body, large)
}

/// Only the guided Mac reader needs to adapt directions written for the old
/// split workspace. Match complete, known guidance rather than changing words
/// like “left” or “right” that also describe the subject being taught.
#[cfg(target_os = "macos")]
pub(super) fn guided_body(body: &str, large: bool) -> Div {
    if let Some(intro) = body.strip_suffix(FIRST_CHECK_SPLIT) {
        return rich(
            &format!(
                "{intro}When you're ready, open the exercise. Use **My notes** in the lesson tools for scratch work. Enter just the final number, without letters or commas. **Check** gives feedback. If you need a hint, think about which amount repeats. You can edit and check again. **Submit** records your practice. Choose **Next** to keep going."
            ),
            large,
        );
    }
    let guidance = [
        (
            "On the right, `main.py` is the file you can edit. Press **Run** before touching it. Look below the buttons.",
            "In the exercise, `main.py` is the file you can edit. Run the starter before touching it, then open **Results** to compare the output.",
        ),
        (
            "Open **Tests · read only**. This time the check runs `print(elapsed)` after your lines.",
            "In the exercise, open **Tests** (read only). This time the check runs `print(elapsed)` after your lines.",
        ),
    ];
    for (original, guided) in guidance {
        if let Some((before, after)) = body.split_once(original) {
            return rich(&format!("{before}{guided}{after}"), large);
        }
    }
    rich(body, large)
}

pub(super) fn rich(body: &str, large: bool) -> Div {
    rich_layout(body, large).0
}

// Let the Guide position the pen on the actual shaped text, even when
// Markdown delimiters, a heading or inline code change the glyph offsets.
pub(super) fn rich_layout(body: &str, large: bool) -> (Div, Option<(TextLayout, usize)>) {
    rich_layout_impl(body, large, Reading::Lesson)
}

pub(super) fn guide_layout(body: &str, large: bool) -> (Div, Option<(TextLayout, usize)>) {
    rich_layout_impl(body, large, Reading::Guide)
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn streaming_layout(body: &str, large: bool) -> (Div, Option<(TextLayout, usize)>) {
    rich_layout_impl(body, large, Reading::Streaming)
}

#[derive(PartialEq)]
enum Reading {
    Lesson,
    Guide,
    #[cfg(not(target_family = "wasm"))]
    Streaming,
}

fn rich_layout_impl(
    body: &str,
    large: bool,
    reading: Reading,
) -> (Div, Option<(TextLayout, usize)>) {
    let guide = cfg!(target_os = "macos") && reading != Reading::Lesson;
    #[cfg(not(target_family = "wasm"))]
    let streaming = reading == Reading::Streaming;
    #[cfg(target_family = "wasm")]
    let streaming = false;
    let size = if large {
        ty::READING_LARGE
    } else {
        ty::READING
    };
    let em = size as f32 + if look().serif { 2. } else { 0. };
    let leading = look().leading as f32 / 100.;
    let mut page = col()
        .min_w_0()
        .gap(px(space::SM))
        .when(cfg!(target_os = "macos"), |v| {
            // Keep a comfortable reading measure even with the work pane closed;
            // its width scales with the selected reading type size.
            v.w_full()
                .max_w(px(em * 40.))
                .gap(px(look().space(if guide { space::SM } else { space::MD })))
        })
        .text_size(px(size as f32))
        .when(look().serif, |v| {
            v.font_family(ty::DISPLAY_FONT)
                .text_size(px(size as f32 + 2.))
        })
        .line_height(relative(leading));
    let mut line = Passage::default();
    let mut blocks = 0usize;
    let mut lists = Vec::new();
    let (mut bold, mut ital) = (0i32, 0i32);
    let mut fence = None;
    for (ev, range) in Parser::new_ext(body, Options::ENABLE_MATH).into_offset_iter() {
        match ev {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                page = line.text_block(page, &mut blocks, em, leading);
                // pulldown-cmark treats EOF as a closing fence. During a
                // response, only render a figure once its closing line exists.
                let source = &body[range.clone()];
                let opener = source.lines().next().unwrap_or("").trim_start();
                let marker = opener.chars().next().unwrap_or('`');
                let length = opener.chars().take_while(|&ch| ch == marker).count();
                let closed = source.lines().skip(1).last().is_some_and(|line| {
                    let line = line.trim();
                    length >= 3 && line.len() >= length && line.chars().all(|ch| ch == marker)
                });
                fence = match (streaming && !closed, lang.trim()) {
                    (true, _) => None,
                    (_, "tex" | "latex" | "math") => Some(Kind::Formula),
                    (_, "mermaid") => Some(Kind::Diagram),
                    _ => None,
                };
            }
            Event::InlineMath(s) => {
                line.inline_math.push((line.text.len(), s.to_string()));
            }
            Event::DisplayMath(s) => {
                page = line
                    .text_block(page, &mut blocks, em, leading)
                    .child(reading_figure(Kind::Formula, &s, large));
                blocks += 1;
            }
            Event::Start(Tag::Heading { .. } | Tag::CodeBlock(_)) => {
                page = line.text_block(page, &mut blocks, em, leading);
            }
            Event::End(TagEnd::Heading(level)) => {
                let major = matches!(
                    level,
                    pulldown_cmark::HeadingLevel::H1 | pulldown_cmark::HeadingLevel::H2
                );
                let (size, before) = if guide {
                    (size + if major { 3 } else { 1 }, space::XS)
                } else if cfg!(target_os = "macos") {
                    if major {
                        (if large { ty::SECTION } else { ty::CARD_TITLE }, space::MD)
                    } else {
                        (
                            if large { ty::CARD_TITLE } else { ty::ROW_TITLE },
                            space::SM,
                        )
                    }
                } else if major {
                    (ty::SECTION, space::SM)
                } else {
                    (ty::CARD_TITLE, space::XS)
                };
                let content: AnyElement = if line.inline_math.is_empty() {
                    line.take().into_any_element()
                } else {
                    line.take_inline(size as f32, ty::DISPLAY_LEADING)
                        .into_any_element()
                };
                page = page.child(
                    div()
                        .when(blocks > 0, |v| v.mt(px(look().space(before))))
                        .font_family(look().display())
                        .font_weight(if cfg!(target_os = "macos") {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::BOLD
                        })
                        .text_size(px(size as f32))
                        .line_height(relative(ty::DISPLAY_LEADING))
                        .child(content),
                );
                blocks += 1;
            }
            Event::End(TagEnd::CodeBlock) => {
                let mut end = None;
                page = page.child(match fence.take() {
                    Some(kind) => reading_figure(kind, &line.text, large),
                    None if cfg!(target_os = "macos") || look().modern() => {
                        example_with_end(line.text.trim_end_matches('\n'), large, &mut end)
                    }
                    None => block(line.text.trim_end_matches('\n')),
                });
                blocks += 1;
                line = Passage {
                    end,
                    ..Passage::default()
                };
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
                page = line.text_block(page, &mut blocks, em, leading);
                let depth = lists.len().saturating_sub(1);
                let marker = if let Some(Some(n)) = lists.last_mut() {
                    let marker = format!("{n}.");
                    *n += 1;
                    marker
                } else {
                    "•".to_owned()
                };
                if guide {
                    line.marker = Some((depth, marker));
                } else {
                    line.text.push_str(&"  ".repeat(depth));
                    line.text.push_str(&marker);
                    line.text.push_str("  ");
                }
            }
            Event::End(TagEnd::Item) => {
                page = line.text_block(page, &mut blocks, em, leading);
                line.marker = None;
            }
            Event::End(TagEnd::Paragraph) => {
                page = line.text_block(page, &mut blocks, em, leading);
            }
            Event::HardBreak | Event::SoftBreak => line.text.push('\n'),
            Event::Rule => {
                page = line
                    .text_block(page, &mut blocks, em, leading)
                    .child(rule());
                blocks += 1;
            }
            Event::Text(ref s)
            | Event::Code(ref s)
            | Event::InlineHtml(ref s)
            | Event::Html(ref s) => {
                // An opener at the streaming frontier can be reclassified
                // as formatting on the next token. Avoid briefly flashing
                // the raw delimiter when it is the start of an inline span.
                if streaming
                    && matches!(ev, Event::Text(_))
                    && !s.is_empty()
                    && s.chars().all(|ch| matches!(ch, '*' | '_' | '`' | '$'))
                    && !body[..range.start].ends_with('\\')
                    && body[..range.start]
                        .chars()
                        .next_back()
                        .is_none_or(|ch| ch.is_whitespace() || matches!(ch, '(' | '['))
                    && body[range.end..]
                        .chars()
                        .next()
                        .is_none_or(|ch| !ch.is_whitespace())
                {
                    continue;
                }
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
                                } else if cfg!(target_os = "macos") {
                                    colors().ink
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
    let page = line.text_block(page, &mut blocks, em, leading);
    (page, line.end)
}

fn reading_figure(kind: Kind, source: &str, large: bool) -> Div {
    figure(kind, source, large).when(cfg!(target_os = "macos"), |v| {
        let margin = look().space(space::XS);
        v.mt(px(margin)).mb(px(margin))
    })
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn example(text: &str, large: bool) -> Div {
    example_with_end(text, large, &mut None)
}

#[cfg(not(target_family = "wasm"))]
fn example_with_end(text: &str, large: bool, _end: &mut Option<(TextLayout, usize)>) -> Div {
    let size = if cfg!(target_os = "macos") {
        if large { ty::READING_LARGE } else { ty::BODY }
    } else if large {
        ty::READING
    } else {
        ty::CONTROL
    };
    let content: SharedString = text.to_owned().into();
    #[cfg(target_os = "macos")]
    let code = {
        let styled = StyledText::new(content.clone());
        *_end = Some((styled.layout().clone(), text.len()));
        div()
            .font_family(look().mono())
            .text_color(rgb(colors().code))
            .line_height(relative(look().leading as f32 / 100.))
            .child(styled)
    };
    #[cfg(not(target_os = "macos"))]
    let code = mono(content.clone());
    col()
        .w_full()
        .min_w_0()
        .bg(material::fill(Level::Well))
        .rounded(px(look().corner(radius::CONTROL)))
        .border_1()
        .border_color(rgb(colors().edge))
        .when(cfg!(target_os = "macos"), |v| {
            v.max_w(px((size as f32 + 1.) * 40.))
                .rounded(px(look().corner(radius::CONTROL)))
        })
        .child(
            row()
                .justify_between()
                .px(px(space::SM))
                .py(px(space::XXS))
                .when(look().modern() && !cfg!(target_os = "macos"), |v| {
                    v.gap(px(space::XS))
                        .child(icon("code-xml", mark::MEDIUM, colors().soft))
                })
                .when(cfg!(target_os = "macos"), |v| {
                    v.items_center().min_h(px(36.)).child(
                        txt("Example", ty::CONTROL, colors().soft)
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex_1(),
                    )
                })
                .when(!cfg!(target_os = "macos"), |v| {
                    v.child(cap("EXAMPLE").when(look().modern(), |v| v.flex_1()))
                })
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
            code.min_w_0()
                .text_size(px(size as f32))
                .p(px(space::SM))
                .when(cfg!(target_os = "macos"), |v| {
                    v.p(px(look().space(space::MD)))
                }),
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
        .child(
            mono(body.to_owned())
                .min_w_0()
                .when(cfg!(target_os = "macos"), |v| {
                    v.text_size(px(ty::BODY as f32))
                }),
        )
}

#[cfg(target_family = "wasm")]
fn example_with_end(text: &str, large: bool, _: &mut Option<(TextLayout, usize)>) -> Div {
    example(text, large)
}

#[cfg(target_family = "wasm")]
pub(super) fn example(text: &str, _: bool) -> Div {
    block(text)
}

#[cfg(test)]
mod tests {
    use super::{
        InlineMath, InlinePiece, clipped, inline_math_presentation, inline_pieces, word_ranges,
    };
    use gpui::{FontWeight, HighlightStyle};
    use pulldown_cmark::{Event, Options, Parser};

    #[test]
    fn inline_math_stays_before_between_and_after_words() {
        let body = r"$\alpha$ before $\beta$ between after $\gamma$";
        let mut text = String::new();
        let mut math = Vec::new();
        for event in Parser::new_ext(body, Options::ENABLE_MATH) {
            match event {
                Event::Text(s) => text.push_str(&s),
                Event::InlineMath(s) => math.push((text.len(), s.to_string())),
                Event::SoftBreak | Event::HardBreak => text.push('\n'),
                _ => {}
            }
        }

        assert_eq!(math.len(), 3);
        assert_eq!(math[0].0, 0);
        assert!(math[1].0 > 0 && math[1].0 < text.len());
        assert_eq!(math[2].0, text.len());
        assert_eq!(
            inline_pieces(&text, &math),
            vec![
                InlinePiece::Math(r"\alpha".into()),
                InlinePiece::Text(0..math[1].0),
                InlinePiece::Math(r"\beta".into()),
                InlinePiece::Text(math[1].0..math[2].0),
                InlinePiece::Math(r"\gamma".into()),
            ]
        );
    }

    #[test]
    fn word_tokens_keep_their_separating_space() {
        let text = "before  middle";
        let words = word_ranges(text, 0..text.len(), &[]);
        assert_eq!(words, vec![0..8, 8..text.len()]);
        assert_eq!(&text[words[0].clone()], "before  ");
        assert_eq!(&text[words[1].clone()], "middle");
    }

    #[test]
    fn inline_code_stays_one_visual_token() {
        let text = "set lo = m + 1 here";
        let words = word_ranges(text, 0..text.len(), &[(4..14, "mono".into())]);
        assert_eq!(&text[words[0].clone()], "set ");
        assert_eq!(&text[words[1].clone()], "lo = m + 1 ");
        assert_eq!(&text[words[2].clone()], "here");
    }

    #[test]
    fn split_tokens_inherit_the_original_style_range() {
        let clipped = clipped(
            &[(
                2..20,
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    ..Default::default()
                },
            )],
            &(8..23),
        );
        assert_eq!(clipped.len(), 1);
        assert_eq!(clipped[0].0, 0..12);
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn valid_inline_math_keeps_mathjax_raster() {
        assert!(matches!(
            inline_math_presentation(r"x^2", 16., 1.55),
            InlineMath::Raster(_)
        ));
    }

    #[test]
    fn invalid_inline_math_uses_compact_text_fallback() {
        assert!(matches!(
            inline_math_presentation(r"\frac{1}", 16., 1.55),
            InlineMath::Fallback(_)
        ));
    }

    #[cfg(target_family = "wasm")]
    #[test]
    fn wasm_inline_math_uses_compact_text_fallback() {
        assert!(matches!(
            inline_math_presentation(r"x^2", 16., 1.55),
            InlineMath::Fallback(_)
        ));
    }
}
