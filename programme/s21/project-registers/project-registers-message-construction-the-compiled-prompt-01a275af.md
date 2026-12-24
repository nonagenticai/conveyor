---
document_id: "01a275af-90f1-7252-8471-8310774c7f4c"
version: 1
title: "Project Registers — Message construction (the compiled prompt)"
project: "S21"
unit: "artefact:S21:project-registers:2a6ec359544b2251"
category: "project-registers"
published_at: "2026-12-14T17:59:12.361425+00:00"
---

# Project Registers — Message construction (the compiled prompt)

## Risks

The Risks register for Project Registers — Message construction (the compiled prompt) holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S21-R1** — A second prompt path could quietly drift from the one compiler. severity high, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The plan forbids a second prompt compiler and PDDL as storage (§6, §12, §23), but the executor, the audit and any future action all need a compiled prompt. The risk is a later unit reconstructing the message in its own code and recording a hash that covers a different text. The defence the plan builds is one `prompt::compile` and one retrieval path, with the compiled text never stored and every recorded call naming `(prompt_ref, prompt_sha256)`. The risk is recorded so the review checks the new surface against the one compiler rather than trusting intent. Response: Refuse any new surface that builds a prompt, and read every new action's prompt identity against the one compiler in review; the hash on `inference_call` is the evidence. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#12. The row identifier is 01a22b3c-0257-767d-9bf0-102fa7541ade, created at 2026-11-30T06:54:42.570438+00:00 and updated at 2026-11-30T06:54:42.570438+00:00.

- **S21-R2** — The live wire proof is blocked on the estate's licensed caller. severity high, probability high, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). Step 6's live proof (§17 P3) and step 11's P5 drive a bound run against the real inference-router and the real laya bridge, and a stub is explicitly not the proof. The plan records the live proof as blocked on the estate's caller licence, and the executor's gate records `gate_unavailable` when the tenant has no sealed laya token. Until the owner provisions a licensed test caller, the product's live evidence is absent even though every suite is green; the receipt must name the exact refusal rather than imply a live run. Response: Provision the licensed caller, run the two ignored proofs, and record either the measured rows or the exact refusal in the receipt; never substitute a stub. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#17. The row identifier is 01a22b3c-1172-7b90-8f9b-3294b54272c4, created at 2026-11-30T06:54:46.435388+00:00 and updated at 2026-11-30T06:54:46.435388+00:00.

- **S21-R3** — Tenant-authored recipes widen the authoring and audit surface. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The recipe CRUD surface lets a tenant admin create a draft, activate it and retire the previous version. That is the decided shape (ADR 0009), with an edit being a new version and the audit being the existing `action_invocation` row. The risk is that a tenant-authored recipe changes the compiled prompt's trust order or budget in a way the audit only sees after a call. The plan mitigates it with the trust sort inside the compiler, the measured budget refusal, and one active version per key; the review should confirm the tenant path cannot bypass the compiler's ordering. Response: Hold the compiler's trust sort and budget refusal as the invariant every recipe passes, and check the audit record for each activation of a tenant-authored version. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#12. The row identifier is 01a22b3c-2022-774d-8729-db09f58b6d62, created at 2026-11-30T06:54:50.197169+00:00 and updated at 2026-11-30T06:54:50.197169+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The plan forbids a second prompt compiler and PDDL as storage (\u00a76, \u00a712, \u00a723), but the executor, the audit and any future action all need a compiled prompt. The risk is a later unit reconstructing the message in its own code and recording a hash that covers a different text. The defence the plan builds is one `prompt::compile` and one retrieval path, with the compiled text never stored and every recorded call naming `(prompt_ref, prompt_sha256)`. The risk is recorded so the review checks the new surface against the one compiler rather than trusting intent.",
      "code": "S21-R1",
      "created_at": "2026-11-30T06:54:42.570438+00:00",
      "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#12"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "Refuse any new surface that builds a prompt, and read every new action's prompt identity against the one compiler in review; the hash on `inference_call` is the evidence.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "A second prompt path could quietly drift from the one compiler",
      "updated_at": "2026-11-30T06:54:42.570438+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Step 6's live proof (\u00a717 P3) and step 11's P5 drive a bound run against the real inference-router and the real laya bridge, and a stub is explicitly not the proof. The plan records the live proof as blocked on the estate's caller licence, and the executor's gate records `gate_unavailable` when the tenant has no sealed laya token. Until the owner provisions a licensed test caller, the product's live evidence is absent even though every suite is green; the receipt must name the exact refusal rather than imply a live run.",
      "code": "S21-R2",
      "created_at": "2026-11-30T06:54:46.435388+00:00",
      "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#17"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "Provision the licensed caller, run the two ignored proofs, and record either the measured rows or the exact refusal in the receipt; never substitute a stub.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "The live wire proof is blocked on the estate's licensed caller",
      "updated_at": "2026-11-30T06:54:46.435388+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The recipe CRUD surface lets a tenant admin create a draft, activate it and retire the previous version. That is the decided shape (ADR 0009), with an edit being a new version and the audit being the existing `action_invocation` row. The risk is that a tenant-authored recipe changes the compiled prompt's trust order or budget in a way the audit only sees after a call. The plan mitigates it with the trust sort inside the compiler, the measured budget refusal, and one active version per key; the review should confirm the tenant path cannot bypass the compiler's ordering.",
      "code": "S21-R3",
      "created_at": "2026-11-30T06:54:50.197169+00:00",
      "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#12"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "Hold the compiler's trust sort and budget refusal as the invariant every recipe passes, and check the audit record for each activation of a tenant-authored version.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Tenant-authored recipes widen the authoring and audit surface",
      "updated_at": "2026-11-30T06:54:50.197169+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Message construction (the compiled prompt) holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S21-I1** — The record carried no charter, baseline, artefact set, contract or Phase-G review. severity P1, status open. At the 2026-11-28 readiness snapshot the production-derived record carries the project row closed with the slice plan status built, and the audit measures five packages: the P0 `project_in_unauthorised_tranche:S21` and the P1s `closed_without_closure_review:S21`, `closure_outputs_undeclared:S21`, `unpublished_declared_output:S21` and `mandatory_artefacts:S21`. The factory's first act reopens the project to the active state its manifest pins, which clears the two closure packages; this pack then supplies the lifecycle set retrospectively and records the product's build gate as the plan's and the manifest's, not as this pack's claim. Response: Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's. The row identifier is 01a22b3c-305c-760b-bf73-ccac2a15cddc, created at 2026-11-30T06:54:54.346741+00:00 and updated at 2026-11-30T06:54:54.346741+00:00.

- **S21-I2** — Two declared outputs were unpublished and the project had no WBS node. severity P1, status open. The project-scoped register carries `unpublished_declared_output:S21` and `wbs_absent:S21`: it declares the `project-brief` and `evidence` outputs it has not published and has no WBS node. The pack's `project_brief_output` and `evidence_output` are the two declared outputs, and the `wbs_deliverable` row is the missing node with its four typed WSJF inputs 9, 6, 7 and 8 recorded by the tranche-9 PI plan. Response: The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit. The row identifier is 01a22b3c-3fdf-7b75-b137-8faf885510a7, created at 2026-11-30T06:54:58.3137+00:00 and updated at 2026-11-30T06:54:58.3137+00:00.

- **S21-I3** — The tranche itself has no authorisation, which no content pack can supply. severity P1, status open. `project_in_unauthorised_tranche:S21` records that the delivered project sits inside tranche 9 while that tranche is still being prepared; the package is P0 only because the record carries S21 closed, and it clears on authorisation alone. This is a programme-level authorisation question: only the sponsoring group's or the programme owner's gate decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be exactly the failure the audit exists to catch. The issue is recorded so the tranche review sees it rather than reading the pack as authority. Response: Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file. The row identifier is 01a22b3c-4f74-746c-9200-d2a155fc8be7, created at 2026-11-30T06:55:02.315669+00:00 and updated at 2026-11-30T06:55:02.315669+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 readiness snapshot the production-derived record carries the project row closed with the slice plan status built, and the audit measures five packages: the P0 `project_in_unauthorised_tranche:S21` and the P1s `closed_without_closure_review:S21`, `closure_outputs_undeclared:S21`, `unpublished_declared_output:S21` and `mandatory_artefacts:S21`. The factory's first act reopens the project to the active state its manifest pins, which clears the two closure packages; this pack then supplies the lifecycle set retrospectively and records the product's build gate as the plan's and the manifest's, not as this pack's claim.",
      "code": "S21-I1",
      "created_at": "2026-11-30T06:54:54.346741+00:00",
      "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "Supplied by this pack and read off the project's receipt at the pinned snapshot; the product gate stays the build lane's.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review",
      "updated_at": "2026-11-30T06:54:54.346741+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project-scoped register carries `unpublished_declared_output:S21` and `wbs_absent:S21`: it declares the `project-brief` and `evidence` outputs it has not published and has no WBS node. The pack's `project_brief_output` and `evidence_output` are the two declared outputs, and the `wbs_deliverable` row is the missing node with its four typed WSJF inputs 9, 6, 7 and 8 recorded by the tranche-9 PI plan.",
      "code": "S21-I2",
      "created_at": "2026-11-30T06:54:58.3137+00:00",
      "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "The two declared outputs and the WBS deliverable are authored here; the findings clear on the receipt rather than on an allowlist edit.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "Two declared outputs were unpublished and the project had no WBS node",
      "updated_at": "2026-11-30T06:54:58.3137+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`project_in_unauthorised_tranche:S21` records that the delivered project sits inside tranche 9 while that tranche is still being prepared; the package is P0 only because the record carries S21 closed, and it clears on authorisation alone. This is a programme-level authorisation question: only the sponsoring group's or the programme owner's gate decision can authorise or re-plan the tranche, and a pack that wrote its own authorisation would be exactly the failure the audit exists to catch. The issue is recorded so the tranche review sees it rather than reading the pack as authority.",
      "code": "S21-I3",
      "created_at": "2026-11-30T06:55:02.315669+00:00",
      "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": "Escalate to the programme owner with this pack's receipt; the tranche state is changed by their decision, never by a content file.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The tranche itself has no authorisation, which no content pack can supply",
      "updated_at": "2026-11-30T06:55:02.315669+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Message construction (the compiled prompt) holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S21-A1** — The 2026-11-28 tranche-9 snapshot is the authoritative record for S21. status held. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges, the nine linked issues and the plan status are read there; a row that changes when the build lane or the registry refresh merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service. The row identifier is 01a22b3c-5ea9-7826-9239-cdf88933e3a5, created at 2026-11-30T06:55:06.190873+00:00 and updated at 2026-11-30T06:55:06.190873+00:00.

- **S21-A2** — The upstream members supply the primitives the plan lists as existing. status held. The plan's starting state treats S15's capability and knowledge rows, S16's prompt audit, S13's `agent.run`, S11's procedure steps and S09's `retrieval.query` and `strata` packs as present, and the project row records those edges as needs. The assumption is that their behaviour at the same snapshot still matches what the plan read; each build record re-checks the seam it extends, so a drift would surface as a red suite rather than as a silent fallback. The row identifier is 01a22b3c-6ef2-7fd2-8d81-ef58184effc3, created at 2026-11-30T06:55:10.369272+00:00 and updated at 2026-11-30T06:55:10.369272+00:00.

- **S21-A3** — A person decides the L3 gate and a machine cannot sign it. status held. The applying gate treats an `executor` approval as a person's act: the approval writer enforces `decided_by_kind = human`, `ladder.record` accepts `rung=human` only from a person citing an approved approval, and `ladder.apply_draft` admits only an accepted decision whose meta names the draft. The assumption is that the approval primitive keeps that enforcement; if a machine could decide the gate, the draft-apply guard would rest on the same forgeable surface the plan closes. The row identifier is 01a22b3c-7e62-7e41-ac30-774e2cf2be86, created at 2026-11-30T06:55:14.323525+00:00 and updated at 2026-11-30T06:55:14.323525+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. The project row, its dependency edges, the nine linked issues and the plan status are read there; a row that changes when the build lane or the registry refresh merges is out of scope until the pack is re-preflighted, which is why the pack quotes the snapshot rather than the live service.",
      "code": "S21-A1",
      "created_at": "2026-11-30T06:55:06.190873+00:00",
      "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21",
      "updated_at": "2026-11-30T06:55:06.190873+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's starting state treats S15's capability and knowledge rows, S16's prompt audit, S13's `agent.run`, S11's procedure steps and S09's `retrieval.query` and `strata` packs as present, and the project row records those edges as needs. The assumption is that their behaviour at the same snapshot still matches what the plan read; each build record re-checks the seam it extends, so a drift would surface as a red suite rather than as a silent fallback.",
      "code": "S21-A2",
      "created_at": "2026-11-30T06:55:10.369272+00:00",
      "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The upstream members supply the primitives the plan lists as existing",
      "updated_at": "2026-11-30T06:55:10.369272+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The applying gate treats an `executor` approval as a person's act: the approval writer enforces `decided_by_kind = human`, `ladder.record` accepts `rung=human` only from a person citing an approved approval, and `ladder.apply_draft` admits only an accepted decision whose meta names the draft. The assumption is that the approval primitive keeps that enforcement; if a machine could decide the gate, the draft-apply guard would rest on the same forgeable surface the plan closes.",
      "code": "S21-A3",
      "created_at": "2026-11-30T06:55:14.323525+00:00",
      "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "A person decides the L3 gate and a machine cannot sign it",
      "updated_at": "2026-11-30T06:55:14.323525+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Message construction (the compiled prompt) holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S21-D1** — S21 depends on S09, S11, S13, S15, S16, T2 and T13. status open. The slice plan's frontmatter declares depends_on S09, S11, S13, S15, S16, T2 and T13, and the project row records the same edges. S09 supplies the retrieval and strata packs the knowledge section queries, S11 the procedure and step rows the Request source renders, S13 the `agent.run` surface the executor extends, S15 the capability and knowledge tables, S16 the prompt audit that names the compiled text, and T2 and T13 the release and executor contract the runtime dispatches on. The row identifier is 01a22b3c-8d5b-7995-889b-1af49bca569e, created at 2026-11-30T06:55:18.154795+00:00 and updated at 2026-11-30T06:55:18.154795+00:00.

- **S21-D2** — The executor budget mechanism is the #526 lane's, not S21's. status open. The plan puts the budget mechanism `v1-p75-1` outside every S21 step (steps 6, 9, 10 and 11 name it out of scope), because it is already resolved on the #526 lane with a tool-budget test binary and a `422 budget_missing` precheck. S21's runs therefore invoke tools under a spend gate that arrives from that lane; a second gate inside S21 would duplicate the mechanism, so the dependency is carried as a block on #526's delivery rather than as related work. The row identifier is 01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8, created at 2026-11-30T06:55:22.060743+00:00 and updated at 2026-11-30T06:55:22.060743+00:00.

- **S21-D3** — The live proof needs a licensed caller and a reachable router and laya bridge. status open. The live wire proof in step 6 and step 11's P5 require the estate's real inference-router and the real laya bridge plus a sealed caller licence; the receipt records the proof as blocked on that caller. The dependency is on the owner's provisioning act, and it is the only item that keeps the product's live evidence open while every suite is green. A stub is refused by the test itself, so the gap cannot be papered over. The row identifier is 01a22b3c-aeea-7370-b52d-2001ba2631ba, created at 2026-11-30T06:55:26.753311+00:00 and updated at 2026-11-30T06:55:26.753311+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The slice plan's frontmatter declares depends_on S09, S11, S13, S15, S16, T2 and T13, and the project row records the same edges. S09 supplies the retrieval and strata packs the knowledge section queries, S11 the procedure and step rows the Request source renders, S13 the `agent.run` surface the executor extends, S15 the capability and knowledge tables, S16 the prompt audit that names the compiled text, and T2 and T13 the release and executor contract the runtime dispatches on.",
      "code": "S21-D1",
      "created_at": "2026-11-30T06:55:18.154795+00:00",
      "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13",
      "updated_at": "2026-11-30T06:55:18.154795+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan puts the budget mechanism `v1-p75-1` outside every S21 step (steps 6, 9, 10 and 11 name it out of scope), because it is already resolved on the #526 lane with a tool-budget test binary and a `422 budget_missing` precheck. S21's runs therefore invoke tools under a spend gate that arrives from that lane; a second gate inside S21 would duplicate the mechanism, so the dependency is carried as a block on #526's delivery rather than as related work.",
      "code": "S21-D2",
      "created_at": "2026-11-30T06:55:22.060743+00:00",
      "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The executor budget mechanism is the #526 lane's, not S21's",
      "updated_at": "2026-11-30T06:55:22.060743+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The live wire proof in step 6 and step 11's P5 require the estate's real inference-router and the real laya bridge plus a sealed caller licence; the receipt records the proof as blocked on that caller. The dependency is on the owner's provisioning act, and it is the only item that keeps the product's live evidence open while every suite is green. A stub is refused by the test itself, so the gap cannot be papered over.",
      "code": "S21-D3",
      "created_at": "2026-11-30T06:55:26.753311+00:00",
      "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The live proof needs a licensed caller and a reachable router and laya bridge",
      "updated_at": "2026-11-30T06:55:26.753311+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Message construction (the compiled prompt) holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S21-B1** — Every model call is explicable without storing the prompt text. status open. The recipe pin, the section source identities and the SHA-256 of the compiled text make a past call reproducible without keeping the text: `inference_call` names `prompt_ref`, `prompt_version` and `prompt_sha256`, and an audit finding names the same pair. The benefit is that the prompt is not a second data store to secure and cannot drift from the call it produced, and a reviewer can move from a finding to the call to the text it was found against. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#5. The row identifier is 01a22b3c-bf43-748e-8eaf-be417201b017, created at 2026-11-30T06:55:30.917446+00:00 and updated at 2026-11-30T06:55:30.917446+00:00.

- **S21-B2** — Context engineering replaces a fixed template and refuses rather than hides. status open. The selector chooses the smallest set of sources that makes this step decidable, renders them in trust order and measures every section against its ceiling. The failure the plan names is not a missing section but a present, long, irrelevant one that costs tokens and hides the fact that mattered. The benefit is a compiled prompt whose composition is chosen at run time, whose over-budget case is a refusal with the measurement, and whose trust order keeps tenant text after the instructions. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#2. The row identifier is 01a22b3c-ce2d-7c6c-9e83-f86005827dbb, created at 2026-11-30T06:55:34.742408+00:00 and updated at 2026-11-30T06:55:34.742408+00:00.

- **S21-B3** — A generated draft reaches a card only through a decision that names it. status open. The plan closes the forgeable gate (`v1-w1c-2`): `ladder.apply_draft` admits only an accepted non-rule decision of `gate.precheck` or `gate.draft_apply` whose meta names the draft, the handover parks the run instead of failing it, and `documents.update` stays closed to generated drafts. The benefit is a structural property — a machine cannot attach generated content to a card without a recorded decision, and a person's approval is the one L3 path. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#16. The row identifier is 01a22b3c-ded1-7504-923e-739fa38e75c1, created at 2026-11-30T06:55:39.00778+00:00 and updated at 2026-11-30T06:55:39.00778+00:00.

- **S21-B4** — One retrieval path keeps knowledge pinned and out of the compile transaction. status open. `crates/actions/src/knowledge/retrieval.rs` is extracted as the one retrieval implementation and reused by `knowledge.query`; `compile_for_run` resolves its targets in the transaction, commits, and calls retrieval with no transaction open. Pinned packs stay pinned and a missing or failed required pack keeps the existing `409 knowledge_degraded` semantics. The benefit is that the knowledge half of the prompt cannot diverge between the query action and the compiler, and a slow retrieval cannot hold a transaction. Links recorded on the row are requirements: docs/plans/slices/S21-message-construction.md#12. The row identifier is 01a22b3c-edc4-79ac-aa7d-a61871c94ae0, created at 2026-11-30T06:55:42.834855+00:00 and updated at 2026-11-30T06:55:42.834855+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The recipe pin, the section source identities and the SHA-256 of the compiled text make a past call reproducible without keeping the text: `inference_call` names `prompt_ref`, `prompt_version` and `prompt_sha256`, and an audit finding names the same pair. The benefit is that the prompt is not a second data store to secure and cannot drift from the call it produced, and a reviewer can move from a finding to the call to the text it was found against.",
      "code": "S21-B1",
      "created_at": "2026-11-30T06:55:30.917446+00:00",
      "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#5"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Every model call is explicable without storing the prompt text",
      "updated_at": "2026-11-30T06:55:30.917446+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The selector chooses the smallest set of sources that makes this step decidable, renders them in trust order and measures every section against its ceiling. The failure the plan names is not a missing section but a present, long, irrelevant one that costs tokens and hides the fact that mattered. The benefit is a compiled prompt whose composition is chosen at run time, whose over-budget case is a refusal with the measurement, and whose trust order keeps tenant text after the instructions.",
      "code": "S21-B2",
      "created_at": "2026-11-30T06:55:34.742408+00:00",
      "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#2"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Context engineering replaces a fixed template and refuses rather than hides",
      "updated_at": "2026-11-30T06:55:34.742408+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan closes the forgeable gate (`v1-w1c-2`): `ladder.apply_draft` admits only an accepted non-rule decision of `gate.precheck` or `gate.draft_apply` whose meta names the draft, the handover parks the run instead of failing it, and `documents.update` stays closed to generated drafts. The benefit is a structural property \u2014 a machine cannot attach generated content to a card without a recorded decision, and a person's approval is the one L3 path.",
      "code": "S21-B3",
      "created_at": "2026-11-30T06:55:39.00778+00:00",
      "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#16"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A generated draft reaches a card only through a decision that names it",
      "updated_at": "2026-11-30T06:55:39.00778+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`crates/actions/src/knowledge/retrieval.rs` is extracted as the one retrieval implementation and reused by `knowledge.query`; `compile_for_run` resolves its targets in the transaction, commits, and calls retrieval with no transaction open. Pinned packs stay pinned and a missing or failed required pack keeps the existing `409 knowledge_degraded` semantics. The benefit is that the knowledge half of the prompt cannot diverge between the query action and the compiler, and a slow retrieval cannot hold a transaction.",
      "code": "S21-B4",
      "created_at": "2026-11-30T06:55:42.834855+00:00",
      "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S21-message-construction.md#12"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One retrieval path keeps knowledge pinned and out of the compile transaction",
      "updated_at": "2026-11-30T06:55:42.834855+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Message construction (the compiled prompt) holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S21-bbb5a6** — The retrospective rework of S21. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22b3c-fd7b-71ce-aa92-bacbb3b739ec. The row identifier is 01a22b3e-96c9-781e-91b0-1045d8bbb5a6, created at 2026-11-30T06:57:31.452658+00:00 and updated at 2026-11-30T06:57:41.438678+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S21-bbb5a6",
      "created_at": "2026-11-30T06:57:31.452658+00:00",
      "id": "01a22b3e-96c9-781e-91b0-1045d8bbb5a6",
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
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S21",
      "updated_at": "2026-11-30T06:57:41.438678+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Message construction (the compiled prompt) registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S21-R1 (Risks): requirements: docs/plans/slices/S21-message-construction.md#12.
- S21-R2 (Risks): requirements: docs/plans/slices/S21-message-construction.md#17.
- S21-R3 (Risks): requirements: docs/plans/slices/S21-message-construction.md#12.
- S21-B1 (Benefits): requirements: docs/plans/slices/S21-message-construction.md#5.
- S21-B2 (Benefits): requirements: docs/plans/slices/S21-message-construction.md#2.
- S21-B3 (Benefits): requirements: docs/plans/slices/S21-message-construction.md#16.
- S21-B4 (Benefits): requirements: docs/plans/slices/S21-message-construction.md#12.
