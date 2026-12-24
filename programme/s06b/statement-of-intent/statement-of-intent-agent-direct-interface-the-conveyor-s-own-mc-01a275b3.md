---
document_id: "01a275b3-fe19-71f7-94ff-882623da2943"
version: 1
title: "Statement Of Intent — Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "artefact:S06b:statement-of-intent:cbc6a977e7fd0d8c"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:01.250711+00:00"
---

# Statement Of Intent — Agent direct interface — the conveyor's own MCP surface

## Intended use

S06b makes the conveyor's own `/mcp` surface consumable by the `agent` app: the tool key, machine authentication, principal attribution and an `approvals.request` action, with no `nonagenticai_mcp_server` in the path. One real agent task must create a project, read its progress, answer an approval and close it.

This statement is recorded on the live `statement_of_intent` contract `01a23f93-5209-760c-a9a7-04b4af3a465e` titled "Statement of Intent — S06b" at phase `a`, version 2, for project `01a1d039-0d2a-7ea9-b809-929452f221fd`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:42:33.4455+00:00; the record was created at 2026-12-04T05:42:28.998249+00:00 and last updated at 2026-12-04T05:42:33.4455+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-c9f7-7097-a58c-1e6ce10fa765`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c9f7-7097-a58c-1e6ce10fa765`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:33.4455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06b makes the conveyor's own `/mcp` surface consumable by the `agent` app: the tool key, machine authentication, principal attribution and an `approvals.request` action, with no `nonagenticai_mcp_server` in the path. One real agent task must create a project, read its progress, answer an approval and close it.",
        "Measures of effectiveness": "`docs/plans/slices/S06b-agent-direct-interface.md` \u00a77: every MCP tool carries `_meta.operation` equal to its action name; a licence for tenant A cannot act for tenant B (403/unknown-sender, zero mutations); a JWT-shaped token that fails verification is never retried as a licence; a decision records `decided_by_kind='agent'` and `via`; `approvals.request` opens a standalone approval with NULL `run_id`; the end-to-end task evidence `docs/evidence/S06b-agent-task.md` contains the run id, project id and one decision and shows no `X-MCP-Binding` header or `mcp.mcp.svc` host. Targets: `mcp_meta`, `approval_dual`, `mcp_agent`, `--check-lock`.",
        "Ownership": "S06b is the owning programme project and supersedes `S06a`; the agent is a licence principal resolved to `app_user(kind='agent')`, and the conveyor's `/mcp` is the one agent interface. The tool set is the scoped `AGENT_TOOLS` allowlist, and the machine floor still refuses eval sign-off, held-out reads and administrative actions."
      },
      "created_at": "2026-12-04T05:42:28.998249+00:00",
      "enacting_actions": [],
      "id": "01a23f93-5209-760c-a9a7-04b4af3a465e",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06b",
      "updated_at": "2026-12-04T05:42:33.4455+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S06b is the owning programme project and supersedes `S06a`; the agent is a licence principal resolved to `app_user(kind='agent')`, and the conveyor's `/mcp` is the one agent interface. The tool set is the scoped `AGENT_TOOLS` allowlist, and the machine floor still refuses eval sign-off, held-out reads and administrative actions.

Ownership of this intent is recorded against contract `01a23f93-5209-760c-a9a7-04b4af3a465e` ("Statement of Intent — S06b", status `live`, phase `a`, version 2, project `01a1d039-0d2a-7ea9-b809-929452f221fd`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:42:33.4455+00:00; the record was created at 2026-12-04T05:42:28.998249+00:00 and updated at 2026-12-04T05:42:33.4455+00:00. The live meta gate for this record is `01a26900-c9f7-7097-a58c-1e6ce10fa765`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:33.4455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06b makes the conveyor's own `/mcp` surface consumable by the `agent` app: the tool key, machine authentication, principal attribution and an `approvals.request` action, with no `nonagenticai_mcp_server` in the path. One real agent task must create a project, read its progress, answer an approval and close it.",
        "Measures of effectiveness": "`docs/plans/slices/S06b-agent-direct-interface.md` \u00a77: every MCP tool carries `_meta.operation` equal to its action name; a licence for tenant A cannot act for tenant B (403/unknown-sender, zero mutations); a JWT-shaped token that fails verification is never retried as a licence; a decision records `decided_by_kind='agent'` and `via`; `approvals.request` opens a standalone approval with NULL `run_id`; the end-to-end task evidence `docs/evidence/S06b-agent-task.md` contains the run id, project id and one decision and shows no `X-MCP-Binding` header or `mcp.mcp.svc` host. Targets: `mcp_meta`, `approval_dual`, `mcp_agent`, `--check-lock`.",
        "Ownership": "S06b is the owning programme project and supersedes `S06a`; the agent is a licence principal resolved to `app_user(kind='agent')`, and the conveyor's `/mcp` is the one agent interface. The tool set is the scoped `AGENT_TOOLS` allowlist, and the machine floor still refuses eval sign-off, held-out reads and administrative actions."
      },
      "created_at": "2026-12-04T05:42:28.998249+00:00",
      "enacting_actions": [],
      "id": "01a23f93-5209-760c-a9a7-04b4af3a465e",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06b",
      "updated_at": "2026-12-04T05:42:33.4455+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S06b-agent-direct-interface.md` §7: every MCP tool carries `_meta.operation` equal to its action name; a licence for tenant A cannot act for tenant B (403/unknown-sender, zero mutations); a JWT-shaped token that fails verification is never retried as a licence; a decision records `decided_by_kind='agent'` and `via`; `approvals.request` opens a standalone approval with NULL `run_id`; the end-to-end task evidence `docs/evidence/S06b-agent-task.md` contains the run id, project id and one decision and shows no `X-MCP-Binding` header or `mcp.mcp.svc` host. Targets: `mcp_meta`, `approval_dual`, `mcp_agent`, `--check-lock`.

These measures are attached to the same contract `01a23f93-5209-760c-a9a7-04b4af3a465e` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c9f7-7097-a58c-1e6ce10fa765`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:33.4455+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06b makes the conveyor's own `/mcp` surface consumable by the `agent` app: the tool key, machine authentication, principal attribution and an `approvals.request` action, with no `nonagenticai_mcp_server` in the path. One real agent task must create a project, read its progress, answer an approval and close it.",
        "Measures of effectiveness": "`docs/plans/slices/S06b-agent-direct-interface.md` \u00a77: every MCP tool carries `_meta.operation` equal to its action name; a licence for tenant A cannot act for tenant B (403/unknown-sender, zero mutations); a JWT-shaped token that fails verification is never retried as a licence; a decision records `decided_by_kind='agent'` and `via`; `approvals.request` opens a standalone approval with NULL `run_id`; the end-to-end task evidence `docs/evidence/S06b-agent-task.md` contains the run id, project id and one decision and shows no `X-MCP-Binding` header or `mcp.mcp.svc` host. Targets: `mcp_meta`, `approval_dual`, `mcp_agent`, `--check-lock`.",
        "Ownership": "S06b is the owning programme project and supersedes `S06a`; the agent is a licence principal resolved to `app_user(kind='agent')`, and the conveyor's `/mcp` is the one agent interface. The tool set is the scoped `AGENT_TOOLS` allowlist, and the machine floor still refuses eval sign-off, held-out reads and administrative actions."
      },
      "created_at": "2026-12-04T05:42:28.998249+00:00",
      "enacting_actions": [],
      "id": "01a23f93-5209-760c-a9a7-04b4af3a465e",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06b",
      "updated_at": "2026-12-04T05:42:33.4455+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
