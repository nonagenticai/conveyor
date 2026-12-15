# Statement Of Intent — Operations

## Intended use

The record the section derives from, or an explicit absence.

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

## Ownership

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
