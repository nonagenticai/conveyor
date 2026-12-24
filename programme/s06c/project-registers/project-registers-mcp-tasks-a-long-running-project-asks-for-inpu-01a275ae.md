---
document_id: "01a275ae-f45b-71e7-a624-7f53374ca7a8"
version: 1
title: "Project Registers — MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "artefact:S06c:project-registers:a48fdd9d323a06ef"
category: "project-registers"
published_at: "2026-12-14T17:57:53.479665+00:00"
---

# Project Registers — MCP tasks — a long-running project asks for input

## Risks

The Risks register for Project Registers — MCP tasks — a long-running project asks for input holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06c-R1** — The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls. severity medium, probability low, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). `uq_run_live` permits two live rows when the discriminating column is null, so a check-then-insert in application code would let two live executions of the same project coexist under load. Migration 0023 adds a partial unique index. The risk that remains is a later migration dropping or widening it without knowing why it is partial. Response: Keep the index's comment and this risk row as the record of why it is partial, and refuse a migration that replaces it with a full unique index on the same columns. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#8. The row identifier is 01a2290c-c5b9-7e3c-bf1b-093ac31a5554, created at 2026-11-29T20:43:52.617077+00:00 and updated at 2026-11-29T20:43:52.617077+00:00.

- **S06c-R2** — The reaper must skip project executions, and its correctness depends on that predicate. severity medium, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). `reap_dead_runs_tx` now requires `card_id IS NOT NULL`, which is what keeps the reaper from killing a task that is legitimately waiting on a human for a day. If a later change relaxes the predicate, long-running tasks are reaped and the surface reports a cancellation nobody asked for. Response: Cover the reaper's project-execution exclusion with a test that fails if the predicate is widened, and treat the predicate as part of this project's contract rather than as an implementation detail. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#8. The row identifier is 01a2290c-cd1b-7e6f-aebd-9afa965f72bc, created at 2026-11-29T20:43:54.50468+00:00 and updated at 2026-11-29T20:43:54.50468+00:00.

- **S06c-R3** — The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing. severity medium, probability low, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). A terminal run is surfaced as a completed result carrying `isError`, and the terminal check runs before the approval check. Reverse the order and a failed run with a stale pending approval reports `inputRequests` for a task that will never accept an answer; drop the terminal check entirely and the client polls a dead task forever. Response: Assert both orderings in the contract suite: a failed run with a stale approval must terminate, not block. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#8. The row identifier is 01a2290c-d4b8-728a-85b6-56989a2769e9, created at 2026-11-29T20:43:56.450245+00:00 and updated at 2026-11-29T20:43:56.450245+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "`uq_run_live` permits two live rows when the discriminating column is null, so a check-then-insert in application code would let two live executions of the same project coexist under load. Migration 0023 adds a partial unique index. The risk that remains is a later migration dropping or widening it without knowing why it is partial.",
      "code": "S06c-R1",
      "created_at": "2026-11-29T20:43:52.617077+00:00",
      "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "Keep the index's comment and this risk row as the record of why it is partial, and refuse a migration that replaces it with a full unique index on the same columns.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls",
      "updated_at": "2026-11-29T20:43:52.617077+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`reap_dead_runs_tx` now requires `card_id IS NOT NULL`, which is what keeps the reaper from killing a task that is legitimately waiting on a human for a day. If a later change relaxes the predicate, long-running tasks are reaped and the surface reports a cancellation nobody asked for.",
      "code": "S06c-R2",
      "created_at": "2026-11-29T20:43:54.50468+00:00",
      "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "Cover the reaper's project-execution exclusion with a test that fails if the predicate is widened, and treat the predicate as part of this project's contract rather than as an implementation detail.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The reaper must skip project executions, and its correctness depends on that predicate",
      "updated_at": "2026-11-29T20:43:54.50468+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A terminal run is surfaced as a completed result carrying `isError`, and the terminal check runs before the approval check. Reverse the order and a failed run with a stale pending approval reports `inputRequests` for a task that will never accept an answer; drop the terminal check entirely and the client polls a dead task forever.",
      "code": "S06c-R3",
      "created_at": "2026-11-29T20:43:56.450245+00:00",
      "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "Assert both orderings in the contract suite: a failed run with a stale approval must terminate, not block.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing",
      "updated_at": "2026-11-29T20:43:56.450245+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — MCP tasks — a long-running project asks for input holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **U3-EXC-S06c** — Out-of-sequence closure accepted as a retrospective exception (S06c). severity P0, status accepted. Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates. The row identifier is 01a1fbae-6b35-7b52-a47a-43c0bf7199a3, created at 2026-11-21T01:17:54.134569+00:00 and updated at 2026-11-21T01:17:54.134569+00:00.

- **S06c-I1** — The record claimed built while carrying no charter, baseline, contract or Phase-G review. severity P1, status open. At the 2026-11-28 snapshot the project row is closed and its product is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A–D set and no compliance review. The gap is a record gap rather than a product gap; this pack supplies the set and the receipt proves it. Response: Supplied by this pack and proved by the project's receipt at the pinned snapshot. The row identifier is 01a2290c-dcba-7126-b861-9b485645ceb8, created at 2026-11-29T20:43:58.497377+00:00 and updated at 2026-11-29T20:43:58.497377+00:00.

- **S06c-I2** — The gate's first form could never match, and its zero-match run exited green. severity P2, status open. The plan's compiled-registry assertion originally grepped for `task_capable: true`, a flag carried by neither the admin action dump nor the committed action list. A filter that selects nothing exits 0, so a check that proved nothing read as a pass until the plan corrected it to read the compiled registry directly. Response: The corrected assertion is the one the receipt runs; the mistake is recorded so the pattern is not reintroduced by a later zero-match filter. The row identifier is 01a2290c-e37b-7bf2-a6e4-eec04facee35, created at 2026-11-29T20:44:00.243398+00:00 and updated at 2026-11-29T20:44:00.243398+00:00.

- **S06c-I3** — A progress percentage and push delivery are absent by scope, not by omission. severity P2, status open. The task surface reports state transitions but no percentage and no server push; the client polls. Both absences are deliberate per the slice plan's boundary, but an MCP client author reading the protocol spec may expect them, so the absence needs a record rather than a silence. Response: Document the polling-only contract in the project brief and treat a push or percentage request as a new unit rather than a defect in this one. The row identifier is 01a2290c-eb1a-7b45-82e5-2448fff18f7b, created at 2026-11-29T20:44:02.187262+00:00 and updated at 2026-11-29T20:44:02.187262+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S06c",
      "created_at": "2026-11-21T01:17:54.134569+00:00",
      "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)",
      "updated_at": "2026-11-21T01:17:54.134569+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is closed and its product is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A\u2013D set and no compliance review. The gap is a record gap rather than a product gap; this pack supplies the set and the receipt proves it.",
      "code": "S06c-I1",
      "created_at": "2026-11-29T20:43:58.497377+00:00",
      "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "Supplied by this pack and proved by the project's receipt at the pinned snapshot.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review",
      "updated_at": "2026-11-29T20:43:58.497377+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's compiled-registry assertion originally grepped for `task_capable: true`, a flag carried by neither the admin action dump nor the committed action list. A filter that selects nothing exits 0, so a check that proved nothing read as a pass until the plan corrected it to read the compiled registry directly.",
      "code": "S06c-I2",
      "created_at": "2026-11-29T20:44:00.243398+00:00",
      "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "The corrected assertion is the one the receipt runs; the mistake is recorded so the pattern is not reintroduced by a later zero-match filter.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "The gate's first form could never match, and its zero-match run exited green",
      "updated_at": "2026-11-29T20:44:00.243398+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The task surface reports state transitions but no percentage and no server push; the client polls. Both absences are deliberate per the slice plan's boundary, but an MCP client author reading the protocol spec may expect them, so the absence needs a record rather than a silence.",
      "code": "S06c-I3",
      "created_at": "2026-11-29T20:44:02.187262+00:00",
      "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": "Document the polling-only contract in the project brief and treat a push or percentage request as a new unit rather than a defect in this one.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "A progress percentage and push delivery are absent by scope, not by omission",
      "updated_at": "2026-11-29T20:44:02.187262+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — MCP tasks — a long-running project asks for input holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06c-A1** — The 2026-11-28 rework snapshot is the authoritative record for S06c. status open. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changed after the snapshot is out of scope for this pack by construction. The row identifier is 01a2290c-f19d-7954-bd16-6d4576745494, created at 2026-11-29T20:44:03.854001+00:00 and updated at 2026-11-29T20:44:03.854001+00:00.

- **S06c-A2** — A conforming MCP client accepts polling as the only delivery mechanism. status open. The protocol allows push; this implementation does not provide it. The assumption is that a conforming client treats push as optional, which the slice plan's decisions assert when they keep polling as the fallback. The row identifier is 01a2290c-f8fc-7592-b20c-a8d4e6efcdcf, created at 2026-11-29T20:44:05.742849+00:00 and updated at 2026-11-29T20:44:05.742849+00:00.

- **S06c-A3** — One live execution per project is the right cardinality. status open. The partial unique index enforces it. The assumption is that a project is a single unit of concurrent work; if a project ever needs two live executions the index is the thing that will say so, loudly, at the second start. The row identifier is 01a2290d-0172-70c5-90c6-4223b88e871d, created at 2026-11-29T20:44:07.91442+00:00 and updated at 2026-11-29T20:44:07.91442+00:00.

- **S06c-A4** — The approval is a sufficient input request. status open. The task's `inputRequests` are the project's pending approvals, and there is no other kind of input the surface accepts. A future input type — a form, a selection — would need its own mapping rather than a widening of the approval path. The row identifier is 01a2290d-0949-79d0-88d3-57d990012adf, created at 2026-11-29T20:44:09.919743+00:00 and updated at 2026-11-29T20:44:09.919743+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changed after the snapshot is out of scope for this pack by construction.",
      "code": "S06c-A1",
      "created_at": "2026-11-29T20:44:03.854001+00:00",
      "id": "01a2290c-f19d-7954-bd16-6d4576745494",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c",
      "updated_at": "2026-11-29T20:44:03.854001+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The protocol allows push; this implementation does not provide it. The assumption is that a conforming client treats push as optional, which the slice plan's decisions assert when they keep polling as the fallback.",
      "code": "S06c-A2",
      "created_at": "2026-11-29T20:44:05.742849+00:00",
      "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A conforming MCP client accepts polling as the only delivery mechanism",
      "updated_at": "2026-11-29T20:44:05.742849+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The partial unique index enforces it. The assumption is that a project is a single unit of concurrent work; if a project ever needs two live executions the index is the thing that will say so, loudly, at the second start.",
      "code": "S06c-A3",
      "created_at": "2026-11-29T20:44:07.91442+00:00",
      "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One live execution per project is the right cardinality",
      "updated_at": "2026-11-29T20:44:07.91442+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The task's `inputRequests` are the project's pending approvals, and there is no other kind of input the surface accepts. A future input type \u2014 a form, a selection \u2014 would need its own mapping rather than a widening of the approval path.",
      "code": "S06c-A4",
      "created_at": "2026-11-29T20:44:09.919743+00:00",
      "id": "01a2290d-0949-79d0-88d3-57d990012adf",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The approval is a sufficient input request",
      "updated_at": "2026-11-29T20:44:09.919743+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — MCP tasks — a long-running project asks for input holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06c-D1** — S06c depends on S04, S05 and S06. status open. The project row records the edges. S04 supplies the action registry and the `/mcp` transport, S05 the project and card actions, and S06 the run and approval state machines together with the events the task surface reads. The row identifier is 01a2290d-118f-79db-945c-573839d4e52f, created at 2026-11-29T20:44:12.038218+00:00 and updated at 2026-11-29T20:44:12.038218+00:00.

- **S06c-D2** — S06b supplies the licence principal the task surface authenticates. status open. A task-capable call is still a licence-principal call; S06b's machine-auth resolution and tool list are what make the call attributable. Without that principal the task would be anonymous and the ownership failures would have nothing to compare. The row identifier is 01a2290d-18c2-73a3-96d5-3aadc1450ecf, created at 2026-11-29T20:44:13.878559+00:00 and updated at 2026-11-29T20:44:13.878559+00:00.

- **S06c-D3** — S13 populates `statusMessage` and the agent's own task support is a separate plan. status open. The task status text is S13's to fill and the agent's client-side task support against external servers is a separate plan with its own gate. Recording both stops a reader treating an empty status message as an S06c defect. The row identifier is 01a2290d-2013-7023-a9d0-39477561ed04, created at 2026-11-29T20:44:15.728973+00:00 and updated at 2026-11-29T20:44:15.728973+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records the edges. S04 supplies the action registry and the `/mcp` transport, S05 the project and card actions, and S06 the run and approval state machines together with the events the task surface reads.",
      "code": "S06c-D1",
      "created_at": "2026-11-29T20:44:12.038218+00:00",
      "id": "01a2290d-118f-79db-945c-573839d4e52f",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S06c depends on S04, S05 and S06",
      "updated_at": "2026-11-29T20:44:12.038218+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A task-capable call is still a licence-principal call; S06b's machine-auth resolution and tool list are what make the call attributable. Without that principal the task would be anonymous and the ownership failures would have nothing to compare.",
      "code": "S06c-D2",
      "created_at": "2026-11-29T20:44:13.878559+00:00",
      "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S06b supplies the licence principal the task surface authenticates",
      "updated_at": "2026-11-29T20:44:13.878559+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The task status text is S13's to fill and the agent's client-side task support against external servers is a separate plan with its own gate. Recording both stops a reader treating an empty status message as an S06c defect.",
      "code": "S06c-D3",
      "created_at": "2026-11-29T20:44:15.728973+00:00",
      "id": "01a2290d-2013-7023-a9d0-39477561ed04",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan",
      "updated_at": "2026-11-29T20:44:15.728973+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — MCP tasks — a long-running project asks for input holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06c-B1** — A long-running project becomes a durable task with no second store. status open. Before the task protocol a client that disconnected lost the ability to follow the project without re-deriving its state from the run table. After it, the run is the task and the client polls a standard surface. The benefit is structural and is proved by the contract suite rather than by a measurement. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#1. The row identifier is 01a2290d-27ea-7425-8d45-7e69a93c7259, created at 2026-11-29T20:44:17.757512+00:00 and updated at 2026-11-29T20:44:17.757512+00:00.

- **S06c-B2** — A blocked project is answerable through the protocol that started it. status open. The `inputRequests` listing and the `tasks/update` answer mean a client needs one surface, not two, to start work and to unblock it. The benefit is observed in the single round-trip test that starts a project, receives a task, answers the approval and reads a terminal result. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#7. The row identifier is 01a2290d-2ec5-7e77-b9a0-4d4b8636962d, created at 2026-11-29T20:44:19.516859+00:00 and updated at 2026-11-29T20:44:19.516859+00:00.

- **S06c-B3** — One task-capable action keeps the surface small. status open. `projects.execute` is the only action that returns a task, asserted against the compiled registry. A surface where every action could be a task would make the client's lifecycle handling universal and the server's contract unprovable; one action keeps both bounded. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#7. The row identifier is 01a2290d-3690-7ca2-9eaf-ce18c4d260ec, created at 2026-11-29T20:44:21.51087+00:00 and updated at 2026-11-29T20:44:21.51087+00:00.

- **S06c-B4** — Ownership failures are indistinguishable. status open. Every ownership failure returns the same `-32602`, so the endpoint cannot be used to probe which project ids exist. The benefit is a security property and is measured by the suite that asserts one code across the failure cases. Links recorded on the row are requirements: docs/plans/slices/S06c-mcp-tasks.md#8. The row identifier is 01a2290d-3dde-784c-8f5d-8a1ce420e58f, created at 2026-11-29T20:44:23.378794+00:00 and updated at 2026-11-29T20:44:23.378794+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Before the task protocol a client that disconnected lost the ability to follow the project without re-deriving its state from the run table. After it, the run is the task and the client polls a standard surface. The benefit is structural and is proved by the contract suite rather than by a measurement.",
      "code": "S06c-B1",
      "created_at": "2026-11-29T20:44:17.757512+00:00",
      "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A long-running project becomes a durable task with no second store",
      "updated_at": "2026-11-29T20:44:17.757512+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The `inputRequests` listing and the `tasks/update` answer mean a client needs one surface, not two, to start work and to unblock it. The benefit is observed in the single round-trip test that starts a project, receives a task, answers the approval and reads a terminal result.",
      "code": "S06c-B2",
      "created_at": "2026-11-29T20:44:19.516859+00:00",
      "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A blocked project is answerable through the protocol that started it",
      "updated_at": "2026-11-29T20:44:19.516859+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`projects.execute` is the only action that returns a task, asserted against the compiled registry. A surface where every action could be a task would make the client's lifecycle handling universal and the server's contract unprovable; one action keeps both bounded.",
      "code": "S06c-B3",
      "created_at": "2026-11-29T20:44:21.51087+00:00",
      "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One task-capable action keeps the surface small",
      "updated_at": "2026-11-29T20:44:21.51087+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Every ownership failure returns the same `-32602`, so the endpoint cannot be used to probe which project ids exist. The benefit is a security property and is measured by the suite that asserts one code across the failure cases.",
      "code": "S06c-B4",
      "created_at": "2026-11-29T20:44:23.378794+00:00",
      "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06c-mcp-tasks.md#8"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Ownership failures are indistinguishable",
      "updated_at": "2026-11-29T20:44:23.378794+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — MCP tasks — a long-running project asks for input holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S06c-177158** — The retrospective rework of S06c. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a2290d-458a-76bf-9838-2ff7af213a0f. The row identifier is 01a2290e-4b55-75e6-a091-c3cce6177158, created at 2026-11-29T20:45:32.355489+00:00 and updated at 2026-11-29T20:45:36.772415+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S06c-177158",
      "created_at": "2026-11-29T20:45:32.355489+00:00",
      "id": "01a2290e-4b55-75e6-a091-c3cce6177158",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S06c",
      "updated_at": "2026-11-29T20:45:36.772415+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — MCP tasks — a long-running project asks for input registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S06c-R1 (Risks): requirements: docs/plans/slices/S06c-mcp-tasks.md#8.
- S06c-R2 (Risks): requirements: docs/plans/slices/S06c-mcp-tasks.md#8.
- S06c-R3 (Risks): requirements: docs/plans/slices/S06c-mcp-tasks.md#8.
- S06c-B1 (Benefits): requirements: docs/plans/slices/S06c-mcp-tasks.md#1.
- S06c-B2 (Benefits): requirements: docs/plans/slices/S06c-mcp-tasks.md#7.
- S06c-B3 (Benefits): requirements: docs/plans/slices/S06c-mcp-tasks.md#7.
- S06c-B4 (Benefits): requirements: docs/plans/slices/S06c-mcp-tasks.md#8.
