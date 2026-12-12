# Statement Of Intent — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
