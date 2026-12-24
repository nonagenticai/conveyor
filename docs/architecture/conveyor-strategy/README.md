# CONVEYOR-STRATEGY — DRAFT Phase B business architecture

**Status:** DRAFT model, **owner-decided 2026-12-19** (`P-BA-01`, `P-BA-08`;
`DECISION-REGISTER.md` §2a), with **BA1.3 landed locally in WP-14 (#3164)**: the three missing
`artifact_type` rows are created by DB migration 0243 and all 5 views are bound (manifest lists 5
artefact bindings). Still not a published `architecture_artifact`: no `content_hash`, no
`model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no live database row. No live
`models.*` / `architecture.artifacts_*` apply was run.

This directory is the conveyor-tool source of record for the Phase B business model
(`scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, bindings, sources); no live `project_id` (offline draft) |
| `models/business_hld.archimate.json` | DRAFT ArchiMate 3.2 Phase B model (`phase_code: b`, `plateau: hld`): 164 elements (21 active capabilities, 3 value streams, 14 stages; 11 business actors; 40 business roles; 14 business functions; 19 business processes; 21 business services; 21 business objects) and 318 relationships; 5 `archimate_view` objects |
| `artefacts/business_capability_map.json` | Binding: `view-business-capability-map` (`business_capability_map`, viewpoint "Capability Map") |
| `artefacts/business_footprint.json` | Binding: `view-business-footprint` (`business_footprint`, viewpoint "Business Footprint") |
| `artefacts/functional_decomposition.json` | Binding: `view-functional-decomposition` (`functional_decomposition`, viewpoint "Functional Decomposition") |
| `artefacts/actor_role_process.json` | Binding: `view-actor-role-process` (`business_footprint`, viewpoint "Business Footprint") |
| `artefacts/value_stream_stages.json` | Binding: `view-value-stream-process` (`value_stream_stages`, viewpoint "Value Stream") |

**Bound views (5):** all five model views are bound, one binding each. The three former missing
`artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`)
are created by DB migration `migrations/0275_phase_b_business_artifact_types.sql` and seeded for
new tenants by `crates/store/src/architecture.rs` `seed_standard_tx` (P-BA-08, BA1.3 WP-14
#3164). The model remains an offline draft until a live publish (live-pending).

**Rules applied.** Profile `conveyor-archimate-3.2-v1` (61 element kinds / 11 relationship kinds;
Business kinds: `business_actor`, `business_role`, `business_process`, `business_function`,
`business_service`, `business_object`). `C-11` Sales is DEFERRED and absent; `ST-14` is deferred
and no active process realizes it. Structural relationships (`composition`, `flow` from the
reference slice) join same-layer elements only. Relationship direction is semantic: realizer →
realized (`realization`), provider → consumer (`serving`), holder → held (`assignment`), user →
object (`access`), predecessor → successor (`triggering`). Every relationship carries
`meta.source`.

**Strategy reference slice.** The model carries the 21 active canonical capability elements
(`c-01…c-10`, `c-12…c-22`), `vs-01…vs-03` and `st-01…st-14` copied from
`docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json` with
`meta.reference_model` so cross-layer business→strategy realization edges are legal. The canonical
Strategy definitions remain in the programme target model; this is a Phase B slice, not a second
definition (`AP-11`). Reconciliation into the programme model is `P-BA-01`/`P-BA-08` in
`docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` §13.

**External systems are not business actors.** The agent platform (R-E01) and shared website harness (R-E02) are external systems at the envelope edge (`capability-model.md` §3.5), not Business-layer actors; the consumer boundary is recorded in `BUSINESS-ARCHITECTURE.md` §2 and `BS-17` carries no `serving` edge to an external actor.

**Not claimed.** No rendering/SVG/PNG/PDF, no content hash, no live publish or approval, no full
ArchiMate 3.2 certification, no TOGAF conformance, no second store, no new table. The business
architecture document (`BUSINESS-ARCHITECTURE.md`) and Mermaid viewpoints
(`05-model/BUSINESS-VIEWPOINTS.md`) are the human-readable companion.
