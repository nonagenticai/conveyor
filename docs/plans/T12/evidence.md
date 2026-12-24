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
transition and read by the acceptance harness. The project's **acceptance is open on two recorded
items** after the 2026-12-20 acceptance decision (issue #3132): the rollback exercise receipt and
the live benefit-clause verdict; T12 was reopened `active` on 2026-12-20 and is not claimed met.
The four recorded open items were each measured under **Acceptance decision (2026-12-20)** below.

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

## Acceptance decision (2026-12-20, issue #3132)

Recorded as a rule decision under the published standing delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (`conveyor-approver`, distinct from the requester); evidence
pack `docs/evidence/rework/T12/2026-12-20-closure/`. Each of the four recorded open items was
measured on the recorded evidence:

| Recorded open item | Measured outcome | Evidence | State |
|---|---|---|---|
| P7's live half was not exercised (owner ruling 2026-11-24) | Exercised on 2026-12-04 → 2026-12-06: failed deploy, incident `01a24255-5f16-77b0-babe-502652edd438`, triage, promoted lesson `01a24258-585e-7c3b-b932-a191e31117df`, mitigation, postmortem `01a249bd-34a6-7f6f-aaa6-3ea2aab6ec46`, resolution | `docs/evidence/t12-live-953ee444.md` (issue #1471, PR #1638) | discharged |
| The rollback exercise was not run | T12.P2.1 records two rollback exercises (revision 609 `953ee444…` → predecessor `39527fcb…` (revision 608) at 18:37:23Z, `/health` 200 at 18:37:44Z; `2e576b8a…` → `42c1ee91…` on 2026-12-06, `/health` 200 at 05:04:15Z, forward 05:05:22Z) but the receipt omits the command run, and the production rollback through the deployment repository and GitOps remains GATED | `docs/evidence/t12-live-953ee444.md` T12.P2.1; `docs/evidence/receipts/2094/P4-runtime-rollback.md` | open — carried by #3136 |
| The budget refusal observed is the inference router's rather than a conveyor-side spend gate | Conveyor-side `tools.call` → `429 tool_budget_exceeded` on `speech.synthesize` before any destination call (run `01a249cc-06f0-7cad-902d-d23ace90d522`, binding `01a249cc-1e1a-7a23-a066-ff10a2c2e6fe`; `tools.usage` 0 calls); binding decided by ADR 0032 (tenant-default with programme and job overrides, 2026-12-10) | `docs/evidence/t12-live-953ee444.md` T12.P3.2; `docs/decisions/0032-budget-binding.md` | discharged |
| No live benefit delta is claimed | B-LOOP `01a24254-95b3-7965-a84b-7db46e35d455` baseline (10.0 h, measurement `01a24254-aa61-79ae-83fe-5e9671069ca9`) withdrawn as unsupported; post 34.51 h (measurement `01a249be-43e0-7fd6-b9b7-e87836dadb71`) against the 15 h target (missed; benefit row `draft`); accountable seat `01a24266-9cad-7336-ab8f-e3d0cd70febc`. B8 (0 → 59, target 52) and B7 (0 → 1) measured deltas are sound, but the T12/BCM owners' acceptance verdict on the benefit clause is not recorded | **Correction (2026-12-11)** above; live snapshot `msp.json` | open — carried by #3134 |

**Decision: reopen T12.** Two of the four items remain open and are carried by the open issues
#3136 (rollback receipt command and production rollback exercise) and #3134 (benefit-clause
verdict). The live project row is `active` (version 18, `meta.reopen_decision_ref
01a2757d-d272-74c5-ba5e-0c063c799f5b`); the published closure review
`01a2936f-6c0c-75c1-938f-500d92eed3ac` records the same decision and the same two open items.

## Links

- `docs/plans/inception/T12/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- `docs/evidence/t12-live-953ee444.md` — the live run's receipt (issue #1471, PR #1638).
- `docs/evidence/rework/T12/2026-12-20-closure/` — the 2026-12-20 acceptance decision's acts,
  read-backs and evidence.
- Issue #88 (open); PR #670; `docs/evidence/v2-coverage.md`.

## Gap

The acceptance is open on two recorded items and this document does not claim it:

- the rollback exercise receipt does not record the command run and the production rollback
  through the deployment repository and GitOps remains GATED (carried by #3136);
- the live benefit clause has no recorded acceptance verdict: the B-LOOP baseline is withdrawn and
  the measured post of 34.51 h misses the 15 h target (carried by #3134).

The P7 live half and the conveyor-side spend gate with the ADR 0032 budget binding are discharged
under **Acceptance decision (2026-12-20)**.
