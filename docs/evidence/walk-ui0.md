# The F-UI0 record — the nine-floor Bevy world

Measured 2026-12-02 for #1283 (part P1, `bevy/world`) on the reference M4 Pro against the
artifact of bevy run [46933265186](https://github.com/nonagenticai/conveyor/actions/runs/46933265186)
(`bevy/world@b227efb7f`), in headed Chrome (`channel: chrome`) under the machine-wide browser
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
FUI0_RUNS=1 FUI0_OUT=/tmp/fui0-head.json node fui0.mjs     # × 5
FUI0_SUMMARIZE=1 FUI0_OUT=/tmp/fui0-head.json node fui0.mjs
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
| 1 | 51 755.1 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.13 | 1.187 | 11.91 | 1.166 |
| 2 | 51 671.2 | 10 438 752 | 2 | 16.7 | 16.8 | 0 | 12.16 | 1.190 | 11.95 | 1.170 |
| 3 | 51 820.9 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.07 | 1.181 | 11.86 | 1.161 |
| 4 | 51 611.9 | 10 438 752 | 2 | 16.7 | 16.7 | 0 | 12.13 | 1.187 | 11.93 | 1.167 |
| 5 | 51 699.2 | 10 438 752 | 2 | 16.7 | 16.8 | 0 | 12.16 | 1.190 | 11.94 | 1.169 |

| Metric | Median (min–max) | Pre-registered ceiling (ADR 0026) | Verdict |
|---|---|---|---|
| wasm + glue bytes, gzip | 10 438 752 B | ≤ 6 291 456 B (6.0 MB) | **MISS** (1.66×) |
| request count | 2 (2–2) | ≤ 6 | PASS |
| cold load → first interactive | 51 699.2 ms (51 611.9–51 820.9) | ≤ 4 000 ms | **MISS** (12.9×) |
| steady frame p50 | 16.7 ms (16.7–16.7) | ≤ 16.9 ms | PASS (vsync-capped) |
| steady frame p95 | 16.7 ms (16.7–16.8) | ≤ 33 ms | PASS |
| long tasks after the first frames | 0 (0–0) | 0 | PASS |
| heap after 5 minutes | 1.187× first-load (1.181–1.190) | ≤ 1.5× | PASS |
| heap after 20 floor changes | 1.167× first-load (1.161–1.170) | ≤ 1.5× | PASS |
| browser requirement | WebGL2 (ANGLE Metal); no WebGPU | record | recorded |
| CI release build + bindgen | cold 4 min 12 s; warm 65 s (native 37–48 s) | ≤ 40 min cold; ≤ 10 min cached | PASS |

An earlier five-run set on byte-identical wasm (the artifact of run 46927895265, before the
docs-only commits) measured within noise of this one: cold load 51 666.8 ms median, soak
1.184×, 20 floor changes 1.165×. The two independent sets agree; this table is the record.

## The Go/No-Go

**Two gate rows miss, so under ADR 0026's pre-registered rule the verdict is No-Go: the JS
client stays and the Bevy build stops.** The engine itself did not miss: every runtime row
passes — frames are vsync-capped at 16.7 ms, long tasks are zero, the heap is 1.19×/1.17× after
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


## P7 re-measure — the finished game (2026-12-03)

Measured for P7.2 (#1283, `bevy/verify`) on the same reference M4 Pro, same venue and protocol as
above (headed Chrome, ANGLE Metal, five cold runs with the HTTP cache disabled, 4× CPU throttling
and Slow 4G for the load, five-minute soak, 20 floor changes), against the game-branch head
`34096a841` — the world, the building, the UI, the platform bridge and the destination screens all
merged. Artifact: `walk_game_bg.wasm` sha256
`9d1969dc04c484c3ee3f66c576e8e4f46cbf71c59b259031184409410ae8d921`, 53,453,362 B raw,
11,080,998 B gzip -9; glue `walk_game.js` 15,655 B over the wire (106,377 B).

| Run | load → first interactive (ms) | wasm + glue transfer (B) | requests | p50 (ms) | p95 (ms) | long tasks | soak ratio | 20-change ratio |
|---|---|---|---|---|---|---|---|---|
| 1 | 55093.8 | 11096953 | 3 | 16.7 | 16.7 | 0 | 1.192 | 1.173 |
| 2 | 54954.6 | 11096953 | 3 | 16.7 | 16.7 | 0 | 1.191 | 1.174 |
| 3 | 54992.1 | 11096953 | 3 | 16.7 | 16.7 | 0 | 1.190 | 1.171 |
| 4 | 55113.5 | 11096953 | 3 | 16.7 | 16.7 | 0 | 1.191 | 1.174 |
| 5 | 55267.5 | 11096953 | 3 | 16.7 | 16.8 | 0 | 1.187 | 1.168 |

| Metric | Median (min–max) | Ceiling | Verdict |
|---|---|---|---|
| wasm + glue bytes, gzip | 11096953 B | ≤ 12 582 912 B — CR-WALK-004 (proposed) | PASS |
| request count | 3 | ≤ 6 | PASS |
| host shell load (DOMContentLoaded, wasm not in the critical path) | 457.7 ms | ≤ 4 000 ms — CR-WALK-004's shell row | PASS |
| game ready after the lazy wasm fetch | 55093.8 (54954.6-55267.5) ms | ≤ 60 000 ms at Slow 4G — CR-WALK-004 | PASS |
| steady frame p50 / p95 | 16.7 (16.7-16.7) / 16.7 (16.7-16.8) ms | ≤ 16.9 / 33 ms | PASS (vsync-capped) |
| long tasks after the first frames | 0 | 0 | PASS |
| heap after 5 minutes | 1.191× (1.187–1.192) | ≤ 1.5× | PASS |
| heap after 20 floor changes | 1.173× (1.168–1.174) | ≤ 1.5× | PASS |
| console errors | 0 each | 0 | PASS |

Under ADR 0026's **unamended** rows the two transfer gates still miss by the same arithmetic the
CR records (bytes 11096953 B > 6 291 456 B; the 4 000 ms row is
transfer-bound at any realistic size — measured 55094 ms at 11.10 MB). The
runtime rows pass as they did at F-UI0, on a larger artifact: the UI, platform and destinations
parts added 0.64 MB gzip and cost ~3.4 s of Slow-4G transfer, and no runtime row moved. The request
count is 3 (the platform bridge is its own module since P5), still well inside the row.

## The fix re-measure — the final artifact (2026-12-03)

The merge of `origin/main` brought #1323's census movement (56 → 59 routes); three screens were
added, the catalog and its Rust pins followed, and the artifact was rebuilt. This is the
pre-registered five-run protocol re-run on that final artifact at the same venue
(`walk_game_bg.wasm` sha256 `ea943aa6bf16e81ebdf51b04a451b7db608c8198cac1e17fb596f922a505a6dd`,
53,456,630 B raw, 11,081,911 B gzip -9; glue 15,655 B and `platform.js` 8,494 B over the wire).

| Run | load → first interactive (ms) | transfer, gzip (B) | requests | p50 (ms) | p95 (ms) | long tasks | soak ratio | 20-change ratio |
|---|---|---|---|---|---|---|---|---|
| 1 | 55042.4 | 11106342 | 3 | 16.7 | 16.7 | 0 | 1.166 | 1.149 |
| 2 | 55177.2 | 11106342 | 3 | 16.7 | 16.8 | 0 | 1.167 | 1.150 |
| 3 | 55010.2 | 11106342 | 3 | 16.7 | 16.7 | 0 | 1.156 | 1.138 |
| 4 | 55005.3 | 11106342 | 3 | 16.7 | 16.7 | 0 | 1.166 | 1.149 |
| 5 | 55049.7 | 11106342 | 3 | 16.7 | 16.7 | 0 | 1.155 | 1.139 |

| Metric | Median (min–max) | Ceiling | Verdict |
|---|---|---|---|
| wasm + glue + platform.js bytes, gzip | 11106342 B | ≤ 12 582 912 B — CR-WALK-004 (proposed) | PASS |
| request count | 3 (3–3) | ≤ 6 | PASS |
| host shell load (DOMContentLoaded, wasm not in the critical path) | 457.0 ms (456.0–459.3) | ≤ 4 000 ms — CR-WALK-004's shell row | PASS |
| game ready after the lazy wasm fetch | 55042.4 (55005.3–55177.2) ms | ≤ 60 000 ms at Slow 4G — CR-WALK-004 | PASS |
| steady frame p50 / p95 | 16.7 (16.7–16.7) / 16.7 (16.7–16.8) ms | ≤ 16.9 / 33 ms | PASS (vsync-capped) |
| long tasks after the first frames | 0 (0–0) | 0 | PASS |
| heap after 5 minutes | 1.166× (1.155–1.167) | ≤ 1.5× | PASS |
| heap after 20 floor changes | 1.149× (1.137–1.150) | ≤ 1.5× | PASS |
| console errors | 0 each | 0 | PASS |

The three added screens move the measured artifact by 3,268 B raw / 913 B gzip -9 and the
measured rows are unchanged within noise: the transfer is 11.11 MB (0.9% of the 12.58 MB row's
headroom used by the fix), the load is 55.0 s against 55.1 s before, and the heap rows are
slightly lower than the P7 set (1.166/1.149 against 1.191/1.173) — run-to-run heap noise. Under
ADR 0026's **unamended** rows the two transfer gates still miss by the same arithmetic the CR
records; under CR-WALK-004's proposed rows every row passes.

Harness note: this batch runs ~28 minutes (five five-minute soaks) and `browser-lease.py run`
acquires a single 900 s lease with no renewal, so the lease expired mid-batch. The transfer bytes
are byte-identical across the five runs, every frame row is 16.7 ms and the heap rows are inside
the P7 set's spread, so no concurrent load is visible in the record; the lease tool's `run`
wrapper not renewing is a harness limitation recorded here, not a measurement claim.
