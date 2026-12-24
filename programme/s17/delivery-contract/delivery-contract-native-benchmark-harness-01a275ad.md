---
document_id: "01a275ad-c88d-7591-8af1-8cc9953cfdda"
version: 1
title: "Delivery Contract — Native benchmark harness"
project: "S17"
unit: "artefact:S17:delivery-contract:be7a5dde7b550a5a"
category: "delivery-contract"
published_at: "2026-12-14T17:55:27.786455+00:00"
---

# Delivery Contract — Native benchmark harness

## Commitments

The contract_field record for `commitments`, made against contract `01a22841-8985-7260-ab74-ab520f895da2` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22841-8985-7260-ab74-ab520f895da2` — titled "Delivery contract — S17 Native Benchmark Harness (retrospective, 2026-11-27)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the 15-check acceptance manifest, the seven Phase A–D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's §7 records.

Its manifest of record is acceptance/programme/S17.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's \u00a77 records.",
      "value": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's \u00a77 records."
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
      "approval_id": "01a22841-9522-7a23-abf0-5a64154e356b",
      "approved_at": "2026-11-29T17:01:58.990421+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:01:53.205861+00:00",
      "id": "01a22841-8985-7260-ab74-ab520f895da2",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S17 Native Benchmark Harness (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:01:58.990421+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22841-8985-7260-ab74-ab520f895da2` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22841-8985-7260-ab74-ab520f895da2` — titled "Delivery contract — S17 Native Benchmark Harness (retrospective, 2026-11-27)", status `live`, version 2.

> Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure.

Its manifest of record is acceptance/programme/S17.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22841-8985-7260-ab74-ab520f895da2",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure.",
      "value": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure."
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
      "approval_id": "01a22841-9522-7a23-abf0-5a64154e356b",
      "approved_at": "2026-11-29T17:01:58.990421+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:01:53.205861+00:00",
      "id": "01a22841-8985-7260-ab74-ab520f895da2",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S17 Native Benchmark Harness (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:01:58.990421+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22841-9522-7a23-abf0-5a64154e356b` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T17:01:58.990421+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22841-8985-7260-ab74-ab520f895da2` — titled "Delivery contract — S17 Native Benchmark Harness (retrospective, 2026-11-27)", status `live`, version 2, phase `f`, project `01a1d039-0d30-794f-bd53-c72986b18e60` — carrying approval `01a22841-9522-7a23-abf0-5a64154e356b` at `2026-11-29T17:01:58.990421+00:00`.

Its body records the approval statement:

> The Architecture Board approves the Phase A–D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-27. Its retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:01:58.990421+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22841-9522-7a23-abf0-5a64154e356b",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22841-9522-7a23-abf0-5a64154e356b \u2014 approved"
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
      "approval_id": "01a22841-9522-7a23-abf0-5a64154e356b",
      "approved_at": "2026-11-29T17:01:58.990421+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the banked parity oracle (555/555), the two control gates (gold 50/50, empty 0/50), the golden eval scripts, the exact McNemar, RLS on the four tables, the fail-closed sandbox and the live compute-1 lifecycle. Each commitment is executable: the manifest names the check and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-09, the live sandbox ran on compute-1 on 2026-11-22, and the record set is supplied by this rework. The `v1-s17-1` finding is resolved by the merged test and its recorded run, not by prose. S17 stays active; its manifest expects active, and the tranche review decides the closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-09 commitment. Its evidence is the fresh snapshot receipt and the measured S17-CORE record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:01:53.205861+00:00",
      "id": "01a22841-8985-7260-ab74-ab520f895da2",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S17 Native Benchmark Harness (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:01:58.990421+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
