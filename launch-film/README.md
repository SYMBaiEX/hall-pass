# Anywhere · Hall Pass launch film

A one-minute film in FFrames, built for a school audience and people learning to code on their own. A pass from Room 12 gets stamped **Anywhere**. Kip asks a question, Wisp offers a clue, and a loop that drew a pattern leads to a search through a library. The closing line is **Your hall pass to knowledge.**

## Reproduce the master

Use a Metal-capable Mac with Xcode command line tools, a current Rust toolchain, Homebrew and the FFrames build prerequisites. Run from the repository root. The project uses relative links to the app's artwork and font files and links its Objective-C Metal backend directly. It has a separate Cargo workspace. The film does not add dependencies to the app.

```sh
cd launch-film
export LIBRARY_PATH="$(brew --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --locked --release
target/release/launch-film preview 0s
target/release/launch-film strip -n 24 --width 340
target/release/launch-film inspect --all-frames --pops
target/release/launch-film audio analyze
target/release/launch-film render -o Hall-Pass-Anywhere.mp4
target/release/launch-film frame 2.6s,12.8s,27s,44s,51s,59s -o frames
```

The 1920 × 1080 H.264 master has 1,800 frames at 30 fps and stereo AAC. Use `frames/2.6s.png` as the poster. Copy `Hall-Pass-Launch.en.srt` alongside the video with the same base filename and the language suffix. The first cut is available in Git at `66be9f7`.

## Edit points

| Time | Action | Source |
| --- | --- | --- |
| 00–05 | Handwriting, destination stamp and portal through the pass | src/pass.rs, board.sksl, paper.sksl |
| 05–25 | Draw 24 circles, notice the missing 72 degrees, change the turn | src/journey.rs, flower.sksl |
| 25–30 | Full turn and bloom | src/journey.rs |
| 30–45 | Browser, Mac editor and a binary search of 15 volumes | src/desk.rs |
| 45–55 | Six guides catch and pass the light on alternating beats | src/relay.rs |
| 55–60 | Wisp and the brand signature | src/relay.rs |

The screen sequences use actual product screenshots with illustrative selection, typing and highlighting. The bookshelf and conversation are dramatizations. The flower shot shows the body of an exercise with turtle commands already imported. The search demonstrates one-based book labels with zero-based list indices.

The film layers gaze, speech articulation, head turns and hand movements on the shared simulation in `src/cast.rs`. The app's own Rust renderer creates the portraits for each frame. The orchestral cue in `score.rs` is original, with [instrument sources and license](music/README.md). The build script writes the local stereo mix to `media/Orbit.wav`. The 96 BPM cue is 24 bars. Keep the catches in sync at 46.25 seconds and every 1.25 seconds thereafter.

## Review notes

The camera intentionally crosses the edge of the lettering at 4.10–4.30 seconds as it passes through the hole. The extra motion check also flags progressive drawing strokes, the vertical camera move, individual code characters and the guides arriving from below. Inspect these passages with consecutive strips when changing the timing. The 60-second cut measured −15 LUFS integrated, −2 dBTP and zero clipped samples before encoding. Clippy and formatting passed. On the production Mac, the linker ignored the old QTKit stub and Cargo flagged future compatibility of the third-party block 0.1.6 crate. Neither prevented a successful render.
