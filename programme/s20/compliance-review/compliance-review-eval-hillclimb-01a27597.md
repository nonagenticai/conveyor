---
document_id: "01a27597-1196-716c-8fde-e8e401e8d92e"
version: 1
title: "Compliance Review — Eval hillclimb"
project: "S20"
unit: "artefact:S20:compliance-review:5c0640ed953aecf2"
category: "compliance-review"
published_at: "2026-12-14T17:41:07.347919+00:00"
---

# Compliance Review — Eval hillclimb

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "created_at": "2026-11-30T06:42:28.519713+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/slices/S20-eval-hillclimb.md \u00a77 Gate",
        "manifest": "acceptance/programme/S20.toml",
        "plan": "docs/plans/slices/S20-eval-hillclimb.md",
        "sha": "c105ae74ea8d24797936ce4a8b874f9932a54b58"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T06:42:28.519713+00:00",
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
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "created_at": "2026-11-30T06:42:28.519713+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/slices/S20-eval-hillclimb.md \u00a77 Gate",
        "manifest": "acceptance/programme/S20.toml",
        "plan": "docs/plans/slices/S20-eval-hillclimb.md",
        "sha": "c105ae74ea8d24797936ce4a8b874f9932a54b58"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T06:42:28.519713+00:00",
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
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "created_at": "2026-11-30T06:42:28.519713+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/slices/S20-eval-hillclimb.md \u00a77 Gate",
        "manifest": "acceptance/programme/S20.toml",
        "plan": "docs/plans/slices/S20-eval-hillclimb.md",
        "sha": "c105ae74ea8d24797936ce4a8b874f9932a54b58"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T06:42:28.519713+00:00",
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
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "created_at": "2026-11-30T06:42:28.519713+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/slices/S20-eval-hillclimb.md \u00a77 Gate",
        "manifest": "acceptance/programme/S20.toml",
        "plan": "docs/plans/slices/S20-eval-hillclimb.md",
        "sha": "c105ae74ea8d24797936ce4a8b874f9932a54b58"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T06:42:28.519713+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22b30-cf89-7a71-95c0-617d3cae2afe: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "created_at": "2026-11-30T06:42:28.519713+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gate": "docs/plans/slices/S20-eval-hillclimb.md \u00a77 Gate",
        "manifest": "acceptance/programme/S20.toml",
        "plan": "docs/plans/slices/S20-eval-hillclimb.md",
        "sha": "c105ae74ea8d24797936ce4a8b874f9932a54b58"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves or leaves standing rather than leaving them implicit. The derived register's measured set for S20 is 5 open packages: the P0 project_in_unauthorised_tranche, and the four P1s closed_without_closure_review, closure_outputs_undeclared, unpublished_declared_output and mandatory_artefacts. The pack supplies the lifecycle record for closed_without_closure_review:S20 and closure_outputs_undeclared:S20 \u2014 the row carries status closed with meta.closure_outputs empty and gains the closure review and the closure this pack authors \u2014 and it authors both declared outputs, project-brief and evidence, which is the unpublished_declared_output:S20 package. It carries the seven Phase A\u2013D artefacts required by mandatory_artefacts:S20, the five register kinds, the WBS deliverable, the delivery contract and this Phase-G review. It does not clear project_in_unauthorised_tranche:S20, which is P0 and clears only on the sponsoring group's authorisation of tranche 9. It makes no claim that any retired gate command ran: the plan's \u00a77 still names rbuild --gate, the owner retired rbuild on 2026-11-20, and the compile and lint verdict's route is the repository's GitHub-hosted preflight workflow. The record at the 2026-11-28 snapshot marks the project closed and measured built, and the tree carries the migration, the modules and the suites the plan names. No waiver is claimed, no check is weakened, and the manifest gains the two closure checks (closure_outputs and closure_gate) that make this closure provable.",
      "id": "01a22b30-cf89-7a71-95c0-617d3cae2afe",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "reviewed_at": "2026-11-30T06:42:28.519713+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T06:42:28.519713+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
