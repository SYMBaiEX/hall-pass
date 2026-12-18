# Hall Pass · Learn with Wisp

A 60-second invitation to learn with Hall Pass. Wisp meets the viewer on a hall pass above Earth, then guides them through a Python sample lesson. The flower they draw opens into the full library. The same learner finishes a lesson offline on Mac, syncs with Hall Pass Cloud and continues in a browser.

## Play and render

The default is 60 fps. Use the 120 fps master for high-refresh playback. Both rates have clean and open-caption versions with the same score and narration. Attach `Hall-Pass-Launch.en.srt` to either clean version for optional English captions. The 24 cues also drive the open captions.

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
"$film" --web render -o ../website/films/learn-with-wisp.mp4
"$film" frame 1.4s,2.7s,4.3s,4.73s,8.63s,18.43s,25.65s,28.77s,31.1s,33.42s,38.9s,40.22s,42.96s,49.7s,55s,57.2s -o frames
"$film" frame 2.7s --scale 0.66666667 -o frames/small
```

The cover comes from 2.7 seconds, frame 162 at 60 fps or frame 324 at 120 fps. Use the [launch copy and credits](Brand.md) with the poster.

The website footer uses the closing shot at 57 seconds. Export just the sky and lunar surface with the film's lighting, then encode the still for the browser. Run these commands from `launch-film` after the build above.

```sh
target/release/launch-film --sky-only frame 57s --scale 1.5 -o frames/sky
cd ..
node scripts/render-orbit.cjs moonrise
sh website/sync.sh
```

## Edit map

| Seconds | Story | Source |
| --- | --- | --- |
| 0–5 | A spark underlines “What will you learn today?” and signs Wisp in as your study companion. | src/pass.rs, src/paper.sksl, src/portal.sksl, src/cast.rs |
| 5–10 | Wisp’s spark becomes a pen. The Python sample lesson shows how one circle can become a flower. | src/pass.rs, src/flower.sksl |
| 10–20 | Run a loop, spot the gap and ask Wisp for a hint. | src/journey.rs |
| 20–30 | Divide a turn into 24 parts. Measure one interval, change 12 to 15 and run the loop again. | src/journey.rs, src/flower.sksl |
| 30–35 | Explore eight paths, including poetry in General Education, or create a course. Select Computer Science. | src/desk.rs |
| 35–40 | Pass lesson seven offline on Mac. The new loop adds numbers. | src/desk.rs |
| 40–45 | Click Sync now. Follow the seventh progress light into the browser and continue to lesson eight. | src/desk.rs, src/relay.rs |
| 45–55 | The six companions pass the light from one to the next. | src/relay.rs, src/cast.rs |
| 55–60 | Three planes of light form the mark. Wisp catches the ring over the Moon. | src/relay.rs, src/ident.sksl, src/sky.sksl |

## Direction and production

The opening follows the early product reveal in [Google’s video creative guidance](https://support.google.com/google-ads/answer/14783551?hl=en-en). [Swift Playgrounds](https://www.apple.com/newsroom/2016/06/swift-playgrounds-app-makes-learning-to-code-easy-and-fun/) informed the immediate visual feedback. [Study mode](https://openai.com/index/chatgpt-study-mode/) inspired the choice to have Wisp ask a guiding question. The visual story carries the same idea into a second exercise.

The Python example adapts the website’s sample lesson using its turtle functions. The [library](../README.md) in the film features eight paths. [General Education](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/README.md) includes original verse, and the [course builder](../website/public/create-course.html) lets learners write their own material.

The Mac and browser scenes use product captures with animated typing, curriculum and progress. The dialogue and sync sequence are illustrations. Both screens follow [From Calculation to Programs](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/cs01.json), from lesson 7, “Loops repeat a process,” to lesson 8, “Accumulators and doubling multiplication.” The learner reconnects and chooses [Sync now](../website/public/sync.html) with the same [Hall Pass Cloud](../website/public/pricing.html) account on both devices. The no-account invitation is for the sample lesson.

The app’s Rust rig runs at 120 Hz. The two exports sample it every other tick or every tick. Both render their own geometry, camera, light and pen exposure at the requested frame rate. The ring and portrait shaders share the optics in `src/optics.sksl`. The portrait shader samples the actor’s silhouette at three distances to light the helmet and fabric edges. The last three faces of the mark land at 54.375, 55 and 55.625 seconds.

The day, night, cloud and lunar color textures come from the website. The [LOLA relief tile](lunar/README.md) supplies the crater heights. Eight terrain samples along each light ray test for shadows. Five samples over each pixel help stabilize the distant horizon. Keep the [orbital credits](../website/orbit/credits.txt) with the film. The cloud map is adapted from Solar System Scope under CC BY 4.0.

The build script creates `media/Orbit.wav` from the original score in `score.rs` and the [instrument samples](music/README.md). At 96 BPM, the first catch is at 46.25 seconds and subsequent catches fall 1.25 seconds apart. The 12 WAV takes in `media/` are locally synthesized with Kokoro v1.0 using a blend of af_heart and af_bella. Rendering uses the recorded takes directly. Edit placement and gain in `src/lib.rs` and update the SRT for both caption formats.

Previous cuts remain in local Git at `a613234`, `b9182d0`, `6be0f92`, `632cfb7` and `66be9f7`.

## Final checks

The release tests include a cadence check on every frame at each rate. To check motion, render adjacent frames 174 and 175 at 60 fps and 348 through 350 at 120 fps. At the same timestamps the opening poses should match. The additional pose at 349 should differ from both neighbors. Frames 3462 and 3463 at 60 fps and 6924 through 6926 at 120 fps give a second check over the lunar horizon.

The final mix measured −14.4 LUFS integrated and −1.5 dBTP with no clipped samples. The pre-encode stereo masters matched byte for byte. All four layout inspections passed. The motion detector flagged the left edge of the logo at 56.39 seconds in the 120 fps cut. Crops of frames 6765–6768 showed continuous motion as the mark settled into place. The film builds on this Mac with an unused QTKit stub warning and a future compatibility notice for block 0.1.6.
