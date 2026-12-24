---
document_id: "01a27598-29f0-77b4-9e2c-7a01ae7ce976"
version: 1
title: "Definition of Done — T5 Kata (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:42:21.567595+00:00"
---

# Definition of done

## Acceptance criteria

| Scenario | Verify command | Result at `ea03b188a` | Status |
|---|---|---|---|
| `t5-a1` | `cargo test -p conveyor-actions --test kata_gets --test kata_open` | delivered at `7e617673`; prediction-before-measurement and instrument/open refusals pass | met |
| `t5-a2` | `cargo test -p conveyor-actions --test kata_open` | the second open for a signature is refused at `7e617673` | met |
| `t5-a3` | `cargo test -p conveyor-actions --test kata_measure` | the held-out split is measured at `7e617673` | met |
| `t5-a4` | `cargo test -p conveyor-actions --test kata_revert` | regression reverts, flat adopts nothing at `7e617673` | met |
| `t5-a5` | `cargo test -p conveyor-actions --test kata_adopt` | self-approval is refused at `7e617673` | met |
| `t5-a6` | `cargo test -p conveyor-actions --test eval_instrument_digest` | delivered at `8588c1edf` (PR #978); 6 passed / 0 failed at `28889b9ed` | met |
| `t5-a7` | `cargo test -p conveyor-actions --test kata_tenant` (to create) | not run; test absent | not met — #975 |
| `t5-a8` | `cargo test -p conveyor-actions --test kata_contract_instrument` (to create) | not run; test absent | not met — #976 |

## Evidence at completion

| Scenario | Command | Result | Date | Commit |
|---|---|---|---|---|
| `t5-a1` | `cargo test -p conveyor-actions --test kata_gets --test kata_open` | pass | 2026-11-25 | `7e617673` |
| `t5-a2` | `cargo test -p conveyor-actions --test kata_open` | pass | 2026-11-25 | `7e617673` |
| `t5-a3` | `cargo test -p conveyor-actions --test kata_measure` | pass | 2026-11-25 | `7e617673` |
| `t5-a4` | `cargo test -p conveyor-actions --test kata_revert` | pass | 2026-11-25 | `7e617673` |
| `t5-a5` | `cargo test -p conveyor-actions --test kata_adopt` | pass | 2026-11-25 | `7e617673` |
| `t5-a6` | `cargo test -p conveyor-actions --test eval_instrument_digest` | pass | 2026-11-28 | `8588c1edf` |
| `t5-a7` | `cargo test -p conveyor-actions --test kata_tenant` | not run; to create | 2026-11-28 | `ea03b188a` |
| `t5-a8` | `cargo test -p conveyor-actions --test kata_contract_instrument` | not run; to create | 2026-11-28 | `ea03b188a` |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. No local compiling build is used as a gate, and no test is skipped to make the gate green.
## Merge and closure

One PR closes the unit's issue; the branch is deleted after the merge. The project closes only when its receipt is green at a pinned snapshot: the receipt is green once #975 and #976 land (#962 landed at `8588c1edf`) and the factory's closure gate (step 11) is decided. The tranche exit reads that receipt, so an open P0/P1 rework package keeps the close honest and the exit red.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #77 — T5 — Kata
  - #653 — data: T5 measures built — register the kata's tables, actions and module
  - #962 — fix(kata): T5's three code packages — the instrument digest, the kata tenant and the schema-drift instrument
  - #964 — programme: tranche 10 — S12 and T5 packs, readiness and both closure reviews
  - #975 — fix(kata): the kata tenant and its adoption gate — D45, D-T5-4 and D-T5-6
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b66-71ff-712c-a42c-210053d93128.html`.
