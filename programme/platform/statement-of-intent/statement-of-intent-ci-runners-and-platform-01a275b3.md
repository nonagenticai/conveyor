---
document_id: "01a275b3-d7c6-76cb-b0d8-5fc281659c82"
version: 1
title: "Statement Of Intent — CI, runners and platform"
project: "PLATFORM"
unit: "artefact:PLATFORM:statement-of-intent:79b7a29f8907b283"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:46.515205+00:00"
---

# Statement Of Intent — CI, runners and platform

## Intended use

The plan audits the Rust development process and proposes four ordered improvements: trustworthy feedback and no unnecessary heavy runs, effective caches and predictable resource use, cheaper integration-test build and database setup, and a simpler merge path after the full suite is reliable. It is the PLATFORM project's working plan for CI, runners and platform, not a claim that the improvements are deployed.

This statement is recorded on the live `statement_of_intent` contract `01a23f92-5f6f-789a-96d0-8404d3f7a57c` titled "Statement of Intent — PLATFORM" at phase `a`, version 2, for project `01a1d039-0d39-79ce-84b6-1173b94bc67f`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:41:31.575652+00:00; the record was created at 2026-12-04T05:41:26.892944+00:00 and last updated at 2026-12-04T05:41:31.575652+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-bc6a-7366-aeb6-30fbfd1ed920`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-bc6a-7366-aeb6-30fbfd1ed920`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:31.575652+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The plan audits the Rust development process and proposes four ordered improvements: trustworthy feedback and no unnecessary heavy runs, effective caches and predictable resource use, cheaper integration-test build and database setup, and a simpler merge path after the full suite is reliable. It is the PLATFORM project's working plan for CI, runners and platform, not a claim that the improvements are deployed.",
        "Measures of effectiveness": "`docs/plans/development-process-speed.md` \u00a7Acceptance targets are the acceptance measures: commit hooks warm p95 under 5 s with no full Rust build or Docker startup; documentation-only PR feedback within 2 minutes; heavy-runner queue p95 under 2 minutes; warm full Rust validation initially under 15 minutes; every full run reports phase durations and cache effectiveness, and runner loss has an external termination record. Correctness must be unchanged: intended test coverage, doctests, tenant isolation, privilege checks, migration coverage and deployment gating.",
        "Ownership": "The plan names split owners: shared CI changes in `gitops-production`, caller rules and developer commands in `conveyor`, and repository process/settings plus the shared deployment workflow for the merge path. Each of the four sections names its owner on the same line as the work."
      },
      "created_at": "2026-12-04T05:41:26.892944+00:00",
      "enacting_actions": [],
      "id": "01a23f92-5f6f-789a-96d0-8404d3f7a57c",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 PLATFORM",
      "updated_at": "2026-12-04T05:41:31.575652+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

The plan names split owners: shared CI changes in `gitops-production`, caller rules and developer commands in `conveyor`, and repository process/settings plus the shared deployment workflow for the merge path. Each of the four sections names its owner on the same line as the work.

Ownership of this intent is recorded against contract `01a23f92-5f6f-789a-96d0-8404d3f7a57c` ("Statement of Intent — PLATFORM", status `live`, phase `a`, version 2, project `01a1d039-0d39-79ce-84b6-1173b94bc67f`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:41:31.575652+00:00; the record was created at 2026-12-04T05:41:26.892944+00:00 and updated at 2026-12-04T05:41:31.575652+00:00. The live meta gate for this record is `01a26900-bc6a-7366-aeb6-30fbfd1ed920`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:31.575652+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The plan audits the Rust development process and proposes four ordered improvements: trustworthy feedback and no unnecessary heavy runs, effective caches and predictable resource use, cheaper integration-test build and database setup, and a simpler merge path after the full suite is reliable. It is the PLATFORM project's working plan for CI, runners and platform, not a claim that the improvements are deployed.",
        "Measures of effectiveness": "`docs/plans/development-process-speed.md` \u00a7Acceptance targets are the acceptance measures: commit hooks warm p95 under 5 s with no full Rust build or Docker startup; documentation-only PR feedback within 2 minutes; heavy-runner queue p95 under 2 minutes; warm full Rust validation initially under 15 minutes; every full run reports phase durations and cache effectiveness, and runner loss has an external termination record. Correctness must be unchanged: intended test coverage, doctests, tenant isolation, privilege checks, migration coverage and deployment gating.",
        "Ownership": "The plan names split owners: shared CI changes in `gitops-production`, caller rules and developer commands in `conveyor`, and repository process/settings plus the shared deployment workflow for the merge path. Each of the four sections names its owner on the same line as the work."
      },
      "created_at": "2026-12-04T05:41:26.892944+00:00",
      "enacting_actions": [],
      "id": "01a23f92-5f6f-789a-96d0-8404d3f7a57c",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 PLATFORM",
      "updated_at": "2026-12-04T05:41:31.575652+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/development-process-speed.md` §Acceptance targets are the acceptance measures: commit hooks warm p95 under 5 s with no full Rust build or Docker startup; documentation-only PR feedback within 2 minutes; heavy-runner queue p95 under 2 minutes; warm full Rust validation initially under 15 minutes; every full run reports phase durations and cache effectiveness, and runner loss has an external termination record. Correctness must be unchanged: intended test coverage, doctests, tenant isolation, privilege checks, migration coverage and deployment gating.

These measures are attached to the same contract `01a23f92-5f6f-789a-96d0-8404d3f7a57c` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-bc6a-7366-aeb6-30fbfd1ed920`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:31.575652+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "The plan audits the Rust development process and proposes four ordered improvements: trustworthy feedback and no unnecessary heavy runs, effective caches and predictable resource use, cheaper integration-test build and database setup, and a simpler merge path after the full suite is reliable. It is the PLATFORM project's working plan for CI, runners and platform, not a claim that the improvements are deployed.",
        "Measures of effectiveness": "`docs/plans/development-process-speed.md` \u00a7Acceptance targets are the acceptance measures: commit hooks warm p95 under 5 s with no full Rust build or Docker startup; documentation-only PR feedback within 2 minutes; heavy-runner queue p95 under 2 minutes; warm full Rust validation initially under 15 minutes; every full run reports phase durations and cache effectiveness, and runner loss has an external termination record. Correctness must be unchanged: intended test coverage, doctests, tenant isolation, privilege checks, migration coverage and deployment gating.",
        "Ownership": "The plan names split owners: shared CI changes in `gitops-production`, caller rules and developer commands in `conveyor`, and repository process/settings plus the shared deployment workflow for the merge path. Each of the four sections names its owner on the same line as the work."
      },
      "created_at": "2026-12-04T05:41:26.892944+00:00",
      "enacting_actions": [],
      "id": "01a23f92-5f6f-789a-96d0-8404d3f7a57c",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 PLATFORM",
      "updated_at": "2026-12-04T05:41:31.575652+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
