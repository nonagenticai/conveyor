# CONVEYOR-TECHNOLOGY — DRAFT Phase D technology architecture model

**Status:** DRAFT ArchiMate 3.2 Phase D / HLD model, **offline** — no live `models.validate` /
`models.publish` / `models.render`, no `architecture_artifact` row, no `content_hash` /
`model_id` / `view_id` / `graph_hash` / `render_sha256`. Source of record:
`docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §1 (technology baseline
TECH-B-01…18, technology target TECH-T-01…12) and `05-model/ADM-PHASE-ARTEFACTS.json` `phase_d`.

This directory is the conveyor-tool source of record for the Phase D technology model
(`scripts/model-artefacts.py --check --project CONVEYOR-TECHNOLOGY`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, three bindings, sources); no live `project_id` (offline draft) |
| `models/technology_hld.archimate.json` | DRAFT ArchiMate 3.2 Phase D (`phase_code: d`, `plateau: hld`) model: **37 elements** — 18 technology baseline items (TECH-B-01…18), 12 technology target items (TECH-T-01…12), one `technology_function` and four `technology_process` elements and two `location` elements derived from them — and **17 relationships** (5 composition, 3 serving on the platform view; 2 assignment, 4 triggering and 1 access on the processing view; 2 aggregation on the environments/locations view), three `archimate_view`s |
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
types by `migrations/0277_phase_d_technology_artifact_types.sql`) are document-backed
catalog/matrix artefacts, not model views; their prepared content is authored in
`ADM-PHASES.md` §1 and `ADM-PHASE-ARTEFACTS.json` `phase_d` (entries from this model; explicit
GAP where no source states a cell).

**Rules applied.** Profile `conveyor-archimate-3.2-v1` — 61 element kinds / 11 relationship
kinds with the ArchiMate 3.2 registry relationship matrix (ruleset version 2; owner decision
2026-12-22). Every edge is legal under `relationship_allowed`; the three viewpoint edge rows are
the ones `.claude/skills/archimate-modeller/SKILL.md` pins for the three Phase D keys.

**Not claimed.** No rendering/SVG/PNG/PDF, no content hash, no live publish or approval, no live
artefact row, no full ArchiMate 3.2 certification, no new table, no second store.
