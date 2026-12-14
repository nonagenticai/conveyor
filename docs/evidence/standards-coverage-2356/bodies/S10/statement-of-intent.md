# Statement Of Intent — Copilot / AG-UI — one action surface, proposals, conversations

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:25.726628+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S10 lets an agent operate the app through the S04 registry: the tool list is a projection of `ActionSpec`s filtered by the caller's scopes, a destructive tool call becomes an S06 approval, and the conversation is two tables plus an SSE stream. fr's 46-file AG-UI surface becomes a query, a proposal shape and a turn runner, not a second action system.",
        "Measures of effectiveness": "`docs/plans/slices/S10-copilot-agui.md` \u00a77: a scripted session produces a proposal frame and a pending approval with zero `action_invocation`; approval executes exactly one invocation and the turn completes with `tool_calls[0].invocation_id`; a second decide is a no-op/409 and the invocation count stays 1; a reconnect with `Last-Event-ID` receives the turn once with no duplicate `seq` or invocation; a scope-absent tool is omitted from both `/api/copilot/actions` and `/mcp tools/list` and calling it is `403 action-forbidden`; an inference outage is 503 with zero tool calls; every mutating UI operation maps to an action or the declared chat-transport exemption. Targets: `copilot_session`, `copilot_surface`, `copilot_replay`, `copilot_turn`, `copilot_proposal`, `copilot_approve`, `copilot_reap`, `agui_parity`, `copilot_coverage`.",
        "Ownership": "S10 is the owning programme project and a fresh session is its executor. Channels are equivalent: a decision over Telegram, web or MCP closes the identical approval row and unlocks the identical execution job; there is one MCP surface, and the copilot never writes the database directly."
      },
      "created_at": "2026-12-04T05:43:21.391594+00:00",
      "enacting_actions": [],
      "id": "01a23f94-1eb2-73d2-8cdf-d0089b6d3462",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S10",
      "updated_at": "2026-12-04T05:43:25.726628+00:00",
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
      "approved_at": "2026-12-04T05:43:25.726628+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S10 lets an agent operate the app through the S04 registry: the tool list is a projection of `ActionSpec`s filtered by the caller's scopes, a destructive tool call becomes an S06 approval, and the conversation is two tables plus an SSE stream. fr's 46-file AG-UI surface becomes a query, a proposal shape and a turn runner, not a second action system.",
        "Measures of effectiveness": "`docs/plans/slices/S10-copilot-agui.md` \u00a77: a scripted session produces a proposal frame and a pending approval with zero `action_invocation`; approval executes exactly one invocation and the turn completes with `tool_calls[0].invocation_id`; a second decide is a no-op/409 and the invocation count stays 1; a reconnect with `Last-Event-ID` receives the turn once with no duplicate `seq` or invocation; a scope-absent tool is omitted from both `/api/copilot/actions` and `/mcp tools/list` and calling it is `403 action-forbidden`; an inference outage is 503 with zero tool calls; every mutating UI operation maps to an action or the declared chat-transport exemption. Targets: `copilot_session`, `copilot_surface`, `copilot_replay`, `copilot_turn`, `copilot_proposal`, `copilot_approve`, `copilot_reap`, `agui_parity`, `copilot_coverage`.",
        "Ownership": "S10 is the owning programme project and a fresh session is its executor. Channels are equivalent: a decision over Telegram, web or MCP closes the identical approval row and unlocks the identical execution job; there is one MCP surface, and the copilot never writes the database directly."
      },
      "created_at": "2026-12-04T05:43:21.391594+00:00",
      "enacting_actions": [],
      "id": "01a23f94-1eb2-73d2-8cdf-d0089b6d3462",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S10",
      "updated_at": "2026-12-04T05:43:25.726628+00:00",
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
      "approved_at": "2026-12-04T05:43:25.726628+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S10 lets an agent operate the app through the S04 registry: the tool list is a projection of `ActionSpec`s filtered by the caller's scopes, a destructive tool call becomes an S06 approval, and the conversation is two tables plus an SSE stream. fr's 46-file AG-UI surface becomes a query, a proposal shape and a turn runner, not a second action system.",
        "Measures of effectiveness": "`docs/plans/slices/S10-copilot-agui.md` \u00a77: a scripted session produces a proposal frame and a pending approval with zero `action_invocation`; approval executes exactly one invocation and the turn completes with `tool_calls[0].invocation_id`; a second decide is a no-op/409 and the invocation count stays 1; a reconnect with `Last-Event-ID` receives the turn once with no duplicate `seq` or invocation; a scope-absent tool is omitted from both `/api/copilot/actions` and `/mcp tools/list` and calling it is `403 action-forbidden`; an inference outage is 503 with zero tool calls; every mutating UI operation maps to an action or the declared chat-transport exemption. Targets: `copilot_session`, `copilot_surface`, `copilot_replay`, `copilot_turn`, `copilot_proposal`, `copilot_approve`, `copilot_reap`, `agui_parity`, `copilot_coverage`.",
        "Ownership": "S10 is the owning programme project and a fresh session is its executor. Channels are equivalent: a decision over Telegram, web or MCP closes the identical approval row and unlocks the identical execution job; there is one MCP surface, and the copilot never writes the database directly."
      },
      "created_at": "2026-12-04T05:43:21.391594+00:00",
      "enacting_actions": [],
      "id": "01a23f94-1eb2-73d2-8cdf-d0089b6d3462",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S10",
      "updated_at": "2026-12-04T05:43:25.726628+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
