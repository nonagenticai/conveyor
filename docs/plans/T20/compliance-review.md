---
document: T20/compliance-review
version: 1
status: draft
project: T20
category: compliance-review
phase: G
plateau: capability
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-07
artifact_kind: compliance-review
---

# T20 — Org charts, the chain of command and RACI: Phase-G compliance review

> Draft version 1, authored 2026-12-07. **No review verdict exists yet.** This file is the frame of
> the record that will be conducted at T20's closure: it fixes the subject, the evidence set, the
> method, the level-determination rule and the roles. The live review row and its single level are
> recorded by the future session that runs `architecture.reviews_record`, on the Board's decision,
> by an actor distinct from the contract's requester and from this author. Nothing in this document
> claims a level, a waiver, an approval or an approver.

## 1. Subject

The subject of the Phase-G compliance review is the **live T20 delivery contract** (register
T20-A7, `docs/plans/T20/delivery-contract.md`): the `architecture_contract` row with
`kind=delivery_contract`, ADM phase `f`, requested via `architecture.contracts_request`, decided by
the Architecture Board via `architecture.board_decide` and approved by a distinct approver via
`architecture.contracts_approve`. The live contract id, the Board decision id and the approval id
are **to record** — the markdown asserts none of them.

- **Not the subject:** the T20 Statement of Architecture Work (T20-A6). A SoAW has no compliance
  subject; a review of a SoAW cannot exist (programme-architect rulebook, refusals). The SoAW is
  reviewed as part of the artefact set in §3, never as the object of the level.
- **Live project:** `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880` — T20,
  `active`, programme stage `capability`, ADM phase G.
- **Artefact profile:** the full mandatory set per owner decision 2026-11-25 — no minimal
  contract-plus-Phase-G profile. A phase missing a mandatory artefact is a refusal, not a finding.
- **Precondition:** the review cannot start until the delivery contract is live and approved. A
  draft contract is not a subject; the gate stays closed until the record exists.

## 2. Evidence to assemble

The evidence set is the **18 register rows** of `docs/plans/T20/artifact-register.md`
(T20-A0–A17) with their live artefact ids, plus the per-clause measurements from the delivery
contract §2.3. For each row the delivery session records:

- the live artefact id (a `documents.publish` output id, an `architecture_artifact` id, or an
  `architecture_contract` id), read back — never inferred from the file existing;
- the published document where the artefact is document-backed, and the entries/links where it is
  a typed artefact (T20-A5);
- the contract-§2.1 clause and unit §2.2 rows each piece of evidence supports, from
  `docs/plans/T20/evidence.md` (T20-A1) and the units' DoD;
- the Board decision and approval ids for T20-A6 and T20-A7;
- the live status of each row: a row that is approved is read from the live record, never marked
  published because the markdown exists.

The register's delivery notes apply unchanged: T20-A3 (architecture-analysis) has no separate
document unless the live category is read on its own, in which case the delivery session splits it
and records the determination; T20-A5 is the live T9 artefact set with its links, the
`docs/architecture/t20/manifest.json` (`model-artefacts/v1`, `project_key` T20, `project_id`
`01a249bc-6380-7de8-bf09-8367397aa880`) and the seven live approved rows recorded in
`docs/plans/T20/architecture-design.md:85-94`.

## 3. Evidence table — skeleton

One row per register artefact. The register's 17 expected outputs are T20-A0–A16; the declared
closure output is T20-A17 (register order). Every live field is **to record**.

| Artefact | Live id | Phase / plateau | Status | Evidence ref |
|---|---|---|---|---|
| T20-A0 Project brief | to record | Preliminary / definition | to record | to record |
| T20-A1 Evidence | to record | G / capability | to record | to record |
| T20-A2 Inception analysis | to record | Preliminary / definition | to record | to record |
| T20-A3 Architecture analysis (PSA) | to record | A / PSA | to record | to record |
| T20-A4 Architecture design (PSA + HLD) | to record | A–F / PSA + HLD | to record | to record |
| T20-A5 Typed architecture artefacts (T9 rows + links) | to record | A–D / PSA + HLD | to record | to record |
| T20-A6 Statement of Architecture Work | to record | A / PSA | to record | to record |
| T20-A7 Delivery contract | to record | F / HLD | to record | to record |
| T20-A8 Phase-G compliance review (this record) | to record | G / capability | to record | to record |
| T20-A9 Project WBS | to record | Preliminary / definition | to record | to record |
| T20-A10 Project baseline | to record | Preliminary / definition | to record | to record |
| T20-A11 Project registers | to record | Preliminary / definition | to record | to record |
| T20-A12 Change control | to record | Preliminary / definition | to record | to record |
| T20-A13 User stories | to record | G / capability | to record | to record |
| T20-A14 Acceptance criteria | to record | G / capability | to record | to record |
| T20-A15 Definition of Ready | to record | G / capability | to record | to record |
| T20-A16 Definition of Done | to record | G / capability | to record | to record |
| T20-A17 Closure review (closure output) | to record | G / capability | to record | to record |

A missing owner, reviewer, review date or document is refused at the review; an approved artefact
is superseded, never edited in place.

## 4. Review method

The method is the programme-architect rulebook (`.claude/skills/programme-architect/SKILL.md`) and
T9 §4.3–§4.5; the delivery contract's §4 restates it for T20.

1. **Subject check.** Read the live contract back with `architecture.contracts_get`; confirm
   `kind=delivery_contract`, the approved body, the Board decision (`architecture.board_get`) and
   an approver distinct from the requester. A draft, absent, superseded or SoAW-only subject stops
   the review.
2. **Set completeness.** Walk the §3 table against the full mandatory set (owner 2026-11-25). A
   missing mandatory artefact is a refusal to review, not a low level.
3. **Measurement.** Check each §2.1 clause and each unit §2.2 commitment of the live contract
   against its cited evidence — the unit's merged PR, the per-scenario DoD rows, the migration
   read-backs, the HTTP refusals, the Playwright results, the live reads T20 requires. A clause
   without reproducible evidence is a finding, and the finding is named in the review.
4. **Distinct approver.** The review act and its approval are performed by roles other than the
   contract's requester and this document's author; the reviewer never approves their own review.
5. **Record.** The verdict is recorded once, live, by `architecture.reviews_record`, with exactly
   one level, its findings and its evidence refs. The record is the live
   `architecture_compliance_review` row; this markdown is its frame, not its substitute.

## 5. Level determination

Exactly one level, from the closed set: `irrelevant`, `consistent`, `compliant`, `conformant`,
`fully_conformant`, `non_conformant`. A second level on the same review is refused — a re-review
is a new row against a live contract, never a revision of the first.

- The level is the one the assembled evidence supports against the live contract's clauses; it is
  never read from the existence of documents, and never chosen before the evidence is in.
- A clause with a named finding lowers the level, and the finding is recorded with its evidence
  ref; the review names what prevented a higher level.
- A deviation is handled by exactly one of three dispositions: **reject** (the deviation stands as
  a finding and the level reflects it), **mitigate** (a finding with an owner and a follow-up), or
  **accept through `architecture_waiver`**. A waiver names the accepting asset owner, the reason,
  the additional cost and risk, and the reassessment date; without an owner and a date there is no
  waiver. No waiver is proposed, accepted or implied by this document.
- The requester never approves the contract and the author never records the level on the owner's
  behalf: the session prepares the evidence and the recommendation; the Board and a distinct
  approver decide.

## 6. What this document does not decide

- **No verdict.** No level is determined here; every verdict field is to record. The live
  `architecture.reviews_record` act, approved by a distinct actor, belongs to a future session.
- **No waiver.** None is requested, none is accepted, and no owner or reassessment date is named.
- **No approval.** No Board decision, approval, signature or approver identity is claimed; the
  sign-off block below is roles and status only.

## 7. Sign-off

Roles only; every decision is **to record**.

| Role | Act | Decision | Date |
|---|---|---|---|
| programme-architect (preparer) | assembles the §3 evidence set and the recommendation; never signs | to record | to record |
| Architecture Board (reviewer) | reviews the artefact set and the contract's evidence; determines the single level | to record | to record |
| distinct approver (not the requester, not the author) | performs/approves the live `architecture.reviews_record` act | to record | to record |
| programme-manager (closure owner) | receives the recorded verdict for the closure review (T20-A17) | to record | to record |

## 8. Links

- Register: `docs/plans/T20/artifact-register.md` (T20-A8; evidence set T20-A0–A17)
- Subject: `docs/plans/T20/delivery-contract.md` (T20-A7) — live contract, Board decision and
  approval to record
- Evidence: `docs/plans/T20/evidence.md` (T20-A1, authored; results to record); the units' DoD in
  `docs/plans/T20/bdd-pack.md` (T20-A13–A16, authored; DoD results to record)
- Statement of Architecture Work: `docs/plans/T20/statement-of-architecture-work.md` (T20-A6,
  reviewed in the set; not the subject)
- Rulebook: `.claude/skills/programme-architect/SKILL.md`; T9
  `docs/plans/T9-architecture-capability.md` §4.3–§4.5; #395
- Spec: `docs/SPEC_V2.md` §4.7, §12 T20, §15.1 D70–D76
- Owner direction: issue #1070 (2026-11-30); full mandatory artefact set (2026-11-25)
- Closure review: `docs/plans/T20/closure-review.md` (T20-A17, authored; verdict to record)
