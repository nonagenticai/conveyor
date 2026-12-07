# Study snapshot — 2026-12-07

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the deployed image and binary digests, the
snapshot manifest's git sha and migration, and the sha256 of the four source projections
(`programme.json`, `msp.json`, `architecture.json`, `artefacts.json`).

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries. The four hashes bind the figures to it; the binary digest and the manifest's
git sha bind the projection to the engine that produced it.

This directory is the re-measure the new freshness check (#1708) forced on its first live run: the
checker compared the live public snapshot with the 2026-12-06 evidence and named six figures that
had moved since that measure (55 projects including the draft `BLOG-PROGRAMME`, 263 governed
assets, 1,781 documents, four projects without a live contract, 55 unassigned stream projects).
The re-measure follows the documented procedure; it is not an edited baseline.

The snapshot was produced by the **deployed** binary at the running pods' image: the image digest
and the binary sha256 above are read from the serving container, and the binary was run on the
control-plane node against the live primary in the snapshot's read-only transaction. The manifest's
migration is the primary's at the read instant. No database URL, host name or secret is recorded
here.

The read instant is **2026-12-07T07:21:09Z** (the snapshot's `measured_at`). The manifest's
`generated_at` (2026-12-06T23:49:19Z) is the record's newest-document stamp (#1158), not the read
time. The public snapshot served at `/design/data/snapshot.js` recomputes to the same figures at
this instant: the check's parity run is in the unit's evidence (#1708).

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

`scripts/ci/check-study-freshness.py` implements exactly this table; its output against this
evidence is the freshness verdict.

## Supplementary live reads

The public snapshot has **no projection** for three surfaces, so their counts are read directly
from the live primary for the same tenant (`nonagentic`) in a read-only query and recorded in
`figures.json` under `supplementary_live_reads` (all **0** at this read):

| Surface | Table | Count |
|---|---|---|
| architecture iterations | `architecture_iteration` | 0 |
| benefit dependency edges | `benefit_dependency` | 0 |
| plan ↔ profile bindings | `governed_asset_benefit_binding` | 0 |

The read actions are the application surface (`architecture.iterations_get|list`,
`benefits.dependency_list`); the snapshot omitting them is a recorded follow-up (#1710), not a
claim that the rows are absent.

## Freshness

`scripts/ci/check-study-freshness.py --live` recomputes these figures from the live public
snapshot (`/design/data/snapshot.js`) and fails when any of them differs from this directory's
`figures.json`; the scheduled acceptance run (`acceptance.yml`) invokes it daily (#1708). A
difference is answered by a re-measure with the procedure above — never by editing these figures.
