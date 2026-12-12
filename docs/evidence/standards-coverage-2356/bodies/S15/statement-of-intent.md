# Statement Of Intent — Capability, knowledge and memory

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
