---
document: architecture/preliminary/design-board-charter
version: 2
status: active
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
live_readback: 2026-12-29
rationale: the Design Board governance_body charter and architecture.board_open input derived only from the adopted governance-baseline §2 hand-off; the row is live active v2 (01a2c1cb-3132-7949-aac4-8533df2058cc) since 2026-12-29, opened via architecture.board_open and convened by architecture.board_decide under approval 01a2c1cb-4350-773f-b223-89b50c097eff (delegation 01a2757d-d272-74c5-ba5e-0c063c799f5b); the sitting gap (no meeting_type row; quorum and sitting rules unset by the §2 hand-off) is recorded honestly.
---

# Design Board — charter (live, active — read back 2026-12-29)

**Status: active (live read-back 2026-12-29).** The Design Board `governance_body` row is
recorded live: id `01a2c1cb-3132-7949-aac4-8533df2058cc`, kind `design_board`, key
`conveyor-design-board`, status `active`, version 2. It was opened through
`architecture.board_open` as a `draft` row (v1) and made `active` by its own approved
`architecture.board_decide` (`subject_kind: "board"`, `decision: "approved"`) under approval
`01a2c1cb-4350-773f-b223-89b50c097eff` (decision `decided_by_kind: rule` via delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor `01a1e8a7-8b23-76a9-9114-aafb95f7a545`).
**Requester and decider are the same identity** `01a1e8a7-…` (the approval was requested by and
decided by `01a1e8a7-…` by rule under the delegation) — not an independent approval; the
independence rests only on the human-approved delegation document `01a2757d-…` (its
`documents.publish` gate `01a2757d-f10c-78ad-8f1e-9844331f94cd` was requested by `01a1cf1e-…` and
approved by `01a1e8a7-…`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/identities.json`).

**Historical preparation (2026-12-21).** This document was prepared on 2026-12-21 as the
Design Board charter, its `governance_body` fields and the `architecture.board_open` input for
the owner/Board to record through the governed path (`conveyor-gate-approval`,
`architecture-board-operation`); at that date no live row was recorded (live-pending). The
preparation was executed through the governed path on 2026-12-29 (owner-authorised).

## 1. Source and boundary

The charter below is derived **only** from the adopted
[`governance-baseline.md`](governance-baseline.md) §2 (Design Board hand-off, adopted by the
owner on 2026-12-19, `P-BA-06`; `#3118`) and the contract kinds it cites (§5, contract kind
`request_for_architecture` and `delivery_contract`). No charter text, authority, membership,
quorum or approval is invented.

Where the adopted §2 hand-off did not state a field — the commissioning authority, the
membership seats and the sitting rules — the field was marked **owner-supplied** at preparation
and supplied by the owner through the governed path at the live act (2026-12-29). In particular,
the Architecture Board's commissioning authority (the programme owner, §1) was **not** borrowed;
the recorded commissioning authority names the programme owner as the sponsor and decision-maker
who adopted the governance baseline `P-BA-06` and commissioned the Design Board on 2026-12-29.

## 2. Charter (from the adopted §2 hand-off) — as recorded live

| Charter field | Recorded content | Source |
|---|---|---|
| **Purpose and authority** | Receives the Architecture Board's approved change, developed into a solution architecture, **submitted to the Design Board before implementation**; reviews a **Request for Architecture Work** (the business request with its Lean Canvas, contract kind `request_for_architecture`); owns **solution design and delivery commitments** on the `delivery_contract`. | `governance-baseline.md` §2 and §5; live row `charter` |
| **Commissioning authority** | **Owner-supplied at the live act (2026-12-29):** the programme owner (the sponsor and decision-maker; the owner adopted the governance baseline P-BA-06 on 2026-12-19 and commissioned the Design Board through the governed path, 2026-12-29). The adopted §2 hand-off did not state it; no authority was invented or borrowed from the Architecture Board. | §2 does not state it; live row `commissioning_authority` |
| **Decision limits** | As fixed by the §2 hand-off: review of the `request_for_architecture` with its Lean Canvas, and solution design and delivery commitments on the `delivery_contract`, entered from an approved change submitted by the Architecture Board before implementation. `quorum` and `sitting_rules` are recorded as `"not set by the adopted §2 hand-off"`; no wider authority is claimed. | `governance-baseline.md` §2; live row `decision_limits` |
| **Membership** | **Three positions/seats, not named persons.** `members` carries seat `programme-architect` / position `programme architect`, seat `solution-architect` / position `solution architect` and seat `delivery-lead` / position `delivery lead`; every `person` stays `null`. | §2 hand-off; §1 membership shape; live row `members` |
| **Triggers** | The Architecture Board submits an approved change developed into a solution architecture before implementation; a Request for Architecture Work is reviewed; the Design Board takes on solution design and delivery commitments on a `delivery_contract`. | `governance-baseline.md` §2 |

## 3. Live `architecture.board_open` input (invoked 2026-12-29)

The exact input invoked through `architecture.board_open`
(`crates/actions/src/architecture.rs` `BoardOpenIn`):

```json
{
  "kind": "design_board",
  "key": "conveyor-design-board",
  "name": "Design Board",
  "charter": "The Design Board receives the Architecture Board's approved change, developed into a solution architecture and submitted before implementation. It reviews a Request for Architecture Work (the business request with its Lean Canvas) and owns solution design and delivery commitments on the delivery_contract.",
  "commissioning_authority": "the programme owner (the sponsor and decision-maker; the owner adopted the governance baseline P-BA-06 on 2026-12-19 and commissioned the Design Board through the governed path, 2026-12-29)",
  "decision_limits": {
    "from_handoff": [
      "review a Request for Architecture Work (contract kind request_for_architecture) with its Lean Canvas",
      "own solution design and delivery commitments on the delivery_contract",
      "receive the Architecture Board's approved change, developed into a solution architecture, before implementation"
    ],
    "quorum": "not set by the adopted §2 hand-off",
    "sitting_rules": "not set by the adopted §2 hand-off"
  },
  "members": [
    {"seat": "programme-architect", "position": "programme architect", "person": null},
    {"seat": "solution-architect", "position": "solution architect", "person": null},
    {"seat": "delivery-lead", "position": "delivery lead", "person": null}
  ],
  "meeting_type_key": "conveyor-design-board"
}
```

## 4. Convening decision (live 2026-12-29)

The `architecture.board_decide` input that convened the body (read back `status: active`,
version 2):

```json
{
  "body_id": "01a2c1cb-3132-7949-aac4-8533df2058cc",
  "decision": "approved",
  "subject_kind": "board",
  "evidence": {
    "charter_source": "docs/plans/architecture/preliminary/design-board-charter.md",
    "adopted_baseline": "P-BA-06 2026-12-19 (docs/plans/architecture/preliminary/governance-baseline.md §2)",
    "owner_authorised": "2026-12-29 session: owner authorised the live acts (Design Board open and convene)",
    "delegation_ref": "01a2757d-d272-74c5-ba5e-0c063c799f5b"
  },
  "delegation_ref": "01a2757d-d272-74c5-ba5e-0c063c799f5b"
}
```

Approval id `01a2c1cb-4350-773f-b223-89b50c097eff`; the decision is `decided_by_kind: rule`
through delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`. Read back with `architecture.board_get` by key
`conveyor-design-board` or `architecture.board_list` with kind `design_board`: one row, status
`active`, version 2.

## 5. Recording path (governed) — as executed and remaining

1. **Supply the pending fields (done 2026-12-29).** The owner supplied the commissioning
   authority and the membership positions/seats through the governed path; `quorum` and
   `sitting_rules` remain recorded as "not set by the adopted §2 hand-off".
2. **Open the row (done 2026-12-29).** `architecture.board_open` created the row in `status`
   `draft` (v1); a second open with the same key returns the existing row and does not
   overwrite the charter (`open_body_tx`).
3. **Convene only by its own approved decision (done 2026-12-29).** The draft body became
   `active` only through its own `architecture.board_decide` with `subject_kind: "board"` and
   `decision: "approved"`, which requires a non-empty charter, commissioning authority and
   members (`decide_board_tx`). A direct status patch to `active` is refused
   (`BodyActivationRequiresBoardDecision`), and a draft board decides no other subject.
4. **Sittings and decisions (not yet possible).** Sittings use `architecture.board_sit_open` /
   `architecture.board_sit_decide`; subject decisions use `architecture.board_decide` with the
   evidence they were taken on, and a delegated decision cites `delegation_ref` as an action
   input. The requester never approves its own subject. The row carries
   `meeting_type_key: "conveyor-design-board"` but **no `meeting_type` row exists**, so a
   sitting is not yet possible; quorum and sitting rules are not set by the adopted §2 hand-off.
5. **Retirement and edits.** Retirement and display name use `governance.bodies_update`
   (`update_body_tx`); an active body's charter, members and decision limits cannot be changed
   behind the board's back (`ActiveBodyEditRefused`).

## 6. Live read-back (2026-12-29) and residual gaps

- **Live Design Board row.** `governance_body` id `01a2c1cb-3132-7949-aac4-8533df2058cc`, kind
  `design_board`, key `conveyor-design-board`, status `active`, version 2; three member
  positions (no named persons); decision limits from the §2 hand-off; `quorum` and
  `sitting_rules` recorded as not set by the adopted §2 hand-off. Opened via
  `architecture.board_open`; made active via `architecture.board_decide` under approval
  `01a2c1cb-4350-773f-b223-89b50c097eff`, delegation
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.
- **Residual — sitting gap.** No `meeting_type` row exists for `conveyor-design-board`, so a
  sitting is not yet possible; `quorum` and `sitting_rules` are not set by the adopted §2
  hand-off.
- **Procedures published.** The governance procedures PR-ARCH-11…PR-ARCH-14 were published on
  2026-12-26 (read back with `procedures.get`: status `published`, version 1, lock_version 2):
  PR-ARCH-11 `01a2b152-adcf-7900-b821-e2dde0eebdb2`, PR-ARCH-12
  `01a2b152-c2a0-7566-892d-aa4fb630e690`, PR-ARCH-13
  `01a2b152-d687-7a9e-b332-edcddda0795c`, PR-ARCH-14
  `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca`; live evidence in
  [`../../../evidence/governance-baseline/procedures-publication-prepared.md`](../../../evidence/governance-baseline/procedures-publication-prepared.md).
- **Still pending (#3153 P2).** The Statement-of-Intent gate live proof remains pending in
  [`../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md`](../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md).
- **Test evidence.** The store behaviour is covered by
  `crates/store/tests/architecture_board.rs::a_design_board_opens_as_draft_and_needs_its_own_approved_decision`
  (static source checked by `scripts/ci/tests/governance_followup.sh GOVP.1`; runtime executes
  in CI).
