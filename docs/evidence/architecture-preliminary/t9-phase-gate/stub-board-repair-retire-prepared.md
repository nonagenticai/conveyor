---
document: evidence/architecture-preliminary/t9-phase-gate/stub-board-repair-retire-prepared
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: prepared repair-or-retire recommendation for the live stub Architecture Board t19f-live-gate-board (conveyor#3137 P2, ADMP2.2); status prepared, live-pending; the code refuses a stub board; the owner/Board records any charter, authority, membership or limits — none is invented here.
---

# Stub board repair / retirement — prepared recommendation (ADMP2.2, prepared — live-pending)

**Status: prepared — live-pending. No live governance body is changed here.** The code now
validates every active architecture board and refuses a board decision that cites a stub; the
owner/Board supplies any recorded authority or retires the row. Nothing in this file is a live
write and no authority, membership or decision limit is invented.

## 1. Live stub measured (origin/design-pack-data@289b12db)

| Field | Live value | Missing |
|---|---|---|
| id | `01a210c8-579b-7808-bc32-aef8899b0b7a` | — |
| key / name | `t19f-live-gate-board` / `T19F live-gate board` | — |
| kind / status | `architecture_board` / `active` | — |
| charter | "Decides the T19F live-gate subject in a sitting." | present |
| commissioning_authority | `""` | **missing** |
| members | `[]` | **missing** |
| decision_limits | `{}` | **missing** |

The other live board, `conveyor-architecture-board`
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`), carries a non-empty charter, commissioning authority
("The programme owner (the sponsor and decision-maker; P0's governance row)"), decision limits
(`approves: [principles_catalog, adm_profile, architecture_contract, architecture_waiver]`, …)
and members (chair + positions), so it is not a stub.

## 2. What the code enforces

- `governance_body_stub_fields` (`crates/store/src/architecture.rs`) requires a non-empty
  `charter`, `commissioning_authority`, `members` and `decision_limits`.
- `decide_board_tx` refuses any decision (self-approval or subject) on an architecture board
  whose fields are empty (`a board decision cannot cite a stub board; the charter, commissioning
  authority, members and decision limits must be non-empty`).
- `active_architecture_board_problems_tx` reports every active architecture board that is still a
  stub; the live record above is reported with `commissioning_authority`, `members` and
  `decision_limits`.
- `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.2` checks this source and the tests statically;
  the Rust tests are compile/runtime-pending (no local cargo compile).

## 3. Prepared recommendation (owner/Board decision — NOT recorded)

Default (issue #3137 open question 2): **repair only with owner-recorded charter, authority and
limits; otherwise retire; never invent authority.**

### Option A — retire (recommended)

The board has no recorded commissioning authority, no members and no decision limits, so there is
nothing to convene. Retire it through the governed update path (display name / status only; see
`governance.bodies_update` / `update_body_tx`):

```json
{
  "id": "01a210c8-579b-7808-bc32-aef8899b0b7a",
  "status": "retired",
  "_version": 2
}
```

No authority, member or decision limit is invented; the row stays readable as history.

### Option B — repair only with owner-recorded fields

If the owner/Board decides the board is still needed, the owner supplies the commissioning
authority, the member positions (not named persons unless the owner names them) and the decision
limits; the owner/Board records the resulting active row through the governed path. The adopted
charter text, authority, member list, limits and approver must all come from the owner/Board
record — this file supplies placeholders only:

```json
{
  "id": "01a210c8-579b-7808-bc32-aef8899b0b7a",
  "charter": "<owner/Board-recorded charter>",
  "commissioning_authority": "<owner/Board-recorded commissioning authority>",
  "members": "<owner/Board-recorded member positions>",
  "decision_limits": "<owner/Board-recorded decision limits>",
  "_version": 2
}
```

An active board's charter/members/limits cannot be patched through `governance.bodies_update`
(`ActiveBodyEditRefused`); the repair goes through the Board's commissioning path with the owner
record. Until either option is recorded live, the stub stays visible and every decision citing it
is refused.

## 4. What this does not claim (live-pending)

- **No live board is retired or repaired.** No `governance.bodies_update` or
  `architecture.board_decide` call was invoked by this delivery.
- **No invented authority or membership.** Option A invents none; Option B's fields are
  owner/Board-supplied.
- **Runtime tests pending.** The Rust tests covering ADMP2.2 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.2` verifies committed source/tests and
  this prepared record only.
