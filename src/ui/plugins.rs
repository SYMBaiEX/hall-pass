//! Installed built-in interface extensions, independent of theme and course data.
use super::*;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Plugins {
    pub music: bool,
    #[serde(default)]
    spotify_remote: bool,
}
impl Plugins {
    fn path() -> std::path::PathBuf {
        home().join("interface-plugins.json")
    }
    pub fn load() -> Self {
        let file = Self::path();
        if !file.exists() {
            return Self {
                music: true,
                spotify_remote: false,
            };
        }
        crate::store::read(&file)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or(Self {
                music: false,
                spotify_remote: false,
            })
    }
    #[cfg(target_os = "macos")]
    pub fn restores_spotify(&self) -> bool {
        self.music && self.spotify_remote
    }
    fn save(&self) -> bool {
        serde_json::to_vec(self)
            .ok()
            .is_some_and(|data| atomic(&Self::path(), &data).is_ok())
    }
    pub fn remember_spotify(&mut self, selected: bool) -> bool {
        if self.spotify_remote == selected {
            return true;
        }
        let next = Self {
            music: self.music,
            spotify_remote: selected,
        };
        if !next.save() {
            return false;
        }
        *self = next;
        true
    }
}
impl Hall {
    pub(super) fn set_music_installed(&mut self, installed: bool, w: &mut Window, cx: &mut Cx) {
        let next = Plugins {
            music: installed,
            spotify_remote: false,
        };
        if !next.save() {
            self.settings.error = "Couldn’t save installed plugins.".into();
            return;
        }
        if !installed {
            if self.player.open {
                self.close_player(w, cx)
            }
            self.music(music::Control::Disconnect, w, cx);
            #[cfg(target_os = "macos")]
            self.player.forget_spotify(cx);
        }
        self.plugins = next;
        self.settings.error.clear();
        cx.notify()
    }
}
