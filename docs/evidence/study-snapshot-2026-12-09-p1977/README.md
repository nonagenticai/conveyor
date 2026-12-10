# Study snapshot — 2026-12-09 (p1977 re-measure)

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

This directory is the second re-measure on 2026-12-09, taken after #1977 put the five guide-paired
plan assets (`information_plan_programme_definition`,
`communications_plan_programme_definition`, `quality_plan_programme_definition`,
`resource_plan_programme_definition`, `programme_plan_programme_definition`) and the source
document "Programme Plans — conveyor buildout (retrospective, 2026-12-09)" on P0. Against the
15:12Z read (`docs/evidence/study-snapshot-2026-12-09/`), the record now carries **1,859**
documents (up 74: the 19:06:58Z republish stamps 56 project dossiers, 17 tranche summaries and the
category-less plans source document) and **283** governed assets (up 6); **six** plan kinds are
approved (`benefits_realization_plan` — `benefits_realization_plan_programme_definition` — plus
the five guide-paired plans above), and the eight approved strategy assets are unchanged.
Projects (56), tranches (17), benefits, contracts (268; 150 live), registers, streams, iterations,
benefit dependencies (4) and plan bindings (9) are unchanged.

The snapshot was fetched fresh from the live public route
`https://conveyor.nonagentic.ai/design/data/snapshot.js` at 19:16:41–19:17:39Z on 2026-12-09,
served by the deployed image `ghcr.io/nonagenticai/conveyor@sha256:28e68a34…`; the serving
container reports `CONVEYOR_GIT_SHA` `42e33617b…` and binary sha256 `1aad65b5…`. A rollout to a
newer image digest (`sha256:c8d51371…`) was mid-flight at the read, its pod in
`Init:CrashLoopBackOff`, so the running `conveyor-7ffb79fb94-*` pods served the route. The
migration (156, review item) is the deployed tree's highest at that commit: the served projection
carries no manifest field and the evidence records the deployment's own tree rather than a
database read. No database URL, host name or secret is recorded here.

The read instant is **2026-12-09T19:17:39Z** (the fetch's completion; `figures.json`'s
`measured_at`). The manifest's `generated_at` (2026-12-09T19:06:58Z) is the record's
newest-document stamp (#1158), not the read time; the deployed build's `CONVEYOR_BUILD_TIME` is
2026-12-09T15:46:06Z and the serving pod started at 16:03:24Z.

## Derivation

Every figure is a count over the snapshot files; no count is typed from memory.

| Figure | Source |
|---|---|
| `projects.*` | `programme.json` `projects[]`: `status`; `meta.adm_phase`; `programme_stage`; `meta.plateau` |
| `tranches.*` | `msp.json` `tranches[]` (`state`, `number`) and `tranche_reviews[]` (`decision`) |
| `benefits.*` | `msp.json` `benefit_profiles[]` (`status`), `benefit_links`, `benefit_measurements`, `benefit_transitions`, `benefit_realisation[]` (`state`) |
| `contracts.*` | `architecture.json` `contracts[]` (`status`, `kind`, `project_id`), `compliance_reviews[]` (`level`, `contract_id`) |
| `registers.*` | `msp.json` `register_items[]`, grouped by `kind` and `status` |
| `artefacts.*` | `artefacts.json` `governed_assets[]` (kinds ending `_strategy`; the six plan kinds; the `benefits_realization_plan` rows) and `documents[]` (`published_at`) |
| `artefacts.plans_approved` | `artefacts.json` `governed_assets[]` whose `kind` is one of `benefits_realization_plan`, `information_plan`, `communications_plan`, `quality_plan`, `resource_plan`, `programme_plan` and whose `status` is `approved`; the sorted kind list |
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
