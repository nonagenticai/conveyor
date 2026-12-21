# CONVEYOR-PLATEAU — DRAFT programme plateau and transition roadmap

**Status:** DRAFT ArchiMate 3.2 Phase F / HLD model, **offline** — no live `models.validate` /
`models.publish` / `models.render`, no `architecture.artifact` row, no `content_hash` / `model_id` /
`view_id` / `graph_hash` / `render_sha256`. Source of record: `docs/plans/architecture/plateau-plan.md`
§2–§3 and the owner decision 2026-12-19 (Table B #7, `DECISION-REGISTER.md` §2b).

This directory is the conveyor-tool source of record for the programme plateau model
(`scripts/model-artefacts.py --check --project CONVEYOR-PLATEAU`, offline). It contains:

| File | What it is |
|---|---|
| `manifest.json` | `model-artefacts/v1` manifest (model, binding, sources); no live `project_id` (offline draft) |
| `models/plateau_hld.archimate.json` | DRAFT ArchiMate 3.2 Phase F (`phase_code: f`, `plateau: hld`) model: **70 elements** — 7 programme plateaus, 17 tranche sub-plateaus, 17 tranche-exit `implementation_event` transitions, 16 D1-spine `work_package` elements, 7 `deliverable` elements and 6 `gap` elements — and **69 relationships** (aggregation, triggering, association), one `archimate_view` |
| `artefacts/application_migration.json` | The one declared binding: `view-programme-plateau-roadmap` (`application_migration`, viewpoint "Implementation & Migration / Migration") |

**What it models.** The seven programme plateaus of `plateau-plan.md` §2 (`P-programme-2026`,
`P-programme-D1-spine` … `P-programme-D5-product`, `P-programme-TARGET`) each aggregate their
tranche sub-plateaus (`P-tranche-00` … `P-tranche-16`) and a deliverable; each tranche plateau is
entered by a tranche-exit `implementation_event` (`triggering`); the D1-spine tranches 0–3
aggregate their 16 seed-project `work_package` elements; six `gap` elements connect each plateau
to the next. All relationships are Implementation & Migration layer edges, legal under the
profile's same-layer structural rule.

**Rules applied.** Profile `conveyor-archimate-3.2-v1` — **32 element kinds / 11 relationship
kinds**, extended by owner decision 2026-12-19 (Table B #7) with `plateau` and
`implementation_event` (Implementation & Migration 5 of 5; `crates/domain/src/profile/archimate.rs`).
Structural relationships (`aggregation`, `composition`, `specialization`, `association`) stay
same-layer; `triggering` is unrestricted. The seeded standard's only Implementation & Migration
diagram type is `application_migration` (seeded at phase c / HLD); the model's own phase is `f`
(Migration Planning) / HLD, the issue's Phase F — HLD. A live apply would need a Phase F standard
row; this unit publishes nothing.

**Not claimed.** No rendering/SVG/PNG/PDF, no content hash, no live publish or approval, no full
ArchiMate 3.2 certification, no second store, no new table.
