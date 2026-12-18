# Learn to code with Wisp · Earth to Moon

This 60-second Hall Pass film opens above Earth. Wisp dives through a rainbow ring on a school pass and becomes the spark that draws the first Python circle. The same light travels from an offline Mac exercise to the browser, passes between six companions and traces the logo above the Moon. The film uses its own Rust workspace and FFrames 1.5.

## Reproduce the two editions

Use a Metal-capable Mac with the Xcode command line tools, Rust, Homebrew and the FFrames build prerequisites. From the repository root, run the following commands.

```sh
cd launch-film
export LIBRARY_PATH="$(brew --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --release --locked
film=target/release/launch-film
"$film" preview 0s
"$film" preview 3.5s
"$film" preview 52.5s
"$film" inspect --all-frames --fail-on warning
"$film" --open-captions inspect --all-frames --fail-on warning
"$film" audio analyze
"$film" render -o Hall-Pass-Launch.mp4
"$film" --open-captions render -o Hall-Pass-Launch-Captioned.mp4
"$film" frame 2.4s,4.3s,4.73s,8.63s,18.43s,28.77s,33s,38.9s,42.2s,49.7s,55s,57.2s -o frames
"$film" frame 2.4s --scale 0.66666667 -o frames/small
```

Use the clean master with `Hall-Pass-Launch.en.srt` for selectable captions. For silent autoplay, use the captioned master directly. Both editions carry the same stereo music and voice mix. Both read the same 23 caption cues when the respective player or renderer displays them. The poster is frame 72. The [launch copy and thumbnail direction](Brand.md) are drafts for review.

## Edit map

| Seconds | Story | Source |
| --- | --- | --- |
| 0–5 | Wisp greets the viewer, follows the comet and dives through the inlay on the pass. | src/pass.rs, src/paper.sksl, src/portal.sksl, src/cast.rs |
| 5–10 | The spark lands at the starting point of the Python loop. | src/pass.rs, src/flower.sksl |
| 10–20 | Run a loop, spot the gap and ask for a hint. | src/journey.rs |
| 20–30 | Divide a full turn by 24, change 12 to 15 and run it again. | src/journey.rs, src/flower.sksl |
| 30–40 | Choose computer science and fix a range endpoint on Mac. | src/desk.rs |
| 40–45 | Continue in the browser. The click sends a spark to Kip. | src/desk.rs, src/relay.rs |
| 45–55 | The six companions pass the light from one to the next. | src/relay.rs, src/cast.rs |
| 55–60 | Three planes of light resolve into the brand mark. Wisp catches the ring over the lunar horizon. | src/relay.rs, src/ident.sksl, src/sky.sksl |

## Sources and timing

The Mac and browser sequences use product screenshots with animated curriculum, typing and progress overlays. The Python lesson adapts the website’s sample exercise with the turtle functions already available. The conversation and screen handoff illustrate the learning experience. The Mac exercise is `cs01-loops-repeat-work` in From Calculation to Programs, followed by lesson 8 in the browser.

The app’s Rust rig and Metal renderer draw each companion. The Earth and Moon shaders use the website’s day, night, cloud, albedo and elevation maps. Keep the [orbital credits](../website/orbit/credits.txt) with the film and include the attribution in [Brand.md](Brand.md) when publishing. The cloud layer is adapted from Solar System Scope under CC BY 4.0. The pass uses the three planes of the Hall Pass mark, Geist and Geist Mono.

The opening, closing and Wisp shaders share the wavelength and timing functions in `src/optics.sksl`. The Rust camera passes the moving ring’s center and radius to the portrait shader. It samples the live actor’s silhouette at three distances to light the helmet and fabric edges. The ring and the lettering separate at 3.5 seconds. The final three faces of the mark land at 54.375, 55 and 55.625 seconds.

The original score **Between Classes** is written in `score.rs`. The build script creates `media/Orbit.wav` from the [instrument samples](music/README.md). At 96 BPM, the first catch is at 46.25 seconds and subsequent catches fall 1.25 seconds apart. The narration uses the stock Aiden voice from Qwen3-TTS 12Hz 1.7B CustomVoice, synthesized locally with MLX Audio. The twelve WAV takes in `media/` are the recording masters. Rendering requires neither Python nor the voice model. Edit voice placement and gain in `src/lib.rs` and update the SRT for both caption formats.

## Checks

Both masters decode to 1,800 frames of 1920 × 1080 H.264 at 30 fps with 60 seconds of stereo AAC. The pre-encode mix measures −14.9 LUFS integrated and −1.6 dBTP with zero clipped samples. Both all-frame layout checks passed. The motion detector flagged seven regions on the clean master. Adjacent frames show the moving pen at 7, 12 and 26 seconds, typing at 37 seconds and the cast entering at 45.8 seconds. The build reports a skipped QTKit stub and a future compatibility warning for the third-party block 0.1.6 crate. Both renders logged CoreAnalytics context messages and completed.

Earlier film sources remain in local Git at `6be0f92`, `632cfb7` and `66be9f7`.
