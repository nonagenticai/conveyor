# Study snapshot — 2026-12-11 (after #2282, at the 21:03Z record)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the snapshot's manifest stamp
and the sha256 of the four served source projections (`programme.json`, `msp.json`,
`architecture.json`, `artefacts.json`), each serialized as canonical JSON (sorted keys, compact
separators, UTF-8, no trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the served projections; the figures are read from
`snapshot.js`, whose `msp` and `artefacts` sections have moved ahead of the projection files
(see the stamps below).

This directory is the re-measure after **#2282** (the 2026-12-11T13:33:53Z measure of the
2026-12-11T05:55:45Z record). The record was republished repeatedly as the day's merges landed, and
now carries **2,131** documents (up 258; all 2,131
published). **`CODING-DRILL` was registered as an active project**: 58 projects (up one;
49 closed, **6 active**, 1 paused, 1 archived, 1
draft), 53 with a live contract and **5** without
(`BLOG-PROGRAMME`, `CODING-DRILL`, `M0`, `S06a`, `WEBSITE-PROSPECTS`),
3 projects with no ADM phase (up one), 4 with no programme
stage (up one) and **3** unassigned streams (up one). Every other cited figure is unchanged:
**27** benefit measurements, **269** contracts (151 live, 118 superseded),
**289** governed assets, tranches 17, benefit profiles 9, links 12, transitions
9, iterations 165, benefit dependencies 4 and plan
bindings 9.

The figures are derived from the **served** public pack: `snapshot.js` and the four projection
files fetched over HTTPS from `https://conveyor.nonagentic.ai/design/data/` at
**2026-12-11T21:46:12Z** (`figures.json`'s `measured_at`). The record's generated stamp is
**2026-12-11T21:03:38.857656+00:00**, its `git_sha` is **d6b669f44f711bb9d788ce4fa341f1075b759f7a** (the deployed commit, deployed at
2026-12-11T20:13:09Z), and the deployed tree carries migrations through
**0168** (`uml class sequence artifacts`). The served pack manifest is `generated_at
2026-12-10T19:55:38.892775+00:00` / `git_sha 75fd451eef46d0faada4bfe7b1e132bebd381c08` (its migration field reads
165, `tools publish gate`). Of the four projection files,
`programme.json` carries the 2026-12-11T21:03:38.857656+00:00 record stamp, while `msp.json`,
`architecture.json` and `artefacts.json` still carry the 2026-12-10T19:55:38.892775+00:00 pack stamp. No database URL,
host name or secret is recorded here.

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
