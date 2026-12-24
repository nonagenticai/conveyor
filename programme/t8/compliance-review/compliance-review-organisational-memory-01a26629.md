---
document_id: "01a26629-ad0e-7283-8db1-8082a49f710e"
version: 1
title: "Compliance Review — Organisational memory"
project: "T8"
unit: "artefact:T8:compliance-review:456fae207960fe21"
category: "compliance-review"
published_at: "2026-12-11T18:07:26.200155+00:00"
---

# Compliance Review — Organisational memory

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22bb1-898c-7801-ac3d-a0bee68e2e47",
      "created_at": "2026-11-30T09:04:38.641974+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T8.toml",
        "receipt": "docs/evidence/rework/T8.json",
        "resolver_suite": "crates/store/tests/lesson.rs",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0069_lesson_lifecycle.sql",
        "suite": "crates/actions/tests/lessons.rs"
      },
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T09:04:38.641974+00:00",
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
      "contract_id": "01a22bb1-898c-7801-ac3d-a0bee68e2e47",
      "created_at": "2026-11-30T09:04:38.641974+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T8.toml",
        "receipt": "docs/evidence/rework/T8.json",
        "resolver_suite": "crates/store/tests/lesson.rs",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0069_lesson_lifecycle.sql",
        "suite": "crates/actions/tests/lessons.rs"
      },
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T09:04:38.641974+00:00",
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
      "contract_id": "01a22bb1-898c-7801-ac3d-a0bee68e2e47",
      "created_at": "2026-11-30T09:04:38.641974+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T8.toml",
        "receipt": "docs/evidence/rework/T8.json",
        "resolver_suite": "crates/store/tests/lesson.rs",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0069_lesson_lifecycle.sql",
        "suite": "crates/actions/tests/lessons.rs"
      },
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T09:04:38.641974+00:00",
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
      "contract_id": "01a22bb1-898c-7801-ac3d-a0bee68e2e47",
      "created_at": "2026-11-30T09:04:38.641974+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T8.toml",
        "receipt": "docs/evidence/rework/T8.json",
        "resolver_suite": "crates/store/tests/lesson.rs",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0069_lesson_lifecycle.sql",
        "suite": "crates/actions/tests/lessons.rs"
      },
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T09:04:38.641974+00:00",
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
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22bb2-f8c5-70d8-8bcd-a550fecaab08: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22bb1-898c-7801-ac3d-a0bee68e2e47",
      "created_at": "2026-11-30T09:04:38.641974+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T8.toml",
        "receipt": "docs/evidence/rework/T8.json",
        "resolver_suite": "crates/store/tests/lesson.rs",
        "sha": "4115873f465ccc028e97ad9a0646d44067b5fc93",
        "start_suite": "migrations/0069_lesson_lifecycle.sql",
        "suite": "crates/actions/tests/lessons.rs"
      },
      "findings": "The delivery is compliant with its contract: the one-reference refusal is enforced both in the action and in the database, promotion requires two independent references and a person's review, and a bad run's lesson is recorded without becoming doctrine. The T7 incident-reference limitation is recorded as another project's scope, not as a gap in this delivery.",
      "id": "01a22bb2-f8c5-70d8-8bcd-a550fecaab08",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "reviewed_at": "2026-11-30T09:04:38.641974+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T09:04:38.641974+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
