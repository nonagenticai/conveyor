---
document_id: "01a275ae-bc9c-75f0-a8a2-04645d80f277"
version: 1
title: "Delivery Contract — Processes, steps and SOPs — executable documentation"
project: "S11"
unit: "artefact:S11:delivery-contract:e1dbfb8a6f384c0b"
category: "delivery-contract"
published_at: "2026-12-14T17:57:22.238265+00:00"
---

# Delivery Contract — Processes, steps and SOPs — executable documentation

## Commitments

This document is the governed delivery contract `artefact:S11:delivery-contract:e1dbfb8a6f384c0b` in category `delivery-contract`, recorded under unit `artefact:S11:delivery-contract:e1dbfb8a6f384c0b`. Its contract of record is `01a2286d-5ec4-760d-8820-487fef3e84af`, titled “Delivery Contract — S11 Processes, Steps and SOPs (retrospective, 2026-11-27)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T17:49:50.010349+00:00`, with creation at `2026-11-29T17:49:46.044706+00:00` and last update at `2026-11-29T17:49:50.010349+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S11:delivery-contract:e1dbfb8a6f384c0b` |
| Unit | `artefact:S11:delivery-contract:e1dbfb8a6f384c0b` |
| Contract id | `01a2286d-5ec4-760d-8820-487fef3e84af` |
| Contract title | Delivery Contract — S11 Processes, Steps and SOPs (retrospective, 2026-11-27) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T17:49:50.010349+00:00` |
| Created at | `2026-11-29T17:49:46.044706+00:00` |
| Updated at | `2026-11-29T17:49:50.010349+00:00` |

**Commitments.** S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver — the default procedure seed, the plan's §7 live two-process rehearsal and the S15 executor-scoping arm — as deferred or open items.

**Retrospective basis.** This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the plan, the migrations and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver \u2014 the default procedure seed, the plan's \u00a77 live two-process rehearsal and the S15 executor-scoping arm \u2014 as deferred or open items.",
      "value": "S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver \u2014 the default procedure seed, the plan's \u00a77 live two-process rehearsal and the S15 executor-scoping arm \u2014 as deferred or open items."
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
      "approval_id": "01a2286d-6644-7a3c-90d6-4e9085415995",
      "approved_at": "2026-11-29T17:49:50.010349+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver \u2014 the default procedure seed, the plan's \u00a77 live two-process rehearsal and the S15 executor-scoping arm \u2014 as deferred or open items.",
        "compliance": "Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S11.toml \u2014 17 checks over the project row, the scope baseline, the charter, the closure outputs, the delivery contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the plan, the migrations and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:49:46.044706+00:00",
      "id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S11 Processes, Steps and SOPs (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:49:50.010349+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a2286d-5ec4-760d-8820-487fef3e84af` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4`.

**Compliance.** Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes.

**Acceptance snapshot.** 2026-11-27

**Manifest.** acceptance/programme/S11.toml — 17 checks over the project row, the scope baseline, the charter, the closure outputs, the delivery contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.

The contract carries the category `delivery-contract` with natural key `artefact:S11:delivery-contract:e1dbfb8a6f384c0b`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes.",
      "value": "Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes."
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
      "approval_id": "01a2286d-6644-7a3c-90d6-4e9085415995",
      "approved_at": "2026-11-29T17:49:50.010349+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver \u2014 the default procedure seed, the plan's \u00a77 live two-process rehearsal and the S15 executor-scoping arm \u2014 as deferred or open items.",
        "compliance": "Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S11.toml \u2014 17 checks over the project row, the scope baseline, the charter, the closure outputs, the delivery contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the plan, the migrations and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:49:46.044706+00:00",
      "id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S11 Processes, Steps and SOPs (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:49:50.010349+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a2286d-5ec4-760d-8820-487fef3e84af` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T17:49:50.010349+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.

**Delegation reference.** `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`

The `contract_approval` record linked to this contract is `01a2286d-6644-7a3c-90d6-4e9085415995` — “approval 01a2286d-6644-7a3c-90d6-4e9085415995 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T17:49:50.010349+00:00`.

The live contract row `01a2286d-5ec4-760d-8820-487fef3e84af` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:49:50.010349+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2286d-6644-7a3c-90d6-4e9085415995",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a2286d-6644-7a3c-90d6-4e9085415995 \u2014 approved"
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
      "approval_id": "01a2286d-6644-7a3c-90d6-4e9085415995",
      "approved_at": "2026-11-29T17:49:50.010349+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver \u2014 the default procedure seed, the plan's \u00a77 live two-process rehearsal and the S15 executor-scoping arm \u2014 as deferred or open items.",
        "compliance": "Compliance is evidenced by the suites in crates/actions/tests (procedures.rs, process_start.rs, process_step.rs, process_cancel.rs and process_maps.rs), the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs, and migrations 0015 through 0035. The receipt docs/evidence/rework/S11.json at the pinned snapshot is red on 14 of 19 checks because the lifecycle set did not exist; after this pack is published the factory re-runs the 17-check manifest in acceptance/programme/S11.toml. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred items carried as open rather than as passes.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S11.toml \u2014 17 checks over the project row, the scope baseline, the charter, the closure outputs, the delivery contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the plan, the migrations and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:49:46.044706+00:00",
      "id": "01a2286d-5ec4-760d-8820-487fef3e84af",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S11 Processes, Steps and SOPs (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:49:50.010349+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
