# WEBSITE-PROSPECTS — status reconciled to the measured acceptance (2026-12-16)

Unit #2910, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 rendered pages verified against the manifest).
- P1: `python3 scripts/verify-project.py --project WEBSITE-PROSPECTS --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → green: 2 checks, 0 failures, 0 warnings. The
  executable capability check `WEBSITE-PROSPECTS-capability-gate` passes: `python3 -I
  scripts/check-website-prospects-gate.py --self-test` → 3 clauses, 5 pinned non-ignored CRM
  capability tests, 6 CRM action declarations, 14 intake cards, epic
  `01a2759c-7411-7649-a805-2b907fe2e422`, accepted decision record, exit 0.
- P2: the one WEBSITE-PROSPECTS published output records its gate
  (`01a2759c-989d-773b-ab9f-eeb9179bc6de`) and owner `georgiedekker`, renders no
  `Gate unrecorded`, no placeholder and no thin body, but carries `provenance.commit: null`
  and renders `data-provenance-commit="unrecorded"` — the shared output-provenance mechanism
  is delivered by #2918 / the batch branch and is outside this unit's scope. Recorded in
  `docs/evidence/rework/WEBSITE-PROSPECTS/output-provenance.json`.
- The live row `01a260ea-fd7a-7009-ae83-c715ac36d787` was already `active` at version 4; it
  carried no recorded acceptance gaps.

## Governed action

`projects.update` via `scripts/programme-record.py` (`--if-match 4`), merging the measured
acceptance gaps into the row's `meta` — the row is held open (not closed) with the remaining
P2 gap recorded.

## Result — held open with gaps recorded (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 5, previously version 4) — held open, not closed
- `meta.acceptance_audit_unit`: `2910`
- `meta.acceptance_audit_reason`: the measured P1/P2 state (P1 `WEBSITE-PROSPECTS-capability-gate`
  passes and the receipt is green; P2 fails because `provenance.commit` is null on the
  output pending the shared mechanism #2918)
- `meta.acceptance_audit_scope`: the `WEBSITE-PROSPECTS-capability-gate` capability check and
  acceptance manifest stand; output commit provenance remains open pending #2918
- `meta.acceptance_audit_at`: `2026-12-16T17:52:23Z`
- all existing meta keys (`tranche`, `output_class`) were preserved by the merge.

The read-back is stored at `docs/evidence/rework/WEBSITE-PROSPECTS/2026-12-16-projects-get.json`
(`programme-record.py --check --quiet --action projects.get --input
'{"id":"01a260ea-fd7a-7009-ae83-c715ac36d787"}'`, exit 0). The issue's verify command
`python3 scripts/programme-record.py --check --action projects.get --input
'{"id":"01a260ea-fd7a-7009-ae83-c715ac36d787"}'` also exited 0 and read version 5, `active`.

## Remaining gaps recorded on the held-open row

- P1 passes: `acceptance/programme/WEBSITE-PROSPECTS.toml` binds
  `WEBSITE-PROSPECTS-capability-gate` (kind `command`, in `gate_checks`) to `python3 -I
  scripts/check-website-prospects-gate.py --self-test` — 3 gate clauses and 5 named CRM tests
  mapped and bound, 6 CRM action declarations and the crm_lead process type checked, exit 0;
  the refreshed receipt `docs/evidence/rework/WEBSITE-PROSPECTS.json` is green at 2 checks,
  0 failures, 0 warnings.
- P2 does not pass (shared-code gap): the one WEBSITE-PROSPECTS output carries a recorded gate
  and owner `georgiedekker`, renders no `Gate unrecorded`, and has no placeholder or thin
  body, yet carries `provenance.commit: null` and renders
  `data-provenance-commit="unrecorded"` until the shared output-provenance mechanism (#2918 /
  batch branch) lands and the snapshot bundle is republished. Measured in
  `docs/evidence/rework/WEBSITE-PROSPECTS/output-provenance.json`.
