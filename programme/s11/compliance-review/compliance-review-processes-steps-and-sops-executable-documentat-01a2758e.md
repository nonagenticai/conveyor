---
document_id: "01a2758e-b863-727d-a550-51d4e6d46b37"
version: 1
title: "Compliance Review — Processes, steps and SOPs — executable documentation"
project: "S11"
unit: "artefact:S11:compliance-review:021b48c2216c7f49"
category: "compliance-review"
published_at: "2026-12-14T17:36:22.490558+00:00"
---

# Compliance Review — Processes, steps and SOPs — executable documentation

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "created_at": "2026-11-29T17:50:59.274216+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S11.toml",
        "receipt": "docs/evidence/rework/S11.json",
        "resolver_suite": "crates/domain/src/template.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "start_suite": "crates/actions/tests/process_start.rs",
        "suite": "crates/actions/tests/process_step.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:50:59.274216+00:00",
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
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "created_at": "2026-11-29T17:50:59.274216+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S11.toml",
        "receipt": "docs/evidence/rework/S11.json",
        "resolver_suite": "crates/domain/src/template.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "start_suite": "crates/actions/tests/process_start.rs",
        "suite": "crates/actions/tests/process_step.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:50:59.274216+00:00",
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
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "created_at": "2026-11-29T17:50:59.274216+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S11.toml",
        "receipt": "docs/evidence/rework/S11.json",
        "resolver_suite": "crates/domain/src/template.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "start_suite": "crates/actions/tests/process_start.rs",
        "suite": "crates/actions/tests/process_step.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:50:59.274216+00:00",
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
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "created_at": "2026-11-29T17:50:59.274216+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S11.toml",
        "receipt": "docs/evidence/rework/S11.json",
        "resolver_suite": "crates/domain/src/template.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "start_suite": "crates/actions/tests/process_start.rs",
        "suite": "crates/actions/tests/process_step.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:50:59.274216+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a2286e-7cdb-7433-abe9-3fe15cc9f120: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "created_at": "2026-11-29T17:50:59.274216+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S11.toml",
        "receipt": "docs/evidence/rework/S11.json",
        "resolver_suite": "crates/domain/src/template.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "start_suite": "crates/actions/tests/process_start.rs",
        "suite": "crates/actions/tests/process_step.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step; the executor claims, resolves, validates, invokes and records each attempt with a replay rule; and the gate, retry, continue and cancel paths are each asserted by a named test. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item S11-I1 rather than as non-conformance, because the pack supplies the set. The default seed is zero by George's 2026-11-09 decision, the plan's \u00a77 two-process gate was not executed here, and the S15 executor-scoping arm is unresolved; all three are recorded as open.",
      "id": "01a2286e-7cdb-7433-abe9-3fe15cc9f120",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "reviewed_at": "2026-11-29T17:50:59.274216+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:50:59.274216+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
