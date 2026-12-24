# T20 — status reconciled to the measured acceptance (2026-12-16)

Unit #2902, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 rendered pages verified against the manifest).
- P1: `python3 scripts/verify-project.py --project T20 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → green: 12 checks, 0 failures, 0 warnings. The new
  executable capability check `T20-chain-gate` passes: `python3 -I
  scripts/check-t20-chain-gate.py --self-test` → `8 clauses and 23 tests are mapped and bound`,
  exit 0.
- P2: every T20 published output records its gate and owner `georgiedekker`, no page renders
  `Gate unrecorded`, no page carries a placeholder or a thin body, but all 20 of 20 outputs
  carry `provenance.commit: null` and render `data-provenance-commit="unrecorded"` — the shared
  output-provenance mechanism is delivered by #2918 / the batch branch and is outside this
  unit's scope. One of 20 outputs (project-dossier) keeps a historical retrospective title
  marker but carries a substantive 265-word body with no placeholder. Recorded in
  `docs/evidence/rework/T20/output-provenance.json`.
- The live row `01a249bc-6380-7de8-bf09-8367397aa880` was already `active` at version 1; it
  carried no recorded acceptance gaps.

## Governed action

`projects.update` via `scripts/programme-record.py` (`--if-match 1`), merging the measured
acceptance gaps into the row's `meta` — the row is held open (not closed) with the remaining
P2 gap recorded.

## Result — held open with gaps recorded (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 2, previously version 1) — held open, not closed
- `meta.acceptance_audit_unit`: `2902`
- `meta.acceptance_audit_reason`: the measured P1/P2 state (P1 `T20-chain-gate` passes and the
  receipt is green; P2 fails because `provenance.commit` is null on all 20 outputs pending the
  shared mechanism #2918)
- `meta.acceptance_audit_scope`: the `T20-chain-gate` capability check and acceptance manifest
  stand; output commit provenance remains open pending #2918
- `meta.acceptance_audit_at`: `2026-12-16T17:35:00Z`
- all existing meta keys (`gate`, `tranche`, `issues`, `depends_on`, `expected_outputs`,
  `closure_outputs`, `plan`, `plan_status`, `status_source`, `track`, `adm_phase`) were
  preserved by the merge.

The read-back is stored at `docs/evidence/rework/T20/2026-12-16-projects-get.json`
(`programme-record.py --check --quiet --action projects.get --input
'{"id":"01a249bc-6380-7de8-bf09-8367397aa880"}'`, exit 0). The issue's verify command
`python3 scripts/programme-record.py --check --action projects.get --input
'{"id":"01a249bc-6380-7de8-bf09-8367397aa880"}'` also exited 0 and read version 2, `active`.

## Remaining gaps recorded on the held-open row

- P1 passes: `acceptance/programme/T20.toml` binds `T20-chain-gate` (kind `command`, in
  `gate_checks`) to `python3 -I scripts/check-t20-chain-gate.py --self-test` — 8 gate clauses
  and 23 named tests mapped and bound, exit 0; the refreshed receipt
  `docs/evidence/rework/T20.json` is green at 12 checks, 0 failures, 0 warnings.
- P2 does not pass (shared-code gap): all 20 T20 outputs carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded`, no placeholder or thin page is present,
  yet 20/20 carry `provenance.commit: null` and render `data-provenance-commit="unrecorded"`
  until the shared output-provenance mechanism (#2918 / batch branch) lands and the snapshot
  bundle is republished. Measured in `docs/evidence/rework/T20/output-provenance.json`.
