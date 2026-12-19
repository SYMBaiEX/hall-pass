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
            "zap",
            "list-checks"
        ))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
