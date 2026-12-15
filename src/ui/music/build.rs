fn main() {
    println!("cargo:rerun-if-changed=src/ui/music/embed.m");
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some()
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
    {
        cc::Build::new()
            .file("src/ui/music/embed.m")
            .flag("-fobjc-arc")
            .compile("hp_playlist");
        println!("cargo:rustc-link-lib=framework=WebKit");
    }
}
