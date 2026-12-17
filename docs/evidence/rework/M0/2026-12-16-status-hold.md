# M0 — status reconciled to the measured acceptance (2026-12-16)

Unit #2858, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 rendered pages verified against the manifest).
- P1: `python3 scripts/verify-project.py --project M0 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → green: 2 checks, 0 failures, 0 warnings. The
  executable capability check `M0-definition-set-gate` passes: `python3 -I
  scripts/check-m0-definition-set-gate.py --self-test` → `2 clauses and 10 scenarios are
  mapped and bound`, exit 0.
- P2: all 16 M0 published outputs record their gate and owner `georgiedekker`, no page
  renders `Gate unrecorded`, no page carries an uppercase placeholder marker or a thin body (one lowercase prose use of the word "placeholder" in the brief-template governance
  text is not placeholder content). All 16 of 16 outputs carry `provenance.commit: null` and
  render `data-provenance-commit="unrecorded"` — the shared output-provenance mechanism is
  delivered by #2918 / the batch branch and is outside this unit's scope. One of 16 outputs
  (project-dossier) keeps a historical retrospective title marker from issue #1485 but
  carries a substantive 283-word body with no placeholder. Recorded in
  `docs/evidence/rework/M0/output-provenance.json`.
- The live row `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` was already `active` at version 2; it
  carried no recorded acceptance gaps.

## Governed action

`projects.update` via `scripts/programme-record.py` (`--if-match 2`), merging the measured
acceptance gaps into the row's `meta` — the row is held open (not closed) with the remaining
P2 gap recorded:

```
# with the estate transport env set (host and key are documented on the machine, not here)
python3 scripts/programme-record.py \
  --action projects.update \
  --input @/tmp/2858-m0-projects-update.json \
  --if-match 2 \
  --read-action projects.get \
  --read-input '{"id":"01a249bc-6ac5-7a1d-afc3-1dca46207ebf"}' \
  --evidence docs/evidence/rework/M0/2026-12-16-status-hold.md
```

## Result — held open with gaps recorded (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 3, previously version 2) — held open, not closed
- `meta.acceptance_audit_unit`: `2858`
- `meta.acceptance_audit_reason`: the measured P1/P2 state (P1 `M0-definition-set-gate`
  passes and the receipt `docs/evidence/rework/M0.json` is green with 2 checks; P2 fails
  because `provenance.commit` is null on all 16 outputs pending the shared mechanism #2918)
- `meta.acceptance_audit_scope`: the `M0-definition-set-gate` capability check and acceptance
  manifest stand; output commit provenance remains open pending #2918
- `meta.acceptance_audit_at`: `2026-12-16T17:50:40Z`
- all existing meta keys (`gate`, `tranche`, `issues`, `depends_on`, `expected_outputs`,
  `closure_outputs`, `plan`, `plan_status`, `status_source`, `track`, `adm_phase`,
  `measured_status`, `proof_status`) were preserved by the merge.

The read-back is stored at `docs/evidence/rework/M0/2026-12-16-projects-get.json`
(`programme-record.py --check --quiet --action projects.get --input
'{"id":"01a249bc-6ac5-7a1d-afc3-1dca46207ebf"}'`, exit 0). The issue's verify command
`python3 scripts/programme-record.py --check --action projects.get --input
'{"id":"01a249bc-6ac5-7a1d-afc3-1dca46207ebf"}'` also exited 0 and read version 3, `active`.

## Remaining gaps recorded on the held-open row

- P1 passes: `acceptance/programme/M0.toml` binds `M0-definition-set-gate` (kind `command`,
  in `gate_checks`) to `python3 -I scripts/check-m0-definition-set-gate.py --self-test` — 2
  gate clauses and 10 named scenarios mapped and bound, exit 0; the refreshed receipt
  `docs/evidence/rework/M0.json` is green at 2 checks, 0 failures, 0 warnings.
- P2 does not pass (shared-code gap): all 16 M0 outputs carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded`, no placeholder or thin page is present,
  yet 16/16 carry `provenance.commit: null` and render `data-provenance-commit="unrecorded"`
  until the shared output-provenance mechanism (#2918 / batch branch) lands and the snapshot
  bundle is republished. Measured in `docs/evidence/rework/M0/output-provenance.json`.
