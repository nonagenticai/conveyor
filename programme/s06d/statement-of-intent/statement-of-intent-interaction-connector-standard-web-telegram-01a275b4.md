---
document_id: "01a275b4-00f7-716d-90db-93ecb63b413c"
version: 1
title: "Statement Of Intent — Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "artefact:S06d:statement-of-intent:b355d498f1526049"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:03.195854+00:00"
---

# Statement Of Intent — Interaction connector standard — web, Telegram, MCP first

## Intended use

S06d defines web, Telegram and MCP as three instances of one interaction-connector class: one `ConnectorSpec` per kind (typed config, named secrets, default grants, authenticate/parse/send), one inbound route, one command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix. Config and credentials are rows entered through the web UI, with no per-connector environment variables.

This statement is recorded on the live `statement_of_intent` contract `01a23f93-97db-76c6-bf6c-17e8165ac0c8` titled "Statement of Intent — S06d" at phase `a`, version 2, for project `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:42:50.986804+00:00; the record was created at 2026-12-04T05:42:46.872403+00:00 and last updated at 2026-12-04T05:42:50.986804+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-cde6-72f2-85ae-4857ed0c343d`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-cde6-72f2-85ae-4857ed0c343d`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:50.986804+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06d defines web, Telegram and MCP as three instances of one interaction-connector class: one `ConnectorSpec` per kind (typed config, named secrets, default grants, authenticate/parse/send), one inbound route, one command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix. Config and credentials are rows entered through the web UI, with no per-connector environment variables.",
        "Measures of effectiveness": "`docs/plans/slices/S06d-connector-standard.md` \u00a75 records a green gate at `99ed39f` plus the five-failure fix: clippy and fmt clean, the OpenAPI lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`); the full suite was not repeated end-to-end after the fixes, each affected binary was. The dispatcher is idempotent by primary key, the first-response loser is `expired` with the closure notice sent, and a channel cannot publish a procedure step it could not invoke.",
        "Ownership": "S06d is the owning programme project and was built. The tenant-admin owns the grant matrix (`channels.policy_get/set/reset`); a binding's config and secret names are rows; the machine floor (`ActionSpec::machine_forbidden`) cannot be granted, and eval gates are human-only."
      },
      "created_at": "2026-12-04T05:42:46.872403+00:00",
      "enacting_actions": [],
      "id": "01a23f93-97db-76c6-bf6c-17e8165ac0c8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06d",
      "updated_at": "2026-12-04T05:42:50.986804+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S06d is the owning programme project and was built. The tenant-admin owns the grant matrix (`channels.policy_get/set/reset`); a binding's config and secret names are rows; the machine floor (`ActionSpec::machine_forbidden`) cannot be granted, and eval gates are human-only.

Ownership of this intent is recorded against contract `01a23f93-97db-76c6-bf6c-17e8165ac0c8` ("Statement of Intent — S06d", status `live`, phase `a`, version 2, project `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:42:50.986804+00:00; the record was created at 2026-12-04T05:42:46.872403+00:00 and updated at 2026-12-04T05:42:50.986804+00:00. The live meta gate for this record is `01a26900-cde6-72f2-85ae-4857ed0c343d`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:50.986804+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06d defines web, Telegram and MCP as three instances of one interaction-connector class: one `ConnectorSpec` per kind (typed config, named secrets, default grants, authenticate/parse/send), one inbound route, one command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix. Config and credentials are rows entered through the web UI, with no per-connector environment variables.",
        "Measures of effectiveness": "`docs/plans/slices/S06d-connector-standard.md` \u00a75 records a green gate at `99ed39f` plus the five-failure fix: clippy and fmt clean, the OpenAPI lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`); the full suite was not repeated end-to-end after the fixes, each affected binary was. The dispatcher is idempotent by primary key, the first-response loser is `expired` with the closure notice sent, and a channel cannot publish a procedure step it could not invoke.",
        "Ownership": "S06d is the owning programme project and was built. The tenant-admin owns the grant matrix (`channels.policy_get/set/reset`); a binding's config and secret names are rows; the machine floor (`ActionSpec::machine_forbidden`) cannot be granted, and eval gates are human-only."
      },
      "created_at": "2026-12-04T05:42:46.872403+00:00",
      "enacting_actions": [],
      "id": "01a23f93-97db-76c6-bf6c-17e8165ac0c8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06d",
      "updated_at": "2026-12-04T05:42:50.986804+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S06d-connector-standard.md` §5 records a green gate at `99ed39f` plus the five-failure fix: clippy and fmt clean, the OpenAPI lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`); the full suite was not repeated end-to-end after the fixes, each affected binary was. The dispatcher is idempotent by primary key, the first-response loser is `expired` with the closure notice sent, and a channel cannot publish a procedure step it could not invoke.

These measures are attached to the same contract `01a23f93-97db-76c6-bf6c-17e8165ac0c8` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-cde6-72f2-85ae-4857ed0c343d`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:50.986804+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06d defines web, Telegram and MCP as three instances of one interaction-connector class: one `ConnectorSpec` per kind (typed config, named secrets, default grants, authenticate/parse/send), one inbound route, one command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix. Config and credentials are rows entered through the web UI, with no per-connector environment variables.",
        "Measures of effectiveness": "`docs/plans/slices/S06d-connector-standard.md` \u00a75 records a green gate at `99ed39f` plus the five-failure fix: clippy and fmt clean, the OpenAPI lock OK, and every affected binary re-run green (`conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch`, `conveyor-store --lib`); the full suite was not repeated end-to-end after the fixes, each affected binary was. The dispatcher is idempotent by primary key, the first-response loser is `expired` with the closure notice sent, and a channel cannot publish a procedure step it could not invoke.",
        "Ownership": "S06d is the owning programme project and was built. The tenant-admin owns the grant matrix (`channels.policy_get/set/reset`); a binding's config and secret names are rows; the machine floor (`ActionSpec::machine_forbidden`) cannot be granted, and eval gates are human-only."
      },
      "created_at": "2026-12-04T05:42:46.872403+00:00",
      "enacting_actions": [],
      "id": "01a23f93-97db-76c6-bf6c-17e8165ac0c8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06d",
      "updated_at": "2026-12-04T05:42:50.986804+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
