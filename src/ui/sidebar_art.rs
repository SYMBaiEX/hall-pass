//! Original navigation engravings. Each drawing has a silhouette, inner cuts
//! and a separate inlay. Keep the same destination order in every edition.
use super::*;
use appearance::Scheme;
use std::cell::RefCell;

type Drawing = (&'static str, &'static str, &'static str);
type Set = [Drawing; 8];

// Observatory instruments in brushed silver.
const SILVER: Set = [
    (
        "M4 23A13 13 0 1 1 28 23L25 26H7Z",
        "M7 18A9 9 0 0 1 25 18M16 7V10M7 11L9 13M25 11L23 13",
        "M13 22L15 18L22 13L18 21Z",
    ),
    (
        "M6 6H26Q29 6 29 9V26H3V9Q3 6 6 6Z",
        "M3 12H29M9 3V8M23 3V8M8 17H11M15 17H18M8 21H11",
        "M18 22L21 25L27 17",
    ),
    (
        "M3 10L11 5L21 9L29 5V23L21 27L11 23L3 27Z",
        "M11 5V11M11 20V23M21 9V13M21 22V27",
        "M6 20Q11 11 16 16T26 11M24 11H27V14",
    ),
    (
        "M3 7Q10 5 16 10Q22 5 29 7V26Q22 24 16 28Q10 24 3 26Z",
        "M16 10V27M7 13L12 15M7 18L12 20M20 20L25 18",
        "M21 7V15L24 12L26 13V7Z",
    ),
    (
        "M15 4C31 4 34 24 17 25H13L5 29L6 22C0 14 5 4 15 4Z",
        "M8 15H10M21 15H24",
        "M16 8L18 13L22 15L18 16L16 21L14 16L10 15L14 13Z",
    ),
    (
        "M3 10L16 3L29 10V23L16 30L3 23Z",
        "M3 10L16 17V30M16 17L29 10",
        "M9 7L22 14V19L25 17V12L12 5Z",
    ),
    (
        "M9 19L5 29L12 27L16 30L20 27L27 29L23 19M16 3A10 10 0 1 1 15.9 3Z",
        "M16 23V29",
        "M16 7L18 11L22 13L18 15L16 19L14 15L10 13L14 11Z",
    ),
    (
        "M3 6H29V25H3Z",
        "M8 12H23M8 17H16M8 21H12",
        "M19 23L18 30L22 28L26 30L25 23M22 16A4 4 0 1 0 22.1 16Z",
    ),
];
// Blue's academy, atlas and regalia.
const ACADEMY: Set = [
    (
        "M4 28V10H8V14H12V8L16 3L20 8V14H24V10H28V28Z",
        "M9 18V22M23 18V22M12 28V24A4 4 0 0 1 20 24V28",
        "M16 4V12M16 4H24L21 7H16",
    ),
    (
        "M4 9L24 4Q29 4 29 9L26 22L8 28L2 25Z",
        "M8 28Q12 21 5 21M10 12L23 9M10 16L19 14",
        "M16 23L20 26L28 16",
    ),
    (
        "M16 4A12 12 0 1 0 16.1 4Z",
        "M16 2V7M16 25V30M2 16H7M25 16H30M8 24L15 14L18 17Z",
        "M15 14L24 8L18 17Z",
    ),
    (
        "M5 7L25 3V24L8 29Q4 29 4 25Z",
        "M5 25L25 20M10 7V23M10 26L24 23",
        "M14 5V16L17 13L20 15V4Z",
    ),
    (
        "M4 5H28V23H18L11 29V23H4Z",
        "M8 9H11M21 9H24M8 19H11M21 19H24",
        "M16 8L18 12L22 14L18 16L16 20L14 16L10 14L14 12Z",
    ),
    (
        "M3 14Q3 6 11 6H21Q29 6 29 14V26H3Z",
        "M3 15H29M9 6V26M23 6V26",
        "M13 14H19V19L16 22L13 19Z",
    ),
    (
        "M8 5H24V12Q24 19 16 22Q8 19 8 12ZM13 21H19L20 26H24V29H8V26H12Z",
        "M8 8H3Q3 16 10 16M24 8H29Q29 16 22 16",
        "M16 8L20 12L16 16L12 12Z",
    ),
    (
        "M6 4H27Q30 4 30 10H25V24Q25 28 21 28H6Z",
        "M6 4Q11 4 11 9H25M11 14H20M11 18H16M3 23H19Q19 28 22 28H6Q3 28 3 23Z",
        "M22 15L26 19L25 29L22 26L19 29L18 19Z",
    ),
];
// Parchment's hand-bound notebooks and ink marks.
const INK: Set = [
    (
        "M4 15H28V27H4ZM3 12L16 4L29 12Z",
        "M8 16V26M13 16V26M19 16V26M24 16V26M2 28H30",
        "M14 10H18",
    ),
    (
        "M7 4H27V28H7Z",
        "M4 9H10M4 16H10M4 23H10M14 12H22M14 17H19",
        "M15 22L18 25L24 19",
    ),
    (
        "M4 6H24L29 10L24 14H4ZM27 17H8L3 21L8 25H27Z",
        "M16 3V6M16 14V17M16 25V30",
        "M9 10H18M14 21H22",
    ),
    (
        "M3 9L9 7V26L3 28ZM11 4H18V27H11ZM19 9L25 7L30 25L24 27Z",
        "M4 13L8 12M12 22H17M22 14L25 13",
        "M12 8H17M12 12H17",
    ),
    (
        "M3 7L29 4V23L12 25L5 30L6 25H3Z",
        "M8 12L12 11M8 17L11 16",
        "M12 21L21 10L25 9L24 14L17 20Z",
    ),
    (
        "M5 14H27L24 27H8ZM3 10H29V14H3Z",
        "M9 10L14 4M23 10L18 4M12 18L13 23M20 18L19 23",
        "M16 17V24",
    ),
    (
        "M16 2L21 6L27 7L26 13L28 18L22 21L20 26L16 24L11 27L8 21L3 18L6 13L5 7L11 6Z",
        "M16 8A6 6 0 1 1 15.9 8Z",
        "M13 14L15 16L19 12",
    ),
    (
        "M3 10L16 3L29 10V26H3Z",
        "M3 10L16 19L29 10M3 26L12 17M29 26L20 17",
        "M16 13A4 4 0 1 1 15.9 13Z",
    ),
];
// Evergreen's field guides, seed pods and trail signs.
const BOTANICAL: Set = [
    (
        "M5 15L16 5L27 15V28H5Z",
        "M2 17L16 4L30 17M13 28V19H19V28",
        "M18 9Q21 2 28 3Q27 11 18 9Z",
    ),
    (
        "M4 7H27V27H4Z",
        "M4 13H27M10 4V9M21 4V9M9 18H12M9 22H12",
        "M16 26Q15 16 29 16Q28 26 16 26ZM16 26L23 21",
    ),
    (
        "M2 24L10 10L17 24ZM13 23L22 5L30 23Z",
        "M19 12L22 14L25 12M3 28H11",
        "M12 29Q22 23 15 20T18 12",
    ),
    (
        "M3 8Q11 7 16 12Q21 7 29 8V26Q23 24 16 28Q9 24 3 26Z",
        "M16 12V27M7 15L12 17M7 20L12 22",
        "M19 20Q19 12 26 12Q26 20 19 20Z",
    ),
    (
        "M5 22Q-1 5 16 5H29Q29 24 16 25H11L4 29Z",
        "M7 25L21 12",
        "M12 21Q9 10 23 11Q22 20 12 21Z",
    ),
    (
        "M4 14H28L25 28H7Z",
        "M9 14Q9 3 16 3Q23 3 23 14M11 18V23M21 18V23",
        "M16 24Q14 13 26 9Q26 19 16 24Z",
    ),
    (
        "M16 27Q3 23 4 10Q11 10 10 19M16 27Q29 23 28 10Q21 10 22 19Z",
        "M11 29L21 24M21 29L11 24",
        "M16 3L19 9L24 10L20 14L21 20L16 17L11 20L12 14L8 10L13 9Z",
    ),
    (
        "M6 3H26V28H6Z",
        "M11 9H21M11 14H18M11 21H14",
        "M17 25Q17 15 29 15Q28 25 17 25ZM17 25L23 20",
    ),
];
// Glacier's faceted, isometric solids.
const ICE: Set = [
    (
        "M3 10L16 3L29 10L16 17ZM3 14L13 20V29L3 23ZM29 14L19 20V29L29 23Z",
        "M8 8L21 14",
        "M3 10L10 6L16 10L10 14Z",
    ),
    (
        "M4 8L9 4H27V23L22 28H4Z",
        "M4 12H27M11 4V8M20 4V8M9 17H14M9 22H13",
        "M17 21L20 24L25 17",
    ),
    (
        "M2 25L12 8L16 14L22 4L30 25Z",
        "M12 8L10 25M22 4L26 25M13 18L16 14",
        "M16 15L22 19L19 25H14L18 20Z",
    ),
    (
        "M3 9L16 3L29 9V23L16 29L3 23Z",
        "M3 9L16 15L29 9M16 15V29M3 16L16 22L29 16",
        "M10 7L22 12V19L25 17V11L13 5Z",
    ),
    (
        "M3 10L10 4H23L29 10V20L22 25H13L5 29L6 22L3 19Z",
        "M7 14H10M22 14H25",
        "M16 8L21 15L16 21L11 15Z",
    ),
    (
        "M4 13L16 7L28 13V24L16 30L4 24Z",
        "M4 13L16 19L28 13M16 19V30",
        "M2 10L12 4L16 7L5 13ZM30 10L20 4L16 7L27 13Z",
    ),
    (
        "M5 4H27L20 14L27 22L16 30L5 22L12 14Z",
        "M12 14H20M12 4L16 12L20 4",
        "M10 22L16 17L22 22L16 26Z",
    ),
    (
        "M6 4H19L26 11V28H6Z",
        "M19 4V11H26M10 10H14M10 15H20M10 20H14",
        "M17 23L23 17L29 23L23 29Z",
    ),
];
// Iris uses crescent moons and four-point stars.
const NIGHT: Set = [
    (
        "M16 5A11 11 0 1 1 15.9 5Z",
        "M6 14C-8 26 13 25 26 14Q34 5 24 9",
        "M14 8L16 13L21 15L16 17L14 22L12 17L7 15L12 13Z",
    ),
    (
        "M4 7H28V27H4Z",
        "M4 12H28M10 3V8M22 3V8M9 17H12M9 22H12",
        "M22 14Q12 18 20 25Q26 26 27 20Q20 22 22 14Z",
    ),
    (
        "M7 20A4 4 0 1 1 6.9 20ZM23 4A4 4 0 1 1 22.9 4Z",
        "M10 25C28 31 31 14 16 16S2 4 16 6",
        "M16 11L18 15L22 16L18 18L16 22L14 18L10 16L14 15Z",
    ),
    (
        "M3 9Q10 7 16 11Q23 7 29 9V27Q22 25 16 29Q10 25 3 27Z",
        "M16 11V28M7 16L12 18M7 20L12 22",
        "M22 3L24 9L30 11L24 13L22 19L20 13L14 11L20 9Z",
    ),
    (
        "M4 14A12 11 0 1 1 16 25H13L5 29L7 22Z",
        "M8 13H11M22 13H25",
        "M16 7L18 12L23 14L18 16L16 22L14 16L9 14L14 12Z",
    ),
    (
        "M4 12H28V27H4ZM2 9H30V15H2Z",
        "M16 9Q6 0 6 6Q6 9 16 9Q26 0 26 6Q26 9 16 9V27",
        "M16 11L18 16L23 18L18 20L16 25L14 20L9 18L14 16Z",
    ),
    (
        "M10 17L6 29L16 25L26 29L22 17M16 3A10 10 0 1 1 15.9 3Z",
        "M16 24V28",
        "M16 6L18 11L23 13L18 15L16 20L14 15L9 13L14 11Z",
    ),
    (
        "M3 6H29V26H3Z",
        "M8 12H21M8 17H16M8 21H12",
        "M22 13L24 19L30 21L24 23L22 30L20 23L14 21L20 19Z",
    ),
];
// Strong outlines, larger counters and no gradient in High contrast.
const BOLD: Set = [
    (
        "M3 3H14V14H3ZM3 19H14V29H3ZM19 19H29V29H19Z",
        "",
        "M19 3H29V14H19Z",
    ),
    (
        "M4 7H28V28H4Z",
        "M4 13H28M10 4V9M22 4V9",
        "M10 20L14 24L22 17",
    ),
    ("M4 28V10H19V22H28", "M22 16L28 22L22 28", "M4 6H11V13H4Z"),
    (
        "M3 6H12L16 10L20 6H29V26H20L16 29L12 26H3Z",
        "M16 10V29",
        "M8 13H11M8 18H11M21 13H24",
    ),
    (
        "M4 5H28V23H15L6 28V23H4Z",
        "M9 14H10M22 14H23",
        "M16 9L18 14L16 19L14 14Z",
    ),
    ("M4 10H28V28H4Z", "M10 11V7A6 6 0 0 1 22 7V11", "M11 18H21"),
    (
        "M9 18L6 29L16 25L26 29L23 18M16 3A10 10 0 1 1 15.9 3Z",
        "",
        "M16 9A4 4 0 1 1 15.9 9Z",
    ),
    ("M3 5H29V26H3Z", "M9 11H22M9 17H13", "M18 21L21 24L27 17"),
];

fn glyph(scheme: Scheme, index: usize, active: bool, c: Palette) -> String {
    let (shape, cut, inlay) = match scheme {
        Scheme::Default => SILVER,
        Scheme::Hall => ACADEMY,
        Scheme::Paper => INK,
        Scheme::Grove => BOTANICAL,
        Scheme::Glacier => ICE,
        Scheme::Iris => NIGHT,
        Scheme::Midnight => BOLD,
    }[index];
    let bold = scheme == Scheme::Midnight;
    let line = if active || bold { c.ink } else { c.soft };
    let enamel = if scheme == Scheme::Default && !active {
        c.ink
    } else {
        c.accent
    };
    let fill = if bold { "none" } else { "url(#enamel)" };
    let weight = if bold { 3. } else { 1.9 };
    let join = if matches!(scheme, Scheme::Midnight | Scheme::Glacier) {
        "bevel"
    } else {
        "round"
    };
    let light = mix(c.nav, enamel, if active { 54 } else { 31 });
    let base = mix(c.nav, enamel, if active { 10 } else { 3 });
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
      <defs><linearGradient id="enamel" x2=".32" y2="1"><stop stop-color="#{light:06x}"/><stop offset=".65" stop-color="#{base:06x}"/><stop offset="1" stop-color="#{light:06x}"/></linearGradient></defs>
      <g stroke-linecap="round" stroke-linejoin="{join}" stroke-width="{weight}" stroke="#{line:06x}">
        <path d="{shape}" fill="{fill}"/><path d="{cut}" fill="none"/>
        <path d="{inlay}" fill="#{enamel:06x}" stroke="#{enamel:06x}"/>
      </g></svg>"##
    )
}

// Retain just one appearance across live accent changes.
#[derive(Default)]
struct Atlas {
    palette: Option<(Scheme, u32, bool)>,
    icons: [[Option<Arc<RenderImage>>; 2]; 8],
    scene: Option<Arc<RenderImage>>,
}
thread_local! { static ART: RefCell<Atlas> = RefCell::new(Atlas::default()); }
pub fn icon(index: usize, active: bool, side: f32) -> Div {
    let scheme = look().scheme;
    let c = colors();
    let stamp = ART.with_borrow_mut(|cache| {
        let key = Some((scheme, c.accent, look().texture));
        if cache.palette != key {
            *cache = Atlas {
                palette: key,
                ..Default::default()
            };
        }
        cache.icons[index][active as usize]
            .get_or_insert_with(|| artwork::raster(&glyph(scheme, index, active, c), 32, 32, false))
            .clone()
    });
    div()
        .size(px(side))
        .flex_none()
        .child(img(stamp).size_full())
}
// A small landscape anchors the current path above the player.
pub fn scene() -> Div {
    let scene = ART.with_borrow_mut(|cache| cache.scene.get_or_insert_with(|| {
        let c = colors();
        let (moon, hill, distant, near) = (c.accent, mix(c.nav,c.ink,24), mix(c.nav,c.accent,15),mix(c.nav,c.accent,5));
        let skyline = match look().scheme {
            Scheme::Hall => "M116 51V26L121 16L126 26V33H130V16L136 4L142 16V34H146V24L151 14L156 24V51Z",
            Scheme::Paper => "M102 47V25H115L131 13L148 25H161V47ZM106 28H157M128 22H134M123 32V41M131 32V41M139 32V41",
            Scheme::Grove => "M94 51L106 29L102 31L110 16L118 31L114 29L126 51ZM116 49L128 24L123 28L134 6L145 28L140 24L152 49ZM144 49L155 20L166 49Z",
            Scheme::Glacier => "M73 51L113 15L121 26L142 6L179 52ZM142 6L131 35L156 50M113 15L115 35L100 41",
            Scheme::Iris => "M128 36L132 25L143 21L132 17L128 6L124 17L113 21L124 25ZM155 16L157 12L162 10L157 8L155 3L153 8L148 10L153 12Z",
            Scheme::Midnight => "M85 53L115 23L122 31L143 8L181 48ZM143 8L151 29L141 24L134 30",
            Scheme::Default => "M83 52L110 29L119 34L142 14L176 48ZM142 14L135 29L145 27L154 39M110 29L102 43",
        };
        let svg=format!(r##"<svg width="185" height="74" xmlns="http://www.w3.org/2000/svg">
          <defs>
            <radialGradient id="sky"><stop stop-color="#{moon:06x}" stop-opacity=".35"/><stop offset="1" stop-color="#{moon:06x}" stop-opacity="0"/></radialGradient>
            <linearGradient id="sun" x2=".3" y2="1"><stop stop-color="#{moon:06x}"/><stop offset="1" stop-color="#{hill:06x}"/></linearGradient>
            <linearGradient id="slope" x2=".8" y2="1"><stop stop-color="#{hill:06x}"/><stop offset="1" stop-color="#{near:06x}"/></linearGradient>
          </defs>
          <ellipse cx="65" cy="30" rx="87" ry="62" fill="url(#sky)"/>
          <circle cx="63" cy="35" r="22" fill="url(#sun)"/>
          <g stroke="#{moon:06x}" fill="none" stroke-width=".75" opacity=".65">
            <circle cx="63" cy="35" r="29" stroke-dasharray="1 3"/>
            <ellipse cx="63" cy="35" rx="54" ry="8" transform="rotate(-21 63 35)"/>
            <path d="M17 12H25M21 8V16M89 5V11M86 8H92"/>
          </g>
          <path d="M0 30L24 37L42 25L68 39L97 30L185 54V62H0Z" fill="#{distant:06x}"/>
          <path d="{skyline}" fill="url(#slope)" stroke="#{moon:06x}" stroke-width=".8"/>
          <path d="M0 40L21 30L49 41L60 39L84 50L137 37L162 40L185 27V65H0Z" fill="url(#slope)" stroke="#{hill:06x}"/>
          <path d="M0 41L31 51L41 48L76 57L113 45L138 49L169 39L185 43V74H0Z" fill="#{near:06x}"/>
          <path d="M0 49L57 63L94 56L139 62L185 50V74H0Z" fill="#{nav:06x}"/>
          <path d="M102 74Q60 67 97 61T91 53Q72 48 86 46" stroke="#{moon:06x}" stroke-opacity=".7" stroke-width="1.2" fill="none"/>
        </svg>"##,nav=c.deep);
        artwork::raster(&svg,185,74,look().texture)
    }).clone());
    div()
        .flex_none()
        .w_full()
        .h(px(74.))
        .child(img(scene).size_full())
}

#[cfg(test)]
mod tests {
    use super::{Palette, Scheme, appearance, glyph};
    #[test]
    fn all_navigation_illustrations_are_distinct_and_renderable() {
        let mut drawings = std::collections::HashSet::new();
        for scheme in Scheme::ALL {
            let c = Palette::new(appearance::Appearance {
                scheme,
                ..Default::default()
            });
            for i in 0..8 {
                for active in [false, true] {
                    let svg = glyph(scheme, i, active, c);
                    let art = resvg::usvg::Tree::from_str(&svg, &Default::default()).unwrap();
                    assert!(art.root().bounding_box().width() > 15.);
                    if active {
                        assert!(drawings.insert(svg));
                    }
                }
            }
        }
    }
}
