# Study snapshot — 2026-12-06

`figures.json` is the evidence behind every live figure in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §5 and the §7 realization sentence.
It carries the measured values, the exact command, the deployed image and binary digests, the
snapshot manifest's git sha and migration, and the sha256 of the four source projections
(`programme.json`, `msp.json`, `architecture.json`, `artefacts.json`).

The raw snapshot is **not** committed: it is the whole tenant projection, far larger than the
evidence it carries, and it includes the configuration and secrets projections. The four hashes
bind the figures to it; the binary digest and the manifest's git sha bind the projection to the
engine that produced it.

The snapshot was produced by the **deployed** binary at the head this change merges: the live
primary is at migration 142 and the service pods run the image built from that head. The command
is the one `scripts/snapshot-live.sh` runs, executed on the node hosting the deployed pod against
the live primary in the snapshot's read-only transaction. The database URL came from a 0600 env
file built from the pod's environment with only the host rewritten; no URL, host name or secret is
recorded here.

The read instant is **2026-12-06T17:37:38Z** (the snapshot's `measured_at`). The manifest's
`generated_at` (2026-12-06T05:39:44Z) is the record's newest-document stamp (#1158), not the read
time; the evidence carries both so neither is confused for the other.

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

## Supplementary live reads

The 2026-12-06 snapshot had **no projection** for three surfaces, so their counts were read
directly from the live primary for the same tenant (`nonagentic`) in a read-only query at
measurement time and recorded in `figures.json` under `supplementary_live_reads`:

| Surface | Table | Count at measurement |
|---|---|---|
| architecture iterations | `architecture_iteration` | 0 |
| benefit dependency edges | `benefit_dependency` | 0 |
| plan ↔ profile bindings | `governed_asset_benefit_binding` | 0 |

#1710 adds the three projections to the public snapshot (`architecture.iterations`,
`msp.benefit_dependencies` and `msp.plan_bindings`), so the next re-measure reads them from the
snapshot itself and drops this section; the counts above stay as measured. Until then the read
actions (`architecture.iterations_get|list`, `benefits.dependency_list`) remain the application
surface.
