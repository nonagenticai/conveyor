---
document: ARCH-PRELIM/inception-analysis
version: 1
status: draft
project: ARCH-PRELIM
category: inception-analysis
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — inception analysis

## Business outcome

The project turns the Preliminary-phase foundations into one tracked area of work under C-02
Enterprise architecture design (ADM), requirement RQ-02, at ADM phase `preliminary` and plateau
`psa`. Its desired outcome (live project row `meta.desired_outcome`) is: a chartered Design Board
and published governance procedures, an enforced contract chain and waiver PDCA cycle, a hardened
maturity/skills surface, published RCDA procedures with an architecture runway backlog, harness
skills and runtime agent wiring, mandatory artefact metadata enforcement, and closed ADM phase
coverage gaps.

## Current state — measured 2026-12-28

Every live fact below was read back with `conveyor-ctl` (`pm.get`, `projects.get`, `wbs.list`,
`architecture.contracts_list`, `architecture.artifacts_list`, `architecture.reviews_list`,
`baselines.list`).

| Part | State | Evidence |
|---|---|---|
| Project row | `active`, version 4, key `ARCH-PRELIM`, id `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` | `projects.get` |
| Placement | tranche 0, track `architecture`, `measured_status: proposed`, `plan_status: active` | `projects.get.meta` |
| Contracts | 5 rows: 4 `live` approved + 1 `draft` (preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872`) | `architecture.contracts_list` |
| Architecture artefacts | 20 rows, all `approved`, `model_binding: unbacked`, reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `architecture.artifacts_list` |
| Compliance reviews | none — `items: []` | `architecture.reviews_list` |
| Baselines | none — `items: []`; `pm.get.baselines: []` | `baselines.list`, `pm.get` |
| Charter asset / gates | `charter_asset_id: null`, `gates: []` | `pm.get` |
| WBS | 17 nodes (9 phase, 2 milestone, 6 work_package), all `open` | `wbs.list`, `pm.get.wbs` |
| Board | one board `01a29281-eac5-7de5-8bb3-d59e0d761530` ("Board") | `projects.get.boards` |

Repository state read in this worktree:

- `docs/plans/architecture/preliminary/governance-baseline.md` v2, status `adopted` (owner
  2026-12-19, P-BA-06): Board charter, six compliance categories, waiver/PDCA cycle, contract
  chain.
- `docs/plans/architecture/preliminary/design-board-charter.md` v1, status `prepared`
  (live-pending): no Design Board `governance_body` row exists live.
- `docs/plans/procedures/architecture-and-pm-procedures.md` v2, status `draft`: fourteen procedure
  drafts PR-ARCH-01…PR-ARCH-14, including PR-ARCH-11 compliance review, PR-ARCH-12 waiver and
  PDCA calendar, PR-ARCH-13 phase advance, PR-ARCH-14 Board lifecycle.
- `docs/plans/architecture/preliminary/rcda-practice.md` v1, status `adopted` (owner 2026-12-19,
  P-BA-07).
- `docs/architecture/arch-prelim/manifest.json` (`model-artefacts/v1`, `project_key` ARCH-PRELIM,
  `project_id` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, order 61): 3 models, 6 artefacts.
- `acceptance/programme/ARCH-PRELIM.toml`: 4 scenarios, 12 gate checks, scope map.
- `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`: 4/4 passed, recorded 2026-12-28T07:19:19Z.

## Design decisions carried by the live contracts

1. **Contract chain order** `request_for_architecture -> statement_of_architecture_work ->
   delivery_contract -> statement_of_intent`, bound by a `trace_link` derives edge; the approved
   body is immutable (`contract_chain` in contracts `01a2b151-c138-75b7-8c96-fa0fee57ac8e` and
   `01a2b151-f44d-7651-89b1-40d4f87680e6`).
2. **One compliance level** of six (`irrelevant`, `consistent`, `compliant`, `conformant`,
   `fully_conformant`, `non_conformant`) recorded by a reviewer distinct from the contract
   requester under a standing `delegation_ref` (`compliance_method.review`).
3. **Phase-G gate**: `assert_phase_g_tx` requires a live `delivery_contract`, its one compliance
   review, an active unexpired waiver when the level is `non_conformant` or `irrelevant`, and a
   live `statement_of_intent` (`compliance_method.phase_g_gate`).
4. **Waiver and PDCA calendar**: `architecture_review_calendar` (migration
   `0280_waiver_review_calendar.sql`) stores stages `plan -> do -> check -> act`
   (`compliance_method.pdca_calendar`).
5. **Model-backed typed artefacts**: an artefact binds a published model revision by
   `graph_hash`/`content_hash`; a draft or stale binding is refused (`arch_model_artefacts.sh
   CU3.1`, `arch_phase_model_stale.sh PGST.1`).

## Gap risks

| Risk | Why the gap is real | What the record does |
|---|---|---|
| Baseline not approved | `baselines.list` empty; `measured_status: proposed` | A4 re-baseline prepared, acceptance unsigned (`a4-owner-decision-request-2026-12-26.md`) |
| Review not recorded | `architecture.reviews_list` empty | Compliance review is a declared output; no level invented here |
| WBS open | 17 live nodes `open`, acceptance `met: false` | Work-package anchors #3871, #3872 carry the work |
| Charter live-pending | Design Board charter `prepared` | Recorded honestly; no live row claimed |
| Draft preliminary SoAW | `01a2b65a-bcfe-75d6-95a9-64e409ee9872` `draft` | The four live contracts are the approved chain |

## Exclusions

No application-service, component, interface or data subject is owned (`boundary` in the draft
contract body). Benefits are empty. No approval, baseline or verdict is manufactured.

## Open questions

| # | Question | Default |
|---|---|---|
| 1 | Which contract is the compliance-review subject for ARCH-PRELIM? | The live `delivery_contract` `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (contract body `compliance_method.subject`) |
| 2 | Does the preliminary draft SoAW `01a2b65a-…` supersede the live phase-A SoAW `01a2ab51-…`? | Not recorded; both exist as read back; no supersession link is set (`supersedes_id: null`) |

## Recommendation

The project is viable and its behavioural acceptance is green (4/4 scenarios). It is **not
closable**: the baseline is unapproved, no compliance review is recorded, the WBS is open and no
closure gate exists. Keep the row `active` and carry the work under anchors #3871 and #3872.
