# The F-UI0 record — the nine-floor Bevy world

Measured 2026-12-02 for #1283 (part P1, `bevy/world`) on the reference M4 Pro against the
artifact of bevy run [46927895265](https://github.com/nonagenticai/conveyor/actions/runs/46927895265)
(`bevy/world@87be3c46e`), in headed Chrome (`channel: chrome`) under the machine-wide browser
lease: **ANGLE Metal Renderer: Apple M4 Pro, WebGL2, no WebGPU**. Each run was a fresh browser
and context with the HTTP cache disabled (`Network.setCacheDisabled`); the host pre-compressed
the wasm and glue, as a real host serves them.

The subject is the reference scene: floor O1 of the nine-floor building (16 rooms), the
third-person world, and the room work sheet; the heap row exercises 20 floor changes
(ten PageDown/PageUp pairs, ending on O1).

## Artifact

| Item | Value |
|---|---|
| wasm (raw) | 49,942,430 B |
| glue `walk_game.js` | 103,242 B |
| wasm gzip (CI `gzip -9`) | 10,462,848 B |
| transfer measured (gzip wasm + glue) | 10,438,752 B |

The prune that produced it, measured in this order: the LLVM **name section** was 50,523,518 B
of the 100,465,953 B artifact — `scripts/ci/strip-wasm.py` removes it after `wasm-bindgen`
(idempotent; no index changes). The camera now sets `Tonemapping::None`, so `tonemapping_luts`
with its ktx2/zstd backends leave the build; `bevy_state`, `bevy_scene`,
`bevy_camera_controller` and `png` were probe-set features the part never used. The artifact
went **14.52 MB → 10.46 MB gzip**.

## Protocol

`crates/walk-game/e2e/fui0.mjs`, one run per browser-lease session so the lease never lapses
mid-measurement:

```bash
FUI0_RUNS=1 FUI0_OUT=/tmp/fui0-results.json node fui0.mjs     # × 5
FUI0_SUMMARIZE=1 FUI0_OUT=/tmp/fui0-results.json node fui0.mjs
```

- five cold runs; median with min–max
- 4× CPU throttling (`Emulation.setCPUThrottlingRate`) and Slow 4G (1.6 Mbps down / 750 kbps
  up / 150 ms RTT) for the load metrics only
- steady frames measured unthrottled for 10 s after the load, against the vsync basis the ADR
  names
- heap read through `performance.memory.usedJSHeapSize` with `--enable-precise-memory-info`
  after a five-minute soak and after 20 floor changes
- the runs were clean: 0 console errors each, adapter logged each

## Results

| Run | cold load → first interactive (ms) | bytes gzip | requests | p50 (ms) | p95 (ms) | long tasks | soak heap (MB) | soak ratio | 20-change heap (MB) | 20-change ratio |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 51 980.7 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.04 | 1.178 | 11.83 | 1.158 |
| 2 | 51 666.8 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.11 | 1.185 | 11.91 | 1.165 |
| 3 | 51 673.3 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.00 | 1.174 | 12.56 | 1.229 |
| 4 | 51 654.4 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.10 | 1.184 | 11.88 | 1.163 |
| 5 | 51 657.3 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.16 | 1.190 | 11.96 | 1.170 |

| Metric | Median (min–max) | Pre-registered ceiling (ADR 0026) | Verdict |
|---|---|---|---|
| wasm + glue bytes, gzip | 10 438 752 B | ≤ 6 291 456 B (6.0 MB) | **MISS** (1.66×) |
| request count | 2 (2–2) | ≤ 6 | PASS |
| cold load → first interactive | 51 666.8 ms (51 654.4–51 980.7) | ≤ 4 000 ms | **MISS** (12.9×) |
| steady frame p50 | 16.7 ms (16.7–16.7) | ≤ 16.9 ms | PASS (vsync-capped) |
| steady frame p95 | 16.7 ms (16.7–16.7) | ≤ 33 ms | PASS |
| long tasks after the first frames | 0 (0–0) | 0 | PASS |
| heap after 5 minutes | 1.184× first-load (1.174–1.190) | ≤ 1.5× | PASS |
| heap after 20 floor changes | 1.165× first-load (1.158–1.229) | ≤ 1.5× | PASS |
| browser requirement | WebGL2 (ANGLE Metal); no WebGPU | record | recorded |
| CI release build + bindgen | cold 4 min 12 s; warm 65 s (native 37–48 s) | ≤ 40 min cold; ≤ 10 min cached | PASS |

## The Go/No-Go

**Two gate rows miss, so under ADR 0026's pre-registered rule the verdict is No-Go: the JS
client stays and the Bevy build stops.** The engine itself did not miss: every runtime row
passes — frames are vsync-capped at 16.7 ms, long tasks are zero, the heap is 1.18×/1.17× after
five minutes and 20 floor changes (the per-floor load/unload frees; no measurable leak), and the
artifact is two requests.

Both misses are transfer size, and the two ceilings cannot both hold for any non-trivial wasm:
at Slow 4G (1.6 Mbps ≈ 200 KB/s) the 6.0 MB byte ceiling alone implies a **≥ 30 s** cold load,
7.5× the 4 000 ms row (even read at a 4 Mbps "Slow 4G", 6 MB is 12 s — still 3× the row); a
build that meets 4 000 ms would have to be ≈ 0.8 MB. The measured 10.44 MB gives the measured
51.7 s. The ADR's basis text ("the wasm is a lazy asset, never in the sign-in path") and its
4 s row were written independently of its byte ceiling.

Consequently, this record does not decide the programme: it decides the pre-registered rule.
Either the rule stands (No-Go; the JS client stays) or change control re-baselines the two
transfer gates to a wasm reality — e.g. bytes ≤ 12 MB and cold load ≤ 60 s on Slow 4G, with the
wasm lazy and outside the sign-in path — in which case this exact build passes every row as
measured. Both the measured numbers and the inconsistency are recorded here so that decision is
made with them, not around them.
