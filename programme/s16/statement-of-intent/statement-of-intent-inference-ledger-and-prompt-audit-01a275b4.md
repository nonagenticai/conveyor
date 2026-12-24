---
document_id: "01a275b4-2e59-7203-9d28-094a2e5c9813"
version: 1
title: "Statement Of Intent — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:statement-of-intent:ee6b9f312c11740f"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:19.373923+00:00"
---

# Statement Of Intent — Inference ledger and prompt audit

## Intended use

S16 makes every model call a durable tenant-scoped `inference_call` row carrying the prompt's identity, token counts and the provider's prompt-cache classes, so cost and cache status are queries. On that record a prompt audit inventories procedure step templates, action descriptions and the copilot system prompt, classifies them against the four anti-pattern groups, and reports findings with confidence and a proposed diff.

This statement is recorded on the live `statement_of_intent` contract `01a23f94-aa79-7b0c-80ba-1585d8e96750` titled "Statement of Intent — S16" at phase `a`, version 2, for project `01a1d039-0d30-72a1-9bba-29fadf6170cf`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:44:01.349713+00:00; the record was created at 2026-12-04T05:43:57.175792+00:00 and last updated at 2026-12-04T05:44:01.349713+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-dfba-72d9-b20f-59bda1fcb952`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-dfba-72d9-b20f-59bda1fcb952`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:01.349713+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S16 makes every model call a durable tenant-scoped `inference_call` row carrying the prompt's identity, token counts and the provider's prompt-cache classes, so cost and cache status are queries. On that record a prompt audit inventories procedure step templates, action descriptions and the copilot system prompt, classifies them against the four anti-pattern groups, and reports findings with confidence and a proposed diff.",
        "Measures of effectiveness": "`docs/plans/slices/S16-inference-audit.md` \u00a77: the three tables exist with RLS forced; a real `completions.create` records the router's `usage` field for field; the derivation covers read>0 hit, creation-only write, both-zero miss and no-usage unknown; the deterministic scan reproduces and only a `high` finding blocks; no prompt action holds `processes:write`; the cache CHECK refuses a hit with zero read tokens; the served spec matches its lock. The gate uses `one_test`/`some_tests` so a zero-match filter is red; retention is 90 days.",
        "Ownership": "S16 is the owning programme project (issues #20) and was built. The engine writes `inference_call`, not a handler; findings are decided by a person and the audit holds no write scope over its own surfaces; `procedures.publish` calls `prompt_audits.check` and records any override on the publish's `audit_event`."
      },
      "created_at": "2026-12-04T05:43:57.175792+00:00",
      "enacting_actions": [],
      "id": "01a23f94-aa79-7b0c-80ba-1585d8e96750",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S16",
      "updated_at": "2026-12-04T05:44:01.349713+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S16 is the owning programme project (issues #20) and was built. The engine writes `inference_call`, not a handler; findings are decided by a person and the audit holds no write scope over its own surfaces; `procedures.publish` calls `prompt_audits.check` and records any override on the publish's `audit_event`.

Ownership of this intent is recorded against contract `01a23f94-aa79-7b0c-80ba-1585d8e96750` ("Statement of Intent — S16", status `live`, phase `a`, version 2, project `01a1d039-0d30-72a1-9bba-29fadf6170cf`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:44:01.349713+00:00; the record was created at 2026-12-04T05:43:57.175792+00:00 and updated at 2026-12-04T05:44:01.349713+00:00. The live meta gate for this record is `01a26900-dfba-72d9-b20f-59bda1fcb952`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:01.349713+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S16 makes every model call a durable tenant-scoped `inference_call` row carrying the prompt's identity, token counts and the provider's prompt-cache classes, so cost and cache status are queries. On that record a prompt audit inventories procedure step templates, action descriptions and the copilot system prompt, classifies them against the four anti-pattern groups, and reports findings with confidence and a proposed diff.",
        "Measures of effectiveness": "`docs/plans/slices/S16-inference-audit.md` \u00a77: the three tables exist with RLS forced; a real `completions.create` records the router's `usage` field for field; the derivation covers read>0 hit, creation-only write, both-zero miss and no-usage unknown; the deterministic scan reproduces and only a `high` finding blocks; no prompt action holds `processes:write`; the cache CHECK refuses a hit with zero read tokens; the served spec matches its lock. The gate uses `one_test`/`some_tests` so a zero-match filter is red; retention is 90 days.",
        "Ownership": "S16 is the owning programme project (issues #20) and was built. The engine writes `inference_call`, not a handler; findings are decided by a person and the audit holds no write scope over its own surfaces; `procedures.publish` calls `prompt_audits.check` and records any override on the publish's `audit_event`."
      },
      "created_at": "2026-12-04T05:43:57.175792+00:00",
      "enacting_actions": [],
      "id": "01a23f94-aa79-7b0c-80ba-1585d8e96750",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S16",
      "updated_at": "2026-12-04T05:44:01.349713+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S16-inference-audit.md` §7: the three tables exist with RLS forced; a real `completions.create` records the router's `usage` field for field; the derivation covers read>0 hit, creation-only write, both-zero miss and no-usage unknown; the deterministic scan reproduces and only a `high` finding blocks; no prompt action holds `processes:write`; the cache CHECK refuses a hit with zero read tokens; the served spec matches its lock. The gate uses `one_test`/`some_tests` so a zero-match filter is red; retention is 90 days.

These measures are attached to the same contract `01a23f94-aa79-7b0c-80ba-1585d8e96750` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-dfba-72d9-b20f-59bda1fcb952`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:01.349713+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S16 makes every model call a durable tenant-scoped `inference_call` row carrying the prompt's identity, token counts and the provider's prompt-cache classes, so cost and cache status are queries. On that record a prompt audit inventories procedure step templates, action descriptions and the copilot system prompt, classifies them against the four anti-pattern groups, and reports findings with confidence and a proposed diff.",
        "Measures of effectiveness": "`docs/plans/slices/S16-inference-audit.md` \u00a77: the three tables exist with RLS forced; a real `completions.create` records the router's `usage` field for field; the derivation covers read>0 hit, creation-only write, both-zero miss and no-usage unknown; the deterministic scan reproduces and only a `high` finding blocks; no prompt action holds `processes:write`; the cache CHECK refuses a hit with zero read tokens; the served spec matches its lock. The gate uses `one_test`/`some_tests` so a zero-match filter is red; retention is 90 days.",
        "Ownership": "S16 is the owning programme project (issues #20) and was built. The engine writes `inference_call`, not a handler; findings are decided by a person and the audit holds no write scope over its own surfaces; `procedures.publish` calls `prompt_audits.check` and records any override on the publish's `audit_event`."
      },
      "created_at": "2026-12-04T05:43:57.175792+00:00",
      "enacting_actions": [],
      "id": "01a23f94-aa79-7b0c-80ba-1585d8e96750",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S16",
      "updated_at": "2026-12-04T05:44:01.349713+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
