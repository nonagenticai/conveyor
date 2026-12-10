# Study snapshot — 2026-12-10 (after #2126)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the snapshot's manifest stamp
and the sha256 of the four served source projections (`programme.json`, `msp.json`,
`architecture.json`, `artefacts.json`), each serialized as canonical JSON (sorted keys, compact
separators, UTF-8, no trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it.

This directory is the re-measure after **#2126**. The record moved independently of the #2033
measure: `CONVEYOR-1921-SRE-GRANT-PROBE`, the live probe host registered on 2026-12-09, was
retired with its receipt (#2082, PR #2081). Against
`docs/evidence/study-snapshot-2026-12-10-p2033/`, the record now carries **55** projects (down
from 56; 49 closed, **4** active, 1 archived, 1 draft), **52** with a live contract and **3**
without (`BLOG-PROGRAMME`, `M0`, `S06a`), and **0** unassigned streams (down from 1 — the retired
project was the unassigned one). Every other cited figure is unchanged: documents **1,865 of
1,865** (the four `plan_documents` categories one each), governed assets 283, contracts **268**
(150 live, 118 superseded), tranches 17, the benefit profiles, registers, iterations (165),
benefit dependencies (4) and plan bindings (9).

The figures are derived from the **served** public pack: `snapshot.js` and the four projection
files fetched over HTTPS from `https://conveyor.nonagentic.ai/design/data/` at
**2026-12-10T15:22:19Z** (`figures.json`'s `measured_at`). The serving deployment carries
`CONVEYOR_GIT_SHA 7742597751…` (the rollout completed 2026-12-10T15:18:45Z); the record's
generated stamp is **2026-12-10T09:33:11Z** and the served pack manifest is
`generated_at 2026-12-10T08:25:05Z` / `git_sha 7ece7f87…`. The deployed tree's highest migration
is **163** (`tenant service endpoint http carry`). No database URL, host name or secret is
recorded here.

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
