# ASSET — Inception analysis

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** ASSET — the asset-authoring register · programme row · plan `docs/plans/asset-authoring-synthesis.md`
- **Rationale:** establish the measured register state and the reuse/build split for the asset-authoring project before the architecture design.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — the programme row depends on T17 and is active at tranche 15 with measured status `proposed`.
- **ADM phase / plateau:** G / PSA for the artefact.
- **Entries:** current state, reuse sources, build vs reuse, risks.
- **Derivation / realization / reuse / dependency:** derived from the register and its synthesis; every current-state row cites a path that resolves; every future item is plan.
- **Links:** `00-project-brief.md`; `02-architecture-design.md`; `docs/plans/asset-authoring.md`.

## Current state

| Fact | Evidence | Status |
|---|---|---|
| The register exists and is generated from the record pack. | `docs/plans/asset-authoring.md` (register header) | measured |
| The synthesis records 51 projects and 51 determinations at 2026-12-03. | `docs/plans/asset-authoring-synthesis.md` §Current state | measured |
| The generated register header reports 58 projects, 54 authored and 54 evidenced, 0 outstanding and 0 missing determinations. | `docs/plans/asset-authoring.md` (register header) | measured |
| Six out-of-profile catalogue and matrix types are recorded, not silently accepted. | `docs/plans/asset-authoring-exceptions.json` | measured |
| The instrument exposes inventory, offline check, apply, verify, publish-documents and coverage modes. | `scripts/model-artefacts.py` (usage block and argument parser) | measured |
| The model lifecycle actions exist. | `crates/actions/src/model/models.rs:models.create`, `:models.validate`, `:models.publish`; `crates/actions/src/model/exchange.rs:models.render` | measured |
| The artefact lifecycle actions exist. | `crates/actions/src/architecture.rs:architecture.artifacts_create`, `:architecture.artifacts_approve`, `:architecture.artifacts_supersede` | measured |
| A render is stored and published as a document. | `crates/actions/src/documents/actions.rs:documents.create`; `crates/actions/src/documents/revisions.rs:documents.request_publish`, `:documents.publish` | measured |
| Procedure source review and human publication exist. | `crates/actions/src/procedure/ingest.rs:procedures.review_source`; `crates/actions/src/procedure/procedures.rs:procedures.publish` | measured |
| The model, artefact, document and procedure tables exist. | `migrations/0009_s08_models.sql:model`, `model_element`, `model_view`; `migrations/0054_architecture.sql:architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`; `migrations/0013_documents.sql:document`; `migrations/0015_s11_procedure.sql:procedure` | measured |
| The tenant asset life cycle exists: intake, draft, review and publish, with a queue read. | `crates/actions/src/authoring/mod.rs:authoring.intake`, `:authoring.draft`, `:authoring.review`, `:authoring.publish`, `:authoring.assets`, `:authoring.intakes` | measured |
| The authoring tables and their lifecycle are tenant-scoped and row-level secured. | `migrations/0064_authoring.sql:authoring_intake`, `authoring_asset`; `crates/store/src/authoring.rs:asset_draft_tx`, `:asset_review_tx`, `:asset_publish_tx` | measured |
| Publication refuses a draft without a human review decision. | `crates/actions/tests/asset_review.rs:the_authoring_job_cannot_publish_its_own_asset`, `:a_non_human_decision_cannot_complete_an_asset_gate` | measured |
| Project architecture sources exist, for example T17 and the blog programme. | `docs/architecture/t17/manifest.json`; `docs/architecture/blog-programme/manifest.json` | measured |
| The exceptions, the register and the synthesis are the project's own record; there is no ASSET-specific model source directory. | `docs/plans/asset-authoring.md`; `docs/plans/asset-authoring-synthesis.md`; `docs/plans/asset-authoring-exceptions.json` | measured; the register and inception set are the project's artefacts |
| The programme row is `proposed` at tranche 15 and depends on T17. | `seed/programme.json:ASSET` | measured |

## Reuse sources

- `scripts/model-artefacts.py` — the one instrument for the offline check, apply, verify, inventory
  and coverage; the register is its generated output.
- `crates/actions/src/model/models.rs`; `crates/actions/src/model/exchange.rs` — model validation,
  publication and render.
- `crates/actions/src/architecture.rs` — artefact creation, approval and supersede.
- `crates/actions/src/documents/actions.rs`; `crates/actions/src/documents/revisions.rs` — byte-backed
  render submission and publication.
- `crates/actions/src/procedure/ingest.rs`; `crates/actions/src/procedure/procedures.rs` — source
  review and the human procedure publication gate.
- `crates/actions/src/authoring/mod.rs`; `crates/store/src/authoring.rs` — the tenant asset intake,
  draft, review queue and publication.
- `migrations/0009_s08_models.sql`, `0054_architecture.sql`, `0013_documents.sql`,
  `0015_s11_procedure.sql`, `0064_authoring.sql` — the tables both standards use.
- `docs/plans/asset-authoring.md`, `docs/plans/asset-authoring-synthesis.md`,
  `docs/plans/asset-authoring-exceptions.json` — the register, its measured findings and its named
  exceptions.
- The per-project sources under `docs/architecture/<project>/` — the inputs the register's units
  convert; T17 and the blog programme are the visible examples.

## Build vs reuse

**Reuse as-is.** The instrument, the model/artefact/document/procedure/authoring actions, the tables
they write, the operator transport and the register's generated matrix. The design applies one
standard through these; it does not fork them.

**Build (plan).** The per-project units the register splits into: each unit's canonical source, its
offline check, its apply and its evidence README; the coverage re-run after a publish; and any unit
the register's order still names. The exact unit and its project key are fixed when that unit opens.

**Not built.** A second model, render or document store; a second register; a new diagram renderer; a
BPMN-to-image renderer (none exists, so a process-flow artefact carries its step table and records
`meta.renderer = "none"`); an ASSET-specific model source; and any publication path that bypasses
`documents.publish`, `procedures.publish` or `authoring.publish`.

**No new table is claimed by this analysis.** Both standards already have their tables. A unit that
needs a migration owns it and names it at the unit.

## Risks

| Risk | Source | Check |
|---|---|---|
| The record drifts to prose when delivery outpaces authoring. | `docs/plans/asset-authoring-synthesis.md` §Risks 1 | `--coverage --complete` exits zero; an outstanding row is named, never rounded away. |
| The published pack lags the live record. | `docs/plans/asset-authoring-synthesis.md` §Risks 2 | `--verify --project <KEY>` and `--coverage --live`; the pack lane owns the refresh. |
| A deployment rollout kills an in-flight apply. | `docs/plans/asset-authoring-synthesis.md` §Risks 4 | The deployment's rollout state is read before a long apply; a partial view is not rebuilt silently. |
| Out-of-profile types enter the record. | `docs/plans/asset-authoring-exceptions.json`; synthesis §Risks 6 | `--coverage --non-diagram --check` refuses an unrecorded type. |
| A required notation block is accepted without a reason. | `docs/plans/asset-authoring-synthesis.md` §Risks 5 | The harness's reason rule is checked; a false green is reported, not patched mid-unit. |
| An approved row is edited in place. | `docs/plans/asset-authoring.md` §Per unit | `--verify` and the supersede path; a distinct approver signs. |
| A tenant asset publishes itself. | `migrations/0064_authoring.sql`; `crates/actions/tests/asset_review.rs` | The review gate tests refuse an authoring job or a non-human decision. |
| T17 is assumed live. | `seed/programme.json:ASSET` (`depends_on: [T17]`) | The dependency is read; the register lane may run without T17, the asset life cycle may not. |
| The register's 51-project count and the generated 58-project header are conflated. | Synthesis (2026-12-03) versus the register header (2026-12-12) | Both are cited with their dates; the live count is re-read at the first unit. |
