fn main() {
    // Keep Cargo offline. The checkout is prepared explicitly by setup or link.
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        for input in [
            "marketplace.lock",
            "marketplace/catalog.json",
            "marketplace/packages",
            "scripts/marketplace.py",
        ] {
            println!("cargo:rerun-if-changed={input}");
        }
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let status = std::process::Command::new("python3")
            .args(["-B", "scripts/marketplace.py", "protocol"])
            .arg(out.join("sync.json"))
            .status()
            .expect("Python 3 is required to compile Cloud sync keys");
        assert!(
            status.success(),
            "Run python3 scripts/marketplace.py setup to prepare the locked Marketplace."
        );
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var_os("CARGO_FEATURE_DESKTOP").is_some()
    {
        let path = "src/ui/wisp/metal.m";
        let audio = "src/ui/wisp/audio.m";
        println!("cargo:rerun-if-changed={audio}");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rerun-if-changed={path}");
        cc::Build::new()
            .file(path)
            .file(audio)
            .flag("-fobjc-arc")
            .compile("companion");
        println!("cargo:rustc-link-lib=framework=Metal");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }
}
