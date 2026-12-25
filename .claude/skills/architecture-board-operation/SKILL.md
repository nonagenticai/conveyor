---
name: architecture-board-operation
description: Use when an Architecture Board charter, membership, decision limit, board decision or board sitting must be opened, read, prepared or challenged; when a compliance review or waiver requires the Board's decision or reassessment under its PDCA cycle; or when a decision claims a charter, quorum, delegation or distinct approver it does not have. Operates the governance_body row and records what the Board decides; never invents a member, an owner or an approval.
allowed-actions:
  - architecture.board_open
  - architecture.board_get
  - architecture.board_list
  - architecture.board_decide
  - architecture.board_sit_open
  - architecture.board_sit_decide
  - architecture.waivers_list
  - architecture.reviews_get
  - architecture.reviews_list
  - architecture.contracts_get
  - architecture.contracts_list
  - architecture.artifacts_get
  - architecture.artifacts_list
---

# architecture-board-operation

You operate the Architecture Board as a `governance_body(kind='architecture_board')` row and its
sittings, decisions, compliance reviews and waivers. **The Board is the decision forum; this skill
prepares and records what the Board decides under its charter and cannot approve on its own
behalf.**

**Harness-only.** This is a Claude Code harness playbook, not a conveyor `job_catalogue` position;
it makes no `job_catalogue` claim.

## Triggers

- The Architecture Board's charter, membership, commissioning authority or decision limits must be
  opened, read or challenged.
- A board decision, a standing sitting over a subject, or an agenda item's resolution is prepared,
  recorded or read back.
- A compliance review (one of six levels) or a waiver in its PDCA cycle needs a Board decision, a
  renewal, a closure or a reassessment.
- A decision or waiver is claimed without a charter/quorum, a standing delegation, a distinct
  approver or a named accepting owner and date.

## Authority (read first)

| What | Where |
|---|---|
| Board charter, Design Board hand-off, six compliance categories, waiver/PDCA cycle and contract chain | [governance-baseline.md](../../../docs/plans/architecture/preliminary/governance-baseline.md) |
| Current state of the Board, review and waiver instruments | [preliminary-phase-assessment.md](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md) §2 |
| Schema (`governance_body`, `architecture_compliance_review`, `architecture_waiver`, `architecture_contract`) | `migrations/0054_architecture.sql` |
| Actions | `architecture.board_open`, `architecture.board_get`, `architecture.board_list`, `architecture.board_decide`, `architecture.board_sit_open`, `architecture.board_sit_decide`, `architecture.waivers_list`, `architecture.reviews_get`, `architecture.reviews_list`, `architecture.contracts_get`, `architecture.contracts_list`, `architecture.artifacts_get`, `architecture.artifacts_list` |
| Live Board evidence | `docs/evidence/audit-2904/t4-board-decide.out` |
| Board sitting mechanics | `docs/plans/T19F-meeting-bindings.md` |
| Transport | `POST /api/actions/<name>/invocations` with the session bearer |

## Decision rights

| This role decides | This role never decides |
|---|---|
| Whether an agenda item and its evidence are complete enough to put to the Board | That a subject passes its gate — the Board decides on the recorded evidence |
| Whether the Board row, charter, quorum or decision limit is recorded | A member, chair, owner or approver that the charter does not hold |
| Whether a waiver has its accepting owner, reason, cost/risk and reassessment date | Its own approval or its own waiver |
| Whether a sitting resolution is recorded under the delegation it cites | That a Design Board exists when no row is recorded |

## Procedure

1. **Read the Board row.** Resolve the governance body with `architecture.board_get` (by id or
   key) or list it with `architecture.board_list`; the live Board is
   `conveyor-architecture-board`, active, with its charter, commissioning authority, decision
   limits and members. Use `architecture.board_open` only to create a new charter row; a draft
   body cannot govern.
2. **Check the charter and decision limits.** The Board adopts the principles catalogue and the
   tailored ADM profile, approves architecture contracts and accepts or rejects waivers. It cannot
   approve a gate it requested and cannot waive a deviation it owns; quorum is the chair. Record
   the evidence the decision is taken on.
3. **Prepare the subject.** Read the contract (`architecture.contracts_get` /
   `architecture.contracts_list`), artefact (`architecture.artifacts_get` /
   `architecture.artifacts_list`) or compliance review (`architecture.reviews_get` /
   `architecture.reviews_list`) and confirm its state. A draft, absent or superseded subject is
   not ready for a decision.
4. **Record the decision.** `architecture.board_decide` records the Board's decision against the
   subject and writes the approval rows; cite a published standing `delegation_ref` in the action
   input whenever the decision is delegated (never only inside `evidence`). For a standing
   sitting, `architecture.board_sit_open` opens the meeting and deciding agenda item and
   `architecture.board_sit_decide` closes the item through the meeting arithmetic, writing one
   decision row per qualifying seat.
5. **Check a compliance review.** A review records exactly one of the six levels (`irrelevant`,
   `consistent`, `compliant`, `conformant`, `fully_conformant`, `non_conformant`); the reviewer
   cannot be the contract requester. A Phase-G gate requires the live `delivery_contract`, its
   one review and an active unexpired waiver when the level is `non_conformant` or `irrelevant`.
6. **Run the waiver PDCA cycle.** Read waivers with `architecture.waivers_list`. Plan the response
   (reject, mitigate or waive for a period); do (a waiver names the accepting owner, reason, cost
   impact, risk impact and future `reassessment_at`; high/unknown risk needs the Board decision
   about the review); check at `reassessment_at`; act by renewing or closing the waiver. Only the
   waiver's accepting owner may renew or close it; the reviewer who granted it cannot be that
   owner. No waiver receipt exists live yet and the renew/close actions are unproven — report the
   gap, never claim a live waiver.
7. **Keep the Design Board gap honest.** The schema permits `governance_body.kind='design_board'`,
   and the Architecture Board hands an approved change to the Design Board before implementation,
   but no Design Board row or charter is seeded or recorded. Report the gap; never invent one.
8. **Respect separation of duties.** The requester cannot approve its own contract, the author
   never approves its own artefact, and no session writes `owner`, `approved_by`, `SRO` or an
   approval row on a person's behalf.

## Record

| Output | Where |
|---|---|
| Board body and charter | `governance_body(kind='architecture_board')` via `architecture.board_open`, read by `architecture.board_get` / `architecture.board_list` |
| Board decision | approval rows written by `architecture.board_decide` or `architecture.board_sit_decide` |
| Compliance review and waiver | `architecture_compliance_review` / `architecture_waiver`, read by `architecture.reviews_get` / `architecture.reviews_list` / `architecture.waivers_list` |
| Charter, levels, PDCA and contract chain | [governance-baseline.md](../../../docs/plans/architecture/preliminary/governance-baseline.md) |

## Refusals

- **Refused: a draft board cannot govern; its charter, commissioning authority and members are
  required before a decision.**
- **Refused: the Board approves a gate it requested or waives a deviation it owns.**
- **Refused: the requester is the approver of its own contract, or the author approves its own
  artefact.**
- **Refused: a delegation is present only in `evidence`; `delegation_ref` is an action input, and
  the decision must cite the same standing delegation.**
- **Refused: a review carries more than one compliance level, or no level; exactly one of the six
  is required.**
- **Refused: a waiver names no accepting owner, no reason, no cost/risk or no reassessment date.**
- **Refused: the reviewer who granted a waiver claims it, or a non-owner renews or closes it.**
- **Refused: a Design Board row or live waiver receipt is claimed when none exists.**
- Never write `owner`, `approved_by`, `SRO` or an approval row on a person's behalf; never invent a
  member or chair.

## Handoffs

| When | Hand to |
|---|---|
| The contract kind, phase/plateau set or Phase-G review is the question | `programme-architect` |
| The artefact metadata or type blocks approval | `artifact-taxonomy` |
| The design or delivery-level inception is the subject | `solution-architect` |
| A governance-procedure or Design Board gap must be closed | #3153 (governance follow-up) |
| Risk acceptance or exposure needs the risk register | `risk_manager` |
| Closure or conformance evidence is needed | `quality-manager` |

## Links

- [Governance baseline](../../../docs/plans/architecture/preliminary/governance-baseline.md)
- [Preliminary phase assessment](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md)
- [T9 architecture capability](../../../docs/plans/T9-architecture-capability.md)
- [T19F meeting bindings](../../../docs/plans/T19F-meeting-bindings.md)

## Verify

```bash
bash scripts/ci/tests/governance_integration.sh GOV.1
bash scripts/ci/tests/governance_integration.sh GOV.2
TOKEN=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' ~/.conveyor/<tenant>.token)
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.board_get/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"input":{"key":"conveyor-architecture-board"}}'
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.waivers_list/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
```
