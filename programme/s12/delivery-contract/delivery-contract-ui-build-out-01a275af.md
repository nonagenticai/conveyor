---
document_id: "01a275af-9d20-7257-8808-aa7a5e401401"
version: 1
title: "Delivery Contract — UI build-out"
project: "S12"
unit: "artefact:S12:delivery-contract:f9741b08e5c8b827"
category: "delivery-contract"
published_at: "2026-12-14T17:59:17.640795+00:00"
---

# Delivery Contract — UI build-out

## Commitments

The contract_field record for `commitments`, made against contract `01a22b5a-934e-7e56-b818-034eb537bd5d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22b5a-934e-7e56-b818-034eb537bd5d` — titled "Delivery Contract — S12 UI Build-out (retrospective, 2026-11-28)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event.

Its manifest of record is acceptance/programme/S12.toml — the project check carries no status pin; the close path is decided by the closure content this pack carries, and the closure gate is the factory's step 11.. The contract records its acceptance at: The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed. The contract's retrospective note reads: This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event.",
      "value": "S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event."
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
      "approval_id": "01a22b5a-9ef8-7a70-815a-388a87d82ced",
      "approved_at": "2026-11-30T07:28:11.766374+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed.",
        "approval": "This contract's approval is the Architecture Board's standing delegation; the factory records it and the Phase-G review cites it. The tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11.",
        "manifest": "acceptance/programme/S12.toml \u2014 the project check carries no status pin; the close path is decided by the closure content this pack carries, and the closure gate is the factory's step 11.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens."
      },
      "created_at": "2026-11-30T07:28:05.721555+00:00",
      "id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S12 UI Build-out (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:28:11.766374+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22b5a-934e-7e56-b818-034eb537bd5d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22b5a-934e-7e56-b818-034eb537bd5d` — titled "Delivery Contract — S12 UI Build-out (retrospective, 2026-11-28)", status `live`, version 2.

> Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11.

Its manifest of record is acceptance/programme/S12.toml — the project check carries no status pin; the close path is decided by the closure content this pack carries, and the closure gate is the factory's step 11.. The contract records its acceptance at: The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed. The contract's retrospective note reads: This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11.",
      "value": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11."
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
      "approval_id": "01a22b5a-9ef8-7a70-815a-388a87d82ced",
      "approved_at": "2026-11-30T07:28:11.766374+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed.",
        "approval": "This contract's approval is the Architecture Board's standing delegation; the factory records it and the Phase-G review cites it. The tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11.",
        "manifest": "acceptance/programme/S12.toml \u2014 the project check carries no status pin; the close path is decided by the closure content this pack carries, and the closure gate is the factory's step 11.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens."
      },
      "created_at": "2026-11-30T07:28:05.721555+00:00",
      "id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S12 UI Build-out (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:28:11.766374+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22b5a-9ef8-7a70-815a-388a87d82ced` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-30T07:28:11.766374+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22b5a-934e-7e56-b818-034eb537bd5d` — titled "Delivery Contract — S12 UI Build-out (retrospective, 2026-11-28)", status `live`, version 2, phase `f`, project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` — carrying approval `01a22b5a-9ef8-7a70-815a-388a87d82ced` at `2026-11-30T07:28:11.766374+00:00`.

Its body records the approval statement:

> This contract's approval is the Architecture Board's standing delegation; the factory records it and the Phase-G review cites it. The tranche authorisation is the programme owner's separate act and is not claimed here.

The acceptance date it records is The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed. Its retrospective note reads: This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T07:28:11.766374+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b5a-9ef8-7a70-815a-388a87d82ced",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22b5a-9ef8-7a70-815a-388a87d82ced \u2014 approved"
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
      "approval_id": "01a22b5a-9ef8-7a70-815a-388a87d82ced",
      "approved_at": "2026-11-30T07:28:11.766374+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents were committed.",
        "approval": "This contract's approval is the Architecture Board's standing delegation; the factory records it and the Phase-G review cites it. The tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "S12 delivers the web app for the 22 declared screen rows: routes with their screen modules, one action client over the served registry, SSE subscriptions for the aggregates that publish them, and a Playwright suite that runs the real binary against a seeded database. The app owns no table, action or event.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and against the S12 gate. The coverage half is met (the signed parity contract with its native map), and the state half is met at `9ef678e0f` by #965's repair: every screen spec asserts its empty, error or refusal and happy states, and screen 16 has its dedicated spec. This pack therefore carries the closure and its review; the receipt's closure packages clear at the factory's steps 3, 8 and 11.",
        "manifest": "acceptance/programme/S12.toml \u2014 the project check carries no status pin; the close path is decided by the closure content this pack carries, and the closure gate is the factory's step 11.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped app meets, the compliance method the receipt applies, and the measured gate; it does not re-open the delivered screens."
      },
      "created_at": "2026-11-30T07:28:05.721555+00:00",
      "id": "01a22b5a-934e-7e56-b818-034eb537bd5d",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S12 UI Build-out (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:28:11.766374+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
