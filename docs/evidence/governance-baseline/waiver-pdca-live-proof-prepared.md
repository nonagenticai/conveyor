---
document: evidence/governance-baseline/waiver-pdca-live-proof-prepared
version: 2
status: executed
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
live_readback: 2026-12-29
rationale: live-proof record for the waiver/PDCA review calendar and the live waiver cycle (conveyor#3153 P3) executed on 2026-12-29 on the M2 delivery contract; read back with architecture.reviews_get, architecture.waivers_list and governance.dashboard — review 01a2c1cb-8cbe-7880-bc06-7a7a6025ac60, waiver 01a2c1cb-9f0e-74bb-8364-75ab8fa9caad closed v3, calendar 01a2c1cb-9f46-7610-80d2-ddb4c49a081a completed v4.
---

# Waiver PDCA review calendar and live waiver cycle — live evidence (executed 2026-12-29)

**Status: executed — live read-back 2026-12-29.** The waiver/PDCA cycle for conveyor#3153 Part
P3 was executed on the live record on 2026-12-29 on the M2 delivery contract
`01a26100-44bd-70f7-bd43-3d1701600ed8` (project `01a260f9-567f-7bf9-a803-d62df315f434`):
compliance review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (level `non_conformant`, reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad`
(active v1 → renewed v2 → closed v3, `closed_by` `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
`closed_at` 2026-12-29T12:34:45Z) and review calendar row
`01a2c1cb-9f46-7610-80d2-ddb4c49a081a` (stages `plan` → `do` → `check` → `act`, status
`completed`, version 4). `governance.dashboard` serves the `waiver_reassessment` commitment
completed and waivers `{total: 1, closed: 1}`. The preparation of 2026-12-21 is kept as a dated
record in §2–§4.

**Requester and decider identities (live read-back 2026-12-29; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/identities.json`).** The delivery contract `01a26100-…` was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (live 2026-12-10) — different identities. The review `01a2c1cb-8cbe-…` has `reviewed_by` `01a1e8a7-…` (reviewer distinct from the contract requester) and was recorded by the same identity `01a1e8a7-…`: the review act was requested and recorded by the reviewer, so it is not an independent approval. The waiver `01a2c1cb-9f0e-…` has `owner_user_id` `01a1cf1e-…` and was renewed and closed by `01a1cf1e-…` (`closed_by`); the calendar row carries `owner_user_id` `01a1cf1e-…` and `reviewer_user_id` `01a1e8a7-…` — the owner is distinct from the reviewer, but the owner requested, renewed and closed the waiver: not dual control.

| Field | Value |
|---|---|
| Stored calendar | `architecture_review_calendar` (`migrations/0280_waiver_review_calendar.sql`): tenant-scoped (ENABLE + FORCE RLS, tenant policy), one row per waiver, `next_review_at`, `pdca_stage` CHECK `plan | do | check | act`, `cadence`, `owner_user_id`, `reviewer_user_id`, `status`, `version`, timestamps |
| Lifecycle wiring | `architecture.reviews_waive` → `waive_tx` records stage `plan` (scheduled) and advances to `do` (active) at the reassessment date; `architecture.waivers_renew` → `renew_waiver_tx` advances stage `check` with the new date; `architecture.waivers_close` → `close_waiver_tx` advances stage `act` and status `completed`; the lifecycle events store stages `plan`, `do`, `check`, `act` in order |
| Tenant read | `list_review_calendar_tx` (tenant-scoped, optional project/programme scope) and `governance.dashboard` commitments (existing `CommitmentOut` shape; kind `waiver_reassessment`, subject_kind `review_calendar`, title carries the PDCA stage; completed rows remain readable with status `completed`) |
| Actions | `architecture.reviews_record`, `architecture.reviews_waive`, `architecture.waivers_renew`, `architecture.waivers_close`, `architecture.waivers_list`, `governance.dashboard` (no new action name) |
| Local proof | `bash scripts/ci/tests/governance_followup.sh GOVP.3` (static: committed source, docs and tests only) |
| Source tests | `crates/actions/tests/governance_waiver.rs::waiver_renew_and_close_lifecycle_with_evidence` (all three actions, stored stages plan→do→check→act in the calendar row and lifecycle events, dashboard read-back including the completed row, tenant scope, stage CHECK) |
| Trigger | conveyor#3153 Part P3 (`docs/plans/architecture/preliminary/governance-baseline.md` §4, §7) |

## 1. Seats and roles

| Seat / role | Who acts | Rule |
|---|---|---|
| Contract requester | the principal that requested the delivery contract | cannot be the acting waiver requester (`409 requester_is_waiver_owner`); may be named the accepting `owner_user_id` (the owner rule is distinctness from the reviewer, not the requester) |
| Reviewer | the principal that records the compliance review | cannot waive their own finding and cannot be named the accepting owner; the reviewer who granted the waiver cannot close it |
| Accepting asset owner | the `owner_user_id` named on `architecture.reviews_waive` | renews and closes the waiver; owner distinct from the reviewer; the waiving actor is not the requester, while the requester may be the owner |
| Architecture Board | owner/Board-signed through the governed path | approves a high or unknown risk waiver through `architecture.board_decide` about the compliance review (`subject_kind: "compliance_review"`) before the waiver exists |
| Programme architect session | invokes the action sequence under the session bearer | records measured read-backs; the live acts were owner-authorised on 2026-12-29 |

## 2. Live call sequence (executed 2026-12-29)

1. **Record the compliance review** — `architecture.reviews_record` on the live delivery contract
   `01a26100-44bd-70f7-bd43-3d1701600ed8` with level `non_conformant`, a finding naming the
   deviation and `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`. Recorded review
   `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`,
   reviewed_at 2026-12-29T12:34:31Z, version 1).
2. **Waive the deviation (Plan → Do)** — `architecture.reviews_waive` with `review_id`
   `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60`, accepting `owner_user_id`
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (distinct from the reviewer), reason, cost impact,
   risk impact `medium` and reassessment date 2027-03-31. Recorded waiver
   `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` status `active`, version 1; the calendar row
   `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` recorded at `plan` (`scheduled`) and advanced to
   `pdca_stage: "do"`; the lifecycle events carry `architecture_waiver.planned` (`plan`) then
   `architecture_waiver.granted` (`do`).
3. **Read the waiver and calendar (Check)** — `architecture.waivers_list` returned the active
   waiver; the tenant-scoped calendar read returned the row at stage `do`.
4. **Renew at reassessment (Check)** — `architecture.waivers_renew` with reassessment date
   2027-06-30. Recorded waiver version 2 (`active`, reassessment_at 2027-06-30T00:00:00Z); the
   calendar row advanced to `pdca_stage: "check"` with the new date; the lifecycle event
   `architecture_waiver.renewed` carries `check`.
5. **Close with evidence (Act)** — `architecture.waivers_close` by the accepting owner (not the
   granting reviewer) with `closure_evidence` naming the removal or acceptance of the deviation.
   Recorded waiver status `closed`, version 3, `closure_evidence`, `closed_by`
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, `closed_at` 2026-12-29T12:34:45Z; the calendar row
   advanced to `pdca_stage: "act"`, `status: "completed"`, version 4; the lifecycle event
   `architecture_waiver.closed` carries `act`; the completed row stays readable on the
   dashboard commitments with status `completed` and title ending `[act]`.
6. **Read back** — `architecture.waivers_list` returns the closed row; `governance.dashboard`
   shows the `waiver_reassessment` commitment completed (subject_id
   `01a2c1cb-9f46-7610-80d2-ddb4c49a081a`, subject_kind `review_calendar`, due_on 2027-06-30)
   and waivers `{total: 1, closed: 1, active: 0, expired: 0, expiring: 0}`.

## 3. Measured receipts

| Step | Measured response / row |
|---|---|
| `architecture.reviews_record` | review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60`, level `non_conformant`, version 1 |
| `architecture.reviews_waive` | waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad`, status `active`, version 1; calendar `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` `plan` then `pdca_stage: "do"` |
| `architecture.waivers_renew` | waiver status `active`, version 2, reassessment_at 2027-06-30T00:00:00Z; calendar `pdca_stage: "check"` |
| `architecture.waivers_close` | waiver status `closed`, version 3, `closure_evidence`, `closed_by` `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, `closed_at` 2026-12-29T12:34:45Z; calendar `pdca_stage: "act"`, `status: "completed"`, version 4 |
| `governance.dashboard` | `waiver_reassessment` commitment completed (`subject_kind: "review_calendar"`, title ends `[act]`); waivers `{total: 1, closed: 1}` |
| `architecture.waivers_list` | the waiver row with its closed state and evidence |

The calendar events read back in order: `architecture_waiver.planned` (`plan`),
`architecture_waiver.granted` (`do`), `architecture_waiver.renewed` (`check`),
`architecture_waiver.closed` (`act`).

## 4. Status and what is claimed

- **Executed 2026-12-29 (live read-back 2026-12-29).** The waiver cycle ran on the M2 delivery
  contract: review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (`non_conformant`), waiver
  `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` (active v1 → renewed v2 → closed v3, closed_by
  `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, closed_at 2026-12-29T12:34:45Z) and calendar row
  `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` (stages `plan` → `do` → `check` → `act`, status
  `completed`, version 4).
- **Historical preparation record (2026-12-21).** At preparation time this evidence recorded no
  live waiver grant, renewal or closure and no live calendar row; the route and expected
  receipts above were prepared then and executed on 2026-12-29 (owner-authorised).
- **Claims rows are PROVEN.** `docs/evidence/claims.json` marks
  `architecture.waivers_close` and `architecture.waivers_renew` PROVEN with write-run receipts
  (run 51771646340, revision `9881ea20ab0057c52ea82ca6874d13d18b2c3a61`, 2026-12-25); this
  evidence does not edit that file.
- **The live act was a governed act.** The waiver cycle ran through the served actions on
  2026-12-29 under owner authorisation (`conveyor-gate-approval` /
  `architecture-board-operation`); this evidence records only measured read-backs.
- **Completion row (live read-back 2026-12-29).**

  | Step | Waiver / calendar id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Compliance review recorded | review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` | level `non_conformant`, version 1 | recorded | executed |
  | Waiver granted (stages `plan` → `do`) | waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` | active v1; calendar `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` at `do` | recorded | executed |
  | Waiver renewed (stage `check`) | waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` | active v2, reassessment 2027-06-30; calendar `check` | recorded | executed |
  | Waiver closed (stage `act`) | waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` | closed v3, closed_by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, closed_at 2026-12-29T12:34:45Z; calendar `act`, completed v4 | recorded | executed |
  | Dashboard commitments read-back | calendar `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` | `waiver_reassessment` completed; waivers `{total: 1, closed: 1}` | read back | executed |
