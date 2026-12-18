# Hall Pass · One Number

A 60-second film about learning to code with Wisp. The first frame puts the Hall Pass name, the learner’s goal and the editable `12` next to a half-drawn flower. The first question gives viewers a reason to follow the lesson. The flower opens only after they have had a chance to solve it.

## Play and render

The default is 60 fps. Use the 120 fps master for high-refresh playback. Both rates have clean and open-caption versions with the same score and narration. Attach `Hall-Pass-Launch.en.srt` to either clean version for optional English captions. The 23 cues also drive the open captions.

This is a separate Rust workspace using FFrames 1.5. On a Metal-capable Mac with Rust, Homebrew, the Xcode command line tools and the FFrames build prerequisites, run these commands from the repository root.

```sh
cd launch-film
export LIBRARY_PATH="$(brew --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --release --locked
cargo test --release --locked
cargo test --release --locked movement_envelope -- --ignored
film=target/release/launch-film
"$film" preview 0s
"$film" --fps 120 preview 52.5s
"$film" audio analyze
for rate in 60 120; do
    "$film" --fps "$rate" inspect --all-frames --fail-on warning
    "$film" --fps "$rate" --open-captions inspect --all-frames --fail-on warning
    "$film" --fps "$rate" render -o "Hall-Pass-Launch-${rate}fps.mp4"
    "$film" --fps "$rate" --open-captions render -o "Hall-Pass-Launch-${rate}fps-Captioned.mp4"
done
"$film" frame 1.4s,2.7s,4.3s,4.73s,8.63s,18.43s,25.65s,28.77s,33s,38.9s,42.2s,49.7s,55s,57.2s -o frames
"$film" frame 2.7s --scale 0.66666667 -o frames/small
```

The cover comes from 2.7 seconds, frame 162 at 60 fps or frame 324 at 120 fps. Use the [launch copy and credits](Brand.md) with the poster.

## Edit map

| Seconds | Story | Source |
| --- | --- | --- |
| 0–5 | A spark travels from the unfinished flower to the angle on the pass. Wisp dives through the ring above Earth. | src/pass.rs, src/paper.sksl, src/portal.sksl, src/cast.rs |
| 5–10 | A pen draws one circle and a fan of petals, then folds back to its starting point. | src/pass.rs, src/flower.sksl |
| 10–20 | Run a loop, spot the gap and ask Wisp for a hint. | src/journey.rs |
| 20–30 | Divide a turn into 24 parts. Measure one interval, change 12 to 15 and run the loop again. | src/journey.rs, src/flower.sksl |
| 30–40 | Choose computer science. Use another loop to add numbers offline on Mac. | src/desk.rs |
| 40–45 | Continue in the browser. The click sends a spark to Kip. | src/desk.rs, src/relay.rs |
| 45–55 | The six companions pass the light from one to the next. | src/relay.rs, src/cast.rs |
| 55–60 | Three planes of light form the mark. Wisp catches the ring over the Moon. | src/relay.rs, src/ident.sksl, src/sky.sksl |

## Direction and production

The opening follows the early product reveal in [Google’s video creative guidance](https://support.google.com/google-ads/answer/14783551?hl=en-en). [Swift Playgrounds](https://www.apple.com/newsroom/2016/06/swift-playgrounds-app-makes-learning-to-code-easy-and-fun/) informed the immediate visual feedback. [Study mode](https://openai.com/index/chatgpt-study-mode/) inspired the choice to have Wisp ask a guiding question. The visual story carries the same idea into a second exercise.

The Mac and browser scenes use product captures with animated typing, curriculum and progress. The Python example adapts the website’s sample lesson with the turtle functions already available. The dialogue and screen handoff are illustrations. The Mac exercise is `cs01-loops-repeat-work` in From Calculation to Programs, followed by lesson 8 in the browser.

The app’s Rust rig runs at 120 Hz. The two exports sample it every other tick or every tick. Both render their own geometry, camera, light and pen exposure at the requested frame rate. The ring and portrait shaders share the optics in `src/optics.sksl`. The portrait shader samples the actor’s silhouette at three distances to light the helmet and fabric edges. The last three faces of the mark land at 54.375, 55 and 55.625 seconds.

The day, night, cloud and lunar color textures come from the website. The [LOLA relief tile](lunar/README.md) supplies the crater heights. Eight terrain samples along each light ray test for shadows. Five samples over each pixel help stabilize the distant horizon. Keep the [orbital credits](../website/orbit/credits.txt) with the film. The cloud map is adapted from Solar System Scope under CC BY 4.0.

The build script creates `media/Orbit.wav` from the original score in `score.rs` and the [instrument samples](music/README.md). At 96 BPM, the first catch is at 46.25 seconds and subsequent catches fall 1.25 seconds apart. The 12 WAV takes in `media/` are locally synthesized with Kokoro v1.0 using a blend of af_heart and af_bella. Rendering uses the recorded takes directly. Edit placement and gain in `src/lib.rs` and update the SRT for both caption formats.

Previous cuts remain in local Git at `b9182d0`, `6be0f92`, `632cfb7` and `66be9f7`.

## Final checks

The release tests include a cadence check on every frame at each rate. To check motion, render adjacent frames 174 and 175 at 60 fps and 348 through 350 at 120 fps. At the same timestamps the opening poses should match. The additional pose at 349 should differ from both neighbors. Frames 3462 and 3463 at 60 fps and 6924 through 6926 at 120 fps give a second check over the lunar horizon.

The final mix measured −15.1 LUFS integrated and −1.6 dBTP with no clipped samples. The pre-encode stereo mixes matched byte for byte. All four layout inspections passed. The motion detector flagged two regions of the course title and one on the logo at 120 fps. Reviewing adjacent frames showed continuous movement. The film builds on this Mac with an unused QTKit stub warning and a future compatibility notice for block 0.1.6.
