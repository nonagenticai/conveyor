---
document_id: "01a275b4-644c-7780-9112-1e01810d834b"
version: 1
title: "Statement Of Intent — Operations"
project: "T7"
unit: "artefact:T7:statement-of-intent:eae6f44ebd706ce3"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:49.646607+00:00"
---

# Statement Of Intent — Operations

## Intended use

The statement of intent records the intended use of the work as follows: T7 builds the operations job family: incidents, runbooks, k8s read actions, the full gated write set and postmortem. Detection is an alert, webhook or schedule, and the loop closes with a postmortem that is a governed asset. The statement is recorded in `architecture.json#/contracts` as contract `01a23f96-edfa-76e4-81e1-ac86663cb848` (titled "Statement of Intent — T7", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d34-7f89-a0be-f3de3c9f540e`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:29.693835+00:00`.

## Ownership

The statement records ownership as follows: T7 is the owning V2 delivery project; operations acts read-first with a namespace-scoped service account, never cluster-admin, and a destructive write needs a dry-run, the tenant's configured approvals (default human dual control) and an audit event. The andon cord stops new runs and only a person releases it. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:46:25.529257+00:00` and updated at `2026-12-04T05:46:29.693835+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26901-0049-76af-9d3f-ae67ab22edcb`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:46:29.693835+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T7 builds the operations job family: incidents, runbooks, k8s read actions, the full gated write set and postmortem. Detection is an alert, webhook or schedule, and the loop closes with a postmortem that is a governed asset.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T7 gate: an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable.",
        "Ownership": "T7 is the owning V2 delivery project; operations acts read-first with a namespace-scoped service account, never cluster-admin, and a destructive write needs a dry-run, the tenant's configured approvals (default human dual control) and an audit event. The andon cord stops new runs and only a person releases it."
      },
      "created_at": "2026-12-04T05:46:25.529257+00:00",
      "enacting_actions": [],
      "id": "01a23f96-edfa-76e4-81e1-ac86663cb848",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T7",
      "updated_at": "2026-12-04T05:46:29.693835+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T7 gate: an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable. The statement is the Phase `a` contract `01a23f96-edfa-76e4-81e1-ac86663cb848` for project `01a1d039-0d34-7f89-a0be-f3de3c9f540e`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:46:29.693835+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
