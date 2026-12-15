# Statement Of Intent — MCP tasks — a long-running project asks for input

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:42.40845+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06c adds the MCP tasks extension (SEP-2663) to the existing `/mcp` surface, so a long-running project can return a durable task, wait on a human approval and be answered with `tasks/update`. The task id is the run id; the input request is the pending approval; there is no new table.",
        "Measures of effectiveness": "`docs/plans/slices/S06c-mcp-tasks.md` \u00a77: the extension is advertised at `initialize`; `projects.execute` returns `resultType:\"task\"`; a pending approval appears as `inputRequests`; `tasks/update` decides it; terminal status maps with `isError` on failure; the same update twice writes one `approval_decision`; a blank-reason reject leaves the input open; `tasks/cancel` voids pending approvals; cross-tenant ids are `-32602`; a restart mid-wait still answers; a one-hour wait leases no job. Targets: `mcp_tasks_contract`, `mcp_tasks`, `approval_dual`, `parity_http_mcp`, `only_projects_execute_is_task_capable`, `--check-lock`.",
        "Ownership": "S06c is the owning programme project and was built 2026-11-09. The task lifecycle is the run state machine, the answer is `approvals.decide`, and `projects.execute` is the only task-capable action; `mcp_server` keeps its own task runtime for other backends."
      },
      "created_at": "2026-12-04T05:42:37.824973+00:00",
      "enacting_actions": [],
      "id": "01a23f93-7483-79ff-9793-b057b57554bc",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06c",
      "updated_at": "2026-12-04T05:42:42.40845+00:00",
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
      "approved_at": "2026-12-04T05:42:42.40845+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06c adds the MCP tasks extension (SEP-2663) to the existing `/mcp` surface, so a long-running project can return a durable task, wait on a human approval and be answered with `tasks/update`. The task id is the run id; the input request is the pending approval; there is no new table.",
        "Measures of effectiveness": "`docs/plans/slices/S06c-mcp-tasks.md` \u00a77: the extension is advertised at `initialize`; `projects.execute` returns `resultType:\"task\"`; a pending approval appears as `inputRequests`; `tasks/update` decides it; terminal status maps with `isError` on failure; the same update twice writes one `approval_decision`; a blank-reason reject leaves the input open; `tasks/cancel` voids pending approvals; cross-tenant ids are `-32602`; a restart mid-wait still answers; a one-hour wait leases no job. Targets: `mcp_tasks_contract`, `mcp_tasks`, `approval_dual`, `parity_http_mcp`, `only_projects_execute_is_task_capable`, `--check-lock`.",
        "Ownership": "S06c is the owning programme project and was built 2026-11-09. The task lifecycle is the run state machine, the answer is `approvals.decide`, and `projects.execute` is the only task-capable action; `mcp_server` keeps its own task runtime for other backends."
      },
      "created_at": "2026-12-04T05:42:37.824973+00:00",
      "enacting_actions": [],
      "id": "01a23f93-7483-79ff-9793-b057b57554bc",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06c",
      "updated_at": "2026-12-04T05:42:42.40845+00:00",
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
      "approved_at": "2026-12-04T05:42:42.40845+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06c adds the MCP tasks extension (SEP-2663) to the existing `/mcp` surface, so a long-running project can return a durable task, wait on a human approval and be answered with `tasks/update`. The task id is the run id; the input request is the pending approval; there is no new table.",
        "Measures of effectiveness": "`docs/plans/slices/S06c-mcp-tasks.md` \u00a77: the extension is advertised at `initialize`; `projects.execute` returns `resultType:\"task\"`; a pending approval appears as `inputRequests`; `tasks/update` decides it; terminal status maps with `isError` on failure; the same update twice writes one `approval_decision`; a blank-reason reject leaves the input open; `tasks/cancel` voids pending approvals; cross-tenant ids are `-32602`; a restart mid-wait still answers; a one-hour wait leases no job. Targets: `mcp_tasks_contract`, `mcp_tasks`, `approval_dual`, `parity_http_mcp`, `only_projects_execute_is_task_capable`, `--check-lock`.",
        "Ownership": "S06c is the owning programme project and was built 2026-11-09. The task lifecycle is the run state machine, the answer is `approvals.decide`, and `projects.execute` is the only task-capable action; `mcp_server` keeps its own task runtime for other backends."
      },
      "created_at": "2026-12-04T05:42:37.824973+00:00",
      "enacting_actions": [],
      "id": "01a23f93-7483-79ff-9793-b057b57554bc",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06c",
      "updated_at": "2026-12-04T05:42:42.40845+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
