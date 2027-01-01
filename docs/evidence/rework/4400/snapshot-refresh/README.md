# Snapshot refresh evidence — 2026-12-31 (issue #4400)

The design-pack-data bundle `d93d77a9e1c328090da903cdc2de3097879631e2` carries the live record
snapshot at `generated_at` `2026-12-30T07:19:56.067332+00:00` and git_sha
`8d5494d8dd919e56a472a8fb45180325251dfb4c` (main at 2026-12-30), migration 332 `wbs dependency`,
tenant `nonagentic`: 21 data files and 2,717 docs pages, 2,716 published outputs, 371 governed
assets, 435 contracts (180 live, 174 superseded), 87 projects. The bundle is the database-derived
base `489687e8211bdeafaa6dd6c74851e86fefba9be6` plus `docs/design/data/rework.json` (298 open
packages derived from the same snapshot; the coordinator's commit) and its manifest entry. Its
manifest sha256 is
`60df5797027877b48307f06df172b7fc11d82cbce2831bb36e0583829e478a14` and the pin in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#4400`) names its child commit
`d93d77a9e1c328090da903cdc2de3097879631e2`; the manifest sha256 matches the bundle manifest.

## What this refresh changes

- `docs/evidence/design-pack-snapshot-pin.json`: moves from `0572b41fd0` (2,279 outputs,
  `generated_at` 2026-12-29T11:45:22Z) to `d93d77a9e1` (2,716 outputs, `generated_at`
  2026-12-30T07:19:56Z, manifest sha256 `60df5797…`).
- `docs/evidence/claims.json`: rebuilt with `scripts/verify-claims.py --build` against the 2,716
  published outputs (4,455 rows: 991 PROVEN / 3,458 UNPROVEN / 5 HONEST-EMPTY / 1 MISSING; every
  verdict has its evidence, 0 source claims await intake). `verify-claims.py --check` exits 0.
- `docs/evidence/rework/<KEY>.json`: project receipts regenerated with
  `scripts/verify-project.py --all` against the installed bundle (snapshot
  `8d5494d8dd919e56a472a8fb45180325251dfb4c`) with the SSH transport configured for the
  governance checks. `docs/evidence/rework/<KEY>/scenario-runs.json` re-recorded with
  `scripts/ci/scenario_runs.py` for all 39 projects that declare scenarios (T10 via its issue
  body's `Verify:` lines) at source `1017fb4db345`.
- `docs/evidence/rework/T13/output-provenance.json` and
  `docs/evidence/rework/P0/2026-12-16-outputs-provenance.json` re-measured over the new pack
  (T13 check-outputs stdout `2716 page(s) and the index agree`; P0 210 outputs, 0 placeholders,
  0 test-identity owners).
- `docs/evidence/rework/{BLOG-PROGRAMME,M0,WEBSITE-PROSPECTS,S00,S01,T0}/output-provenance.json`
  re-measured where the live record added outputs (M0 16→20, WEBSITE-PROSPECTS 1→15, S00 38→39,
  S01 34→35, T0 36→41); T13/P0/other per-project evidencing keeps its schema.
- `docs/evidence/closure-open-items.json`: re-seeded from the built pack (142 closure reviews,
  445 items) with the live issue list, the snapshot's embedded issue registry and the owners
  supplement. The 23 conformance closure-debt reviews the 2026-12-29/30 live record added carry
  no dedicated issue; `scripts/closure-open-items.py` records them in its explicit HISTORICAL
  dispositions (items tracked by the rework register and standards findings ledger) and falls
  through to that disposition when an item cites a closed issue. `--check` exits 0.
- `docs/evidence/choice-analysis/shortcut-register.{json,md}`: rebuilt with
  `scripts/build-choice-analysis.py --snapshot docs/design/data --write` (14 findings; documents
  metric 2,716).
- `docs/evidence/conformance-baseline.json`: re-accepted over the clean bundle export with
  `scripts/audit-programme-conformance.py --accept-baseline` — 812 P0/P1 entries (59 P0 / 753
  P1), bound to snapshot `8d5494d8dd…` / manifest sha256 `60df5797…` / 2,716 outputs; the growth
  from 475 reflects the live record's 2026-12-29/30 work packages, projects, outputs and
  closure reviews (scenario_unverified, work_package_dor_unmet, etc.).
- `docs/evidence/study-snapshot-2026-12-31/`: the re-measure (2,716 of 2,716 documents, 371
  governed assets, 435 contracts: 180 live and 174 superseded, 87 projects — 5 closed, 76
  active, 4 paused, 1 draft, 1 archived — 1 authorised / 13 planned / 4 retired tranches, 44
  benefit profiles, 75 benefit measurements).
- `docs/design/Program_Architecture_and_Benefits_Realization.md` §5/§7/§8, the study evidence
  README, `docs/plans/PROGRAMME-PROGRESS.md` and the snapshot-derived test pins follow the new
  record (`scripts/ci/tests/snapshot_refresh_2026_12_31.sh` RREFRESH2.P1–P4,
  `scripts/ci/tests/study_snapshot_2026_12_31.sh` R1750.P1–P3, `claims27.sh`, `wave2_acceptance_truth.sh`,
  `safet_tranches_15_17.sh`, the audit test pins and `arch_closure_followup.sh`).
- The residual note `docs/evidence/rework/3570/snapshot-refresh-residual.md` records this
  refresh.

`manifest.json` in this directory is the refresh summary (bundle commit, manifest sha256, source
hashes, counts); `bundle-manifest.json` is the bundle's own `manifest.json` (matching the pin).
