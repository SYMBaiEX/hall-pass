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
- `rssDelta` estimates the change in summed Chrome process RSS in MiB from an empty tab. Shared pages can be counted multiple times and GPU allocations may be excluded. `heap` measures JavaScript heap usage in MiB. CPU and RSS are noisy and have no fixed thresholds.

## Measuring live animation

Save the assembled baseline before changing the source. Run the comparison on an otherwise quiet machine after rebuilding. The two builds alternate order each round.

```sh
baseline=$(mktemp -d)
cp -R website/public "$baseline/before"
# Apply changes, rebuild, and check both flyover projections.
sh website/sync.sh
node scripts/test-orbit.cjs
COMPARE="$baseline/before" node scripts/benchmark-public.cjs website/public 6
```

Comparison mode visits only the two animated heroes at 1440 × 900. It allows the greeting to finish for 3.2 seconds, then samples four seconds of continuous motion. `drawHz` counts Earth draws and completed worker frames per second. A stopped renderer fails the comparison. Run the standard checks separately for reduced motion, the lesson and download budgets.

### Live hero follow-up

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

The companion orbit uses separate SVG layers so the browser can transform the petals and satellites without recomputing layout. The docked character uses its displayed width with headroom for the greeting animation. The closing Moon warms within 800 pixels of the viewport. After 2.2 seconds away from a live sky, the renderer drops its GPU textures and drawing buffer while keeping the compressed maps for the return trip.

Chrome previously repainted the full 654 × 443 orbit as the two satellites moved. In a 3.7 second trace, isolating the small moving layers reduced the orbit from 222 paints to one. The web guide also releases its previous pixel buffer before allocating the next, so the worker can reuse its ImageData view. The rendering algorithm and simulation rate are unchanged.

The wide Earth camera samples only the central half of the northern hemisphere. For a drawing buffer at least 900 pixels wide with height at most 70% of its width, even the lowest visible point has a normal with y above 0.53. Across the full flight and pointer range, the film's geographic projection and neighboring texture taps stay inside x = 0.25–0.75 and y = 0–0.5. The maximum level of detail is always mip zero at this width. Uploading this region at original resolution reduces the three maps from about 91.3 MiB with mipmaps to 17.1 MiB before driver overhead. This optimization requires a desktop viewport and support for 4096-pixel textures. Other views use the original full maps with mipmaps. Rotation and zoom can expand the view using cached compressed files. Recheck the bounds and pixel comparisons whenever the film camera changes.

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
