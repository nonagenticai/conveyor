# 0034 — Closure residue decisions (issue #2233, the T9/T10/T13, S06/S18 and T19/S16 residue)

**Status:** Accepted · Date: 2026-12-11
- **Delivery:** the #2233 closure-residue unit; the live halves are recorded NEEDS-LIVE in
  `docs/evidence/live-legs-2237.md` and are never claimed here
- **Scope:** the four decisions the residue turns on — the design pack's write surface, the broker
  as the only job path, the S18 turn budget, and the v1-p116-1 closure
- **Checks:** `scripts/ci/tests/closure_residue_decisions.sh` (the pack-write decision and ADR
  0034's four headings); `scripts/ci/tests/gate_text.sh` (`@verify=RESA.1`);
  `scripts/ci/tests/seed_status_drift.sh` (`@verify=RESA.3`)

## Context

#2233 closes the residue left by the T9/T10/T13, S06/S18 and T19/S16 lanes. Four questions recur
across that residue: what the design pack is allowed to be, whether a second job path exists, what
the S18 turn budget is after the lever probe, and whether v1-p116-1 is resolved. Each is decided
here so no plan default or standing delegation alone carries it.

## Decisions

### D-RES-1 — the design pack is read-only

The design pack is read-only: it is a build output served for reading, never a write surface. The
app screen remains the only write surface — every mutation goes through the app's own action
routes, and no unit writes a design-pack artefact as a side channel. A change to a pack artefact
reaches the tree through the app screen and a regeneration, not through a direct edit of the
served pack.

### D-RES-2 — the broker is the only job path

External actions remain engine/API actions. The broker is the only job path: a destination is
reached through the broker's dispatch (`Authority::Internal`), and the broker's destination is
refused to a direct HTTP/MCP caller with the typed `403 internal_action` — the
`ToolDestination` arm in `crates/actions/src/invoke.rs` refuses a non-internal authority before the
source row is read. There is no second job path and `tools.dispatch` is never a second call
surface.

### D-RES-3 — the S18 turn budget is accepted at 20 turns

The 2026-12-08 S18 verified50 tools run recorded `resolved 15, unresolved 1, withheld 34`: the 34
`no_attempt` cases are recorded, mostly `agent.turn_limit` (the agent used its 20 of 20 turns
without a usable patch; `max_iterations: 20`). The decision is **`accept`**: the `20-turn` budget
stands, and the 34 `no_attempt` cases are recorded rather than silently dropped. Widening the
budget needs a new benchmark run and a fresh pre-registered threshold; it is not a default change.

### D-RES-4 — v1-p116-1 is delivered by the tool-request route

v1-p116-1 (a missing operation dead-ends instead of opening a tool request) is resolved by commit
`fa0ba44ac` and the test
`crates/actions/tests/sop_ingestion.rs::a_missing_operation_opens_a_tool_request_and_binds_once_published`.
A missing operation now opens a tool-request card naming the operation, the step and the procedure
instead of refusing `422 sop.cannot_grant_tool`; publishing the tool rebinds the step; procedures
validate stays a read. The finding's sub-items — the card, the rebinding, the retryability and the
read-only validation — are all covered by that test.

## Consequences

- No decision here claims a live run, an approval signature or a grading node; the live legs stay
  NEEDS-LIVE in `docs/evidence/live-legs-2237.md`.
- D-RES-1 and D-RES-2 fix the write and dispatch surfaces; a future change to either needs its own
  decision and its own test.
- D-RES-3 holds the turn budget at 20; the lever is re-decided only by a fresh benchmark run.
