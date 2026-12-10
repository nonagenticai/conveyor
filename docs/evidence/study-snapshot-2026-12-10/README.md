# Study snapshot — 2026-12-10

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
2026-12-09. The evening's landings rolled into the deployed record, whose publish at
19:29:22Z (git sha `1f6a173f3`) carried the day's documents: 76 more documents and 6 more
governed assets than the 15:12Z read (`study-snapshot-2026-12-09`). Against that read the record
now carries **1,861** documents (up 76) and **283** governed assets (up 6); every other figure is
unchanged — 56 projects (49 closed, 5 active, 1 archived, 1 draft), 17 tranches (14 closed, 3
planned) with 16 reviews, nine benefit profiles with 12 links, 22 measurements and 9 transitions,
268 architecture contracts (150 live, 118 superseded) with 124 compliance reviews and 99 live
contracts without one, the register counts (93 open and 19 closed issues, 141 open risks, and the
benefit, assumption, dependency and change rows), P0's 36 published outputs, the stream matrix
(5 streams, 85 cells, 17 tranches, 1 unassigned project), the 165 iterations with 1,760 focus
cells, the 4 benefit dependency edges and the 9 plan bindings.

The snapshot was fetched fresh from the live public route
`https://conveyor.nonagentic.ai/design/data/snapshot.js` at 04:00Z on 2026-12-10, served by the
deployed image `ghcr.io/nonagenticai/conveyor@sha256:cacf1bf1…`; the serving container reports
`CONVEYOR_GIT_SHA` `1f6a173f3…`, binary sha256 `dc09ebe0…` and build time 2026-12-09T23:48:13Z.
The migration (159, run annotation) is the deployed tree's highest at that commit: the served
projection carries no manifest field and the evidence records the deployment's own tree rather
than a database read. No database URL, host name or secret is recorded here.

The read instant is **2026-12-10T04:00:46Z** (the fetch's completion; `figures.json`'s
`measured_at`). The manifest's `generated_at` (2026-12-09T19:29:22Z) is the record's
newest-document stamp (#1158), not the read time.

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
