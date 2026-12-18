# Wisp on WebGPU

This is an opt-in experiment for the public homepage and Companions. The live site, GPUI workspace and Mac app are unchanged.

**Decision, December 18, 2026** — Keep the WebGPU version available for visual evaluation. It held roughly 60 guide updates per second at full shading quality on this Mac, but it hasn't earned a rollout on CPU or memory. On Companions alone the median increase in Chrome RSS was 20.9 MiB. The next useful comparison would isolate the overhead of running the planet in WebGL alongside Wisp in WebGPU.

## Where the work goes

- Rust still owns the rig, simulation, expressions, mesh positions and software renderer. The build applies [a small experiment patch](packed/guide.patch) to a temporary copy. A context mismatch stops the build so changes to the real rig are visible.
- [Packed geometry](packed/packed.rs) sends XYZ at full precision. Tags, connectivity, 16-bit indices and embroidery colors are uploaded when the topology changes. The normal and lighting work moves to [WGSL](material.wgsl). At 11,073 vertices this halves the per-pose vertex stream from 265,752 to 132,876 bytes. This is a local transfer, separate from the network payload.
- [vgpu/core](https://vgpu.sh/) manages the WebGPU device, buffers, textures and render bundles. The [renderer](renderer.js) uses native WebGPU interop for indexed draws, depth passes and presentation. The [Studio shader](studio.wgsl) adds a curved horizon reflection, view-dependent glass and brass highlights, eye reflections and velvet sheen. It uses the existing two color and two depth attachments. The coverage filter reuses the contact pass. There are no new scene textures, additional frames of animation or pixel readbacks in the live loop.
- The [worker](worker.js) renders the first pose in software, then uses hardware WebGPU for Wisp. Non-Wisp characters retain their production renderer. Missing, denied, slow or lost devices fall back to WebGL or software. Startup is bounded to two seconds and a late result is discarded. Switching actors releases the old accelerator.
- [Studio](budget.mjs) samples GPU completion every 30 submissions when no previous probe is pending. Three consecutive probes that lag by two or more submissions fade the extra shading back to reference quality over 16 poses. A probe still pending after six more submissions trips fallback. This measures queue pressure, with no claim of bounding driver memory or handling every device failure.
- The [signed-in GPUI workspace](../../web-gpui/README.md) is already a separate application. The public pages can keep native links, text and navigation without making their availability depend on a GPU device. A UI framework change would leave mesh generation and shading costs to solve.

## Measurements

Six paired rounds on each page per candidate. Values below are medians of the production and candidate runs. [All 72 measurements](results.csv) include timing, resource counts, cold bytes, input and draw rates, plus each run's pair number.

| Studio test | Chrome CPU, % of one core | RSS increase from blank, MiB | Wisp updates/s | Earth draws/s | Pointer to pose p95, ms |
|---|---:|---:|---:|---:|---:|
| Home | 30.55 → 31.00 | 292.50 → 298.75 | 59.95 → 59.95 | 59.95 → 59.95 | 17.65 → 17.55 |
| Companions | 27.70 → 29.35 | 243.65 → 264.55 | 60.00 → 59.90 | 60.00 → 59.90 | 17.45 → 17.45 |

Studio added 16,770 compressed response bytes per cold page. All 12 Studio runs kept the enhanced shader enabled. For Home the total CPU range was 28.0–40.3 → 29.0–40.7% and RSS was 217.3–310.9 → 248.8–315.8 MiB. For Companions CPU was 25.1–35.3 → 27.6–35.4% and RSS was 239.9–254.4 → 250.9–274.4 MiB. Studio used less total CPU in two of six Home pairs and one of six Companions pairs. Both CPU and memory ranges overlap. The GPU process alone grew from 54.2 to 68.65 MiB on Companions and was larger in all six pairs.

**Earlier controls** used the same packed mesh before adding Studio shading and the setup timeout. Each had its own simultaneous production baseline. Compare within rows as the Mac's background load varied.

| Control | Page | Chrome CPU, % | RSS increase, MiB | Wisp updates/s | Pose p95, ms |
|---|---|---:|---:|---:|---:|
| WebGPU reference | Home | 34.00 → 35.10 | 288.60 → 302.30 | 59.75 → 59.95 | 17.45 → 17.50 |
| WebGPU reference | Companions | 26.70 → 26.70 | 246.90 → 262.80 | 59.90 → 59.85 | 17.60 → 11.95 |
| Packed WebGL | Home | 35.45 → 37.85 | 293.25 → 293.45 | 59.95 → 59.95 | 17.55 → 17.55 |
| Packed WebGL | Companions | 40.15 → 37.65 | 257.80 → 250.90 | 59.90 → 60.00 | 17.65 → 17.30 |

The WebGPU reference used more total RSS in all 12 pairs. The first Home pair had unusually low readings of 77.3 and 82.1 MiB. It remains in the dataset. Pointer timing is phase-sensitive, so the single lower Companions median does not establish an input advantage.

**Rust pose cost** fell from 469.17 µs (444.72–567.19) to 353.39 µs (328.51–398.17) of thread CPU per pose, about 24.7%. That saves only 0.69 percentage points of one core at 60 Hz. The Node 26.13.1 microbenchmark warms 600 poses and alternates eight 600-pose pairs with simulated pointer motion at 445 px. It excludes the browser, upload and GPU.

The software lighting filter only needs a rolling window of rows. After software startup and the first GPU pose the Wasm linear memory fell from 6.125 to 3.0625 MiB at 480 px and 5.6875 to 2.8125 MiB at 445 px. This is one allocation within the browser. Whole-browser RSS also counts code, graphics resources and other processes.

## Method and limits

- Apple silicon, macOS arm64 (Darwin 27.2), Chrome 159.0.8154.112, hardware Apple Metal adapter. The benchmark used public assets assembled locally. The deployed guide.wasm, guide-worker.js, guide-gl.js and stage.js were byte-identical to the baseline. The public page optimization was at fa3bac5, with unrelated Mac changes through 714d783.
- Two fresh headless Chrome instances per pair, alternating launch order, same 1440 × 900 viewport, normal motion, local HTTP and synthetic signed-out options. After 3.2 s warmup and 180 ms of input, both receive continuous browser mouse events near 60 Hz for four seconds. The harness inspects the active worker and draw counts outside the timed interval. A silent fallback or reduced Studio quality fails the check.
- CPU sums Chrome process CPU time during motion. GPU-process CPU measures host work. RSS sums processes above the blank tab, may count shared pages twice and excludes some device allocations. The paired browsers compete for resources. Guide updates are worker acknowledgements following bitmap presentation. Input p95 ends at the acknowledgement and excludes display scanout. No physical low-end device, battery, long-session or field-traffic conclusions follow.
- In Chrome and Playwright WebKit build 2388, 64 reference poses had zero visible silhouette changes and a worst mean absolute channel difference of 0.0262/255 in visible premultiplied RGBA. Studio intentionally changes shading. Its 64 poses kept the same silhouettes with a worst mean difference of 6.93/255. Chrome also passed 210 mesh comparisons, 48 software pixel comparisons across all six actors, pause/resume, navigation, forced device loss, denied and stalled adapter requests, and a stalled GPU fence. The ten-cycle switch/resize test made 60 character selections and 20 viewport changes. Wasm memory reached 5.5 MiB in cycle two and stayed there through cycle ten.

## Run from the repository root

Use Chrome with hardware WebGPU, Rust with the wasm32-unknown-unknown target, Python 3 and recent Node with threadCpuUsage for the pose benchmark. The first three commands are only needed to prepare a fresh site checkout.

```sh
npm ci
npm ci --prefix website
sh website/sync.sh
npm ci --prefix experiments/wisp-vgpu --ignore-scripts
npm run build --prefix experiments/wisp-vgpu
npm test --prefix experiments/wisp-vgpu
STRESS=1 node experiments/wisp-vgpu/smoke.cjs
node experiments/wisp-vgpu/packed/bench.cjs
sh experiments/wisp-vgpu/benchmark.sh studio 6
sh experiments/wisp-vgpu/benchmark.sh vgpu 6
sh experiments/wisp-vgpu/benchmark.sh packed-gl 6
npm run preview --prefix experiments/wisp-vgpu
```

The preview prints a loopback URL for the enhanced homepage and /companions. Use Ctrl-C to stop it. Build outputs stay under .build/wisp-vgpu. For a contact sheet run `DIFF=1 node experiments/wisp-vgpu/parity.cjs --studio`. The third panel amplifies the channel changes by eight. With Playwright WebKit installed use `WEBKIT=1` for the pose comparison, optionally setting WEBKIT_PATH to the WebKit launcher.
