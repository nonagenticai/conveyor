---
document: evidence/architecture-preliminary/t9-phase-gate/stub-board-repair-retire-prepared
version: 2
status: executed-live
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: repair-or-retire record for the live stub Architecture Board t19f-live-gate-board (conveyor#3137 P2, ADMP2.2) — retired through governance.bodies_update (status retired, version 3) on 2026-12-29, live read-back 2026-12-29; the only active architecture_board is the non-stub conveyor-architecture-board; no authority, membership or decision limit is invented.
---

# Stub board repair / retirement — executed retirement (ADMP2.2, executed-live 2026-12-29)

**Status: executed-live — retired and read back on 2026-12-29.** The stub Architecture Board
`t19f-live-gate-board` (`01a210c8-579b-7808-bc32-aef8899b0b7a`) was retired through
`governance.bodies_update` (`--if-match 2`): the response and the read-back show
`status: retired`, `version: 3`. The only active `architecture_board` is the non-stub
`conveyor-architecture-board` (`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, active, version 2). The
live-act records are under
`docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3137/`.

**Historical preparation (dated fact, 2026-12-28).** This record was prepared as a
recommendation — status prepared, live-pending — before the act; the preparation changed no
governance body and invented no authority. On 2026-12-29 the owner/Board act retired the stub
board.

## 1. Live stub measured before the act (origin/design-pack-data@289b12db)

| Field | Value before the act | Missing before the act |
|---|---|---|
| id | `01a210c8-579b-7808-bc32-aef8899b0b7a` | — |
| key / name | `t19f-live-gate-board` / `T19F live-gate board` | — |
| kind / status | `architecture_board` / `active` (version 2) | — |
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

## 3. Executed decision — Option A (retire), 2026-12-29

The default recommendation (issue #3137 open question 2: **repair only with owner-recorded
charter, authority and limits; otherwise retire; never invent authority**) was executed as
**Option A — retire**: the board had no recorded commissioning authority, no members and no
decision limits, so there is nothing to convene. The `governance.bodies_update` input:

```json
{
  "id": "01a210c8-579b-7808-bc32-aef8899b0b7a",
  "status": "retired"
}
```

executed with `--if-match 2` → response and read-back `status: retired`, `version: 3`. The
governance-body read-back after the act lists `conveyor-architecture-board`
(`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, active, version 2) and `t19f-live-gate-board`
(`01a210c8-579b-7808-bc32-aef8899b0b7a`, retired, version 3). The kanban board of project T19F
`01a210ba-b766-753d-a807-d5248d0818c2` is not a governance body and was not touched; there is
one T19F project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`. No authority, member or decision limit
is invented; the row stays readable as history.

### Option B — repair (not taken)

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
record. Option B was not taken.

## 4. What this claims and what it does not claim

- **Live claim (read-back 2026-12-29).** The stub board `t19f-live-gate-board`
  (`01a210c8-579b-7808-bc32-aef8899b0b7a`) is `status: retired`, `version: 3`; the only active
  `architecture_board` is the non-stub `conveyor-architecture-board`
  (`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`); the after-act snapshot reports `board_problems: []`.
- **No invented authority or membership.** Option A invents none; no charter, commissioning
  authority, member or decision limit was added to the retired row.
- **No repair.** Option B was not taken; the row stays retired.
- **Runtime tests pending.** The Rust tests covering ADMP2.2 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.2` verifies committed source/tests and
  this record only.
