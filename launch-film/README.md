# Hall Pass launch film

A 38-second film for the public Hall Pass homepage and launch. The edit moves from a one-circle drawing problem into a Python loop, the Mac editor, the Cloud dashboard, Wisp’s next-lesson suggestion and the six guides. The final shot invites viewers to draw the flower at hallpasslabs.com. There is no scheduled date in the film.

## Build and review

Use a Metal-capable Mac with Xcode command line tools, a current Rust toolchain and Homebrew. The renderer links the same Objective-C Metal backend the Mac app uses. Run these commands from the repository root. The first build fetches FFrames, Skia and its media dependencies.

```sh
cd launch-film
export LIBRARY_PATH="$(brew --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --locked --release
target/release/launch-film preview 0s
target/release/launch-film strip -n 24 --width 340
target/release/launch-film inspect --all-frames --fail-on warning
target/release/launch-film audio analyze
target/release/launch-film render -o Hall-Pass-Launch.mp4
target/release/launch-film frame 2s -o frames
cp frames/2s.png Hall-Pass-Cover.png
```

The master is 1920 × 1080, 30 fps, H.264 with stereo AAC. Rendered video, cover, contact sheets and generated music stay local. The Rust crate has its own lockfile and does not add dependencies to the app.

## Editing

- `src/lib.rs` sets up the 1,140-frame FFrames timeline, titles and orbital animation. `src/sky.sksl` generates the starfield and sunrise. The flower in `src/flower.sksl` traces 24 circles rotated in 15-degree increments.
- `src/desk.rs` stages the product shots, guide and closing sequence. The camera moves over real repository screenshots. The animated cursor and next-lesson card are illustrative overlays.
- `src/cast.rs` drives the app’s Rust rigs in `../src/ui/wisp/` and renders them on transparent surfaces. Seeking backward resets the simulation. The portraits are generated for each frame.
- `score.rs` synthesizes an original 120 BPM stereo track with bells, bass, percussion, pads and transition sounds. The build script writes `media/Orbit.wav` before FFrames embeds the assets.
- The links in `media/` use the repository’s Hall Pass logo, Geist fonts and product screenshots. Keep the directory inside this checkout.

The optional English captions in `Hall-Pass-Launch.en.srt` follow the 38-second cut. Update their time codes when changing the edit.
