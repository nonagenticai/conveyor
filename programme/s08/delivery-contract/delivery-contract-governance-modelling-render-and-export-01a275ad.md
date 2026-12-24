---
document_id: "01a275ad-c196-75c7-89cb-75274cd859b0"
version: 1
title: "Delivery Contract — Governance, modelling, render and export"
project: "S08"
unit: "artefact:S08:delivery-contract:0fbb39aed49971b5"
category: "delivery-contract"
published_at: "2026-12-14T17:55:13.342864+00:00"
---

# Delivery Contract — Governance, modelling, render and export

## Commitments

The contract_field record for `commitments`, made against contract `01a22836-603a-79a0-987c-f348cc2f8e77` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22836-603a-79a0-987c-f348cc2f8e77` — titled "Delivery contract — S08 Governance and Modelling (retrospective, 2026-11-27)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the 17-check acceptance manifest, to the seven Phase A–D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's §7 records.

Its manifest of record is acceptance/programme/S08.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22836-603a-79a0-987c-f348cc2f8e77",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the 17-check acceptance manifest, to the seven Phase A\u2013D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's \u00a77 records.",
      "value": "The delivery commits to the 17-check acceptance manifest, to the seven Phase A\u2013D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's \u00a77 records."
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
      "approval_id": "01a22836-6bec-70aa-82b2-9b726b33fc4d",
      "approved_at": "2026-11-29T16:49:47.592394+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision taken by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, to the seven Phase A\u2013D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S08.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T16:49:41.733077+00:00",
      "id": "01a22836-603a-79a0-987c-f348cc2f8e77",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S08 Governance and Modelling (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:49:47.592394+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22836-603a-79a0-987c-f348cc2f8e77` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22836-603a-79a0-987c-f348cc2f8e77` — titled "Delivery contract — S08 Governance and Modelling (retrospective, 2026-11-27)", status `live`, version 2.

> Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named.

Its manifest of record is acceptance/programme/S08.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22836-603a-79a0-987c-f348cc2f8e77",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named.",
      "value": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named."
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
      "approval_id": "01a22836-6bec-70aa-82b2-9b726b33fc4d",
      "approved_at": "2026-11-29T16:49:47.592394+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision taken by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, to the seven Phase A\u2013D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S08.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T16:49:41.733077+00:00",
      "id": "01a22836-603a-79a0-987c-f348cc2f8e77",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S08 Governance and Modelling (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:49:47.592394+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22836-6bec-70aa-82b2-9b726b33fc4d` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T16:49:47.592394+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22836-603a-79a0-987c-f348cc2f8e77` — titled "Delivery contract — S08 Governance and Modelling (retrospective, 2026-11-27)", status `live`, version 2, phase `f`, project `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2` — carrying approval `01a22836-6bec-70aa-82b2-9b726b33fc4d` at `2026-11-29T16:49:47.592394+00:00`.

Its body records the approval statement:

> The Architecture Board approves the Phase A–D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision taken by an approver distinct from its requester.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-27. Its retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T16:49:47.592394+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22836-6bec-70aa-82b2-9b726b33fc4d",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22836-6bec-70aa-82b2-9b726b33fc4d \u2014 approved"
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
      "approval_id": "01a22836-6bec-70aa-82b2-9b726b33fc4d",
      "approved_at": "2026-11-29T16:49:47.592394+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision taken by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, to the seven Phase A\u2013D artefacts, to the Part A round-trip as the governance floor, to the golden render and XMI round-trip fixtures, and to the two retention producers. Each commitment is executable: the manifest names the check, and the gate binaries are the ones the slice plan's \u00a77 records.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the product is built and measured on 2026-11-08; the record set is supplied by this rework; the one manual check (Archi 5.10 XMI round-trip) is carried as an open item rather than rounded up. The level is compliant for the record set this contract governs, with the manual check named.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S08.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous 2026-11-08 commitment. Its evidence is the fresh snapshot receipt and the plan's measured completion record; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T16:49:41.733077+00:00",
      "id": "01a22836-603a-79a0-987c-f348cc2f8e77",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S08 Governance and Modelling (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:49:47.592394+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
