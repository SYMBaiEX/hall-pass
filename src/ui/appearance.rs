//! Device-local appearance. Keep this separate from coursework and XP.
use super::*;
use serde::{Deserialize, Serialize};
#[cfg(not(target_family = "wasm"))]
use std::path::Path;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scheme {
    #[default]
    Default,
    Hall,
    Paper,
    Grove,
    Glacier,
    Iris,
    Midnight,
}
impl Scheme {
    pub const ALL: [Self; 7] = [
        Self::Default,
        Self::Hall,
        Self::Paper,
        Self::Glacier,
        Self::Grove,
        Self::Iris,
        Self::Midnight,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Hall => "Blue",
            Self::Paper => "Parchment",
            Self::Grove => "Evergreen",
            Self::Glacier => "Glacier",
            Self::Iris => "Iris",
            Self::Midnight => "High contrast",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corners {
    #[default]
    Auto,
    Soft,
    Square,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    #[default]
    Classic,
    Studio,
    Terminal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub scheme: Scheme,
    pub accent: Option<u32>,
    pub style: Style,
    pub corners: Corners,
    pub compact: bool,
    pub texture: bool,
    #[cfg(not(target_family = "wasm"))]
    pub backgrounds: ambient::Backgrounds,
    pub leading: u8,
    pub editor: u8,
    pub reading: u8,
    pub reverse: bool,
    pub primers: bool,
    pub serif: bool,
    pub chapters: u8,
    pub rewards: bool,
    pub overview: bool,
    pub sidebar_collapsed: bool,
    #[cfg(not(target_family = "wasm"))]
    pub wisp: bool,
    #[cfg(not(target_family = "wasm"))]
    pub guide_muted: bool,
    #[cfg(not(target_family = "wasm"))]
    pub crew: wisp::Crew,
    pub xp_bar: bool,
    pub dots: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            scheme: Scheme::default(),
            corners: Corners::Auto,
            accent: None,
            style: Style::Classic,
            compact: false,
            texture: true,
            #[cfg(not(target_family = "wasm"))]
            backgrounds: ambient::Backgrounds::default(),
            leading: 155,
            editor: 14,
            reading: 49,
            reverse: false,
            primers: true,
            serif: false,
            chapters: layout::CHAPTER_COLUMNS as u8,
            rewards: true,
            overview: true,
            sidebar_collapsed: false,
            #[cfg(not(target_family = "wasm"))]
            wisp: true,
            #[cfg(not(target_family = "wasm"))]
            guide_muted: false,
            #[cfg(not(target_family = "wasm"))]
            crew: Default::default(),
            xp_bar: true,
            dots: true,
        }
    }
}
impl Appearance {
    pub fn with_accent(self, color: u32) -> Self {
        // Applying the theme's own color keeps the accent linked to the theme.
        Self {
            accent: (color != self.scheme.seed()).then_some(color),
            ..self
        }
    }
    #[cfg(not(target_family = "wasm"))]
    pub fn glow(self) -> ambient::Glow {
        self.backgrounds.get(self.scheme)
    }
    #[cfg(not(target_family = "wasm"))]
    pub fn with_glow(mut self, glow: ambient::Glow) -> Self {
        self.backgrounds.set(self.scheme, glow);
        self
    }
    pub fn modern(self) -> bool {
        self.scheme == Scheme::Default
    }
    pub fn mono(self) -> &'static str {
        if self.modern() {
            ty::TECH
        } else {
            ty::MONO_FONT
        }
    }
    pub fn flat(self) -> bool {
        self.modern() || self.style != Style::Classic
    }
    pub(super) fn valid(self) -> bool {
        (1..=3).contains(&self.chapters)
            && [135, 155, 180].contains(&self.leading)
            && [13, 14, 16, 18].contains(&self.editor)
            && [42, 49, 56].contains(&self.reading)
            && self.accent.is_none_or(|c| c <= tokens::color::RGB_MAX)
    }
    #[cfg(not(target_family = "wasm"))]
    fn load(path: &Path) -> anyhow::Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let a: Self = serde_json::from_slice(&hall_pass::read(path)?)?;
        anyhow::ensure!(
            a.valid() && a.backgrounds.valid() && a.crew.valid(),
            "Unsupported display value"
        );
        Ok(a)
    }
    #[cfg(not(target_family = "wasm"))]
    fn save(self, path: &Path) -> anyhow::Result<()> {
        atomic(path, &serde_json::to_vec_pretty(&self)?)
    }
    pub fn display(self) -> &'static str {
        match self.style {
            Style::Classic if self.modern() => ty::SANS,
            Style::Classic => ty::DISPLAY_FONT,
            Style::Studio => {
                if cfg!(any(target_family = "wasm", target_os = "ios")) {
                    ty::SANS
                } else if cfg!(target_os = "macos") {
                    ".SystemUIFont"
                } else if cfg!(target_os = "windows") {
                    "Segoe UI"
                } else {
                    "DejaVu Sans"
                }
            }
            Style::Terminal => self.mono(),
        }
    }
    pub fn corner(self, base: f32) -> f32 {
        match self.corners {
            Corners::Soft => return base * 2.,
            Corners::Square => return 2.,
            Corners::Auto => {}
        }
        match self.style {
            Style::Classic if self.modern() => base * 1.85,
            Style::Classic => base,
            Style::Studio => base + 5.,
            Style::Terminal => 2.,
        }
    }
    pub fn space(self, base: f32) -> f32 {
        if self.compact { base * 0.75 } else { base }
    }
    pub fn share(self) -> f32 {
        self.reading as f32 / 100.
    }
}
#[cfg(not(target_family = "wasm"))]
pub(super) const AMBIENT_TAB: usize = 4;
pub(super) const CHAT_TAB: usize = 6;
#[cfg(not(target_family = "wasm"))]
pub(super) struct Settings {
    pub a: Appearance,
    pub open: bool,
    pub tab: usize,
    portraits: std::cell::RefCell<Vec<(wisp::Character, Arc<RenderImage>)>>,
    pub error: String,
    pub focus: FocusHandle,
    before: Option<FocusHandle>,
    pub(super) hex: Entity<InputState>,
    pub(super) glow_hex: Entity<InputState>,
}
#[cfg(not(target_family = "wasm"))]
impl Settings {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let (a, error) = match Appearance::load(&home().join("appearance.json")) {
            Ok(a) => (a, String::new()),
            Err(e) => (
                Appearance::default(),
                format!("Using defaults. Could not read appearance.json ({e})."),
            ),
        };
        tokens::install(a, cx);
        let settings = Self {
            a,
            open: false,
            tab: 0,
            portraits: Default::default(),
            error,
            focus: cx.focus_handle(),
            before: None,
            glow_hex: cx.new(|cx| InputState::new(w, cx).placeholder("#RRGGBB")),
            hex: cx.new(|cx| InputState::new(w, cx).placeholder("#RRGGBB")),
        };
        settings.sync_color_inputs(true, true, w, cx);
        settings
    }
    fn sync_color_inputs(&self, glow: bool, accent: bool, w: &mut Window, cx: &mut Cx) {
        if glow {
            let value = hex_text(self.a.glow().tint(self.a.scheme));
            self.glow_hex.update(cx, |s, cx| s.set_value(value, w, cx));
        }
        if accent {
            let value = hex_text(accent_source(self.a));
            self.hex.update(cx, |s, cx| s.set_value(value, w, cx));
        }
    }
}
#[derive(Clone)]
pub(super) enum Change {
    #[cfg(target_os = "macos")]
    CheckUpdates,
    #[cfg(target_os = "macos")]
    AutomaticChecks(bool),
    #[cfg(target_os = "macos")]
    AutomaticDownloads(bool),
    #[cfg(not(target_family = "wasm"))]
    Agent(wisp::AgentControl),
    InstallMusic(bool),
    Toggle,
    Tab(usize),
    Apply(Appearance),
    Hex,
    GlowHex,
    Reset,
}

pub(super) fn parse_hex(text: &str) -> Option<u32> {
    let raw = text.trim();
    let raw = raw.strip_prefix('#').unwrap_or(raw);
    (raw.len() == 6 && raw.bytes().all(|v| v.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(raw, 16).ok())
        .flatten()
}
pub(super) fn hex_text(color: u32) -> String {
    format!("#{:06X}", color)
}
pub(super) fn accent_source(a: Appearance) -> u32 {
    a.accent.unwrap_or_else(|| a.scheme.seed())
}
#[cfg(not(target_family = "wasm"))]
impl Hall {
    pub(super) fn customize(&mut self, change: Change, w: &mut Window, cx: &mut Cx) {
        let settings = &mut self.settings;
        let next = match change {
            #[cfg(target_os = "macos")]
            Change::CheckUpdates => return cx.global::<updates::Updates>().check(),
            #[cfg(target_os = "macos")]
            Change::AutomaticChecks(value) => {
                return cx.global::<updates::Updates>().set_checks(value);
            }
            #[cfg(target_os = "macos")]
            Change::AutomaticDownloads(value) => {
                return cx.global::<updates::Updates>().set_downloads(value);
            }
            Change::Agent(ctrl) => return self.agent_control(ctrl, w, cx),
            Change::InstallMusic(value) => return self.set_music_installed(value, w, cx),
            Change::Toggle => {
                settings.open = !settings.open;
                if settings.open {
                    #[cfg(target_os = "macos")]
                    if settings.tab == CHAT_TAB {
                        self.chat.discover_providers();
                    }
                    settings.sync_color_inputs(true, true, w, cx);
                    settings.before = w.focused(cx);
                    w.focus(&settings.focus, cx);
                } else if let Some(handle) = settings.before.take() {
                    w.focus(&handle, cx)
                } else {
                    w.focus(&self.focus, cx)
                }
                return;
            }
            Change::Tab(idx) => {
                settings.error.clear();
                settings.tab = idx;
                #[cfg(target_os = "macos")]
                if idx == CHAT_TAB && settings.open {
                    self.chat.discover_providers();
                }
                return;
            }
            Change::Apply(value) => value,
            Change::GlowHex => {
                let Some(color) = parse_hex(&settings.glow_hex.read(cx).value()) else {
                    settings.error = "Enter a six-digit glow color, such as #DCDCDC.".into();
                    return;
                };
                let theme = ambient::Glow::recommended(settings.a.scheme).tint(settings.a.scheme);
                settings.a.with_glow(ambient::Glow {
                    color: (color != theme).then_some(color),
                    ..settings.a.glow()
                })
            }
            Change::Hex => {
                let Some(accent) = parse_hex(&settings.hex.read(cx).value()) else {
                    settings.error = "Use six hex digits, for example #8EC5FC.".into();
                    return;
                };
                settings.a.with_accent(accent)
            }
            Change::Reset if settings.tab == CHAT_TAB => {
                return self.agent_control(wisp::AgentControl::Reset, w, cx);
            }
            Change::Reset => {
                self.p.large = false;
                self.p.reduce_motion = false;
                self.save();
                Appearance::default()
            }
        };
        if next.primers != self.settings.a.primers || matches!(change, Change::Reset) {
            self.primer_open = None;
        }
        self.settings.error = match next.save(&home().join("appearance.json")) {
            Ok(()) => String::new(),
            Err(e) => format!("Preview only. Could not save appearance ({e})."),
        };
        let old = self.settings.a;
        let sync_glow = old.glow().tint(old.scheme) != next.glow().tint(next.scheme)
            || matches!(change, Change::GlowHex | Change::Reset);
        let sync_accent = accent_source(old) != accent_source(next)
            || matches!(change, Change::Hex | Change::Reset);
        self.settings.portraits.get_mut().retain(|(id, img)| {
            if old.crew.pick(*id).color() != next.crew.pick(*id).color()
                || old.accent != next.accent
                || old.scheme != next.scheme
            {
                let _ = w.drop_image(img.clone());
                return false;
            }
            true
        });
        if old.crew.selected != next.crew.selected {
            self.chat.switch(next.crew.selected, w, cx);
        }
        self.settings.a = next;
        self.settings
            .sync_color_inputs(sync_glow, sync_accent, w, cx);
        tokens::install(next, cx);
        ambient::release_stale(&colors(), w);
        figure::invalidate();
        w.refresh();
    }
}
#[path = "appearance/controls.rs"]
pub(super) mod controls;
#[cfg(not(target_family = "wasm"))]
#[path = "appearance/panel.rs"]
mod panel;

#[cfg(test)]
mod tests {
    use super::{Appearance, Scheme, accent_source, hex_text, parse_hex};
    #[test]
    fn settings_do_not_depend_on_progress() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Learner α").join("appearance.json");
        assert_eq!(Appearance::load(&path).unwrap(), Appearance::default());
        let a = Appearance {
            scheme: Scheme::Grove,
            accent: Some(122),
            reading: 56,
            reverse: true,
            ..Appearance::default()
        };
        a.save(&path).unwrap();
        assert_eq!(Appearance::load(&path).unwrap(), a);
        std::fs::write(&path, r#"{"scheme":"paper"}"#).unwrap();
        assert_eq!(
            Appearance::load(&path).unwrap(),
            Appearance {
                scheme: Scheme::Paper,
                ..Appearance::default()
            }
        );
        for bad in [
            r#"{"scheme":"future"}"#,
            r#"{"editor":250}"#,
            r#"{"reading":0}"#,
            "{",
        ] {
            std::fs::write(&path, bad).unwrap();
            assert!(Appearance::load(&path).is_err());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bad);
        }
        assert!(!path.with_file_name("progress.json").exists());
    }
    #[test]
    fn theme_order_and_existing_choices() {
        assert_eq!(
            Scheme::ALL,
            [
                Scheme::Default,
                Scheme::Hall,
                Scheme::Paper,
                Scheme::Glacier,
                Scheme::Grove,
                Scheme::Iris,
                Scheme::Midnight,
            ]
        );
        assert_eq!(Scheme::ALL[0], Appearance::default().scheme);
        assert_eq!(Scheme::ALL[0].label(), "Default");
        assert_eq!(Scheme::ALL[1].label(), "Blue");
        let old: Appearance = serde_json::from_str(r#"{"scheme":"hall","compact":true}"#).unwrap();
        assert_eq!(old.scheme, Scheme::Hall);
        assert!(!old.modern() && old.compact);
        assert_eq!(serde_json::to_value(old).unwrap()["scheme"], "hall");
        for scheme in Scheme::ALL {
            let a = Appearance { scheme, ..old };
            assert_eq!(
                serde_json::from_slice::<Appearance>(&serde_json::to_vec(&a).unwrap()).unwrap(),
                a
            );
        }
    }
    #[test]
    fn guide_colors_survive_switches_and_legacy_profiles() {
        use super::wisp::Character;
        let mut a: Appearance = serde_json::from_str(r#"{"wisp":false}"#).unwrap();
        assert!(!a.wisp);
        assert_eq!(a.crew.selected, Character::Wisp);
        for (i, &id) in Character::ALL.iter().enumerate() {
            a.crew = a.crew.pick(id).dyed(Some(i as u32));
        }
        let restored: Appearance =
            serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        for (i, &id) in Character::ALL.iter().enumerate() {
            assert_eq!(restored.crew.pick(id).color(), i as u32);
            assert_eq!(restored.crew.pick(id).dyed(None).color(), id.original());
        }
        assert!(
            !restored
                .crew
                .dyed(Some(super::tokens::color::RGB_MAX + 1))
                .valid()
        );
    }

    #[test]
    fn hex_fields_format_the_current_color() {
        assert_eq!(hex_text(parse_hex("#00d55d").unwrap()), "#00D55D");
        assert_eq!(hex_text(0), "#000000");
        assert_eq!(hex_text(accent_source(Appearance::default())), "#E5E5E5");
        let custom = parse_hex("#abcdef").unwrap();
        assert_eq!(
            accent_source(Appearance {
                accent: Some(custom),
                ..Appearance::default()
            }),
            custom
        );
    }

    #[test]
    fn hex_input_is_exact() {
        for bad in ["", "##abcdef", "aaaaa", "rrggbb", "1111111", "-fffff"] {
            assert_eq!(parse_hex(bad), None);
        }
        assert_eq!(parse_hex(" #00fFaA "), Some(65450));
    }
}
