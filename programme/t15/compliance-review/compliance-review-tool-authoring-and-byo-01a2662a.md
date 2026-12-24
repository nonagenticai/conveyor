---
document_id: "01a2662a-5b7d-710c-a5cc-8229e9ab238c"
version: 1
title: "Compliance Review — Tool authoring and BYO"
project: "T15"
unit: "artefact:T15:compliance-review:fe8f2e70f7c17a83"
category: "compliance-review"
published_at: "2026-12-11T18:07:45.914258+00:00"
---

# Compliance Review — Tool authoring and BYO

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "created_at": "2026-11-30T12:32:26.188739+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/T15/closure-review.md \u00a7 Decision",
        "manifest": "acceptance/programme/T15.toml",
        "plan": "docs/SPEC_V2.md \u00a712",
        "sha": "7f0fed9447c2cdfd42604378c132ebd698ab3bbd"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T12:32:26.188739+00:00",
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
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "created_at": "2026-11-30T12:32:26.188739+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/T15/closure-review.md \u00a7 Decision",
        "manifest": "acceptance/programme/T15.toml",
        "plan": "docs/SPEC_V2.md \u00a712",
        "sha": "7f0fed9447c2cdfd42604378c132ebd698ab3bbd"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T12:32:26.188739+00:00",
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
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "created_at": "2026-11-30T12:32:26.188739+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/T15/closure-review.md \u00a7 Decision",
        "manifest": "acceptance/programme/T15.toml",
        "plan": "docs/SPEC_V2.md \u00a712",
        "sha": "7f0fed9447c2cdfd42604378c132ebd698ab3bbd"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T12:32:26.188739+00:00",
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
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "created_at": "2026-11-30T12:32:26.188739+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/T15/closure-review.md \u00a7 Decision",
        "manifest": "acceptance/programme/T15.toml",
        "plan": "docs/SPEC_V2.md \u00a712",
        "sha": "7f0fed9447c2cdfd42604378c132ebd698ab3bbd"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T12:32:26.188739+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22c71-361f-7f6e-84b6-6956c609bf6e: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "created_at": "2026-11-30T12:32:26.188739+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/T15/closure-review.md \u00a7 Decision",
        "manifest": "acceptance/programme/T15.toml",
        "plan": "docs/SPEC_V2.md \u00a712",
        "sha": "7f0fed9447c2cdfd42604378c132ebd698ab3bbd"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. At the current baseline the register (generated 2026-11-28T12:46:29Z at 4f771d53) carries 3 open T15 packages: it clears contract_missing:T15 through the delivery contract and mandatory_artefacts:T15 through the seven A-D artefacts, the Statement of Architecture Work, the charter and both declared output bodies. The 2026-11-25 receipt also named seven P2 standard packages (change-control, project-baseline, project-registers, project-wbs, architecture-artifact, compliance-review, phase-g); they are no longer open at this baseline, but the pack still authors their subjects through the charter, the scope, schedule and cost baselines the factory takes, the registers, the WBS, the nine authored documents, the contract (including its change-control clause) and this review. It does not clear project_in_unauthorised_tranche:T15: that P0 is the programme owner's authorisation act, which #1044 records, and no pack may claim it. The manifest is reconciled to the record's closed status: the T15-project pin reads closed and the gate text states the delivered acceptance with the closure review, rather than the stale statement that the project is not built.",
      "id": "01a22c71-361f-7f6e-84b6-6956c609bf6e",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "reviewed_at": "2026-11-30T12:32:26.188739+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T12:32:26.188739+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
