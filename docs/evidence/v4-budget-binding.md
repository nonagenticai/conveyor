# The budget binding — owner decision (2026-12-10, conveyor#2094 REL.8)

REL.8's budget arm must be *decided*, not asserted. This records the decision; the destructive and
rollback arms of REL.8 are exercised live and recorded separately
(`docs/evidence/rel8-rollback-drill.json`, produced by `scripts/ci/tests/rollback_drill.sh`).

## The decision

| Field | Value | Authority |
|---|---|---|
| Binding scope | **tenant-default** — a tenant carries one budget; every programme and job under it inherits it unless overridden | owner 2026-12-10 (via #2094) |
| Override 1 | **programme** — a `programme` row may raise or lower the tenant default for its subtree | owner 2026-12-10 |
| Override 2 | **job** — a single job (card/run) may set its own ceiling, the narrowest scope | owner 2026-12-10 |
| Default value | **no spend target** — the default is *deferred*, not zero (a zero default would refuse every run) | owner 2026-11-26: "no spend target until the conveyor is whole" |
| Precedence | job > programme > tenant default | this document |

## Why a decision, not a number

A budget binding has to name its scope and its defaults before any drill can exercise it: a
tenant-default with programme and job overrides is a three-level precedence, and "deferred" is a
real default value (no ceiling) distinct from "zero" (refuse everything). The numeric consumer of
this binding — metering and the spend rollup — is T12's; REL.8 records the binding shape and its
defaults so the drill can prove the precedence resolves at each level.

## Residual

The numeric ceilings, when the owner sets them, replace "no spend target" at the tenant default.
The rollback drill (`scripts/ci/tests/rollback_drill.sh`) asserts this decision exists and then
requires the live drill receipt; until the drill runs, the script exits `3` (NEEDS-LIVE).
