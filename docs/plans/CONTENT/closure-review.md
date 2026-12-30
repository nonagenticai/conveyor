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
command still reports them as missing. No gate, approval or verdict is asserted that the record does
not carry.

## Project state

| Fact | Snapshot | Live |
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
snapshot: 7 of the 29 checks fail, exit 1. The command also counts the derived `gate` line, so it
prints 30 checks and 8 failures.

## Gates met and not met

The result of each check is from the gate command above, which reads the snapshot.

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest | **met** | `acceptance/programme/CONTENT.toml` (29 checks, 13 scenarios, no scope row) |
| Acceptance scenarios | **met** | proof harness 13 of 13 ok on 2026-12-30 at `7a5d97c6b1` |
| CI evidence pin | **met** | CONTENT.1–11 and .13 PASS: their 26 Rust tests passed in merge_group run 52672690626 at `ccadabac0b` |
| Scenario-run receipt | **NOT met** | `docs/evidence/rework/CONTENT/scenario-runs.json` records 13 of 13 passed, but the manifest and the proof harness changed after the recording; BCPC.2 exits 1. The receipt is re-recorded with the final snapshot |
| Closure package | **met (draft)** | `docs/plans/CONTENT/`: 16 documents for the 18 declared outputs |
| Waivers, PI cadence, product findings | **met** | `CONTENT-waivers`, `CONTENT-pi-cadence`, `CONTENT-product` PASS |
| Artefact standard, rework | **met** | `CONTENT-artefact-standard`, `CONTENT-rework` PASS |
| Approved scope baseline | **met live, not in the snapshot** | `CONTENT-baseline` FAIL; approved 2026-12-29 |
| Approved delivery contract | **met live, not in the snapshot** | `CONTENT-contract` FAIL; approved 2026-12-29 |
| Phase-G compliance review | **recorded live, not in the snapshot** | `CONTENT-review` FAIL; recorded 2026-12-29 while the work packages were open |
| WSJF inputs | **set live, not in the snapshot** | `CONTENT-wsjf` FAIL; every live WBS node has the four inputs |
| WBS accepted | **NOT met** | all live nodes are open; the three A3 work packages are listed below |
| Demo credit | **NOT met** | `CONTENT-demo-credits` FAIL: no accepted deliverable |
| Scope coverage | **NOT met** | `CONTENT-scope-coverage` FAIL: no scope item is mapped, because no scenario tests the whole subject of one; the snapshot has no baseline and the receipt is outdated |
| Benefit measurement | **NOT met** | `CONTENT-benefit-measurement` FAIL: no benefit profile is bound to the project |

## Open items

The GitHub anchor issues are closed. Their work packages are open in the A3 plan and on the live record.

- **#3896** — WP0 architecture contract and scope baseline (`wp:95abe964-c573-5ab7-82dc-0ce7861ac834`): work package open.
- **#3897** — WP1 Video/render deferred (CON-01) (`wp:ca41a0f6-a36f-5175-b795-5b0462f8a493`): work package open; CONTENT.10 tests only a part of CON-01.
- **#3898** — WP2 Every model call ledgered and budgeted (RQ-08) (`wp:0fffd312-8f43-57a7-803b-d28da9d4a8e7`): work package open; no scenario tests RQ-08.
- The deliverable and the 11 phases are open.
- The scenarios pass in tests; none shows a content package that was delivered to its channel.

## Recommendation

**Do not close.** What remains: scenarios for the open gaps in the manifest, a refreshed snapshot, a
scenario-run receipt recorded with it, acceptance of the work packages and the deliverable, a demo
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
