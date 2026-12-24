---
document_id: "01a27598-32d1-724e-9141-9c7280a679bf"
version: 1
title: "Compliance Review — Kata"
project: "T5"
unit: "artefact:T5:compliance-review:142937a986981386"
category: "compliance-review"
published_at: "2026-12-14T17:42:25.338373+00:00"
---

# Compliance Review — Kata

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "created_at": "2026-11-30T07:43:55.453202+00:00",
      "evidence": {
        "closure_review": "docs/plans/T5/closure-review.md",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T5.toml",
        "merges": "7e617673 (PR #636), f8c82c68 (PR #654)",
        "migrations": "migrations/0066_kata.sql, migrations/0067_kata_gate.sql",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "crates/actions/tests/kata_{open,measure,revert,adopt,gets,union,benchmark}.rs"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:43:55.453202+00:00",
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
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "created_at": "2026-11-30T07:43:55.453202+00:00",
      "evidence": {
        "closure_review": "docs/plans/T5/closure-review.md",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T5.toml",
        "merges": "7e617673 (PR #636), f8c82c68 (PR #654)",
        "migrations": "migrations/0066_kata.sql, migrations/0067_kata_gate.sql",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "crates/actions/tests/kata_{open,measure,revert,adopt,gets,union,benchmark}.rs"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:43:55.453202+00:00",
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
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "created_at": "2026-11-30T07:43:55.453202+00:00",
      "evidence": {
        "closure_review": "docs/plans/T5/closure-review.md",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T5.toml",
        "merges": "7e617673 (PR #636), f8c82c68 (PR #654)",
        "migrations": "migrations/0066_kata.sql, migrations/0067_kata_gate.sql",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "crates/actions/tests/kata_{open,measure,revert,adopt,gets,union,benchmark}.rs"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:43:55.453202+00:00",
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
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "created_at": "2026-11-30T07:43:55.453202+00:00",
      "evidence": {
        "closure_review": "docs/plans/T5/closure-review.md",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T5.toml",
        "merges": "7e617673 (PR #636), f8c82c68 (PR #654)",
        "migrations": "migrations/0066_kata.sql, migrations/0067_kata_gate.sql",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "crates/actions/tests/kata_{open,measure,revert,adopt,gets,union,benchmark}.rs"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:43:55.453202+00:00",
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
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22b69-1223-749e-80d1-cf16176f2cb6: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "created_at": "2026-11-30T07:43:55.453202+00:00",
      "evidence": {
        "closure_review": "docs/plans/T5/closure-review.md",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T5.toml",
        "merges": "7e617673 (PR #636), f8c82c68 (PR #654)",
        "migrations": "migrations/0066_kata.sql, migrations/0067_kata_gate.sql",
        "sha": "3b18ffbd6e910c8402fe31ba7d2e5cf767d4b753",
        "suite": "crates/actions/tests/kata_{open,measure,revert,adopt,gets,union,benchmark}.rs"
      },
      "findings": [
        {
          "code": "PG-1",
          "note": "The delivered kata gate is evidenced by the five test suites and migrations 0066/0067; the closure review reproduces the outcome-vs-acceptance table."
        },
        {
          "code": "PG-2",
          "note": "The manifest pinned active against a closed row; corrected to closed before preflight, with the before/after recorded in the tranche's pin evidence."
        },
        {
          "code": "PG-3",
          "note": "Three P1 code findings (instrument digest, kata tenant, schema-drift instrument) were open; the instrument digest is delivered at `8588c1edf` (#962, PR #978), and the kata tenant and schema-drift instrument remain open, carried by #975 and #976 respectively; they are named open in the closure review and red the receipt until they land. Remedy: #975 (the kata tenant and adoption) and #976 (the contract-test instrument); owner: the two remaining T5 code units; reassessment: the tranche-10 exit."
        }
      ],
      "id": "01a22b69-1223-749e-80d1-cf16176f2cb6",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "reviewed_at": "2026-11-30T07:43:55.453202+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-30T07:43:55.453202+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
