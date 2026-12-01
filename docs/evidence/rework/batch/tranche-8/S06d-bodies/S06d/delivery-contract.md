# Delivery Contract — Interaction connector standard — web, Telegram, MCP first

## Commitments

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
