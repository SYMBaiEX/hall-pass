---
name: hall-pass-companion
description: Turn a reference image or mascot concept into a selectable, animated 3D Hall Pass desktop guide, or refine a companion's model, materials, motion and settings preview. Use for the Rust GPUI app.
---

# Build a Hall Pass companion

Run from the repository root. Work in `src/ui/wisp`. Inspect the supplied image or the matching cell in `Art/Mascots`. Identify the silhouette, the facial feature that carries the expression, the primary dye region, and a secondary movement that will read at 100 px. Check the reference at that size and at 2×. Preserve the existing cast and Wisp default.

## Model and animate

- Add a stable serde variant in `crew.rs`, list it in the picker order, and define its name and original primary. Preserve existing saved selections and per-character overrides. Use the character ID for saved preferences. Use `chat.name(id)` when addressing the learner so nicknames survive changes of character. The guide, tour, settings portraits and accessibility names should all use that selection.
- In `render/models.rs`, construct real geometry from the shared renderer. Local +Y points down, +Z toward the viewer. Aim for a centered silhouette inside ±0.85 units and test the widest action at both yaw extremes. Overlap joints through the full swing. Curved highlights, a dark face surround and a few bright details survive shrinking.
- Use `Pose.focus` for fast eye tracking and `Pose.gaze` for the slower head turn. Ease lids and cheeks through `blink`, `held` and `delight`. Keep roll, spring lag, pick-up stretch and orb transitions on the shared rig. Give the character its own movement tied to its anatomy, such as a flexible tail with increasing phase delay. Advance time only through the fixed-step rig. Keep all materials and details attached as the body folds. Use the shared reduced-motion path and GPUI display clock.
- Group connected details with `pivot` so rotation carries them together. Sample the same surface function for a feature and the mesh beneath it. Check fists at full extension, soles from below, and screen faces turned away. Use the character’s own rhythm and ease toward a held expression as the grip tightens.
- Use Primary on the dyeable parts. Keep face contrast, neutral trim and highlights independent from the user's dye and UI accent. New materials need matching shader and software lighting in `companion.metal` and `render.rs`. Anchor fabric grain in mesh coordinates and filter fine detail with fragment derivatives. Inspect moving folds at actual display size. Keep grid dimensions below 1024 for packed neighbor lookups. Reserve direct vertex colors for nonnegative RGB. Keep the material IDs in sync. The lighting pass uses alpha codes 253 and 254 for mint and amber emission before resolving the final image. Preserve the antialiased transparent boundary.
- Keep Metal submission pipelined for moving frames only. Force a fresh pose after changes of character, palette, resolution or visibility. Still portraits should use synchronous rendering and a bounded cache. Never start another animation loop for settings thumbnails.

## Guide chat

Add an opening line and a personal check-in response in `chat/dialogue.rs`. The cast name identifies the local history file independently of the nickname. Use the existing `Emotion` cues and rig springs for listening, thinking, greeting, curiosity, encouragement and celebration. Keep the resting smile in paused and cached portraits. Check every cue without touching the pickup state. Run `HALL_PASS_CHAT_BENCH=1 HALL_PASS_GUIDE_PAGE_BENCH=1 HALL_PASS_CREW_BENCH=1 bash scripts/smoke.sh ambient` to test with full transcripts.

Give each character a path in `flight.rs`. Test free motion, pickup, release and depth near every edge of the Guide page. Keep the hand, eyes and cloth relative to the moving origin. Map `Pose.speech` to jaw opening, mouth rounding and attention in both rendering paths. Check the silent articulation against the text timing in `chat/ink.rs`. Keep glyph effects on the shared display clock so old messages stay cached. Inspect wrapping and punctuation in a native recording with `HALL_PASS_GUIDE_FPS=36 HALL_PASS_RECORD=guide-chat bash scripts/motion.sh`. Verify that Reduce Motion shows the complete text at once.

## Verify

Run `mkdir -p .build` then `HALL_PASS_SHEET="$PWD/.build/companions.png" cargo test --release --locked --bin hall-pass wisp`. Open the resulting transparent PNG. The order follows the cast declaration, three per row. Compare against the reference at real UI size and adjust the silhouette, face and motion before expanding the roster. Check transparent margins, blink, held, dye and orb poses on both backends when available.

Run `cargo test --release --locked --bin hall-pass movement_envelope -- --ignored` for the longer pose sweep. Test the narrowest pose and the fastest drag in both directions. A scarf or wing may reach its maximum extension between blinks or long after a change of direction.

Run `bash scripts/smoke.sh wisp` and `bash scripts/smoke.sh appearance` sequentially. Inspect the settings and guide captures in the printed directories. Test a narrow window, saved selections across restart, theme changes and Reduce motion. If a new row extends beyond the scroll area, update the click test in `src/ui/smoke/companion.rs` to scroll the card into view. Run `HALL_PASS_CREW_BENCH=1 bash scripts/smoke.sh ambient` in an active unobstructed window. Repeat with `HALL_PASS_GUIDE_PAGE_BENCH=1` to check the larger inline portrait. Check the actual backend and compare scene and texture rates against the reported display interval. For a matched software baseline, set `HALL_PASS_SOFTWARE_GUIDE=1` on the same smoke command. Report CPU cost separately from frame time and distinguish measured draws from display presentation.
