---
document_id: "01a275aa-ae46-7201-ae52-5d511204e522"
version: 1
title: "Delivery Contract — PM job"
project: "T3"
unit: "artefact:T3:delivery-contract:6298ba6e410221c4"
category: "delivery-contract"
published_at: "2026-12-14T17:51:08.203252+00:00"
---

# Delivery Contract — PM job

## Commitments

The live record carries no commitments field on the delivery contract body: the contract's commitment list is recorded as an explicit absence rather than a statement of commitments. The only contract record supplied for this unit is the approval row `01a2052f-5a18-7607-b2c4-a6e3f89015e6` (status `approved`), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-22T21:35:26.906579+00:00` and requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`. Because no commitments field exists on the contract body, this section does not infer or paraphrase commitments that the record does not state; the absence stands as the recorded fact, and the approved contract is known here by its approval event, which is detailed under Approval.

## Compliance method

The live record carries no compliance field on the delivery contract body: the contract's compliance method is recorded as an explicit absence rather than a statement. The only contract record supplied for this unit is the approval row `01a2052f-5a18-7607-b2c4-a6e3f89015e6` (status `approved`), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-22T21:35:26.906579+00:00` and requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`. Because no compliance field exists on the contract body, this section asserts no compliance method, test set or manifest for the contract; the absence is preserved exactly as the record states it, and no method is filled in by inference.

## Approval

The approval is recorded on row `01a2052f-5a18-7607-b2c4-a6e3f89015e6` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-22T21:35:26.906579+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The record contains no delivery contract body row for this unit beyond the approval row above, so the approval event is the whole of what the record carries for the contract; no delegate, manifest or acceptance date is stated for it here.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-22T21:35:26.906579+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2052f-5a18-7607-b2c4-a6e3f89015e6",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a2052f-5a18-7607-b2c4-a6e3f89015e6 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```
