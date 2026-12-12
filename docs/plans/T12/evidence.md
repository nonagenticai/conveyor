---
document: T12/evidence
version: 2
status: published
project: T12
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-25
artifact_kind: evidence
phase: G
plateau: capability
---

# T12 — One organisation loop: evidence

## Claim

T12's loop is constructed and proven in the server harness: request → PM → delivery jobs → coach
interruption → kata → development project → deploy/live verify → operations incident → lesson, with
every transition audited and the loop within budget, and one benefit baselined before its
transition and read by the acceptance harness. The project's **acceptance is open**: the live half
of P7 was not exercised at the owner ruling of 2026-11-24, and the live readings recorded under
**Correction** below do not close it.

## Evidence

- `apps/server/tests/organisation_loop.rs` (12 scenarios), including `request_to_pm`,
  `development_project_deploy_and_live_verify`, `deploy_failure_to_incident`,
  `incident_to_promoted_lesson`, `every_loop_transition_audited`, `loop_within_budget` and
  `architecture_and_benefits_acceptance`.
- PR #670, merge `64f3d6ec370da089cefa46b4d8b6b80092ac98ad` (head `e65552f0`).
- The deployed P6 service answered `GET /health` 200 at digest `sha256:84c75723…`, tag
  `sha-64f3d6e`, 2026-11-24T21:00:07Z.

## Verification

`cargo test -p conveyor-server --test organisation_loop` on a checked-out main; the deployment
probe is `curl -fsS https://<deployed-host>/health` at the tag above (recorded in the unit's
evidence, not repeated here).

## T20 re-run — the loop's benefits name their accountable seat

T20's organisation chart is in place (positions, the two chains, RACI and the change-chain
escalation), so the acceptance re-ran with it. `architecture_and_benefits_acceptance` now
provisions the programme's RACI `A`, re-reads the loop's benefit through
`benefits.accountable_seat` and asserts the named seat (`via: raci`); with no RACI `A` the
programme change chain's lowest `approve` holder answers (`via: chain`); a benefit with no seat
in its chain is refused `409 no_authority_in_chain`. `architecture_and_benefits_acceptance_one_human`
narrows the tenant to one human member and proves the same seat resolves without the refusal.

| Benefit | Accountable seat | Resolution |
|---|---|---|
| `B-LOOP` — the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` — the programme's `A` |
| `B-LOOP-SOLE` — the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 — the seat itself holds `approve` |

The live half was **not exercised at this re-run** (owner ruling 2026-11-24): this re-run is the
harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live
half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction**
below.

## Correction (2026-12-11) — the live benefit readings

The B-LOOP baseline is **withdrawn as evidence**. The live benefit row
`01a24254-95b3-7965-a84b-7db46e35d455` carries a 10.0 h baseline (measurement
`01a24254-aa61-79ae-83fe-5e9671069ca9`) whose cited source is this document. No committed
version of this document carries that reading: every blob of `docs/plans/T12/evidence.md` was
checked and none contains a 10.0 h B-LOOP baseline. The baseline therefore has no supporting
source and is not evidence. This document does not edit the live benefit row, the transition or
any verdict; correcting them is the T12/BCM owners' act.

The post reading is measured, not inferred. The transition
`01a249be-4bfd-74b8-8bc5-4aaa434d58d6` carries the 34.51 h post measurement
`01a249be-43e0-7fd6-b9b7-e87836dadb71` (detected 2026-12-04T18:33:40Z, resolved
2026-12-06T05:04:30Z) on incident `01a24255-5f16-77b0-babe-502652edd438`. The 15 h target is
missed; the live benefit row remains `draft` (read 2026-12-11). Because the baseline half is
unsupported, the 10.0 → 34.51 h delta is not claimed as evidence; the measured post is recorded
on its own.

Two live deltas are sound and are recorded here:

| Benefit | Delta | Post measurement and source |
|---|---|---|
| `B8` `01a21af9-cfcd-73ab-8eff-39cab33f7525` | 0.0 → 59.0 against target 52 | `01a23f7d-9cb6-7cc8-83c5-d039e092f6ac`, run `47209893212`, commit `54f68ade537e5cd3fc63015c4e54ef6b94cfc706`, measured 2026-12-03T21:59:39Z |
| `B7` `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` | 0.0 → 1.0 | `01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, meeting `01a24269-efc6-7a65-b3f4-99f093d53f90`, measured 2026-12-04T18:57:30Z |

The verdicts are not changed here: `acceptance/programme/T12.toml` and the P4 runtime receipt
(`docs/evidence/receipts/2094/P4-runtime-rollback.md`) still record no live delta; the T12/BCM
owners update them with this evidence.

## Links

- `docs/plans/inception/T12/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- `docs/evidence/t12-live-953ee444.md` — the live run's receipt (issue #1471, PR #1638).
- Issue #88 (open); PR #670; `docs/evidence/v2-coverage.md`.

## Gap

The acceptance is open and this document does not claim it:

- P7's live half was **not exercised** at the 2026-11-24 ruling; it was exercised on
  2026-12-04 → 2026-12-06 (issue #1471, PR #1638; receipt `docs/evidence/t12-live-953ee444.md`).
  The acceptance verdict remains the T12/BCM owners' and is not claimed here.
- The rollback exercise was not run.
- The budget binding is an open question (tenant, programme or job binding; default tenant with
  per-binding defaults); the observed refusal is the inference router's `429 budget_exceeded`, not
  a conveyor-side spend gate.
- The B-LOOP baseline is **withdrawn as evidence** (no supporting source), so no B-LOOP delta is
  claimed. The B8 and B7 live deltas under **Correction** are measured; the acceptance verdict is
  not changed here.
