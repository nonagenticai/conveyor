# Statement Of Intent — CI, runners and platform

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
