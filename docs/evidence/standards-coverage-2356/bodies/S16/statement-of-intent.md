# Statement Of Intent — Inference ledger and prompt audit

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
