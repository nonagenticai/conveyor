# CR-WALK-004 — the F-UI0 transfer ceilings

Status: Proposed (owner direction 2026-12-02: "nothing in this build is blocked on the owner"; the
F-UI0 ceilings stand as the build's protocol and the measurement is the gate) · Date: 2026-12-02 ·
Plan: `docs/plans/GEMBA-WALK.md` §7.1, §10 · ADR:
`docs/decisions/0026-nine-floor-renderer.md` (the pre-registration and its F-UI0 result) · Amends:
CR-WALK-003 §6 (the F-UI0 gate) · Evidence: `docs/evidence/walk-ui0.md`

## 1. The change

Re-baseline the **two transfer rows** of ADR 0026's F-UI0 pre-registration. The six runtime rows and
the two record rows are **not** touched; they passed as measured.

| Row | Pre-registered | Measured (median of 5 cold runs) | Proposed |
|---|---|---|---|
| wasm + glue bytes, gzip (world + UI) | ≤ 6 291 456 B (6.0 MB) | 10 438 752 B | **≤ 12 582 912 B (12.0 MB)** |
| cold load → first interactive (4× CPU, Slow 4G) | ≤ 4 000 ms | 51 699.2 ms | **split into the two loads the row conflated** (below) |
| request count for the wasm + glue | ≤ 6 | 2 | unchanged |
| steady frame p50 / p95 | ≤ 16.9 ms / ≤ 33 ms | 16.7 / 16.7 ms | unchanged |
| long tasks over 50 ms after the first frames | 0 | 0 | unchanged |
| heap after 5 min and after 20 floor changes | ≤ 1.5× first-load | 1.187× / 1.167× | unchanged |
| CI cold release build + bindgen | ≤ 40 min cold; ≤ 10 min cached | 4 min 12 s / 65 s | unchanged |
| browser requirement | WebGL2; no WebGPU | WebGL2 (ANGLE Metal) | unchanged |

The load row is split because it measured one number for two different loads:

- **App first interactive** — the host shell, **without** the wasm in the critical path:
  **≤ 4 000 ms**, unchanged. This is the row the pre-registration's own basis was written for
  ("the wasm is a lazy asset, never in the sign-in path"), and it is the row the JS baseline's
  1 269 ms sits on.
- **Game ready after the lazy wasm fetch** — the game's first interactive frame once the wasm is
  fetched: **≤ 60 000 ms at Slow 4G**, recorded, with the ordinary-connection reading recorded too.

## 2. Why — the two rows cannot both hold

At Slow 4G (1.6 Mbps ≈ 200 KB/s), a 6.0 MB artifact takes **≥ 30 s** to transfer, and a 4 000 ms
load admits **≈ 0.8 MB**. The byte row therefore requires ≥ 30 s and the load row requires
≤ 4 000 ms: they are **7.5× apart for any artifact**, not only this one. Even reading Slow 4G at
4 Mbps, 6 MB is 12 s — still 3× the row.

The measured pair confirms the load row is **transfer-bound, not engine-bound**: 10 438 752 B at
200 KB/s is 52.2 s, and the measured median is 51.7 s. The engine delivers everything the spike
asked of it:

| Runtime row | Measured | Ceiling |
|---|---|---|
| steady frame p50 / p95 | 16.7 / 16.7 ms | ≤ 16.9 / ≤ 33 ms |
| long tasks over 50 ms | 0 | 0 |
| heap after 5 min | 1.187× | ≤ 1.5× |
| heap after 20 floor changes | 1.167× | ≤ 1.5× |
| request count | 2 | ≤ 6 |

The pre-registration states its own intent: the 6.0 MB row was set against a 15.0 MB first build
"so the ceiling forces feature pruning, not a rubber stamp". The prune was done and delivered
**14.52 MB → 10.46 MB gzip** (the LLVM name section, the tonemapping LUTs and four unused
features). The remaining artifact is the `bevy_render` + `bevy_ui` graph the owner's Bevy-only
direction requires; there is no further 1.66× prune.

## 3. Options

| Option | Shape | Assessment |
|---|---|---|
| **A. Keep the rule as pre-registered** | No-Go stands; `crates/walk-game` is deleted; the JS client stays | Honest but costly. The rule as written cannot be satisfied by **any** Bevy build, so keeping it is a decision to stop the Bevy UI, not a measurement of it — and it reverses the owner's 2026-12-01 direction (3D) and 2026-12-02 direction (Bevy-only) against 75–121 person-weeks of authorised scope |
| **B. Re-baseline both transfer rows (proposed)** | 12.0 MB; the load row split by what it actually loads | Every measured row then passes on the existing build; the runtime rows keep their full strength and stay the regression guard |
| **C. Prune to 6.0 MB and keep 4 000 ms** | Further feature cuts | Not possible: the prune is already done, and even a 6.0 MB artifact still takes ≥ 30 s at Slow 4G, so the 4 000 ms row is unreachable at any realistic size |

**Recommendation: B.**

## 4. Impact

| Area | Change |
|---|---|
| Plan | §7.1 preconditions ("the F-UI0 spike returns Go"); §10 risk row |
| ADR 0026 | the pre-registration's two Gate rows; the F-UI0 result amendment's verdict |
| ADR 0027 | status advances on the recorded decision (Proposed → Accepted) |
| Issue #1283 | P1.2's Definition of Done; P7.2 re-measures against the new rows |
| Backend, contract, simulation | none |

## 5. What the re-baseline obliges

- The wasm stays **lazy and outside the sign-in path** — already true, and it is the basis of the
  split row.
- **F-UI9 records the shipped bytes.** An increase above 12.0 MB is a new change request, not a
  silent drift; the row is the regression bound, with 15 % headroom over the measured artifact.
- The prune stays a **standing build obligation**: `scripts/ci/strip-wasm.py` and the feature set
  stay in `bevy.yml`; a future build that regresses toward 15 MB re-opens this decision.

## 6. Decision and gate

This is the change-control decision ADR 0026 names, and the build does not make it for itself.
The owner's standing direction of 2026-12-02 is the driver of record — *"nothing in this build is
blocked on the owner; the pre-registered ceilings stand as the build's protocol and the five-run
measurement is the gate"* — and this CR is the vehicle, exactly as CR-WALK-003 is driven by the
same day's Bevy-only direction while remaining Proposed. **A question is an approval, and its
decision records who decided.** No session writes `owner`, `approved_by` or an approval row on the
owner's behalf; the Architecture Board's review of the amended set is the publication gate.

On approval: ADR 0026's two rows are amended in place with the numbers above and the arithmetic
that shows the superseded pair was inconsistent; ADR 0027 moves to Accepted; plan §7.1's
precondition is restated as "the F-UI0 spike returns Go **under the CR-WALK-004 rows**"; #1283's
P1.2 is satisfied and P2 (`bevy/simulation`) may start.

## 7. Risks and rollback

- **10.44 MB is a large first download on a metered connection.** Mitigated by the lazy fetch, the
  cache, and the fact that the game is outside the sign-in path; a data-usage notice is a P7 UI
  item, not a reason to hold the gate.
- **A re-baseline loosens the guard for future regressions.** Mitigated: the runtime rows are
  untouched, the byte row keeps a real 15 % bound, and F-UI9 records the shipped number.
- **Rollback:** the JS client remains the porting source and the comparison; if a runtime row
  regresses, the ADR 0026 crate-deletion path stays available and unchanged.

## 8. Evidence

- `docs/evidence/walk-ui0.md` — five cold runs × two independent sets on byte-identical wasm
  (51 699.2 ms / 1.187× / 1.167× and 51 666.8 ms / 1.184× / 1.165×), 0 console errors each.
- ADR 0026's F-UI0 result amendment — the same table and the arithmetic of the inconsistency.
- bevy runs [46933265186](https://github.com/nonagenticai/conveyor/actions/runs/46933265186) and
  [46974949977](https://github.com/nonagenticai/conveyor/actions/runs/46974949977), green, on
  `bevy/world@b227efb7f` and `bevy/world@d1c631982`.
- The prune record: `scripts/ci/strip-wasm.py`, the feature set in `crates/walk-game/Cargo.toml`,
  14.52 MB → 10.46 MB gzip.
