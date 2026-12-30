---
document: CONTENT/closure-review
version: 1
status: draft
project: CONTENT
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: a
plateau: psa
---

# CONTENT — Content production — Closure review

Two readings, each with its date. **Snapshot** is `docs/design/data` (git_sha
`0233ef455da561b144e34d4ec137709d4d5d0cf8`, generated 2026-12-27); the gate command reads it. **Live** is the
live record, read on 2026-12-30. The snapshot is older than the approvals of 2026-12-29, so the gate
command reported them as missing on 2026-12-30. No gate, approval or verdict is asserted that the record does
not carry.

## Project state

| Fact | Snapshot `0233ef455d` of 2026-12-27 | Live, read 2026-12-30 |
|---|---|---|
| Project `01a289d0-b16c-77b5-adc0-faad7e8b5ead` | `active`, version 2 | `active`, version 3 |
| ADM phase, tranche, `measured_status`, `plan_status` | a, 0, proposed, planned | the same |
| Baselines | 0 | scope, schedule and cost approved 2026-12-29 |
| Architecture contract `01a2b65b-43b6-71bf-8f16-218c7c3abf33` | draft `statement_of_architecture_work` | the same |
| Delivery contract | none | `01a2c217-0120-7c92-8c8e-53ac0431f225`, live |
| Compliance reviews | 0 | 1, `01a2c217-24f1-7f8f-a751-6b633042ebb8`, level `compliant` |
| Typed artefacts | 0 | 4, the mandatory set, approved |
| WBS | 9 phase nodes, all open | 15 nodes (11 phases, 3 work packages, 1 deliverable), all open |

Plan: `docs/plans/content-production.md`; re-baseline `docs/plans/architecture/a3-remediation-plan.json`.
Companion register: `docs/architecture/content/manifest.json` (8 models, 11 artefacts, 4 processes).
Gate: `python3 scripts/verify-project.py --project CONTENT` on 2026-12-30 at `7a5d97c6b1`, on the
snapshot `0233ef455d`: 7 of the 29 checks failed, exit 1. The command also counts the derived `gate`
line, so it printed 30 checks and 8 failures.

## Gates met and not met

Every state in this table is as measured on 2026-12-30: the checks with the gate command above, at
`7a5d97c6b1` on the snapshot `0233ef455d` of 2026-12-27, and the live facts on the live record. A later commit
or snapshot needs a new measurement.

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest | **met** | `acceptance/programme/CONTENT.toml` (29 checks, 13 scenarios, no scope row) |
| Acceptance scenarios | **met** | proof harness 13 of 13 ok on 2026-12-30 at `7a5d97c6b1` |
| CI evidence pin | **met** | CONTENT.1–11 and .13 PASS: their 26 Rust tests passed in merge_group run 52672690626 at `ccadabac0b` |
| Scenario-run receipt | **NOT met on 2026-12-30** | measured 2026-12-30 at `7a5d97c6b1`: BCPC.2 exit 1. `docs/evidence/rework/CONTENT/scenario-runs.json` recorded 13 of 13 passed, but the manifest and the proof harness had changed after the recording |
| Closure package | **met (draft)** | `docs/plans/CONTENT/`: 16 documents for the 18 declared outputs |
| Waivers, PI cadence, product findings | **met** | `CONTENT-waivers`, `CONTENT-pi-cadence`, `CONTENT-product` PASS |
| Artefact standard, rework | **met** | `CONTENT-artefact-standard`, `CONTENT-rework` PASS |
| Approved scope baseline | **met live, not in the snapshot of 2026-12-27** | `CONTENT-baseline` FAIL on 2026-12-30 at `7a5d97c6b1`; approved 2026-12-29 |
| Approved delivery contract | **met live, not in the snapshot of 2026-12-27** | `CONTENT-contract` FAIL on 2026-12-30 at `7a5d97c6b1`; approved 2026-12-29 |
| Phase-G compliance review | **recorded live, not in the snapshot of 2026-12-27** | `CONTENT-review` FAIL on 2026-12-30 at `7a5d97c6b1`; recorded 2026-12-29 while the work packages were open |
| WSJF inputs | **set live, not in the snapshot of 2026-12-27** | `CONTENT-wsjf` FAIL on 2026-12-30 at `7a5d97c6b1`; every live WBS node has the four inputs |
| WBS accepted | **NOT met** | all live nodes are open; the three A3 work packages are listed below |
| Demo credit | **NOT met** | `CONTENT-demo-credits` FAIL on 2026-12-30 at `7a5d97c6b1`: no accepted deliverable |
| Scope coverage | **NOT met** | `CONTENT-scope-coverage` FAIL on 2026-12-30 at `7a5d97c6b1`: no scope item was mapped, because no scenario tested the whole subject of one; the snapshot `0233ef455d` had no baseline and the receipt was outdated |
| Benefit measurement | **NOT met** | `CONTENT-benefit-measurement` FAIL on 2026-12-30 at `7a5d97c6b1`: no benefit profile is bound to the project |

## Open items

As read on 2026-12-30: the GitHub anchor issues are closed, and their work packages are open in the A3
plan and on the live record.

- **#3896** — WP0 architecture contract and scope baseline (`wp:95abe964-c573-5ab7-82dc-0ce7861ac834`): work package open.
- **#3897** — WP1 Video/render deferred (CON-01) (`wp:ca41a0f6-a36f-5175-b795-5b0462f8a493`): work package open; CONTENT.10 tests only a part of CON-01.
- **#3898** — WP2 Every model call ledgered and budgeted (RQ-08) (`wp:0fffd312-8f43-57a7-803b-d28da9d4a8e7`): work package open; no scenario tests RQ-08.
- The deliverable and the 11 phases are open.
- The scenarios pass in tests; none shows a content package that was delivered to its channel.

## Recommendation

**Do not close.** What remained on 2026-12-30: scenarios for the open gaps in the manifest, a snapshot
newer than the approvals of 2026-12-29, a scenario-run receipt that matches the manifest and the
harness, acceptance of the work packages and the deliverable, a demo
credit and a benefit profile.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | 2026-12-28, corrected 2026-12-30 | this document |
| Architecture Board (reviewer) | not recorded | — | board `CONTENT` |
| SRO | not recorded | — | — |

## Links

- Artefact register: `docs/plans/CONTENT/artifact-register.md`
- Evidence: `docs/plans/CONTENT/evidence.md`; receipt `docs/evidence/rework/CONTENT/scenario-runs.json`
- Acceptance manifest: `acceptance/programme/CONTENT.toml`
- Plan: `docs/plans/architecture/a3-remediation-plan.json`
