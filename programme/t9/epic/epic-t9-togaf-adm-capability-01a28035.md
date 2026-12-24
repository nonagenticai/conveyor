---
document_id: "01a28035-41d1-748e-83a5-3c533295e31b"
version: 1
title: "Epic — T9 TOGAF ADM capability"
project: "T9"
unit: "T9"
category: "epic"
published_at: "2026-12-16T18:55:51.583856+00:00"
---

# Epic — T9 TOGAF ADM capability

## Epic

T9 delivers the TOGAF ADM capability of SPEC_V2 §12: an architecture project passes Preliminary
and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a
mandatory artefact is refused; a delivery project without a live contract is refused at design; a
compliance review records one level and a waiver names its owner and review date; an H review
produces exactly one change or kata.

The capability is eleven tables, 26 actions, phase gates, contracts and compliance: the
Preliminary phase record (architecture principles, tailored ADM profile, artefact standard and
repository, Architecture Board and governance), the architecture project type, phases A–H with
typed artefacts and contracts, and delivery-project compliance and waivers. The live project row
`01a1d039-0d35-7bd1-945d-cea12c5dfd6d` records `measured_status: built`, phase G, tranche 4, and
the executable capability check `T9-adm-gate` passes (5 clauses, 14 bound tests).

## Features

| Feature | Acceptance | Test / evidence |
|---|---|---|
| An architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live | phases A to F pass in order; a draft artefact or superseded contract refuses phase progress | `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `crates/api/tests/togaf_architecture_phases.rs::phase_progress_refuses_a_draft_artefact_and_a_superseded_contract` |
| A phase missing a mandatory artefact is refused | a draft artefact refuses the contract; the mandatory gate regression holds | `crates/api/tests/togaf_architecture_phases.rs::a_draft_artefact_refuses_the_contract`, `crates/actions/tests/architecture_tailoring.rs::mandatory_gate_regression` |
| A delivery project without a live contract is refused at design | a delivery project with no contract cannot pass design; a superseded contract refuses design; a live contract opens it | `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `crates/api/tests/togaf_delivery_design_gate.rs::a_superseded_contract_refuses_design`, `crates/api/tests/togaf_delivery_design_gate.rs::a_live_contract_opens_the_design_gate` |
| A compliance review records one level and a waiver names its owner and review date | one level per review; waivers carry project and computed status; a high-risk waiver needs the Board | `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`, `crates/actions/tests/togaf_phase_g.rs::waivers_are_listed_with_their_project_and_computed_status`, `crates/actions/tests/togaf_phase_g.rs::a_high_risk_waiver_needs_the_board` |
| An H review produces exactly one change or kata | a scope change produces a change register row; an unrecorded review refuses the gate; a second phase-H outcome is refused; a systemic finding produces a kata candidate | `crates/api/tests/togaf_h_change.rs::a_scope_change_produces_a_change_register_row`, `crates/api/tests/togaf_h_change.rs::an_unrecorded_review_refuses_the_gate`, `crates/api/tests/togaf_h_change.rs::a_second_phase_h_outcome_is_refused`, `crates/api/tests/togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` |

## Enablers

- The TOGAF ADM capability in the Rust action registry: eleven tables, 26 actions, the
  Preliminary/A–H phase gates, architecture contracts and board decisions, and a single PostgreSQL
  store on unversioned `/api/actions/architecture.*` routes.
- The typed artefact standard and architecture repository; the Architecture Board and the
  distinct-approver rule for contract approvals and compliance levels.
- Delivery-project compliance and waivers: one recorded compliance level per review, and a dated
  waiver with a named owner and review date.
- The executable acceptance instrument: `acceptance/programme/T9.toml` with
  `scripts/check-t9-adm-gate.py --self-test`, mapping every clause of the declared gate to the
  named tests above and validating the fresh-evidence receipt.
- The delivery contract `01a27ffa-0dc5-71cd-acde-b593a99528e0` (reissued, supersedes
  `01a23ac9-2936-76c2-a49d-f66cf6031889`) and its Phase-G review
  `01a27ffb-4844-783b-a7ae-e44b0aeaabd4` (level compliant), recorded under the published standing
  delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 13 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 8 |
| **WSJF** | **(10 + 13 + 10) / 8 = 4.125** |

The inputs are the tranche-4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e` record
for T9; the accepted WBS deliverable carries the capability's own 13 / 8 / 13 / 13 re-estimate.
The tranche-4 PI plan `01a202a1-dbb9-7e49-b64a-cf97c3fab095` delivers T9 and T10 first, then T4,
T14, T16, S05, S07 and S09.

## Dependencies

Upstream (T9 needs, kind `needs`): T1 Plan spine (`01a1d039-0d32-7c81-8365-371217d16ef7`), T3 PM
job (`01a1d039-0d33-7915-8833-75f4dc31cc07`) and P0 Programme definition
(`01a1dcb8-d24b-76de-b901-56fd56e001bc`).

Downstream (T9 blocks): T12 One organisation loop (`01a1d039-0d36-7de8-891c-4d3dcf110cf5`), T19F
Decision-forum governance (follow-on) (`01a210ba-b6cb-76cc-82a3-a2b45cfb498f`) and T20 Org charts,
the chain of command and RACI (`01a249bc-6380-7de8-bf09-8367397aa880`).

## PI objectives

The tranche-4 PI plan cadence `01a202a1-dbb9-7e49-b64a-cf97c3fab095` commits T9 to:

- **O1** (committed, business value 10): "The tranche-4 record sets are evidenced and their
  manifests green: T9 and T10 first (PI plan, PI objectives, retro lesson), then T4, T14, T16,
  S05, S07 and S09."
- **O2** (committed, business value 9): "The seven deep-review findings are packages and their
  fixes land: the governed_assets family, the action-registry and licensing projections, the
  shared_config and retro-lesson record writes, the register-field standard and the T18 harness."
- **O3** (committed, business value 8): "The v1 verdict is re-executed at the head: every absent or
  partial slice is packaged, and the eight record-only receipts gain an executed SPEC proof."
- **O4** (committed, business value 7): "The CODE P0 and P1 bundles execute: every closed package
  names a commit and a test, and the register's open CODE count falls."

## Demo evidence

The accepted WBS deliverable "The TOGAF ADM capability — eleven tables, 26 actions, phase gates,
contracts and compliance" (`01a20280-6f4b-77f0-87af-4e4a98414be5`) carries a demo credit from the
tranche-4 demo cadence `01a22792-6752-7757-800e-3f4a35c95177`, credited 2026-11-29T13:50:36Z:
credit `01a22792-6b33-7744-8d99-769856639772`. The demonstration is the five feature scenarios in
the table above: the Preliminary/A–F gate, refusal of a missing mandatory artefact, refusal of a
delivery design without a live contract, the single compliance level and dated waiver, and the
phase-H review producing exactly one change or kata. The published acceptance evidence is document
`01a2757d-ac97-7031-88eb-0edca03a845b` ("T9 — Evidence"), and the executable gate check
`T9-adm-gate` exits 0 with 5 clauses and 14 tests mapped and bound.

## Inspect & adapt

The tranche-4 retrospective produced lesson `01a22211-c87c-797e-868c-0830442f078b`: a shared
target directory can serve a stale rlib from another worktree, so touch the source trees or build
from a clean target before trusting a compile verdict; evidence: `46f79dc4` merge of main,
`8bb124ab` merge of the lane, `bf41733f` board at the clean replay and
`docs/evidence/record/journal.jsonl`.

The 2026-12-16 acceptance repair (issue #2909) reopened T9 on the measured P1/P2 gaps: the Phase-G
review cited the unpublished standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the
delivery contract was reissued under the published replacement
`01a2757d-d272-74c5-ba5e-0c063c799f5b` with the same compliant verdict recorded on the new live
contract, the executable `T9-adm-gate` clause-bound check was bound into the manifest, and the
live row was reopened to `active` (version 20). This epic records the capability that is now
proved; output commit provenance is recorded by the shared pack mechanism from the snapshot
manifest's `git_sha`.

## Links

- Project: T9 TOGAF ADM capability `01a1d039-0d35-7bd1-945d-cea12c5dfd6d` (active), programme
  `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 4 `01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce`.
- Plan and acceptance: `docs/SPEC_V2.md` §12, `docs/plans/T9-architecture-capability.md`,
  `acceptance/programme/T9.toml`, `scripts/check-t9-adm-gate.py`.
- Contracts and review: delivery contract `01a27ffa-0dc5-71cd-acde-b593a99528e0` (supersedes
  `01a23ac9-2936-76c2-a49d-f66cf6031889`), Phase-G review `01a27ffb-4844-783b-a7ae-e44b0aeaabd4`;
  published delivery-contract output `01a275aa-3326-7712-ab8f-bbdc7f288134`.
- Published record: acceptance evidence `01a2757d-ac97-7031-88eb-0edca03a845b`, project brief
  `01a2757e-626a-7023-b762-13dc6dea2d51`, project WBS `01a2757f-4987-72c0-b169-229bfcfd0363`,
  project dossier `01a2759c-4d52-74b1-b0b5-3bd012b8cf86`, closure review
  `01a2757d-ad68-7673-b5b7-d44bec3517b7`.
- Issues: #1286, #2782, #2783, #2784, #2787, #2909.
- Evidence: `docs/evidence/rework/T9.json` and `docs/evidence/rework/T9/`.
