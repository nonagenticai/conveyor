---
document_id: "01a27590-e695-75f1-9515-f4da741fed02"
version: 1
title: "Compliance Review — MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "artefact:S06c:compliance-review:7cbaba419ae5b0dc"
category: "compliance-review"
published_at: "2026-12-14T17:38:01.046547+00:00"
---

# Compliance Review — MCP tasks — a long-running project asks for input

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "created_at": "2026-11-29T20:45:06.964893+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06c.toml",
        "receipt": "docs/evidence/rework/S06c.json",
        "resolver_suite": "crates/actions/tests/parity_http_mcp.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/mcp_tasks.rs",
        "suite": "crates/actions/tests/mcp_tasks_contract.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:45:06.964893+00:00",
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
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "created_at": "2026-11-29T20:45:06.964893+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06c.toml",
        "receipt": "docs/evidence/rework/S06c.json",
        "resolver_suite": "crates/actions/tests/parity_http_mcp.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/mcp_tasks.rs",
        "suite": "crates/actions/tests/mcp_tasks_contract.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:45:06.964893+00:00",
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
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "created_at": "2026-11-29T20:45:06.964893+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06c.toml",
        "receipt": "docs/evidence/rework/S06c.json",
        "resolver_suite": "crates/actions/tests/parity_http_mcp.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/mcp_tasks.rs",
        "suite": "crates/actions/tests/mcp_tasks_contract.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:45:06.964893+00:00",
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
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "created_at": "2026-11-29T20:45:06.964893+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06c.toml",
        "receipt": "docs/evidence/rework/S06c.json",
        "resolver_suite": "crates/actions/tests/parity_http_mcp.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/mcp_tasks.rs",
        "suite": "crates/actions/tests/mcp_tasks_contract.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:45:06.964893+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a2290d-e824-78d5-852d-5a99e17bcaff: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "created_at": "2026-11-29T20:45:06.964893+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06c.toml",
        "receipt": "docs/evidence/rework/S06c.json",
        "resolver_suite": "crates/actions/tests/parity_http_mcp.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/api/tests/mcp_tasks.rs",
        "suite": "crates/actions/tests/mcp_tasks_contract.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: exactly one task-capable action is read from the compiled registry, the inputRequests listing is project-scoped, the answer is written as approvals.decide, a terminal run never says failed on the wire and every ownership failure returns one code. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks.",
      "id": "01a2290d-e824-78d5-852d-5a99e17bcaff",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "reviewed_at": "2026-11-29T20:45:06.964893+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:45:06.964893+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
