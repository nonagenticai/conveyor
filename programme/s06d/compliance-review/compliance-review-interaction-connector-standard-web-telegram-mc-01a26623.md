---
document_id: "01a26623-ae0c-713d-b714-04fd6bafbb61"
version: 1
title: "Compliance Review — Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "artefact:S06d:compliance-review:78b6ea8fa85b8247"
category: "compliance-review"
published_at: "2026-12-11T18:04:43.772877+00:00"
---

# Compliance Review — Interaction connector standard — web, Telegram, MCP first

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "created_at": "2026-11-29T21:22:47.597846+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispatch_suite": "apps/server/tests/interaction_dispatch.rs",
        "manifest": "acceptance/programme/S06d.toml",
        "migration": "migrations/0038_s06d_connector_standard.sql",
        "policy_suite": "crates/api/tests/channel_policy.rs",
        "receipt": "docs/evidence/rework/S06d.json",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suite": "crates/api/tests/channel_inbound.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:22:47.597846+00:00",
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
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "created_at": "2026-11-29T21:22:47.597846+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispatch_suite": "apps/server/tests/interaction_dispatch.rs",
        "manifest": "acceptance/programme/S06d.toml",
        "migration": "migrations/0038_s06d_connector_standard.sql",
        "policy_suite": "crates/api/tests/channel_policy.rs",
        "receipt": "docs/evidence/rework/S06d.json",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suite": "crates/api/tests/channel_inbound.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:22:47.597846+00:00",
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
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "created_at": "2026-11-29T21:22:47.597846+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispatch_suite": "apps/server/tests/interaction_dispatch.rs",
        "manifest": "acceptance/programme/S06d.toml",
        "migration": "migrations/0038_s06d_connector_standard.sql",
        "policy_suite": "crates/api/tests/channel_policy.rs",
        "receipt": "docs/evidence/rework/S06d.json",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suite": "crates/api/tests/channel_inbound.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:22:47.597846+00:00",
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
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "created_at": "2026-11-29T21:22:47.597846+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispatch_suite": "apps/server/tests/interaction_dispatch.rs",
        "manifest": "acceptance/programme/S06d.toml",
        "migration": "migrations/0038_s06d_connector_standard.sql",
        "policy_suite": "crates/api/tests/channel_policy.rs",
        "receipt": "docs/evidence/rework/S06d.json",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suite": "crates/api/tests/channel_inbound.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:22:47.597846+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22930-66be-7a47-a273-f6fa6d503d5b: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "created_at": "2026-11-29T21:22:47.597846+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "dispatch_suite": "apps/server/tests/interaction_dispatch.rs",
        "manifest": "acceptance/programme/S06d.toml",
        "migration": "migrations/0038_s06d_connector_standard.sql",
        "policy_suite": "crates/api/tests/channel_policy.rs",
        "receipt": "docs/evidence/rework/S06d.json",
        "sha": "7c3690dfa0176f5607915d8e738cf13506a85d4c",
        "suite": "crates/api/tests/channel_inbound.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and it names every open package this pack resolves rather than leaving them implicit. The absent or partial records are std-delivery-user-stories-s06d:S06d, std-delivery-acceptance-criteria-s06d:S06d, std-delivery-definition-of-ready-s06d:S06d, std-delivery-definition-of-done-s06d:S06d, std-pmp-change-control-s06d:S06d, std-pmp-project-baseline-s06d:S06d, std-pmp-project-wbs-s06d:S06d, std-pmp-project-registers-s06d:S06d, std-togaf-delivery-contract-s06d:S06d, std-togaf-architecture-artifact-s06d:S06d, std-togaf-compliance-review-s06d:S06d and std-togaf-phase-g-s06d-g:S06d, with closed_without_closure_review:S06d carrying the missing closure review; the pack supplies the charter, baseline statement, WBS deliverable, five register kinds, seven Phase A\u2013D artefacts, delivery contract, Phase-G review, the four authored delivery documents, project brief, evidence output and closure review. The audit subject is the record at the 2026-11-28 snapshot, where the project row is closed and measured built; the tree proves the standard through the channel and interaction suites, and the plan's \u00a75 gate result at `99ed39f` plus the five-failure fix is the compiled evidence. The one limitation is recorded, not hidden: the full workspace suite was not repeated end-to-end after the fixes, although every affected binary was re-run green. No waiver is claimed and no check is weakened.",
      "id": "01a22930-66be-7a47-a273-f6fa6d503d5b",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "reviewed_at": "2026-11-29T21:22:47.597846+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T21:22:47.597846+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
