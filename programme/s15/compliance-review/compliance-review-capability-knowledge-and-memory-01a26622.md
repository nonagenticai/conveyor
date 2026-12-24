---
document_id: "01a26622-34ee-705c-b526-beebd0754aec"
version: 1
title: "Compliance Review — Capability, knowledge and memory"
project: "S15"
unit: "artefact:S15:compliance-review:ca61f64f27ceffb7"
category: "compliance-review"
published_at: "2026-12-11T18:04:00.846319+00:00"
---

# Compliance Review — Capability, knowledge and memory

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22911-c609-7b6e-abac-2f25d9f0dc0d",
      "created_at": "2026-11-29T20:50:32.980901+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S15.toml",
        "receipt": "docs/evidence/rework/S15.json",
        "resolver_suite": "crates/actions/tests/strata_live.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/capability_readiness.rs",
        "suite": "crates/store/tests/memory.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:50:32.980901+00:00",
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
      "contract_id": "01a22911-c609-7b6e-abac-2f25d9f0dc0d",
      "created_at": "2026-11-29T20:50:32.980901+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S15.toml",
        "receipt": "docs/evidence/rework/S15.json",
        "resolver_suite": "crates/actions/tests/strata_live.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/capability_readiness.rs",
        "suite": "crates/store/tests/memory.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:50:32.980901+00:00",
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
      "contract_id": "01a22911-c609-7b6e-abac-2f25d9f0dc0d",
      "created_at": "2026-11-29T20:50:32.980901+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S15.toml",
        "receipt": "docs/evidence/rework/S15.json",
        "resolver_suite": "crates/actions/tests/strata_live.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/capability_readiness.rs",
        "suite": "crates/store/tests/memory.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:50:32.980901+00:00",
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
      "contract_id": "01a22911-c609-7b6e-abac-2f25d9f0dc0d",
      "created_at": "2026-11-29T20:50:32.980901+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S15.toml",
        "receipt": "docs/evidence/rework/S15.json",
        "resolver_suite": "crates/actions/tests/strata_live.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/capability_readiness.rs",
        "suite": "crates/store/tests/memory.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:50:32.980901+00:00",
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
      "decision": "consistent",
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22912-e1b3-7dc5-a963-edd6118759fc: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22911-c609-7b6e-abac-2f25d9f0dc0d",
      "created_at": "2026-11-29T20:50:32.980901+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S15.toml",
        "receipt": "docs/evidence/rework/S15.json",
        "resolver_suite": "crates/actions/tests/strata_live.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/capability_readiness.rs",
        "suite": "crates/store/tests/memory.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent, not compliant, for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build closes steps 1\u20134 at the 2026-11-28 snapshot: the five tables exist with row-level security forced, the catalogue's capability rows moved, and the domain and store models with the seed are in the tree. Step 5's seven actions are open, and two gate properties \u2014 pack-bound retrieval and the run-transactional memory write \u2014 are unproved. The set is consistent with the plan and is not yet compliant with the gate, and the level says so rather than rounding up.",
      "id": "01a22912-e1b3-7dc5-a963-edd6118759fc",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "reviewed_at": "2026-11-29T20:50:32.980901+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:50:32.980901+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
