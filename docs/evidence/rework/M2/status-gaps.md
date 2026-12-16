# M2 status and open gaps (2026-12-16)

Project `M2` `01a260f9-567f-7bf9-a803-d62df315f434` · issue #2859.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/M2.toml` (declared gate bound to `M2-design-gate` plus the
  brief's five Verify checks `M2.1`–`M2.5`).
- Check: `python3 -I scripts/check-m2-design-gate.py --self-test` — 4 gate clauses mapped to
  8 bound checks/records (M2.1–M2.5, `scripts/ci/check-m2-coverage.py`, snapshot contract and
  approved typed artefacts), exit 0; and
  `python3 scripts/verify-project.py --project M2 --snapshot docs/design/data --evidence-dir docs/evidence/rework`.
- Receipt: `docs/evidence/rework/M2.json` — 6 checks, 0 failures, verdict green (exit 0)
  against snapshot `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64` (generated 2026-12-16T14:38:59Z).

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured on the fresh bundle (`design-pack-data` `e399b0e90822`): 19 published outputs;
  `provenance.gate` recorded on 19/19, owner `georgiedekker`; `provenance.commit` recorded on
  0/19 (`data-provenance-commit="unrecorded"` on every page); 0 retrospective; 0 TODO or
  placeholder pages (the 3 `architecture-artifact-instance` pages are legitimate SVG renders
  with attachments).
- Evidence: `docs/evidence/rework/M2/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance
  and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files and
  does not claim P2 passed.

## P3 — live status matches measured truth: RECONCILED (row held open with gaps recorded)

- Live `projects.get` read-back after the governed write:
  `docs/evidence/rework/M2/2026-12-16-projects-get.json` — status `paused`, version 7.
- Governed action: `projects.update` at If-Match 6 via `scripts/programme-record.py` (exit 0),
  merging `meta.acceptance_reconciliation` with the measured P1/P2/P3 state and remaining gaps;
  status is not closed. Evidence: `docs/evidence/rework/M2/2026-12-16-status-reconciliation.md`.
- P3 closes only when P1 and P2 both pass; the row remains held open (`paused`) on the recorded
  P2 gap.
