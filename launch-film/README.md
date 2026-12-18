# Learn to code with Wisp

This 60-second Hall Pass film opens with a school pass. The viewer turns it over, takes a Python lesson and uses what they learned in a second coding challenge. The full-color companions, course art and screens come from Hall Pass. The film uses its own Rust workspace and FFrames 1.5.

## Reproduce the two editions

Use a Metal-capable Mac with the Xcode command line tools, Rust, Homebrew and the FFrames build prerequisites. From the repository root, run the following commands.

```sh
cd launch-film
export LIBRARY_PATH="$(brew --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --release --locked
film=target/release/launch-film
"$film" preview 0s
"$film" inspect --all-frames --fail-on warning
"$film" --open-captions inspect --all-frames --fail-on warning
"$film" audio analyze
"$film" render -o Hall-Pass-Launch.mp4
"$film" --open-captions render -o Hall-Pass-Launch-Captioned.mp4
"$film" frame 2.4s,8.66s,18.43s,28.63s,33s,38.9s,42.2s,49.7s,58.6s -o frames
"$film" frame 2.4s --scale 0.66666667 -o frames/small
```

Use the clean master with `Hall-Pass-Launch.en.srt` for selectable captions. For silent autoplay, use the captioned master directly. Both editions carry the same stereo music and voice mix. Both read the same 23 caption cues when the respective player or renderer displays them. The poster is frame 72. The [launch copy and thumbnail direction](Brand.md) are drafts for review.

## Edit map

| Seconds | Story | Source |
| --- | --- | --- |
| 0–5 | Wisp greets the viewer and looks toward the moving underline. | src/pass.rs, src/paper.sksl, src/cast.rs |
| 5–10 | The pass flips into the Python sample lesson. | src/pass.rs |
| 10–20 | Run a loop, spot the gap and ask for a hint. | src/journey.rs |
| 20–30 | Divide a full turn by 24, change 12 to 15 and run it again. | src/journey.rs, src/flower.sksl |
| 30–40 | Choose computer science and fix a range endpoint on Mac. | src/desk.rs |
| 40–45 | Continue in the browser. The click sends a spark to Kip. | src/desk.rs, src/relay.rs |
| 45–55 | The six companions pass the light from one to the next. | src/relay.rs, src/cast.rs |
| 55–60 | Wisp returns over the lunar horizon. | src/relay.rs, src/sky.sksl |

## Sources and timing

The Mac and browser sequences use product screenshots with animated curriculum, typing and progress overlays. The Python lesson adapts the website’s sample exercise with the turtle functions already available. The conversation and screen handoff illustrate the learning experience. The Mac exercise is `cs01-loops-repeat-work` in From Calculation to Programs, followed by lesson 8 in the browser.

The app’s Rust rig and renderer draw each companion. The website’s lunar maps are from NASA’s Scientific Visualization Studio, Ernie Wright, [CGI Moon Kit](https://svs.gsfc.nasa.gov/4720/). See [orbital credits](../website/orbit/credits.txt). The pass uses the three planes of the Hall Pass mark, Geist and Geist Mono.

The original score **Between Classes** is written in `score.rs`. The build script creates `media/Orbit.wav` from the [instrument samples](music/README.md). At 96 BPM, the first catch is at 46.25 seconds and subsequent catches fall 1.25 seconds apart. The narration was synthesized locally with Kokoro v1.0, voice af_heart, using kokoro-onnx. The twelve WAV takes in `media/` are the recording masters. The model and Python are not required to render. Edit voice placement in `src/lib.rs` and update the SRT for both caption formats.

## Checks

Both masters decode to 1,800 frames of 1920 × 1080 H.264 at 30 fps with 60 seconds of stereo AAC. The pre-encode mix measures −15.1 LUFS integrated and −1.5 dBTP with zero clipped samples. Both all-frame layout checks passed. The additional motion detector flagged eight regions on the clean master. Consecutive frames show the drawing tip at 12 and 26 seconds, the moving pass edge and logo around 30 seconds, and typing at 37 seconds. The build on the production Mac still reports a skipped QTKit stub and a future compatibility warning for the third-party block 0.1.6 crate.

Earlier film sources remain in local Git at `632cfb7` and `66be9f7`.
