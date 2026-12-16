# M2 — status reconciled to the measured acceptance (2026-12-16)

Unit #2859, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate and commit
recorded) pass; otherwise the row is reopened or held open with the remaining gaps recorded.

## Measured state before the action

- Installed snapshot bundle from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`;
  snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project M2 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → green: 6 checks, 0 failures. The declared gate is discharged by `M2-design-gate`
  (`python3 -I scripts/check-m2-design-gate.py --self-test`: 4 clauses mapped to 8 bound
  checks/records) together with the brief's five Verify checks `M2.1`–`M2.5`. P1 passes.
- P2 does not pass: 19 published outputs; `provenance.gate` recorded on 19/19, owner
  `georgiedekker`; `provenance.commit` is `null` on 0/19 (each page renders `data-provenance-commit="unrecorded"`),
  pending the shared output-provenance mechanism (#2918 / PR #2923). No output is retrospective
  or a TODO/placeholder; the three architecture-artifact-instance pages are legitimate SVG
  renders with attachments. Evidence: `docs/evidence/rework/M2/p2-provenance-gap.json`.
- Live `projects.get` readback (before the write): project
  `01a260f9-567f-7bf9-a803-d62df315f434`, key `M2`, status `paused`, version 6; not closed.

## Governed action

`projects.update` through `scripts/programme-record.py`, at `--if-match 6`, merging one
non-programme-owned `meta` key `acceptance_reconciliation` that records the measured P1, P2
and P3 state on the live row. The status is not changed: `paused` is held open, and the row
cannot close while P1 and P2 do not both pass.

## Result — reconciled, held open (read-back verified)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --action projects.update \
  --input @/tmp/m2-reconcile-2859-input.json \
  --read-action projects.get \
  --read-input '{"id":"01a260f9-567f-7bf9-a803-d62df315f434"}' \
  --if-match 6 \
  --evidence docs/evidence/rework/M2/2026-12-16-status-reconciliation.md
```

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `paused` (unchanged; version 7, previously version 6) — held open, not closed
- `meta.acceptance_reconciliation`: the measured P1/P2/P3 state (`issue` 2859, `measured_on`
  2026-12-16, `manifest` `acceptance/programme/M2.toml`, `p1` green: `M2-design-gate` and
  `M2.1`–`M2.5` pass, `p2` OPEN: 19 outputs with gate 19/19 and commit 0/19 pending shared
  #2918, `p3` held open at status paused, and the remaining gap listed)
- every pre-existing `meta` key is preserved unchanged

The post-write read-back, fetched with the issue's Verify command
`python3 scripts/programme-record.py --check --action projects.get --input '{"id":"01a260f9-567f-7bf9-a803-d62df315f434"}'`
(exit 0), is stored at `docs/evidence/rework/M2/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the row

- P2 (OPEN): output commit provenance — 19/19 M2 outputs carry `provenance.commit=null`
  (`data-provenance-commit="unrecorded"`), pending the shared output-provenance mechanism
  (#2918 / PR #2923). No M2 output is retrospective, TODO or a placeholder.
- P3: the row remains `paused` (held open) and closes only when P1 and P2 both pass.
