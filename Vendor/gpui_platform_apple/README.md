# Hall Pass Apple surface patch

This directory contains [gpui_platform_apple 0.3.0](https://crates.io/crates/gpui_platform_apple/0.3.0), published from [Zed Industries GPUI commit 531fd5d](https://github.com/zed-industries/gpui/tree/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_apple). Copyright 2022–2025 Zed Industries, Inc. See [LICENSE-APACHE](LICENSE-APACHE). The published crate checksum is `40c66e5c761edd470af0006b280667165bc660767e4baf1f426eed6315ee7c52`.

Hall Pass disables publishing in Cargo.toml. The build script locates GPUI in the enclosing application's locked dependency graph. In src/metal_renderer.rs and src/shaders.metal, the Apple renderer accepts straight-alpha 32BGRA CoreVideo surfaces in addition to its existing two-plane video format. It keeps buffers alive through GPU completion and falls back to copying the BGRA surface if the window's Metal device cannot import it. A test-support build can exercise this path with `HALL_PASS_TEST_BGRA_COPY=1`.

The window renderer’s `draw` method also exposes its existing success result through `try_draw`. Hall Pass uses that result to return a companion to the window when its smaller Metal layer cannot present a frame.

When the first batch of native views clears the entire window, the renderer folds that transparent erase into the initial Metal clear. A clipped backdrop or a later native view still draws normally.

When upstream supports equivalent transparent surfaces and fallible layer drawing, remove the Cargo patch and this directory, refresh the lockfile and check the six live portraits, a clipped portrait, motion after resize, and transparent edges against the readback path.
