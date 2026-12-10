# Study snapshot — 2026-12-10 (after #2142)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the snapshot's manifest stamp
and the sha256 of the four served source projections (`programme.json`, `msp.json`,
`architecture.json`, `artefacts.json`), each serialized as canonical JSON (sorted keys, compact
separators, UTF-8, no trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it.

This directory is the re-measure after **#2142**. The record moved independently of the #2126
measure: `M2` (ADM phase A, carrying a live delivery contract) and `WEBSITE-PROSPECTS` (no
contract) were registered, the record was republished (documents 1,865 → 1,872, governed assets
283 → 289, contracts 268 → 269, streams' unassigned 0 → 2, live contracts without a compliance
review 99 → 100), and at 19:55Z one project was paused (active 6 → 5, paused 1). Against
`docs/evidence/study-snapshot-2026-12-10-p2126/`, the record now carries **57** projects (up from
55; 49 closed, **5** active, 1 paused, 1 archived, 1 draft), **53** with a live contract and
**4** without (`BLOG-PROGRAMME`, `M0`, `S06a`, `WEBSITE-PROSPECTS`), and **2** unassigned streams
(up from 0). Documents moved **1,865 → 1,872** (the four `plan_documents` categories one each,
unchanged), governed assets **283 → 289**, contracts **268 → 269** (151 live, 118 superseded), and
live contracts without a compliance review **99 → 100**. Every other cited figure is unchanged:
tranches 17, the benefit profiles (9: 4 active, 3 realized, 2 draft), links 12, measurements 22,
transitions 9, the registers, iterations (165), benefit dependencies (4) and plan bindings (9).

The figures are derived from the **served** public pack: `snapshot.js` and the four projection
files fetched over HTTPS from `https://conveyor.nonagentic.ai/design/data/` at
**2026-12-10T22:06:57Z** (`figures.json`'s `measured_at`). The serving deployment carries
`CONVEYOR_GIT_SHA a2c2b72af481a41b06967e6f69a7be176d568863` (built 2026-12-10T16:54:17Z); the
record's generated stamp is **2026-12-10T19:55:38.892775Z** and the served pack manifest is
`generated_at 2026-12-10T08:25:05.276529Z` / `git_sha 7ece7f87…` (its migration field reads 156,
`review item`; the deployed tree's highest migration is **163**, `tenant service endpoint http
carry`). No database URL, host name or secret is recorded here.

## Derivation

Every figure is a count over the served snapshot files; no count is typed from memory.

| Figure | Source |
|---|---|
| `projects.*` | `programme.json` `projects[]`: `status`; `meta.adm_phase`; `programme_stage`; `meta.plateau` |
| `tranches.*` | `msp.json` `tranches[]` (`state`, `number`) and `tranche_reviews[]` (`decision`) |
| `benefits.*` | `msp.json` `benefit_profiles[]` (`status`), `benefit_links`, `benefit_measurements`, `benefit_transitions`, `benefit_realisation[]` (`state`) |
| `contracts.*` | `architecture.json` `contracts[]` (`status`, `kind`, `project_id`), `compliance_reviews[]` (`level`, `contract_id`) |
| `registers.*` | `msp.json` `register_items[]`, grouped by `kind` and `status` |
| `artefacts.*` | `artefacts.json` `governed_assets[]` (kinds ending `_strategy`; the six plan kinds; the `benefits_realization_plan` rows) and `documents[]` (`published_at`) |
| `artefacts.plans_approved` | `artefacts.json` `governed_assets[]` whose `kind` is one of `benefits_realization_plan`, `information_plan`, `communications_plan`, `quality_plan`, `resource_plan`, `programme_plan` and whose `status` is `approved`; the sorted kind list |
| `artefacts.plan_documents` | `artefacts.json` `documents[]` with `published_at`, counted per `category` over `information-plan`, `communications-plan`, `quality-plan`, `resource-plan` (#2033) |
| `p0_definition_set.*` | P0's `meta.expected_outputs` and `meta.closure_outputs` against the published documents on P0 |
| `streams.*` | `msp.json` `stream_matrix` (`streams`, `cells`, `tranches`, `unassigned`) |
| `iterations.*` | `architecture.json` `architecture.iterations` (`iterations[]`): `total`; `focus_cells` is the sum of `len(row["focus"])` over the snapshot's iteration rows |
| `benefit_dependencies.total` | `msp.json` `msp.benefit_dependencies` (`benefit_dependencies[]`): `total` |
| `plan_bindings.total` | `msp.json` `msp.plan_bindings` (`plan_bindings[]`): `total` |

`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.

## Freshness

`scripts/ci/check-study-freshness.py --live` recomputes these figures from the live public
snapshot (`/design/data/snapshot.js`) and fails when any of them differs from this directory's
`figures.json`; the scheduled acceptance run (`acceptance.yml`) invokes it daily (#1708). A
difference is answered by a re-measure with the procedure above — never by editing these figures.
