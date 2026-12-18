# Public website performance

Run this check at the repository root on macOS or Linux with Chrome installed. Use Node and npm compatible with the website lockfile. The last command starts an ephemeral loopback server and exits nonzero if the performance checks fail.

```sh
npm ci
npm ci --prefix website
sh website/sync.sh
CHECK=1 node scripts/benchmark-public.cjs website/public 3
```

Add `TRACE=1` for the largest local responses per scenario. Omit `CHECK=1` when measuring an earlier build that predates these budgets. Keep the machine and Chrome version fixed.

Each scenario starts a fresh Chrome process and profile. The harness serves gzip-compressed text and Wasm plus original encoded image bodies. It stubs signed-out account options and excludes external network resources. The home journeys also scroll to the Python example, set the turn to 15 degrees, draw and wait for the lesson to settle. With checks enabled the live home journey then returns to the hero and checks that the renderer can resume without another map download.

## Reading the JSON lines

- `ready` measures milliseconds until fonts resolve and, for animated pages, the guide mounts. The live homepage and Companions also wait for the first planet canvas. This is a local interaction milestone. Network round trips, real mobile hardware and field Web Vitals require separate measurements.
- `bytes` counts local response bodies after a 1.2 second settling period. `finalBytes` includes the subsequent interaction. Budgets in the script protect cold loads, including against eager runtime and uncompressed font downloads.
- `idle` and `lesson` use 1.8 second samples. `taskMs` measures main-thread task milliseconds per second. `cpu` estimates Chrome process CPU as a percent of one logical core. `layouts` and `style` count browser layout and style passes. `fps` measures animation frame callbacks, which can exceed the independent shader and guide draw rates.
- `rssDelta` estimates the change in summed Chrome process RSS in MiB from an empty tab. `rendererRSSDelta` and `gpuRSSDelta` show the contributions of the renderers and Chrome’s GPU process to this estimate. Shared pages can be counted multiple times and GPU allocations may be excluded. `heap` measures JavaScript heap usage in MiB. CPU and RSS are noisy and have no fixed thresholds.

## Measuring live animation

Save the assembled baseline before changing the source. Run the comparison on an otherwise quiet machine after rebuilding. The two builds alternate order each round.

```sh
baseline=$(mktemp -d)
cp -R website/public "$baseline/before"
# Apply changes, rebuild, and check both flyover projections.
sh website/sync.sh
node scripts/test-orbit.cjs
node scripts/test-guide-gl.cjs
POINTER=1 CHECK=1 COMPARE="$baseline/before" node scripts/benchmark-public.cjs website/public 6
TOGETHER=1 POINTER=1 CHECK=1 COMPARE="$baseline/before" node scripts/benchmark-public.cjs website/public 6
COMPARE="$baseline/before" node scripts/benchmark-public.cjs website/public 6
```

Comparison mode visits only the two animated heroes at 1440 × 900. It allows the greeting to finish for 3.2 seconds, then samples four seconds of continuous motion. `drawHz` counts Earth draws and completed worker frames per second. A stopped renderer fails the comparison. Run the standard checks separately for reduced motion, the lesson and download budgets.

### Continuous pointer movement at 60 FPS

`POINTER=1` adds trusted mouse input along an ellipse across the guide, ring and surrounding content. Expect about 60 events per second. The `moving` sample replaces `idle` and includes hit testing, hover transitions, simulation and animation. `input.poseP95` measures milliseconds from the latest mouse event consumed by a pose to the worker's canvas update. This excludes presentation and screen scanout. `responses` counts updated poses, since a slower renderer can consume several events per pose. With `CHECK=1`, the new build must draw at least 90% of the available animation callbacks up to 60 Hz.

### Reducing the cost of 60 FPS

Measured against the assembled site at `7ad2e27` in Chrome 159 on macOS. Both versions target 60 FPS. Each row gives medians from six pairs with continuous pointer movement. The first pass alternated order and ran one browser at a time. The `TOGETHER=1` cross-check runs two independent browsers with separate servers and synchronizes the start of the input window after warm-up. This reduces the effect of changing system load but adds competition for the GPU. Compare within each row.

| Run | Page | All Chrome CPU | GPU process CPU | RSS delta MiB | Earth / guide Hz after | Pose p95 ms |
|---|---|---:|---:|---:|---:|---:|
| Alternating | Home | 55.2 → 52.4% | 29.2 → 24.0% | 360 → 307 | 60.0 / 59.9 | 18.2 → 18.4 |
| Alternating | Companions | 57.7 → 56.6% | 31.4 → 26.8% | 296 → 267 | 60.0 / 60.0 | 18.4 → 18.4 |
| Synchronized | Home | 40.4 → 34.6% | 21.2 → 15.8% | 348 → 288 | 60.0 / 60.0 | 17.6 → 17.6 |
| Synchronized | Companions | 39.9 → 35.2% | 21.5 → 17.2% | 280 → 250 | 59.9 / 59.9 | 17.6 → 17.4 |

In the alternating pass, all-process CPU ranged from 26–66% → 37–63% on Home and 38–68% → 50–66% on Companions. Main-thread task time rose from 98 to 105 ms/s and 95 to 98 ms/s respectively. Treat the small differences in CPU from that pass as inconclusive. The old Companions build triggered the layout guard once with six layouts during movement. The new build had zero in all twelve alternating trials. Both pages downloaded about 60 KB less.

In the synchronized pass, CPU fell in all six pairs on each route. The median reduction was 14.4% on Home (ranges 27–52% → 22–45% of one core) and 11.8% on Companions (27–56% → 24–48%). Most of the difference came from lower host CPU time in Chrome's GPU process. Main-thread task time fell from 74 to 67 ms/s on Home and 61 to 49 ms/s on Companions. The median time until both graphics and fonts were ready moved from 219 to 213 ms and 185 to 188 ms, respectively.

RSS above an empty tab was lower in all 24 pairs across both methods. In the synchronized pass, Home ranged from 318–351 → 275–305 MiB and Companions from 272–289 → 241–264 MiB. Both the renderer and the GPU process contributed to the savings. These short, local samples cannot predict field performance or battery life.

The live guide now reuses its vertex storage and uses an inactive color attachment for contact lighting. It releases the full-size software staging surface when the GPU takes over. The trail continues to simulate behind each character, but covered particles no longer require their own composited layer. The orbit animates the opacity of each star together with its shadow so the browser can reuse the filtered pixels. The same animation, hover lift and pointer spring run at their original speeds.

A Chrome trace of the Companions pointer path showed repeated layouts at the corner of the **Try a free lesson** button. Giving the lift a zero-offset starting transform removed all four layout invalidations from the repeated trace. The first candidate had exceeded the five-layout budget. The limit is unchanged.

Chrome and WebKit matched the previous guide pixels exactly across 64 sampled poses. The GPU-to-Rust test covers another 48 comparisons and a forced graphics failure. For Earth, 15 camera and size combinations per browser (900, 1440 and 2560 px) gave a worst mean absolute difference of 0.15 levels out of 255 per RGB channel in the lower 40% of the frame. The new lights crop is re-encoded, so small differences remain around individual city lights.

### Earlier transition from 30 to 60 FPS

These are medians from six alternating pairs of fresh Chrome 159 processes on macOS. The previous site at `658f636` capped the live guide and Earth at 30 Hz. Both tests received about 60 mouse events per second.

| Page | Earth Hz | Guide Hz | Pose p95 ms | Renderer CPU | GPU process CPU | All Chrome CPU | RSS delta MiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Home | 30.1 → 59.8 | 29.9 → 59.9 | 24.0 → 18.0 | 29.3 → 17.6% | 13.8 → 23.1% | 45.7 → 42.9% | 300 → 341 |
| Companions | 30.1 → 60.0 | 29.9 → 59.7 | 25.3 → 18.2 | 27.5 → 18.2% | 13.7 → 25.2% | 43.2 → 46.0% | 254 → 289 |

CPU is a percentage of one logical core. The GPU column measures host CPU time in Chrome's GPU process. Renderer CPU includes the guide worker. Main-thread task time increased from 57 to 79 ms/s on Home and 49 to 76 ms/s on Companions. Cold downloads fell by about 106 KB on both routes. The detailed maps and second GPU context use more memory. Hero readiness moved from 215 to 213 ms on Home and 150 to 154 ms on Companions.

Total CPU varied substantially. The new build ranged from 27 to 59% on Home and 38 to 65% on Companions. Both ranges overlap the previous results. The first four pairs alone showed higher total CPU on both pages. Treat the per-frame efficiency and faster response as the more repeatable findings.

Two separate pairs used a control built from the same previous site with only the Earth and pose caps raised to 60 Hz. Median all-process CPU fell from 61.9 to 43.0% on Home and 58.1 to 29.2% on Companions. One Companions control recorded six layout passes, exceeding the five-pass guard. All candidate runs passed. The control sample is small and does not predict battery life.

### Earlier 30 Hz hero follow-up

Comparison mode also reports `hero.guide` when the worker has painted and the actor is exposed, `hero.earth` when the planet canvas is mounted, and `hero.fonts` when fonts are ready. `hero.ready` takes the last of these three page timestamps. These track DOM readiness, not physical display time. The older `ready` includes the test runner's polling delay. `threadMs`, `scriptMs` and `styleMs` give the renderer main thread's CPU time, script duration and style recalculation duration in milliseconds per second. These overlap.

Chrome 159 on macOS, medians of six alternating pairs per page against `8ff78ff`. Values are before → after. These are fresh local profiles with normal motion at 1440 × 900. Compare within a run because the machine's load and GPU initialization time vary.

| Page | Main-thread tasks (ms/s) | CPU (% of one core) | First guide (ms) | Hero ready (ms) | Runner ready (ms) | Earth / guide (Hz after) |
|---|---:|---:|---:|---:|---:|---:|
| Homepage | 40.3 → 25.0 | 44.6 → 42.3 | 190 → 155 | 229 → 203 | 236 → 212 | 29.9 / 29.9 |
| Companions | 39.0 → 23.5 | 43.9 → 40.6 | 137 → 115 | 181 → 148 | 189 → 157 | 29.9 / 30.0 |

Both pages went from about 120 style recalculations per second to 60, with zero idle layouts and about 60 animation callbacks per second. The added scripts cost about 1.9 KB compressed on each page. Process CPU samples overlap. The earlier 9.1 ms/s homepage increase varied on repeat measurements. Traces showed forced style resolution in both earlier builds.

The guide samples scroll position at scroll events. The hero remeasures its projection on scroll, resize and display scale changes. At rest, the browser animates the guide along a sampled loop of its spring and moves the satellites along the same ellipse. The simulation keeps its velocity for pointer tracking, grabs and scroll flights. Trail particles keep moving behind the actor but skip style writes when completely covered. The rig test checks the opaque center of all six guides. The browser test checks the moving layers, ellipse, pause and handoff to drag.

The guide worker can paint its first hero pose immediately after loading Wasm. Earth map loading overlaps shader compilation, and the renderer waits to query link status until uploads finish. In a separate 12-pair Companions trace, median blocking time in the link check fell from 21.2 to 1.7 ms and first Earth draw from 170 to 148 ms. The browser test holds the shader response until all three Earth map requests start.

### Previous live hero results

Chrome 159 on macOS, medians of five paired runs per page against `a9bba02`. CPU is summed across Chrome processes as a percentage of one logical core. RSS is the additional resident memory above an empty tab.

| Page | CPU % | RSS delta MiB | Main-thread ms/s | Ready ms | Earth draws/s | Guide frames/s |
|---|---:|---:|---:|---:|---:|---:|
| Homepage | 45.5 → 43.0 | 427.5 → 298.3 | 28.6 → 37.7 | 212 → 210 | 30.1 → 29.9 | 30.1 → 29.9 |
| Companions | 42.8 → 41.6 | 392.1 → 239.8 | 24.9 → 24.5 | 143 → 164 | 30.1 → 29.8 | 30.1 → 30.1 |

The memory reduction repeated across all pairs. CPU samples overlapped, and the homepage spent an additional 9.1 ms per second on main-thread tasks in this run. Companions took 21 ms longer to show the first canvas locally. Both routes added less than 1 KB of compressed responses. Animation callbacks stayed near 60 Hz, with zero idle layouts.

All 560 sampled guide frames matched byte for byte across the six companions. At four fixed camera positions in Chrome and WebKit, the maximum Earth difference from the previous build was one level per 8-bit color channel. The browser tests also check a desktop → mobile → desktop resize, pausing, switching characters, the Moon, reduced motion and fallback video.

## Implementation

The website build emits full-size lossless WebP screenshots, preserves canonical social preview PNGs and compresses public Geist font faces to WOFF2. Source artwork, private workspace media and the offline app cache remain unchanged. The local desktop-only build without npm still uses PNGs and TTFs.

The companion orbit uses separate SVG layers so the browser can transform the petals and satellites without recomputing layout. The docked character uses its displayed width with headroom for the greeting animation. The closing Moon warms within 800 pixels of the viewport. Switching planets immediately releases the previous textures, even on direct jumps to the footer. After 2.2 seconds away from a live sky, the renderer also drops its drawing buffer and remaining map textures. Compressed maps stay available for the return trip.

The shared presentation clock carries fractional deadlines on high-refresh displays. It skips missed frames when busy, so the worker never queues stale input. Tilting the ring leaves both satellites on their own compositor timelines. Grabbing or throwing a guide hands the orbit back to the spring. Pausing, hiding the page, opening the film or requesting reduced motion stops the live loops. Each public page uses a single visible sky. The homepage horizon extends through the call to action, and other footers use the same moving lunar projection.

The public guide paints the first frame with Rust and loads the optional WebGL 2 passes in the worker. It keeps drawing while the driver compiles when parallel compilation is available. Rust still advances the same rig and deforms and lights every mesh. Only changes to the ordered mesh layout require new index and material uploads. For Wisp the steady vertex upload is 265,752 bytes per pose. The worker drops back to software on the same simulation if WebGL fails. The signed-in workspace uses the software path. After changing geometry, run `sh scripts/build-web-guide.sh`, rebuild the website and run the guide parity test. It compares 48 poses to the software renderer and forces context loss between two frames.

The wide camera uses x = 0.29–0.73 and y = 0.08–0.44 for terrain and clouds. Lights only contribute on the night side. The lights tile covers x = 0.29–0.642 and y = 0.16–0.44, including the bloom offsets. It stores red and blue in the first two channels for an RG8 upload. Recreate those files with `node scripts/earth-textures.cjs /path/to/maps` using the original JPEGs listed in `orbit/credits.txt`. Their effective full-map widths are 5400 for daylight, 8000 for lights and 6400 for clouds. The nominal cost of the three texture chains, including mipmaps, fell from 41.7 to 23.9 MiB. Actual driver allocations can differ. The live shader selects the mip based on surface projection and blends the edge into the page's background in the same pass. Keep the fade stops in sync with the still in `landing.css`.

Wide views require a CSS viewport at least 800 pixels wide, a drawing buffer at least 900 pixels wide with height at most 70% of its width, and support for 4096-pixel textures. Other views retain the full geographic maps. Rotation can fetch a second set of maps. The renderer caches encoded bytes across return trips and frees decoded bitmaps after uploading them. The maximum Earth buffer is 3,686,400 pixels. Recheck the map bounds at both camera extremes when changing the film projection.

All ten MP4s in `website/films` are 60 FPS. The nine short videos total 21.43 MiB, up from 17.85 MiB. They load on demand. To regenerate the six fallback reels, run `cargo test --release --locked export_guide_reels -- --ignored` on a Mac with FFmpeg. Each three-second cue begins on a keyframe. The ensemble clips come from the original 60 FPS masters via `sh scripts/build-guide-films.sh`. For the quiz preview, use `HALL_PASS_GUIDE_FPS=60 HALL_PASS_RECORD=guide-chat bash scripts/motion.sh` with an active test window. Encode the resulting 1,200 original frames at 60 FPS, 1320 × 890, Lanczos scaling and H.264 CRF 18 for the website.

## Earlier reference run

Chrome 159 on macOS, three fresh profiles per scenario, medians from the local harness. The baseline was the generated site at `5308120`. The middle download figure isolates the performance work on the original design. The remaining comparisons use the final combined site. Values in MB use decimal bytes.

| Scenario | MB before / optimized alone / integrated | Ready ms before → integrated | Main-thread ms/s before → integrated | CPU % before → integrated | RSS delta MiB before → integrated |
|---|---:|---:|---:|---:|---:|
| Home, 1440 px | 3.442 / 2.425 / 2.425 | 347 → 231 | 61 → 45 | 47 → 48 | 408 → 448 |
| Pricing, 390 px | 0.894 / 0.442 / 0.481 | 65 → 71 | 28 → 19 | 23 → 18 | 143 → 118 |
| Mac app, 1440 px | 2.959 / 1.398 / 1.140 | 71 → 73 | 32 → 24 | 22 → 19 | 160 → 165 |
| Reduced motion home, 390 px | 1.929 / 0.912 / 0.912 | 67 → 62 | 9 → 18 | 3 → 5 | 166 → 150 |
| Companions, 1440 px | 2.768 / 2.137 / 2.201 | 283 → 105 | 43 → 38 | 43 → 46 | 376 → 404 |
| Completed lesson on the live homepage | — | — | 105 → 29 | 30 → 21 | 403 → 424 |

All four animated routes dropped from 110–220 layout passes per idle sample to zero. The frame callback rate stayed near 60 Hz. The generated screenshot directory shrank from 5.88 to 3.44 MB. The whole public build, including the study runtime and launch film, went from 108.25 to 106.18 MB.

Cold downloads improved in all five scenarios. Pricing and Mac readiness took about 6 and 2 ms longer locally. The live hero and companion pages used more process memory, and the reduced-motion page used more main-thread time. These results do not establish a general CPU or RAM reduction. The asset checks in `server/marketing.test.js` run with the website tests. Run the browser harness separately to measure rendering and interaction costs.

### One WebGPU device for the public guide and sky

We compared the assembled production renderer (`fa3bac5`, unchanged through `714d783`) with the shared-device renderer in Chrome 159 on macOS. The baseline worker, Wasm, stage, sky controller, GL renderer and shaders matched the files served at hallpasslabs.com. Both local builds use the same assets, 1440 × 900 viewport, trusted mouse input, warm-up and four-second sampling interval. Each cell shows the median of six synchronized pairs. Fresh browsers alternate launch order. CPU is percent of one logical core across Chrome processes. Memory is summed process RSS above an empty tab in MiB, which can count shared memory more than once.

| Scene | Page | CPU | Memory | Planet and guide Hz | Input to pose p95 ms | Worker round trip p95 ms |
|---|---|---:|---:|---:|---:|---:|
| Earth | Home | 39.45 → 37.40 | 295.95 → 267.35 | 59.8 → 59.6 | 17.75 → 17.55 | 1.70 → 1.45 |
| Earth | Companions | 43.40 → 39.45 | 250.05 → 229.30 | 59.8 → 59.7 | 18.10 → 14.70 | 2.40 → 2.15 |
| Moon | Home | 50.20 → 44.05 | 285.20 → 268.05 | 59.8 → 59.8 | 18.00 → 17.55 | 3.45 → 2.60 |
| Moon | Companions | 44.80 → 42.30 | 260.90 → 249.65 | 59.7 → 59.7 | 17.90 → 17.95 | 2.35 → 2.05 |

The first Wisp pose arrived 43 ms earlier on Home and 73 ms earlier on Companions. Time to both live graphics and fonts rose from 201 to 236 ms and from 180 to 186 ms. The sky keeps its still visible through first submission. Hero response bodies grew by roughly 9 KB compressed. Home main-thread task time was mixed at 75.2 → 76.9 ms/s, lower in three pairs. Wisp's Wasm memory fell from 6.125 to 3.063 MiB on Home and 5.688 to 2.813 MiB on Companions.

The worker reuses the static mesh and sends half as many dynamic vertex bytes. Uploading native-detail textures in 128-row strips lets the browser recycle temporary storage. A direct canvas avoids copying the guide through a bitmap every frame. The sky and guide tests compare actual pixels against the former renderer. The enhanced Wisp materials intentionally change highlights and cloth lighting. The reference mode checks the geometry and color independently.

To reproduce, save the earlier assembled tree as `$baseline/before` as above. Use hardware Chrome for the shared tests. Set `WEBKIT=1` for a second engine in the two GPU pixel tests.

```sh
export PRODUCTION_GUIDE="$baseline/before/orbit/guide.wasm"
node scripts/test-guide-packed.cjs
node scripts/bench-guide-poses.cjs
node --test scripts/test-frame-budget.mjs
node scripts/test-guide-gpu.cjs
node scripts/test-sky-gpu.cjs
node scripts/test-shared-orbit.cjs
for moon in 0 1; do
  SHARED=1 MOON=$moon TOGETHER=1 POINTER=1 CHECK=1 COMPARE="$baseline/before" \
    node scripts/benchmark-public.cjs website/public 6
done
```

The shared check fails if a fallback draws the scene, Wisp drops enhanced shading, or the visible planet and Wisp fail to share submissions. `workerP95` times the pose message through acknowledgment. `poseP95` also includes waiting for the next frame, which varies with input timing. Neither includes screen scanout. These local measurements cannot predict throughput or battery use on every device.
