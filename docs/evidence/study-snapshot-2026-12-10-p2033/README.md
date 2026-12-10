# Study snapshot — 2026-12-10 (after #2033)

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the transport, the snapshot's manifest stamp
and the sha256 of the four source projections (`programme.json`, `msp.json`, `architecture.json`,
`artefacts.json`), each serialized as canonical JSON (sorted keys, compact separators, UTF-8, no
trailing newline) before hashing.

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it.

This directory is the re-measure after **#2033**: the four guide-paired plan documents —
information, communications, quality and resource — are published on P0 as `document` rows
carrying their standard categories, and the four categories moved into the standard's in-scope set
(86 categories, **76** in scope). Against the 03:39Z measure
(`docs/evidence/study-snapshot-2026-12-10/`), the record now carries **1,865** documents (up 4),
all published (**1,865 of 1,865**); governed assets (283), projects (56), contracts (268; 150
live), tranches (17), the benefit profiles, registers, streams, iterations, benefit dependencies
(4) and plan bindings (9) are unchanged. The figures gain **`artefacts.plan_documents`**: one
published document for each of the four categories.

The figures are derived from the snapshot the live publish installed in `design-pack-live`
(commit `5b6ff68654`): a read-only read of the live primary through the operator shim on strato,
whose binary is the pod-binary copy `/tmp/conveyor-pod-ee24e5f6` taken 2026-12-09, invoked with
`--git-sha 7ece7f87…`. The deployment `conveyor` runs that sha (`CONVEYOR_BUILD_TIME`
2026-12-10T08:01:30Z). The record's generated stamp is **2026-12-10T08:25:05Z** (the four plan
documents' publish time); the read instant is **2026-12-10T08:28:52Z** (`figures.json`'s
`measured_at`). The served pack carries this record after the next image build fetches
`design-pack-live`. No database URL, host name or secret is recorded here.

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
| `artefacts.plan_documents` | `artefacts.json` `documents[]` with `published_at`, counted per `category` over `information-plan`, `communications-plan`, `quality-plan`, `resource-plan` (#2033) |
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
