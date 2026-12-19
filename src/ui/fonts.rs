//! Register the same families and weights on every GPUI host.
use std::borrow::Cow;

pub(super) fn families() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../../Vendor/Alegreya/Alegreya.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Bold.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Italic.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/Geist/Geist-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../../Vendor/GeistMono/GeistMono-Bold.ttf")),
        Cow::Borrowed(include_bytes!(
            "../../Vendor/GeistMono/GeistMono-Medium.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../Vendor/GeistMono/GeistMono-Regular.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../Vendor/GeistMono/GeistMono-SemiBold.ttf"
        )),
    ]
}
