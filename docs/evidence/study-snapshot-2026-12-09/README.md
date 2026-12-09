# Study snapshot — 2026-12-09

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the deployed image and binary digests, the
snapshot's git sha and the deployed tree's migration at the read instant, and the sha256 of the
four source projections
(`programme.json`, `msp.json`, `architecture.json`, `artefacts.json`), each serialized as canonical
JSON (sorted keys, compact separators, UTF-8, no trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it; the binary digest and the container's
build sha bind the projection to the engine that produced it.

This directory is the re-measure the daily freshness check demanded after the record moved on
2026-12-09. The register repair (#1943) re-dated the overdue issue and risk rows and closed three on
evidence; its pack was installed on `refs/heads/design-pack-live`, and the day's landings — the
merge-gate fix (#1939), the readiness cache (#1918), the PMO review cadence (#1944) and the register
review (#1943's PR) — rolled into main. Against the 2026-12-07T21:22Z read, the record now carries
**1,785** documents (up 1) and **277** governed assets (up 4); **56** projects (45→49 closed,
8→5 active), a fourth project without a live contract
(`CONVEYOR-1921-SRE-GRANT-PROBE`, alongside `BLOG-PROGRAMME`, `M0` and `S06a`), and a second
project with no ADM phase or programme stage; the issue register reads **93 open and 19 closed**
(from 96 and 16); one stream cell is unassigned. The benefits, tranches, contracts, iterations,
benefit dependencies and plan bindings are unchanged.

The snapshot was fetched fresh from the live public route
`https://conveyor.nonagentic.ai/design/data/snapshot.js` at 15:12Z on 2026-12-09, served by the
deployed image `ghcr.io/nonagenticai/conveyor@sha256:5c8971bc…`; the serving container reports
`CONVEYOR_GIT_SHA` `f823ff9ba…` and binary sha256 `1aad65b5…`. The migration (156, review item) is
the deployed tree's highest at that commit: the served projection carries no manifest field and the
evidence records the deployment's own tree rather than a database read. No database URL, host name
or secret is recorded here.

The read instant is **2026-12-09T15:12:08Z** (the fetch's completion; `figures.json`'s
`measured_at`). The manifest's `generated_at` (2026-12-08T19:40:29Z) is the record's
newest-document stamp (#1158), not the read time; the deployed build's `CONVEYOR_BUILD_TIME` is
2026-12-09T14:47:19Z and the serving pods started at 15:07–15:09Z.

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
