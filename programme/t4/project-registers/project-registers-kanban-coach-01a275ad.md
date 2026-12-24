---
document_id: "01a275ad-2f8d-74be-8bab-31f5a895efdf"
version: 1
title: "Project Registers — Kanban coach"
project: "T4"
unit: "artefact:T4:project-registers:0703f551433688b8"
category: "project-registers"
published_at: "2026-12-14T17:54:07.983347+00:00"
---

# Project Registers — Kanban coach

## Risks

The Risks register for Project Registers — Kanban coach holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T4-R1 is recorded as "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven" with status `open` (severity high, probability high, impact 4, version 1). The recorded description states: The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 §12 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance. The recorded response is: Run scripts/check-t4-coach-gate.py under the GitHub-hosted preflight at the rework head and publish the resulting docs/evidence/rework/T4-coach-gate.json; keep the project active until the run is green. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R9 — the gate is executable and its evidence is sha-bound (Requirements Catalog — T4 Kanban coach (Phase A)); acceptance/programme/T4.toml. The row identifier is 01a22410-0457-7b08-8d10-fbfbc1663393, created at 2026-11-28T21:29:19.18917+00:00 and updated at 2026-11-28T21:29:19.18917+00:00.

T4-R2 is recorded as "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check" with status `open` (severity high, probability high, impact 4, version 1). The recorded description states: docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass. The recorded response is: Provide the transport to the acceptance runner and re-run the record; do not paper over the failure by editing the charter the run cannot read. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-08. Links recorded on the row are requirements: T4-charter check — docs/evidence/rework/T4.json; docs/SPEC_V2.md#12. The row identifier is 01a22410-0a1a-7a68-8e2a-ac2c7d99de65, created at 2026-11-28T21:29:20.660612+00:00 and updated at 2026-11-28T21:29:20.660612+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 \u00a712 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.",
      "code": "T4-R1",
      "created_at": "2026-11-28T21:29:19.18917+00:00",
      "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R9 \u2014 the gate is executable and its evidence is sha-bound (Requirements Catalog \u2014 T4 Kanban coach (Phase A))",
          "acceptance/programme/T4.toml"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": "Run scripts/check-t4-coach-gate.py under the GitHub-hosted preflight at the rework head and publish the resulting docs/evidence/rework/T4-coach-gate.json; keep the project active until the run is green.",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven",
      "updated_at": "2026-11-28T21:29:19.18917+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.",
      "code": "T4-R2",
      "created_at": "2026-11-28T21:29:20.660612+00:00",
      "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "T4-charter check \u2014 docs/evidence/rework/T4.json",
          "docs/SPEC_V2.md#12"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": "Provide the transport to the acceptance runner and re-run the record; do not paper over the failure by editing the charter the run cannot read.",
      "review_at": "2026-12-08",
      "severity": "high",
      "status": "open",
      "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check",
      "updated_at": "2026-11-28T21:29:20.660612+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Kanban coach holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

U3-EXC-T4 is recorded as "Out-of-sequence closure accepted as a retrospective exception (T4)" with status `accepted` (severity P0, version 1). The recorded description states: Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates. The row identifier is 01a1fbad-ac1e-709a-8410-9e8553098661, created at 2026-11-21T01:17:05.226071+00:00 and updated at 2026-11-21T01:17:05.226071+00:00.

T4-I1 is recorded as "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z" with status `open` (severity high, version 1). The recorded description states: The project acceptance record fails T4-charter (CONVEYOR_SSH_KEY unset), T4-review (the live review 01a2028e-a1be-779d-a762-8d118fc2ec0b is non_conformant without a published delegation_ref or waiver), T4-artefact-standard (fifteen mandatory artefact packages open) and T4-rework (the P1 package std-togaf-phase-g-t4-g:T4 unresolved); the manifest gate aggregates all four. The retrospective records this state and leaves the project active rather than waiving it. The recorded response is: Keep the project active, publish this retrospective record unwaived, and re-run the acceptance record once the live governance failures are fixed. The row identifier is 01a22410-1000-7a90-8f26-37fab8e05453, created at 2026-11-28T21:29:22.174543+00:00 and updated at 2026-11-28T21:29:22.174543+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-T4",
      "created_at": "2026-11-21T01:17:05.226071+00:00",
      "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (T4)",
      "updated_at": "2026-11-21T01:17:05.226071+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project acceptance record fails T4-charter (CONVEYOR_SSH_KEY unset), T4-review (the live review 01a2028e-a1be-779d-a762-8d118fc2ec0b is non_conformant without a published delegation_ref or waiver), T4-artefact-standard (fifteen mandatory artefact packages open) and T4-rework (the P1 package std-togaf-phase-g-t4-g:T4 unresolved); the manifest gate aggregates all four. The retrospective records this state and leaves the project active rather than waiving it.",
      "code": "T4-I1",
      "created_at": "2026-11-28T21:29:22.174543+00:00",
      "id": "01a22410-1000-7a90-8f26-37fab8e05453",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": "Keep the project active, publish this retrospective record unwaived, and re-run the acceptance record once the live governance failures are fixed.",
      "review_at": null,
      "severity": "high",
      "status": "open",
      "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z",
      "updated_at": "2026-11-28T21:29:22.174543+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Kanban coach holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T4-A1 is recorded as "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off" with status `open` (version 1). The recorded description states: The delivery contract places observe, analyse, hypothesise, propose, measure and adopt after open with T5 (issue #77), and the project brief repeats that boundary. The coach opens exactly one measured kata for a systemic class and never adopts one; adoption is a human decision carrying evals:approve. If that boundary moved, the coach's systemic-learning obligation would be incomplete, so the pack records the hand-off and claims nothing beyond it. The row identifier is 01a22410-155b-7295-aedf-0576bcc7afd1, created at 2026-11-28T21:29:23.54528+00:00 and updated at 2026-11-28T21:29:23.54528+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract places observe, analyse, hypothesise, propose, measure and adopt after open with T5 (issue #77), and the project brief repeats that boundary. The coach opens exactly one measured kata for a systemic class and never adopts one; adoption is a human decision carrying evals:approve. If that boundary moved, the coach's systemic-learning obligation would be incomplete, so the pack records the hand-off and claims nothing beyond it.",
      "code": "T4-A1",
      "created_at": "2026-11-28T21:29:23.54528+00:00",
      "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off",
      "updated_at": "2026-11-28T21:29:23.54528+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Kanban coach holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T4-D1 is recorded as "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives" with status `open` (version 1). The recorded description states: The project row records meta.depends_on [T3, P0]. T3 supplies the failed-run provenance from which the interruption signature is derived; P0 supplies the board card, the process run, the action registry with HTTP/MCP parity and the approval primitive behind coach.escalation, coach.ask and coach.kata. Neither dependency is owned by this project, and a slip in either changes what the coach can record. The row identifier is 01a22410-1b51-7e90-82a6-6bf178136915, created at 2026-11-28T21:29:25.071489+00:00 and updated at 2026-11-28T21:29:25.071489+00:00.

T4-D2 is recorded as "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open" with status `open` (version 1). The recorded description states: kata.open is the coach's hand-off; observe, analyse, hypothesise, propose, measure and adopt belong to T5 (issue #77). The coach opens one measured kata per systemic class against a pinned instrument, and the held-out measurement and human adoption that follow are outside this pack, so a systemic class cannot reach adoption on the coach's record alone. The row identifier is 01a22410-2168-7cf3-b46e-11503e35eeca, created at 2026-11-28T21:29:26.629842+00:00 and updated at 2026-11-28T21:29:26.629842+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records meta.depends_on [T3, P0]. T3 supplies the failed-run provenance from which the interruption signature is derived; P0 supplies the board card, the process run, the action registry with HTTP/MCP parity and the approval primitive behind coach.escalation, coach.ask and coach.kata. Neither dependency is owned by this project, and a slip in either changes what the coach can record.",
      "code": "T4-D1",
      "created_at": "2026-11-28T21:29:25.071489+00:00",
      "id": "01a22410-1b51-7e90-82a6-6bf178136915",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives",
      "updated_at": "2026-11-28T21:29:25.071489+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "kata.open is the coach's hand-off; observe, analyse, hypothesise, propose, measure and adopt belong to T5 (issue #77). The coach opens one measured kata per systemic class against a pinned instrument, and the held-out measurement and human adoption that follow are outside this pack, so a systemic class cannot reach adoption on the coach's record alone.",
      "code": "T4-D2",
      "created_at": "2026-11-28T21:29:26.629842+00:00",
      "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open",
      "updated_at": "2026-11-28T21:29:26.629842+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Kanban coach holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T4-B1 is recorded as "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board" with status `open` (version 1). The recorded description states: The one-card rule turns an opaque interruption into exactly one coach card carrying one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window escalates through coach.escalation and an escalated signature is not retried. Board users stop seeing duplicate cards for the same fault, and the remedy that is applied is one the code owns rather than one a model chose. The row identifier is 01a22410-2881-7be7-9814-7d802604ba77, created at 2026-11-28T21:29:28.443794+00:00 and updated at 2026-11-28T21:29:28.443794+00:00.

T4-B2 is recorded as "Systemic classes become one measured kata rather than a recurring fault" with status `open` (version 1). The recorded description states: A systemic class (conveyor_defect by default) opens one kata through kata.open with a pinned instrument, prediction, split and split hash; without a pin the interruption escalates rather than opening an unmeasurable kata, and a transient class opens none. Recurring defects enter the kata family's held-out measurement instead of returning as fresh interruptions, and no coach card is ever raised about a coach card. The row identifier is 01a22410-2ebe-7829-8b35-13f378ec19de, created at 2026-11-28T21:29:30.04234+00:00 and updated at 2026-11-28T21:29:30.04234+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The one-card rule turns an opaque interruption into exactly one coach card carrying one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window escalates through coach.escalation and an escalated signature is not retried. Board users stop seeing duplicate cards for the same fault, and the remedy that is applied is one the code owns rather than one a model chose.",
      "code": "T4-B1",
      "created_at": "2026-11-28T21:29:28.443794+00:00",
      "id": "01a22410-2881-7be7-9814-7d802604ba77",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board",
      "updated_at": "2026-11-28T21:29:28.443794+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A systemic class (conveyor_defect by default) opens one kata through kata.open with a pinned instrument, prediction, split and split hash; without a pin the interruption escalates rather than opening an unmeasurable kata, and a transient class opens none. Recurring defects enter the kata family's held-out measurement instead of returning as fresh interruptions, and no coach card is ever raised about a coach card.",
      "code": "T4-B2",
      "created_at": "2026-11-28T21:29:30.04234+00:00",
      "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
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
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Systemic classes become one measured kata rather than a recurring fault",
      "updated_at": "2026-11-28T21:29:30.04234+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Kanban coach holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-T4-bda9cf is recorded as "Remediate T4's four Phase-G findings" with status `approved` (version 2). The recorded description states: The 2026-11-22 Phase-G review recorded T4 non_conformant and named v1-p6-2, v1-p6-4, v1-p6-5 and v1-p6-6. All four are resolved with named commits and tests; delivery contract v2 records the remediated scope and this change authorises the record. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads baseline: unchanged; scope: no scope change; the coach loop's four findings are remediated and re-reviewed. The baseline reference is 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72. The row identifier is 01a22214-e1c4-7420-9290-e1dcd6bda9cf, created at 2026-11-28T12:15:23.570953+00:00 and updated at 2026-11-28T21:30:08.195758+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "body": "The 2026-11-22 Phase-G review recorded T4 non_conformant and named v1-p6-2, v1-p6-4, v1-p6-5 and v1-p6-6. All four are resolved with named commits and tests; delivery contract v2 records the remediated scope and this change authorises the record.",
      "code": "CH-T4-bda9cf",
      "created_at": "2026-11-28T12:15:23.570953+00:00",
      "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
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
          "baseline": "unchanged",
          "scope": "no scope change; the coach loop's four findings are remediated and re-reviewed"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "Remediate T4's four Phase-G findings",
      "updated_at": "2026-11-28T21:30:08.195758+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Kanban coach registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- T4-R1 (Risks): requirements: R9 — the gate is executable and its evidence is sha-bound (Requirements Catalog — T4 Kanban coach (Phase A)); acceptance/programme/T4.toml.
- T4-R2 (Risks): requirements: T4-charter check — docs/evidence/rework/T4.json; docs/SPEC_V2.md#12.
