---
document_id: "01a275af-53d1-73b2-8ff9-d1004534555e"
version: 1
title: "Project Registers — Eval builder"
project: "S19"
unit: "artefact:S19:project-registers:16196869fb236198"
category: "project-registers"
published_at: "2026-12-14T17:58:40.714085+00:00"
---

# Project Registers — Eval builder

## Risks

The Risks register for Project Registers — Eval builder holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S19-R1** — S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot. severity high, probability high, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). S19 derives cost from `inference_call` and stores none (D23), but S16's `inference_call` is planned and not built: migration 0024 is reserved and unapplied. Open question 1's default is to block on S16, and if it slips, to record `usage` on `eval_case_result` from the action response and derive cost with the same arithmetic — identical columns, different source. Until one of the two exists, a report's cost figure has nothing to read, and the risk is recorded rather than hidden behind a placeholder. Response: Hold the cost assertion to the plan's default: block on S16, or record usage on the result row and derive with the same arithmetic, and prove the chosen path in the report suite before any receipt claims cost. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#10. The row identifier is 01a22941-1c45-7205-83e1-081fd4adc585, created at 2026-11-29T21:41:02.657799+00:00 and updated at 2026-11-29T21:41:02.657799+00:00.

- **S19-R2** — A silently substituted served model invalidates every comparison and reads as signal. severity high, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan's trap 7 records that `model` must come from the response rather than the config: a silently substituted served model invalidates the comparison, and the failure would look like a regression in the subject. The defence is an assertion that fails the attempt loudly, plus the `judge_is_subject` refusal when the judge model is the subject model. Without both, a routing change upstream becomes a false finding about a prompt. Response: Assert the served model on every attempt and refuse a judge that resolves to the subject; treat any mismatch as a classified attempt error rather than a score. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#8. The row identifier is 01a22941-2273-70d5-8c45-b362fd34f4f7, created at 2026-11-29T21:41:04.240024+00:00 and updated at 2026-11-29T21:41:04.240024+00:00.

- **S19-R3** — Without the tick finaliser a run stays running forever after its last case. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). N times R jobs finalise nothing on their own. The plan's trap 9 records that without `eval.run.tick` a run stays `running` after its last case, and that the reaper must key on `last_polled_at` rather than on case silence — the S17 lesson. A run that never finalises holds its cost ceiling, blocks the report and makes a cancellation look like a hang, so the finaliser and the heartbeat are load-bearing rather than housekeeping. Response: Prove the finaliser and the heartbeat in the jobs suite, and make the reaper read `last_polled_at`; a run that is silent but heartbeating must not be reaped. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#5. The row identifier is 01a22941-35af-783d-97e9-4df72a1e0db0, created at 2026-11-29T21:41:09.164449+00:00 and updated at 2026-11-29T21:41:09.164449+00:00.

- **S19-R4** — Case text is untrusted input and reaches a rendered frame. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). Cases are imported from transcripts and tickets, so their text is untrusted. The plan's trap 10 requires no `inner_html`, html or svg attachments inside a sandboxed frame, binaries as S09 document references, and a size cap on turns. A report or an interop import that renders case text directly would turn an imported transcript into script in a reviewer's session, and a cap that is absent turns one case into an unbounded row. Response: Keep case text out of any raw HTML sink, render it through the one escaping view, store binaries as S09 documents and enforce the turns cap at import. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#8. The row identifier is 01a22941-4f76-7349-b6bb-a77ae3060cec, created at 2026-11-29T21:41:15.763434+00:00 and updated at 2026-11-29T21:41:15.763434+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "S19 derives cost from `inference_call` and stores none (D23), but S16's `inference_call` is planned and not built: migration 0024 is reserved and unapplied. Open question 1's default is to block on S16, and if it slips, to record `usage` on `eval_case_result` from the action response and derive cost with the same arithmetic \u2014 identical columns, different source. Until one of the two exists, a report's cost figure has nothing to read, and the risk is recorded rather than hidden behind a placeholder.",
      "code": "S19-R1",
      "created_at": "2026-11-29T21:41:02.657799+00:00",
      "id": "01a22941-1c45-7205-83e1-081fd4adc585",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#10"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Hold the cost assertion to the plan's default: block on S16, or record usage on the result row and derive with the same arithmetic, and prove the chosen path in the report suite before any receipt claims cost.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot",
      "updated_at": "2026-11-29T21:41:02.657799+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's trap 7 records that `model` must come from the response rather than the config: a silently substituted served model invalidates the comparison, and the failure would look like a regression in the subject. The defence is an assertion that fails the attempt loudly, plus the `judge_is_subject` refusal when the judge model is the subject model. Without both, a routing change upstream becomes a false finding about a prompt.",
      "code": "S19-R2",
      "created_at": "2026-11-29T21:41:04.240024+00:00",
      "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Assert the served model on every attempt and refuse a judge that resolves to the subject; treat any mismatch as a classified attempt error rather than a score.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "A silently substituted served model invalidates every comparison and reads as signal",
      "updated_at": "2026-11-29T21:41:04.240024+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "N times R jobs finalise nothing on their own. The plan's trap 9 records that without `eval.run.tick` a run stays `running` after its last case, and that the reaper must key on `last_polled_at` rather than on case silence \u2014 the S17 lesson. A run that never finalises holds its cost ceiling, blocks the report and makes a cancellation look like a hang, so the finaliser and the heartbeat are load-bearing rather than housekeeping.",
      "code": "S19-R3",
      "created_at": "2026-11-29T21:41:09.164449+00:00",
      "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#5"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Prove the finaliser and the heartbeat in the jobs suite, and make the reaper read `last_polled_at`; a run that is silent but heartbeating must not be reaped.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Without the tick finaliser a run stays running forever after its last case",
      "updated_at": "2026-11-29T21:41:09.164449+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Cases are imported from transcripts and tickets, so their text is untrusted. The plan's trap 10 requires no `inner_html`, html or svg attachments inside a sandboxed frame, binaries as S09 document references, and a size cap on turns. A report or an interop import that renders case text directly would turn an imported transcript into script in a reviewer's session, and a cap that is absent turns one case into an unbounded row.",
      "code": "S19-R4",
      "created_at": "2026-11-29T21:41:15.763434+00:00",
      "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Keep case text out of any raw HTML sink, render it through the one escaping view, store binaries as S09 documents and enforce the turns cap at import.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Case text is untrusted input and reaches a rendered frame",
      "updated_at": "2026-11-29T21:41:15.763434+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Eval builder holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S19-I1** — The record carried no charter, baseline, artefact set, contract or Phase-G review. severity P1, status open. At the 2026-11-28 snapshot the project row is active with `measured_status` built against a plan status of planned, and the audit carries the PMP and TOGAF packages `std-pmp-change-control-s19:S19`, `std-pmp-project-baseline-s19:S19`, `std-pmp-project-registers-s19:S19`, `std-togaf-architecture-artifact-s19:S19`, `std-togaf-compliance-review-s19:S19`, `std-togaf-delivery-contract-s19:S19` and `std-togaf-phase-g-s19-g:S19`. This pack supplies that lifecycle set retrospectively and records the product's gate as the manifest's, not as this pack's claim. Response: Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's. The row identifier is 01a22941-5e10-7acc-9dd9-291de58c40e2, created at 2026-11-29T21:41:19.501907+00:00 and updated at 2026-11-29T21:41:19.501907+00:00.

- **S19-I2** — The declared delivery-standard documents were absent, so the project's standard set was incomplete. severity P1, status open. The audit also carries `std-delivery-user-stories-s19:S19`, `std-delivery-acceptance-criteria-s19:S19`, `std-delivery-definition-of-ready-s19:S19` and `std-delivery-definition-of-done-s19:S19`, and the v4 output standard requires each delivery category to resolve its headings from a document of its own category. This pack authors all four against the plan's §7 gate and §9 decisions; no other artefact can satisfy those categories. Response: Authored in this pack's documents array and published by the factory; the receipt is read at the pinned snapshot. The row identifier is 01a22941-79e0-7a4e-85ec-d888ff2a8850, created at 2026-11-29T21:41:26.62027+00:00 and updated at 2026-11-29T21:41:26.62027+00:00.

- **S19-I3** — Two declared outputs were unpublished and the project had no WBS node. severity P1, status open. The tranche-8 cards `closure_outputs_undeclared:tranche-8`, `unpublished_declared_output:tranche-8` and `wbs_absent:tranche-8` record that the project declares outputs it has not published and has no WBS node; the project-scoped register carries the same facts as `unpublished_declared_output:S19` and `wbs_absent:S19`. The pack's `project_brief_output` and `evidence_output` are the two outputs the record declares, and the `wbs_deliverable` row is the missing node with its four typed WSJF inputs. Response: The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit. The row identifier is 01a22941-a767-7a1f-8252-a59a6d4e6622, created at 2026-11-29T21:41:38.275554+00:00 and updated at 2026-11-29T21:41:38.275554+00:00.

- **S19-I4** — The tranche itself has no gate decision, which no content pack can supply. severity P1, status open. `project_in_unauthorised_tranche:S19` records that the project is active in tranche 8 whose state is planned. That is a programme-level authorisation question: only the sponsoring group's or the programme owner's gate decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be exactly the failure the audit exists to catch. The issue is recorded here so the tranche review sees it rather than reading the pack as authority. Response: Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file. The row identifier is 01a22941-aeb4-7145-b0eb-f5a2ee3022cc, created at 2026-11-29T21:41:40.145004+00:00 and updated at 2026-11-29T21:41:40.145004+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is active with `measured_status` built against a plan status of planned, and the audit carries the PMP and TOGAF packages `std-pmp-change-control-s19:S19`, `std-pmp-project-baseline-s19:S19`, `std-pmp-project-registers-s19:S19`, `std-togaf-architecture-artifact-s19:S19`, `std-togaf-compliance-review-s19:S19`, `std-togaf-delivery-contract-s19:S19` and `std-togaf-phase-g-s19-g:S19`. This pack supplies that lifecycle set retrospectively and records the product's gate as the manifest's, not as this pack's claim.",
      "code": "S19-I1",
      "created_at": "2026-11-29T21:41:19.501907+00:00",
      "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review",
      "updated_at": "2026-11-29T21:41:19.501907+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The audit also carries `std-delivery-user-stories-s19:S19`, `std-delivery-acceptance-criteria-s19:S19`, `std-delivery-definition-of-ready-s19:S19` and `std-delivery-definition-of-done-s19:S19`, and the v4 output standard requires each delivery category to resolve its headings from a document of its own category. This pack authors all four against the plan's \u00a77 gate and \u00a79 decisions; no other artefact can satisfy those categories.",
      "code": "S19-I2",
      "created_at": "2026-11-29T21:41:26.62027+00:00",
      "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Authored in this pack's documents array and published by the factory; the receipt is read at the pinned snapshot.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete",
      "updated_at": "2026-11-29T21:41:26.62027+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The tranche-8 cards `closure_outputs_undeclared:tranche-8`, `unpublished_declared_output:tranche-8` and `wbs_absent:tranche-8` record that the project declares outputs it has not published and has no WBS node; the project-scoped register carries the same facts as `unpublished_declared_output:S19` and `wbs_absent:S19`. The pack's `project_brief_output` and `evidence_output` are the two outputs the record declares, and the `wbs_deliverable` row is the missing node with its four typed WSJF inputs.",
      "code": "S19-I3",
      "created_at": "2026-11-29T21:41:38.275554+00:00",
      "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "Two declared outputs were unpublished and the project had no WBS node",
      "updated_at": "2026-11-29T21:41:38.275554+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`project_in_unauthorised_tranche:S19` records that the project is active in tranche 8 whose state is planned. That is a programme-level authorisation question: only the sponsoring group's or the programme owner's gate decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be exactly the failure the audit exists to catch. The issue is recorded here so the tranche review sees it rather than reading the pack as authority.",
      "code": "S19-I4",
      "created_at": "2026-11-29T21:41:40.145004+00:00",
      "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": "Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The tranche itself has no gate decision, which no content pack can supply",
      "updated_at": "2026-11-29T21:41:40.145004+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Eval builder holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S19-A1** — The 2026-11-28 tranche-8 snapshot is the authoritative record for S19. status held. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges and its measured status are read there; a row that changes when the build lane merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service. The row identifier is 01a22941-b5a1-7edb-8c6e-c45eafd0ef02, created at 2026-11-29T21:41:41.919061+00:00 and updated at 2026-11-29T21:41:41.919061+00:00.

- **S19-A2** — The judge model is a different model from the subject and is reachable through completions.create. status held. The rubric and pairwise graders call S10's one model call with structured output, and the plan refuses a judge that resolves to the subject with `judge_is_subject`. The assumption is that `inference-router` serves at least two distinct models and reports the served model in the response; if it served one model only, the two model graders could not be used against a subject on that model, and the refusal would be the correct behaviour rather than a bug. The row identifier is 01a22941-bd7f-70bd-b9d0-bba067d59f0d, created at 2026-11-29T21:41:43.929825+00:00 and updated at 2026-11-29T21:41:43.929825+00:00.

- **S19-A3** — The upstream members supply the primitives the plan lists as existing. status held. The plan's starting state treats S04's registry and invocation engine, S06's approval and job primitives, S10's `completions.create`, S11's procedure and run-step rows, and S09's document and object store as present, and the snapshot records those edges as needs. The assumption is that their behaviour at the same snapshot still matches what the plan read; S16 is explicitly excluded because it is planned and not built. The row identifier is 01a22941-c4c1-7e71-8e0e-af5585ce87f8, created at 2026-11-29T21:41:45.790423+00:00 and updated at 2026-11-29T21:41:45.790423+00:00.

- **S19-A4** — A version is owned by one eval and import copies rather than links. status held. Open question 5 closes the sharing question: two evals may not share a case set, a version is owned by one eval, and `eval_cases.import` copies rather than links. The assumption is that the copy is complete — cases, tags, gold provenance and attachments by S09 reference — so an imported set is an independent instrument and a later edit to the source cannot move another eval's baseline. The row identifier is 01a22941-cbff-781d-9b05-a160ea01afbe, created at 2026-11-29T21:41:47.642173+00:00 and updated at 2026-11-29T21:41:47.642173+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges and its measured status are read there; a row that changes when the build lane merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service.",
      "code": "S19-A1",
      "created_at": "2026-11-29T21:41:41.919061+00:00",
      "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19",
      "updated_at": "2026-11-29T21:41:41.919061+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The rubric and pairwise graders call S10's one model call with structured output, and the plan refuses a judge that resolves to the subject with `judge_is_subject`. The assumption is that `inference-router` serves at least two distinct models and reports the served model in the response; if it served one model only, the two model graders could not be used against a subject on that model, and the refusal would be the correct behaviour rather than a bug.",
      "code": "S19-A2",
      "created_at": "2026-11-29T21:41:43.929825+00:00",
      "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The judge model is a different model from the subject and is reachable through completions.create",
      "updated_at": "2026-11-29T21:41:43.929825+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's starting state treats S04's registry and invocation engine, S06's approval and job primitives, S10's `completions.create`, S11's procedure and run-step rows, and S09's document and object store as present, and the snapshot records those edges as needs. The assumption is that their behaviour at the same snapshot still matches what the plan read; S16 is explicitly excluded because it is planned and not built.",
      "code": "S19-A3",
      "created_at": "2026-11-29T21:41:45.790423+00:00",
      "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The upstream members supply the primitives the plan lists as existing",
      "updated_at": "2026-11-29T21:41:45.790423+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Open question 5 closes the sharing question: two evals may not share a case set, a version is owned by one eval, and `eval_cases.import` copies rather than links. The assumption is that the copy is complete \u2014 cases, tags, gold provenance and attachments by S09 reference \u2014 so an imported set is an independent instrument and a later edit to the source cannot move another eval's baseline.",
      "code": "S19-A4",
      "created_at": "2026-11-29T21:41:47.642173+00:00",
      "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "A version is owned by one eval and import copies rather than links",
      "updated_at": "2026-11-29T21:41:47.642173+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Eval builder holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S19-D1** — S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16. status open. The project row records needs S02, S03, S04, S06, S09, S10, S11 and S16, which are the same edges the slice plan's frontmatter declares. S04 supplies the one invocation path, S06 the approval and job primitives, S10 the one model call, S11 the trace sources, S09 the export sink, S02 and S03 the platform and control schema, and S16 the inference ledger. S16 is the one member that is planned and not built at the snapshot. The row identifier is 01a22941-d3a5-70ab-9d1d-d306413f1286, created at 2026-11-29T21:41:49.601414+00:00 and updated at 2026-11-29T21:41:49.601414+00:00.

- **S19-D2** — S19 unblocks S20's hillclimb loop and cost search. status open. The plan puts the hillclimb loop and the cost search out of S19's scope and into S20. S20's loop needs a versioned instrument, scored result rows with transcripts, and a report that recomputes from raw rows, which is exactly what S19 delivers; before that, a hillclimb would be optimising against files rather than against a versioned baseline. The dependency is carried as a block rather than as related work. The row identifier is 01a22941-db14-79bb-a5c5-49bc5702c4e9, created at 2026-11-29T21:41:51.504891+00:00 and updated at 2026-11-29T21:41:51.504891+00:00.

- **S19-D3** — S19 declares screens 15–20, which S12 owns and must build. status open. The plan declares six screens — Evals, Eval run, Eval report, Eval audit, Eval sign-off and Eval interop — each with an `apps/web/e2e/<name>.spec.ts`, so S12 cannot invent them. The dependency runs from S19 to S12: the actions, scopes, events and SSE topics must exist for the screens to bind, and the screens cannot ship before the surface they read does. No UI is built inside S19. The row identifier is 01a22941-e209-711f-8ae7-6c2e6713f5c7, created at 2026-11-29T21:41:53.286191+00:00 and updated at 2026-11-29T21:41:53.286191+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records needs S02, S03, S04, S06, S09, S10, S11 and S16, which are the same edges the slice plan's frontmatter declares. S04 supplies the one invocation path, S06 the approval and job primitives, S10 the one model call, S11 the trace sources, S09 the export sink, S02 and S03 the platform and control schema, and S16 the inference ledger. S16 is the one member that is planned and not built at the snapshot.",
      "code": "S19-D1",
      "created_at": "2026-11-29T21:41:49.601414+00:00",
      "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16",
      "updated_at": "2026-11-29T21:41:49.601414+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan puts the hillclimb loop and the cost search out of S19's scope and into S20. S20's loop needs a versioned instrument, scored result rows with transcripts, and a report that recomputes from raw rows, which is exactly what S19 delivers; before that, a hillclimb would be optimising against files rather than against a versioned baseline. The dependency is carried as a block rather than as related work.",
      "code": "S19-D2",
      "created_at": "2026-11-29T21:41:51.504891+00:00",
      "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19 unblocks S20's hillclimb loop and cost search",
      "updated_at": "2026-11-29T21:41:51.504891+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan declares six screens \u2014 Evals, Eval run, Eval report, Eval audit, Eval sign-off and Eval interop \u2014 each with an `apps/web/e2e/<name>.spec.ts`, so S12 cannot invent them. The dependency runs from S19 to S12: the actions, scopes, events and SSE topics must exist for the screens to bind, and the screens cannot ship before the surface they read does. No UI is built inside S19.",
      "code": "S19-D3",
      "created_at": "2026-11-29T21:41:53.286191+00:00",
      "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19 declares screens 15\u201320, which S12 owns and must build",
      "updated_at": "2026-11-29T21:41:53.286191+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Eval builder holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S19-B1** — A prompt, model or procedure change gets a number with a confidence interval. status open. The instrument turns "did this change help?" into a measured comparison: a frozen version, a pilot and then a baseline, a mean with a confidence interval, a noise floor of one over the square root of n times reps, a headroom figure and a per-tag breakdown. The benefit is that a change is accepted or refused on evidence a reviewer can recompute from raw rows, rather than on a directory of files whose meaning lived in the method's prose. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#1. The row identifier is 01a22941-e95f-7e39-a7e3-8e0fae6f0f2a, created at 2026-11-29T21:41:55.164945+00:00 and updated at 2026-11-29T21:41:55.164945+00:00.

- **S19-B2** — The answer key and the held-out half are unreachable by construction. status open. The subject-input type has no `expected` field, no view or export returns it, and no answer-key action is agent-reachable; the held-out half needs `evals:approve`. The benefit is that the isolation is a property of the types and scopes rather than a request in a prompt, so a later agent tool cannot quietly widen the surface without the registry suite going red. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#9. The row identifier is 01a22941-f022-769d-a0e2-c08a789ff922, created at 2026-11-29T21:41:56.895922+00:00 and updated at 2026-11-29T21:41:56.895922+00:00.

- **S19-B3** — The instrument is versioned, so a cross-version comparison is refused rather than wrong. status open. `eval_version` freezes the case set, metrics, graders, prices and harness paths under one digest, and a run names a version; a compare across versions is refused. The benefit is a provenance property: the audit's requirement that scores before and after a grader change are not comparable becomes a structural refusal instead of a reviewer's memory, and the frozen copy is cheap at the plan's ceiling of about one hundred cases. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#9. The row identifier is 01a22941-f63e-7dd8-bb48-00e61d4214f3, created at 2026-11-29T21:41:58.459766+00:00 and updated at 2026-11-29T21:41:58.459766+00:00.

- **S19-B4** — Cost comes from the one inference ledger, so the report and the bill cannot disagree. status open. D23 makes cost derived rather than stored: the report computes it from `inference_call`, `caller_kind` gains `eval`, and no eval table carries a cost column, asserted as a negative column count. The benefit is that there is one cost record for the platform, and an eval run cannot drift into a second figure that disagrees with the bill or with the benchmark instrument it must never be confused with. Links recorded on the row are requirements: docs/plans/slices/S19-eval-builder.md#9. The row identifier is 01a22941-fd08-7421-af3e-9312f622e495, created at 2026-11-29T21:42:00.197055+00:00 and updated at 2026-11-29T21:42:00.197055+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The instrument turns \"did this change help?\" into a measured comparison: a frozen version, a pilot and then a baseline, a mean with a confidence interval, a noise floor of one over the square root of n times reps, a headroom figure and a per-tag breakdown. The benefit is that a change is accepted or refused on evidence a reviewer can recompute from raw rows, rather than on a directory of files whose meaning lived in the method's prose.",
      "code": "S19-B1",
      "created_at": "2026-11-29T21:41:55.164945+00:00",
      "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A prompt, model or procedure change gets a number with a confidence interval",
      "updated_at": "2026-11-29T21:41:55.164945+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The subject-input type has no `expected` field, no view or export returns it, and no answer-key action is agent-reachable; the held-out half needs `evals:approve`. The benefit is that the isolation is a property of the types and scopes rather than a request in a prompt, so a later agent tool cannot quietly widen the surface without the registry suite going red.",
      "code": "S19-B2",
      "created_at": "2026-11-29T21:41:56.895922+00:00",
      "id": "01a22941-f022-769d-a0e2-c08a789ff922",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The answer key and the held-out half are unreachable by construction",
      "updated_at": "2026-11-29T21:41:56.895922+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`eval_version` freezes the case set, metrics, graders, prices and harness paths under one digest, and a run names a version; a compare across versions is refused. The benefit is a provenance property: the audit's requirement that scores before and after a grader change are not comparable becomes a structural refusal instead of a reviewer's memory, and the frozen copy is cheap at the plan's ceiling of about one hundred cases.",
      "code": "S19-B3",
      "created_at": "2026-11-29T21:41:58.459766+00:00",
      "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong",
      "updated_at": "2026-11-29T21:41:58.459766+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D23 makes cost derived rather than stored: the report computes it from `inference_call`, `caller_kind` gains `eval`, and no eval table carries a cost column, asserted as a negative column count. The benefit is that there is one cost record for the platform, and an eval run cannot drift into a second figure that disagrees with the bill or with the benchmark instrument it must never be confused with.",
      "code": "S19-B4",
      "created_at": "2026-11-29T21:42:00.197055+00:00",
      "id": "01a22941-fd08-7421-af3e-9312f622e495",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S19-eval-builder.md#9"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree",
      "updated_at": "2026-11-29T21:42:00.197055+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Eval builder holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S19-40cb71** — The retrospective rework of S19. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22942-0306-7195-8b1b-7fdbcd405a1f. The row identifier is 01a22942-f7c5-7128-8ee0-016d2440cb71, created at 2026-11-29T21:43:04.382965+00:00 and updated at 2026-11-29T21:43:08.344553+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S19-40cb71",
      "created_at": "2026-11-29T21:43:04.382965+00:00",
      "id": "01a22942-f7c5-7128-8ee0-016d2440cb71",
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
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S19",
      "updated_at": "2026-11-29T21:43:08.344553+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Eval builder registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S19-R1 (Risks): requirements: docs/plans/slices/S19-eval-builder.md#10.
- S19-R2 (Risks): requirements: docs/plans/slices/S19-eval-builder.md#8.
- S19-R3 (Risks): requirements: docs/plans/slices/S19-eval-builder.md#5.
- S19-R4 (Risks): requirements: docs/plans/slices/S19-eval-builder.md#8.
- S19-B1 (Benefits): requirements: docs/plans/slices/S19-eval-builder.md#1.
- S19-B2 (Benefits): requirements: docs/plans/slices/S19-eval-builder.md#9.
- S19-B3 (Benefits): requirements: docs/plans/slices/S19-eval-builder.md#9.
- S19-B4 (Benefits): requirements: docs/plans/slices/S19-eval-builder.md#9.
