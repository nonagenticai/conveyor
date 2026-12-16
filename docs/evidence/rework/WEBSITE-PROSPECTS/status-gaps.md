# WEBSITE-PROSPECTS status and open gaps (2026-12-16)

Project `WEBSITE-PROSPECTS` `01a260ea-fd7a-7009-ae83-c715ac36d787` · issue #2910.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/WEBSITE-PROSPECTS.toml` (gate bound to `WEBSITE-PROSPECTS-capability-gate`).
- Check: `python3 scripts/check-website-prospects-gate.py`; source `docs/decisions/0039-website-prospects-decision-record.md`.
- Receipt: `docs/evidence/rework/WEBSITE-PROSPECTS.json` — `python3 scripts/verify-project.py --project WEBSITE-PROSPECTS` reports green (exit 0) against the snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 1 published outputs; `provenance.gate` recorded on 1/1; `provenance.commit` recorded on 0/1.
- Evidence: `docs/evidence/rework/WEBSITE-PROSPECTS/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: OPEN (held open, gaps recorded)

- Live `projects.get` readback: `docs/evidence/rework/WEBSITE-PROSPECTS/2026-12-16-projects-get.json` — status `active` (not closed).
- The row is held open with the gaps recorded here; P3 closes only when P1 and P2 both pass and the live row is reconciled (a live write this lane did not perform).
