# DESIGN-PUBLISH status and open gaps (2026-12-16)

Project `DESIGN-PUBLISH` `01a1d039-0d39-7414-b43c-450de170ffe1` · issue #2856.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/DESIGN-PUBLISH.toml` (gate bound to `DESIGN-PUBLISH-capability-gate`).
- Check: `python3 -I scripts/check-design-publish-gate.py` (clause-bound to `scripts/verify-project.py`'s
  `check_closure_outputs`, `check_closure_gate`, `gate_problem` and to the design pack's executed
  `docs/design/scripts/check-outputs.cjs` and `check-data.cjs`; `--self-test` 1 positive + 11 refusals).
- Review repair: the live delivery contract was re-issued under the published standing delegation
  `01a2757d-b30b-7256-990c-b6bed029befa` — `review-repair.md`.
- Receipt: `docs/evidence/rework/DESIGN-PUBLISH.json` — capability check, contract and review pass;
  the receipt remains red on `DESIGN-PUBLISH-artefact-standard` (`std-safe-epic-design-publish`,
  P1), `DESIGN-PUBLISH-rework` (`std-safe-epic-design-publish` and `seed_live_drift`, P1) and
  the aggregate `gate`, because the project is now active. Those reds are recorded honestly.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured on the fresh live snapshot: 48 published outputs; `provenance.gate` recorded on 48/48;
  `provenance.commit` recorded on 0/48 (48/48 render `data-provenance-commit="unrecorded"`);
  owner `georgiedekker` on 48/48; 48/48 pages exist; 0 pages carry TODO/TBD/placeholder markers;
  31/48 outputs are retrospective-titled bulk authoring; 4/48 are attachment-only rendered-svg pages.
- Evidence: `docs/evidence/rework/DESIGN-PUBLISH/p2-provenance-gap.json` and
  `docs/evidence/rework/DESIGN-PUBLISH/output-provenance.json`.
- Owner: **#4451**, since 2026-12-31. The current count is in `p2-provenance-gap.json`. The earlier
  owner #2918 (`issue/2918-output-provenance`, PR #2923) is closed; it was for recording commit
  provenance and making `check-outputs.cjs` require gate and commit.
  This lane does not touch its files and does not claim P2 passed. The 31 retrospective and 4 attachment-only outputs were not mass re-authored
  in this unit.

## P3 — live status matches measured truth: RECONCILED (row reopened, gaps recorded)

- Live `projects.get` read-back: `docs/evidence/rework/DESIGN-PUBLISH/2026-12-16-projects-get.json`
  — status `active` (version 15, reopened from `closed` version 14 by `projects.reopen`).
- `docs/evidence/rework/DESIGN-PUBLISH/projects-reopen.json` records the write and read-back;
  `status-reopen.md` records the reason, decision reference, cost and scope.
- The row is held open with the gaps recorded here; it closes only when P1 and P2 both pass.
