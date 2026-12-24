---
document_id: "01a2758d-0a16-77bd-bb01-96b800826672"
version: 1
title: "Compliance Review — Operations"
project: "T7"
unit: "artefact:T7:compliance-review:b6daf9e34652b15b"
category: "compliance-review"
published_at: "2026-12-14T17:35:25.135336+00:00"
---

# Compliance Review — Operations

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "created_at": "2026-11-29T17:21:27.923198+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T7.toml",
        "build_record": "docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24); fixes at ca155fada",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:21:27.923198+00:00",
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
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "created_at": "2026-11-29T17:21:27.923198+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T7.toml",
        "build_record": "docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24); fixes at ca155fada",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:21:27.923198+00:00",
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
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "created_at": "2026-11-29T17:21:27.923198+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T7.toml",
        "build_record": "docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24); fixes at ca155fada",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:21:27.923198+00:00",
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
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "created_at": "2026-11-29T17:21:27.923198+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T7.toml",
        "build_record": "docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24); fixes at ca155fada",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:21:27.923198+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22853-7744-75ec-b7cf-8650663d66b6: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "created_at": "2026-11-29T17:21:27.923198+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T7.toml",
        "build_record": "docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24); fixes at ca155fada",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the operations delivery was executed and merged, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is active at version 12 (track v2, ADM phase G, capability plateau, tranche 5) with meta.measured_status built; it carries a scope baseline and a charter but no contract, Phase A\u2013D artefact set, Phase-G review or closure evidence. The delivery evidence is PR #438 (the incident lifecycle, the four write verbs and the postmortem) and PR #434 (the /operations console), plus docs/evidence/record/evidence/T7-acceptance.md: 31 tests pass on 2026-11-24 and the clause map covers every \u00a712 T7 clause. The two P1 findings the fresh snapshot found unresolved are fixed at ca155fada: v1-w1b-4 (dual control and a recorded dry run at the invoke boundary) and v1-w3a-5 (a no-action mitigation that lets a zero-write incident be postmortemed and resolved); their tests are in destructive_gate.rs, ops.rs and ops_write.rs. The live cluster proof scripts/ops-live-proof.sh did not run: the operator CLI is absent on this box and the deployed conveyor was older than the lane. The manifest's gate is the executed suite, as T7-acceptance.md states; the live clause is carried as a deploy-bound open item, not rounded up. The seed says closed and the record is active; this rework closes the project through the one gate, which resolves the seed/live drift. The residual v1-u5-copilot-gate-quorum finding remains S10's, not T7's. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review, the project-brief/evidence outputs and the closure review. A non-conformant level would require a waiver the programme forbids; the honest residue is the deploy-bound live proof and the S10 finding.",
      "id": "01a22853-7744-75ec-b7cf-8650663d66b6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "reviewed_at": "2026-11-29T17:21:27.923198+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:21:27.923198+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
