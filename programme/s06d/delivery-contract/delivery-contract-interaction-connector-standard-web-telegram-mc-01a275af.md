---
document_id: "01a275af-2397-71fe-a7a6-343186cc693a"
version: 1
title: "Delivery Contract — Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "artefact:S06d:delivery-contract:d1eb1da5fbaeb674"
category: "delivery-contract"
published_at: "2026-12-14T17:58:10.877075+00:00"
---

# Delivery Contract — Interaction connector standard — web, Telegram, MCP first

## Commitments

This document is the governed delivery contract `artefact:S06d:delivery-contract:d1eb1da5fbaeb674` in category `delivery-contract`, recorded under unit `artefact:S06d:delivery-contract:d1eb1da5fbaeb674`. Its contract of record is `01a2292f-381b-78ab-8da2-53c67441b256`, titled “Delivery Contract — S06d Interaction Connector Standard (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:21:34.270137+00:00`, with creation at `2026-11-29T21:21:30.133298+00:00` and last update at `2026-11-29T21:21:34.270137+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S06d:delivery-contract:d1eb1da5fbaeb674` |
| Unit | `artefact:S06d:delivery-contract:d1eb1da5fbaeb674` |
| Contract id | `01a2292f-381b-78ab-8da2-53c67441b256` |
| Contract title | Delivery Contract — S06d Interaction Connector Standard (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T21:21:34.270137+00:00` |
| Created at | `2026-11-29T21:21:30.133298+00:00` |
| Updated at | `2026-11-29T21:21:34.270137+00:00` |

**Commitments.** S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.

**Retrospective basis.** This delivery contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract, so the commitments are read from the tree, the migration and the suites at the 2026-11-28 snapshot and are not presented as an earlier agreement.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.",
      "value": "S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants."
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
      "approval_id": "01a2292f-4031-7049-95dc-9069508ccd39",
      "approved_at": "2026-11-29T21:21:34.270137+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.",
        "compliance": "Compliance is evidenced by the slice plan's \u00a75 gate result at `99ed39f` plus the five-failure fix \u2014 clippy and fmt clean, the served lock OK, and every affected binary re-run green \u2014 and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06d.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the lessons, the WSJF, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract, so the commitments are read from the tree, the migration and the suites at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T21:21:30.133298+00:00",
      "id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06d Interaction Connector Standard (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:21:34.270137+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a2292f-381b-78ab-8da2-53c67441b256` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f`.

**Compliance.** Compliance is evidenced by the slice plan's §5 gate result at `99ed39f` plus the five-failure fix — clippy and fmt clean, the served lock OK, and every affected binary re-run green — and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run.

**Acceptance snapshot.** 2026-11-28

**Manifest.** acceptance/programme/S06d.toml — 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the lessons, the WSJF, the demo credits, the product findings, the artefact standard and the rework resolution.

The contract carries the category `delivery-contract` with natural key `artefact:S06d:delivery-contract:d1eb1da5fbaeb674`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is evidenced by the slice plan's \u00a75 gate result at `99ed39f` plus the five-failure fix \u2014 clippy and fmt clean, the served lock OK, and every affected binary re-run green \u2014 and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run.",
      "value": "Compliance is evidenced by the slice plan's \u00a75 gate result at `99ed39f` plus the five-failure fix \u2014 clippy and fmt clean, the served lock OK, and every affected binary re-run green \u2014 and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run."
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
      "approval_id": "01a2292f-4031-7049-95dc-9069508ccd39",
      "approved_at": "2026-11-29T21:21:34.270137+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.",
        "compliance": "Compliance is evidenced by the slice plan's \u00a75 gate result at `99ed39f` plus the five-failure fix \u2014 clippy and fmt clean, the served lock OK, and every affected binary re-run green \u2014 and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06d.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the lessons, the WSJF, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract, so the commitments are read from the tree, the migration and the suites at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T21:21:30.133298+00:00",
      "id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06d Interaction Connector Standard (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:21:34.270137+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a2292f-381b-78ab-8da2-53c67441b256` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T21:21:34.270137+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a2292f-4031-7049-95dc-9069508ccd39` — “approval 01a2292f-4031-7049-95dc-9069508ccd39 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:21:34.270137+00:00`.

The live contract row `01a2292f-381b-78ab-8da2-53c67441b256` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T21:21:34.270137+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2292f-4031-7049-95dc-9069508ccd39",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a2292f-4031-7049-95dc-9069508ccd39 \u2014 approved"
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
      "approval_id": "01a2292f-4031-7049-95dc-9069508ccd39",
      "approved_at": "2026-11-29T21:21:34.270137+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06d delivers the interaction connector standard: one ConnectorSpec per kind, one binding row validated by the kind's schema, one inbound route, one shared command grammar, one multicast dispatcher with a first-response close, and a tenant-admin grant matrix over a machine floor that cannot be granted. Config and credentials are Postgres rows; there are no per-connector environment variables, and the web channel carries no machine grants.",
        "compliance": "Compliance is evidenced by the slice plan's \u00a75 gate result at `99ed39f` plus the five-failure fix \u2014 clippy and fmt clean, the served lock OK, and every affected binary re-run green \u2014 and by the suites `crates/api/tests/channel_inbound.rs`, `crates/api/tests/channel_policy.rs` and `apps/server/tests/interaction_dispatch.rs`. The full workspace suite was not repeated end-to-end after the fixes; this contract records that limitation instead of claiming a full run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S06d.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the lessons, the WSJF, the demo credits, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract, so the commitments are read from the tree, the migration and the suites at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-29T21:21:30.133298+00:00",
      "id": "01a2292f-381b-78ab-8da2-53c67441b256",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06d Interaction Connector Standard (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:21:34.270137+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
