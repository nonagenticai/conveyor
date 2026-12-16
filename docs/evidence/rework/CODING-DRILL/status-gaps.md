# CODING-DRILL status and open gaps (2026-12-16)

Project `CODING-DRILL` `01a266e5-f94a-7efa-ac45-bea03042b9b0` · issue #2855.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/CODING-DRILL.toml` (gate bound to `CODING-DRILL-capability-gate`).
- Check: `python3 scripts/check-coding-drill-gate.py`; source `docs/decisions/0035-coding-drill-decision-record.md`.
- Receipt: `docs/evidence/rework/CODING-DRILL.json` — `python3 scripts/verify-project.py --project CODING-DRILL` reports green (exit 0, 2 checks, 0 failures) against the fresh snapshot (`git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59.448137+00:00).

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured on the fresh snapshot: 1 published output; `provenance.gate` recorded on 1/1 (`01a2759c-956a-796b-9a4c-40dad1c9ef58`); `provenance.commit` recorded on 0/1 (`null`).
- Evidence: `docs/evidence/rework/CODING-DRILL/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed.

## P3 — live status matches measured truth: HELD OPEN with gaps recorded on the row

- Live `projects.get` readback: `docs/evidence/rework/CODING-DRILL/2026-12-16-projects-get.json` — status `active` (version 5), not closed while P2 is OPEN.
- Reconciled through the sanctioned live transport: `projects.update` (version 4 → 5) recorded `meta.acceptance_status = held-open`, `meta.acceptance_p1`, `meta.acceptance_p2` and `meta.acceptance_gaps` naming #2918 on the row, leaving status `active`. Receipt: `docs/evidence/rework/CODING-DRILL/2026-12-16-status-reconcile.md`.
- P3 closes only when P1 and P2 both pass; the row stays open with the P2 gap recorded.
