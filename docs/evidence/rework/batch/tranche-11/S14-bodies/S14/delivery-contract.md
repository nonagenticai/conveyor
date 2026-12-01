# Delivery Contract — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

## Commitments

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b9c-25f5-710b-82e2-cc80f4fa6f84",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the six requirements the Requirements Catalog states \u2014 repository and CI, runtime, identity and ingress, native parity, decommission by object absence, and a rehearsed rollback \u2014 and to the boundary the Statement of Architecture Work draws: no data migration, no re-pointed legacy host, one identity realm.",
      "value": "The delivery commits to the six requirements the Requirements Catalog states \u2014 repository and CI, runtime, identity and ingress, native parity, decommission by object absence, and a rehearsed rollback \u2014 and to the boundary the Statement of Architecture Work draws: no data migration, no re-pointed legacy host, one identity realm."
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
      "approval_id": "01a22b9c-3198-715f-a6c9-fa6eec1cfaf5",
      "approved_at": "2026-11-30T08:39:48.888101+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the native harness at the executed cutover plus this rework's receipt at the pinned snapshot; the plan's \u00a77 gate names every check and its surviving evidence.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision, with the SRO's accountability recorded; the Phase-G review is a separate record, and the closure decision is not claimed while #29 is open.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 repository and CI, runtime, identity and ingress, native parity, decommission by object absence, and a rehearsed rollback \u2014 and to the boundary the Statement of Architecture Work draws: no data migration, no re-pointed legacy host, one identity realm.",
        "compliance": "Compliance is measured, not asserted: `scripts/acceptance.py` runs the native harness, `scripts/check-parity.py --require-native` decides the parity gate, `/health` and the andon pair are the live probes, and the object-absence reads decide the decommission. The Phase-G review records the level and names the gaps it does not discharge.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S14.toml",
        "retrospective": "Authored at tranche 11 from the executed cutover. The R0\u2013R7 receipt files are recorded as requirements, not receipts, because they were never committed and the systems they rehearsed are decommissioned."
      },
      "created_at": "2026-11-30T08:39:43.132721+00:00",
      "id": "01a22b9c-25f5-710b-82e2-cc80f4fa6f84",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S14 Cutover (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:39:48.888101+00:00",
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
      "contract_id": "01a22b9c-25f5-710b-82e2-cc80f4fa6f84",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is measured, not asserted: `scripts/acceptance.py` runs the native harness, `scripts/check-parity.py --require-native` decides the parity gate, `/health` and the andon pair are the live probes, and the object-absence reads decide the decommission. The Phase-G review records the level and names the gaps it does not discharge.",
      "value": "Compliance is measured, not asserted: `scripts/acceptance.py` runs the native harness, `scripts/check-parity.py --require-native` decides the parity gate, `/health` and the andon pair are the live probes, and the object-absence reads decide the decommission. The Phase-G review records the level and names the gaps it does not discharge."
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
      "approval_id": "01a22b9c-3198-715f-a6c9-fa6eec1cfaf5",
      "approved_at": "2026-11-30T08:39:48.888101+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the native harness at the executed cutover plus this rework's receipt at the pinned snapshot; the plan's \u00a77 gate names every check and its surviving evidence.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision, with the SRO's accountability recorded; the Phase-G review is a separate record, and the closure decision is not claimed while #29 is open.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 repository and CI, runtime, identity and ingress, native parity, decommission by object absence, and a rehearsed rollback \u2014 and to the boundary the Statement of Architecture Work draws: no data migration, no re-pointed legacy host, one identity realm.",
        "compliance": "Compliance is measured, not asserted: `scripts/acceptance.py` runs the native harness, `scripts/check-parity.py --require-native` decides the parity gate, `/health` and the andon pair are the live probes, and the object-absence reads decide the decommission. The Phase-G review records the level and names the gaps it does not discharge.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S14.toml",
        "retrospective": "Authored at tranche 11 from the executed cutover. The R0\u2013R7 receipt files are recorded as requirements, not receipts, because they were never committed and the systems they rehearsed are decommissioned."
      },
      "created_at": "2026-11-30T08:39:43.132721+00:00",
      "id": "01a22b9c-25f5-710b-82e2-cc80f4fa6f84",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S14 Cutover (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:39:48.888101+00:00",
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
      "approved_at": "2026-11-30T08:39:48.888101+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b9c-3198-715f-a6c9-fa6eec1cfaf5",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22b9c-3198-715f-a6c9-fa6eec1cfaf5 \u2014 approved"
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
      "approval_id": "01a22b9c-3198-715f-a6c9-fa6eec1cfaf5",
      "approved_at": "2026-11-30T08:39:48.888101+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the native harness at the executed cutover plus this rework's receipt at the pinned snapshot; the plan's \u00a77 gate names every check and its surviving evidence.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision, with the SRO's accountability recorded; the Phase-G review is a separate record, and the closure decision is not claimed while #29 is open.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 repository and CI, runtime, identity and ingress, native parity, decommission by object absence, and a rehearsed rollback \u2014 and to the boundary the Statement of Architecture Work draws: no data migration, no re-pointed legacy host, one identity realm.",
        "compliance": "Compliance is measured, not asserted: `scripts/acceptance.py` runs the native harness, `scripts/check-parity.py --require-native` decides the parity gate, `/health` and the andon pair are the live probes, and the object-absence reads decide the decommission. The Phase-G review records the level and names the gaps it does not discharge.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S14.toml",
        "retrospective": "Authored at tranche 11 from the executed cutover. The R0\u2013R7 receipt files are recorded as requirements, not receipts, because they were never committed and the systems they rehearsed are decommissioned."
      },
      "created_at": "2026-11-30T08:39:43.132721+00:00",
      "id": "01a22b9c-25f5-710b-82e2-cc80f4fa6f84",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S14 Cutover (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:39:48.888101+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
