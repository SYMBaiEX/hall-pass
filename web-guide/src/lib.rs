//! Pointer-driven companion for the public site. No UI toolkit, lesson data or host imports.
#![cfg(target_family = "wasm")]

mod stage;

// crew::valid checks this limit when restoring saved desktop colors.
mod tokens {
    pub mod color {
        pub const RGB_MAX: u32 = 0xffffff;
    }
}
