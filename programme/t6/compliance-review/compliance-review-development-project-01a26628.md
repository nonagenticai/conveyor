---
document_id: "01a26628-fc8d-7686-aefa-3f5f304763d3"
version: 1
title: "Compliance Review — Development project"
project: "T6"
unit: "artefact:T6:compliance-review:1226f856ed3166fb"
category: "compliance-review"
published_at: "2026-12-11T18:07:10.949804+00:00"
---

# Compliance Review — Development project

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "created_at": "2026-11-30T08:51:40.94826+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "receipt": "docs/evidence/rework/T6.json",
        "resolver_suite": "docs/evidence/2026-11-27-rollback-migration-boundary.md",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0068_development_project.sql",
        "suite": "crates/actions/tests/development_project.rs"
      },
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T08:51:40.94826+00:00",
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
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "created_at": "2026-11-30T08:51:40.94826+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "receipt": "docs/evidence/rework/T6.json",
        "resolver_suite": "docs/evidence/2026-11-27-rollback-migration-boundary.md",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0068_development_project.sql",
        "suite": "crates/actions/tests/development_project.rs"
      },
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T08:51:40.94826+00:00",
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
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "created_at": "2026-11-30T08:51:40.94826+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "receipt": "docs/evidence/rework/T6.json",
        "resolver_suite": "docs/evidence/2026-11-27-rollback-migration-boundary.md",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0068_development_project.sql",
        "suite": "crates/actions/tests/development_project.rs"
      },
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T08:51:40.94826+00:00",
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
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "created_at": "2026-11-30T08:51:40.94826+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "receipt": "docs/evidence/rework/T6.json",
        "resolver_suite": "docs/evidence/2026-11-27-rollback-migration-boundary.md",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0068_development_project.sql",
        "suite": "crates/actions/tests/development_project.rs"
      },
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T08:51:40.94826+00:00",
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
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "created_at": "2026-11-30T08:51:40.94826+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "receipt": "docs/evidence/rework/T6.json",
        "resolver_suite": "docs/evidence/2026-11-27-rollback-migration-boundary.md",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0068_development_project.sql",
        "suite": "crates/actions/tests/development_project.rs"
      },
      "findings": "The delivery is compliant with its contract: all six acceptance criteria are named by tests, the rollback refusal and record are proved by three scenarios and by the 2026-11-27 live exercise, and the coverage agrees at the merge head. One gap is recorded as other scope: the live exercise ran through the deployment repository, not conveyor's own applier.",
      "id": "01a22ba7-1af5-7cc9-8f2f-3483a0f0d0dc",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "reviewed_at": "2026-11-30T08:51:40.94826+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T08:51:40.94826+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
