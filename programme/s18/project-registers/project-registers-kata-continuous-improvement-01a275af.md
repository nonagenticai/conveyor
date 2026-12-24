---
document_id: "01a275af-61c0-7691-8ef9-72c860fd9d95"
version: 1
title: "Project Registers — Kata continuous improvement"
project: "S18"
unit: "artefact:S18:project-registers:3f7030760369f724"
category: "project-registers"
published_at: "2026-12-14T17:58:55.467595+00:00"
---

# Project Registers — Kata continuous improvement

## Risks

The Risks register for Project Registers — Kata continuous improvement holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S18-R1** — A run that is not comparable is averaged into the trend and reads as signal. severity high, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan's trap 3 records that S17's compare refuses a comparison across a different oracle or prompt, and the trend must surface that refusal rather than average over it. If the trend joined points across a changed grader, prompt or oracle, a rate difference would look like a candidate win while in fact measuring a different instrument. The response is to display the run with its refusal and control state and never plot it against the capability baseline. Response: Surface the compare refusal on the point, key the baseline line to suite and arm only, and treat any comparability mismatch as an inconclusive verdict rather than a delta. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#8. The row identifier is 01a22b24-91f6-7647-8b27-06d26d4c869d, created at 2026-11-30T06:29:06.458568+00:00 and updated at 2026-11-30T06:29:06.458568+00:00.

- **S18-R2** — The improvement job becomes a second state machine and holds a run. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan's trap 5 records that a dead improvement job must not hold a run: the run keeps its own lifecycle, the job is replaceable, and S17's benchmark.reap owns the stale case. A job that tracked its own progress outside the run would duplicate the state machine, and a wedged job row would make a healthy run look stuck. The response is to keep the job a queue row whose only outputs are the recorded verdict and the calls it made. Response: Reap through benchmark.reap, keep the verdict on the job row, and prove in benchmark_improvement that a dead job leaves the run's lifecycle untouched. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#8. The row identifier is 01a22b24-a428-7851-a82a-6f8524d70504, created at 2026-11-30T06:29:11.126591+00:00 and updated at 2026-11-30T06:29:11.126591+00:00.

- **S18-R3** — A small win is noise: two byte-identical baseline runs differ by four instances. severity high, probability high, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan's §1 records the old harness's measurement that two byte-identical baseline runs can differ by four instances, so a candidate that wins by one or two has not won anything. The exact test must decide whether the discordant pairs exceed noise, and the regression rule requires both runs control_ok=true. Without that discipline a rate delta would be read as an improvement, which is exactly the failure the benchmark is being pulled into the conveyor to prevent. Response: Record the keep, revert or inconclusive verdict with the McNemar delta, demand p < 0.05 with a negative delta for a regression, and refuse to plot a point whose controls failed. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#1. The row identifier is 01a22b24-b368-7394-95bf-1be1f469f887, created at 2026-11-30T06:29:15.031104+00:00 and updated at 2026-11-30T06:29:15.031104+00:00.

- **S18-R4** — A run without a pinned subject version measures nothing comparable. severity high, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan's trap 2 records that version pinning is the measurement: a run without capability_agent_id or procedure_id cannot say which version produced it, and a suite subject with arm conveyor is refused by S17's CHECK. A trend that plotted a run with no pinned subject would mix versions under one line. The response is to treat the pin as a precondition of comparability and let the run row carry the id the verdict is read against. Response: Refuse to start a measurement without a pinned subject, keep the suite and arm restriction on the trend, and assert the pin in benchmark_arm. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#8. The row identifier is 01a22b24-c271-7210-b1ca-d793613807b0, created at 2026-11-30T06:29:18.883245+00:00 and updated at 2026-11-30T06:29:18.883245+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The plan's trap 3 records that S17's compare refuses a comparison across a different oracle or prompt, and the trend must surface that refusal rather than average over it. If the trend joined points across a changed grader, prompt or oracle, a rate difference would look like a candidate win while in fact measuring a different instrument. The response is to display the run with its refusal and control state and never plot it against the capability baseline.",
      "code": "S18-R1",
      "created_at": "2026-11-30T06:29:06.458568+00:00",
      "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Surface the compare refusal on the point, key the baseline line to suite and arm only, and treat any comparability mismatch as an inconclusive verdict rather than a delta.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "A run that is not comparable is averaged into the trend and reads as signal",
      "updated_at": "2026-11-30T06:29:06.458568+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's trap 5 records that a dead improvement job must not hold a run: the run keeps its own lifecycle, the job is replaceable, and S17's benchmark.reap owns the stale case. A job that tracked its own progress outside the run would duplicate the state machine, and a wedged job row would make a healthy run look stuck. The response is to keep the job a queue row whose only outputs are the recorded verdict and the calls it made.",
      "code": "S18-R2",
      "created_at": "2026-11-30T06:29:11.126591+00:00",
      "id": "01a22b24-a428-7851-a82a-6f8524d70504",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Reap through benchmark.reap, keep the verdict on the job row, and prove in benchmark_improvement that a dead job leaves the run's lifecycle untouched.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The improvement job becomes a second state machine and holds a run",
      "updated_at": "2026-11-30T06:29:11.126591+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's \u00a71 records the old harness's measurement that two byte-identical baseline runs can differ by four instances, so a candidate that wins by one or two has not won anything. The exact test must decide whether the discordant pairs exceed noise, and the regression rule requires both runs control_ok=true. Without that discipline a rate delta would be read as an improvement, which is exactly the failure the benchmark is being pulled into the conveyor to prevent.",
      "code": "S18-R3",
      "created_at": "2026-11-30T06:29:15.031104+00:00",
      "id": "01a22b24-b368-7394-95bf-1be1f469f887",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#1"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Record the keep, revert or inconclusive verdict with the McNemar delta, demand p < 0.05 with a negative delta for a regression, and refuse to plot a point whose controls failed.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "A small win is noise: two byte-identical baseline runs differ by four instances",
      "updated_at": "2026-11-30T06:29:15.031104+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's trap 2 records that version pinning is the measurement: a run without capability_agent_id or procedure_id cannot say which version produced it, and a suite subject with arm conveyor is refused by S17's CHECK. A trend that plotted a run with no pinned subject would mix versions under one line. The response is to treat the pin as a precondition of comparability and let the run row carry the id the verdict is read against.",
      "code": "S18-R4",
      "created_at": "2026-11-30T06:29:18.883245+00:00",
      "id": "01a22b24-c271-7210-b1ca-d793613807b0",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Refuse to start a measurement without a pinned subject, keep the suite and arm restriction on the trend, and assert the pin in benchmark_arm.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "A run without a pinned subject version measures nothing comparable",
      "updated_at": "2026-11-30T06:29:18.883245+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Kata continuous improvement holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S18-I1** — The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot. severity P1, status open. At the 2026-11-28 snapshot the project row is active with measured_status built against a plan status of planned, and the audit carries the three P1 packages `project_in_unauthorised_tranche:S18`, `unpublished_declared_output:S18` and `mandatory_artefacts:S18`, and the P2 `wbs_absent:S18`. This pack supplies that lifecycle set retrospectively and records the product's gate as the manifest's, not as this pack's claim. Response: Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's. The row identifier is 01a22b24-d13a-7617-a66d-801aac53c727, created at 2026-11-30T06:29:22.667051+00:00 and updated at 2026-11-30T06:29:22.667051+00:00.

- **S18-I2** — The two declared outputs were unpublished and the project had no WBS node. severity P1, status open. The project-scoped register carries unpublished_declared_output:S18 and wbs_absent:S18: the record declares the project-brief and evidence outputs and has no WBS node with its typed WSJF inputs. This pack authors project_brief_output and evidence_output against the plan's §1, §5 and §7, and adds the wbs_deliverable row with business value 9, time criticality 6, risk reduction 9 and job size 13. Response: The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit. The row identifier is 01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2, created at 2026-11-30T06:29:27.208523+00:00 and updated at 2026-11-30T06:29:27.208523+00:00.

- **S18-I3** — The project sits in tranche 9, whose authorisation is not a content pack's to give. severity P1, status open. project_in_unauthorised_tranche:S18 records that the project is active in tranche 9, whose gate decision has not authorised it. That is a programme-level question: only the sponsoring group's or the programme owner's decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be the failure the audit exists to catch. The issue is recorded here so the tranche review sees it rather than reading this pack as authority. Response: Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file. The row identifier is 01a22b24-f240-793a-b891-8489fb2b062c, created at 2026-11-30T06:29:31.118831+00:00 and updated at 2026-11-30T06:29:31.118831+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is active with measured_status built against a plan status of planned, and the audit carries the three P1 packages `project_in_unauthorised_tranche:S18`, `unpublished_declared_output:S18` and `mandatory_artefacts:S18`, and the P2 `wbs_absent:S18`. This pack supplies that lifecycle set retrospectively and records the product's gate as the manifest's, not as this pack's claim.",
      "code": "S18-I1",
      "created_at": "2026-11-30T06:29:22.667051+00:00",
      "id": "01a22b24-d13a-7617-a66d-801aac53c727",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot",
      "updated_at": "2026-11-30T06:29:22.667051+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project-scoped register carries unpublished_declared_output:S18 and wbs_absent:S18: the record declares the project-brief and evidence outputs and has no WBS node with its typed WSJF inputs. This pack authors project_brief_output and evidence_output against the plan's \u00a71, \u00a75 and \u00a77, and adds the wbs_deliverable row with business value 9, time criticality 6, risk reduction 9 and job size 13.",
      "code": "S18-I2",
      "created_at": "2026-11-30T06:29:27.208523+00:00",
      "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The two declared outputs were unpublished and the project had no WBS node",
      "updated_at": "2026-11-30T06:29:27.208523+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "project_in_unauthorised_tranche:S18 records that the project is active in tranche 9, whose gate decision has not authorised it. That is a programme-level question: only the sponsoring group's or the programme owner's decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be the failure the audit exists to catch. The issue is recorded here so the tranche review sees it rather than reading this pack as authority.",
      "code": "S18-I3",
      "created_at": "2026-11-30T06:29:31.118831+00:00",
      "id": "01a22b24-f240-793a-b891-8489fb2b062c",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": "Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give",
      "updated_at": "2026-11-30T06:29:31.118831+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Kata continuous improvement holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S18-A1** — The 2026-11-28 tranche-9 snapshot is the authoritative record for S18. status held. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges and its measured status are read there; a row that changes when the build lane merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service. The row identifier is 01a22b25-0173-735b-a851-5738c1017320, created at 2026-11-30T06:29:35.009954+00:00 and updated at 2026-11-30T06:29:35.009954+00:00.

- **S18-A2** — S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states. status held. The plan's §2 treats benchmark_run, benchmark_case, the driver, compare, promote, the gold, empty and baseline arms, and the subject columns as present, and S18 adds only the producer, the trend and the job. The assumption is that S17's behaviour at the same snapshot still matches what the plan read, and that benchmark.reap owns the stale case as the plan's trap 5 says; if it did not, the improvement job would need a lifecycle of its own, which the plan explicitly forbids. The row identifier is 01a22b25-1234-77ef-84db-2880f4ba69ed, created at 2026-11-30T06:29:39.30053+00:00 and updated at 2026-11-30T06:29:39.30053+00:00.

- **S18-A3** — S13 and S15 exist, and a missing or unready binding is refused before the first case. status held. The producer calls S13's agent.run exactly as a card run does, with the resolved capability_agent in the step input, and S15's readiness check refuses an unusable binding. The assumption is that a missing or unready binding is 409 arm_not_ready before the first case, and that scope, prompt or capability failures are recorded as no_attempt rather than as a model failure; a refusal that arrived mid-suite would classify cases the arm never attempted as failures. The row identifier is 01a22b25-2086-79f2-8908-df1a71dcd8b5, created at 2026-11-30T06:29:42.971363+00:00 and updated at 2026-11-30T06:29:42.971363+00:00.

- **S18-A4** — A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair. status held. The plan's §1 states that every candidate is measured on the same 50 instances, with the same suite hashes, the same grader and the same prompt/oracle pair, and that a run that is not comparable is refused rather than averaged into a trend. The assumption is that S17's compare enforces those equalities and that the trend can surface the refusal; the benefit of the exact test depends on the pair actually being paired. The row identifier is 01a22b25-2f97-7434-8cbb-491bc8c29fe6, created at 2026-11-30T06:29:46.820526+00:00 and updated at 2026-11-30T06:29:46.820526+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges and its measured status are read there; a row that changes when the build lane merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service.",
      "code": "S18-A1",
      "created_at": "2026-11-30T06:29:35.009954+00:00",
      "id": "01a22b25-0173-735b-a851-5738c1017320",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18",
      "updated_at": "2026-11-30T06:29:35.009954+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's \u00a72 treats benchmark_run, benchmark_case, the driver, compare, promote, the gold, empty and baseline arms, and the subject columns as present, and S18 adds only the producer, the trend and the job. The assumption is that S17's behaviour at the same snapshot still matches what the plan read, and that benchmark.reap owns the stale case as the plan's trap 5 says; if it did not, the improvement job would need a lifecycle of its own, which the plan explicitly forbids.",
      "code": "S18-A2",
      "created_at": "2026-11-30T06:29:39.30053+00:00",
      "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states",
      "updated_at": "2026-11-30T06:29:39.30053+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The producer calls S13's agent.run exactly as a card run does, with the resolved capability_agent in the step input, and S15's readiness check refuses an unusable binding. The assumption is that a missing or unready binding is 409 arm_not_ready before the first case, and that scope, prompt or capability failures are recorded as no_attempt rather than as a model failure; a refusal that arrived mid-suite would classify cases the arm never attempted as failures.",
      "code": "S18-A3",
      "created_at": "2026-11-30T06:29:42.971363+00:00",
      "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case",
      "updated_at": "2026-11-30T06:29:42.971363+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's \u00a71 states that every candidate is measured on the same 50 instances, with the same suite hashes, the same grader and the same prompt/oracle pair, and that a run that is not comparable is refused rather than averaged into a trend. The assumption is that S17's compare enforces those equalities and that the trend can surface the refusal; the benefit of the exact test depends on the pair actually being paired.",
      "code": "S18-A4",
      "created_at": "2026-11-30T06:29:46.820526+00:00",
      "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair",
      "updated_at": "2026-11-30T06:29:46.820526+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Kata continuous improvement holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S18-D1** — S18 depends on S13, S15 and S17. status open. The plan's frontmatter declares depends_on: [S13, S15, S17], and the project row records the same three needs. S13 supplies agent.run, the bounded internal loop that takes its resolved capability_agent in the step input; S15 supplies capability, capability_agent and the readiness check; and S17 supplies the run and case rows, the driver, compare, promote, the arms and the reaper. None of the three is optional: without S17 there is no measurement, and without S13 and S15 the arm has nothing to invoke. The row identifier is 01a22b25-3e25-7c0c-84a2-c167f9ed938a, created at 2026-11-30T06:29:50.546818+00:00 and updated at 2026-11-30T06:29:50.546818+00:00.

- **S18-D2** — S18 unblocks the kata procedure's use of the trend and S12's screen 14. status open. The improvement job and the trend are the surface the kata's own procedure reads when it chooses the next candidate, and screen 14 is declared for S12 so that the screen cannot invent its own contract. The dependency runs from S18 to both consumers: the actions, scopes and SSE topics must exist before the screen can bind, and the procedure cannot read a trend that does not answer. No UI is built inside S18. The row identifier is 01a22b25-5004-7cbf-a28e-85822a5e3634, created at 2026-11-30T06:29:55.126615+00:00 and updated at 2026-11-30T06:29:55.126615+00:00.

- **S18-D3** — Issue #12 carries the live kata proof and is open at the snapshot. status open. The plan's §7 names the end-to-end proof as one real katas-tenant iteration: a candidate capability_agent version, one run, a comparison against the promoted baseline and a recorded keep or revert, with the screen showing the same numbers. That proof lives with issue #12, which is open at the snapshot, while issue #30 is closed. This pack records the dependency rather than claiming the proof: a content pack cannot stand in for a live iteration. The row identifier is 01a22b25-5f39-7499-96b1-d1a15aa37344, created at 2026-11-30T06:29:59.018268+00:00 and updated at 2026-11-30T06:29:59.018268+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The plan's frontmatter declares depends_on: [S13, S15, S17], and the project row records the same three needs. S13 supplies agent.run, the bounded internal loop that takes its resolved capability_agent in the step input; S15 supplies capability, capability_agent and the readiness check; and S17 supplies the run and case rows, the driver, compare, promote, the arms and the reaper. None of the three is optional: without S17 there is no measurement, and without S13 and S15 the arm has nothing to invoke.",
      "code": "S18-D1",
      "created_at": "2026-11-30T06:29:50.546818+00:00",
      "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S18 depends on S13, S15 and S17",
      "updated_at": "2026-11-30T06:29:50.546818+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The improvement job and the trend are the surface the kata's own procedure reads when it chooses the next candidate, and screen 14 is declared for S12 so that the screen cannot invent its own contract. The dependency runs from S18 to both consumers: the actions, scopes and SSE topics must exist before the screen can bind, and the procedure cannot read a trend that does not answer. No UI is built inside S18.",
      "code": "S18-D2",
      "created_at": "2026-11-30T06:29:55.126615+00:00",
      "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14",
      "updated_at": "2026-11-30T06:29:55.126615+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's \u00a77 names the end-to-end proof as one real katas-tenant iteration: a candidate capability_agent version, one run, a comparison against the promoted baseline and a recorded keep or revert, with the screen showing the same numbers. That proof lives with issue #12, which is open at the snapshot, while issue #30 is closed. This pack records the dependency rather than claiming the proof: a content pack cannot stand in for a live iteration.",
      "code": "S18-D3",
      "created_at": "2026-11-30T06:29:59.018268+00:00",
      "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Issue #12 carries the live kata proof and is open at the snapshot",
      "updated_at": "2026-11-30T06:29:59.018268+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Kata continuous improvement holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S18-B1** — A candidate is accepted or refused on an exact paired test, not on a raw rate delta. status open. The verdict carries the McNemar delta — the discordant pairs, the p-value and the direction — and the regression rule demands p < 0.05 with a negative delta and both runs control_ok=true. The benefit is that a one or two instance difference, which two byte-identical baselines can produce by themselves, cannot be read as an improvement, and a reviewer can recompute the decision from the same comparison the job invoked. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#5. The row identifier is 01a22b25-6e29-729a-a228-1a66c579660d, created at 2026-11-30T06:30:02.843124+00:00 and updated at 2026-11-30T06:30:02.843124+00:00.

- **S18-B2** — The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline. status open. The producer, the improvement job and a person all start, read and compare runs through the same actions; the trend is computed from the same stored rows the comparison reads; and the baseline is the run promote recorded. The benefit is that there is no second implementation of the conveyor to measure and no roll-up to disagree with the raw data, so a trend cannot silently become a different instrument from the one that judged the candidate. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#9. The row identifier is 01a22b25-7cba-71b1-9338-c918c477b398, created at 2026-11-30T06:30:06.570102+00:00 and updated at 2026-11-30T06:30:06.570102+00:00.

- **S18-B3** — A regression is flagged with its controls, and the revert stays a recorded decision. status open. A regression flag is McNemar p < 0.05 with a negative delta and both runs control_ok=true, and the job records keep, revert or inconclusive rather than mutating the run or the baseline. The benefit is that a person can always read the same comparison the job read, and the kata's own procedure decides whether to revert — the flag informs the decision without taking it, which is the difference between an instrument and an automation. Links recorded on the row are requirements: docs/plans/slices/S18-kata-improvement.md#10. The row identifier is 01a22b25-8d42-7a8f-afb7-ae0fa5599563, created at 2026-11-30T06:30:10.803474+00:00 and updated at 2026-11-30T06:30:10.803474+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The verdict carries the McNemar delta \u2014 the discordant pairs, the p-value and the direction \u2014 and the regression rule demands p < 0.05 with a negative delta and both runs control_ok=true. The benefit is that a one or two instance difference, which two byte-identical baselines can produce by themselves, cannot be read as an improvement, and a reviewer can recompute the decision from the same comparison the job invoked.",
      "code": "S18-B1",
      "created_at": "2026-11-30T06:30:02.843124+00:00",
      "id": "01a22b25-6e29-729a-a228-1a66c579660d",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#5"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta",
      "updated_at": "2026-11-30T06:30:02.843124+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The producer, the improvement job and a person all start, read and compare runs through the same actions; the trend is computed from the same stored rows the comparison reads; and the baseline is the run promote recorded. The benefit is that there is no second implementation of the conveyor to measure and no roll-up to disagree with the raw data, so a trend cannot silently become a different instrument from the one that judged the candidate.",
      "code": "S18-B2",
      "created_at": "2026-11-30T06:30:06.570102+00:00",
      "id": "01a22b25-7cba-71b1-9338-c918c477b398",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline",
      "updated_at": "2026-11-30T06:30:06.570102+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A regression flag is McNemar p < 0.05 with a negative delta and both runs control_ok=true, and the job records keep, revert or inconclusive rather than mutating the run or the baseline. The benefit is that a person can always read the same comparison the job read, and the kata's own procedure decides whether to revert \u2014 the flag informs the decision without taking it, which is the difference between an instrument and an automation.",
      "code": "S18-B3",
      "created_at": "2026-11-30T06:30:10.803474+00:00",
      "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S18-kata-improvement.md#10"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A regression is flagged with its controls, and the revert stays a recorded decision",
      "updated_at": "2026-11-30T06:30:10.803474+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Kata continuous improvement holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S18-65819e** — The retrospective rework of S18. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22b25-9deb-7769-9cb3-a544a1631b5e. The row identifier is 01a22b26-ede5-70fd-8464-3eef5465819e, created at 2026-11-30T06:31:40.876236+00:00 and updated at 2026-11-30T06:31:50.477496+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S18-65819e",
      "created_at": "2026-11-30T06:31:40.876236+00:00",
      "id": "01a22b26-ede5-70fd-8464-3eef5465819e",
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
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S18",
      "updated_at": "2026-11-30T06:31:50.477496+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Kata continuous improvement registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S18-R1 (Risks): requirements: docs/plans/slices/S18-kata-improvement.md#8.
- S18-R2 (Risks): requirements: docs/plans/slices/S18-kata-improvement.md#8.
- S18-R3 (Risks): requirements: docs/plans/slices/S18-kata-improvement.md#1.
- S18-R4 (Risks): requirements: docs/plans/slices/S18-kata-improvement.md#8.
- S18-B1 (Benefits): requirements: docs/plans/slices/S18-kata-improvement.md#5.
- S18-B2 (Benefits): requirements: docs/plans/slices/S18-kata-improvement.md#9.
- S18-B3 (Benefits): requirements: docs/plans/slices/S18-kata-improvement.md#10.
