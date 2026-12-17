# BLOG-PROGRAMME status and open gaps (2026-12-16)

Project `BLOG-PROGRAMME` `01a24d28-ff17-713e-9270-5e00b83ee86a` · issue #2854.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/BLOG-PROGRAMME.toml` (gate bound to `BLOG-PROGRAMME-capability-gate`).
- Check: `python3 -I scripts/check-blog-programme-gate.py --self-test`; source `docs/plans/blog/00-INDEX.md + docs/architecture/blog-programme/`; 1 gate clause, 6 sha256-pinned non-ignored seam tests, 10 area plans, plan checker and register check exit 0.
- Receipt: `docs/evidence/rework/BLOG-PROGRAMME.json` — `python3 scripts/verify-project.py --project BLOG-PROGRAMME --snapshot docs/design/data --evidence-dir docs/evidence/rework` reports green (1 check, 0 failures, 0 warnings, exit 0) against the fresh 2026-12-16 snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured (fresh snapshot `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z): 53 published outputs; `provenance.gate` recorded on 53/53; `provenance.owner` recorded on 53/53; `provenance.commit` recorded on 0/53; 0 pages render `Gate unrecorded`; 53/53 pages render `data-provenance-commit="unrecorded"`; 0 thin pages; 0 placeholder pages; 1 historical retrospective title (project-dossier, 636-word substantive body).
- Evidence: `docs/evidence/rework/BLOG-PROGRAMME/output-provenance.json` and `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and does not claim P2 passed; P2 is OPEN and not closed by this lane.

## P3 — live status matches measured truth: held open with gaps recorded

- Live write performed: `projects.update` via `scripts/programme-record.py --if-match 4` (input `docs/evidence/rework/BLOG-PROGRAMME/2026-12-16-projects-update-input.json`, evidence `docs/evidence/rework/BLOG-PROGRAMME/2026-12-16-status-hold.md`), exit 0.
- Live `projects.get` readback: `docs/evidence/rework/BLOG-PROGRAMME/2026-12-16-projects-get.json` — status `draft` version 5 (previously version 4, never closed), with `meta.acceptance_audit_unit=2854`, `meta.acceptance_audit_reason`, `meta.acceptance_audit_scope` and `meta.acceptance_audit_at=2026-12-16T17:52:00Z`.
- The row is held open (not closed) because P2 is OPEN; P3 is recorded OPEN with the gaps on the row and in this file, and closes only when P1 and P2 both pass.
