---
document_id: "01a275af-26a0-7230-8f89-4078be895b5a"
version: 1
title: "Project Registers — Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "artefact:S06d:project-registers:97b9cacc72c748ca"
category: "project-registers"
published_at: "2026-12-14T17:58:11.327650+00:00"
---

# Project Registers — Interaction connector standard — web, Telegram, MCP first

## Risks

This section records the 3 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06d-R1** — The close sweep's notification half can lose a closure notice. severity low probability low impact 2 status open review_at 2026-12-12 owner: the operations lead (conveyor-e2e). The close action's status guard is the arbiter and the sweep is only the notification half. A worker stop between the guard and the sweep leaves the losing deliveries live until the next sweep, and the closure notice for that dispatch can be lost. The plan's trap 4 says a delivered sibling stays delivered and only live rows expire. Response: Read the dispatch and delivery rows after a close in the interaction suite; if a live row survives a sweep, record the incident and repair the sweep, never weaken the status guard.

- **S06d-R2** — A webhook sender can replay a command when a business refusal is read as a server failure. severity medium probability medium impact 3 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). Webhook senders retry non-2xx, so a business refusal must be a 200 ack and only a server-side failure may ask for a retry. A new connector that answers a refused command with a retryable status causes the sender to repeat it, and the dispatch primary key does not protect the inbound command path itself. Response: State the refusal status in the connector contract and assert it in the inbound suite before a new kind is bound; treat a retried business refusal as a defect of the adapter, not of the sender.

- **S06d-R3** — Migration 0038 lifts FORCE RLS on membership for the service-identity backfill. severity medium probability low impact 4 status open review_at 2026-12-12 owner: the operations lead (conveyor-e2e). The migration follows the 0028 pattern: it lifts FORCE row-level security on membership for the connector service-identity backfill and restores it before the migration ends. A failure inside that window would leave membership without forced row-level security, which is a tenancy exposure rather than a build problem. Response: Keep the backfill inside one transaction and assert the restored FORCE flag in the migration's own verification; an operator re-reads `relrowsecurity`/`relforcerowsecurity` after any migration failure on membership.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The close action's status guard is the arbiter and the sweep is only the notification half. A worker stop between the guard and the sweep leaves the losing deliveries live until the next sweep, and the closure notice for that dispatch can be lost. The plan's trap 4 says a delivered sibling stays delivered and only live rows expire.",
      "code": "S06d-R1",
      "created_at": "2026-11-29T21:21:37.580188+00:00",
      "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06d-connector-standard.md#6"
        ]
      },
      "meta": {
        "owner": "the operations lead (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "Read the dispatch and delivery rows after a close in the interaction suite; if a live row survives a sweep, record the incident and repair the sweep, never weaken the status guard.",
      "review_at": "2026-12-12",
      "severity": "low",
      "status": "open",
      "title": "The close sweep's notification half can lose a closure notice",
      "updated_at": "2026-11-29T21:21:37.580188+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Webhook senders retry non-2xx, so a business refusal must be a 200 ack and only a server-side failure may ask for a retry. A new connector that answers a refused command with a retryable status causes the sender to repeat it, and the dispatch primary key does not protect the inbound command path itself.",
      "code": "S06d-R2",
      "created_at": "2026-11-29T21:21:39.542778+00:00",
      "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06d-connector-standard.md#6"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "State the refusal status in the connector contract and assert it in the inbound suite before a new kind is bound; treat a retried business refusal as a defect of the adapter, not of the sender.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "A webhook sender can replay a command when a business refusal is read as a server failure",
      "updated_at": "2026-11-29T21:21:39.542778+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The migration follows the 0028 pattern: it lifts FORCE row-level security on membership for the connector service-identity backfill and restores it before the migration ends. A failure inside that window would leave membership without forced row-level security, which is a tenancy exposure rather than a build problem.",
      "code": "S06d-R3",
      "created_at": "2026-11-29T21:21:41.598599+00:00",
      "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S06d-connector-standard.md#6"
        ]
      },
      "meta": {
        "owner": "the operations lead (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "Keep the backfill inside one transaction and assert the restored FORCE flag in the migration's own verification; an operator re-reads `relrowsecurity`/`relforcerowsecurity` after any migration failure on membership.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill",
      "updated_at": "2026-11-29T21:21:41.598599+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 4 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **U3-EXC-S06d** — Out-of-sequence closure accepted as a retrospective exception (S06d). severity P0 status accepted. Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.

- **S06d-I1** — The project row is closed with no closure review and an empty closure-outputs declaration. severity medium status open. At the 2026-11-28 snapshot the project row records status closed and measured_status built while meta.closure_outputs is empty, and no closure review exists for S06d. The audit carries this as closed_without_closure_review:S06d. The capability and its suites exist; the closure record did not until this pack. Response: This pack supplies the closure review and the project-brief and evidence outputs the close gate declares; the factory declares the closure outputs and the project is re-closed through the gate with a receipt.

- **S06d-I2** — Nine mandatory records were never published for S06d. severity medium status open. The open audit packages name change control, the project baseline, the project registers, the WBS, the architecture-artefact set, the compliance review, the delivery contract and the Phase-G review as absent or partial, and the closure review is missing. The build was gated; the lifecycle set around it was not authored at delivery time. Response: This pack authors the charter, the seven-artefact Phase A–D set, the five register kinds, the WBS deliverable, the delivery contract, the Phase-G review, the project brief, the evidence output and the closure review; the factory publishes them and the receipt is read against the manifest.

- **S06d-I3** — The full workspace suite was not repeated end-to-end after the five-failure fix. severity low status open. The slice plan's §5 records that the first full workspace run found exactly five failures, that each affected binary was re-run green after the fix, and that the full suite was not repeated end-to-end afterwards. A regression outside the affected binaries is therefore not excluded by the recorded gate, and no later record in this pack claims otherwise. Response: Run the full workspace suite on the pull request that lands this pack and record the result against this issue; close it only on a clean whole-workspace run at the pinned revision.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S06d",
      "created_at": "2026-11-21T01:18:09.959635+00:00",
      "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)",
      "updated_at": "2026-11-21T01:18:09.959635+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row records status closed and measured_status built while meta.closure_outputs is empty, and no closure review exists for S06d. The audit carries this as closed_without_closure_review:S06d. The capability and its suites exist; the closure record did not until this pack.",
      "code": "S06d-I1",
      "created_at": "2026-11-29T21:21:43.621343+00:00",
      "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "This pack supplies the closure review and the project-brief and evidence outputs the close gate declares; the factory declares the closure outputs and the project is re-closed through the gate with a receipt.",
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The project row is closed with no closure review and an empty closure-outputs declaration",
      "updated_at": "2026-11-29T21:21:43.621343+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The open audit packages name change control, the project baseline, the project registers, the WBS, the architecture-artefact set, the compliance review, the delivery contract and the Phase-G review as absent or partial, and the closure review is missing. The build was gated; the lifecycle set around it was not authored at delivery time.",
      "code": "S06d-I2",
      "created_at": "2026-11-29T21:21:45.571392+00:00",
      "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "This pack authors the charter, the seven-artefact Phase A\u2013D set, the five register kinds, the WBS deliverable, the delivery contract, the Phase-G review, the project brief, the evidence output and the closure review; the factory publishes them and the receipt is read against the manifest.",
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "Nine mandatory records were never published for S06d",
      "updated_at": "2026-11-29T21:21:45.571392+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The slice plan's \u00a75 records that the first full workspace run found exactly five failures, that each affected binary was re-run green after the fix, and that the full suite was not repeated end-to-end afterwards. A regression outside the affected binaries is therefore not excluded by the recorded gate, and no later record in this pack claims otherwise.",
      "code": "S06d-I3",
      "created_at": "2026-11-29T21:21:47.67923+00:00",
      "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": "Run the full workspace suite on the pull request that lands this pack and record the result against this issue; close it only on a clean whole-workspace run at the pinned revision.",
      "review_at": null,
      "severity": "low",
      "status": "open",
      "title": "The full workspace suite was not repeated end-to-end after the five-failure fix",
      "updated_at": "2026-11-29T21:21:47.67923+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 3 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06d-A1** — The 2026-11-28 rework snapshot is the authoritative record for S06d. status held. The delivery contract judges acceptance against the record at the pinned rework snapshot, and the content checker refuses any id that appears nowhere in it. Every judgement in this pack is read from that snapshot, so if it is incomplete or stale for S06d the pack's facts and the re-close move with it.

- **S06d-A2** — The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries. status held. The plan records clippy, fmt, the served lock and the affected binaries green at that revision, and the snapshot records measured_status built. The assumption is that the tree at the snapshot still carries that state; if the tree has drifted since the gate, the pack's acceptance claims move with the drift rather than being re-asserted.

- **S06d-A3** — The tenant-admin grant matrix cannot widen the computed machine floor. status held. machine_forbidden is computed from an action's declared scopes and resource, and both channels.policy_set and invoke enforce it. The assumption is that the computation is read at invocation time and has not been relaxed; if a stored grant could widen the floor, the standard's central security claim would fail.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the record at the pinned rework snapshot, and the content checker refuses any id that appears nowhere in it. Every judgement in this pack is read from that snapshot, so if it is incomplete or stale for S06d the pack's facts and the re-close move with it.",
      "code": "S06d-A1",
      "created_at": "2026-11-29T21:21:49.632671+00:00",
      "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d",
      "updated_at": "2026-11-29T21:21:49.632671+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan records clippy, fmt, the served lock and the affected binaries green at that revision, and the snapshot records measured_status built. The assumption is that the tree at the snapshot still carries that state; if the tree has drifted since the gate, the pack's acceptance claims move with the drift rather than being re-asserted.",
      "code": "S06d-A2",
      "created_at": "2026-11-29T21:21:51.580763+00:00",
      "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries",
      "updated_at": "2026-11-29T21:21:51.580763+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "machine_forbidden is computed from an action's declared scopes and resource, and both channels.policy_set and invoke enforce it. The assumption is that the computation is read at invocation time and has not been relaxed; if a stored grant could widen the floor, the standard's central security claim would fail.",
      "code": "S06d-A3",
      "created_at": "2026-11-29T21:21:53.580678+00:00",
      "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The tenant-admin grant matrix cannot widen the computed machine floor",
      "updated_at": "2026-11-29T21:21:53.580678+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 2 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06d-D1** — S06d depends on S02, S04, S05, S06, S06b and S06c. status met. The project row records needs edges to all six. S02 supplies the workspace, tenancy, auth, jobs and SSE skeleton, S04 the action registry and the invoke authority, S05 the project and card actions the grammar can reach, S06 the approval machine and events, S06b the licence machine principal that makes mcp a connector identity, and S06c the MCP task extension. At the 2026-11-28 snapshot S02, S04, S06b and S06c are closed; S05 and S06 remain active rows while measured built.

- **S06d-D2** — The standard is a prerequisite for every later interaction connector. status open. Web, Telegram and MCP are the first three instances, and the standard exists so the next connector is one registry entry rather than a new subsystem. The project row records no outbound block on a named project, so this is carried as a dependency of the standard's consumers: a later connector that does not bind through the kinds registry and the shared grammar would reopen the cost S06d removed.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records needs edges to all six. S02 supplies the workspace, tenancy, auth, jobs and SSE skeleton, S04 the action registry and the invoke authority, S05 the project and card actions the grammar can reach, S06 the approval machine and events, S06b the licence machine principal that makes mcp a connector identity, and S06c the MCP task extension. At the 2026-11-28 snapshot S02, S04, S06b and S06c are closed; S05 and S06 remain active rows while measured built.",
      "code": "S06d-D1",
      "created_at": "2026-11-29T21:21:55.612211+00:00",
      "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "S06d depends on S02, S04, S05, S06, S06b and S06c",
      "updated_at": "2026-11-29T21:21:55.612211+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Web, Telegram and MCP are the first three instances, and the standard exists so the next connector is one registry entry rather than a new subsystem. The project row records no outbound block on a named project, so this is carried as a dependency of the standard's consumers: a later connector that does not bind through the kinds registry and the shared grammar would reopen the cost S06d removed.",
      "code": "S06d-D2",
      "created_at": "2026-11-29T21:21:57.336791+00:00",
      "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The standard is a prerequisite for every later interaction connector",
      "updated_at": "2026-11-29T21:21:57.336791+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 3 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S06d-B1** — The next connector is one registry entry instead of a new subsystem. status open. A ConnectorSpec per kind plus one binding row means the platform payload parser is the only per-kind code; the command grammar, identity, grants, retries and delivery state are core. The benefit is a structural reduction in the cost of adding an interaction app, declared in the charter and carried by the connectors module and the binding action rather than by a measured saving.

- **S06d-B2** — One approval resolves once across every channel, with the loss recorded. status open. The dispatcher offers a pending approval to every eligible machine binding and human web inbox, and the first terminal decision expires the live siblings with a superseded last_error while sending one closure notice per dispatch. The benefit is a single decision with an auditable loss, and it is achieved without a second state machine.

- **S06d-B3** — The machine floor and human-only eval gates are enforced structurally. status open. The machine floor is computed from declared scopes and resource and enforced at both policy_set and invoke, so no stored grant can widen it; the shared decision writer refuses a non-human or non-evals:approve decision on an eval approval, and the dispatcher never offers such a gate to a machine channel. The benefit is that the two boundaries hold without an operator remembering them.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "A ConnectorSpec per kind plus one binding row means the platform payload parser is the only per-kind code; the command grammar, identity, grants, retries and delivery state are core. The benefit is a structural reduction in the cost of adding an interaction app, declared in the charter and carried by the connectors module and the binding action rather than by a measured saving.",
      "code": "S06d-B1",
      "created_at": "2026-11-29T21:21:59.475713+00:00",
      "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The next connector is one registry entry instead of a new subsystem",
      "updated_at": "2026-11-29T21:21:59.475713+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The dispatcher offers a pending approval to every eligible machine binding and human web inbox, and the first terminal decision expires the live siblings with a superseded last_error while sending one closure notice per dispatch. The benefit is a single decision with an auditable loss, and it is achieved without a second state machine.",
      "code": "S06d-B2",
      "created_at": "2026-11-29T21:22:01.364626+00:00",
      "id": "01a2292f-b221-706e-b848-413d9b04f071",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One approval resolves once across every channel, with the loss recorded",
      "updated_at": "2026-11-29T21:22:01.364626+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The machine floor is computed from declared scopes and resource and enforced at both policy_set and invoke, so no stored grant can widen it; the shared decision writer refuses a non-human or non-evals:approve decision on an eval approval, and the dispatcher never offers such a gate to a machine channel. The benefit is that the two boundaries hold without an operator remembering them.",
      "code": "S06d-B3",
      "created_at": "2026-11-29T21:22:03.153169+00:00",
      "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The machine floor and human-only eval gates are enforced structurally",
      "updated_at": "2026-11-29T21:22:03.153169+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S06d-6bf72a** — The retrospective rework of S06d. status approved baseline_ref 01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S06d-6bf72a",
      "created_at": "2026-11-29T21:23:16.413407+00:00",
      "id": "01a22930-d75b-77fd-92b6-3ff33a6bf72a",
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
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S06d",
      "updated_at": "2026-11-29T21:23:21.103134+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
