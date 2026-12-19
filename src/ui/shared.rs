//! Platform-independent GPUI elements used by the Mac and browser workspaces.
use super::*;
#[cfg_attr(feature = "visual-tests", track_caller)]
fn container() -> Div {
    let node = div().flex();
    #[cfg(feature = "visual-tests")]
    let node = smoke::resize::observe(node);
    node
}
#[cfg_attr(feature = "visual-tests", track_caller)]
pub fn row() -> Div {
    container().items_center()
}
#[cfg_attr(feature = "visual-tests", track_caller)]
pub fn col() -> Div {
    container().flex_col()
}
pub fn txt(t: impl Into<SharedString>, size: u16, color: u32) -> Div {
    div()
        .text_size(px(size as f32))
        .line_height(relative(ty::LEADING))
        .text_color(rgb(color))
        .child(t.into())
}
pub fn title(t: impl Into<SharedString>, size: u16) -> Div {
    txt(t, size, colors().ink)
        .font_family(
            if size < ty::ROW_TITLE && look().style == appearance::Style::Classic {
                ty::SANS
            } else {
                look().display()
            },
        )
        .when(look().style == appearance::Style::Terminal, |v| {
            v.text_size(px(size as f32 * 0.85))
        })
        .font_weight(if look().modern() {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::BOLD
        })
        .line_height(relative(ty::DISPLAY_LEADING))
}
pub fn cap(t: impl Into<SharedString>) -> Div {
    if look().modern() {
        return txt(t, ty::LABEL, colors().soft).font_weight(FontWeight::SEMIBOLD);
    }
    txt(t, ty::LABEL, colors().accent).font_weight(FontWeight::BOLD)
}

pub struct LessonHeading<'a> {
    pub path: &'a str,
    pub lesson: &'a str,
    pub at: usize,
    pub total: usize,
    pub chapter_number: usize,
    pub chapter: &'a str,
    pub area: f32,
}
impl LessonHeading<'_> {
    pub fn render(
        self,
        book: Option<AnyElement>,
        action: impl IntoElement,
        reward: impl IntoElement,
    ) -> Div {
        let Self {
            path,
            lesson,
            at,
            total,
            chapter_number,
            chapter,
            area,
        } = self;
        col()
            .min_w_0()
            .flex_1()
            .gap(px(look().space(space::SM)))
            .child(
                row()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .when(area >= 640., |v| v.children(book))
                    .child(cap(format!(
                        "{}   ·   Lesson {} of {}",
                        path,
                        at + 1,
                        total
                    ))),
            )
            .child(
                title(
                    lesson.to_owned(),
                    if area < 680. {
                        ty::SECTION
                    } else if area < 840. {
                        ty::PAGE
                    } else {
                        ty::HERO
                    },
                )
                .when(area >= 840. && lesson.chars().count() <= 33, |v| {
                    v.max_w(px(ty::HERO as f32 * 10.))
                })
                .line_height(relative(1.10)),
            )
            .child(txt(
                format!("Chapter {}   ·   {}", chapter_number, chapter),
                ty::BODY,
                colors().soft,
            ))
            .child(
                row()
                    .pt(px(space::XS))
                    .gap(px(space::MD))
                    .flex_wrap()
                    .child(action)
                    .child(reward),
            )
    }
}
pub fn emblem(id: &str) -> (&'static str, u32) {
    match id {
        "org.hallpass.chain" => ("blocks", colors().ledger),
        "org.hallpass.quantum" => ("atom", colors().quantum),
        "org.hallpass.ai" => ("brain", colors().ai),
        "org.hallpass.web" => ("code-xml", colors().stack),
        "org.hallpass.vibe-coding" => ("wand-sparkles", colors().vibe),
        "org.hallpass.agentic-engineering" => ("bot", colors().agentic),
        "org.hallpass.cs" => ("cpu", colors().computing),
        "org.hallpass.general" => ("globe", colors().humanities),
        _ => ("puzzle", colors().accent),
    }
}

pub fn rule() -> Div {
    div()
        .h(px(layout::RULE))
        .w_full()
        .bg(rgb(colors().edge))
        .flex_none()
}

pub fn mono(t: impl Into<SharedString>) -> Div {
    txt(t, ty::CONTROL, colors().code)
        .font_family(look().mono())
        .line_height(relative(look().leading as f32 / 100.))
}
