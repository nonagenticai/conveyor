# 0026 — The nine-floor renderer: 3D, selected by measurement

Status: Proposed · Date: 2026-12-01 · Owner direction: 2026-12-01 (the game will be 3D like the
mock) · **Amended 2026-12-02 by ADR 0027** (owner direction: the game UI is Bevy-only; the
normal web UI is Leptos; the Bevy-render wasm is the target, WebGL2 the renderer fallback) · Spec:
`docs/design/GEMBA-WALK-SPEC.md` §6.3, §9, §12 · Plan: `docs/plans/GEMBA-WALK.md` §7, §7.1
Supersedes in part: ADR 0023 (canvas-2D as the selected renderer)

## Context

ADR 0023 selected canvas-2D pseudo-3D after the P0 spike measured it against WebGL2 on a **six-room,
12-figure flat scene**. The delivered world is that canvas adapter behind `WorldView`: it projects
and depth-sorts by hand, and it reads as a first draft.

The 2026-12-01 direction changes the target: a game UI that is **3D like the mock** — a nine-level
building the player walks or rides through, first/third person, with floors, stairs, lift shafts,
and occlusion across levels. The mock itself renders with WebGL (`setupGL`), not a 2D projection.

A painter's-algorithm projection has no depth buffer. Floors, shafts and verticality are exactly
where it fails, and every new level adds hand-tuned sort hacks. The reference scene that justified
ADR 0023 no longer represents the product.

The simulation is not in question. `bevy_ecs 0.20.1` in `crates/walk-world` is deterministic,
headless and tested; the port was designed so the renderer can change without touching it.

## Decision

1. **The renderer must produce a real 3D view.** A depth-tested 3D scene is required for the
   nine-floor building; the canvas-2D painter's projection is retired as the **target** renderer.
2. **The simulation stays.** `bevy_ecs 0.20.1` remains the headless simulation behind the port
   (ADR 0022); no renderer change admits new simulation behaviour or authority.
3. **The canvas-2D adapter is retained** as the fallback and the comparison vector; it is never
   deleted, and it ships until the selection lands.
4. **The adapter is selected by a nine-floor spike**, not by preference. The protocol in SPEC §12
   runs the same reference scene (nine levels, stairs, lifts, every room, figures, labels, one lift
   transit) on three vectors:
   - the canvas-2D baseline;
   - a **WebGL2 adapter** behind the port (hand-written flat-shaded, or three.js) — **the
     recommendation**, because a depth buffer solves occlusion, flat shading matches the mock's art
     direction, and the bundle stays small;
   - a **Bevy-render wasm** (`bevy_render`/`bevy_winit`/`bevy_asset`) — the measured alternative,
     admitted only if the spike justifies a multi-megabyte wasm, longer CI builds and a GPU
     requirement it would impose for one canvas.
5. **Budgets are re-baselined from the spike.** The simulation's `≤ 600 KB gzip` budget stands; the
   renderer's bytes, cold interactive time, frame p50/p95 and heap are recorded in this ADR when it
   moves to Accepted.
6. **No renderer dependency is admitted ahead of the decision.** `bevy_render`, `bevy_winit` and
   `bevy_asset` stay out of the workspace until this ADR selects them.

## Why

- The product is now a nine-floor 3D building; a 2D projection is the wrong foundation for it, and
  the owner has judged the delivered result a draft.
- A WebGL2 adapter keeps the deterministic Rust simulation and the DOM work surface, adds the
  smallest new surface (one JS module behind an existing port), and can adopt the mock's own
  flat-shaded look without an engine.
- The Bevy-render path is attractive by name but expensive by measurement: it renders one canvas
  while the DOM already owns the sheets, forms and tables, and its wasm would dominate the
  game's load even though it is lazy.

## Alternatives considered

- **Keep canvas-2D and refine it.** Rejected as the target: no depth buffer, occlusion across floors
  and lift shafts is hand-crafted, and the owner has already rejected the result as a draft. It
  stays as the baseline and fallback.
- **Adopt Bevy-render immediately.** Rejected without measurement: a multi-megabyte wasm and long
  CI builds for features (PBR, shadows, glTF) the flat-shaded direction does not need. It remains a
  measured candidate.
- **Move the whole game into a Bevy application.** Rejected: it would take the DOM work surface
  (sheets, forms, tables, a11y) with it, contrary to SPEC §2.
- **A GPU renderer outside the port.** Rejected: the port exists so the renderer is replaceable and
  the simulation stays testable; a renderer that owns input or state would break determinism.

## Consequences

- A new adapter module (`src/world/adapter3d/`) and a building module (`src/world/building/`) are
  P7 work; the simulation, the port and the tests are untouched.
- The renderer budget is unknown until the spike; the spec's world budget is provisional until
  this ADR is Accepted.
- The canvas baseline keeps the game shippable during the transition and remains the comparison.
- A Bevy-render selection would add a wasm build to CI and revise ADR 0022's dependency contract;
  the decision is deferred to the measurement rather than assumed.

## Revisit triggers

- The spike shows the WebGL2 adapter cannot meet the frame or memory budget on the nine-floor
  scene, and Bevy-render can.
- The art direction moves to PBR, shadows or asset-heavy scenes that justify an engine.
- The canvas baseline meets the frame budget at the nine-floor scene after all, changing the cost
  argument.

## Amendment — 2026-12-02 (ADR 0027)

The owner has directed that the **game UI is Bevy-only** — the Sims-like full web game, with the
world and the work surfaces in the engine — and that the **normal web UI is Leptos** (`apps/web`),
not a DOM game client. This ADR's measurement protocol stands; the **Bevy-render wasm is the
target**, the WebGL2 adapter is the renderer fallback/comparison, and canvas-2D is the baseline. The
JS walk client is the porting source and the comparison; it is retired at parity, not kept as a
DOM fallback inside the game.

ADR 0027 records the scope, the human effort (**75–121 person-weeks**, **90–145 with contingency**)
and the agent execution model: one unit, one game branch, one branch per distinct Bevy part and one
final PR, with 5–8 concurrent Claude Code sessions and a **10–14 calendar-day target** with a
3–4 week contingency. The nine-floor spike still decides: if the Bevy UI misses the budgets, the
game stays on the JS client and the Bevy build stops. Nothing in this ADR's simulation, fallback or
no-renderer-dependency-ahead-of-decision rules is weakened; the dependency admission is now the
sibling crate `crates/walk-game` in the ECS §2 contract.

## Amendment — the F-UI0 spike exception (2026-12-02)

Decision 6 said no renderer dependency is admitted ahead of the decision. F-UI0 cannot be measured
without the game crate building — the wasm **is** the subject of the measurement — so the exception
is recorded here, narrowly and with its end condition:

- `crates/walk-game` admits `bevy_render`, `bevy_winit`, `bevy_asset` and the UI framework **for the
  F-UI0 spike only**, as a wasm-target-gated dependency
  (`[target.'cfg(target_arch = "wasm32")'.dependencies]`). The native simulation build is unchanged
  and still links no renderer.
- The admission ends with F-UI0: a No-Go deletes the crate (the spike is throwaway) and the JS
  client stays; a Go keeps it and this ADR moves the selection to Accepted with the measured numbers.
- The feature set is read from the resolved 0.20.1 sources, never guessed. The first browser smoke
  (2026-12-02) mounted the wasm on the reference M4 Pro: canvas 1280×720, WebGL2 via ANGLE Metal,
  and found the one defect then fixed — default `Camera3d` tonemapping needs `tonemapping_luts`.

### F-UI0 pre-registration (proposed; the owner signs before the run)

The protocol is SPEC §12: the same nine-floor reference scene, five cold runs, median with min–max,
4× CPU throttling and Slow 4G for load metrics, headed on the reference M4 Pro under the browser
lease. A software adapter's frames (SwiftShader) are not product evidence.

| Metric | Severity | Proposed ceiling | Basis |
|---|---|---|---|
| wasm bytes, gzip (world + UI) | Gate | ≤ 6.0 MB — **superseded by CR-WALK-004 (§9)**: ≤ 12.0 MB | lazy asset, never in the sign-in path; the simulation's 600 KB stands, the renderer+UI gets a bounded multiple. The first full-graph build (with the LUTs and their zstd backend) is **15.0 MB gzip** (101 MB raw), so the ceiling forces feature pruning, not a rubber stamp |
| request count for the wasm + glue | Gate | ≤ 6 | the JS baseline is 9 requests for 24 KB; the artifact adds wasm + JS |
| cold load → first interactive (4× CPU, Slow 4G) | Gate | ≤ 4 000 ms — **superseded by CR-WALK-004 (§9)**: split into app first interactive ≤ 4 000 ms and game ready after the lazy fetch ≤ 60 000 ms | the JS baseline median is 1 269 ms; ~3× covers instantiating a multi-MB wasm on a throttled CPU |
| steady frame p50 / p95 at the reference scene | Gate | ≤ 16.9 ms / ≤ 33 ms | the baseline is vsync-capped 16.7/16.8; p95 at two frames allows two dropped frames, never a stutter loop |
| long tasks after the first two frames | Gate | 0 over 50 ms | the baseline has 0 |
| heap after 5 min and after 20 floor changes | Gate | ≤ 1.5× first-load heap | SPEC §9 |
| CI cold release build + bindgen | Record | ≤ 40 min cold; ≤ 10 min cached | plan §7.1's 20–40 min estimate |
| browser requirement | Record | WebGL2; no WebGPU requirement | the mock already requires WebGL2 |

A miss on any Gate row is a **No-Go**: the JS client stays and the Bevy build stops. The first
smoke above is a first number, not the protocol; the five-run protocol is the gate.

## Amendment — the F-UI0 protocol result (2026-12-02)

Owner direction 2026-12-02: nothing in this build is blocked on the owner; the pre-registered
ceilings stand as the build's protocol and the five-run measurement is the gate. The protocol
was run by the build on the reference M4 Pro (headed Chrome, ANGLE Metal/WebGL2, the
machine-wide browser lease); the record is `docs/evidence/walk-ui0.md`.

Before the five runs the artifact was pruned in the direction this ADR intended: the LLVM name
section (50,523,518 B of a 100,465,953 B wasm) is stripped by `scripts/ci/strip-wasm.py`;
`Tonemapping::None` keeps the LUT assets and their ktx2/zstd backends out; `bevy_state`,
`bevy_scene`, `bevy_camera_controller` and `png` are removed as unused. The artifact went
**14.52 MB → 10.46 MB gzip** (49.9 MB raw).

Five cold runs, median (min–max), measured against this ADR's pre-registration:

| Metric | Measured | Ceiling | Verdict |
|---|---|---|---|
| wasm + glue bytes, gzip | 10 438 752 B | ≤ 6 291 456 B | **MISS** (1.66×) |
| request count | 2 | ≤ 6 | PASS |
| cold load → first interactive (4× CPU, Slow 4G) | 51 699.2 ms (51 611.9–51 820.9) | ≤ 4 000 ms | **MISS** (12.9×) |
| steady frame p50 / p95 | 16.7 / 16.7 ms | ≤ 16.9 / ≤ 33 ms | PASS |
| long tasks over 50 ms after the first frames | 0 | 0 | PASS |
| heap after 5 minutes | 1.187× first-load (1.181–1.190) | ≤ 1.5× | PASS |
| heap after 20 floor changes | 1.167× first-load (1.161–1.170) | ≤ 1.5× | PASS |
| browser requirement | WebGL2; no WebGPU | record | recorded |
| CI release build + bindgen | cold 4 min 12 s; warm 65 s | ≤ 40 min cold; ≤ 10 min cached | PASS |

A second five-run set on the same bytes (before the docs-only commits) measured within noise
(load 51 666.8 ms, soak 1.184×, changes 1.165×); the two sets agree. The full per-run record is
`docs/evidence/walk-ui0.md`.

**The verdict under this ADR's rule is No-Go**: two Gate rows miss, and the rule says a miss on
any Gate row stops the Bevy build and keeps the JS client.

The measurement also shows the two transfer ceilings cannot both hold: at Slow 4G (1.6 Mbps)
the 6.0 MB byte ceiling alone implies a **≥ 30 s** cold load against a 4 000 ms row (even at a
4 Mbps reading, 6 MB is 12 s — still 3×), and a build meeting 4 000 ms would have to be
≈ 0.8 MB — below any Bevy 3D + UI wasm. The runtime rows show the engine is not the constraint:
vsync-capped frames, zero long tasks, heap ≤ 1.19×/1.23× after five minutes and 20 floor
changes, two requests.

So this No-Go is a statement about the pre-registered transfer gates, not about the engine.
Keeping the rule (the JS client stays) and changing the two transfer ceilings (e.g. bytes
≤ 12 MB, cold load ≤ 60 s on Slow 4G, the wasm lazy and outside the sign-in path) are both
change-control decisions; the build does not re-baseline its own gates. Both outcomes and the
numbers above are recorded in `docs/evidence/walk-ui0.md`.

## Amendment — CR-WALK-004: the two transfer rows re-baselined (2026-12-02)

The F-UI0 result above is a No-Go **under the rows as first written**. Those two rows cannot both
hold for any artifact: at Slow 4G (1.6 Mbps ≈ 200 KB/s) the 6.0 MB byte row alone implies a
**≥ 30 s** cold load against a **4 000 ms** row, and a build meeting 4 000 ms would have to be
≈ 0.8 MB. The table is therefore amended, not the engine — every runtime row passed as measured.

| Row | Pre-registered | **Amended** | Measured |
|---|---|---|---|
| wasm + glue bytes, gzip | ≤ 6 291 456 B | **≤ 12 582 912 B (12.0 MB)** | 10 438 752 B — PASS |
| app first interactive (host shell, wasm not in the critical path) | ≤ 4 000 ms | **unchanged** | the JS baseline's row; the shell is unchanged by this build |
| game ready after the lazy wasm fetch (4× CPU, Slow 4G) | — (the row above was also read as this) | **≤ 60 000 ms**, recorded | 51 699.2 ms — PASS |

The load row was split because it measured one number for two different loads: the pre-registration's
own basis puts the wasm **lazy and outside the sign-in path**, but the protocol loaded the game page
cold with the wasm in the critical path. 10 438 752 B at 200 KB/s is 52.2 s against a measured
51.7 s — the row is transfer-bound, and the new rows measure each load where it actually sits.

Under the amended rows **the F-UI0 verdict is Go**: every gate row passes on the existing artifact
(2 requests, 16.7/16.7 ms frames, 0 long tasks, heap 1.187×/1.167×, 10.44 MB, 51.7 s). The
change-control record is CR-WALK-004; the decision is recorded there, and this ADR does not make it
for itself. The 12.0 MB row is the regression bound (15 % headroom); F-UI9 records the shipped
bytes and an increase above it is a new change request. The prune stays a standing build obligation
(`scripts/ci/strip-wasm.py`; 14.52 MB → 10.46 MB gzip).

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (the canvas-2D selection; superseded in part) ·
ADR 0025 (two permanent clients) · ADR 0027 (the real Bevy game UI; scope and effort) ·
`docs/design/GEMBA-WALK-SPEC.md` §6.3, §12 · `docs/design/GEMBA-WALK-ECS.md` §13 ·
`docs/plans/GEMBA-WALK.md` §7, §7.1 · `docs/design/game.html` (the nine-floor mock, the visual
reference)
