# BLOG-PROGRAMME status and open gaps (2026-12-16)

Project `BLOG-PROGRAMME` `01a24d28-ff17-713e-9270-5e00b83ee86a` · issue #2854.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/BLOG-PROGRAMME.toml` (gate bound to `BLOG-PROGRAMME-capability-gate`).
- Check: `python3 scripts/check-blog-programme-gate.py`; source `docs/plans/blog/00-INDEX.md + docs/architecture/blog-programme/`.
- Receipt: `docs/evidence/rework/BLOG-PROGRAMME.json` — `python3 scripts/verify-project.py --project BLOG-PROGRAMME` reports green (exit 0) against the snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 53 published outputs; `provenance.gate` recorded on 53/53; `provenance.commit` recorded on 0/53.
- Evidence: `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: OPEN (held open, gaps recorded)

- Live `projects.get` readback: `docs/evidence/rework/BLOG-PROGRAMME/2026-12-16-projects-get.json` — status `draft` (not closed).
- The row is held open with the gaps recorded here; P3 closes only when P1 and P2 both pass and the live row is reconciled (a live write this lane did not perform).
