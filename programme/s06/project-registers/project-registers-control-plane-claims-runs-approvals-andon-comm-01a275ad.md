---
document_id: "01a275ad-bb64-752f-8224-f293b9e21eef"
version: 1
title: "Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "artefact:S06:project-registers:d5c0a53e5cc4c7ba"
category: "project-registers"
published_at: "2026-12-14T17:55:12.016724+00:00"
---

# Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications

## Risks

The Risks register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S06-R1 is recorded as "The seven gate properties have no recorded run, so the built claim is unproven" with status `open` (severity high, probability high, impact 4, version 1). The recorded description states: At the 2026-11-27 snapshot no review or evidence page records a run of the plan §7 properties: golden path, dual control, retry after a crash, andon, delivery retry, no timers and human versus agent. The project row carries meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S06.toml has not been evidenced. Until the properties run at a rework head, the project stays active and the Phase-G level stays non_conformant. The recorded response is: Run acceptance/programme/S06.toml and the ten plan §7 test binaries on a live stack, keep one receipt per property, and re-read the Phase-G review on that evidence rather than inferring a pass from the built status. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R1 Property (a) golden path; R2 Property (b) dual control; R3 Property (c) retry after a crash; R4 Property (d) andon; R5 Property (e) delivery retry; R6 Property (f) no timers; R7 Property (g) human versus agent. The row identifier is 01a2282c-e601-75ec-acfd-4e7a8c180fef, created at 2026-11-29T16:39:20.544721+00:00 and updated at 2026-11-29T16:39:20.544721+00:00.

S06-R2 is recorded as "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved" with status `open` (severity medium, probability medium, impact 3, version 1). The recorded description states: The open issue #4 ('S06 — one shared decision boundary; Telegram sender identity') records that the Telegram reply path and the one approvals.decide path were still being reconciled at the snapshot. The plan declares one decision path for web, Telegram and mcp, so an unresolved boundary would let a reply decide through a different shape than the web and would make the sender attribution in approval_decision ambiguous. The channel_inbound gate target is the check that would expose this. The recorded response is: Close #4 against the channel_inbound test: assert the Telegram reply resolves (chat_id, topic_id) to binding, tenant and sender and calls the same approvals.decide or cards.comment as the web. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R11 Channels and Telegram inbound; R7 Property (g) human versus agent. The row identifier is 01a2282c-f1e6-7caa-b0eb-734d5c7756e6, created at 2026-11-29T16:39:23.595628+00:00 and updated at 2026-11-29T16:39:23.595628+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-27 snapshot no review or evidence page records a run of the plan \u00a77 properties: golden path, dual control, retry after a crash, andon, delivery retry, no timers and human versus agent. The project row carries meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S06.toml has not been evidenced. Until the properties run at a rework head, the project stays active and the Phase-G level stays non_conformant.",
      "code": "S06-R1",
      "created_at": "2026-11-29T16:39:20.544721+00:00",
      "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R1 Property (a) golden path",
          "R2 Property (b) dual control",
          "R3 Property (c) retry after a crash",
          "R4 Property (d) andon",
          "R5 Property (e) delivery retry",
          "R6 Property (f) no timers",
          "R7 Property (g) human versus agent"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": "Run acceptance/programme/S06.toml and the ten plan \u00a77 test binaries on a live stack, keep one receipt per property, and re-read the Phase-G review on that evidence rather than inferring a pass from the built status.",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The seven gate properties have no recorded run, so the built claim is unproven",
      "updated_at": "2026-11-29T16:39:20.544721+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The open issue #4 ('S06 \u2014 one shared decision boundary; Telegram sender identity') records that the Telegram reply path and the one approvals.decide path were still being reconciled at the snapshot. The plan declares one decision path for web, Telegram and mcp, so an unresolved boundary would let a reply decide through a different shape than the web and would make the sender attribution in approval_decision ambiguous. The channel_inbound gate target is the check that would expose this.",
      "code": "S06-R2",
      "created_at": "2026-11-29T16:39:23.595628+00:00",
      "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R11 Channels and Telegram inbound",
          "R7 Property (g) human versus agent"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": "Close #4 against the channel_inbound test: assert the Telegram reply resolves (chat_id, topic_id) to binding, tenant and sender and calls the same approvals.decide or cards.comment as the web.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved",
      "updated_at": "2026-11-29T16:39:23.595628+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S06-I1 is recorded as "The record claims built but carries no Phase-G compliance review or acceptance run" with status `open` (severity high, version 1). The recorded description states: The project row records measured_status built with plan_status planned, and the snapshot contains no charter, Statement of Architecture Work, delivery contract, Phase A–D set, Phase-G review or gate receipt for S06. The only publication is the evidence page 01a1e687-0674-7371-902f-58c7376b113f (2026-11-16T22:42:53Z). This pack supplies the missing lifecycle set retrospectively and records the Phase-G level non_conformant, because the acceptance is not evidenced. The recorded response is: Run the acceptance instrument and the ten gate binaries; record a receipt per property; re-review the Phase-G level against that evidence before any close decision. The row identifier is 01a2282c-fddb-769f-b7b5-9ba20995a8df, created at 2026-11-29T16:39:26.658139+00:00 and updated at 2026-11-29T16:39:26.658139+00:00.

S06-I2 is recorded as "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load" with status `open` (severity medium, version 1). The recorded description states: The closed issue #604 records that the multicast approval test times out at 10 s under full-suite load. A closed issue is not a green re-run: the flakiness sits in the approval fan-out path that S06 owns, and a clean single-test pass would not prove the full-suite behaviour. The rework must re-test the multicast path at the rework head. The recorded response is: Re-run the multicast approval test under full-suite load at the rework head and record the timing; raise a new issue if the timeout reproduces. The row identifier is 01a2282d-0a00-785b-bf14-de057aef5516, created at 2026-11-29T16:39:29.757911+00:00 and updated at 2026-11-29T16:39:29.757911+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records measured_status built with plan_status planned, and the snapshot contains no charter, Statement of Architecture Work, delivery contract, Phase A\u2013D set, Phase-G review or gate receipt for S06. The only publication is the evidence page 01a1e687-0674-7371-902f-58c7376b113f (2026-11-16T22:42:53Z). This pack supplies the missing lifecycle set retrospectively and records the Phase-G level non_conformant, because the acceptance is not evidenced.",
      "code": "S06-I1",
      "created_at": "2026-11-29T16:39:26.658139+00:00",
      "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": "Run the acceptance instrument and the ten gate binaries; record a receipt per property; re-review the Phase-G level against that evidence before any close decision.",
      "review_at": null,
      "severity": "high",
      "status": "open",
      "title": "The record claims built but carries no Phase-G compliance review or acceptance run",
      "updated_at": "2026-11-29T16:39:26.658139+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The closed issue #604 records that the multicast approval test times out at 10 s under full-suite load. A closed issue is not a green re-run: the flakiness sits in the approval fan-out path that S06 owns, and a clean single-test pass would not prove the full-suite behaviour. The rework must re-test the multicast path at the rework head.",
      "code": "S06-I2",
      "created_at": "2026-11-29T16:39:29.757911+00:00",
      "id": "01a2282d-0a00-785b-bf14-de057aef5516",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": "Re-run the multicast approval test under full-suite load at the rework head and record the timing; raise a new issue if the timeout reproduces.",
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load",
      "updated_at": "2026-11-29T16:39:29.757911+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S06-A1 is recorded as "The 2026-11-27 rework snapshot is the authoritative record for S06" with status `held` (version 1). The recorded description states: The delivery contract judges acceptance against the record at the 2026-11-27 rework snapshot, project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 active at version 10, and the checker refuses any id that appears nowhere in that snapshot. Every judgement in this pack is read from the snapshot, so if the snapshot is incomplete or stale for S06 the pack's facts and any re-close move with it. The row identifier is 01a2282d-15e8-7b64-9cc1-29fbc86ce643, created at 2026-11-29T16:39:32.80408+00:00 and updated at 2026-11-29T16:39:32.80408+00:00.

S06-A2 is recorded as "The S03, S04, S05 and S02 primitives exist as the plan declares them" with status `held` (version 1). The recorded description states: The plan's starting state assumes S03 supplies the card claim columns and the run, approval, approval_decision and andon_state tables; S04 the ActionSpec registry and invocation route; S05 comment, cards.move and board SSE; and S02 job, schedule, event, audit_event and SSE replay. The record claims those slices built, but their acceptance is not evidenced here, so S06's gate both depends on and exercises them. The row identifier is 01a2282d-21dd-7311-9d98-4202b3b83a14, created at 2026-11-29T16:39:35.866636+00:00 and updated at 2026-11-29T16:39:35.866636+00:00.

S06-A3 is recorded as "Telegram is the first channel and the signed mcp transport belongs to S06a" with status `held` (version 1). The recorded description states: The plan fixes Telegram as the first channel while web and mcp share the message and delivery rows, and defers the signed mcp_server channel (HMAC, payloads and the ±300 s window) to S06a. This pack treats the mcp transport as out of scope, so the S06 gate can pass on Telegram and web without pretending the signed channel exists. The row identifier is 01a2282d-2dbe-7ca1-8691-3e1fed3524e6, created at 2026-11-29T16:39:38.91143+00:00 and updated at 2026-11-29T16:39:38.91143+00:00.

All 3 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the record at the 2026-11-27 rework snapshot, project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 active at version 10, and the checker refuses any id that appears nowhere in that snapshot. Every judgement in this pack is read from the snapshot, so if the snapshot is incomplete or stale for S06 the pack's facts and any re-close move with it.",
      "code": "S06-A1",
      "created_at": "2026-11-29T16:39:32.80408+00:00",
      "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-27 rework snapshot is the authoritative record for S06",
      "updated_at": "2026-11-29T16:39:32.80408+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's starting state assumes S03 supplies the card claim columns and the run, approval, approval_decision and andon_state tables; S04 the ActionSpec registry and invocation route; S05 comment, cards.move and board SSE; and S02 job, schedule, event, audit_event and SSE replay. The record claims those slices built, but their acceptance is not evidenced here, so S06's gate both depends on and exercises them.",
      "code": "S06-A2",
      "created_at": "2026-11-29T16:39:35.866636+00:00",
      "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them",
      "updated_at": "2026-11-29T16:39:35.866636+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan fixes Telegram as the first channel while web and mcp share the message and delivery rows, and defers the signed mcp_server channel (HMAC, payloads and the \u00b1300 s window) to S06a. This pack treats the mcp transport as out of scope, so the S06 gate can pass on Telegram and web without pretending the signed channel exists.",
      "code": "S06-A3",
      "created_at": "2026-11-29T16:39:38.91143+00:00",
      "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "Telegram is the first channel and the signed mcp transport belongs to S06a",
      "updated_at": "2026-11-29T16:39:38.91143+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S06-D1 is recorded as "S06 is blocked by S03, S04 and S05" with status `open` (version 1). The recorded description states: The project row records depends_on needs S03, needs S04 and needs S05. S06 adds no claim storage of its own: it writes the claim columns S03 created and registers its 17 actions through the S04 registry, reusing S05's comment, cards.move and board SSE for its reply and notification paths. The dependency status stays open because the upstream acceptance is itself not evidenced at the snapshot. The row identifier is 01a2282d-39a8-7db5-9a4c-965784d7bf1e, created at 2026-11-29T16:39:41.957569+00:00 and updated at 2026-11-29T16:39:41.957569+00:00.

S06-D2 is recorded as "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here" with status `open` (version 1). The recorded description states: The plan puts the signed mcp_server channel in S06a, MCP tool surfacing in S10, project_request.timeout in S07 and the UI in S12, and declares a run-queue surface for S12. Those consumers stand on the control plane's actions, events and topics, so S06's re-close neither supplies nor verifies their work; the dependency stays open until each delivers against the declared surface. The row identifier is 01a2282d-45d7-7679-9f4e-444e844f0841, created at 2026-11-29T16:39:45.072142+00:00 and updated at 2026-11-29T16:39:45.072142+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records depends_on needs S03, needs S04 and needs S05. S06 adds no claim storage of its own: it writes the claim columns S03 created and registers its 17 actions through the S04 registry, reusing S05's comment, cards.move and board SSE for its reply and notification paths. The dependency status stays open because the upstream acceptance is itself not evidenced at the snapshot.",
      "code": "S06-D1",
      "created_at": "2026-11-29T16:39:41.957569+00:00",
      "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S06 is blocked by S03, S04 and S05",
      "updated_at": "2026-11-29T16:39:41.957569+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan puts the signed mcp_server channel in S06a, MCP tool surfacing in S10, project_request.timeout in S07 and the UI in S12, and declares a run-queue surface for S12. Those consumers stand on the control plane's actions, events and topics, so S06's re-close neither supplies nor verifies their work; the dependency stays open until each delivers against the declared surface.",
      "code": "S06-D2",
      "created_at": "2026-11-29T16:39:45.072142+00:00",
      "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here",
      "updated_at": "2026-11-29T16:39:45.072142+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S06-B1 is recorded as "One claim statement and a monotonic fence replace competing claim paths" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 record the benefit: one conditional UPDATE per claim, with the caller's If-Match bound to the version, a monotonic claim_fence as the ABA witness, a deduped card.claim job for a waiter and a lease sweep for a dead holder. The benefit is declared in the record and carried by the golden-path and claim-race tests; it is not yet evidenced by a recorded run. The row identifier is 01a2282d-5221-7021-a0d2-c81ca5c1aa7d, created at 2026-11-29T16:39:48.218826+00:00 and updated at 2026-11-29T16:39:48.218826+00:00.

S06-B2 is recorded as "Eleven fr timers become one idempotent job runner and three timers are deleted" with status `open` (version 1). The recorded description states: The charter and D2/G2 record that 11 of fr's 14 timers become job kinds deduped on (kind, dedupe_key), with periods as schedule rows under one advisory lock, while analytics-rollup, signup-onboarding-tick and workflows-cache are deleted because rollups derive from the event row. The benefit is declared and has the empty-`setInterval` assertion as its check; it is not yet evidenced by a recorded run. The row identifier is 01a2282d-5e61-7684-aa9b-17f4d10b4901, created at 2026-11-29T16:39:51.357252+00:00 and updated at 2026-11-29T16:39:51.357252+00:00.

S06-B3 is recorded as "The close decision is decidable from the acceptance instrument's property set" with status `open` (version 1). The recorded description states: The SoAW and the delivery contract fix the seven plan §7 properties and their named test binaries in acceptance/programme/S06.toml, so an independent approver can repeat the close decision on receipts rather than prose. The instrument and the properties exist in the record; the receipts do not, so this benefit stays open until the gate runs and the review is re-read on its evidence. The row identifier is 01a2282d-6a98-7abf-9182-243249642d64, created at 2026-11-29T16:39:54.488909+00:00 and updated at 2026-11-29T16:39:54.488909+00:00.

All 3 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 record the benefit: one conditional UPDATE per claim, with the caller's If-Match bound to the version, a monotonic claim_fence as the ABA witness, a deduped card.claim job for a waiter and a lease sweep for a dead holder. The benefit is declared in the record and carried by the golden-path and claim-race tests; it is not yet evidenced by a recorded run.",
      "code": "S06-B1",
      "created_at": "2026-11-29T16:39:48.218826+00:00",
      "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One claim statement and a monotonic fence replace competing claim paths",
      "updated_at": "2026-11-29T16:39:48.218826+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The charter and D2/G2 record that 11 of fr's 14 timers become job kinds deduped on (kind, dedupe_key), with periods as schedule rows under one advisory lock, while analytics-rollup, signup-onboarding-tick and workflows-cache are deleted because rollups derive from the event row. The benefit is declared and has the empty-`setInterval` assertion as its check; it is not yet evidenced by a recorded run.",
      "code": "S06-B2",
      "created_at": "2026-11-29T16:39:51.357252+00:00",
      "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Eleven fr timers become one idempotent job runner and three timers are deleted",
      "updated_at": "2026-11-29T16:39:51.357252+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The SoAW and the delivery contract fix the seven plan \u00a77 properties and their named test binaries in acceptance/programme/S06.toml, so an independent approver can repeat the close decision on receipts rather than prose. The instrument and the properties exist in the record; the receipts do not, so this benefit stays open until the gate runs and the review is re-read on its evidence.",
      "code": "S06-B3",
      "created_at": "2026-11-29T16:39:54.488909+00:00",
      "id": "01a2282d-6a98-7abf-9182-243249642d64",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The close decision is decidable from the acceptance instrument's property set",
      "updated_at": "2026-11-29T16:39:54.488909+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-S06-df118b is recorded as "The retrospective rework of S06" with status `approved` (version 2). The recorded description states: The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a2282d-7925-7975-959d-de33a644da65. The row identifier is 01a2282e-b87b-70a4-8ca1-54a5b0df118b, created at 2026-11-29T16:41:19.719608+00:00 and updated at 2026-11-29T16:41:27.499465+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a2282d-7925-7975-959d-de33a644da65",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S06-df118b",
      "created_at": "2026-11-29T16:41:19.719608+00:00",
      "id": "01a2282e-b87b-70a4-8ca1-54a5b0df118b",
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
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S06",
      "updated_at": "2026-11-29T16:41:27.499465+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Control plane — claims, runs, approvals, andon, comms and notifications registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S06-R1 (Risks): requirements: R1 Property (a) golden path; R2 Property (b) dual control; R3 Property (c) retry after a crash; R4 Property (d) andon; R5 Property (e) delivery retry; R6 Property (f) no timers; R7 Property (g) human versus agent.
- S06-R2 (Risks): requirements: R11 Channels and Telegram inbound; R7 Property (g) human versus agent.
