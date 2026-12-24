---
document_id: "01a275ae-fc30-71ae-891a-a38c8c1f0b21"
version: 1
title: "Project Registers — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:project-registers:82f731aa0c9e1e09"
category: "project-registers"
published_at: "2026-12-14T17:58:08.847931+00:00"
---

# Project Registers — Inference ledger and prompt audit

## Risks

The Risks register for Project Registers — Inference ledger and prompt audit holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S16-R1** — The live-router rehearsal is pending, so the field-for-field claim is proved on a stub. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The shipped capture test asserts the stored row against the router's usage schema, but it runs against a stub transport. The slice plan's live rehearsal, which needs a real router token, is marked ignored and has not been run. Until it is, the field-for-field property is evidenced for the schema and the seam, not for a live provider response. Response: Run the ignored live rehearsal against the estate router and attach its output to the project's evidence before any tranche review claims live capture. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#7. The row identifier is 01a22918-e230-7ca5-a325-53ed1604d3da, created at 2026-11-29T20:57:06.340784+00:00 and updated at 2026-11-29T20:57:06.340784+00:00.

- **S16-R2** — Capture shares the call's transaction, so a database failure can roll back the ledger row. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The capture is written inside the call's own transaction so that it can never fail the call. The consequence is the mirror image: a genuine database failure rolls the audit row back with the rest of the transaction, and a call that happened leaves no ledger trace. The trade is deliberate but it is not free, and a silent under-count is harder to notice than a failed call. Response: Alert on a router call count that exceeds the ledger row count over a window, so the rollback case surfaces as a discrepancy rather than as an absence. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#8. The row identifier is 01a22918-e9bc-7ce1-ba59-11586f6b041a, created at 2026-11-29T20:57:08.277432+00:00 and updated at 2026-11-29T20:57:08.277432+00:00.

- **S16-R3** — Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it. severity low, probability low, impact 2, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The joins to `procedure`, `procedure_step`, `run_step` and `conversation_turn` are integers rather than foreign keys, because database-level referential integrity runs outside row-level security and would let one tenant's check read another's rows. An orphaned ledger row is therefore permitted by construction, and the grouping report is the only thing between the design and a silently unattributed cost. Response: Keep the report's group-by on the prompt sha, and treat an unattributed row count above zero as a finding rather than as noise. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#9. The row identifier is 01a22918-f211-78f6-b69d-01363f1339cd, created at 2026-11-29T20:57:10.404901+00:00 and updated at 2026-11-29T20:57:10.404901+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The shipped capture test asserts the stored row against the router's usage schema, but it runs against a stub transport. The slice plan's live rehearsal, which needs a real router token, is marked ignored and has not been run. Until it is, the field-for-field property is evidenced for the schema and the seam, not for a live provider response.",
      "code": "S16-R1",
      "created_at": "2026-11-29T20:57:06.340784+00:00",
      "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#7"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Run the ignored live rehearsal against the estate router and attach its output to the project's evidence before any tranche review claims live capture.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub",
      "updated_at": "2026-11-29T20:57:06.340784+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The capture is written inside the call's own transaction so that it can never fail the call. The consequence is the mirror image: a genuine database failure rolls the audit row back with the rest of the transaction, and a call that happened leaves no ledger trace. The trade is deliberate but it is not free, and a silent under-count is harder to notice than a failed call.",
      "code": "S16-R2",
      "created_at": "2026-11-29T20:57:08.277432+00:00",
      "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Alert on a router call count that exceeds the ledger row count over a window, so the rollback case surfaces as a discrepancy rather than as an absence.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row",
      "updated_at": "2026-11-29T20:57:08.277432+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The joins to `procedure`, `procedure_step`, `run_step` and `conversation_turn` are integers rather than foreign keys, because database-level referential integrity runs outside row-level security and would let one tenant's check read another's rows. An orphaned ledger row is therefore permitted by construction, and the grouping report is the only thing between the design and a silently unattributed cost.",
      "code": "S16-R3",
      "created_at": "2026-11-29T20:57:10.404901+00:00",
      "id": "01a22918-f211-78f6-b69d-01363f1339cd",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#9"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Keep the report's group-by on the prompt sha, and treat an unattributed row count above zero as a finding rather than as noise.",
      "review_at": "2026-12-12",
      "severity": "low",
      "status": "open",
      "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it",
      "updated_at": "2026-11-29T20:57:10.404901+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Inference ledger and prompt audit holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **U3-EXC-S16** — Out-of-sequence closure accepted as a retrospective exception (S16). severity P0, status accepted. Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates. The row identifier is 01a1fbae-890b-76fc-b665-8ad8d56ced7b, created at 2026-11-21T01:18:01.784553+00:00 and updated at 2026-11-21T01:18:01.784553+00:00.

- **S16-I1** — The record claimed built while carrying no charter, baseline, contract or Phase-G review. severity P1, status open. At the 2026-11-28 snapshot the project row is closed and its product is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A–D set and no compliance review. The gap is a record gap, not a product gap: this pack supplies the set and the receipt proves it. Response: Supplied by this pack and proved by the project's receipt at the pinned snapshot. The row identifier is 01a22918-f97f-7f19-a327-22d07a618851, created at 2026-11-29T20:57:12.310202+00:00 and updated at 2026-11-29T20:57:12.310202+00:00.

- **S16-I2** — Retention is declared at ninety days but its prune schedules are S17's. severity P2, status open. The retention decision is ninety days and the report groups by prompt sha from day one, but the two prune schedule rows the decision needs are deferred to S17 and are not in the record. A declared retention with no executing schedule is a policy statement, not a control, and the tranche review should read it that way. Response: Carry the deferral into S17's acceptance and record it in the tranche-7 review's risk section rather than treating retention as delivered. The row identifier is 01a22919-01bd-7944-b1d0-ae6175851e70, created at 2026-11-29T20:57:14.415502+00:00 and updated at 2026-11-29T20:57:14.415502+00:00.

- **S16-I3** — A provider that omits the cache class records unknown rather than a guess. severity P2, status open. The cache status is derived from the response, never the request, and falls to `unknown` when the provider omits the class. That is the right call for honesty and the wrong one for a savings report: an under-reported cache benefit looks like a system that caches badly. The row is correct; the report needs to separate `unknown` from `miss` before anyone reads a trend from it. Response: Keep `unknown` as its own report bucket and refuse to fold it into `miss` in any downstream aggregate. The row identifier is 01a22919-09de-7c91-8b7e-3094dd3250ec, created at 2026-11-29T20:57:16.491397+00:00 and updated at 2026-11-29T20:57:16.491397+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S16",
      "created_at": "2026-11-21T01:18:01.784553+00:00",
      "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S16)",
      "updated_at": "2026-11-21T01:18:01.784553+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is closed and its product is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A\u2013D set and no compliance review. The gap is a record gap, not a product gap: this pack supplies the set and the receipt proves it.",
      "code": "S16-I1",
      "created_at": "2026-11-29T20:57:12.310202+00:00",
      "id": "01a22918-f97f-7f19-a327-22d07a618851",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Supplied by this pack and proved by the project's receipt at the pinned snapshot.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review",
      "updated_at": "2026-11-29T20:57:12.310202+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The retention decision is ninety days and the report groups by prompt sha from day one, but the two prune schedule rows the decision needs are deferred to S17 and are not in the record. A declared retention with no executing schedule is a policy statement, not a control, and the tranche review should read it that way.",
      "code": "S16-I2",
      "created_at": "2026-11-29T20:57:14.415502+00:00",
      "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Carry the deferral into S17's acceptance and record it in the tranche-7 review's risk section rather than treating retention as delivered.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "Retention is declared at ninety days but its prune schedules are S17's",
      "updated_at": "2026-11-29T20:57:14.415502+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The cache status is derived from the response, never the request, and falls to `unknown` when the provider omits the class. That is the right call for honesty and the wrong one for a savings report: an under-reported cache benefit looks like a system that caches badly. The row is correct; the report needs to separate `unknown` from `miss` before anyone reads a trend from it.",
      "code": "S16-I3",
      "created_at": "2026-11-29T20:57:16.491397+00:00",
      "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": "Keep `unknown` as its own report bucket and refuse to fold it into `miss` in any downstream aggregate.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "A provider that omits the cache class records unknown rather than a guess",
      "updated_at": "2026-11-29T20:57:16.491397+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Inference ledger and prompt audit holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S16-A1** — The 2026-11-28 rework snapshot is the authoritative record for S16. status open. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changed after the snapshot is therefore out of scope for this pack by construction. The row identifier is 01a22919-1373-7d22-bdf3-fca75e184112, created at 2026-11-29T20:57:18.945717+00:00 and updated at 2026-11-29T20:57:18.945717+00:00.

- **S16-A2** — The router's usage object is the single source of token truth. status open. The ledger stores what the provider returned rather than what the conveyor thinks it sent, so a disagreement between the two is a bug in the estimate and not a reason to prefer the local number. The field-for-field test encodes that preference. The row identifier is 01a22919-1b64-78a0-8b76-513e75476cb6, created at 2026-11-29T20:57:20.978703+00:00 and updated at 2026-11-29T20:57:20.978703+00:00.

- **S16-A3** — Ninety days is the horizon the incident review needs. status open. The retention decision assumes a review that starts within a quarter. A longer investigation would need the rows the prune removes, so the decision is revisited before the schedule is enabled rather than after the first gap. The row identifier is 01a22919-2308-773f-b44b-c5820d600794, created at 2026-11-29T20:57:22.940802+00:00 and updated at 2026-11-29T20:57:22.940802+00:00.

- **S16-A4** — A high finding is the only severity that should block a publish. status open. The audit grades findings and blocks only the high ones, with an explicit, logged acknowledgement as the override. The assumption is that medium findings are advice; if a medium class proves to be a real defect, the level moves and the publish path changes with it. The row identifier is 01a22919-2aa4-7b1a-bcf6-1bbe50ce4029, created at 2026-11-29T20:57:24.884293+00:00 and updated at 2026-11-29T20:57:24.884293+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changed after the snapshot is therefore out of scope for this pack by construction.",
      "code": "S16-A1",
      "created_at": "2026-11-29T20:57:18.945717+00:00",
      "id": "01a22919-1373-7d22-bdf3-fca75e184112",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S16",
      "updated_at": "2026-11-29T20:57:18.945717+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The ledger stores what the provider returned rather than what the conveyor thinks it sent, so a disagreement between the two is a bug in the estimate and not a reason to prefer the local number. The field-for-field test encodes that preference.",
      "code": "S16-A2",
      "created_at": "2026-11-29T20:57:20.978703+00:00",
      "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The router's usage object is the single source of token truth",
      "updated_at": "2026-11-29T20:57:20.978703+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The retention decision assumes a review that starts within a quarter. A longer investigation would need the rows the prune removes, so the decision is revisited before the schedule is enabled rather than after the first gap.",
      "code": "S16-A3",
      "created_at": "2026-11-29T20:57:22.940802+00:00",
      "id": "01a22919-2308-773f-b44b-c5820d600794",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Ninety days is the horizon the incident review needs",
      "updated_at": "2026-11-29T20:57:22.940802+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The audit grades findings and blocks only the high ones, with an explicit, logged acknowledgement as the override. The assumption is that medium findings are advice; if a medium class proves to be a real defect, the level moves and the publish path changes with it.",
      "code": "S16-A4",
      "created_at": "2026-11-29T20:57:24.884293+00:00",
      "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A high finding is the only severity that should block a publish",
      "updated_at": "2026-11-29T20:57:24.884293+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Inference ledger and prompt audit holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S16-D1** — S16 depends on S02, S03, S04, S10 and S11. status open. The project row records the dependency edges. S02 and S03 supply the schema and the card model, S04 the action registry and the transport, S10 the conversation turn the audit joins to, and S11 the procedure and step tables the publish path reads. The row identifier is 01a22919-323d-7b00-a1f4-24c255ecfd16, created at 2026-11-29T20:57:26.835858+00:00 and updated at 2026-11-29T20:57:26.835858+00:00.

- **S16-D2** — S13 declares captures_usage when it lands. status open. The chat action is S13's; until it declares the capture flag the ledger records the calls that exist but not the surface that will make most of them. The dependency is a declaration, not a build, so it does not block this pack. The row identifier is 01a22919-3a2c-7fba-8584-59d876e26752, created at 2026-11-29T20:57:28.867168+00:00 and updated at 2026-11-29T20:57:28.867168+00:00.

- **S16-D3** — S12 builds both screens and S17 carries the prune schedules. status open. The two read surfaces and the two schedule rows are other projects' deliverables by the slice plan's own boundary. Recording them here stops a later session reading their absence as an S16 gap. The row identifier is 01a22919-4271-735e-84ef-3c4a62379d40, created at 2026-11-29T20:57:30.983055+00:00 and updated at 2026-11-29T20:57:30.983055+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records the dependency edges. S02 and S03 supply the schema and the card model, S04 the action registry and the transport, S10 the conversation turn the audit joins to, and S11 the procedure and step tables the publish path reads.",
      "code": "S16-D1",
      "created_at": "2026-11-29T20:57:26.835858+00:00",
      "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S16 depends on S02, S03, S04, S10 and S11",
      "updated_at": "2026-11-29T20:57:26.835858+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The chat action is S13's; until it declares the capture flag the ledger records the calls that exist but not the surface that will make most of them. The dependency is a declaration, not a build, so it does not block this pack.",
      "code": "S16-D2",
      "created_at": "2026-11-29T20:57:28.867168+00:00",
      "id": "01a22919-3a2c-7fba-8584-59d876e26752",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S13 declares captures_usage when it lands",
      "updated_at": "2026-11-29T20:57:28.867168+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The two read surfaces and the two schedule rows are other projects' deliverables by the slice plan's own boundary. Recording them here stops a later session reading their absence as an S16 gap.",
      "code": "S16-D3",
      "created_at": "2026-11-29T20:57:30.983055+00:00",
      "id": "01a22919-4271-735e-84ef-3c4a62379d40",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S12 builds both screens and S17 carries the prune schedules",
      "updated_at": "2026-11-29T20:57:30.983055+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Inference ledger and prompt audit holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S16-B1** — Cost becomes a query rather than a guess. status open. Before the ledger, a run's spend was inferred from a billing rollup; after it, each call carries its own token counts and the sum is a read. The benefit is declared at the capability level and is observable in the report, not in a saving that a retrospective pack could claim to have measured. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#1. The row identifier is 01a22919-4a33-7ed8-9e7f-fbc7c449148c, created at 2026-11-29T20:57:32.963069+00:00 and updated at 2026-11-29T20:57:32.963069+00:00.

- **S16-B2** — Cache behaviour is recorded in three states plus unknown. status open. A hit, a write and a miss spend differently, and the request does not say which happened. Recording the response's class turns cache efficiency from an assumption into a column, with `unknown` kept separate so a provider that omits the class cannot inflate the hit rate. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#9. The row identifier is 01a22919-51ec-7a72-8f40-e072e1845a57, created at 2026-11-29T20:57:34.947115+00:00 and updated at 2026-11-29T20:57:34.947115+00:00.

- **S16-B3** — A high prompt-audit finding blocks the publish. status open. The audit runs at publish rather than on a cadence, so a prompt that would fail the check never reaches a tenant without a logged acknowledgement. The benefit is preventive: it is measured by the refusals the publish path records, not by a finding count. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#9. The row identifier is 01a22919-59b5-72e9-8a6e-8fb40ee54655, created at 2026-11-29T20:57:36.938736+00:00 and updated at 2026-11-29T20:57:36.938736+00:00.

- **S16-B4** — One engine seam writes every call. status open. Every external call is recorded by the same code path, so the ledger cannot be half-adopted: a new action that calls a model is captured or it does not call. The benefit is structural and is proved by the registry check that no prompt action holds a process write. Links recorded on the row are requirements: docs/plans/slices/S16-inference-audit.md#7. The row identifier is 01a22919-60e1-77c8-b339-54752a84dc0d, created at 2026-11-29T20:57:38.769939+00:00 and updated at 2026-11-29T20:57:38.769939+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Before the ledger, a run's spend was inferred from a billing rollup; after it, each call carries its own token counts and the sum is a read. The benefit is declared at the capability level and is observable in the report, not in a saving that a retrospective pack could claim to have measured.",
      "code": "S16-B1",
      "created_at": "2026-11-29T20:57:32.963069+00:00",
      "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Cost becomes a query rather than a guess",
      "updated_at": "2026-11-29T20:57:32.963069+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A hit, a write and a miss spend differently, and the request does not say which happened. Recording the response's class turns cache efficiency from an assumption into a column, with `unknown` kept separate so a provider that omits the class cannot inflate the hit rate.",
      "code": "S16-B2",
      "created_at": "2026-11-29T20:57:34.947115+00:00",
      "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Cache behaviour is recorded in three states plus unknown",
      "updated_at": "2026-11-29T20:57:34.947115+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The audit runs at publish rather than on a cadence, so a prompt that would fail the check never reaches a tenant without a logged acknowledgement. The benefit is preventive: it is measured by the refusals the publish path records, not by a finding count.",
      "code": "S16-B3",
      "created_at": "2026-11-29T20:57:36.938736+00:00",
      "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A high prompt-audit finding blocks the publish",
      "updated_at": "2026-11-29T20:57:36.938736+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Every external call is recorded by the same code path, so the ledger cannot be half-adopted: a new action that calls a model is captured or it does not call. The benefit is structural and is proved by the registry check that no prompt action holds a process write.",
      "code": "S16-B4",
      "created_at": "2026-11-29T20:57:38.769939+00:00",
      "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S16-inference-audit.md#7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One engine seam writes every call",
      "updated_at": "2026-11-29T20:57:38.769939+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Inference ledger and prompt audit holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S16-8c145e** — The retrospective rework of S16. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22919-688c-7e2d-a6b5-fc15e8078db3. The row identifier is 01a2291a-74dc-753a-bea1-9855598c145e, created at 2026-11-29T20:58:49.418252+00:00 and updated at 2026-11-29T20:58:54.394901+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S16-8c145e",
      "created_at": "2026-11-29T20:58:49.418252+00:00",
      "id": "01a2291a-74dc-753a-bea1-9855598c145e",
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
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S16",
      "updated_at": "2026-11-29T20:58:54.394901+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Inference ledger and prompt audit registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S16-R1 (Risks): requirements: docs/plans/slices/S16-inference-audit.md#7.
- S16-R2 (Risks): requirements: docs/plans/slices/S16-inference-audit.md#8.
- S16-R3 (Risks): requirements: docs/plans/slices/S16-inference-audit.md#9.
- S16-B1 (Benefits): requirements: docs/plans/slices/S16-inference-audit.md#1.
- S16-B2 (Benefits): requirements: docs/plans/slices/S16-inference-audit.md#9.
- S16-B3 (Benefits): requirements: docs/plans/slices/S16-inference-audit.md#9.
- S16-B4 (Benefits): requirements: docs/plans/slices/S16-inference-audit.md#7.
