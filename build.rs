fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var_os("CARGO_FEATURE_DESKTOP").is_some()
    {
        let path = "src/ui/wisp/metal.m";
        println!("cargo:rerun-if-changed={path}");
        cc::Build::new()
            .file(path)
            .flag("-fobjc-arc")
            .compile("companion");
        println!("cargo:rustc-link-lib=framework=Metal");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }
}
