---
document_id: "01a2661f-fa51-7227-9d11-3cd83c31abeb"
version: 1
title: "Compliance Review — Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "artefact:S06b:compliance-review:843561f9160cb6da"
category: "compliance-review"
published_at: "2026-12-11T18:03:01.661087+00:00"
---

# Compliance Review — Agent direct interface — the conveyor's own MCP surface

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "created_at": "2026-11-29T17:40:28.881129+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06b.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "suite": "crates/api/tests/mcp_agent.rs",
        "tool_key_suite": "crates/actions/tests/mcp_meta.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:40:28.881129+00:00",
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
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "created_at": "2026-11-29T17:40:28.881129+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06b.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "suite": "crates/api/tests/mcp_agent.rs",
        "tool_key_suite": "crates/actions/tests/mcp_meta.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:40:28.881129+00:00",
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
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "created_at": "2026-11-29T17:40:28.881129+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06b.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "suite": "crates/api/tests/mcp_agent.rs",
        "tool_key_suite": "crates/actions/tests/mcp_meta.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:40:28.881129+00:00",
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
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "created_at": "2026-11-29T17:40:28.881129+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06b.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "suite": "crates/api/tests/mcp_agent.rs",
        "tool_key_suite": "crates/actions/tests/mcp_meta.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:40:28.881129+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22864-de60-7671-adf7-74263cbb2872: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "created_at": "2026-11-29T17:40:28.881129+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06b.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "suite": "crates/api/tests/mcp_agent.rs",
        "tool_key_suite": "crates/actions/tests/mcp_meta.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The deployed agent-app task and the agent's own importer remain S14's gate and are recorded as deferred.",
      "id": "01a22864-de60-7671-adf7-74263cbb2872",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "reviewed_at": "2026-11-29T17:40:28.881129+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:40:28.881129+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
