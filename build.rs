fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        // Leave space on the UI thread for MathJax in QuickJS.
        println!("cargo:rustc-link-arg-bin=hall-pass=/STACK:8388608");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        let path = "src/grade/ios_python.m";
        println!("cargo:rerun-if-changed={path}");
        cc::Build::new()
            .file(path)
            .flag("-fobjc-arc")
            .compile("hall_python");
        for framework in ["Foundation", "CoreGraphics", "WebKit"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
            let mut ui = cc::Build::new();
            for path in [
                "src/cloud/ios_auth.m",
                "src/ui/ios_access.m",
                "src/ui/ios_files.m",
                "src/ui/ios_narration.m",
                "src/ui/wisp/audio.m",
            ] {
                println!("cargo:rerun-if-changed={path}");
                ui.file(path);
            }
            ui.flag("-fobjc-arc").flag("-fblocks").compile("hall_ios");
            for framework in [
                "AuthenticationServices",
                "UIKit",
                "UniformTypeIdentifiers",
                "AVKit",
                "AVFoundation",
            ] {
                println!("cargo:rustc-link-lib=framework={framework}");
            }
        }
    }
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
        // Use the host interpreter, including when cross-compiling.
        let python = if cfg!(windows) { "python" } else { "python3" };
        let status = std::process::Command::new(python)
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
        if std::env::var_os("CARGO_FEATURE_VISUAL_TESTS").is_some() {
            println!("cargo:rerun-if-changed=src/ui/smoke/energy.m");
            cc::Build::new()
                .file("src/ui/smoke/energy.m")
                .compile("energy");
        }
        println!("cargo:rerun-if-changed=src/ui/mac/ambient.m");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        println!("cargo:rerun-if-changed=src/ui/mac/portrait.m");
        let path = "src/ui/wisp/metal.m";
        let audio = "src/ui/wisp/audio.m";
        println!("cargo:rerun-if-changed={audio}");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rerun-if-changed={path}");
        cc::Build::new()
            .file(path)
            .file(audio)
            .file("src/ui/mac/ambient.m")
            .file("src/ui/mac/portrait.m")
            .flag("-fobjc-arc")
            .compile("companion");
        println!("cargo:rustc-link-lib=framework=Metal");
        println!("cargo:rustc-link-lib=framework=CoreVideo");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }
}
