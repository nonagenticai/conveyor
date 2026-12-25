---
document: architecture/preliminary/design-board-charter
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the prepared Design Board governance_body charter and architecture.board_open input, derived only from the adopted governance-baseline §2 hand-off; status prepared and live-pending — this document records no live row and claims no live act.
---

# Design Board — prepared charter (prepared, live-pending)

**Status: prepared — live-pending.** This document prepares the Design Board charter, its
`governance_body` fields and the `architecture.board_open` input for the owner/Board to record
through the governed path (`conveyor-gate-approval`, `architecture-board-operation`).

**This is not an active row and no live act is claimed.** No Design Board
`governance_body(kind='design_board')` row exists live, no charter is recorded, no member or
chair is appointed and no approval is recorded. The schema permits the kind
(`migrations/0054_architecture.sql:80`), `architecture.board_open` and `architecture.board_list`
exist (`crates/actions/src/architecture.rs`), and the store path
(`crates/store/src/architecture.rs` `open_body_tx`) creates the row in `status` `draft`; a
draft body governs nothing until its own approved `architecture.board_decide` decision
(`decide_board_tx`) convenes it.

## 1. Source and boundary

The charter below is derived **only** from the adopted
[`governance-baseline.md`](governance-baseline.md) §2 (Design Board hand-off, adopted by the
owner on 2026-12-19, `P-BA-06`; `#3118`) and the contract kinds it cites (§5, contract kind
`request_for_architecture` and `delivery_contract`). No charter text, authority, membership,
quorum or approval is invented.

Where the adopted §2 hand-off does not state a field — the commissioning authority, the
membership seats and the sitting rules — the field is marked **owner-supplied** and left as a
placeholder for the owner/Board to supply when the row is recorded. In particular, the
Architecture Board's commissioning authority (the programme owner, §1) is **not** transferred to
the Design Board here; doing so would be an invented authority.

## 2. Charter (from the adopted §2 hand-off)

| Charter field | Prepared content | Source |
|---|---|---|
| **Purpose and authority** | Receives the Architecture Board's approved change, developed into a solution architecture, **submitted to the Design Board before implementation**; reviews a **Request for Architecture Work** (the business request with its Lean Canvas, contract kind `request_for_architecture`); owns **solution design and delivery commitments** on the `delivery_contract`. | `governance-baseline.md` §2 and §5 |
| **Commissioning authority** | **Owner-supplied — pending.** The adopted §2 hand-off does not name the Design Board's commissioning authority; the owner/Board supplies it through the governed path before the row is recorded. No authority is invented or borrowed from the Architecture Board. | §2 does not state it |
| **Decision limits** | As fixed by the §2 hand-off: review of the `request_for_architecture` with its Lean Canvas, and solution design and delivery commitments on the `delivery_contract`, entered from an approved change submitted by the Architecture Board before implementation. Quorum, sitting rules and any decision limit beyond the hand-off are **owner-supplied — pending**; no wider authority is claimed. | `governance-baseline.md` §2 |
| **Membership** | **Owner-supplied positions/seats, not named persons.** `members` is a JSON array of position/seat records in the same shape as the Architecture Board's members row (positions, not persons; `governance-baseline.md` §1). No person, chair or seat holder is named here; each `person` stays `null` until the owner/Board supplies it. | §2 hand-off; §1 membership shape |
| **Triggers** | The Architecture Board submits an approved change developed into a solution architecture before implementation; a Request for Architecture Work is reviewed; the Design Board takes on solution design and delivery commitments on a `delivery_contract`. | `governance-baseline.md` §2 |

## 3. Prepared `architecture.board_open` input (prepared — NOT invoked)

Template input for `architecture.board_open` (`crates/actions/src/architecture.rs`
`BoardOpenIn`). The `<owner-supplied …>` placeholders are **not** authority or membership: the
owner/Board replaces them when recording the row, and the input must not be invoked with the
placeholder text.

```json
{
  "kind": "design_board",
  "key": "conveyor-design-board",
  "name": "Design Board",
  "charter": "The Design Board receives the Architecture Board's approved change, developed into a solution architecture and submitted before implementation. It reviews a Request for Architecture Work (the business request with its Lean Canvas) and owns solution design and delivery commitments on the delivery_contract.",
  "commissioning_authority": "<owner-supplied: the adopted governance-baseline §2 hand-off does not name the Design Board's commissioning authority>",
  "decision_limits": {
    "from_handoff": [
      "review a Request for Architecture Work (contract kind request_for_architecture) with its Lean Canvas",
      "own solution design and delivery commitments on the delivery_contract",
      "receive the Architecture Board's approved change, developed into a solution architecture, before implementation"
    ],
    "owner_supplied_pending": [
      "quorum and sitting rules",
      "any decision limit beyond the adopted §2 hand-off"
    ]
  },
  "members": [
    {
      "seat": "<owner-supplied seat>",
      "position": "<owner-supplied position>",
      "person": null
    }
  ],
  "meeting_type_key": "conveyor-design-board"
}
```

## 4. Recording path (governed; owner/Board acts)

1. **Supply the pending fields.** The owner/Board supplies the commissioning authority, the
   membership positions/seats and the sitting rules through the governed path; nothing is
   inferred.
2. **Open the row.** Invoke `architecture.board_open` with the completed input. The row is
   created with `status` `draft`; a second open with the same key returns the existing row and
   does not overwrite the charter (`open_body_tx`). Read it back with `architecture.board_get`
   by key `conveyor-design-board` or `architecture.board_list` with kind `design_board`.
3. **Convene only by its own approved decision.** The draft body becomes `active` only through
   its own `architecture.board_decide` with `subject_kind: "board"` and `decision: "approved"`,
   which requires a non-empty charter, commissioning authority and members
   (`decide_board_tx`). A direct status patch to `active` is refused
   (`BodyActivationRequiresBoardDecision`), and a draft board decides no other subject.
4. **Sittings and decisions.** Sittings use `architecture.board_sit_open` /
   `architecture.board_sit_decide`; subject decisions use `architecture.board_decide` with the
   evidence they were taken on, and a delegated decision cites `delegation_ref` as an action
   input. The requester never approves its own subject.
5. **Retirement and edits.** Retirement and display name use `governance.bodies_update`
   (`update_body_tx`); an active body's charter, members and decision limits cannot be changed
   behind the board's back (`ActiveBodyEditRefused`).

## 5. What this does not claim (live-pending)

- **No live Design Board row.** No `governance_body(kind='design_board')` row is recorded, no
  charter, commissioning authority or membership is recorded, and no approval row exists.
- **No invented authority or membership.** The commissioning authority, the seats and the
  sitting rules are owner-supplied; only the §2 hand-off's purpose and decision limits are
  authored here.
- **No live act by this delivery.** Recording the row, replacing the placeholders, convening the
  body and every later decision are owner/Board acts through the governed path.
- **Test evidence.** The store behaviour is covered by
  `crates/store/tests/architecture_board.rs::a_design_board_opens_as_draft_and_needs_its_own_approved_decision`
  (static source checked by `scripts/ci/tests/governance_followup.sh GOVP.1`; runtime executes
  in CI).
- **Procedure drafts.** The governance procedures that operate the Board and its hand-off are
  drafted as PR-ARCH-11…PR-ARCH-14 in
  [`architecture-and-pm-procedures.md`](../../procedures/architecture-and-pm-procedures.md);
  publication is prepared in
  [`../../../evidence/governance-baseline/procedures-publication-prepared.md`](../../../evidence/governance-baseline/procedures-publication-prepared.md)
  and remains pending (not published).
