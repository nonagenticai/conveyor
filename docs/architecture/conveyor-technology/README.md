# CONVEYOR-TECHNOLOGY — Phase D technology architecture model

**Status:** validated and **published** in the live service on **2026-12-25** (session 30):
`models.validate` ok, `models.publish` version 2, published `content_hash`
`f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`, model id
`01a2ab51-d8f7-7e13-b522-4c76cce01a3c`, Architecture Board decision
`01a2ac6c-d702-75db-8211-7fa848242a57`; the 7 Phase D artefact rows were approved and read
back approved. The published model identity is recorded in
`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-fast-model-technology.json`
(see also `README.md` and `s30-live-readback.json` in that directory). The repository
`manifest.json` has no `content_hash` field; none is invented here. Source of record:
`docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §1 (technology baseline
TECH-B-01…18, technology target TECH-T-01…12) and `05-model/ADM-PHASE-ARTEFACTS.json` `phase_d`.

This directory is the conveyor-tool source of record for the Phase D technology model
(`scripts/model-artefacts.py --check --project CONVEYOR-TECHNOLOGY`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, three bindings, sources); it records no `content_hash`/`project_id` field — the published identity is in the session-30 evidence `s30-fast-model-technology.json` |
| `models/technology_hld.archimate.json` | ArchiMate 3.2 Phase D (`phase_code: d`, `plateau: hld`) model, validated and published 2026-12-25: **37 elements** — 18 technology baseline items (TECH-B-01…18), 12 technology target items (TECH-T-01…12), one `technology_function` and four `technology_process` elements and two `location` elements derived from them — and **17 relationships** (5 composition, 3 serving on the platform view; 2 assignment, 4 triggering and 1 access on the processing view; 2 aggregation on the environments/locations view), three `archimate_view`s |
| `artefacts/platform_decomposition.json` | Binding: `view-platform-decomposition` (`platform_decomposition`, viewpoint "Technology") |
| `artefacts/processing.json` | Binding: `view-processing` (`processing`, viewpoint "Technology Usage") |
| `artefacts/environments_locations.json` | Binding: `view-environments-locations` (`environments_locations`, viewpoint "Implementation and Deployment") |

**What it models.** Each TECH-B/TECH-T row of `ADM-PHASES.md` §1 is one element of the kind the
row names (`node`, `system_software`, `technology_service`, `artifact`), with its key
(`tech-b-01` … `tech-b-18`, `tech-t-01` … `tech-t-12`), its source row and its documentation.
The three Phase D diagram views draw only facts the baseline/target text states:

- **platform_decomposition** — the local docker compose proof environment node (`tech-b-02`)
  composes PostgreSQL 19 + pgvector (`tech-b-03`), PgBouncer (`tech-b-04`), Redis (`tech-b-05`)
  and the conveyor-server binary (`tech-b-10`); the Kubernetes cluster node (`tech-b-01`)
  composes the conveyor-server binary (`tech-b-10`); the compose node serves the strata
  knowledge and memory service (`tech-b-09`); the binary serves the MCP surface `/mcp`
  (`tech-b-12`) and the in-process tool broker (`tech-b-16`).
- **processing** — the conveyor-server runtime functions (`tf-01`: serve | migrate | worker |
  admin) trigger the database migration run (`tp-01`), the outbox relay publish (`tp-02`), the
  publish-time Markdown to HTML rendering (`tp-03`) and the deterministic diagram render
  (`tp-04`); both nodes assign the migration run; the migration run accesses the embedded
  migration set (`tech-b-18`).
- **environments_locations** — the production runtime environment (`loc-01`, Kubernetes
  cluster, conveyor namespace) aggregates the cluster node (`tech-b-01`); the local docker
  compose proof environment (`loc-02`) aggregates the proof-environment node (`tech-b-02`).

**The other three seeded Phase D artefact types.** `technology_portfolio`,
`application_technology_matrix` and `system_technology_matrix` (seeded with the three diagram
types by `migrations/0285_phase_d_technology_artifact_types.sql`) are document-backed
catalog/matrix artefacts, not model views; their prepared content is authored in
`ADM-PHASES.md` §1 and `ADM-PHASE-ARTEFACTS.json` `phase_d` (entries from this model; explicit
GAP where no source states a cell).

**Rules applied.** Profile `conveyor-archimate-3.2-v1` — 61 element kinds / 11 relationship
kinds with the ArchiMate 3.2 registry relationship matrix (ruleset version 2; owner decision
2026-12-22). Every edge is legal under `relationship_allowed`; the three viewpoint edge rows are
the ones `.claude/skills/archimate-modeller/SKILL.md` pins for the three Phase D keys.

**Not claimed.** No SVG/PNG/PDF render, no full ArchiMate 3.2 certification, no new table, no
second store. The live validation, publication (version 2, `content_hash`
`f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`) and the 7 approved Phase D
artefact rows are recorded in the session-30 evidence, not in a `content_hash` field of the
manifest.
