---
document: ARCH-PRINCIPLES/closure-review
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: closure-review
artifact_kind: closure-review
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Closure review (prepared, project held open)

> **Live state and evidence (read 2026-12-28, after this review was prepared).** The live record carries the approved charter (asset `01a2bbb7-c28a-7424-8506-02f34b1adbff`, gate `01a2bbb7-c3a5-7f68-8047-374f7adbca5f`), the approved scope, schedule and cost baselines (`01a2bbb7-fc26-7930-a601-bf5c3e547851`, `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, `01a2bbb8-2512-7cf4-a91c-627c2bb6b697`), the Architecture Board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` on the live delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (v2, declaring `architecture.*` enacting actions) and its Phase-G compliance review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level consistent). The scenario-run receipt `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` records every declared scenario passed (exit 0); its `source_sha`, `recorded_at` and `snapshot.git_sha` are the receipt's own fields. Re-probed against a fresh live snapshot at `01b1dd7993fc49a4d125b12f2fc19f737469fded` (manifest generated 2026-12-28T11:13:06Z): `docs/evidence/rework/ARCH-PRINCIPLES.json` now records `ARCH-PRINCIPLES-baseline`, `ARCH-PRINCIPLES-contract` and `ARCH-PRINCIPLES-review` as PASS and 6 failures remain (wsjf, demo-credits, artefact-standard, rework, scope-coverage, gate); scope-coverage also reports the scenario-run receipt recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` as stale for this snapshot. The receipt is regenerated once at the final head. The WBS work packages stay open until PR #4338 merges: work-package acceptance needs the merged PR number and merge SHA. The closure gate stays closed: tranche 0 is planned and the tranche exit gate requires every tranche-0 member receipt green at the head sha. Recommendation unchanged: do not close. Evidence: `docs/evidence/architecture-buildout/arch-closure-2026-12-28/`.


Prepared from the live record read through `conveyor-ctl` and the committed files named below. The
live project row stays `active`; this review does not close the project and claims no approval.

## Project state (as read before the live acts; superseded by the live state note above)

| Fact | Value | Source |
|---|---|---|
| Live project record | `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b` — key `ARCH-PRINCIPLES`, status `active`, version 4 | `projects.get` |
| Tranche / phase | tranche 0, ADM phase `preliminary`, `measured_status` `proposed` | `projects.get` |
| Capability / requirements | C-19 Architecture governance and compliance; RQ-04, RQ-06 | contract request `01a2b65a-…` |
| Contract request | `01a2b65a-cf52-71c9-8c50-31e84489f43a`, `statement_of_architecture_work`, `draft`, `approval_id: null` | `architecture.contracts_list` |
| Approved architecture artefacts | 2: `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` (realization), `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (derivation) | `architecture.artifacts_list` |
| Reviews | none (`items: []`) | `architecture.reviews_list` |
| Baselines | none (`items: []`); `pm.get` `baselines: []`, `charter_asset_id: null`, `gates: []` | `baselines.list`, `pm.get` |
| WBS | 14 nodes (9 phase, 2 milestone, 3 work_package), all `open` | `wbs.list` |
| Acceptance receipt | 4/4 scenarios passed (the receipt's own `source_sha` field) | `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` |

## Gates — met and not met

| Gate | State | Evidence |
|---|---|---|
| Live project row recorded | **met** | `projects.get` `01a29282-…` `active` |
| Acceptance scenarios ARCHPRINCIPLES.1–4 pass | **met** | receipt; commands re-run exit 0 |
| PF-1 v5 principles catalogue approved | **met** | `01a29265-dc42-7a32-9421-fda93f18518e` (owned by project PLATFORM `01a1d039-…`) |
| Mandatory artefacts present (preliminary / psa) | **met** | catalogue approved; derivation and realization diagrams approved |
| Approved scope baseline | **not met** | `pm.get` `baselines: []`; `baselines.list` `items: []` |
| Approved delivery contract | **not met** | only draft SoAW `01a2b65a-…` (`approval_id: null`) |
| Phase-G compliance review | **not met** | `architecture.reviews_list` `items: []` |
| WBS accepted | **not met** | 14 live nodes `open`; A3 WBS nodes `open` |
| Closure gate | **not met** | no baseline, contract or review to read |

## Open items

The project carries three open work-package anchors; they are the tracked remainder and are not
discharged by this pack:

- **#3873** — WP0 architecture contract and scope baseline (`wp:71698e8a-99bd-5a04-bd9b-f84d7def3e99`), open.
- **#3874** — WP1 Requirements Catalog types and trace links (RQ-04) (`wp:3c1bb130-52d0-52fc-949e-c2232956ec78`), open.
- **#3875** — WP2 Dual control on gates (RQ-06) (`wp:1676f572-7613-55ae-8a13-6ee9cf522c5a`), open.

The live record's own WBS work packages `P2.M1.1` (#3146), `P2.M2.1` (#3161) and `P2.M1.2` (#3120)
are also all `open`, with every acceptance criterion `met: false`.

## Recommendation

**Do not close ARCH-PRINCIPLES in this session; hold the live row `active`.** The behavioural gate
is proved (four scenarios, receipt, re-run exit 0), and the approved catalogue and mandatory
diagrams exist. Closure needs an approved scope baseline, an approved delivery contract, a
recorded Phase-G compliance review and an accepted WBS, and the three work-package anchors #3873,
#3874 and #3875 are open. No owner, Board or SRO approval is manufactured here.

## Decision

**Hold open.** The live project row stays `active`; no `projects.close_request` or `projects.close`
is invoked. The closure state recorded here agrees with the acceptance manifest and the live row.

## Sign-off

| Role | Decision | Live reference |
|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | this document; `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| Architecture Board (reviewer) | review not recorded | `architecture.reviews_list` `items: []` |
| Owner / SRO | not recorded | live project row `01a29282-42d1-725f-b781-b520b50b6b6b` (`active`) |

## Links

- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Artefact register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Open anchors: #3873, #3874, #3875
