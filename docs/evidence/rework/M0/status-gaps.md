# M0 status and open gaps (2026-12-16)

Project `M0` `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` · issue #2858.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/M0.toml` (gate bound to `M0-definition-set-gate`).
- Check: `python3 scripts/check-m0-definition-set-gate.py`; source `docs/plans/merqi/M0-programme-registration.md + docs/plans/merqi/M0/`.
- Receipt: `docs/evidence/rework/M0.json` — `python3 scripts/verify-project.py --project M0` reports green (exit 0) against the snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 16 published outputs; `provenance.gate` recorded on 16/16; `provenance.commit` recorded on 0/16.
- Evidence: `docs/evidence/rework/M0/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: OPEN (held open, gaps recorded)

- Live `projects.get` readback: `docs/evidence/rework/M0/2026-12-16-projects-get.json` — status `active` (not closed).
- The row is held open with the gaps recorded here; P3 closes only when P1 and P2 both pass and the live row is reconciled (a live write this lane did not perform).
