# M2 status and open gaps (2026-12-16)

Project `M2` `01a260f9-567f-7bf9-a803-d62df315f434` · issue #2859.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/M2.toml` (gate bound to `M2.2`).
- Check: `python3 scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2/architecture-design.md --require-model`; source `docs/plans/merqi/M0/briefs/M2-target-architecture.md`.
- Receipt: `docs/evidence/rework/M2.json` — `python3 scripts/verify-project.py --project M2` reports green (exit 0) against the snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 19 published outputs; `provenance.gate` recorded on 19/19; `provenance.commit` recorded on 0/19.
- Evidence: `docs/evidence/rework/M2/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: OPEN (held open, gaps recorded)

- Live `projects.get` readback: `docs/evidence/rework/M2/2026-12-16-projects-get.json` — status `paused` (not closed).
- The row is held open with the gaps recorded here; P3 closes only when P1 and P2 both pass and the live row is reconciled (a live write this lane did not perform).
