---
document_id: "01a27596-729f-7189-800d-86b53d274355"
version: 1
title: "Compliance Review — Eval builder"
project: "S19"
unit: "artefact:S19:compliance-review:1691ce8f708e1965"
category: "compliance-review"
published_at: "2026-12-14T17:40:21.623855+00:00"
---

# Compliance Review — Eval builder

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "created_at": "2026-11-29T21:42:36.567115+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "the twelve-checks gate of docs/plans/slices/S19-eval-builder.md#7",
        "manifest": "acceptance/programme/S19.toml",
        "plan": "docs/plans/slices/S19-eval-builder.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suites": [
          "conveyor-store eval_schema",
          "conveyor-store eval_signoff_idx",
          "conveyor-actions eval_signoff_gate",
          "conveyor-domain eval_isolation",
          "conveyor-api eval_heldout",
          "conveyor-store eval_slot",
          "conveyor-store eval_constraints",
          "conveyor-server eval_controls",
          "conveyor-actions registry"
        ]
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:42:36.567115+00:00",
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
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "created_at": "2026-11-29T21:42:36.567115+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "the twelve-checks gate of docs/plans/slices/S19-eval-builder.md#7",
        "manifest": "acceptance/programme/S19.toml",
        "plan": "docs/plans/slices/S19-eval-builder.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suites": [
          "conveyor-store eval_schema",
          "conveyor-store eval_signoff_idx",
          "conveyor-actions eval_signoff_gate",
          "conveyor-domain eval_isolation",
          "conveyor-api eval_heldout",
          "conveyor-store eval_slot",
          "conveyor-store eval_constraints",
          "conveyor-server eval_controls",
          "conveyor-actions registry"
        ]
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:42:36.567115+00:00",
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
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "created_at": "2026-11-29T21:42:36.567115+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "the twelve-checks gate of docs/plans/slices/S19-eval-builder.md#7",
        "manifest": "acceptance/programme/S19.toml",
        "plan": "docs/plans/slices/S19-eval-builder.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suites": [
          "conveyor-store eval_schema",
          "conveyor-store eval_signoff_idx",
          "conveyor-actions eval_signoff_gate",
          "conveyor-domain eval_isolation",
          "conveyor-api eval_heldout",
          "conveyor-store eval_slot",
          "conveyor-store eval_constraints",
          "conveyor-server eval_controls",
          "conveyor-actions registry"
        ]
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:42:36.567115+00:00",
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
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "created_at": "2026-11-29T21:42:36.567115+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "the twelve-checks gate of docs/plans/slices/S19-eval-builder.md#7",
        "manifest": "acceptance/programme/S19.toml",
        "plan": "docs/plans/slices/S19-eval-builder.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suites": [
          "conveyor-store eval_schema",
          "conveyor-store eval_signoff_idx",
          "conveyor-actions eval_signoff_gate",
          "conveyor-domain eval_isolation",
          "conveyor-api eval_heldout",
          "conveyor-store eval_slot",
          "conveyor-store eval_constraints",
          "conveyor-server eval_controls",
          "conveyor-actions registry"
        ]
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:42:36.567115+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22942-8b1e-716b-87f1-5eb8830dd84f: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "created_at": "2026-11-29T21:42:36.567115+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "the twelve-checks gate of docs/plans/slices/S19-eval-builder.md#7",
        "manifest": "acceptance/programme/S19.toml",
        "plan": "docs/plans/slices/S19-eval-builder.md",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suites": [
          "conveyor-store eval_schema",
          "conveyor-store eval_signoff_idx",
          "conveyor-actions eval_signoff_gate",
          "conveyor-domain eval_isolation",
          "conveyor-api eval_heldout",
          "conveyor-store eval_slot",
          "conveyor-store eval_constraints",
          "conveyor-server eval_controls",
          "conveyor-actions registry"
        ]
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delivery-definition-of-ready-s19:S19 and std-delivery-definition-of-done-s19:S19; and the partial TOGAF artefacts std-togaf-architecture-artifact-s19:S19, std-togaf-compliance-review-s19:S19 and std-togaf-phase-g-s19-g:S19. The tranche-8 cards closure_outputs_undeclared:tranche-8, unpublished_declared_output:tranche-8 and wbs_absent:tranche-8 are answered by the two declared outputs and the WBS deliverable this pack authors, and the project-scoped register's unpublished_declared_output:S19 and wbs_absent:S19 by the same rows. project_in_unauthorised_tranche:S19 is not a content pack's to discharge: only the programme owner's gate decision can authorise the tranche, and it is recorded open rather than papered over. The pack does not claim the product's twelve-step gate has been re-run at this snapshot; acceptance/programme/S19.toml is the acceptance and the build lane's preflight is the compile verdict.",
      "id": "01a22942-8b1e-716b-87f1-5eb8830dd84f",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "reviewed_at": "2026-11-29T21:42:36.567115+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:42:36.567115+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
