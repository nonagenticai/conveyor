# BLOG-PROGRAMME — status reconciled to the measured acceptance (2026-12-16)

Unit #2854, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 docs pages verified against the manifest).
- P1: `python3 scripts/verify-project.py --project BLOG-PROGRAMME --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → green: 1 check, 0 failures, 0 warnings. The executable
  capability check `BLOG-PROGRAMME-capability-gate` passes: `python3 -I
  scripts/check-blog-programme-gate.py --self-test` → `ok: BLOG-PROGRAMME gate — 1 clause,
  6 pinned seam tests (not ignored), 10 area plans, plan checker exit 0, register check exit 0`,
  exit 0.
- P2: every BLOG-PROGRAMME published output records its gate and owner `georgiedekker`, no page
  renders `Gate unrecorded`, no page carries a placeholder or a thin body, but all 53 of 53
  outputs carry `provenance.commit: null` and render
  `data-provenance-commit="unrecorded"` — the shared output-provenance mechanism is delivered
  by #2918 / the batch branch and is outside this unit's scope. One of 53 outputs
  (project-dossier, `01a2759b-5fb9-7309-8ce1-4f4e8db5334b`) keeps a historical retrospective
  title marker but carries a substantive 636-word body with no placeholder. Recorded in
  `docs/evidence/rework/BLOG-PROGRAMME/output-provenance.json` and
  `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json`.
- The live row `01a24d28-ff17-713e-9270-5e00b83ee86a` was `draft` at version 4 (not closed);
  it carried no recorded acceptance gaps. No Phase-G delivery contract or review exists for
  this project (`docs/design/data/architecture.json`: 0 contracts, 0 compliance reviews).

## Governed action

`projects.update` via `scripts/programme-record.py` (`--if-match 4`), merging the measured
acceptance gaps into the row's `meta` — the row is held open (not closed) with the remaining
P2 gap recorded.

## Result — held open with gaps recorded (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `draft` (version 5, previously version 4) — held open, not closed
- `meta.acceptance_audit_unit`: `2854`
- `meta.acceptance_audit_reason`: the measured P1/P2 state (P1 `BLOG-PROGRAMME-capability-gate`
  passes and the receipt is green; P2 fails because `provenance.commit` is null on all 53
  outputs pending the shared mechanism #2918)
- `meta.acceptance_audit_scope`: the `BLOG-PROGRAMME-capability-gate` capability check and
  acceptance manifest stand; output commit provenance remains open pending #2918
- `meta.acceptance_audit_at`: `2026-12-16T17:52:00Z`
- all existing meta keys (`gate`, `tranche`, `issues`, `depends_on`, `expected_outputs`,
  `closure_outputs`, `plan`, `plan_status`, `status_source`, `track`, `desired_outcome`,
  `expected_outputs`, `measured_status`, `output_class`, `problem_statement`, `roadmap`,
  `adm_phase_note`) were preserved by the merge.

The read-back is stored at `docs/evidence/rework/BLOG-PROGRAMME/2026-12-16-projects-get.json`
(`programme-record.py --check --quiet --action projects.get --input
'{"id":"01a24d28-ff17-713e-9270-5e00b83ee86a"}'`, exit 0). The issue's verify command
`python3 scripts/programme-record.py --check --action projects.get --input
'{"id":"01a24d28-ff17-713e-9270-5e00b83ee86a"}'` also exited 0 and read version 5, `draft`.

## Remaining gaps recorded on the held-open row

- P1 passes: `acceptance/programme/BLOG-PROGRAMME.toml` binds
  `BLOG-PROGRAMME-capability-gate` (kind `command`, in `gate_checks`) to `python3 -I
  scripts/check-blog-programme-gate.py --self-test` — 1 gate clause and 6 sha256-pinned,
  non-ignored production-seam tests bound, 10 area plans present, plan checker and register
  check exit 0; the refreshed receipt `docs/evidence/rework/BLOG-PROGRAMME.json` is green
  at 1 check, 0 failures, 0 warnings.
- P2 does not pass (shared-code gap): all 53 BLOG-PROGRAMME outputs carry a recorded gate and
  owner `georgiedekker`, no page renders `Gate unrecorded`, no placeholder or thin page is
  present, yet 53/53 carry `provenance.commit: null` and render
  `data-provenance-commit="unrecorded"` until the shared output-provenance mechanism (#2918 /
  batch branch) lands and the snapshot bundle is republished. Measured in
  `docs/evidence/rework/BLOG-PROGRAMME/output-provenance.json` and
  `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json`.
