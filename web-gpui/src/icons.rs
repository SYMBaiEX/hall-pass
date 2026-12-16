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
            "check",
            "circle-check",
            "chevron-down",
            "chevron-right",
            "shield-check",
            "lock",
            "file-code",
            "list-checks"
        ))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
