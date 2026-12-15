//! Installed built-in interface extensions, independent of theme and course data.
use super::*;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Plugins {
    pub music: bool,
}
impl Plugins {
    fn path() -> std::path::PathBuf {
        home().join("interface-plugins.json")
    }
    pub fn load() -> Self {
        let file = Self::path();
        if !file.exists() {
            return Self { music: true };
        }
        crate::store::read(&file)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or(Self { music: false })
    }
}
impl Hall {
    pub(super) fn set_music_installed(&mut self, installed: bool, w: &mut Window, cx: &mut Cx) {
        let next = Plugins { music: installed };
        if serde_json::to_vec(&next)
            .ok()
            .and_then(|data| atomic(&Plugins::path(), &data).ok())
            .is_none()
        {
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
