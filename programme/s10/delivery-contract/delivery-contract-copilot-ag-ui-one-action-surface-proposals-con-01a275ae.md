---
document_id: "01a275ae-8e66-765a-b729-0741f21732f4"
version: 1
title: "Delivery Contract — Copilot / AG-UI — one action surface, proposals, conversations"
project: "S10"
unit: "artefact:S10:delivery-contract:1624861ed1b88ca3"
category: "delivery-contract"
published_at: "2026-12-14T17:57:21.023335+00:00"
---

# Delivery Contract — Copilot / AG-UI — one action surface, proposals, conversations

## Commitments

This document is the governed delivery contract `artefact:S10:delivery-contract:1624861ed1b88ca3` in category `delivery-contract`, recorded under unit `artefact:S10:delivery-contract:1624861ed1b88ca3`. Its contract of record is `01a22868-54d9-7c47-be1a-588ebd312a1e`, titled “Delivery Contract — S10 Copilot / AG-UI (retrospective, 2026-11-27)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2d-787e-853e-fef542ec8815`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T17:44:20.109486+00:00`, with creation at `2026-11-29T17:44:15.824188+00:00` and last update at `2026-11-29T17:44:20.109486+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S10:delivery-contract:1624861ed1b88ca3` |
| Unit | `artefact:S10:delivery-contract:1624861ed1b88ca3` |
| Contract id | `01a22868-54d9-7c47-be1a-588ebd312a1e` |
| Contract title | Delivery Contract — S10 Copilot / AG-UI (retrospective, 2026-11-27) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2d-787e-853e-fef542ec8815` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T17:44:20.109486+00:00` |
| Created at | `2026-11-29T17:44:15.824188+00:00` |
| Updated at | `2026-11-29T17:44:20.109486+00:00` |

**Commitments.** S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work.

**Retrospective basis.** This delivery contract is authored retrospectively for the tranche-6 rework. The S10 row was created on 2026-11-12 and closed without a contemporaneous contract; the pre-pack receipt was generated on 2026-11-25. The commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as an earlier agreement.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work.",
      "value": "S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work."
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
      "approval_id": "01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3",
      "approved_at": "2026-11-29T17:44:20.109486+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work.",
        "compliance": "Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S10.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The S10 row was created on 2026-11-12 and closed without a contemporaneous contract; the pre-pack receipt was generated on 2026-11-25. The commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T17:44:15.824188+00:00",
      "id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S10 Copilot / AG-UI (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:44:20.109486+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22868-54d9-7c47-be1a-588ebd312a1e` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2d-787e-853e-fef542ec8815`.

**Compliance.** Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run.

**Acceptance snapshot.** 2026-11-27

**Manifest.** acceptance/programme/S10.toml — 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.

The contract carries the category `delivery-contract` with natural key `artefact:S10:delivery-contract:1624861ed1b88ca3`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run.",
      "value": "Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run."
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
      "approval_id": "01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3",
      "approved_at": "2026-11-29T17:44:20.109486+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work.",
        "compliance": "Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S10.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The S10 row was created on 2026-11-12 and closed without a contemporaneous contract; the pre-pack receipt was generated on 2026-11-25. The commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T17:44:15.824188+00:00",
      "id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S10 Copilot / AG-UI (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:44:20.109486+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22868-54d9-7c47-be1a-588ebd312a1e` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T17:44:20.109486+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.

**Delegation reference.** `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`

The `contract_approval` record linked to this contract is `01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3` — “approval 01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T17:44:20.109486+00:00`.

The live contract row `01a22868-54d9-7c47-be1a-588ebd312a1e` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2d-787e-853e-fef542ec8815`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:44:20.109486+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3 \u2014 approved"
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
      "approval_id": "01a22868-5db0-7eb3-a48a-cc9e7c6cbdf3",
      "approved_at": "2026-11-29T17:44:20.109486+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat UI, a deployed copilot run and a production router proof stay S12 and S14 work.",
        "compliance": "Compliance is evidenced by `crates/api/tests/copilot_*.rs` (fourteen suites), `crates/api/tests/agui_parity.rs`, `crates/actions/tests/copilot_coverage.rs`, `migrations/0018_copilot.sql` and the modules the artefact set names. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, while naming the pre-pack receipt `docs/evidence/rework/S10.json` as red on lifecycle checks. The pack is content-checked at the pinned snapshot; the repository's preflight and CI are the compile-and-run gate, and this retrospective does not claim a fresh local run.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S10.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, the PI plan, the PI objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The S10 row was created on 2026-11-12 and closed without a contemporaneous contract; the pre-pack receipt was generated on 2026-11-25. The commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T17:44:15.824188+00:00",
      "id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S10 Copilot / AG-UI (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:44:20.109486+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
