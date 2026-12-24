---
document_id: "01a2759c-9967-709e-bf15-0cab059c1581"
version: 1
title: "Compliance review — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "compliance-review"
published_at: "2026-12-14T17:48:04.282504+00:00"
---

# Compliance review — T20 Org charts, the chain of command and RACI

## Relationship

The subject of the Phase-G review is the **live T20 delivery contract** (`docs/plans/T20/delivery-contract.md`, register row T20-A7): the `architecture_contract` row with `kind=delivery_contract`, ADM phase `f`, requested through `architecture.contracts_request`, decided by the Architecture Board through `architecture.board_decide`, and approved by a distinct approver through `architecture.contracts_approve`. The live project is `development_projects` `01a249bc-6380-7de8-bf09-8367397aa880` — T20, `active`, programme stage `capability`, ADM phase G.

The Statement of Architecture Work (T20-A6) is **not** the subject: a SoAW has no compliance subject, and a review of a SoAW cannot exist. It is reviewed only as part of the artefact set. The review cannot start until the delivery contract is live and approved; a draft contract is not a subject and the gate stays closed.

## Findings

No review verdict exists. `docs/plans/T20/compliance-review.md` version 1 (authored 2026-12-07) is the frame of the record, not its substitute: it fixes the subject, the evidence set, the method, the level-determination rule and the roles. Every live field in its §3 evidence table (18 register rows T20-A0–A17) is **to record**.

The evidence set is the 18 register rows of `docs/plans/T20/artifact-register.md`, each with its live artefact id (a `documents.publish` id, an `architecture_artifact` id, or an `architecture_contract` id), the supporting contract clause and unit row, and the live status. The level determination applies only after the evidence is assembled: a clause without reproducible evidence is a finding. No finding is asserted here; no level is chosen before the evidence is in.

Determinations in the frame: T20-A3 (architecture-analysis) has no separate document unless the live category is read on its own; T20-A5 is the live T9 artefact set with its links; the `docs/architecture/t20/` manifest is present per the #1987 apply and its manifest id is to record.

## Waivers

None requested, none accepted, none implied. The review method allows a deviation exactly one of three dispositions: reject (a finding lowers the level), mitigate (a finding with an owner and follow-up), or accept through an `architecture_waiver` naming the accepting asset owner, the reason, the additional cost and risk, and the reassessment date. A waiver without an owner and a date is refused.

## Decision

The verdict is **to record**. No level — `irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant` or `non_conformant` — is determined by the markdown. The live review row and its single level are recorded once, by `architecture.reviews_record`, from a future session that assembles the evidence and gets a decision from the Board and a **distinct approver** — never the contract's requester and never the author of this frame. The preparation session prepares the evidence and the recommendation; the human signs.

The review method has five steps: subject check (read the live contract and the distinct approver); set completeness against the full mandatory artefact set (owner 2026-11-25); measurement of each contract §2.1 clause and unit §2.2 commitment against its cited evidence; a distinct approver for the review act; and one live record. A missing mandatory artefact is a refusal to review, not a lower level; a clause without reproducible evidence is a finding, and the recorded level names it. A re-review is a new row against a live contract, never a revision of the first.

What the record supports today, every live field is still absent: no contract id, no Board decision, no approval, no review row and no level. The architecture artefacts are approved in the live record (seven T20 rows), and the typed artefact set is published, but those facts satisfy the artefact-set check, not the contract-clause measurement. The compliance review therefore stays a frame until the delivery contract is recorded and approved.

The separation of duties is explicit: the programme-architect prepares the evidence; the Architecture Board decides; a distinct approver signs. The author of this frame is neither the contract requester nor the approver, and no session writes an `owner`, `approved_by` or approval row on the owner's behalf.

Determination: this category is authored as the review frame and is not a determination of "not applicable" — T20 does owe a Phase-G review. It is instead an explicit **not yet decidable** state, with the blocking condition named (a live, approved delivery contract) and the evidence set fixed (the 18 register rows T20-A0–A17).
