# CONVEYOR-STRATEGY — DRAFT Phase B business architecture

**Status:** DRAFT model, **owner-decided 2026-12-19** (`P-BA-01`, `P-BA-08`;
`DECISION-REGISTER.md` §2a). Not a published `architecture_artifact`, no `content_hash`, no
`model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no database row. No live
`models.*` / `architecture.artifacts_*` apply was run. Publication route decided 2026-12-19: keep
the separate Phase B draft; create the 3 missing `artifact_type` rows via DB/migration (not a seed
file); bind the 4 other views; publish/reconcile at C-U9/C-U6.

This directory is the conveyor-tool source of record for the Phase B business model
(`scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, bindings, sources); no live `project_id` (offline draft) |
| `models/business_hld.archimate.json` | DRAFT ArchiMate 3.2 Phase B model (`phase_code: b`, `plateau: hld`): 162 elements (21 active capabilities, 3 value streams, 14 stages; 11 business actors; 38 business roles; 14 business functions; 19 business processes; 21 business services; 21 business objects) and 314 relationships; 5 `archimate_view` objects |
| `artefacts/business_capability_map.json` | The one declared binding: `view-business-capability-map` (`business_capability_map`, viewpoint "Capability Map") |

**Unbound draft views (4):** `view-business-footprint` (Business Footprint),
`view-functional-decomposition` (Functional Decomposition), `view-actor-role-process` (Business
Footprint), `view-value-stream-process` (Value Stream). The seeded `artifact_type` standard
(`crates/store/src/architecture.rs` `seed_standard_tx`) currently has only
`business_capability_map` for Phase B, so offline `--check` accepts these views but a live apply
would have no type row; creating the `business_footprint` / `functional_decomposition` /
`value_stream_stages` rows via DB/migration (not a seed file) is part of `P-BA-08`
(owner-decided 2026-12-19). The manifest names only the declared binding; the four views are listed here and in
the model, not as artefacts.

**Rules applied.** Profile `conveyor-archimate-3.2-v1` (30 element kinds / 11 relationship kinds;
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
