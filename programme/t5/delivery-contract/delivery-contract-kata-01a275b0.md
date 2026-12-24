---
document_id: "01a275b0-25e2-74f2-ac86-feb6e97d12a7"
version: 1
title: "Delivery Contract — Kata"
project: "T5"
unit: "artefact:T5:delivery-contract:14545e1e976287f9"
category: "delivery-contract"
published_at: "2026-12-14T17:58:50.425338+00:00"
---

# Delivery Contract — Kata

## Commitments

The contract_field record for `commitments`, made against contract `01a22b67-286d-7550-b8bf-3c4d65666aaf` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22b67-286d-7550-b8bf-3c4d65666aaf` — titled "Delivery Contract — T5 Kata (retrospective, 2026-11-28)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store.

Its manifest of record is acceptance/programme/T5.toml — the manifest's project check now pins closed, the record's measured status; the remaining checks read the receipt's verdict rather than a claim.. The contract records its acceptance at: The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed. The contract's retrospective note reads: This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store.",
      "value": "T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store."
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
      "approval_id": "01a22b67-3466-7760-b968-26d2ce58ad70",
      "approved_at": "2026-11-30T07:41:56.362714+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed.",
        "approval": "The adoption gate inside the capability is decided by a person distinct from the kata's actor. This contract's own approval is the Architecture Board's standing delegation, published and cited by the compliance review; the tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 \u00a712's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses.",
        "manifest": "acceptance/programme/T5.toml \u2014 the manifest's project check now pins closed, the record's measured status; the remaining checks read the receipt's verdict rather than a claim.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice."
      },
      "created_at": "2026-11-30T07:41:50.351167+00:00",
      "id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T5 Kata (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:41:56.362714+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22b67-286d-7550-b8bf-3c4d65666aaf` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22b67-286d-7550-b8bf-3c4d65666aaf` — titled "Delivery Contract — T5 Kata (retrospective, 2026-11-28)", status `live`, version 2.

> Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 §12's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses.

Its manifest of record is acceptance/programme/T5.toml — the manifest's project check now pins closed, the record's measured status; the remaining checks read the receipt's verdict rather than a claim.. The contract records its acceptance at: The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed. The contract's retrospective note reads: This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 \u00a712's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses.",
      "value": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 \u00a712's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses."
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
      "approval_id": "01a22b67-3466-7760-b968-26d2ce58ad70",
      "approved_at": "2026-11-30T07:41:56.362714+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed.",
        "approval": "The adoption gate inside the capability is decided by a person distinct from the kata's actor. This contract's own approval is the Architecture Board's standing delegation, published and cited by the compliance review; the tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 \u00a712's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses.",
        "manifest": "acceptance/programme/T5.toml \u2014 the manifest's project check now pins closed, the record's measured status; the remaining checks read the receipt's verdict rather than a claim.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice."
      },
      "created_at": "2026-11-30T07:41:50.351167+00:00",
      "id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T5 Kata (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:41:56.362714+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22b67-3466-7760-b968-26d2ce58ad70` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-30T07:41:56.362714+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22b67-286d-7550-b8bf-3c4d65666aaf` — titled "Delivery Contract — T5 Kata (retrospective, 2026-11-28)", status `live`, version 2, phase `f`, project `01a1d039-0d34-73db-975e-5d178d729cef` — carrying approval `01a22b67-3466-7760-b968-26d2ce58ad70` at `2026-11-30T07:41:56.362714+00:00`.

Its body records the approval statement:

> The adoption gate inside the capability is decided by a person distinct from the kata's actor. This contract's own approval is the Architecture Board's standing delegation, published and cited by the compliance review; the tranche authorisation is the programme owner's separate act and is not claimed here.

The acceptance date it records is The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed. Its retrospective note reads: This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T07:41:56.362714+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b67-3466-7760-b968-26d2ce58ad70",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22b67-3466-7760-b968-26d2ce58ad70 \u2014 approved"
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
      "approval_id": "01a22b67-3466-7760-b968-26d2ce58ad70",
      "approved_at": "2026-11-30T07:41:56.362714+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The 2026-11-28 retrospective snapshot, taken from the replay record at schema 110 after the pack's documents and the manifest pin were committed.",
        "approval": "The adoption gate inside the capability is decided by a person distinct from the kata's actor. This contract's own approval is the Architecture Board's standing delegation, published and cited by the compliance review; the tranche authorisation is the programme owner's separate act and is not claimed here.",
        "commitments": "T5 delivers the kata loop over the built instrument: one kata row per open signature, a candidate with a recorded base version, a measurement on the held-out split, an adoption decided by a distinct human, a revert that restores the base, and a propagation whose targets each carry their own approval. The capability adds no metric and no second store.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed, and against SPEC_V2 \u00a712's T5 gate. The delivered five scenarios pass by their tests; the audit findings carried by their code units (#962, #975, #976) are recorded with #962's instrument digest delivered at `8588c1edf` (PR #978) and the other two open, and the receipt's rework check is red until they land. The Phase-G review is recorded at level compliant for the document set it assesses.",
        "manifest": "acceptance/programme/T5.toml \u2014 the manifest's project check now pins closed, the record's measured status; the remaining checks read the receipt's verdict rather than a claim.",
        "retrospective": "This contract is authored after delivery. It records the commitments the shipped capability meets, the compliance method the receipt applies, and the open findings the record already carries; it does not re-open the delivered slice."
      },
      "created_at": "2026-11-30T07:41:50.351167+00:00",
      "id": "01a22b67-286d-7550-b8bf-3c4d65666aaf",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T5 Kata (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T07:41:56.362714+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
