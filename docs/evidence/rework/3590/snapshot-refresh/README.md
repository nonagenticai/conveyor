# Snapshot refresh evidence — 2026-12-24 (issue #3590 / #3350)

The design-pack-data bundle `4a205e3633cd04ed4fc63a79fd34c974c79fcebe` was installed and the derived records regenerated on
2026-12-24 (2026-12-24T09:27:52.722495+00:00, manifest git_sha 266bb7ac392a68036c5d448cc03b604bf4a7c1c3, migration {'description': 'tool row timeout backfill rls', 'version': 271}).
It carries 2,219 published outputs and supersedes the 2026-12-23 base.

## Follow-ups applied at the head

- `scripts/ci/tests/claims27.sh` pins 2,219 outputs; `scripts/ci/tests/programme_progress_docs.sh`
  names `study-snapshot-2026-12-24`; `scripts/ci/tests/test_audit_t13.py` and
  `docs/evidence/rework/T13/output-provenance.json` record the 45 T13 outputs (all with
  `provenance.commit` from the manifest git_sha).
- `docs/evidence/rework/3570/snapshot-refresh-residual.md` records the resolution with this bundle.
- `docs/evidence/conformance-baseline-blocker.json` `recorded_from`/reason updated to the fresh
  manifest (49 P0/P1 gaps measured, the same exact set as the blocker; the accepted baseline is
  untouched).
- `docs/decisions/0042-c1-d1-improvement-baseline.md` (sha256
  `77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811`, matching the live
  adr-0042 `content_sha256`) carried from the architecture-buildout lane: the fresh snapshot
  carries the 121-row ADR register including adr-0042/spec-d100, and without the source the
  register checker raised `adr_orphan_row adr-0042` (P1). With the source present
  `check-registers` reports 0 findings and the evidence ratchet does not grow; the ADR register
  pins are 42 sources / 109 rows (42 adr + 67 spec).
- `build.log` and `snapshot-build.log` are the `publish-data.sh --data-only` build output;
  `bundle-manifest.json`/`bundle-summary.json`/`bundle-README.md` preserve the bundle build
  record; `regen.log` is the regeneration run.
