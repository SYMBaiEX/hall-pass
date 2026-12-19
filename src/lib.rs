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
pub mod learning;
pub mod market_query;
pub mod marketplace;
pub mod practice;
pub mod registry;
pub mod store;
pub use content::*;
pub use store::*;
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

#[cfg(feature = "desktop")]
pub mod diagram;
