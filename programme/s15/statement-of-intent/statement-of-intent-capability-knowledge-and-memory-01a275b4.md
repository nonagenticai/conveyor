---
document_id: "01a275b4-272c-70aa-8f81-30c42e87f1b2"
version: 1
title: "Statement Of Intent — Capability, knowledge and memory"
project: "S15"
unit: "artefact:S15:statement-of-intent:d2e3aae559215498"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:16.834153+00:00"
---

# Statement Of Intent — Capability, knowledge and memory

## Intended use

S15 makes a capability an aggregate with a persisted executor spec, a versioned domain-knowledge binding and two memories: hot work-package rows and a cold digest in `strata_rag`. It builds the spec and its resolution, not a model loop: a card's run resolves its capability and agent, readiness is reported before the run starts, a cited passage is retrieved from a pinned pack, and memory is written, consolidated and recalled.

This statement is recorded on the live `statement_of_intent` contract `01a23f94-86ab-7db5-9744-417db7c75c0b` titled "Statement of Intent — S15" at phase `a`, version 2, for project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:43:52.345954+00:00; the record was created at 2026-12-04T05:43:48.007495+00:00 and last updated at 2026-12-04T05:43:52.345954+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-ddcb-7cae-ba7d-1cbc6e036bec`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-ddcb-7cae-ba7d-1cbc6e036bec`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:52.345954+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S15 makes a capability an aggregate with a persisted executor spec, a versioned domain-knowledge binding and two memories: hot work-package rows and a cold digest in `strata_rag`. It builds the spec and its resolution, not a model loop: a card's run resolves its capability and agent, readiness is reported before the run starts, a cited passage is retrieved from a pinned pack, and memory is written, consolidated and recalled.",
        "Measures of effectiveness": "`docs/plans/slices/S15-capability-knowledge-memory.md` \u00a77: a bound capability returns a hit carrying `pack` and `layer`; moving the pack version does not change a pinned capability's hits; a required unreachable pack fails the run `knowledge_degraded`; both memory writers are visible to `memory.recall` and a later failing step does not roll the action's write back; consolidation is idempotent and the digest carries the card header; identical note bodies produce two documents; a run resolves `capability_id` and its `allowed_actions` and refuses an action outside them; readiness returns `{ready,blocking[]}` and `procedure_runs.start` refuses `409 capability_not_ready` with zero `run_step` rows. Gate targets: `capability`, `memory`, `memory_consolidate`, `registry`, `parity_http_mcp`, `strata_live`, `capability_readiness`.",
        "Ownership": "S15 is the owning programme project (issues #19) and was built; `capability_agent` is configuration, S13's `agent.run` owns the loop, and `retrieval.query` (S09) is deliberately distinct from the capability-bound `knowledge.query`. The owner decisions of 2026-11-09 make `procedure.capability_id` nullable with `card_type` as the default path and consolidate memory on run completion only."
      },
      "created_at": "2026-12-04T05:43:48.007495+00:00",
      "enacting_actions": [],
      "id": "01a23f94-86ab-7db5-9744-417db7c75c0b",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S15",
      "updated_at": "2026-12-04T05:43:52.345954+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S15 is the owning programme project (issues #19) and was built; `capability_agent` is configuration, S13's `agent.run` owns the loop, and `retrieval.query` (S09) is deliberately distinct from the capability-bound `knowledge.query`. The owner decisions of 2026-11-09 make `procedure.capability_id` nullable with `card_type` as the default path and consolidate memory on run completion only.

Ownership of this intent is recorded against contract `01a23f94-86ab-7db5-9744-417db7c75c0b` ("Statement of Intent — S15", status `live`, phase `a`, version 2, project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:43:52.345954+00:00; the record was created at 2026-12-04T05:43:48.007495+00:00 and updated at 2026-12-04T05:43:52.345954+00:00. The live meta gate for this record is `01a26900-ddcb-7cae-ba7d-1cbc6e036bec`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:52.345954+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S15 makes a capability an aggregate with a persisted executor spec, a versioned domain-knowledge binding and two memories: hot work-package rows and a cold digest in `strata_rag`. It builds the spec and its resolution, not a model loop: a card's run resolves its capability and agent, readiness is reported before the run starts, a cited passage is retrieved from a pinned pack, and memory is written, consolidated and recalled.",
        "Measures of effectiveness": "`docs/plans/slices/S15-capability-knowledge-memory.md` \u00a77: a bound capability returns a hit carrying `pack` and `layer`; moving the pack version does not change a pinned capability's hits; a required unreachable pack fails the run `knowledge_degraded`; both memory writers are visible to `memory.recall` and a later failing step does not roll the action's write back; consolidation is idempotent and the digest carries the card header; identical note bodies produce two documents; a run resolves `capability_id` and its `allowed_actions` and refuses an action outside them; readiness returns `{ready,blocking[]}` and `procedure_runs.start` refuses `409 capability_not_ready` with zero `run_step` rows. Gate targets: `capability`, `memory`, `memory_consolidate`, `registry`, `parity_http_mcp`, `strata_live`, `capability_readiness`.",
        "Ownership": "S15 is the owning programme project (issues #19) and was built; `capability_agent` is configuration, S13's `agent.run` owns the loop, and `retrieval.query` (S09) is deliberately distinct from the capability-bound `knowledge.query`. The owner decisions of 2026-11-09 make `procedure.capability_id` nullable with `card_type` as the default path and consolidate memory on run completion only."
      },
      "created_at": "2026-12-04T05:43:48.007495+00:00",
      "enacting_actions": [],
      "id": "01a23f94-86ab-7db5-9744-417db7c75c0b",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S15",
      "updated_at": "2026-12-04T05:43:52.345954+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S15-capability-knowledge-memory.md` §7: a bound capability returns a hit carrying `pack` and `layer`; moving the pack version does not change a pinned capability's hits; a required unreachable pack fails the run `knowledge_degraded`; both memory writers are visible to `memory.recall` and a later failing step does not roll the action's write back; consolidation is idempotent and the digest carries the card header; identical note bodies produce two documents; a run resolves `capability_id` and its `allowed_actions` and refuses an action outside them; readiness returns `{ready,blocking[]}` and `procedure_runs.start` refuses `409 capability_not_ready` with zero `run_step` rows. Gate targets: `capability`, `memory`, `memory_consolidate`, `registry`, `parity_http_mcp`, `strata_live`, `capability_readiness`.

These measures are attached to the same contract `01a23f94-86ab-7db5-9744-417db7c75c0b` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-ddcb-7cae-ba7d-1cbc6e036bec`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:52.345954+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S15 makes a capability an aggregate with a persisted executor spec, a versioned domain-knowledge binding and two memories: hot work-package rows and a cold digest in `strata_rag`. It builds the spec and its resolution, not a model loop: a card's run resolves its capability and agent, readiness is reported before the run starts, a cited passage is retrieved from a pinned pack, and memory is written, consolidated and recalled.",
        "Measures of effectiveness": "`docs/plans/slices/S15-capability-knowledge-memory.md` \u00a77: a bound capability returns a hit carrying `pack` and `layer`; moving the pack version does not change a pinned capability's hits; a required unreachable pack fails the run `knowledge_degraded`; both memory writers are visible to `memory.recall` and a later failing step does not roll the action's write back; consolidation is idempotent and the digest carries the card header; identical note bodies produce two documents; a run resolves `capability_id` and its `allowed_actions` and refuses an action outside them; readiness returns `{ready,blocking[]}` and `procedure_runs.start` refuses `409 capability_not_ready` with zero `run_step` rows. Gate targets: `capability`, `memory`, `memory_consolidate`, `registry`, `parity_http_mcp`, `strata_live`, `capability_readiness`.",
        "Ownership": "S15 is the owning programme project (issues #19) and was built; `capability_agent` is configuration, S13's `agent.run` owns the loop, and `retrieval.query` (S09) is deliberately distinct from the capability-bound `knowledge.query`. The owner decisions of 2026-11-09 make `procedure.capability_id` nullable with `card_type` as the default path and consolidate memory on run completion only."
      },
      "created_at": "2026-12-04T05:43:48.007495+00:00",
      "enacting_actions": [],
      "id": "01a23f94-86ab-7db5-9744-417db7c75c0b",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S15",
      "updated_at": "2026-12-04T05:43:52.345954+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
