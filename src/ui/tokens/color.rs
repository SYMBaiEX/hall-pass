//! Resolved colors for one appearance. Surfaces are solid RGB, overlays are RGBA.
use super::super::appearance::{Appearance, Scheme};
pub const ACCENTS: [u32; 8] = [
    0xf2bc52, 0xf18460, 0xef79a0, 0xb490fa, 0x679efe, 0x57c3ea, 0x40bf99, 0x9fbe52,
];
pub const GLOW_TINTS: [(&str, u32); 5] = [
    ("Silver", 0xdcdcdc),
    ("Bronze", 0xeab791),
    ("Rose", 0xe8a1b4),
    ("Lilac", 0xbca3ec),
    ("Ice", 0x92bce9),
];
pub const DARK_SCRIM: u32 = 0x000000ae;
pub const SCRIM: u32 = 0x080d1c9c;
pub const RGB_MAX: u32 = 0xffffff;
const BLACK: u32 = 0x0a1019;
const WHITE: u32 = 0xffffff;
pub const fn mix(from: u32, to: u32, weight: u32) -> u32 {
    const fn channel(x: u32, y: u32, w: u32) -> u32 {
        ((x & 255) * (100 - w) + (y & 255) * w + 50) / 100
    }
    channel(from, to, weight)
        | (channel(from >> 8, to >> 8, weight) << 8)
        | (channel(from >> 16, to >> 16, weight) << 16)
}
fn luminance(c: u32) -> f64 {
    let channel = |shift: u8| {
        let v = ((c >> shift) & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}
pub fn contrast(a: u32, b: u32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
fn readable(fg: u32, bg: u32, target: u32) -> u32 {
    (0..=20)
        .map(|step| mix(fg, target, step * 5))
        .find(|&c| contrast(c, bg) >= 4.75)
        .unwrap_or(target)
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub glow_tint: u32,
    pub nav: u32,
    pub deep: u32,
    pub panel: u32,
    pub lift: u32,
    pub panel_end: u32,
    pub hover: u32,
    pub edge: u32,
    pub strong_edge: u32,
    pub workspace_overlay: u32,
    pub code_surface: u32,
    pub figure_paper: u32,
    pub math_ink: u32,
    pub ink: u32,
    pub soft: u32,
    pub accent: u32,
    pub lilac: u32,
    pub green: u32,
    pub red: u32,
    pub syntax_keyword: u32,
    pub syntax_string: u32,
    pub syntax_function: u32,
    pub syntax_literal: u32,
    pub syntax_comment: u32,
    pub code: u32,
    pub brand: u32,
    pub selected: u32,
    pub selected_edge: u32,
    pub active_card: u32,
    pub notice: u32,
    pub selection_overlay: u32,
    pub on_primary: u32,
    pub primary_top: u32,
    pub primary_bottom: u32,
    pub primary_hover: u32,
    pub primary_edge: u32,
    pub control_top: u32,
    pub control_bottom: u32,
    pub control_hover: u32,
    pub control_edge: u32,
    pub reward_top: u32,
    pub reward_bottom: u32,
    pub orb_top: u32,
    pub orb_bottom: u32,
    pub progress_top: u32,
    pub progress_bottom: u32,
    pub glow_amber: u32,
    pub glow_blue: u32,
    pub ledger: u32,
    pub quantum: u32,
    pub ai: u32,
    pub stack: u32,
    pub vibe: u32,
    pub agentic: u32,
    pub computing: u32,
    pub humanities: u32,
    pub flame: u32,
    pub ember_top: u32,
    pub ember_bottom: u32,
    pub ember_edge: u32,
    pub studied: u32,
    pub trophy: u32,
    pub locked: u32,
    pub confetti: [u32; 7],
    pub medals: [u32; 5],
}
impl Scheme {
    pub fn light(self) -> bool {
        matches!(self, Self::Paper | Self::Glacier)
    }
    pub fn seed(self) -> u32 {
        self.seeds().3
    }
    fn seeds(self) -> (u32, u32, u32, u32, u32) {
        // Desk, sheet, type, accent and secondary ink.
        match self {
            Self::Default => (0x080808, 0x121212, 0xf2f2f2, 0xe5e5e5, 0x63d7ff),
            Self::Hall => (0x111620, 0x1c2230, 0xebedf4, 0xf2ca79, 0xa7bdfa),
            Self::Paper => (0xf4ede0, 0xfffcf4, 0x362820, 0xa03f1f, 0x31675a),
            Self::Grove => (0x0e201f, 0x172e2b, 0xe6f5e8, 0x7fe1b9, 0xdac27a),
            Self::Glacier => (0xeaf0f8, 0xffffff, 0x162844, 0x2857ce, 0x6343ad),
            Self::Iris => (0x1d1729, 0x2c233b, 0xf5ebfe, 0xd8afff, 0xf2a9c6),
            Self::Midnight => (0x000000, 0x0c0e13, 0xffffff, 0xffeb60, 0x91e1ff),
        }
    }
}
impl Palette {
    pub fn new(a: Appearance) -> Self {
        let (bg, panel, ink, seed, second) = a.scheme.seeds();
        let high = a.scheme == Scheme::Midnight;
        let light = a.scheme.light();
        let (surface, letter) = if light {
            (WHITE, BLACK)
        } else {
            (BLACK, WHITE)
        };
        let lift = mix(panel, ink, 4);
        let hover = mix(panel, ink, 9);
        let tone = |value| readable(value, hover, letter);
        let subject = |enamel, standard| {
            tone(if cfg!(target_os = "macos") {
                enamel
            } else {
                standard
            })
        };
        let accent = tone(a.accent.unwrap_or(seed));
        let soft = mix(ink, panel, if high { 11 } else { 26 });
        let second = tone(second);
        let selected = mix(panel, accent, if light { 9 } else { 11 });
        let edge = mix(panel, ink, if high { 48 } else { 18 });
        let primary = if a.flat() {
            accent
        } else {
            mix(accent, letter, 12)
        };
        let edge_accent = mix(panel, accent, 60);
        let reward = mix(accent, letter, 20);
        let control = mix(panel, ink, if light { 3 } else { 7 });
        let green = tone(0x66d59e);
        let red = tone(0xff9189);
        let flame = tone(0xffaa62);
        let code_surface = if light {
            mix(bg, panel, 45)
        } else {
            mix(bg, BLACK, 35)
        };
        let mut c = Self {
            glow_tint: bg,
            bg,
            nav: mix(bg, surface, if light { 58 } else { 32 }),
            deep: mix(bg, surface, 12),
            panel,
            lift,
            panel_end: panel,
            hover,
            edge,
            strong_edge: mix(panel, ink, if high { 75 } else { 39 }),
            workspace_overlay: (panel << 8) | 175,
            code_surface,
            figure_paper: 0xf5f6fa,
            math_ink: accent,
            ink,
            soft,
            accent,
            lilac: second,
            green,
            red,
            syntax_keyword: tone(0xc9a5fa),
            syntax_string: tone(0x94d9ad),
            syntax_function: tone(0x8ac4ff),
            syntax_literal: tone(0xf9be77),
            syntax_comment: soft,
            code: mix(ink, second, 40),
            brand: mix(accent, letter, 20),
            selected,
            selected_edge: edge_accent,
            active_card: mix(panel, accent, 6),
            notice: selected,
            selection_overlay: (second << 8) | 60,
            on_primary: surface,
            primary_top: primary,
            primary_bottom: accent,
            primary_hover: mix(accent, letter, 24),
            primary_edge: mix(accent, letter, 15),
            control_top: control,
            control_bottom: if a.flat() {
                control
            } else {
                mix(control, panel, 40)
            },
            control_hover: hover,
            control_edge: mix(edge, ink, 12),
            reward_top: reward,
            reward_bottom: accent,
            orb_top: mix(panel, second, 47),
            orb_bottom: mix(panel, second, 18),
            progress_top: second,
            progress_bottom: mix(second, panel, 23),
            glow_amber: (accent << 8) | 70,
            glow_blue: (second << 8) | 75,
            ledger: subject(0xffe897, 0x89cfbc),
            quantum: subject(0xd8c5ff, 0x8cbdea),
            ai: subject(0xf6b1d0, 0xc2a5ed),
            stack: subject(0xa9efce, 0xe8ae7c),
            vibe: subject(0xffb0ef, 0xf2acc6),
            agentic: subject(0xcbf785, 0x87d4e0),
            computing: subject(0xffae82, 0xd4cf87),
            humanities: subject(0xffcd8c, 0xb0bdff),
            flame,
            ember_top: mix(panel, flame, 12),
            ember_bottom: mix(panel, flame, 5),
            ember_edge: mix(panel, flame, 41),
            studied: mix(panel, accent, 29),
            trophy: mix(panel, second, 22),
            locked: mix(panel, ink, 42),
            confetti: [
                accent,
                second,
                green,
                flame,
                reward,
                tone(0x8cbdea),
                tone(0xc2a5ed),
            ],
            medals: [
                tone(0xeea169),
                tone(0xd7e0ea),
                accent,
                tone(0x95d8fb),
                tone(0xd3a4ff),
            ],
        };
        if a.modern() {
            c.nav = 0x101010;
            c.deep = 0x0b0b0b;
            c.lift = 0x191919;
            c.hover = 0x262626;
            c.edge = 0x292929;
            c.strong_edge = 0x3b3b3b;
            c.code_surface = 0x0d0d0d;
            c.soft = 0xb6b6b6;
            c.green = 0x65ee83;
            c.red = 0xff7381;
            c.flame = 0xffad52;
            c.syntax_keyword = 0xff8b75;
            c.syntax_string = c.green;
            c.syntax_literal = 0xc6a0ff;
            c.syntax_function = second;
            c.syntax_comment = 0x999999;
            c.code = 0xdadada;
            c.brand = ink;
            c.lilac = 0xc09bff;
            c.math_ink = ink;
            c.selected = mix(panel, accent, 11);
            c.selected_edge = mix(panel, accent, 37);
            c.active_card = mix(panel, accent, 5);
            c.notice = c.lift;
            c.selection_overlay = (accent << 8) | 50;
            c.on_primary = 0x080808;
            c.primary_hover = mix(accent, WHITE, 45);
            c.primary_top = mix(accent, RGB_MAX, 80);
            c.primary_edge = c.primary_top;
            c.control_top = 0x303030;
            c.control_bottom = 0x1c1c1c;
            c.control_hover = 0x393939;
            c.control_edge = 0x464646;
            c.reward_top = c.flame;
            c.reward_bottom = c.flame;
            c.progress_top = c.green;
            c.progress_bottom = c.green;
            c.studied = mix(panel, c.green, 24);
            c.trophy = c.control_top;
            c.locked = 0x909090;
            c.glow_amber = 0;
            c.glow_blue = 0;
            c.medals = [0xe7ac79, 0xc9cdd4, c.flame, second, c.lilac];
            c.confetti = [ink, c.soft, accent, ink, c.green, c.flame, c.lilac];
        }
        #[cfg(not(target_family = "wasm"))]
        {
            c.glow_tint = super::super::ambient::resolved_tint(a, &c);
        }
        c
    }
    pub fn xp(self) -> u32 {
        if super::look().modern() {
            self.flame
        } else {
            self.accent
        }
    }
    pub fn signal(self, success: bool) -> u32 {
        mix(self.panel, if success { self.green } else { self.red }, 10)
    }
}
pub fn swatch_ink(fill: u32) -> u32 {
    if contrast(fill, BLACK) > contrast(fill, WHITE) {
        BLACK
    } else {
        WHITE
    }
}
