---
document: merqi/M4/demand-sequences
version: 1
status: draft
project: M4
category: local-build-note
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
live_status: live-pending
---

# M4 — demand-generation sequences (local build note, WP-M4)

Status: local build-out; merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25. No live
run and no live writes are claimed; every live clause stays live-pending.

## What is built locally

- `migrations/0254_demand_sequences.sql`: expand-only `demand_sequence`,
  `demand_sequence_step`, `demand_sequence_enrollment` and
  `demand_sequence_step_execution`, each with ENABLE + FORCE RLS and a `tenant_isolation`
  policy on `app_current_tenant()`, tenant-composite FKs and cap/shape CHECKs.
- `crates/store/src/sequence.rs`: tenant-bound reads/writes for the four tables, email-template
  document lookup (`meta.kind = 'email_template'`, `meta.key`, `meta.subject`, `meta.body`) and
  the enrollment advisory lock.
- `crates/actions/src/sequence.rs`: `sequence.create`, `sequence.get`, `sequence.list`,
  `sequence.add_step`, `sequence.enroll`, `sequence.run_step`, `sequence.status`.
  `sequence.run_step` re-checks live consent and sends to the card's current address (see "The card
  decides" in `acceptance/handover.md`), checks `email_suppression` and dispatches the
  step through the existing `invoke_with_build` action seam (`email.send` for an email step, the
  named registered action for an action step); caps and delays refuse with named codes
  (`sequence_max_steps_exceeded`, `sequence_enrollment_send_cap`, `sequence_daily_send_cap`,
  `sequence_step_frequency_cap`, `sequence_step_delay_pending`) and refused steps record
  `outcome = 'refused'` + `outcome_code` in `demand_sequence_step_execution`.
- `crates/actions/tests/sequences.rs`: source-complete Postgres-backed scenarios tagged
  `@verify=SEQ.1` and `@verify=SEQ.2` (happy path, consent, suppression, caps/delay, unknown,
  cross-tenant, FORCE RLS); compile/runtime verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- `scripts/ci/tests/merqi_demand_sequences.sh`: offline harness for `SEQ.1`–`SEQ.4` with
  negative fixtures.

## Acceptance record

The M4.2 acceptance record, BDD user story, Gherkin `@verify=SEQ.1`–`SEQ.4` scenarios, INVEST
Definition of Ready and per-scenario Definition of Done live in
`docs/plans/merqi/M4/acceptance/campaign-run.md`.

## Verify (local)

```bash
bash scripts/ci/tests/merqi_demand_sequences.sh
rustfmt --edition 2024 --check crates/actions/src/sequence.rs crates/store/src/sequence.rs crates/actions/tests/sequences.rs
bash scripts/ci/early-gate.sh
git diff --check
```

Runtime tests are preflight/CI only (`crates/actions/tests/sequences.rs`); no local cargo
compilation and no live run are claimed.

## Non-claims

- No sequence has run live; no live tenant row, send, suppression or invocation is claimed.
- No live acceptance is claimed; the live clauses in `campaign-run.md` stay live-pending.
- Migration, module and test registration in the crate module lists, migration ledger and
  `docs/design/data/actions.json` landed in the integration pass (migration 0254; `sequence.*`
  registered at 1419 actions / 221 families); no live run is claimed and every live clause
  stays live-pending.
