# Study snapshot — 2026-12-07 (re-measure)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the deployed image and binary digests, the
snapshot manifest's git sha and migration, and the sha256 of the four source projections
(`programme.json`, `msp.json`, `architecture.json`, `artefacts.json`), each serialized as canonical
JSON (sorted keys, compact separators, UTF-8, no trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it; the binary digest and the container's
build sha bind the projection to the engine that produced it.

This directory is a re-measure of 2026-12-07 taken after the build that projects the three sections
this unit added — `architecture.iterations`, `msp.benefit_dependencies`,
`msp.plan_bindings` — together with the stream matrix. It supersedes the 07:21:09Z read of the same
day (`docs/evidence/study-snapshot-2026-12-07/`), which was served by the previous build
(`794b936a8`; its matrix read 0/0/17/55, and the three sections had no public projection). The
figures are derived from the served snapshot alone; no live database read produces any figure.

The snapshot was fetched fresh from the live public route
`https://conveyor.nonagentic.ai/design/data/snapshot.js` at 09:54Z on 2026-12-07, served by the
deployed image `ghcr.io/nonagenticai/conveyor@sha256:0c30c8fb…`; the serving container reports
`CONVEYOR_GIT_SHA` `fd9d8b7fd…` and binary sha256 `d4c62985…`. The manifest's migration is the live
primary's at the read instant. No database URL, host name or secret is recorded here.

The read instant is **2026-12-07T09:54:41Z** (the fetch's completion; `figures.json`'s
`measured_at`). The manifest's `generated_at` (2026-12-06T23:49:19Z) is the record's newest-document
stamp (#1158), not the read time; the served pack's `deployed_at` is 2026-12-07T09:29:31Z.

## Derivation

Every figure is a count over the snapshot files; no count is typed from memory.

| Figure | Source |
|---|---|
| `projects.*` | `programme.json` `projects[]`: `status`; `meta.adm_phase`; `programme_stage`; `meta.plateau` |
| `tranches.*` | `msp.json` `tranches[]` (`state`, `number`) and `tranche_reviews[]` (`decision`) |
| `benefits.*` | `msp.json` `benefit_profiles[]` (`status`), `benefit_links`, `benefit_measurements`, `benefit_transitions`, `benefit_realisation[]` (`state`) |
| `contracts.*` | `architecture.json` `contracts[]` (`status`, `kind`, `project_id`), `compliance_reviews[]` (`level`, `contract_id`) |
| `registers.*` | `msp.json` `register_items[]`, grouped by `kind` and `status` |
| `artefacts.*` | `artefacts.json` `governed_assets[]` (kinds ending `_strategy`; `benefits_realization_plan`) and `documents[]` (`published_at`) |
| `p0_definition_set.*` | P0's `meta.expected_outputs` and `meta.closure_outputs` against the published documents on P0 |
| `streams.*` | `msp.json` `stream_matrix` (`streams`, `cells`, `tranches`, `unassigned`) |
| `iterations.*` | `architecture.json` `architecture.iterations` (`iterations[]`): `total`; `focus_cells` is the sum of `len(row["focus"])` over the snapshot's iteration rows — the served projection, never the read action's dense 36-cell view |
| `benefit_dependencies.total` | `msp.json` `msp.benefit_dependencies` (`benefit_dependencies[]`): `total` |
| `plan_bindings.total` | `msp.json` `msp.plan_bindings` (`plan_bindings[]`): `total` |

`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.

## Freshness

`scripts/ci/check-study-freshness.py --live` recomputes these figures from the live public
snapshot (`/design/data/snapshot.js`) and fails when any of them differs from this directory's
`figures.json`; the scheduled acceptance run (`acceptance.yml`) invokes it daily (#1708). A
difference is answered by a re-measure with the procedure above — never by editing these figures.
