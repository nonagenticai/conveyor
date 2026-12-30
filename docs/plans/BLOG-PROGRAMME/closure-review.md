---
document: BLOG-PROGRAMME/closure-review
version: 1
status: draft
project: BLOG-PROGRAMME
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Closure review

Two readings, each with its date. **Snapshot** is `docs/design/data` (git_sha
`0233ef455da561b144e34d4ec137709d4d5d0cf8`, generated 2026-12-27); the gate command reads it. **Live** is the
live record, read on 2026-12-30. The snapshot is older than the approvals of 2026-12-29, so the gate
command still reports them as missing. No gate, approval or verdict is asserted that the record does
not carry.

## Project state

| Fact | Snapshot | Live |
|---|---|---|
| Project `01a24d28-ff17-713e-9270-5e00b83ee86a` | `draft`, version 6 | `active`, version 7 |
| ADM phase, tranche, `measured_status`, `plan_status` | g, 0, proposed, active | the same |
| Baselines | 0 | scope, schedule and cost approved 2026-12-29 |
| Architecture contract `01a2b65a-f579-7d31-a18e-c11e47c4026d` | draft `statement_of_intent` | the same |
| Delivery contract | none | `01a2c215-667b-75b1-a38b-5fe53f47ab32`, live |
| Compliance reviews | 0 | 1, `01a2c215-88b1-7a48-b914-46be8009d8cc`, level `compliant` |
| Typed artefacts | 29 (14 approved, 15 superseded) | 34 (19 approved, 15 superseded) |
| WBS | 11 nodes (9 phases, 2 milestones), all open | 18 nodes (11 phases, 2 milestones, 4 work packages, 1 deliverable), all open |

Plan: `docs/plans/blog/00-INDEX.md`; re-baseline `docs/plans/architecture/a3-remediation-plan.json`.
Gate: `python3 scripts/verify-project.py --project BLOG-PROGRAMME` on 2026-12-30 at `7a5d97c6b1`, on the
snapshot: 15 checks, 7 failures, exit 1.

## Gates met and not met

The result of each check is from the gate command above, which reads the snapshot.

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest | **met** | `acceptance/programme/BLOG-PROGRAMME.toml` (15 checks, 7 scenarios, no scope row) |
| Acceptance scenarios | **met** | proof harness 7 of 7 ok on 2026-12-30 at `7a5d97c6b1`; for svc-32.1 to .4 it checks only that the Rust tests are defined and not ignored |
| CI evidence pin | **met** | `BLOG-PROGRAMME-ci-evidence-pin` PASS: the 7 Rust tests of svc-32.1 to .4 passed in run 52526366282 at `bded11bbf2` |
| Capability gate | **met** | `BLOG-PROGRAMME-capability-gate` PASS (`scripts/check-blog-programme-gate.py --self-test`) |
| Scenario-run receipt | **NOT met** | `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json` records 7 of 7 passed, but the manifest and the proof harness changed after the recording; BCPC.2 exits 1. The receipt is re-recorded with the final snapshot |
| Closure package | **met (draft)** | `docs/plans/BLOG-PROGRAMME/`: 16 documents for the 18 declared outputs |
| Waivers, PI cadence, product findings | **met** | `BLOG-PROGRAMME-waivers`, `BLOG-PROGRAMME-pi-cadence`, `BLOG-PROGRAMME-product` PASS |
| Artefact standard, rework | **met** | `BLOG-PROGRAMME-artefact-standard`, `BLOG-PROGRAMME-rework` PASS |
| Approved scope baseline | **met live, not in the snapshot** | `BLOG-PROGRAMME-baseline` FAIL; approved 2026-12-29 |
| Approved delivery contract | **met live, not in the snapshot** | `BLOG-PROGRAMME-contract` FAIL; approved 2026-12-29 |
| Phase-G compliance review | **recorded live, not in the snapshot** | `BLOG-PROGRAMME-review` FAIL; recorded 2026-12-29 while the work packages were open |
| WSJF inputs | **set live, not in the snapshot** | `BLOG-PROGRAMME-wsjf` FAIL; every live WBS node has the four inputs |
| WBS accepted | **NOT met** | all live nodes are open; the four A3 work packages are listed below |
| Demo credit | **NOT met** | `BLOG-PROGRAMME-demo-credits` FAIL: no accepted deliverable |
| Scope coverage | **NOT met** | `BLOG-PROGRAMME-scope-coverage` FAIL: no scope item is mapped, because no scenario tests the whole subject of one; the snapshot has no baseline and the receipt is outdated |
| Benefit measurement | **NOT met** | `BLOG-PROGRAMME-benefit-measurement` FAIL: no benefit profile is bound to the project |
| Output commit provenance (P2) | **NOT met** | `p2-provenance-gap.json` state OPEN |

## Open items

The GitHub anchor issues are closed. Their work packages are open in the A3 plan and on the live record.

- **#3879** — WP0 architecture contract and scope baseline (`wp:14dd8deb-0164-57fe-9386-81ba4cd792a3`): work package open.
- **#3880** — WP1 Video/render deferred (CON-01) (`wp:e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f`): work package open; no scenario tests CON-01.
- **#3881** — WP2 Every model call ledgered and budgeted (RQ-08) (`wp:f1c8094c-a9c8-5220-86ba-12cfd4d057eb`): work package open; no scenario tests RQ-08.
- **#3882** — WP3 Campaign is a regular MSP programme with SAFe projects (RQ-13) (`wp:15a7ec2d-ac73-5925-bc0b-34ef82b96281`): work package open; no scenario of this project tests RQ-13.
- The deliverable, the 11 phases and the Wave B and Wave D milestones are open.
- No commissioned article is published; the project's gate asks for one.
- P2 output commit provenance is OPEN. The record names #2918 as owner, and that GitHub issue is closed.

## Recommendation

**Do not close.** What remains: scenarios for the open gaps in the manifest, a refreshed snapshot, a
scenario-run receipt recorded with it, acceptance of the work packages and the deliverable, a demo
credit and a benefit profile. The P2 provenance gap needs an open owner.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | 2026-12-28, corrected 2026-12-30 | this document |
| Architecture Board (reviewer) | not recorded | — | board `BLOG-PROGRAMME` |
| SRO | not recorded | — | — |

## Links

- Artefact register: `docs/plans/BLOG-PROGRAMME/artifact-register.md`
- Evidence: `docs/plans/BLOG-PROGRAMME/evidence.md`; receipt `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json`
- Acceptance manifest: `acceptance/programme/BLOG-PROGRAMME.toml`
- Plan: `docs/plans/architecture/a3-remediation-plan.json`
