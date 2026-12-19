// Bundle the small subset used by the shared tabs, menus and lab controls.
// The desktop asset loader otherwise issues asynchronous requests per icon.
use super::*;
pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        macro_rules! icons {
            ($($name:literal),*) => {
                match path {
                    $(concat!("icons/",$name,".svg")=>Some(Cow::Borrowed(&include_bytes!(concat!("../assets/icons/",$name,".svg"))[..])),)*
                    _=>None,
                }
            }
        }
        Ok(icons!(
            "audio-lines",
            "book-check",
            "circle-x",
            "star",
            "palette",
            "type",
            "panels-top-left",
            "layout-dashboard",
            "orbit",
            "message-circle",
            "lightbulb",
            "chevron-up",
            "award",
            "hammer",
            "package-open",
            "shield",
            "check",
            "circle-check",
            "chevron-down",
            "chevron-right",
            "shield-check",
            "lock",
            "file-code",
            "arrow-right",
            "arrow-up-right",
            "bolt",
            "book-open",
            "chevron-left",
            "circle",
            "flame",
            "layers",
            "panel-left",
            "play",
            "route",
            "search",
            "settings",
            "sparkles",
            "target",
            "trophy",
            "user",
            "calendar",
            "user-round",
            "zap",
            "arrow-left",
            "rotate-ccw",
            "x",
            "blocks",
            "atom",
            "brain",
            "code-xml",
            "wand-sparkles",
            "bot",
            "cpu",
            "globe",
            "puzzle",
            "chart-no-axes-column",
            "arrow-up",
            "arrow-down",
            "volume-x",
            "volume-2",
            "clock-arrow-left",
            "plus",
            "pencil",
            "pin",
            "pin-off",
            "trash",
            "download",
            "refresh-cw",
            "house",
            "list-tree",
            "file-text",
            "corner-down-left",
            "list-checks"
        ))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
