---
document_id: "01a275af-2d8a-737a-92b4-4dba29a437f7"
version: 1
title: "Delivery Contract — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "artefact:S13:delivery-contract:15bee11f22ba971e"
category: "delivery-contract"
published_at: "2026-12-14T17:58:26.101720+00:00"
---

# Delivery Contract — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Commitments

This document is the governed delivery contract `artefact:S13:delivery-contract:15bee11f22ba971e` in category `delivery-contract`, recorded under unit `artefact:S13:delivery-contract:15bee11f22ba971e`. Its contract of record is `01a22938-6c71-770e-93c7-2ac3aba71dcf`, titled “Delivery Contract — S13 Process Engine (retrospective)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:31:36.889626+00:00`, with creation at `2026-11-29T21:31:33.35586+00:00` and last update at `2026-11-29T21:31:36.889626+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S13:delivery-contract:15bee11f22ba971e` |
| Unit | `artefact:S13:delivery-contract:15bee11f22ba971e` |
| Contract id | `01a22938-6c71-770e-93c7-2ac3aba71dcf` |
| Contract title | Delivery Contract — S13 Process Engine (retrospective) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T21:31:36.889626+00:00` |
| Created at | `2026-11-29T21:31:33.35586+00:00` |
| Updated at | `2026-11-29T21:31:36.889626+00:00` |

**Commitments.** S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered.

**Retrospective basis.** This delivery contract is authored retrospectively for the tranche-8 rework. The 2026-11-10 build carried no contemporaneous contract, so the commitments are read from the tree, the tests and the plan at the pinned snapshot and are not presented as a pre-build agreement.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered.",
      "value": "S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered."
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
      "approval_id": "01a22938-72b8-7615-856b-6aed29c4c4c4",
      "approved_at": "2026-11-29T21:31:36.889626+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The Phase-G review records the level compliant for the record set, and the closure is decided by an approver other than the requester; the session that authored this pack is neither the approver nor the acceptor.",
        "commitments": "S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered.",
        "compliance": "Compliance is demonstrated by the \u00a77 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S13.toml` {T} 17 checks over the project row, the approved baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, plan and objectives, the lessons, the WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The 2026-11-10 build carried no contemporaneous contract, so the commitments are read from the tree, the tests and the plan at the pinned snapshot and are not presented as a pre-build agreement."
      },
      "created_at": "2026-11-29T21:31:33.35586+00:00",
      "id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S13 Process Engine (retrospective)",
      "updated_at": "2026-11-29T21:31:36.889626+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22938-6c71-770e-93c7-2ac3aba71dcf` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`.

**Compliance.** Compliance is demonstrated by the §7 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up.

**Acceptance snapshot.** 2026-11-28

**Manifest.** `acceptance/programme/S13.toml` {T} 17 checks over the project row, the approved baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, plan and objectives, the lessons, the WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution.

The contract carries the category `delivery-contract` with natural key `artefact:S13:delivery-contract:15bee11f22ba971e`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by the \u00a77 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up.",
      "value": "Compliance is demonstrated by the \u00a77 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up."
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
      "approval_id": "01a22938-72b8-7615-856b-6aed29c4c4c4",
      "approved_at": "2026-11-29T21:31:36.889626+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The Phase-G review records the level compliant for the record set, and the closure is decided by an approver other than the requester; the session that authored this pack is neither the approver nor the acceptor.",
        "commitments": "S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered.",
        "compliance": "Compliance is demonstrated by the \u00a77 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S13.toml` {T} 17 checks over the project row, the approved baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, plan and objectives, the lessons, the WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The 2026-11-10 build carried no contemporaneous contract, so the commitments are read from the tree, the tests and the plan at the pinned snapshot and are not presented as a pre-build agreement."
      },
      "created_at": "2026-11-29T21:31:33.35586+00:00",
      "id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S13 Process Engine (retrospective)",
      "updated_at": "2026-11-29T21:31:36.889626+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22938-6c71-770e-93c7-2ac3aba71dcf` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T21:31:36.889626+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the board decision the factory records for this pack under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The Phase-G review records the level compliant for the record set, and the closure is decided by an approver other than the requester; the session that authored this pack is neither the approver nor the acceptor.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22938-72b8-7615-856b-6aed29c4c4c4` — “approval 01a22938-72b8-7615-856b-6aed29c4c4c4 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:31:36.889626+00:00`.

The live contract row `01a22938-6c71-770e-93c7-2ac3aba71dcf` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T21:31:36.889626+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22938-72b8-7615-856b-6aed29c4c4c4",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22938-72b8-7615-856b-6aed29c4c4c4 \u2014 approved"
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
      "approval_id": "01a22938-72b8-7615-856b-6aed29c4c4c4",
      "approved_at": "2026-11-29T21:31:36.889626+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The Phase-G review records the level compliant for the record set, and the closure is decided by an approver other than the requester; the session that authored this pack is neither the approver nor the acceptor.",
        "commitments": "S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catalogue as open rather than delivered.",
        "compliance": "Compliance is demonstrated by the \u00a77 command block and the 17 checks in `acceptance/programme/S13.toml`: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`, the 280-entry catalogue manifest and the 348-row ledger. The bus test is proved in CI because the build host has no Redis, and the judge's local proof uses a stub laya; both qualifications are recorded rather than rounded up.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S13.toml` {T} 17 checks over the project row, the approved baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence, plan and objectives, the lessons, the WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The 2026-11-10 build carried no contemporaneous contract, so the commitments are read from the tree, the tests and the plan at the pinned snapshot and are not presented as a pre-build agreement."
      },
      "created_at": "2026-11-29T21:31:33.35586+00:00",
      "id": "01a22938-6c71-770e-93c7-2ac3aba71dcf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S13 Process Engine (retrospective)",
      "updated_at": "2026-11-29T21:31:36.889626+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
