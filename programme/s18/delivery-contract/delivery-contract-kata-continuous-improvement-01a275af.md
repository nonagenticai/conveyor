---
document_id: "01a275af-5d44-7450-9362-f5c7ab3b3704"
version: 1
title: "Delivery Contract — Kata continuous improvement"
project: "S18"
unit: "artefact:S18:delivery-contract:0ec4e2198a8d64e2"
category: "delivery-contract"
published_at: "2026-12-14T17:58:42.879770+00:00"
---

# Delivery Contract — Kata continuous improvement

## Commitments

This document is the governed delivery contract `artefact:S18:delivery-contract:0ec4e2198a8d64e2` in category `delivery-contract`, recorded under unit `artefact:S18:delivery-contract:0ec4e2198a8d64e2`. Its contract of record is `01a22b24-5c2c-7948-bfe0-3e96c100f704`, titled “Delivery Contract — S18 Kata Continuous Improvement (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d30-7f95-9d93-30eaabfec6da`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T06:29:00.414058+00:00`, with creation at `2026-11-30T06:28:52.75598+00:00` and last update at `2026-11-30T06:29:00.414058+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S18:delivery-contract:0ec4e2198a8d64e2` |
| Unit | `artefact:S18:delivery-contract:0ec4e2198a8d64e2` |
| Contract id | `01a22b24-5c2c-7948-bfe0-3e96c100f704` |
| Contract title | Delivery Contract — S18 Kata Continuous Improvement (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d30-7f95-9d93-30eaabfec6da` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-30T06:29:00.414058+00:00` |
| Created at | `2026-11-30T06:28:52.75598+00:00` |
| Updated at | `2026-11-30T06:29:00.414058+00:00` |

**Commitments.** S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts.

**Retrospective basis.** This contract is authored retrospectively for the tranche-9 viability rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b24-5c2c-7948-bfe0-3e96c100f704",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts.",
      "value": "S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b24-6b5d-79c7-8bfb-a2eda205d3d1",
      "approved_at": "2026-11-30T06:29:00.414058+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's \u00a77 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S18.toml` is the manifest of record for the project's acceptance. This pack records it as the acceptance reference and does not claim it has been re-run for the record set the pack supplies; because the project stays active, no closure is claimed and no closure check is implied.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 viability rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:28:52.75598+00:00",
      "id": "01a22b24-5c2c-7948-bfe0-3e96c100f704",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S18 Kata Continuous Improvement (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:29:00.414058+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22b24-5c2c-7948-bfe0-3e96c100f704` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d30-7f95-9d93-30eaabfec6da`.

**Compliance.** Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's §7 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.

**Acceptance snapshot.** 2026-11-28

**Manifest.** `acceptance/programme/S18.toml` is the manifest of record for the project's acceptance. This pack records it as the acceptance reference and does not claim it has been re-run for the record set the pack supplies; because the project stays active, no closure is claimed and no closure check is implied.

The contract carries the category `delivery-contract` with natural key `artefact:S18:delivery-contract:0ec4e2198a8d64e2`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b24-5c2c-7948-bfe0-3e96c100f704",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's \u00a77 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
      "value": "Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's \u00a77 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b24-6b5d-79c7-8bfb-a2eda205d3d1",
      "approved_at": "2026-11-30T06:29:00.414058+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's \u00a77 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S18.toml` is the manifest of record for the project's acceptance. This pack records it as the acceptance reference and does not claim it has been re-run for the record set the pack supplies; because the project stays active, no closure is claimed and no closure check is implied.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 viability rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:28:52.75598+00:00",
      "id": "01a22b24-5c2c-7948-bfe0-3e96c100f704",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S18 Kata Continuous Improvement (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:29:00.414058+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22b24-5c2c-7948-bfe0-3e96c100f704` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-30T06:29:00.414058+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22b24-6b5d-79c7-8bfb-a2eda205d3d1` — “approval 01a22b24-6b5d-79c7-8bfb-a2eda205d3d1 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T06:29:00.414058+00:00`.

The live contract row `01a22b24-5c2c-7948-bfe0-3e96c100f704` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d30-7f95-9d93-30eaabfec6da`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T06:29:00.414058+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b24-6b5d-79c7-8bfb-a2eda205d3d1",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22b24-6b5d-79c7-8bfb-a2eda205d3d1 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b24-6b5d-79c7-8bfb-a2eda205d3d1",
      "approved_at": "2026-11-30T06:29:00.414058+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S18 delivers the kata loop's measuring instrument on the conveyor's public surface: the `conveyor` arm producer that starts one conveyor run per benchmark instance through the action a person uses, waits for the terminal state and takes the patch from the run's output; version pinning on the run through `subject_kind` and the `capability_agent` or `procedure` id; `benchmark_runs.trend` behind `benchmarks:read`; the improvement job `benchmark.improvement.run`; the baseline and regression semantics; and screen 14's data contract declared for S12. It commits to one measurement path through S17's actions, no new table or event, an explicit promote per suite, and a regression flag that records rather than reverts.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S18.toml` and the plan's \u00a77 gate: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The plan records these commands in their historical rbuild form; the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S18.toml` is the manifest of record for the project's acceptance. This pack records it as the acceptance reference and does not claim it has been re-run for the record set the pack supplies; because the project stays active, no closure is claimed and no closure check is implied.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 viability rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:28:52.75598+00:00",
      "id": "01a22b24-5c2c-7948-bfe0-3e96c100f704",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S18 Kata Continuous Improvement (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:29:00.414058+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
