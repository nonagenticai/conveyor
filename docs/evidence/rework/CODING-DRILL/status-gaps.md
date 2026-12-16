# CODING-DRILL status and open gaps (2026-12-16)

Project `CODING-DRILL` `01a266e5-f94a-7efa-ac45-bea03042b9b0` · issue #2855.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/CODING-DRILL.toml` (gate bound to `CODING-DRILL-capability-gate`).
- Check: `python3 scripts/check-coding-drill-gate.py`; source `docs/decisions/0035-coding-drill-decision-record.md`.
- Receipt: `docs/evidence/rework/CODING-DRILL.json` — `python3 scripts/verify-project.py --project CODING-DRILL` reports green (exit 0) against the snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 1 published outputs; `provenance.gate` recorded on 1/1; `provenance.commit` recorded on 0/1.
- Evidence: `docs/evidence/rework/CODING-DRILL/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: OPEN (held open, gaps recorded)

- Live `projects.get` readback: `docs/evidence/rework/CODING-DRILL/2026-12-16-projects-get.json` — status `active` (not closed).
- The row is held open with the gaps recorded here; P3 closes only when P1 and P2 both pass and the live row is reconciled (a live write this lane did not perform).
