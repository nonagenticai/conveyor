---
document_id: "01a2758c-2219-7247-93fb-c188158621d3"
version: 1
title: "Compliance Review — Native benchmark harness"
project: "S17"
unit: "artefact:S17:compliance-review:e423d79a7e65dd70"
category: "compliance-review"
published_at: "2026-12-14T17:34:45.667691+00:00"
---

# Compliance Review — Native benchmark harness

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "created_at": "2026-11-29T17:03:17.28475+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S17.toml",
        "build_record": "docs/evidence/S17-CORE.md (2026-11-09 build, 2026-11-22 live compute-1 run)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:03:17.28475+00:00",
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
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "created_at": "2026-11-29T17:03:17.28475+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S17.toml",
        "build_record": "docs/evidence/S17-CORE.md (2026-11-09 build, 2026-11-22 live compute-1 run)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:03:17.28475+00:00",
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
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "created_at": "2026-11-29T17:03:17.28475+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S17.toml",
        "build_record": "docs/evidence/S17-CORE.md (2026-11-09 build, 2026-11-22 live compute-1 run)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:03:17.28475+00:00",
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
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "created_at": "2026-11-29T17:03:17.28475+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S17.toml",
        "build_record": "docs/evidence/S17-CORE.md (2026-11-09 build, 2026-11-22 live compute-1 run)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:03:17.28475+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22842-d32c-7a5f-87af-1d9001e575f1: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "created_at": "2026-11-29T17:03:17.28475+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S17.toml",
        "build_record": "docs/evidence/S17-CORE.md (2026-11-09 build, 2026-11-22 live compute-1 run)",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "sha": "9a9e9eccdd3b006568e7f6fd9aea743cc1babfe2"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the 2026-11-09 build and the 2026-11-22 live sandbox run were measured, but no contemporaneous lifecycle review exists, and that absence is carried as the project's open record item rather than as non-conformance. At the 2026-11-27 snapshot the project row is status closed at version 10 (track v1, ADM phase G, delivery plateau, tranche 5) with meta.measured_status built; before this run it had no charter, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no gate receipt. The product evidence is docs/evidence/S17-CORE.md: the banked parity oracle reproduces 555/555 graded rows; the gold control is 50/50 and the empty control 0/50; the golden eval scripts are 50/50; conveyor-domain --lib benchmark is 34/34; benchmark_rls is 1/1; benchmark_jobs is 8/8 and prune 13/13. The live run on 2026-11-22 ran apps/server/tests/sandbox_live.rs against compute-1: Job swb-7fa599e09fc0-conveyor-live-proof was scheduled to compute-1, terminal Succeeded, its log carried the apply marker and 'conveyor sandbox live proof', and the Job and its pod were deleted. The v1-s17-1 finding ('no test artifact') is resolved at bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74 by the merged test and that recorded run; the ledger now verifies as a whole. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the delivery contract, this review and the project-brief/evidence outputs. S17 stays active: its manifest expects active, the two open risks (the S18 arm and the grading-node dependency) stay managed, and the tranche review decides the closure.",
      "id": "01a22842-d32c-7a5f-87af-1d9001e575f1",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "reviewed_at": "2026-11-29T17:03:17.28475+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:03:17.28475+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
