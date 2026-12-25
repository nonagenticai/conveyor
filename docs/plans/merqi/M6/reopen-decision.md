---
document: merqi/M6/reopen-decision
version: 1
status: draft
project: M6
category: decision
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M6 acceptance — the reopen is decided on measured evidence (M6.1)

Status: **draft — prepared decision brief, owner-pending.** This document is the local verify
target for M6.1 (`acceptance/programme/M6.toml`). It records the criteria, the current measured
state and the evidence required; it **invents no decision**, selects no gap and retires nothing.
The project is **paused**, per the gate "reopened only on a measured M1 case; no default port of
Twenty or growth (D4)". The owner signs the reopen-or-retire decision; no session writes an
owner, `approved_by` or approval row (separation of duties).

## Scenario (M6.1)

From `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`:

> **M6.1 — the reopen is decided on measured evidence.** Given M1's usage inventory and the
> coverage note, when the inception closes, then a confirmed gap is selected for delivery, or the
> project is retired, and the reason and the measured cost are recorded with who approved it.

## Current state (measured from the repository)

- **The row is paused, not active.** `seed/programme.json` records M6 `status: "paused"` with
  `meta.measured_status: "proposed"` (top-level `measured_status` is null), `meta.gate` "reopened only on a measured M1 case; no default
  port of Twenty or growth (D4)" and `meta.issues: [2455]`. `acceptance/programme/M6.toml`
  records the same measured status and gate.
- **D4 fixes the default and the reopen bar.** `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
  makes the four repositories read-only inputs with no runtime dependency; Twenty and growth
  default to **no**; M6 may reopen only if M1 measures a CRM fact or a growth surface that
  conveyor's typed-card model and existing governance primitives cannot carry cheaply; a reopen
  is a recorded decision with the measured cost, not a default. D3
  (`docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`) is amended in part by D4.
- **The evidence the scenario requires is not yet measured.** `docs/plans/merqi/M1/capability-inventory.md`
  §6 states explicitly that the sales, marketing, growth and CRM sources were not measured (the
  first unit covered the content/production surface); the M1 benefit baselines
  (`docs/plans/merqi/M1/benefit-baselines.md` §1) are all `unmeasured` for the sales/CRM rows.
  `docs/plans/merqi/M6/disposition-register.md` lists 19 Twenty and growth surfaces, every
  source `unverified`, every disposition `pending` signature.
- **The coverage note measured conveyor's primitives before later work.** `docs/plans/merqi/M0/autonomy-governance-coverage.md`
  measured RACI per area of work and the approval queue as covered; RACI per agent, the
  tenant-editable capability matrix and policy history as partial/different; and effective
  autonomy as absent as a concept. Measured code now present in the repository goes beyond that
  note: the capability autonomy ceiling (`migrations/0189_capability_autonomy.sql`,
  `crates/store/src/autonomy.rs`), programme and project autonomy ceilings
  (`migrations/0225_autonomy_ceiling.sql`), `authority.autonomy`, `authority.autonomy_set` and
  `authority.halt_set` (`crates/actions/src/authority.rs`), and the autonomy read/console tests
  (`crates/actions/tests/autonomy_read.rs`, `crates/actions/tests/autonomy_console.rs`,
  `crates/actions/tests/autonomy_enforcement.rs`). Any reopen case must show a residual gap
  after these primitives.
- **The reopen mechanics exist and require a measured case.** `crates/actions/tests/m6.rs`
  pins `projects.reopen` requiring a non-blank `reason`, `decision_ref`, `cost` and `scope`, and
  refusing a closed project whose `meta.viability` is not a measured `rework` verdict
  (`409 rework_verdict_missing`); the refusal is recorded through `audit.list`. The project
  row stays paused; this brief records the criteria, not a reopen action.

## Decision criteria (owner applies; nothing decided here)

1. **Confirmed gap:** a measured M1 case names a CRM fact or autonomy-governance surface that
   conveyor's native typed cards/documents and existing governance primitives
   (`approvals.*`, `authority.*`, `raci.*`, `job_authorities.*` and the autonomy ceiling) cannot
   carry cheaply (D4).
2. **Cost recorded:** the measured cost and scope of closing the gap in conveyor, recorded with
   the reason and who approved it (M6.1).
3. **No Twenty/growth runtime:** any closure is in conveyor; no default port of Twenty or growth
   is introduced (D4, M6.2).
4. **Disposition:** if no gap is confirmed, the project retires without a build (brief §Outcome,
   §Plan; `docs/plans/merqi/M0/session-playbook.md` §M6) and the remaining card work stays with
   M3/M4.

## Evidence required before the decision

- A later M1 measurement of the growth and Twenty sources (the used growth facts and governance
  surfaces, with usage/row-count evidence) — currently absent (`docs/plans/merqi/M1/capability-inventory.md` §6).
- A reconciliation of that measurement against the current conveyor primitives named above, and
  against the 19 rows of `docs/plans/merqi/M6/disposition-register.md`.
- The measured cost and scope, and the owner's recorded decision on the project row (and the
  register signatures, which remain `pending`).

## Decision state (owner-pending)

| Option | State | Recorded evidence |
|---|---|---|
| Reopen on a confirmed gap | owner-pending | none — no measured M1 case exists yet |
| Retire with no gap | owner-pending | no retirement recorded; row remains paused |
| Stay paused pending measurement | current measured state | `seed/programme.json`; `acceptance/programme/M6.toml` |

## Sources

- `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`
- `docs/plans/merqi/M0/autonomy-governance-coverage.md`
- `docs/plans/merqi/M0/session-playbook.md`
- `docs/plans/merqi/M1/capability-inventory.md`
- `docs/plans/merqi/M1/benefit-baselines.md`
- `docs/plans/merqi/M6/disposition-register.md`
- `seed/programme.json`
- `acceptance/programme/M6.toml`
- `crates/actions/tests/m6.rs`
- `crates/actions/src/authority.rs`
- `crates/store/src/autonomy.rs`
- `migrations/0189_capability_autonomy.sql`
- `migrations/0225_autonomy_ceiling.sql`
- `crates/actions/tests/autonomy_read.rs`
- `crates/actions/tests/autonomy_console.rs`
- `crates/actions/tests/autonomy_enforcement.rs`

## Evidence status

The D4 rule, the paused seed state, the coverage note, the 19-surface disposition register (all
signatures pending), the unmeasured M1 sources and the current autonomy primitives exist in the
repository at this revision. No M1 measurement of the growth/Twenty sources was performed for
this record, no reopen or retire decision was taken, and no test or live verdict is claimed.

## Live clauses

| Clause | State |
|---|---|
| M1's usage inventory and coverage note provide the measured case for a reopen-or-retire decision | live-pending |
| The owner records the reopen-or-retire decision with reason, measured cost, scope and approver on the live project row | live-pending |
| Every signature in the M6 disposition register is signed by the owner | live-pending |
| The disposition register and current autonomy primitives are reconciled in the live record | live-pending |
