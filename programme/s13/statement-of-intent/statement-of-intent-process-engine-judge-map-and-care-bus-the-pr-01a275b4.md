---
document_id: "01a275b4-259b-779a-97f4-aa667000cc53"
version: 1
title: "Statement Of Intent — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "artefact:S13:statement-of-intent:3329af351385b4e7"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:17.931435+00:00"
---

# Statement Of Intent — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Intended use

S13 makes the conveyor execute processes, not n8n graphs: an ordered list of steps (agent, computed, gate, call), each with a SOP whose judge accepts, rejects with a reason, or waits on a laya outage, plus a run tree and the care-bus. The DAG is retained only as the tool-sequence engine, and the 348 old flows are re-authored or absorbed with no `delta:` row.

This statement is recorded on the live `statement_of_intent` contract `01a23f94-64f6-7a30-b941-ce3b56db47ac` titled "Statement of Intent — S13" at phase `a`, version 2, for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:43:43.524704+00:00; the record was created at 2026-12-04T05:43:39.37938+00:00 and last updated at 2026-12-04T05:43:43.524704+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-dbcb-7699-87ee-5be969dbfa2a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-dbcb-7699-87ee-5be969dbfa2a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:43.524704+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S13 makes the conveyor execute processes, not n8n graphs: an ordered list of steps (agent, computed, gate, call), each with a SOP whose judge accepts, rejects with a reason, or waits on a laya outage, plus a run tree and the care-bus. The DAG is retained only as the tool-sequence engine, and the 348 old flows are re-authored or absorbed with no `delta:` row.",
        "Measures of effectiveness": "`docs/plans/slices/S13-n8n-engine.md` \u00a77: the process limb passes with a gate parked and resumed and the coach child on the parent's card; the judge proves accept, reject\u2192rerun with the reason, two rejects \u2192 BLOCKED, and an outage wait; the run tree refuses a second root, allows a child, refuses depth 4 and cascades cancel; the bus proves duplicate delivery one outcome, re-delivery after `FLUSHALL`, and a dead-letter; `seed/processes/manifest.yaml` has exactly 280 processes; `parity/n8n-dispositions.tsv` has 348 rows and no `delta:`. Targets include `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness`, `upstream_tokens`.",
        "Ownership": "S13 is the owning programme project (issues #17) and was built; the owner ruling of 2026-11-09 retains `crates/workflow` as the tool-sequence executor and deletes only the hook seam. The system capabilities PM, coach and kata are fixed; the 280 processes are the default catalogue, tenant-overridable."
      },
      "created_at": "2026-12-04T05:43:39.37938+00:00",
      "enacting_actions": [],
      "id": "01a23f94-64f6-7a30-b941-ce3b56db47ac",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S13",
      "updated_at": "2026-12-04T05:43:43.524704+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S13 is the owning programme project (issues #17) and was built; the owner ruling of 2026-11-09 retains `crates/workflow` as the tool-sequence executor and deletes only the hook seam. The system capabilities PM, coach and kata are fixed; the 280 processes are the default catalogue, tenant-overridable.

Ownership of this intent is recorded against contract `01a23f94-64f6-7a30-b941-ce3b56db47ac` ("Statement of Intent — S13", status `live`, phase `a`, version 2, project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:43:43.524704+00:00; the record was created at 2026-12-04T05:43:39.37938+00:00 and updated at 2026-12-04T05:43:43.524704+00:00. The live meta gate for this record is `01a26900-dbcb-7699-87ee-5be969dbfa2a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:43.524704+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S13 makes the conveyor execute processes, not n8n graphs: an ordered list of steps (agent, computed, gate, call), each with a SOP whose judge accepts, rejects with a reason, or waits on a laya outage, plus a run tree and the care-bus. The DAG is retained only as the tool-sequence engine, and the 348 old flows are re-authored or absorbed with no `delta:` row.",
        "Measures of effectiveness": "`docs/plans/slices/S13-n8n-engine.md` \u00a77: the process limb passes with a gate parked and resumed and the coach child on the parent's card; the judge proves accept, reject\u2192rerun with the reason, two rejects \u2192 BLOCKED, and an outage wait; the run tree refuses a second root, allows a child, refuses depth 4 and cascades cancel; the bus proves duplicate delivery one outcome, re-delivery after `FLUSHALL`, and a dead-letter; `seed/processes/manifest.yaml` has exactly 280 processes; `parity/n8n-dispositions.tsv` has 348 rows and no `delta:`. Targets include `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness`, `upstream_tokens`.",
        "Ownership": "S13 is the owning programme project (issues #17) and was built; the owner ruling of 2026-11-09 retains `crates/workflow` as the tool-sequence executor and deletes only the hook seam. The system capabilities PM, coach and kata are fixed; the 280 processes are the default catalogue, tenant-overridable."
      },
      "created_at": "2026-12-04T05:43:39.37938+00:00",
      "enacting_actions": [],
      "id": "01a23f94-64f6-7a30-b941-ce3b56db47ac",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S13",
      "updated_at": "2026-12-04T05:43:43.524704+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S13-n8n-engine.md` §7: the process limb passes with a gate parked and resumed and the coach child on the parent's card; the judge proves accept, reject→rerun with the reason, two rejects → BLOCKED, and an outage wait; the run tree refuses a second root, allows a child, refuses depth 4 and cascades cancel; the bus proves duplicate delivery one outcome, re-delivery after `FLUSHALL`, and a dead-letter; `seed/processes/manifest.yaml` has exactly 280 processes; `parity/n8n-dispositions.tsv` has 348 rows and no `delta:`. Targets include `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness`, `upstream_tokens`.

These measures are attached to the same contract `01a23f94-64f6-7a30-b941-ce3b56db47ac` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-dbcb-7699-87ee-5be969dbfa2a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:43.524704+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S13 makes the conveyor execute processes, not n8n graphs: an ordered list of steps (agent, computed, gate, call), each with a SOP whose judge accepts, rejects with a reason, or waits on a laya outage, plus a run tree and the care-bus. The DAG is retained only as the tool-sequence engine, and the 348 old flows are re-authored or absorbed with no `delta:` row.",
        "Measures of effectiveness": "`docs/plans/slices/S13-n8n-engine.md` \u00a77: the process limb passes with a gate parked and resumed and the coach child on the parent's card; the judge proves accept, reject\u2192rerun with the reason, two rejects \u2192 BLOCKED, and an outage wait; the run tree refuses a second root, allows a child, refuses depth 4 and cascades cancel; the bus proves duplicate delivery one outcome, re-delivery after `FLUSHALL`, and a dead-letter; `seed/processes/manifest.yaml` has exactly 280 processes; `parity/n8n-dispositions.tsv` has 348 rows and no `delta:`. Targets include `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness`, `upstream_tokens`.",
        "Ownership": "S13 is the owning programme project (issues #17) and was built; the owner ruling of 2026-11-09 retains `crates/workflow` as the tool-sequence executor and deletes only the hook seam. The system capabilities PM, coach and kata are fixed; the 280 processes are the default catalogue, tenant-overridable."
      },
      "created_at": "2026-12-04T05:43:39.37938+00:00",
      "enacting_actions": [],
      "id": "01a23f94-64f6-7a30-b941-ce3b56db47ac",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S13",
      "updated_at": "2026-12-04T05:43:43.524704+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
