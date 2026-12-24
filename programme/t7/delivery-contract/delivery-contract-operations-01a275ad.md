---
document_id: "01a275ad-f401-7263-851c-f08d68579372"
version: 1
title: "Delivery Contract — Operations"
project: "T7"
unit: "artefact:T7:delivery-contract:fb48b896c6ed1e7a"
category: "delivery-contract"
published_at: "2026-12-14T17:56:20.192668+00:00"
---

# Delivery Contract — Operations

## Commitments

The contract_field record for `commitments`, made against contract `01a22852-1a8b-7bea-bb96-8e50b09b81da` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22852-1a8b-7bea-bb96-8e50b09b81da` — titled "Delivery contract — T7 Operations (retrospective, 2026-11-27)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the 17-check acceptance manifest, the seven Phase A–D artefacts, the executed 31-test operations suite, the §6.5 gate (approval + dry run + dual control) and the §9.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test.

Its manifest of record is acceptance/programme/T7.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the 17-check acceptance manifest, the seven Phase A\u2013D artefacts, the executed 31-test operations suite, the \u00a76.5 gate (approval + dry run + dual control) and the \u00a79.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test.",
      "value": "The delivery commits to the 17-check acceptance manifest, the seven Phase A\u2013D artefacts, the executed 31-test operations suite, the \u00a76.5 gate (approval + dry run + dual control) and the \u00a79.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test."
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
      "approval_id": "01a22852-2648-72bd-926b-3d101380e8e4",
      "approved_at": "2026-11-29T17:20:04.75929+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, the seven Phase A\u2013D artefacts, the executed 31-test operations suite, the \u00a76.5 gate (approval + dry run + dual control) and the \u00a79.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:19:58.902105+00:00",
      "id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T7 Operations (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:20:04.75929+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22852-1a8b-7bea-bb96-8e50b09b81da` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22852-1a8b-7bea-bb96-8e50b09b81da` — titled "Delivery contract — T7 Operations (retrospective, 2026-11-27)", status `live`, version 2.

> Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs.

Its manifest of record is acceptance/programme/T7.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs.",
      "value": "Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs."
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
      "approval_id": "01a22852-2648-72bd-926b-3d101380e8e4",
      "approved_at": "2026-11-29T17:20:04.75929+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, the seven Phase A\u2013D artefacts, the executed 31-test operations suite, the \u00a76.5 gate (approval + dry run + dual control) and the \u00a79.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:19:58.902105+00:00",
      "id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T7 Operations (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:20:04.75929+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22852-2648-72bd-926b-3d101380e8e4` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T17:20:04.75929+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22852-1a8b-7bea-bb96-8e50b09b81da` — titled "Delivery contract — T7 Operations (retrospective, 2026-11-27)", status `live`, version 2, phase `f`, project `01a1d039-0d34-7f89-a0be-f3de3c9f540e` — carrying approval `01a22852-2648-72bd-926b-3d101380e8e4` at `2026-11-29T17:20:04.75929+00:00`.

Its body records the approval statement:

> The Architecture Board approves the Phase A–D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision by an approver distinct from its requester.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-27. Its retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:20:04.75929+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22852-2648-72bd-926b-3d101380e8e4",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22852-2648-72bd-926b-3d101380e8e4 \u2014 approved"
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
      "approval_id": "01a22852-2648-72bd-926b-3d101380e8e4",
      "approved_at": "2026-11-29T17:20:04.75929+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder. The closure gate is a separate decision by an approver distinct from its requester.",
        "commitments": "The delivery commits to the 17-check acceptance manifest, the seven Phase A\u2013D artefacts, the executed 31-test operations suite, the \u00a76.5 gate (approval + dry run + dual control) and the \u00a79.2 postmortem/kata loop. Each commitment is executable: the manifest names the check and the suite maps each spec clause to a named test.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the delivery landed through PR #438 and the /operations console through #434; the executed suite is recorded in T7-acceptance.md; the two P1 findings v1-w1b-4 and v1-w3a-5 are fixed at ca155fada with named tests; the live cluster proof is carried as a deploy-bound open item, not as a run. The level is compliant for the record set this contract governs.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T7.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt, the executed suite and the two fixes; where the record and the plan differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:19:58.902105+00:00",
      "id": "01a22852-1a8b-7bea-bb96-8e50b09b81da",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T7 Operations (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:20:04.75929+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
