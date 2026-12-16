# WEBSITE-PROSPECTS status and open gaps (2026-12-16)

Project `WEBSITE-PROSPECTS` `01a260ea-fd7a-7009-ae83-c715ac36d787` · issue #2910.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/WEBSITE-PROSPECTS.toml` (gate bound to `WEBSITE-PROSPECTS-capability-gate`).
- Check: `python3 -I scripts/check-website-prospects-gate.py --self-test`; binds the three gate
  clauses to five sha256-pinned non-ignored CRM capability tests in
  `crates/actions/tests/crm_write_path.rs` (pin in `test-pins.json`), six CRM action
  declarations, the `crm_lead` process type, the snapshot row/board cards, the epic output and
  ADR 0039.
- Receipt: `docs/evidence/rework/WEBSITE-PROSPECTS.json` — `python3 scripts/verify-project.py --project WEBSITE-PROSPECTS` reports green (exit 0) against the fresh snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 1 published output; `provenance.gate` recorded on 1/1; `provenance.commit` recorded on 0/1; 0 pages render `Gate unrecorded`, 0 placeholder, 0 thin.
- Evidence: `docs/evidence/rework/WEBSITE-PROSPECTS/output-provenance.json` and `p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: HELD OPEN, gaps recorded on the live row

- Governed action: `projects.update` via `scripts/programme-record.py` (`--if-match 4`) merged
  `meta.acceptance_audit_*` onto the live row; status stays `active` (version 5).
- Live `projects.get` readback: `docs/evidence/rework/WEBSITE-PROSPECTS/2026-12-16-projects-get.json`
  — status `active` (not closed), acceptance gaps recorded in `meta`.
- P3 closes only when P1 and P2 both pass; the row is held open with the remaining P2 shared-code gap recorded (see `2026-12-16-status-hold.md`).
