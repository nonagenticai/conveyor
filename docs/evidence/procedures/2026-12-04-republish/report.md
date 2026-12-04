# conveyor#1543 — the six corrected mandated processes republished live

- Deployed image verified: `CONVEYOR_GIT_SHA=0d47122d66446b649d119a1a83c6a29e2584f4d9` (descends from the merge of #1487,
  `0d47122d66446b649d119a1a83c6a29e2584f4d9`) — every act below ran against that pod.
- Population: 15 mandated processes; 15 re-ingested, reviewed by the designated
  human approver and published at v2 with a bound approval id.
- The six corrected sources are #1487's; the other nine were re-ingested mechanically so the
  population instrument (`bpmn-census.py --refuse-drops`) can pass — their v1 drafts predate
  the converter's note recording (#1462) and carried no converter notes.

## Per-process evidence

| Process | Source key | Procedure id | Version | Status | Approval id |
|---|---|---|---|---|---|
| `eval_authoring_lifecycle` | `s19-eval-authoring-lifecycle-bpmnv2` | `01a2429b-865c-7373-940c-69bdcf14f17d` | 2 | published | `01a2429c-b35a-77a4-8cb5-82c077b48de4` |
| `hillclimb_round` | `s20-hillclimb-round-bpmnv2` | `01a2429b-9d27-7528-b5fe-08ea05eaf369` | 2 | published | `01a2429c-e25b-7f68-8bcf-97fe9310b934` |
| `delivery_unit_lifecycle` | `spec-v2-delivery-unit-lifecycle-bpmnv2` | `01a2429b-b2f2-7a52-9746-44275de43c8b` | 2 | published | `01a2429d-0d97-7d92-a391-66b9fba9a08f` |
| `tranche_review` | `spec-v2-tranche-review-bpmnv2` | `01a2429b-c8b3-73fb-a6d5-bd66d0abc4d0` | 2 | published | `01a2429d-39bd-74bb-81c1-a38e5bd397c2` |
| `t19f_decision_forum` | `t19f-decision-forum-bpmn-v2` | `01a2429b-e3d7-77ca-a77a-31d47ddf408d` | 2 | published | `01a2429d-673e-7ae3-aa48-63106d36d3bc` |
| `pm_job_lifecycle` | `t3-pm-job-lifecycle-bpmnv2` | `01a2429c-0d6e-778d-a54c-ebb708a522d2` | 2 | published | `01a2429d-91f6-79ce-95f2-1f774c5820bd` |
| `asset_authoring_lifecycle` | `t17-asset-authoring-lifecycle-bpmn-v2` | `01a242a0-5bf6-7628-933c-c8764bd31009` | 2 | published | `01a242a0-7886-75c5-9605-8fdf006cfa31` |
| `close_gate` | `spec-v2-close-gate-bpmn-v2` | `01a2429f-16a9-787e-b3f8-a2165abd3bc3` | 2 | published | `01a2429f-33bf-7c36-b438-ea3c1df3fce0` |
| `development_project_lifecycle` | `t6-development-project-lifecycle-bpmn-v2` | `01a242a0-dd31-72aa-9a4c-b112b881fa26` | 2 | published | `01a242a0-f861-7d66-ba79-b62036ac9d89` |
| `kata_improvement_loop` | `t5-kata-improvement-loop-bpmn-v2` | `01a242a0-9e12-7bd1-88f6-1f7d00c7284d` | 2 | published | `01a242a0-ba23-71cb-8c27-1c28f9a092b7` |
| `organisation_loop` | `t12-organisation-loop-bpmn-v2` | `01a2429f-9dcc-7329-acbc-131a7762aac8` | 2 | published | `01a2429f-b7c5-78a8-aa19-3318a99e1c30` |
| `procedure_ingestion_lifecycle` | `t16-procedure-ingestion-lifecycle-bpmn-v2` | `01a242a0-1be0-70a8-8161-c15292258bcc` | 2 | published | `01a242a0-3702-7896-804b-91502631b116` |
| `process_execution_lifecycle` | `s13-process-execution-lifecycle-bpmn-v2` | `01a2429e-d359-7bd6-b41f-227d7aefb4a9` | 2 | published | `01a2429e-ef0f-72be-a461-1a6dc2e75abe` |
| `programme_cadence_lifecycle` | `t10-programme-cadence-lifecycle-bpmn-v2` | `01a2429f-5b61-7071-80d5-1846c758b819` | 2 | published | `01a2429f-773f-7a28-b0c3-607b755689ab` |
| `tool_authoring_lifecycle` | `t15-tool-authoring-lifecycle-bpmn-v2` | `01a2429f-dc74-7739-8d75-94cc1792fc6a` | 2 | published | `01a2429f-f8e3-79a3-b77a-196f03005e3e` |

Each key's directory carries the acts in order: `1-ingest`, `2-validate`, `3-review`,
`4-approvals-request`, `5-approvals-decide`, `6-publish`, `7-readback`.

## The four verify commands

| Scenario | Command | Result |
|---|---|---|
| `@verify=PUB.BPMN.1` | `python3 scripts/programme-record.py --action procedures.ingest_process …` then `procedures.validate` per key, plus `python3 -I scripts/ci/bpmn-census.py --refuse-drops` | 15 ingests, `valid: true` for every draft; `--refuse-drops` exit 0 |
| `@verify=PUB.BPMN.2` | `POST /api/actions/procedures.review_source/invocations` as the designated approver (`conveyor-approver`) | every source `status: approved`; the reviewer is the human account, the source owner the service ingest |
| `@verify=PUB.BPMN.3` | `approvals.request` (gate `procedures.publish`, target = procedure id) → `approvals.decide` (human) → `procedures.publish --approval-id` | 15 publications at v2; the live `procedure` row carries its `approval_id` (read on the primary) |
| `@verify=PUB.BPMN.4` | `python3 -I scripts/ci/bpmn-census.py --published-only` | exit 0 |

### `--refuse-drops` (P1 gate)

```text
drops: every unmodelled element is recorded on its live draft
```

### `--published-only` (P4 gate)

```text
published: every one of the 15 mandated process(es) reads published
```

## Interface notes (the issue text against the delivered tool)

- `bpmn-census.py` has **no `--live` flag**: live is the default when neither `--fixture` nor
  `--register` is given, so the issue's `--live --published-only` line would exit 2. The gate
  was run without `--live`.
- `--report` returns 0 unconditionally, so it is evidence only; the gates above are the runs
  **without** `--report`.
- `procedures.publish` declares no `approval_target`, so the approval was opened with the
  literal `target` = procedure id (the string `require_human_gate_tx` compares), not with
  `action` + `input`.
- The deploy gate matters: the CLI runs in the pod, so the writes executed on the binary that
  carries #1487's draft-supersede fix; the deployed SHA is recorded above.
