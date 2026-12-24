---
document_id: "01a27591-ea8c-7554-bf5e-d2f37b3d40c8"
version: 1
title: "Compliance Review — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "artefact:S13:compliance-review:81c80bf10cdaf848"
category: "compliance-review"
published_at: "2026-12-14T17:38:43.196032+00:00"
---

# Compliance Review — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "created_at": "2026-11-29T21:32:53.802607+00:00",
      "evidence": {
        "catalogue_manifest": "seed/processes/manifest.yaml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispositions": "parity/n8n-dispositions.tsv",
        "finding": "v1-s13-1",
        "manifest": "acceptance/programme/S13.toml",
        "plan": "docs/plans/slices/S13-n8n-engine.md",
        "record": "docs/evidence/S13-ENGINE.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:32:53.802607+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "created_at": "2026-11-29T21:32:53.802607+00:00",
      "evidence": {
        "catalogue_manifest": "seed/processes/manifest.yaml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispositions": "parity/n8n-dispositions.tsv",
        "finding": "v1-s13-1",
        "manifest": "acceptance/programme/S13.toml",
        "plan": "docs/plans/slices/S13-n8n-engine.md",
        "record": "docs/evidence/S13-ENGINE.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:32:53.802607+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "created_at": "2026-11-29T21:32:53.802607+00:00",
      "evidence": {
        "catalogue_manifest": "seed/processes/manifest.yaml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispositions": "parity/n8n-dispositions.tsv",
        "finding": "v1-s13-1",
        "manifest": "acceptance/programme/S13.toml",
        "plan": "docs/plans/slices/S13-n8n-engine.md",
        "record": "docs/evidence/S13-ENGINE.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:32:53.802607+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "created_at": "2026-11-29T21:32:53.802607+00:00",
      "evidence": {
        "catalogue_manifest": "seed/processes/manifest.yaml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispositions": "parity/n8n-dispositions.tsv",
        "finding": "v1-s13-1",
        "manifest": "acceptance/programme/S13.toml",
        "plan": "docs/plans/slices/S13-n8n-engine.md",
        "record": "docs/evidence/S13-ENGINE.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:32:53.802607+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": "none recorded",
      "decision": "compliant",
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22939-a6bd-7ead-bcad-ff1cad4e15ae: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "created_at": "2026-11-29T21:32:53.802607+00:00",
      "evidence": {
        "catalogue_manifest": "seed/processes/manifest.yaml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispositions": "parity/n8n-dispositions.tsv",
        "finding": "v1-s13-1",
        "manifest": "acceptance/programme/S13.toml",
        "plan": "docs/plans/slices/S13-n8n-engine.md",
        "record": "docs/evidence/S13-ENGINE.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, change posture and WSJF deliverable. `std-togaf-architecture-artifact-s13:S13`, `std-togaf-compliance-review-s13:S13`, `std-togaf-delivery-contract-s13:S13` and `std-togaf-phase-g-s13-g:S13` resolve from the artefact index and set, this review, the delivery contract and the Phase-G record. `std-delivery-user-stories-s13:S13`, `std-delivery-acceptance-criteria-s13:S13`, `std-delivery-definition-of-ready-s13:S13` and `std-delivery-definition-of-done-s13:S13` resolve from the four authored delivery documents in this pack. `v1-s13-1:S13` is P1 CODE and is not resolved by a record pack: the plan marks the slice built while `seed/processes/workflows/` is 'not blocked, not shipped', so the call step's workflow limb has no catalogue path outside hand-created rows. Its route is to ship a minimal reusable workflow catalogue with a test, or to withdraw the built claim for that item; the ledger gains resolved_by with the commit, test and evidence only when one of those lands, and this pack does not claim the code shipped.",
      "id": "01a22939-a6bd-7ead-bcad-ff1cad4e15ae",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "reviewed_at": "2026-11-29T21:32:53.802607+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:32:53.802607+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
