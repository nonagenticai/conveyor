---
document_id: "01a275ab-6b8d-7659-84cb-0873b127d537"
version: 1
title: "Project Registers — Estate toolkits"
project: "T14"
unit: "artefact:T14:project-registers:8c8c7dbca8c09e21"
category: "project-registers"
published_at: "2026-12-14T17:51:57.567229+00:00"
---

# Project Registers — Estate toolkits

## Risks

This section records the 2 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T14-R1** — The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran. severity high probability high impact 4 status open review_at 2026-12-15 owner: the programme architect (conveyor-e2e). The 2026-11-24 snapshot carried no probe, live-call, scale, zero-use or outage receipt, so `meta.measured_status: built` was a record claim rather than a gate pass. The gate ran on 2026-11-26 (receipts under `docs/evidence/t14/live/2026-11-26/`) and the live closure of 2026-11-27 scored clauses (a), (c) and (d) as passing and clause (b), `scientific_processor`, as open item 1. The risk is closed for the three scored clauses and narrowed to the one open item, which the closure carries with its owner and next step rather than waiving. Response: Run the four gate clauses on the live estate and keep one receipt per clause; keep the project active until every receipt exists rather than inferring a pass from the built status.

- **T14-R2** — scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute. severity high probability medium impact 4 status open review_at 2026-12-08 owner: the scientific compute owners — scientific_processor and lean4_prover. D3/G3 and requirement R2 make the scale discipline a gate clause: `scientific_processor` is scaled up before its probe and live call and scaled back afterwards, with both edges recorded. The scale logs `23-` through `34-scale-*.log` exist beside the receipts, but the live catalogue holds no `scientific_processor` row, so the clause is recorded as the closure's open item 1 — an unrecorded scale or a left-up host remains a gate failure, not an optimisation, and the item stays open until the toolkit is published and run. Response: Wrap the probe and the live call in the scale controller, record the scale-up and scale-back edges, and confirm the host returns to its prior size before counting the clause.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The 2026-11-24 snapshot carried no probe, live-call, scale, zero-use or outage receipt, so `meta.measured_status: built` was a record claim rather than a gate pass. The gate ran on 2026-11-26 (receipts under `docs/evidence/t14/live/2026-11-26/`) and the live closure of 2026-11-27 scored clauses (a), (c) and (d) as passing and clause (b), `scientific_processor`, as open item 1. The risk is closed for the three scored clauses and narrowed to the one open item, which the closure carries with its owner and next step rather than waiving.",
      "code": "T14-R1",
      "created_at": "2026-11-28T19:26:33.195728+00:00",
      "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R1 Probe and live call per published toolkit",
          "R2 scientific_processor scale receipt",
          "R3 Zero-use report",
          "R4 Backend-outage unbind test",
          "acceptance/programme/T14.toml"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": "Run the four gate clauses on the live estate and keep one receipt per clause; keep the project active until every receipt exists rather than inferring a pass from the built status.",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran",
      "updated_at": "2026-11-28T19:26:33.195728+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D3/G3 and requirement R2 make the scale discipline a gate clause: `scientific_processor` is scaled up before its probe and live call and scaled back afterwards, with both edges recorded. The scale logs `23-` through `34-scale-*.log` exist beside the receipts, but the live catalogue holds no `scientific_processor` row, so the clause is recorded as the closure's open item 1 \u2014 an unrecorded scale or a left-up host remains a gate failure, not an optimisation, and the item stays open until the toolkit is published and run.",
      "code": "T14-R2",
      "created_at": "2026-11-28T19:26:36.98816+00:00",
      "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R2 scientific_processor scale receipt",
          "acceptance/programme/T14.toml"
        ]
      },
      "meta": {
        "owner": "the scientific compute owners \u2014 scientific_processor and lean4_prover"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": "Wrap the probe and the live call in the scale controller, record the scale-up and scale-back edges, and confirm the host returns to its prior size before counting the clause.",
      "review_at": "2026-12-08",
      "severity": "high",
      "status": "open",
      "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute",
      "updated_at": "2026-11-28T19:26:36.98816+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 4 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **U3-EXC-T14** — Out-of-sequence closure accepted as a retrospective exception (T14). severity P0 status accepted. Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.

- **T14-I1** — The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run). severity high status open. The 2026-11-24 record carried no gate receipt and no toolkit rows, so publication could not be counted from it. The 2026-11-26 run produced the receipts — publication wave, probes, live calls, zero-use, scale and outage — and the 2026-11-27 live closure re-measured the catalogue at four published toolkits, five published tools and 28 `tool_call` rows. The issue is closed on that record; the receipts are the evidence, not the 2026-11-24 snapshot.

- **T14-I2** — Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed). severity medium status open. At the 2026-11-24 snapshot issues 558 and 560 were closed without receipts and issue 561 was open, which the record used as evidence that the wave was incomplete. The live closure of 2026-11-27 lists all six T14 units closed — #83, #558, #560, #561, #688 and #776 — so the issue is closed on the live record; the draft toolkits (`webscraper`, `lean4`) remain drafts by design and outside the published gate.

- **T14-I3** — The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan. severity medium status open. The Phase-G review records that the SPEC_V2 §12 plan fragment is draft and that no standalone T14 slice plan exists, and the project meta carries plan_status: draft; the WBS deliverable is therefore held to a draft fragment. A plan that is not accepted cannot anchor a closure, so this stays open while the project stays active.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-T14",
      "created_at": "2026-11-21T01:16:57.10209+00:00",
      "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (T14)",
      "updated_at": "2026-11-21T01:16:57.10209+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The 2026-11-24 record carried no gate receipt and no toolkit rows, so publication could not be counted from it. The 2026-11-26 run produced the receipts \u2014 publication wave, probes, live calls, zero-use, scale and outage \u2014 and the 2026-11-27 live closure re-measured the catalogue at four published toolkits, five published tools and 28 `tool_call` rows. The issue is closed on that record; the receipts are the evidence, not the 2026-11-24 snapshot.",
      "code": "T14-I1",
      "created_at": "2026-11-28T19:26:41.029694+00:00",
      "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": "high",
      "status": "open",
      "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)",
      "updated_at": "2026-11-28T19:26:41.029694+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "At the 2026-11-24 snapshot issues 558 and 560 were closed without receipts and issue 561 was open, which the record used as evidence that the wave was incomplete. The live closure of 2026-11-27 lists all six T14 units closed \u2014 #83, #558, #560, #561, #688 and #776 \u2014 so the issue is closed on the live record; the draft toolkits (`webscraper`, `lean4`) remain drafts by design and outside the published gate.",
      "code": "T14-I2",
      "created_at": "2026-11-28T19:26:44.923136+00:00",
      "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)",
      "updated_at": "2026-11-28T19:26:44.923136+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Phase-G review records that the SPEC_V2 \u00a712 plan fragment is draft and that no standalone T14 slice plan exists, and the project meta carries plan_status: draft; the WBS deliverable is therefore held to a draft fragment. A plan that is not accepted cannot anchor a closure, so this stays open while the project stays active.",
      "code": "T14-I3",
      "created_at": "2026-11-28T19:26:48.815717+00:00",
      "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan",
      "updated_at": "2026-11-28T19:26:48.815717+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 2 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T14-A1** — The live closure review is the authoritative record for T14's outcome. status open. The 2026-11-24 retrospective read the 2026-11-24 snapshot and recorded that it did not attest contemporaneous intent. The authoritative outcome is now the published live closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea` (2026-11-27), which re-measured the live catalogue; every document in this pack cites that closure where it states an outcome, and the content checker still refuses any id that appears nowhere in the pinned snapshot.

- **T14-A2** — The level consistent stands without a waiver because the record shows no refused gate. status open. The Statement of Architecture Work and the review both reason that the record supports consistent — the seven A–D artefacts, the Statement of Architecture Work, the delivery contract and the WSJF inputs 10/9/10/8 exist — and does not support non_conformant because nothing in the record shows a refused gate, the missing receipts being the project's open verification item. The programme has no waiver for T14, so the review relies on that distinction staying true.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The 2026-11-24 retrospective read the 2026-11-24 snapshot and recorded that it did not attest contemporaneous intent. The authoritative outcome is now the published live closure review `01a21ca3-bfd4-739f-828d-4972d2b801ea` (2026-11-27), which re-measured the live catalogue; every document in this pack cites that closure where it states an outcome, and the content checker still refuses any id that appears nowhere in the pinned snapshot.",
      "code": "T14-A1",
      "created_at": "2026-11-28T19:26:52.658544+00:00",
      "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The live closure review is the authoritative record for T14's outcome",
      "updated_at": "2026-11-28T19:26:52.658544+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Statement of Architecture Work and the review both reason that the record supports consistent \u2014 the seven A\u2013D artefacts, the Statement of Architecture Work, the delivery contract and the WSJF inputs 10/9/10/8 exist \u2014 and does not support non_conformant because nothing in the record shows a refused gate, the missing receipts being the project's open verification item. The programme has no waiver for T14, so the review relies on that distinction staying true.",
      "code": "T14-A2",
      "created_at": "2026-11-28T19:26:56.669509+00:00",
      "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The level consistent stands without a waiver because the record shows no refused gate",
      "updated_at": "2026-11-28T19:26:56.669509+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 2 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T14-D1** — T13 supplies the tool family, the broker, the effect classes and the credential profiles. status satisfied. meta.depends_on names T13 and P0, and the project brief carries the blocked-by T13 edge for tool, toolkit, tool_binding and tool_call, the broker tools.call, the effect classes, the credential profiles and the schema-valid-input refusal. T13's compliance review records the tool platform passing at lane head 582e2dc6 against acceptance/programme/T13.toml; T14 adds estate rows and receipts and creates no second registry.

- **T14-D2** — P0 supplies the standing delegation and the accepted exception under which this retrospective runs. status satisfied. The charter and the delivery contract name the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 as the authority for this rework, and the accepted P0 register item U3-EXC-T14 01a1fbad-8c5f-7086-b569-28e8f0cf6fac records the earlier close in an unauthorised tranche as a retrospective exception. With no live T14 contract or review before this pack, P0's record is what the rework stands on.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "meta.depends_on names T13 and P0, and the project brief carries the blocked-by T13 edge for tool, toolkit, tool_binding and tool_call, the broker tools.call, the effect classes, the credential profiles and the schema-valid-input refusal. T13's compliance review records the tool platform passing at lane head 582e2dc6 against acceptance/programme/T13.toml; T14 adds estate rows and receipts and creates no second registry.",
      "code": "T14-D1",
      "created_at": "2026-11-28T19:27:00.513051+00:00",
      "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles",
      "updated_at": "2026-11-28T19:27:00.513051+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The charter and the delivery contract name the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 as the authority for this rework, and the accepted P0 register item U3-EXC-T14 01a1fbad-8c5f-7086-b569-28e8f0cf6fac records the earlier close in an unauthorised tranche as a retrospective exception. With no live T14 contract or review before this pack, P0's record is what the rework stands on.",
      "code": "T14-D2",
      "created_at": "2026-11-28T19:27:04.178225+00:00",
      "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs",
      "updated_at": "2026-11-28T19:27:04.178225+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 3 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T14-B1** — Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path. status baselined. D1/G1 and requirement R9 make the governed call path the slice's first objective: each live service enters as `tool`, `toolkit` and `tool_binding` rows and is invoked through `tools.call`, while a direct backend call is not a T14 toolkit. Broker-only execution is evidenced by the live record: 28 `tool_call` rows at the 2026-11-27 closure and the outage path refusing a call before the network, inherited from T13's compliance review at lane head `582e2dc6`.

- **T14-B2** — Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published. status baselined. D2/G2 and requirement R1 make proof the act the gate guards: each published toolkit carries a probe receipt and one live-call receipt, and a draft is never counted as published. The zero-use report and the retirement gate then read the same tool_call rows, so the catalogue's published entries are the ones that demonstrably work.

- **T14-B3** — An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate. status baselined. D4/G4 and requirements R3 and R7 make unused toolkits visible: a zero-use report over tool_call names the toolkits with no calls and feeds the executable provenance and retirement gate delivered by issue 558, so an unused toolkit is offered for retirement rather than left silently bound and costing money.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "D1/G1 and requirement R9 make the governed call path the slice's first objective: each live service enters as `tool`, `toolkit` and `tool_binding` rows and is invoked through `tools.call`, while a direct backend call is not a T14 toolkit. Broker-only execution is evidenced by the live record: 28 `tool_call` rows at the 2026-11-27 closure and the outage path refusing a call before the network, inherited from T13's compliance review at lane head `582e2dc6`.",
      "code": "T14-B1",
      "created_at": "2026-11-28T19:27:07.998287+00:00",
      "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path",
      "updated_at": "2026-11-28T19:27:07.998287+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D2/G2 and requirement R1 make proof the act the gate guards: each published toolkit carries a probe receipt and one live-call receipt, and a draft is never counted as published. The zero-use report and the retirement gate then read the same tool_call rows, so the catalogue's published entries are the ones that demonstrably work.",
      "code": "T14-B2",
      "created_at": "2026-11-28T19:27:11.902529+00:00",
      "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published",
      "updated_at": "2026-11-28T19:27:11.902529+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D4/G4 and requirements R3 and R7 make unused toolkits visible: a zero-use report over tool_call names the toolkits with no calls and feeds the executable provenance and retirement gate delivered by issue 558, so an unused toolkit is offered for retirement rather than left silently bound and costing money.",
      "code": "T14-B3",
      "created_at": "2026-11-28T19:27:15.982339+00:00",
      "id": "01a223a0-46e3-798b-a124-878226068ed7",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate",
      "updated_at": "2026-11-28T19:27:15.982339+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-T14-6fe1e8** — The retrospective rework of T14. status approved baseline_ref 01a223a0-5853-792f-9e03-8f713960a806 approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a223a0-5853-792f-9e03-8f713960a806",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T14-6fe1e8",
      "created_at": "2026-11-28T19:28:42.515269+00:00",
      "id": "01a223a1-99a0-7257-9948-453dfb6fe1e8",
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
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T14",
      "updated_at": "2026-11-28T19:28:52.625691+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
