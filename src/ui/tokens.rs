//! Design tokens shared by screens, components and the GPUI input theme.
//! Opaque colors are RGB. Overlay and glow values are RGBA.
use super::*;

#[cfg_attr(target_family = "wasm", path = "tokens/color.rs")]
pub mod color;
use appearance::Appearance;
use color::Palette;
use std::cell::Cell;
// GPUI paints the single app window and its detached popovers on this thread.
thread_local! {
 static CURRENT:Cell<Appearance>=Cell::new(Appearance::default());
 static COLORS:Cell<Palette>=Cell::new(Palette::new(Appearance::default()));
}
pub fn colors() -> Palette {
    COLORS.get()
}
pub fn look() -> Appearance {
    CURRENT.get()
}

pub mod ty {
    pub const SANS: &str = "Geist";
    pub const TECH: &str = "Geist Mono";
    pub const DISPLAY_FONT: &str = "Alegreya";
    // Use bundled families in the browser and on iOS.
    pub const MONO_FONT: &str = if cfg!(any(target_family = "wasm", target_os = "ios")) {
        TECH
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(windows) {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    };
    pub const LABEL: u16 = 12;
    pub const META: u16 = 13;
    pub const CONTROL: u16 = 14;
    pub const BODY: u16 = 15;
    pub const ANSWER: u16 = 17;
    pub const READING: u16 = 16;
    pub const READING_LARGE: u16 = 19;
    pub const SMALL_TITLE: u16 = 18;
    pub const ROW_TITLE: u16 = 20;
    pub const CARD_TITLE: u16 = 23;
    pub const SECTION: u16 = 26;
    pub const HERO: u16 = 38;
    pub const COUNTER: u16 = 30;
    pub const PAGE: u16 = 35;
    pub const LEADING: f32 = 1.42;
    pub const DISPLAY_LEADING: f32 = 1.22;
}
pub mod space {
    pub const BASE: f32 = 4.;
    pub const TINY: f32 = BASE;
    pub const XXS: f32 = 1.5 * BASE;
    pub const XS: f32 = 2. * BASE;
    pub const SM: f32 = 3. * BASE;
    pub const MD: f32 = 4. * BASE;
    pub const LG: f32 = 5. * BASE;
    pub const XL: f32 = 6. * BASE;
    pub const XXL: f32 = 7. * BASE;
}
pub mod mark {
    pub const SMALL: u16 = 16;
    pub const MEDIUM: u16 = 18;
    pub const LARGE: u16 = 22;
    pub const MEDAL: u16 = 24;
    pub const COURSE: u16 = 26;
    pub const FLAME: u16 = 31;
    pub const PATH: u16 = 37;
    pub const BRAND: f32 = 37.;
    pub const USER: f32 = 40.;
    #[cfg(not(target_os = "macos"))]
    pub const USER_SWITCH: f32 = 43.;
    #[cfg(not(target_os = "macos"))]
    pub const SWITCH_INSET: f32 = 3.;
    pub const PROFILE: f32 = 56.;
    pub const CHEST: f32 = 53.;
    pub const DIPLOMA: f32 = 42.;
}
pub mod effect {
    pub const MEDAL_SECONDS: f32 = 3.6;
    pub const XP_SECONDS: f32 = 2.8;
    pub const AMBIENT_FIELD: u32 = 320;
    pub const FILM_TILE: u32 = 384;
    pub const AMBIENT_PREVIEW: f32 = 82.;
    pub const REVEAL_MS: u64 = 180;
    pub const STONE_INTENSITY: f64 = 1.;
    pub const GLOW: f32 = 10.;
    #[cfg(not(target_os = "macos"))]
    pub const NODE_GLOW: f32 = 16.;
}
pub mod radius {
    pub const CHIP: f32 = 6.;
    pub const CONTROL: f32 = 7.;
    pub const TAB: f32 = 18.;
    #[cfg(not(target_os = "macos"))]
    pub const FEATURE: f32 = 25.;
    pub const CARD: f32 = 9.;
}
pub mod layout {
    pub const STUDY_BAR: f32 = 44.;
    pub const SUMMARY_WIDTH: f32 = 860.;
    pub const CHAPTER_COLUMNS: usize = 3;
    pub const RULE: f32 = 1.;
    pub const INDICATOR: f32 = 2.;
    pub const NAV_MAC_INSET: f32 = 87.;
    pub const NAV_PROGRESS: f32 = 110.;
    pub const NAV_GAP: f32 = 17.;
    pub const NAV_COMPACT_GAP: f32 = 12.;
    pub const LESSON_TOOLBAR: f32 = 56.;
    pub const NOTES: f32 = 112.;
    pub const FIGURE_MAX: f32 = 300.;
    pub const MATH_EM: f32 = 24.;
    pub const STEP_VALUE: f32 = 53.;
    pub const PERCENT: f32 = 60.;
    pub const BADGE: f32 = 46.;
    pub const NAME_INPUT: f32 = 240.;
    pub const CERT_PROGRESS: f32 = 150.;
    pub const COURSE_PROGRESS: f32 = 136.;
    pub const TRACK: f32 = 54.;
    #[cfg(not(target_os = "macos"))]
    pub const TRACK_LINE: f32 = 7.;
    #[cfg(not(target_os = "macos"))]
    pub const NODE: f32 = 37.;
    #[cfg(not(target_os = "macos"))]
    pub const ACTIVE_NODE: f32 = 48.;
    pub const CALENDAR_DAY: f32 = 25.;
    pub const TODAY_DOT: f32 = 7.;
    pub const STREAK: f32 = 51.;
    pub const ACTION_INSET: f32 = 14.;
    pub const PRIMARY_INSET: f32 = 18.;
    pub const PAGE_BOTTOM: f32 = 55.;
    pub const HEADER: f32 = 65.;
    pub const ACTION: f32 = 35.;
    pub const CALL_TO_ACTION: f32 = 39.;
    pub const EDITOR: f32 = 300.;
    pub const EDITOR_MIN: f32 = 152.;
    pub const SEARCH: f32 = 43.;
    pub const SIDEBAR: f32 = 295.;
    pub const CONTENT: f32 = 1400.;
    pub const DESKTOP: f32 = 1030.;
    pub const COMPACT_HEIGHT: f32 = 670.;
    pub const SHORT_HEADER: f32 = 55.;
    pub const NAV_MENU_WIDTH: f32 = 226.;
    pub const PATH_TILE_MIN: f32 = 430.;
    pub const WIDE: f32 = 1170.;
    pub const MARGIN: f32 = 44.;
    pub const COMPACT_MARGIN: f32 = 30.;
    pub const MIN_WIDTH: f32 = 480.;
    pub const MIN_HEIGHT: f32 = 440.;
    pub const WINDOW_WIDTH: f32 = 1320.;
    pub const WINDOW_HEIGHT: f32 = 890.;
}
pub fn install(a: Appearance, cx: &mut App) {
    CURRENT.set(a);
    COLORS.set(Palette::new(a));
    Theme::change(
        if a.scheme.light() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        },
        None,
        cx,
    );
    Theme::update(cx, |theme| {
        theme.radius = px(look().corner(radius::CONTROL));
        theme.radius_lg = px(look().corner(radius::CARD));
        theme.mono_font_size = px(a.editor as f32);
        if cfg!(any(target_family = "wasm", target_os = "ios")) || a.modern() {
            theme.font_family = ty::SANS.into();
            theme.mono_font_family = ty::TECH.into();
        } else {
            let base = Theme::default();
            theme.font_family = base.font_family;
            theme.mono_font_family = base.mono_font_family;
        }
        let palette = &mut theme.colors;
        {
            let c = colors();
            palette.popover = rgb(c.lift).into();
            palette.popover_foreground = rgb(c.ink).into();
            palette.button = rgb(c.control_top).into();
            palette.button_foreground = rgb(c.ink).into();
            palette.button_active = rgb(c.selected).into();
            palette.button_hover = rgb(c.control_hover).into();
            palette.accent = rgb(c.selected).into();
            palette.accent_foreground = rgb(c.ink).into();
            #[cfg(target_os = "macos")]
            {
                palette.switch = rgb(c.strong_edge).into();
                palette.switch_thumb = rgb(c.on_primary).into();
                palette.tab_bar_segmented = rgb(c.strong_edge).into();
                palette.button_primary = rgb(c.accent).into();
                palette.button_primary_foreground = rgb(c.on_primary).into();
                palette.button_primary_active = rgb(c.accent).into();
                palette.button_primary_hover = rgb(c.accent).into();
                palette.tab_active = rgb(c.selected).into();
                palette.tab_foreground = rgb(c.ink).into();
                palette.tab_active_foreground = rgb(c.ink).into();
            }
            palette.list = rgb(c.lift).into();
            palette.list_active = rgb(c.selected).into();
            palette.list_hover = rgb(c.hover).into();
            palette.muted = rgb(c.lift).into();
            palette.scrollbar = rgba(0).into();
            palette.scrollbar_thumb = rgb(c.strong_edge).into();
            palette.scrollbar_thumb_hover = rgb(c.selected_edge).into();
        }
        palette.background = rgb(colors().bg).into();
        palette.foreground = rgb(colors().ink).into();
        palette.input = rgb(colors().deep).into();
        palette.border = rgb(colors().edge).into();
        palette.caret = rgb(colors().accent).into();
        palette.ring = rgb(colors().accent).into();
        palette.primary = rgb(colors().accent).into();
        palette.primary_foreground = rgb(colors().on_primary).into();
        palette.selection = rgba(colors().selection_overlay).into();
        palette.muted_foreground = rgb(colors().soft).into();
        let editor = &mut Arc::make_mut(&mut theme.highlight_theme).style;
        editor.editor_background = Some(rgb(colors().code_surface).into());
        editor.editor_gutter_background =
            Some(rgb(color::mix(colors().code_surface, colors().ink, 3)).into());
        editor.editor_foreground = Some(rgb(colors().ink).into());
        editor.editor_line_number = Some(rgb(colors().soft).into());
        editor.editor_active_line = Some(rgb(colors().lift).into());
        editor.editor_active_line_number = Some(rgb(colors().accent).into());
        // GPUI Component exposes token styles through its theme JSON contract.
        let syntax = &mut editor.syntax;
        let style = |value: u32| {
            serde_json::from_value(serde_json::json!({"color":format!("#{value:06x}")}))
                .expect("valid GPUI syntax color")
        };
        syntax.keyword = style(colors().syntax_keyword);
        syntax.function = style(colors().syntax_function);
        syntax.string = style(colors().syntax_string);
        syntax.number = style(colors().syntax_literal);
        syntax.boolean = style(colors().syntax_literal);
        syntax.constant = style(colors().syntax_literal);
        syntax.comment = style(colors().syntax_comment);
        syntax.comment_doc = style(colors().syntax_comment);
        syntax.variable = style(colors().code);
        syntax.operator = style(colors().ink);
        syntax.type_ = style(colors().syntax_function);
    });
}
#[cfg(test)]
mod tests {
    use super::{Appearance, Palette, appearance, color};

    #[test]
    fn built_in_themes_keep_their_own_surfaces_and_accents() {
        use appearance::Scheme;

        let start = Appearance::default();
        assert_eq!(start.scheme, Scheme::Default);
        assert_eq!(start.display(), "Geist");
        assert_eq!(start.accent, None);
        let default = Palette::new(start);
        assert_eq!((default.nav, default.lift), (0x101010, 0x191919));

        for (scheme, label, canvas, panel, accent) in [
            (Scheme::Default, "Default", 0x080808, 0x121212, 0xe5e5e5),
            (Scheme::Hall, "Blue", 0x111620, 0x1c2230, 0xf2ca79),
            (Scheme::Paper, "Parchment", 0xf4ede0, 0xfffcf4, 0xa03f1f),
            (Scheme::Glacier, "Glacier", 0xeaf0f8, 0xffffff, 0x2857ce),
            (Scheme::Grove, "Evergreen", 0x0e201f, 0x172e2b, 0x7fe1b9),
            (Scheme::Iris, "Iris", 0x1d1729, 0x2c233b, 0xd8afff),
            (
                Scheme::Midnight,
                "High contrast",
                0x000000,
                0x0c0e13,
                0xffeb60,
            ),
        ] {
            let selected = Appearance { scheme, ..start };
            let c = Palette::new(selected);
            assert_eq!(scheme.label(), label);
            assert_eq!(selected.with_accent(accent).accent, None, "{label}");
            assert_eq!(
                (c.bg, c.panel, scheme.seed()),
                (canvas, panel, accent),
                "{label}"
            );
            assert_eq!(c.primary_bottom, c.accent, "{label}");
        }
    }

    #[test]
    fn saved_accent_overrides_only_the_chosen_theme_accent() {
        let saved = serde_json::json!({
            "scheme": "default",
            "accent": 0x7fe1b9,
            "rewards": false,
            "xp_bar": false,
            "dots": false
        });
        let custom: Appearance = serde_json::from_value(saved).unwrap();
        assert!(!custom.rewards && !custom.xp_bar && !custom.dots);
        let c = Palette::new(custom);
        assert_eq!((c.bg, c.panel, c.accent), (0x080808, 0x121212, 0x7fe1b9));
        let reset = Palette::new(custom.with_accent(custom.scheme.seed()));
        assert_eq!(reset.accent, 0xe5e5e5);
    }

    #[test]
    fn text_pairs_are_legible() {
        for scheme in appearance::Scheme::ALL {
            for accent in [None, Some(0), Some(color::RGB_MAX), Some(0x807744)]
                .into_iter()
                .chain(color::ACCENTS.map(Some))
            {
                let c = Palette::new(Appearance {
                    scheme,
                    accent,
                    ..Appearance::default()
                });
                for (fg, bg) in [
                    (c.ink, c.bg),
                    (c.soft, c.lift),
                    (c.soft, c.panel),
                    (
                        c.soft,
                        color::mix(c.panel, c.ink, if scheme.light() { 4 } else { 11 }),
                    ),
                    (c.ink, color::mix(c.panel, c.accent, 16)),
                    (
                        c.soft,
                        color::mix(c.panel, c.accent, if scheme.light() { 10 } else { 16 }),
                    ),
                    (c.green, c.panel),
                    (c.red, c.panel),
                    (c.accent, c.panel),
                    (c.accent, c.selected),
                    (c.code, c.code_surface),
                    (c.vibe, c.panel),
                    (c.agentic, c.panel),
                    (c.syntax_comment, c.lift),
                    (c.syntax_literal, c.lift),
                    (c.syntax_string, c.lift),
                    (c.syntax_function, c.lift),
                    (c.syntax_keyword, c.lift),
                    (c.lilac, c.deep),
                    (c.on_primary, c.primary_bottom),
                    (c.on_primary, c.primary_top),
                    (c.ink, c.control_hover),
                ] {
                    let ratio = color::contrast(fg, bg);
                    assert!(
                        ratio >= 4.5,
                        "{scheme:?} {accent:?} {fg:06x} on {bg:06x}: {ratio:.2}"
                    );
                }
            }
        }
    }
    #[test]
    fn views_reference_tokens() {
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui")).unwrap() {
            let path = file.unwrap().path();
            if path.ends_with("tokens.rs") || !path.extension().is_some_and(|v| v == "rs") {
                continue;
            }
            let view = std::fs::read_to_string(&path).unwrap();
            for literal in [
                "text_size(px(1",
                "rgb(0x",
                "rgba(0x",
                "0x",
                "rounded(px(6.",
                "rounded(px(7.",
                "rounded(px(9.",
            ] {
                assert!(
                    !view.contains(literal),
                    "{} uses {literal}. Add or reuse a design token.",
                    path.display()
                );
            }
        }
    }
}
pub mod settings {
    pub const GUIDE_DYES: [(&str, u32); 9] = [
        ("Coral", 0xef5768),
        ("Tangerine", 0xf98a31),
        ("Honey", 0xf8c43b),
        ("Jade", 0x22ae8a),
        ("Sky", 0x35bcea),
        ("Cobalt", 0x426be4),
        ("Orchid", 0x9c67e7),
        ("Rose", 0xee78bd),
        ("Midnight", 0x303855),
    ];
    pub const WIDTH: f32 = 856.;
    pub const HEIGHT: f32 = 586.;
    pub const SIDEBAR: f32 = 188.;
    pub const SAMPLE: f32 = 76.;
    pub const ACCENT: f32 = 29.;
    pub const HEX: f32 = 111.;
    pub const LINE: f32 = 4.;
}
