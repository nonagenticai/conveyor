# CONVEYOR-STRATEGY — Phase B business architecture

**Status:** **owner-decided 2026-12-19** (`P-BA-01`, `P-BA-08`;
`DECISION-REGISTER.md` §2a), with **BA1.3 landed locally in WP-14 (#3164)**: the three missing
`artifact_type` rows are created by DB migration 0282 and all 5 views are bound (manifest lists 5
artefact bindings). **Live read-back 2026-12-29 (live build `5271e6eaa0`, main `8098254717`):**
the CONVEYOR-STRATEGY model `01a2ab48-538a-7352-9853-81191838d917` is synced to the committed
graph (`models/business_hld.archimate.json`, 173 elements / 336 relationships / 5 views, 24 active
capabilities) and **published** — model version 8, head_revision 4, published_revision_id
`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes. The Architecture
Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` approved the published revision (subject_kind
model, decided by rule via delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) — requested and decided by the same identity
`01a1cf1e-…`, not an independent approval (independence rests only on the delegation document
`01a2757d-…`, whose `documents.publish` gate was requested by `01a1cf1e-…` and approved by
`01a1e8a7-…`); the validation run
`01a2c1d3-44d5-780f-b3c9-a054e94890e1` is `ok` with findings `[]` and the same content_hash. The
2026-12-26 seq 1 revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab` (and the seq 2/3 revisions with
their approvals) is superseded; the session-30 422 refusal (329,083 bytes over the then
262,144-byte `revision.content` cap) is resolved by the 512 KiB cap raised 2026-12-25. The four
Phase B artefact rows (`business_capability_map`, `business_footprint`,
`functional_decomposition`, `value_stream_stages`) were created and **approved live on
2026-12-25** (distinct human approver and Architecture Board decision). The live `raci_assignment`
rows are **not** written — the RACI baseline stays live-pending (see `BUSINESS-ARCHITECTURE.md`
§3.3 and `docs/architecture/programme/models/business_layer_raci.json`).

This directory is the conveyor-tool source of record for the Phase B business model
(`scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, bindings, sources); the live model is project `01a29282-a9f9-7212-8798-0311e8be4fc7` (`CONVEYOR-STRATEGY`) |
| `models/business_hld.archimate.json` | ArchiMate 3.2 Phase B model (published live 2026-12-29, revision seq 4; `phase_code: b`, `plateau: hld`): 173 elements (24 active capabilities, 3 value streams, 14 stages; 11 business actors; 43 business roles; 14 business functions; 19 business processes; 24 business services; 21 business objects) and 336 relationships; 5 `archimate_view` objects |
| `artefacts/business_capability_map.json` | Binding: `view-business-capability-map` (`business_capability_map`, viewpoint "Capability Map") |
| `artefacts/business_footprint.json` | Binding: `view-business-footprint` (`business_footprint`, viewpoint "Business Footprint") |
| `artefacts/functional_decomposition.json` | Binding: `view-functional-decomposition` (`functional_decomposition`, viewpoint "Functional Decomposition") |
| `artefacts/actor_role_process.json` | Binding: `view-actor-role-process` (`business_footprint`, viewpoint "Business Footprint") |
| `artefacts/value_stream_stages.json` | Binding: `view-value-stream-process` (`value_stream_stages`, viewpoint "Value Stream") |

**Bound views (5):** all five model views are bound, one binding each. The three former missing
`artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`)
are created by DB migration `migrations/0282_phase_b_business_artifact_types.sql` and seeded for
new tenants by `crates/store/src/architecture.rs` `seed_standard_tx` (P-BA-08, BA1.3 WP-14
#3164). The model is published live (live read-back 2026-12-29: revision seq 4
`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes).

**Rules applied.** Profile `conveyor-archimate-3.2-v1` (61 element kinds / 11 relationship kinds;
Business kinds: `business_actor`, `business_role`, `business_process`, `business_function`,
`business_service`, `business_object`). `C-11` Sales is active (opened with M3 on 2026-12-27),
with `C-23` Research and `C-24` HR staffing; `ST-14` is served by `C-11` and no active process
realizes it yet. Structural relationships (`composition`, `flow` from the
reference slice) join same-layer elements only. Relationship direction is semantic: realizer →
realized (`realization`), provider → consumer (`serving`), holder → held (`assignment`), user →
object (`access`), predecessor → successor (`triggering`). Every relationship carries
`meta.source`.

**Strategy reference slice.** The model carries the 24 active canonical capability elements
(`c-01…c-24`), `vs-01…vs-03` and `st-01…st-14` copied from
`docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json` with
`meta.reference_model` so cross-layer business→strategy realization edges are legal. The canonical
Strategy definitions remain in the programme target model; this is a Phase B slice, not a second
definition (`AP-11`). Reconciliation into the programme model is `P-BA-01`/`P-BA-08` in
`docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` §13.

**External systems are not business actors.** The agent platform (R-E01) and shared website harness (R-E02) are external systems at the envelope edge (`capability-model.md` §3.5), not Business-layer actors; the consumer boundary is recorded in `BUSINESS-ARCHITECTURE.md` §2 and `BS-17` carries no `serving` edge to an external actor.

**Not claimed.** No rendering/SVG/PNG/PDF, no full ArchiMate 3.2 certification, no TOGAF
conformance, no second store, no new table. The live Business-layer model publish (revision seq 4
`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`), its Architecture Board
decision (`01a2c1d3-5330-7088-b654-dd660e51e942`) and validation run
(`01a2c1d3-44d5-780f-b3c9-a054e94890e1`, `ok`) are recorded from the 2026-12-29 live read-back
(evidence under `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3111/`);
no live `raci_assignment` row is written or claimed (live-pending). The four Phase B artefact rows
were approved live on 2026-12-25 (recorded in
`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/` and `ADM-B-GAP-04`). The
business architecture document (`BUSINESS-ARCHITECTURE.md`) and Mermaid viewpoints
(`05-model/BUSINESS-VIEWPOINTS.md`) are the human-readable companion.
