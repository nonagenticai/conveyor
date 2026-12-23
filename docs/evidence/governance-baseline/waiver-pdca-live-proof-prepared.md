---
document: evidence/governance-baseline/waiver-pdca-live-proof-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: prepared live-proof record for the waiver/PDCA review calendar and the live waiver cycle (conveyor#3153 P3); status pending — no live waiver receipt is claimed by this evidence.
---

# Waiver PDCA review calendar and live waiver cycle — prepared evidence (pending)

**Status: pending — live-pending, no live receipt is claimed.** This file prepares the live
proof for the waiver/PDCA review calendar and the live waiver cycle added by conveyor#3153 Part
P3. It names the stored calendar, the exact action sequence, the seats and roles, the expected
receipts and the read-back; no live invocation ran and no live waiver receipt exists. The
`docs/evidence/claims.json` rows for `architecture.waivers_close` and
`architecture.waivers_renew` stay UNPROVEN until the governed live act records a write-run
receipt.

| Field | Value |
|---|---|
| Stored calendar | `architecture_review_calendar` (`migrations/0270_waiver_review_calendar.sql`): tenant-scoped (ENABLE + FORCE RLS, tenant policy), one row per waiver, `next_review_at`, `pdca_stage` CHECK `plan | do | check | act`, `cadence`, `owner_user_id`, `reviewer_user_id`, `status`, `version`, timestamps |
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
| Programme architect session | invokes the prepared action sequence under the session bearer | prepares evidence only; never signs the Board act, the waiver acceptance or the receipts |

## 2. Prepared live call (not executed)

1. **Record the compliance review** — a reviewer calls `architecture.reviews_record` on a live
   `delivery_contract` with level `non_conformant`, a finding naming the deviation, and
   `evidence.delegation_ref` citing the standing delegation (`P0` decision document). Expect
   the review id; no waiver exists yet.
2. **Waive the deviation (Plan → Do)** — the acting caller is not the contract requester; it
   calls `architecture.reviews_waive` with `review_id`, `owner_user_id` (the accepting asset
   owner, distinct from the review's own reviewer; it may be the contract requester), `reason`,
   `cost_impact`, `risk_impact` (`low` or `medium`, or cite the Board approval for
   high/unknown risk) and a future `reassessment_at`. Expect `201`, status `active`, version
   `1`, and one `architecture_review_calendar` row recorded at `plan` (`scheduled`) and
   advanced to `pdca_stage: "do"`, `status: "active"`, version `2`, `next_review_at` equal to
   the reassessment date, with the owner and the granting reviewer; the lifecycle events carry
   `architecture_waiver.planned` (`plan`) then `architecture_waiver.granted` (`do`);
   `governance.dashboard` commitments carry the calendar row with title ending `[do]`.
3. **Read the waiver and calendar (Check)** — `architecture.waivers_list` returns the active
   waiver; the tenant-scoped calendar read returns the row at stage `do`.
4. **Renew at reassessment (Check)** — the accepting owner calls
   `architecture.waivers_renew` with `If-Match: "1"` and a new future `reassessment_at`.
   Expect `200`, status `active`, version `2`; the calendar row advances to
   `pdca_stage: "check"` with the new date and version `3`; the lifecycle event
   `architecture_waiver.renewed` carries `check`; the dashboard commitment title ends
   `[check]` and `due_on` is the new date.
5. **Close with evidence (Act)** — the accepting owner (not the granting reviewer) calls
   `architecture.waivers_close` with `If-Match: "2"` and `closure_evidence` naming the removal
   or acceptance of the deviation. Expect `200`, status `closed`, version `3`,
   `closure_evidence`, `closed_by` = the owner, `closed_at` set; the calendar row advances to
   `pdca_stage: "act"`, `status: "completed"`, version `4`; the lifecycle event
   `architecture_waiver.closed` carries `act`; the completed row stays readable on the
   dashboard commitments with status `completed` and title ending `[act]`.
6. **Read back and record the receipt** — `architecture.waivers_list` returns the closed row;
   fill the completion table below with the ids, responses, dashboard read-back and timestamp.

## 3. Expected receipts

| Step | Expected response / row |
|---|---|
| `architecture.reviews_record` | `201`, one `architecture_compliance_review` row on the live delivery contract |
| `architecture.reviews_waive` | `201`, waiver `active` v1; calendar `plan` then `pdca_stage: "do"`, `status: "active"`, v2 |
| `architecture.waivers_renew` | `200`, waiver `active` v2 with new `reassessment_at`; calendar `pdca_stage: "check"`, new date, v3 |
| `architecture.waivers_close` | `200`, waiver `closed` v3 with `closure_evidence` and `closed_by`; calendar `pdca_stage: "act"`, `status: "completed"`, v4 |
| `governance.dashboard` | `200`, commitments item `kind: "waiver_reassessment"`, `subject_kind: "review_calendar"`, title carries the stage; a completed row remains readable with status `completed` |
| `architecture.waivers_list` | `200`, the waiver row with its closed state and evidence |

## 4. Status and what is not claimed

- **Pending.** This evidence records no live waiver grant, renewal or closure; no live
  `architecture_waiver` receipt and no live calendar row are included here; no live invocation
  ran for this file.
- **No invented live receipt.** The evidence is a prepared route and read-back template; it
  claims no live action response and no live row from any tenant.
- **Claims rows stay UNPROVEN.** `docs/evidence/claims.json` marks
  `architecture.waivers_close` and `architecture.waivers_renew` UNPROVEN; this slice does not
  edit that file. A verdict becomes PROVEN only when a recorded write-run binds the action to
  an existing test in `scripts/claims/write-bindings.json`.
- **The live act is a governed act.** Running the waiver cycle in the tenant is an
  owner/Board-governed act through the served actions (`conveyor-gate-approval` /
  `architecture-board-operation`); a session prepares the evidence and records only measured
  read-backs.
- **Completion row (to fill on the live act).**

  | Step | Waiver / calendar id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Compliance review recorded | — | — | — | pending |
  | Waiver granted (stages `plan` → `do`) | — | — | — | pending |
  | Waiver renewed (stage `check`) | — | — | — | pending |
  | Waiver closed (stage `act`) | — | — | — | pending |
  | Dashboard commitments read-back | — | — | — | pending |
