---
document_id: "01a2757d-b27a-74d8-8316-48688be3ed52"
version: 1
title: "Compliance review — T9 against the live Statement of Architecture Work"
project: "T9"
unit: "#387"
category: "compliance-review"
published_at: "2026-12-14T17:04:07.976158+00:00"
---

# Compliance review — T9 TOGAF ADM capability (Phase G, retrospective, 2026-11-24)

## Relationship

The review records the single level compliant for project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d against the live Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2, through the record, against the live delivery contract 01a20280-25ea-759d-8f96-51980017b97e. It sits beside three recorded reviews: 01a1f357-69eb-7716-811e-ce22ea93d496 (2026-11-19, against the superseded SoAW 01a1f2c2-0e1a-787f-9011-46b424d1ec71), 01a20284-debf-7149-ba0d-d59c876255f7 (2026-11-22, against the delivery contract) and (2026-11-24, against the live SoAW), each level compliant. The reviewer is conveyor-approver, an identity distinct from the requester, and the evidence is the acceptance manifest acceptance/programme/T9.toml.

## Findings

The record satisfies the gate's artefact, contract, baseline and level clauses: seven approved A–D artefacts, two live contracts with the predecessor retained as superseded, one scope baseline 01a20280-71de-7b06-9086-ae0158bfd36f taken 2026-11-22T09:05:00Z, and one level per review. It does not support a stronger level. Open finding v1-p81-6 records that Phase H enforces existence rather than exactly one typed outcome, and the plan-named `togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` is absent at HEAD; v1-p81-4, v1-p81-5, v1-w2a-3, v1-w2a-4 and v1-w2a-6 remain open on board drafting, artefact and link integrity, profile adoption, contract supersession and phase-evidence reporting. No runtime run of the `/design/adm` surface or `adm.spec.ts` is in the facts, the plan fragment docs/SPEC_V2.md#12 is still draft, the tranche row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce has no reviews and no review date, and no Architecture Board minutes are recorded. It equally does not support non_conformant: no review records an unmet clause.

## Waivers

No waiver is granted and none is claimed. Each open finding is carried as a work package with an acceptance clause, not accepted as a deviation from the contract, so the level stays compliant rather than waived. The published waiver 01a1f2e0-d72c-776e-b137-a48ad1560663 records the empty register at 2026-11-19, and the waiver action refuses a record without an accepting owner and a reassessment date, proved by `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`. A future waiver must name the accepting asset owner, the reason, the additional cost and risk, and the review date.

## Decision

Record the level compliant for T9's delivery against the live Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2 at the 2026-11-24 rework snapshot. The project may close on the programme's P0-only product gate because no open P0 finding remains; the six P1/P2 findings stay visible in the conformance ledger and are owned by the programme architect (conveyor-e2e) with review dates at the next tranche review. The decision is retrospective and does not supersede the three recorded reviews or attest contemporaneous intent; the closure review records the re-close on this evidence.
