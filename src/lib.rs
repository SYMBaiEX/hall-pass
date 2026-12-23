//! Hall Pass contracts shared by the desktop app, author tools and future clients.
#[cfg(feature = "desktop")]
pub mod cloud;
mod portfolio;
pub mod progress;
pub mod review_schedule;
pub use portfolio::WorkSample;
pub use progress::*;
pub mod content;
pub mod grade;
pub mod handoff;
#[cfg(all(target_os = "ios", target_abi = "sim", debug_assertions))]
#[path = "../ios/tests/engine.rs"]
pub mod ios_engine_smoke;
pub mod learning;
pub mod market_query;
pub mod marketplace;
pub mod practice;
pub mod registry;
pub mod research;
pub mod store;
pub use content::*;
pub use store::*;
#[cfg(target_os = "ios")]
pub fn resources() -> std::path::PathBuf {
    // iOS puts resources next to the executable. Never fall back to a build
    // machine's source tree when a bundled asset is absent.
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned()
}
#[cfg(not(target_os = "ios"))]
pub fn resources() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    let bundled = exe.parent().unwrap().join("../Resources");
    if bundled.join("Vendor/TypeScript").is_dir() {
        return bundled.canonicalize().unwrap();
    }
    if exe.parent().unwrap().join("Vendor/TypeScript").is_dir() {
        return exe.parent().unwrap().to_owned();
    }
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
pub mod achievements;
pub mod schema;
pub mod study;

/// Use the same certificate policy for downloads, Cloud, and media.
pub fn http_config() -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    let builder = ureq::Agent::config_builder();
    #[cfg(target_os = "ios")]
    let builder = builder.tls_config(
        ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::NativeTls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build(),
    );
    builder
}

#[cfg(feature = "desktop")]
pub mod diagram;
