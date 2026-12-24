---
document_id: "01a275ab-30a0-7648-b29d-da67a6ea94cb"
version: 1
title: "Statement Of Intent — Tool platform"
project: "T13"
unit: "artefact:T13:statement-of-intent:e44e4329a1f6d00d"
category: "statement-of-intent"
published_at: "2026-12-14T17:51:40.766646+00:00"
---

# Statement Of Intent — Tool platform

## Intended use

T13's tool platform is the tenant's one governed path from a job to a backend: a bound job calls a tool through the broker at the pinned toolkit version; one tool_call row records each call with its input hash and no credential; a binding's effect ceiling narrows and never rises at run time; a destructive call without the tenant's configured approvals is refused before the destination is touched; a closed schema refuses invalid input before the call; and a job object round-trips under tenant/<tenant_id>/ with the compiled prompt carrying no access key, secret or S3 URL. Every later job (T6, T7, T14–T17) runs on this path; the platform is the condition on B1–B6, not a benefit of its own.

This statement is recorded on the live `statement_of_intent` contract `01a22320-e5d3-7e0e-a975-56917c1f7ba6` titled "Statement of intent — T13 Tool platform (completion, 2026-11-28)" at phase `h`, version 2, for project `01a1d039-0d37-730f-8f8a-2f50e5a0933d`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-11-28T17:08:18.395885+00:00; the record was created at 2026-11-28T17:08:08.273861+00:00 and last updated at 2026-11-28T17:08:18.395885+00:00, with status `live` and approval id not recorded. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-28T17:08:18.395885+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "intended_use": "T13's tool platform is the tenant's one governed path from a job to a backend: a bound job calls a tool through the broker at the pinned toolkit version; one tool_call row records each call with its input hash and no credential; a binding's effect ceiling narrows and never rises at run time; a destructive call without the tenant's configured approvals is refused before the destination is touched; a closed schema refuses invalid input before the call; and a job object round-trips under tenant/<tenant_id>/ with the compiled prompt carrying no access key, secret or S3 URL. Every later job (T6, T7, T14\u2013T17) runs on this path; the platform is the condition on B1\u2013B6, not a benefit of its own.",
        "measures_of_effectiveness": "Measured on the record, not asserted: (1) every broker call leaves exactly one tool_call row for its step and pinned version, with no credential in it; (2) a destructive call without configured approvals returns 403 approval_required with zero destination hits and no ledger row; (3) schema-invalid input returns 422 tool_input_invalid before any network call; (4) a binding's effect ceiling is refused when raised at run time; (5) a job object's key starts tenant/<tenant_id>/ and its read-back hash and size match; (6) the compiled prompt carries no access key, secret or S3 URL. These are the eight named scenarios of crates/actions/tests/tool_platform.rs and crates/actions/tests/s3_wire.rs, recorded in the project's closure review and re-read by the acceptance receipt.",
        "ownership": "The tool spine is held by the programme architect position under the programme owner's authority; the conveyor-architecture-board (01a1f2c0-b22a-7e27-a6cc-1a8e48db327e) governs the delivery contract, and the accepting owner for any deviation is recorded on the waiver row. Operational ownership is the platform operator role \u2014 the broker, the tool_call ledger, the credential profiles and the storage adapter. The tenant administrator owns the approval configuration and the binding's effect ceiling."
      },
      "created_at": "2026-11-28T17:08:08.273861+00:00",
      "id": "01a22320-e5d3-7e0e-a975-56917c1f7ba6",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "h",
      "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of intent \u2014 T13 Tool platform (completion, 2026-11-28)",
      "updated_at": "2026-11-28T17:08:18.395885+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

The tool spine is held by the programme architect position under the programme owner's authority; the conveyor-architecture-board (01a1f2c0-b22a-7e27-a6cc-1a8e48db327e) governs the delivery contract, and the accepting owner for any deviation is recorded on the waiver row. Operational ownership is the platform operator role — the broker, the tool_call ledger, the credential profiles and the storage adapter. The tenant administrator owns the approval configuration and the binding's effect ceiling.

Ownership of this intent is recorded against contract `01a22320-e5d3-7e0e-a975-56917c1f7ba6` ("Statement of intent — T13 Tool platform (completion, 2026-11-28)", status `live`, phase `h`, version 2, project `01a1d039-0d37-730f-8f8a-2f50e5a0933d`). The requesting principal is `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-11-28T17:08:18.395885+00:00; the record was created at 2026-11-28T17:08:08.273861+00:00 and updated at 2026-11-28T17:08:18.395885+00:00.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-28T17:08:18.395885+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "intended_use": "T13's tool platform is the tenant's one governed path from a job to a backend: a bound job calls a tool through the broker at the pinned toolkit version; one tool_call row records each call with its input hash and no credential; a binding's effect ceiling narrows and never rises at run time; a destructive call without the tenant's configured approvals is refused before the destination is touched; a closed schema refuses invalid input before the call; and a job object round-trips under tenant/<tenant_id>/ with the compiled prompt carrying no access key, secret or S3 URL. Every later job (T6, T7, T14\u2013T17) runs on this path; the platform is the condition on B1\u2013B6, not a benefit of its own.",
        "measures_of_effectiveness": "Measured on the record, not asserted: (1) every broker call leaves exactly one tool_call row for its step and pinned version, with no credential in it; (2) a destructive call without configured approvals returns 403 approval_required with zero destination hits and no ledger row; (3) schema-invalid input returns 422 tool_input_invalid before any network call; (4) a binding's effect ceiling is refused when raised at run time; (5) a job object's key starts tenant/<tenant_id>/ and its read-back hash and size match; (6) the compiled prompt carries no access key, secret or S3 URL. These are the eight named scenarios of crates/actions/tests/tool_platform.rs and crates/actions/tests/s3_wire.rs, recorded in the project's closure review and re-read by the acceptance receipt.",
        "ownership": "The tool spine is held by the programme architect position under the programme owner's authority; the conveyor-architecture-board (01a1f2c0-b22a-7e27-a6cc-1a8e48db327e) governs the delivery contract, and the accepting owner for any deviation is recorded on the waiver row. Operational ownership is the platform operator role \u2014 the broker, the tool_call ledger, the credential profiles and the storage adapter. The tenant administrator owns the approval configuration and the binding's effect ceiling."
      },
      "created_at": "2026-11-28T17:08:08.273861+00:00",
      "id": "01a22320-e5d3-7e0e-a975-56917c1f7ba6",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "h",
      "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of intent \u2014 T13 Tool platform (completion, 2026-11-28)",
      "updated_at": "2026-11-28T17:08:18.395885+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

Measured on the record, not asserted: (1) every broker call leaves exactly one tool_call row for its step and pinned version, with no credential in it; (2) a destructive call without configured approvals returns 403 approval_required with zero destination hits and no ledger row; (3) schema-invalid input returns 422 tool_input_invalid before any network call; (4) a binding's effect ceiling is refused when raised at run time; (5) a job object's key starts tenant/<tenant_id>/ and its read-back hash and size match; (6) the compiled prompt carries no access key, secret or S3 URL. These are the eight named scenarios of crates/actions/tests/tool_platform.rs and crates/actions/tests/s3_wire.rs, recorded in the project's closure review and re-read by the acceptance receipt.

These measures are attached to the same contract `01a22320-e5d3-7e0e-a975-56917c1f7ba6` in status `live` at version 2 and phase `h`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-28T17:08:18.395885+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "intended_use": "T13's tool platform is the tenant's one governed path from a job to a backend: a bound job calls a tool through the broker at the pinned toolkit version; one tool_call row records each call with its input hash and no credential; a binding's effect ceiling narrows and never rises at run time; a destructive call without the tenant's configured approvals is refused before the destination is touched; a closed schema refuses invalid input before the call; and a job object round-trips under tenant/<tenant_id>/ with the compiled prompt carrying no access key, secret or S3 URL. Every later job (T6, T7, T14\u2013T17) runs on this path; the platform is the condition on B1\u2013B6, not a benefit of its own.",
        "measures_of_effectiveness": "Measured on the record, not asserted: (1) every broker call leaves exactly one tool_call row for its step and pinned version, with no credential in it; (2) a destructive call without configured approvals returns 403 approval_required with zero destination hits and no ledger row; (3) schema-invalid input returns 422 tool_input_invalid before any network call; (4) a binding's effect ceiling is refused when raised at run time; (5) a job object's key starts tenant/<tenant_id>/ and its read-back hash and size match; (6) the compiled prompt carries no access key, secret or S3 URL. These are the eight named scenarios of crates/actions/tests/tool_platform.rs and crates/actions/tests/s3_wire.rs, recorded in the project's closure review and re-read by the acceptance receipt.",
        "ownership": "The tool spine is held by the programme architect position under the programme owner's authority; the conveyor-architecture-board (01a1f2c0-b22a-7e27-a6cc-1a8e48db327e) governs the delivery contract, and the accepting owner for any deviation is recorded on the waiver row. Operational ownership is the platform operator role \u2014 the broker, the tool_call ledger, the credential profiles and the storage adapter. The tenant administrator owns the approval configuration and the binding's effect ceiling."
      },
      "created_at": "2026-11-28T17:08:08.273861+00:00",
      "id": "01a22320-e5d3-7e0e-a975-56917c1f7ba6",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "h",
      "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of intent \u2014 T13 Tool platform (completion, 2026-11-28)",
      "updated_at": "2026-11-28T17:08:18.395885+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
