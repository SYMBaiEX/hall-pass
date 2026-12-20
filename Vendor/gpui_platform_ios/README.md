# Hall Pass iOS accessibility and keyboard patch

This is the source of [gpui_platform_ios 0.3.0](https://crates.io/crates/gpui_platform_ios/0.3.0), published from [Zed Industries GPUI commit 531fd5d](https://github.com/zed-industries/gpui/tree/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_ios). Copyright 2022–2025 Zed Industries, Inc. The original Apache 2.0 license is in LICENSE-APACHE. The published crate checksum is `68f752d40996a598e51779e512495de347f1e7320c496da2e203b7fc663e5bfd`.

The local manifest omits examples, tests and development dependencies and disables publishing. Hall Pass added the adapter factory in `src/ios.rs` and the UIKit query and GPUI accessibility hooks in `src/ios/window.rs`. The app implements the adapter in `src/ui/ios_access.rs` and `src/ui/ios_access.m`.

The window backend measures the docked keyboard overlap in view coordinates and leaves downward drags to GPUI for scrolling and selection. Use the study bar’s Done button to dismiss the keyboard. In `src/ios/text_input.rs`, a Done return key dismisses without replacing selected text. Multiline Return still inserts a newline. Inputs with autocorrection off also disable smart quotes and dashes to preserve literal code.

When the upstream iOS backend implements the AccessKit adapter and equivalent keyboard handling, remove the root Cargo patch, this directory, the app adapter files, their registration and the Objective-C build input. Update Cargo.lock and verify a real screen with VoiceOver, including activation, scrolling, modal focus and keyboard interaction. Keep the GPUI accessibility labels in Hall Pass.
