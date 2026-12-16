# S18 — output provenance measurement (2026-12-16)

Unit #2883, P2. Measured against the live snapshot bundle installed from
`refs/heads/design-pack-data` (`git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
`generated_at` `2026-12-16T14:38:59Z`) and the regenerated pack in `docs/design`.

- Index: `docs/design/docs/outputs.js` carries 33 outputs for S18
  (`01a1d039-0d30-7f95-9d93-30eaabfec6da`), including 2 closure-review outputs.
- Every output carries a non-empty recorded `provenance.gate` (33 distinct gates) and owner
  `georgiedekker`.
- Every page and index entry carries `provenance.commit = null` /
  `data-provenance-commit="unrecorded"` (33 outputs). No page renders `Gate unrecorded`, no
  page body matches a TODO/TBD/FIXME/placeholder token, and no page body is under the
  120-character thin threshold.
- 12 of 33 output titles record retrospective authoring (`(retrospective, ...)`, and the two
  2026-12-08 closure reviews); published rows are immutable and were not rewritten here.
- `node docs/design/scripts/check-outputs.cjs` → `check-outputs: 2167 page(s) and the index
  agree`, exit 0.
- The commit-provenance gap is the shared pack/provenance mechanism (#2918 / batch branch),
  not S18-local files; this unit does not edit shared pack files, the data bundle, or
  `check-outputs.cjs`. `scripts/ci/tests/test_audit_s18.py` records that every remaining
  provenance problem on S18 is only that shared commit gap, and refuses missing gate,
  test-owner, placeholder or thin pages in fixtures.
