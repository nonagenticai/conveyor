# S06 — output provenance check (2026-12-16)

Unit #2868, P2. Measured against the installed live snapshot bundle
`refs/heads/design-pack-data` at `e399b0e908221b11c44ce4db6040e431d34720c8`
(`docs/design/data/manifest.json` `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
`generated_at` 2026-12-16T14:38:59Z).

## Measured state

- 34 published outputs for S06 (`project_id` `01a1d039-0d2a-7007-bcd8-29bb24f36b54`).
- 34 of 34 carry a recorded non-empty `provenance.gate` (a published gate/approval id) and
  owner `georgiedekker` (no test account).
- 0 pages render `Gate unrecorded`.
- 0 pages carry placeholder text (`TODO`/`TBD`/`FIXME`/`PLACEHOLDER`) and 0 are thin
  (shortest rendered body 592 chars); the two thin/TODO placeholders measured by the
  2026-12-16 audit are gone in this bundle.
- 34 of 34 pages carry `data-provenance-commit="unrecorded"` and 34 of 34 index entries have
  `provenance.commit: null`.
- 7 output titles carry "(retrospective, ...)" (re-authored records, not placeholders; the
  precedent T16 check likewise does not fail a retrospective title when the body and
  provenance are real).

## Remaining gap — shared-code, not this unit

The missing `provenance.commit` is the shared pack publisher gap delivered by issue #2918 /
the batch branch (`d2427cfadf`, "pack: output provenance records the snapshot commit and the
gate is required"): it passes the snapshot commit into `render_outputs` and backfills legacy
pack entries from `manifest.json`'s `git_sha` in `build-design-pack.sh`, and extends
`check-outputs.cjs`. Those shared files (`crates/pack/*`, `scripts/ci/build-design-pack.sh`,
`scripts/ci/design-pack.sh`, `docs/design/scripts/check-outputs.cjs`,
`scripts/normalize-outputs-provenance.py`) are outside this unit's file scope and are not
edited here.

`node docs/design/scripts/check-outputs.cjs` on this branch exits 0 (`check-outputs: 2167
page(s) and the index agree`). `scripts/ci/tests/test_audit_s06.py` enforces the gate, owner
and page-body rules now and records this commit gap as a measured note until the shared
mechanism lands.
