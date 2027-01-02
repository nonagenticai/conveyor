# DRAFT — ADM phase coverage content: Phase D, Phase E, Phase F, Phase G, Phase H, Phase A, Phase B, Preliminary and Phase C (authored #3157)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3157 ·
**Status:** **DRAFT package content, authored 2026-12-21 (Phases D, E, H, A) and expanded 2026-12-22
(session 20; Phases F, G; Preliminary and Phase C; session 21; Phase B and the mandatory
Preliminary and Phase C catalogue artefacts)** — closes the ADM phase coverage gaps recorded in
`ARCHITECTURE-VISION.md` §8 (Phases A, B, C, D, E, F, G, H and Preliminary). This document itself
is **not a published `architecture_artifact`** and **not a live contract**: no `content_hash`, no
`model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no database row, no approval row, no
new table, no new migration and no new `artifact_type` row belong to it. **Session 30
(2026-12-25) executed live acts**, recorded in
`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/`: the Statement of
Architecture Work and the Request for Architecture Work are live v2; 31 architecture artefacts are
approved; the PROGRAMME model and the CONVEYOR-TECHNOLOGY model are published; the
CONVEYOR-STRATEGY model was published live on 2026-12-29 (revision seq 4
`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; Architecture
Board decision `01a2c1d3-5330-7088-b654-dd660e51e942`; validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1`
ok; the session-30 422 refusal over the then 262,144-byte cap was resolved by the 512 KiB cap).
The gap register below classifies each
row accordingly; every still-open prepared item is **live-pending**, and approval is an owner or
Architecture Board act and is never claimed here.

**Scope boundary.** These artefacts are package content for the conveyor programme's own
architecture records only; they do not govern the TOGAF standard's own evolution (The Open Group
Architecture Forum and how TOGAF's own artefacts change). That absence is expected scope, not a
gap (`ARCHITECTURE-VISION.md` §1).

**Tags.** **`[S]`** = stated in a cited package or repository source; **`[N]`** = new framing or
consolidation wording authored here with no new decision; **`GAP`** = not evidenced in the package
or repository sources, never invented. Prepared contract and artefact content is marked
**prepared — live-pending**.

**Companion payload.** `05-model/ADM-PHASE-ARTEFACTS.json` (`schema: adm-phase-artefacts/v1`)
carries the same content in structured form — the technology baseline and target, the populated
catalogue and matrix entries, the COA reconciliation rows, the change triggers, the prepared
contracts and artefacts, the tailored `adm_profile` content, the terminology register, the
architecture capability project plan and the Phase C conceptual, logical and dissemination views.
`05-model/check_adm_phases.py` validates both files offline
(`python3 -I 05-model/check_adm_phases.py`), including Phase B (`ADMC.6`), the mandatory seeded
artefact-type coverage of all 18 mandatory keys, and the consistent model counts (143 elements /
270 relationships / 4 views).

**Model counts.** `05-model/conveyor-target.archimate.json` is **143 elements / 270 relationships / 4 views**
(DRAFT; 24 `realization` edges added 2026-12-22 session 19 for the COA realization pass §2.3;
no element added by #3157). The Phase D technology architecture model is a separate project
(`CONVEYOR-TECHNOLOGY`, `docs/architecture/conveyor-technology/`, §1.4, 37 elements / 17
relationships / 3 views, added 2026-12-22 session 19; **published 2026-12-25**, `content_hash`
`f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`). The programme model
(`PROGRAMME`, `docs/architecture/programme/models/programme_strategy.archimate.json`) was
**published 2026-12-25**, `content_hash`
`2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308`; the CONVEYOR-STRATEGY
business model (173 elements / 336 relationships / 5 views) is **published live** (live read-back
2026-12-29: revision seq 4 `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; Architecture
Board decision `01a2c1d3-5330-7088-b654-dd660e51e942`; validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1`
ok).

**Sources.** `00-decisions/02-capability-catalogue-decision.md` §4B (ADM cycle) and §6 (prior CU
crosswalk); `00-decisions/03-data-architecture-evolution.md` §3.1, §3.3, §4.1; `01-prior/02-strategy-motivation-analysis.md`
§3.1, §3.6, §3.7, §3.11, §4, §5, §7; `01-prior/01-strategy-motivation-report-plan.md` §7;
`docs/plans/architecture/preliminary/governance-baseline.md` §1–§7;
`docs/plans/T9-architecture-capability.md` §4.3–§4.4; `docs/SPEC_V2.md` §8.1, §8.2, §10.1, §10.2, §10.6;
`03-sources/01-deck-togaf-adm-non-agentic.md` Slides 5, 6, 7, 15, 16, 40; repository files named
per row; `crates/store/src/architecture.rs` (`seed_standard_tx`, the seeded artefact standard);
`migrations/0054_architecture.sql` (the four contract kinds and the `adm_profile` table); `00-decisions/03-data-architecture-evolution.md`
§3.1, §6–§7; `UNITS.md`; `docs/plans/architecture/plateau-plan.md` §1–§5;
`docs/evidence/architecture-buildout/phase-g-compliance-coverage/` (the #3185 prepared evidence
pack); `migrations/0280_waiver_review_calendar.sql`; `migrations/0283_waiver_review_calendar_tenant_fk.sql`;
`crates/domain/src/architecture.rs` (`COMPLIANCE_LEVELS`); `crates/actions/src/architecture.rs`;
`crates/store/src/migrate.rs`; `migrations/README.md`;
`docs/plans/architecture/preliminary/preliminary-phase-assessment.md`;
`docs/plans/architecture/preliminary/governance-baseline.md`;
`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`;
`docs/plans/architecture/preliminary/design-board-charter.md`;
`docs/plans/architecture/preliminary/architecture-maturity-model.md`;
`docs/plans/architecture/preliminary/architecture-skills-framework.md`;
`docs/plans/architecture/preliminary/rcda-practice.md`;
`docs/plans/architecture/architecture-roles-and-capabilities.md`;
`docs/plans/architecture-buildout/PROGRAMME.md`; `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`
(`profile_get`); `docs/design/architecture/data-architecture.md`;
`docs/design/architecture/data-entities.json`; `docs/plans/architecture/data-architecture-review.md`;
`docs/evidence/architecture-buildout/t17-activation/journal.md`.

## 0. Authored artefacts — counts

| Part | Scenario | Authored content | Counts |
|---|---|---|---|
| 1 — Phase D, Technology Architecture | `ADMC.1` | Technology baseline (§1.1), technology target (§1.2), populated `technology_standards` catalogue artefact (§1.3), the `CONVEYOR-TECHNOLOGY` model and three views (§1.4), the `technology_portfolio` catalog (§1.5) and the `application_technology_matrix` / `system_technology_matrix` matrices (§1.6–§1.7) | 18 baseline items; 12 target items; 20 `technology_standards` entries; 37 model elements / 17 relationships / 3 views; 30 `technology_portfolio` entries; 17 application and 13 system matrix entries; 4 gaps: `ADM-D-GAP-01…04` closed (`ADM-D-GAP-01/02` by migration 0285, `ADM-D-GAP-03` by the model 2026-12-22, `ADM-D-GAP-04` live-executed 2026-12-25: 7 Phase D artefact rows approved and the `CONVEYOR-TECHNOLOGY` model published) |
| 2 — Phase E, Opportunities and Solutions | `ADMC.2` | COA-N reconciliation (§2.1), populated `gap_analysis` matrix (§2.2), `candidate_solutions` catalogue (§2.3), `project_context_diagram` (§2.5) and `benefits_diagram` (§2.6) | 6 COA-N rows (0 mapped to a canonical COA, 6 CLOSED dispositions); `gap_analysis` 12 entries `G-01…G-12`; `candidate_solutions` 7 entries `COA-01…COA-07` with 24 realization edges; `project_context_diagram` 14 entries; `benefits_diagram` 14 entries; 9 gaps `ADM-E-GAP-01…ADM-E-GAP-09` (E-01…08 closed 2026-12-22, E-09 live-executed 2026-12-25: 4 Phase E artefact rows approved) |
| 3 — Phase H and Phase A | `ADMC.3` | Change triggers, change unit `CHG-01` and artefacts, `request_for_architecture` contract and the Lean Canvas (§3); Statement of Architecture Work, populated `stakeholder_map`, `requirements_catalog`, `driver_goal_objective` and `solution_concept` (§4) | 7 change triggers; 1 change unit `CHG-01`; 2 change artefacts (live-approved 2026-12-25); 1 `request_for_architecture` contract (live v2 2026-12-25; Design Board active v2 2026-12-29); 9 Lean Canvas blocks (7 sourced, 2 GAP); 1 Statement of Architecture Work (live v2 2026-12-25); `stakeholder_map` 8 entries (11 authored edges); `requirements_catalog` 22 entries (14 typed RQ + 8 CON); `driver_goal_objective` 12 entries; `solution_concept` 8 entries; 4 Phase H gaps `ADM-H-GAP-01…ADM-H-GAP-04` (H-03 closed 2026-12-22, H-04 live-executed 2026-12-25; H-01, H-02 open); 7 Phase A gaps `ADM-A-GAP-01…ADM-A-GAP-07` (A-02…05, 07 closed 2026-12-22, A-01 and A-06 live-executed 2026-12-25) |
| 4 — Phase F, Migration Planning | `ADMC.4` | Prepared `implementation_migration_plan` catalogue (§6): evolution phases 0–4, waves 1–4, measured migration files and plateau roadmap; measured migration ledger at HEAD `ab804c052d` | 26 entries (`IMP-00…IMP-04` 5; `WAVE-1…WAVE-4` 4; `MIG-01…MIG-08` 8; `PL-01…PL-09` 9); highest committed migration `0349_mcp_session.sql` (335 committed migration files, vector ends 349); 4 gaps `ADM-F-GAP-01…ADM-F-GAP-04` (F-01/02 closed 2026-12-22; F-03/04 open — the `implementation_migration_plan` artefact approved 2026-12-25, plateau rows and delivery contract pending) |
| 5 — Phase G, Implementation Governance | `ADMC.4` | Prepared `compliance_review` catalogue (§7): six compliance levels, review/waiver/PDCA review calendar, Phase-G gate refusals, adopted governance baseline, prepared #3185 coverage acts and contract chain | 13 entries `CR-01…CR-13` (artefact approved 2026-12-25); 7 gaps `ADM-G-GAP-01…ADM-G-GAP-07` (G-01…04 closed 2026-12-22, G-05…07 open — the catalogue row is approved; the Design Board is active v2 and one live review/waiver cycle ran 2026-12-29; coverage 100 of 153 and the SoI gate live proof remain) |
| 6 — Preliminary, establishment | `ADMC.5` | Tailored `adm_profile` content (§8.1), terminology register (§8.2), architecture capability project plan (§8.3) and the three seeded mandatory artefacts `principles_catalog`, `principle_derivation` and `principle_realization` (§8.5) | Live adopted profile `conveyor-software-delivery` v3 cited (9 phases, 4 contract kinds, artifact_requirements for a/b/c/d/preliminary; 36-row receipt vs 64-row seeded standard, 64-row read-back done live 2026-12-25); 34 terminology terms `TERM-01…TERM-34`, each with a verbatim source quote; 5 ARCH projects, 11 milestones `MS-01…MS-11`, 28 work packages `WP-01…WP-28`, 6 roles, 2 capabilities, 6 foundations; 33 + 33 + 33 mandatory-artefact entries (catalogue v5 and P0 views); 7 gaps `ADM-P-GAP-01…ADM-P-GAP-07` (P-01…03 closed 2026-12-22, P-04/05/07 live-executed 2026-12-25; P-06 open — profile_tailor targets an adopted immutable profile) |
| 7 — Phase C, Data Architecture | `ADMC.5` | Prepared diagram artefacts under the seeded c/hld types: `conceptual_data` (§9.2), `logical_data` (§9.3), `data_dissemination` (§9.4) and the mandatory `data_entity_catalog` bounded-context catalogue (§9.5), with the measured state at committed HEAD `ab804c052d` | 10 + 12 + 10 + 13 entries (`CD-01…CD-10`, `LD-01…LD-12`, `DD-01…DD-10`: 7 external stores + 3 rules; 13 bounded contexts); 423 tables / 13 contexts / 5304 columns / 28 core entities / 2022 glossary terms / 1130 FK on 384 entities / 335 committed migration files ending `0349_mcp_session.sql`; 7 gaps `ADM-C-GAP-01…ADM-C-GAP-07` (C-01…04 closed 2026-12-22, C-06 closed locally 2026-12-23 by the organisation §3.11 conceptual description, C-05 live-executed 2026-12-25: 3 artefact rows approved; C-07 open — `data_entity_catalog` approved 2026-12-25, DA-R findings open) |
| 8 — Phase B, Business Architecture | `ADMC.6` | Prepared `business_capability_map` over the 24 active capabilities (§10.1), the optional Business-layer view bindings `business_footprint`, `functional_decomposition`, `value_stream_stages` (§10.2), and the optional notation keys `business_use_case` and `process_flow` recorded GAP/not authored (§10.3) | 24 capability entries (`C-01…C-24`; `C-11` opened with M3 on 2026-12-27, `C-23` Research, `C-24` HR staffing); 4 view-binding entries over 5 bound views (2 + 1 + 1); 2 notation keys GAP (no prepared content); 4 gaps `ADM-B-GAP-01…ADM-B-GAP-04` (B-01, B-03 closed 2026-12-22; B-02 open — optional notation not authored; B-04 closed 2026-12-29 — 4 artefact rows approved 2026-12-25, model published revision seq 4 with content_hash `d3e0d6e8…28c8`, Board decision approved) |

**Remaining gaps:** 53 recorded GAP rows across the nine phases, **43 closed and 10 open — live-pending**. Closed (43): `ADM-D-GAP-01…02` by migration 0285; by authored content on 2026-12-22 — `ADM-D-GAP-03` by the `CONVEYOR-TECHNOLOGY` model, `ADM-E-GAP-01…06` by the CLOSED COA-N dispositions, `ADM-E-GAP-07` by 24 realization edges, `ADM-E-GAP-08` by the two Phase E artefacts, `ADM-H-GAP-03` by the Lean Canvas, `ADM-A-GAP-02` by 11 stakeholder edges, `ADM-A-GAP-03` by the RQ types, `ADM-A-GAP-04` by 8 constraint edges, `ADM-A-GAP-05` by the RQ chain edges, `ADM-A-GAP-07` by the `driver_goal_objective` and `solution_concept` artefacts, `ADM-F-GAP-01` by the `implementation_migration_plan` catalogue, `ADM-F-GAP-02` by the measured migration ledger, `ADM-G-GAP-01…04` by the `compliance_review` catalogue, mechanics, gate refusals/governance baseline and the prepared #3185 acts, `ADM-P-GAP-01…03` by the tailored `adm_profile` content, terminology register and architecture capability project plan, `ADM-C-GAP-01…04` by the `conceptual_data`, `logical_data` and `data_dissemination` content and the committed-HEAD measurement, and `ADM-B-GAP-01`/`ADM-B-GAP-03` by the prepared `business_capability_map` content and the existing authored Business-layer view bindings; closed locally 2026-12-23 — `ADM-C-GAP-06` by the organisation-context conceptual description in `docs/design/architecture/data-architecture.md` §3.11 (a documentation change, no live act); and live-executed 2026-12-25 (session 30) — `ADM-A-GAP-01` (Statement of Architecture Work live v2), `ADM-A-GAP-06` (4 Phase A artefact rows approved), `ADM-C-GAP-05` (3 Phase C artefact rows approved), `ADM-D-GAP-04` (7 Phase D artefact rows approved and the `CONVEYOR-TECHNOLOGY` model published), `ADM-E-GAP-09` (4 Phase E artefact rows approved), `ADM-H-GAP-04` (2 Phase H artefact rows approved), `ADM-P-GAP-04` (terminology_register approved), `ADM-P-GAP-05` (project_plan approved) and `ADM-P-GAP-07` (principle_derivation and principle_realization approved); and live-executed 2026-12-29 — `ADM-B-GAP-04` (the 4 Phase B artefact rows approved 2026-12-25, the CONVEYOR-STRATEGY Business-layer model published revision seq 4 with content_hash `d3e0d6e8…28c8`, Architecture Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` and validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1` ok). Open — live-pending (10): `ADM-B-GAP-02`, `ADM-C-GAP-07`, `ADM-F-GAP-03`, `ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`, `ADM-H-GAP-01`, `ADM-H-GAP-02`, `ADM-P-GAP-06`. No target, COA mapping, edge, type, Lean Canvas cell, migration id, compliance level, profile row, live review or approval is invented.

---

## 1. Phase D — Technology Architecture (`ADMC.1`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase D row:
facilitating capabilities **C-02** and **C-08**; artefacts `technology_standards`; tool and
technology service rows; phase D advance BUILT. `docs/SPEC_V2.md` §8.1 Phase D names the mandatory
artefacts: Technology Standards and Technology Portfolio catalogs; Application/Technology and
System/Technology matrices; Platform Decomposition, Processing, Environments and Locations
diagrams; contract: technology contract. Deck 1 Slide 5: "D Technology architecture — Document the
technology used to support architecture work. Align these definitions with ADM and RCDA. Examples
include modeling tools, a shared repository, presentation tools and document editors."

**Seeded standard `[S]`.** The seeded `artifact_type` standard carries `technology_standards` — Technology Standards Catalog, `catalog`, phase `d`, plateau `hld`, mandatory (`crates/store/src/architecture.rs` `seed_standard_tx`). On 2026-12-22 (session 18) migration `0285_phase_d_technology_artifact_types.sql` and `seed_standard_tx` added the other six Phase D types named by `SPEC_V2.md` §8.1, all non-mandatory at `d`/`hld`: `technology_portfolio` (catalog), `application_technology_matrix` and `system_technology_matrix` (matrices), and `platform_decomposition`, `processing` and `environments_locations` (diagrams — the TOGAF standard's "Environments and Locations" is one diagram; the earlier "four diagrams" count is corrected to three). `ADM-D-GAP-01` and `ADM-D-GAP-02` are therefore closed; the seeded rows are standard rows, not authored artefacts, so no live artefact row is claimed.

### 1.1 Technology baseline (as-is) `[S]`

The 18 baseline items are grounded in the repository files named in the Source column and are
carried as `phase_d.technology_baseline` in `ADM-PHASE-ARTEFACTS.json`. The ArchiMate technology
kind column uses the four Technology-layer kinds of the profile (`node`, `system_software`,
`technology_service`, `artifact`; `crates/domain/src/profile/archimate.rs`).

| ID | Kind | Baseline item | Source-grounded state | Source |
|---|---|---|---|---|
| TECH-B-01 | `node` | Kubernetes cluster — conveyor namespace | `conveyor` namespace, ingress `conveyor.nonagentic.ai`, PgBouncer pool entry, gitops `rust-service.yml` CI archetype; runtime pods serve the single binary on port 8930 | `docs/SPEC.md` 5.9 Deployment; `docs/design/STUDIO-SPEC.md`; `docs/SPEC_V2.md` §10.6 |
| TECH-B-02 | `node` | Local docker compose proof environment | `db` 5439 (`pgvector/pgvector:0.8.7-pg19`), `pgbouncer` 6439, `redis` 6380, `app` 8930, `worker`, `strata-db`, `strata-rag`; proof environment only | `compose.yaml`; `docs/SPEC.md` 5.9 Deployment |
| TECH-B-03 | `system_software` | PostgreSQL 19 + pgvector 0.8.7 record database | image `pgvector/pgvector:0.8.7-pg19`; one record database; `sqlx::migrate!` embeds `migrations/`; an applied migration is never edited; expand/contract mandatory | `compose.yaml`; `migrations/README.md` |
| TECH-B-04 | `system_software` | PgBouncer v1.26.1-p0 transaction pooler | image `edoburu/pgbouncer:v1.26.1-p0`; `POOL_MODE transaction`; SCRAM auth; `SERVER_RESET_QUERY` resets `row_security`, `default_transaction_read_only`, `app.current_tenant`, `app.current_user` | `compose.yaml`; `docs/SPEC.md` 5.9 Deployment |
| TECH-B-05 | `system_software` | Redis 8.10.1-alpine event bus | image `library/redis:8.10.1-alpine`; nudge only, no persistence; Postgres remains the only system of record | `compose.yaml`; `docs/SPEC_V2.md` §10.6 |
| TECH-B-06 | `technology_service` | MinIO object storage | S3 API to tenant-prefixed keys, server-side encryption, content hash, size cap; bucket administration is never a job action | `docs/SPEC_V2.md` §10.1, §10.2, §11.10 |
| TECH-B-07 | `technology_service` | inference-router | OpenAI-compatible inference router: captured contract, provider routing and inference ledger (`conveyor-inference-router`) | `apps/inference-router/Cargo.toml`; `docs/SPEC_V2.md` §10.1 |
| TECH-B-08 | `technology_service` | laya System-1 decision service | `POST /v1/systemone`; 1500 ms default / 3 s hard budget; fail policy per decision policy; estate laya behind a Jev-compatible bridge on the DGX host | `docs/SPEC_V2.md` §7.2, §10.2 |
| TECH-B-09 | `technology_service` | strata knowledge and memory service | `strata_rag` / `strata_ingest` via `knowledge.query`, `ingest.*`, `memory.consolidate`; never the system of record | `docs/SPEC_V2.md` §10.1, §10.2; `compose.yaml` |
| TECH-B-10 | `system_software` | conveyor-server binary | `serve \| migrate \| worker \| admin`; Axum/Tokio/sqlx composition root; `BIND_ADDR 0.0.0.0:8930` | `apps/server/Cargo.toml`; `compose.yaml`; `Cargo.toml` |
| TECH-B-11 | `system_software` | Rust 1.101.0 toolchain on Debian 12 slim | Rust 1.101.0 (edition 2024; rustfmt, clippy) on `mirror.gcr.io/library/debian:12-slim` pinned by digest; `ARG RUST_TOOLCHAIN=1.101.0` | `rust-toolchain.toml`; `Cargo.toml`; `Dockerfile` |
| TECH-B-12 | `technology_service` | MCP surface `/mcp` | `rmcp 3.9.0` streamable HTTP server/client; agent platform acts as an MCP consumer; licence bearer; MCP tasks | `Cargo.toml`; `docs/SPEC_V2.md` §0.3, §10.2 |
| TECH-B-13 | `artifact` | Leptos web UI bundle (`apps/web`) | `conveyor-web`, Leptos `0.9.0-rc2` csr/WASM; `cargo-leptos 0.3.11`; `wasm-bindgen 0.2.130`; binaryen `version_123`; static site at `/out/site` | `docs/decisions/0001-ui-stack.md`; `apps/web/Cargo.toml`; `Cargo.toml`; `Dockerfile` |
| TECH-B-14 | `artifact` | Gemba Walk client and game UI target | `apps/walk` static sub-site at `/walk/`; Bevy-only game UI decided (ADR 0027); `bevy_ecs =0.20.1` in `crates/walk-world` built to `wasm32-unknown-unknown` | `docs/decisions/0021-gemba-walk-client.md`; `docs/decisions/0027-bevy-game-ui.md`; `crates/walk-world/Cargo.toml`; `Dockerfile` |
| TECH-B-15 | `technology_service` | Auxiliary workspace service binaries | `licenses`; `billing-shim`; `host-agent`; `media`; `research`; `scientific` | `apps/licenses/Cargo.toml`; `apps/billing-shim/Cargo.toml`; `apps/host-agent/Cargo.toml`; `apps/media/Cargo.toml`; `apps/research/Cargo.toml`; `apps/scientific/Cargo.toml` |
| TECH-B-16 | `technology_service` | In-process tool broker | registered destination aliases, sealed credential profiles, closed input schema, effect classes, one `tool_call` ledger row; no sidecar, no new port | `docs/SPEC_V2.md` §10.2, §10.6, §11.3 |
| TECH-B-17 | `artifact` | ArchiMate profile `conveyor-archimate-3.2-v1` | 61 element kinds / 11 relationship kinds including `plateau` and `implementation_event` and the ArchiMate 3.2 registry relationship matrix (11,443 allowed triples); profile-scoped legality only; Technology kinds `node`, `system_software`, `technology_service`, `artifact`, `device`, `technology_collaboration`, `technology_interface`, `path`, `communication_network`, `technology_function`, `technology_process`, `technology_interaction`, `technology_event` | `crates/domain/src/profile/archimate.rs`; `05-model/check_model.py` |
| TECH-B-18 | `artifact` | Embedded Postgres migration set | `sqlx::migrate!` embeds `migrations/`; an applied migration is never edited; expand/contract mandatory; ledger `scripts/check-migration-ledger.py --check` | `migrations/README.md`; `scripts/check-migration-ledger.py`; `Dockerfile`; `docs/SPEC_V2.md` §8.1 |

### 1.2 Technology target (to-be) `[S]`

The 12 target items are carried as `phase_d.technology_target`. They restate only the decided
target architecture and the repository standards; where the target needs an artefact or document
that no source states, the item or §1.8 records GAP.

| ID | Kind | Target item | Source-grounded state | Source |
|---|---|---|---|---|
| TECH-T-01 | `system_software` | One Postgres record database, one schema | the only system of record; one service = one database = one database user (CON-07); no new table; landed on the lane: C-U1 `0288_capability_domain_vocabulary.sql` and C-U2 `0233_trace_link_meta.sql` (trace meta column, R-17), both expand-only; C-U4 join anchors proposed, renumbered at pickup (not landed); DU4 drop `business_capability` not landed | `00-decisions/03-data-architecture-evolution.md` §1, §4; `ARCHITECTURE-VISION.md` §7; `migrations/0288_capability_domain_vocabulary.sql`; `migrations/0233_trace_link_meta.sql` |
| TECH-T-02 | `technology_service` | One `models.*` Motivation/Strategy graph and `architecture_artifact` deliverable layer | `models.publish` freezes a revision with `content_hash`; typed rows authoritative and bound by `trace_link`; `architecture_artifact` as the typed ADM deliverable layer; no second store | `00-decisions/03-data-architecture-evolution.md` §3.1, §3.2; `ARCHITECTURE-VISION.md` §4 |
| TECH-T-03 | `technology_service` | Three interaction surfaces only | Leptos web UI (`apps/web`), Bevy Gemba Walk (`apps/walk`), MCP (`/mcp`); the agent platform is an MCP client, not a fourth surface | `00-decisions/02-capability-catalogue-decision.md` §3b; `docs/SPEC_V2.md` §0.3 |
| TECH-T-04 | `artifact` | Profile `conveyor-archimate-3.2-v1` (61 kinds / 11 relationships) | profile-scoped legality only; no full ArchiMate 3.2 certification claim; Technology kinds `node`, `system_software`, `technology_service`, `artifact`, `device`, `technology_collaboration`, `technology_interface`, `path`, `communication_network`, `technology_function`, `technology_process`, `technology_interaction`, `technology_event` | `crates/domain/src/profile/archimate.rs`; `05-model/README.md` |
| TECH-T-05 | `technology_service` | Single service image on port 8930 | same binary (`serve \| migrate \| worker \| admin`), same Postgres, same namespace, no new port; the static web bundle is served by the same image | `docs/SPEC_V2.md` §10.6; `Dockerfile`; `apps/server/Cargo.toml` |
| TECH-T-06 | `system_software` | MinIO storage adapter for document bytes | S3 API to tenant-prefixed keys, server-side encryption, content hash, size cap; bucket administration never a job action | `docs/SPEC_V2.md` §10.2, §11.10 |
| TECH-T-07 | `system_software` | Redis bus as nudge, never the record | outbox relay; Postgres remains the only system of record; no additional datastore | `docs/SPEC_V2.md` §10.6 |
| TECH-T-08 | `technology_service` | One governed tool boundary (broker and MCP) | every service a versioned toolkit; zero-call toolkits retired or justified; registered destination alias, effect class, `tool_call` ledger; agent platform via `/mcp` only | `00-decisions/02-capability-catalogue-decision.md` §3b; `docs/SPEC_V2.md` §10.2, §11.3 |
| TECH-T-09 | `technology_service` | Inference and knowledge services | `inference-router` for text; `laya` on the DGX host for System-1; `strata_rag`/`strata_ingest` for knowledge; the conveyor hosts no model; every model call ledgered and budgeted | `docs/SPEC_V2.md` §7.2, §10.1, §10.2 |
| TECH-T-10 | `artifact` | Deterministic render and publish path | `crates/render` deterministic SVG/PNG/PDF; publish-time Markdown to HTML via `pulldown-cmark 0.13.6` with raw HTML neutralised; documents byte-backed in MinIO under tenant prefixes | `Cargo.toml`; `crates/render/src/lib.rs`; `docs/SPEC_V2.md` §10.1 |
| TECH-T-11 | `technology_service` | In-process agent loop and Executor seam | one internal agent loop (`agent.run`) configured by `capability_agent`; Executor seam (T0, D61); tools only through the broker; no external runtime dependency | `docs/SPEC_V2.md` §10.6, §10.2 |
| TECH-T-12 | `artifact` | Technology standards catalogue (Phase D, HLD) | this `technology_standards` artefact is the applied standard set for build and runtime (Rust 1.101.0, PostgreSQL 19, PgBouncer, Redis, MinIO, Leptos, Bevy, rmcp, Debian 12 slim, port 8930) | `05-model/ADM-PHASES.md` §1; `crates/store/src/architecture.rs` `seed_standard_tx` |

### 1.3 `technology_standards` catalogue artefact (populated) `[S]`

**Artefact binding.** `artifact_type_key: technology_standards` · `artifact_kind: catalog` ·
`phase_code: d` · `plateau: hld` · status **draft — prepared package content** (no live row, no
approval, no `content_hash`). Because `technology_standards` is a catalog, `axis_b` is empty on
every entry and the category lives in the entry value.

| Entry | Category | Standard | Applied value | Source |
|---|---|---|---|---|
| TS-01 | language-toolchain | Rust toolchain pinned 1.101.0 | channel 1.101.0; edition 2024; workspace `rust-version` 1.101.0; components rustfmt, clippy | `rust-toolchain.toml`; `Cargo.toml`; `Dockerfile` |
| TS-02 | server-runtime | Axum on Tokio | `axum 0.8.9`; `tokio 1.53.3`; `tower 0.5`; `tower-http 0.7.1`; single binary `conveyor` | `Cargo.toml`; `apps/server/Cargo.toml` |
| TS-03 | database | PostgreSQL 19 with pgvector and sqlx 0.9.0 | `pgvector/pgvector:0.8.7-pg19`; `sqlx 0.9.0` (runtime-tokio, tls-rustls, postgres, migrate, macros, json, uuid, chrono, rust_decimal); `sqlx::migrate!` | `compose.yaml`; `Cargo.toml`; `migrations/README.md` |
| TS-04 | pooling | PgBouncer v1.26.1-p0 transaction pooling | `edoburu/pgbouncer:v1.26.1-p0`; transaction mode; SCRAM; reset query per release | `compose.yaml`; `docs/SPEC.md` 5.9 Deployment |
| TS-05 | event-bus | Redis 8.10.1-alpine nudge bus | `library/redis:8.10.1-alpine`; no persistence; Postgres is the only system of record | `compose.yaml`; `docs/SPEC_V2.md` §10.6 |
| TS-06 | object-storage | MinIO S3 API | tenant-prefixed keys, server-side encryption, content hash, size cap; storage adapter only | `docs/SPEC_V2.md` §10.1, §10.2, §11.10 |
| TS-07 | web-ui | Leptos CSR/WASM (`apps/web`) | `leptos 0.9.0-rc2` (csr); `leptos_router 0.9.0-rc2`; `wasm-bindgen 0.2.130`; `cargo-leptos 0.3.11`; `wasm-bindgen-cli 0.2.130`; binaryen `version_123` | `docs/decisions/0001-ui-stack.md`; `Cargo.toml`; `apps/web/Cargo.toml`; `Dockerfile` |
| TS-08 | game-ui | Bevy-only game UI; `bevy_ecs =0.20.1` | Bevy-only game UI (ADR 0027); normal web UI stays Leptos; `bevy_ecs =0.20.1` in `crates/walk-world` built to wasm32; `apps/walk` static sub-site at `/walk/` | `docs/decisions/0027-bevy-game-ui.md`; `docs/decisions/0021-gemba-walk-client.md`; `crates/walk-world/Cargo.toml`; `Dockerfile` |
| TS-09 | mcp | rmcp 3.9.0 streamable HTTP | `rmcp 3.9.0` server/client; surface `/mcp`; agent platform is an MCP consumer | `Cargo.toml`; `docs/SPEC_V2.md` §0.3, §10.2 |
| TS-10 | api-schema | utoipa and schemars ActionSpec projection | `utoipa 6.0.0`; `utoipa-axum 0.3.0`; `schemars 1.2.3`; `inventory 0.3.25`; `sha2 0.11.1` | `Cargo.toml`; `docs/SPEC_V2.md` §10.4 |
| TS-11 | tls-crypto | rustls with aws-lc-rs | `tokio-rustls 0.26.6` (aws_lc_rs); `reqwest 0.13.5` (rustls); sqlx tls-rustls; webpki-roots deliberately absent | `Cargo.toml`; `Dockerfile` |
| TS-12 | auth-tokens | jsonwebtoken 12.0.0 (aws_lc_rs) | `jsonwebtoken 12.0.0`; auth-code + PKCE S256; access token in memory | `Cargo.toml`; `docs/decisions/0001-ui-stack.md` |
| TS-13 | markdown-publish | pulldown-cmark 0.13.6 | one publish-time Markdown to HTML renderer; raw HTML neutralised | `Cargo.toml` |
| TS-14 | observability | tracing and metrics | `tracing 0.1.44`; `tracing-subscriber 0.3.23`; `metrics 0.25.1`; `metrics-exporter-prometheus 0.19.0` | `Cargo.toml` |
| TS-15 | serialization-config | serde, serde_json, serde-saphyr, toml | `serde 1.0.229`; `serde_json 1.0.157`; `serde-saphyr =3.0.0`; `toml 1.2.1` | `Cargo.toml` |
| TS-16 | identifiers-math-time | uuid, chrono, rust_decimal, statrs | `uuid 1.28.0` (v7, v5); `chrono 0.4.45`; `rust_decimal 1.43.0`; `statrs 0.19.1` | `Cargo.toml` |
| TS-17 | container-runtime | Debian 12 slim multi-stage image on port 8930 | base `mirror.gcr.io/library/debian:12-slim` pinned by digest; one image serves API + static web + walk wasm; port 8930 | `Dockerfile`; `docs/SPEC_V2.md` §10.6; `compose.yaml` |
| TS-18 | migrations | `sqlx::migrate!` embedded migrations; expand/contract mandatory | migrations embedded at compile time; applied files never edited; ledger check | `migrations/README.md`; `scripts/check-migration-ledger.py`; `Dockerfile` |
| TS-19 | archimate-profile | `conveyor-archimate-3.2-v1` | 61 element kinds / 11 relationship kinds; the ArchiMate 3.2 registry relationship matrix (11,443 allowed triples; ruleset version 2); profile-scoped legality only; constraints in the package model are `requirement` with `meta.type='constraint'`; stages are `value_stream` elements `meta.key='st-xx'` | `crates/domain/src/profile/archimate.rs`; `05-model/check_model.py` |
| TS-20 | ci-gate | `preflight.yml` compile/lint verdict; no local Rust compilation | GitHub-hosted `.github/workflows/preflight.yml`; local static gate `scripts/ci/early-gate.sh`; CON-08 | `.github/workflows/preflight.yml`; `scripts/ci/early-gate.sh`; `01-prior/02-strategy-motivation-analysis.md` §3.7 |

### 1.4 Technology architecture model `[N]`

**Model binding.** `project_key: CONVEYOR-TECHNOLOGY` · `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`
· `phase_code: d` · `plateau: hld` · status **published 2026-12-25 (session 30)** — validated and
published as version 2, `content_hash` `f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`,
Board decision `01a2ac6c-d702-75db-8211-7fa848242a57`. Authored 2026-12-22 (session 19) to close
`ADM-D-GAP-03`; `scripts/model-artefacts.py --check --project CONVEYOR-TECHNOLOGY` exits 0.

The model carries **37 elements / 17 relationships / 3 views**: one element per baseline row
(`TECH-B-01`…`TECH-B-18`, keys `tech-b-01`…`tech-b-18`) and one per target row (`TECH-T-01`…`TECH-T-12`,
keys `tech-t-01`…`tech-t-12`) of the kind the row names, plus one `technology_function` (`tf-01`,
the conveyor-server runtime functions serve | migrate | worker | admin), four `technology_process`
elements (`tp-01` database migration run, `tp-02` outbox relay publish, `tp-03` publish-time
Markdown to HTML rendering, `tp-04` deterministic diagram render) and two `location` elements
(`loc-01` production runtime environment, `loc-02` local docker compose proof environment), each
derived from the baseline/target text. Every edge is legal under the ArchiMate 3.2 registry
relationship matrix (`relationship_allowed`).

| View key | Diagram key (`artifact_type_key`) | `meta.viewpoint` | Drawn |
|---|---|---|---|
| `view-platform-decomposition` | `platform_decomposition` | Technology | 8 edges: `tech-b-02` composition of `tech-b-03`, `tech-b-04`, `tech-b-05`, `tech-b-10`; `tech-b-01` composition of `tech-b-10`; `tech-b-02` serving `tech-b-09`; `tech-b-10` serving `tech-b-12` and `tech-b-16` |
| `view-processing` | `processing` | Technology Usage | 7 edges: `tf-01` triggering `tp-01`…`tp-04`; `tech-b-01` and `tech-b-02` assignment of `tp-01`; `tp-01` access `tech-b-18` |
| `view-environments-locations` | `environments_locations` | Implementation and Deployment | 2 edges: `loc-01` aggregation `tech-b-01`; `loc-02` aggregation `tech-b-02` |

The three bindings are `docs/architecture/conveyor-technology/artefacts/platform_decomposition.json`,
`artefacts/processing.json` and `artefacts/environments_locations.json` (manifest
`docs/architecture/conveyor-technology/manifest.json`). The model was validated and published
2026-12-25 (session 30), and the seven Phase D artefact rows were approved (`ADM-D-GAP-04` closed).
The Motivation/Strategy model `conveyor-target.archimate.json` is 143 elements / 270 relationships
/ 4 views).

### 1.5 `technology_portfolio` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: technology_portfolio` · `artifact_kind: catalog` ·
`phase_code: d` · `plateau: hld` · status **draft — prepared package content**. Thirty entries:
the 18 baseline rows `TECH-B-01`…`TECH-B-18` and the 12 target rows `TECH-T-01`…`TECH-T-12`, each
with its `name`, `kind`, `set` (`baseline` | `target`), `description`, `model_element` key
(`tech-b-01`…, `tech-t-01`…) in the `CONVEYOR-TECHNOLOGY` model and its cited `source` (the same
content as the §1.1 and §1.2 tables above); catalog `axis_b` is empty.

### 1.6 `application_technology_matrix` artefact content (populated)

**Artefact binding.** `artifact_type_key: application_technology_matrix` · `artifact_kind: matrix` ·
`phase_code: d` · `plateau: hld` · status **draft — prepared package content**. Seventeen entries
`AT-01`…`AT-17` (each entry's `axis_a` is the unique cell id, `axis_b` the technology element);
the value carries the application element (`TECH-B-10` conveyor-server binary, `TECH-B-13` Leptos
web UI bundle, `TECH-B-14` Gemba Walk client, `TECH-B-15` auxiliary workspace service binaries), the
technology, the relationship and its evidence.

| Application | Technology (`axis_b`) | Relationship | Evidence |
|---|---|---|---|
| `TECH-B-10` | `TECH-B-01` | runs on | runtime pods serve the single conveyor binary on port 8930 |
| `TECH-B-10` | `TECH-B-03` | uses | the only system of record; `sqlx::migrate!` embeds migrations/ |
| `TECH-B-10` | `TECH-B-04` | uses | PgBouncer pool entry; `POOL_MODE transaction`; SCRAM auth |
| `TECH-B-10` | `TECH-B-05` | publishes to | outbox relay publishes here; Postgres remains the only system of record |
| `TECH-B-10` | `TECH-B-06` | uses | documents byte-backed in MinIO under tenant prefixes |
| `TECH-B-10` | `TECH-B-07` | calls | inference-router for text |
| `TECH-B-10` | `TECH-B-08` | calls | laya on the DGX host for System-1 |
| `TECH-B-10` | `TECH-B-09` | calls | `strata_rag` / `strata_ingest` for knowledge |
| `TECH-B-10` | `TECH-B-11` | built with | Rust 1.101.0 on Debian 12 slim; one image serves API + static web + walk wasm |
| `TECH-B-10` | `TECH-B-12` | exposes | MCP surface `/mcp`; rmcp 3.9.0 streamable HTTP server/client |
| `TECH-B-10` | `TECH-B-16` | hosts | in-process tool broker; no sidecar, no new port |
| `TECH-B-10` | `TECH-B-18` | applies | `sqlx::migrate!` embeds migrations/; an applied migration is never edited |
| `TECH-B-13` | `TECH-B-01` | served by | static site copied to `/out/site`; the static web bundle is served by the same image |
| `TECH-B-13` | `TECH-B-11` | built with | Leptos 0.9.0-rc2 csr/WASM; cargo-leptos 0.3.11; wasm-bindgen 0.2.130 |
| `TECH-B-14` | `TECH-B-01` | served by | `apps/walk` static sub-site at `/walk/`; one image serves API + static web + walk wasm |
| `TECH-B-14` | `TECH-B-11` | built with | `bevy_ecs =0.20.1` in `crates/walk-world` built to wasm32-unknown-unknown |
| `TECH-B-15` | `TECH-B-01` | deployed beside | auxiliary workspace service binaries (deployment target GAP) |

Every entry cites its source in `ADM-PHASE-ARTEFACTS.json`; a cell with no source stays GAP.

### 1.7 `system_technology_matrix` artefact content (populated)

**Artefact binding.** `artifact_type_key: system_technology_matrix` · `artifact_kind: matrix` ·
`phase_code: d` · `plateau: hld` · status **draft — prepared package content**. Thirteen entries
`ST-01`…`ST-13` (each entry's `axis_a` is the unique cell id, `axis_b` the technology element);
the value names the system (`SYS-01` conveyor platform, `SYS-02` strata knowledge and memory
service, `SYS-03` inference-router, `SYS-04` laya System-1 decision service, `SYS-05` MCP surface
`/mcp`, `SYS-06` in-process tool broker), the technology and its evidence.

| System | Technology (`axis_b`) | Evidence |
|---|---|---|
| `SYS-01` | `TECH-B-03` | the only system of record; `sqlx::migrate!` embeds migrations/ |
| `SYS-01` | `TECH-B-04` | PgBouncer pool entry; `POOL_MODE transaction` |
| `SYS-01` | `TECH-B-05` | outbox relay publishes here; a nudge only, no persistence |
| `SYS-01` | `TECH-B-06` | documents byte-backed in MinIO under tenant prefixes |
| `SYS-01` | `TECH-B-17` | the ArchiMate profile `conveyor-archimate-3.2-v1` (61 element kinds / 11 relationship kinds) |
| `SYS-01` | `TECH-B-18` | `sqlx::migrate!` embeds migrations/ |
| `SYS-02` | `TECH-B-02` | `strata-db` and `strata-rag` services in the compose proof environment |
| `SYS-02` | `TECH-B-01` | deployment target GAP (no source states the cluster placement) |
| `SYS-03` | `TECH-B-01` | deployment target GAP (no source states the cluster placement) |
| `SYS-04` | `TECH-B-01` | estate laya behind a Jev-compatible bridge on the DGX host (location GAP) |
| `SYS-05` | `TECH-B-01` | runtime pods serve the single conveyor binary on port 8930; MCP surface `/mcp` |
| `SYS-06` | `TECH-B-01` | in-process tool broker; no sidecar, no new port |
| `SYS-06` | `TECH-B-03` | one `tool_call` ledger row |

### 1.8 Phase D gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-D-GAP-01` | Technology Portfolio catalog | **closed 2026-12-22**: `technology_portfolio` is a seeded `artifact_type` row (migration 0285, catalog/d/hld, non-mandatory); no authored artefact row yet (prepared only) | `docs/SPEC_V2.md` §8.1; `migrations/0285_phase_d_technology_artifact_types.sql`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-D-GAP-02` | Application/Technology and System/Technology matrices; Platform Decomposition, Processing, Environments and Locations diagrams | **closed 2026-12-22**: `application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing` and `environments_locations` are seeded `artifact_type` rows (migration 0285, d/hld, non-mandatory); no authored artefact row yet (prepared only) | `docs/SPEC_V2.md` §8.1; `migrations/0285_phase_d_technology_artifact_types.sql`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-D-GAP-03` | Technology-layer model elements | **closed 2026-12-22 (session 19)**: the Phase D Technology Architecture model is authored as the `CONVEYOR-TECHNOLOGY` project (`docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; 37 elements — the 18 baseline items `TECH-B-01…TECH-B-18`, the 12 target items `TECH-T-01…TECH-T-12` and the processing/location elements derived from them — 17 matrix-legal relationships and the three Phase D views, §1.4); the DRAFT Motivation/Strategy model is 143 elements / 270 relationships / 4 views; offline draft, no live publish | `docs/architecture/conveyor-technology/manifest.json`; `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; `05-model/ADM-PHASES.md`; `crates/domain/src/profile/archimate.rs` |
| `ADM-D-GAP-04` | Live `technology_standards` artefact row and Board approval | **closed 2026-12-25 — live-executed (session 30)**: the 7 Phase D artefact rows (`technology_standards`, `technology_portfolio`, `application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing`, `environments_locations`) were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved; the `CONVEYOR-TECHNOLOGY` model was validated and published (`content_hash` `f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`, version 2, Board decision `01a2ac6c-d702-75db-8211-7fa848242a57`) | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-fast-model-technology.json` |

---

## 2. Phase E — Opportunities and Solutions (`ADMC.2`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase E row:
facilitating capabilities **C-20**, **C-21**, **C-02**; artefacts `gap_analysis`,
`candidate_solutions`, `project_context_diagram`, `benefits_diagram`, `solution_concept`; phase E
advance BUILT. `docs/SPEC_V2.md` §8.1 Phase E: gap analysis, candidate solutions, work packages;
Project Context Diagram; Benefits Diagram. Deck 1 Slide 6 names the Phase E concerns
(organisational change, architect roles and development paths, meeting and decision forums,
review points and consequences for non-compliance).

### 2.1 COA reconciliation — prior `COA-N1…COA-N6` to canonical `COA-01…COA-07`

**Rule.** Every prior `COA-N1…COA-N6` proposal of `01-prior/02` §7 (and its unit mapping in
`01-prior/01` §7) is mapped to exactly one canonical `COA-01…COA-07` id of `01-prior/02` §3.11 or
to an explicit GAP. The prior report plan §7 states that the COA-N proposals "are courses of
action (Strategy concepts); they map onto phases and units, not onto a second unit numbering". The
prior→canonical unit crosswalk is in `00-decisions/02-capability-catalogue-decision.md` §6
(`CU1`→C-U2, `CU2`→C-U3, `CU3`→C-U4, `CU4`→C-U5, `CU5`→C-U8, `CU6`→C-U7, `CU7`→C-U6, `CU8`
merged into C-U5; `C-U9` and `C-U1` are new).

| Prior id | Prior proposal (`01-prior/02` §7) | Canonical id | Gap id | Related canonical (content only) | Prior-mapped canonical units | Rationale and source |
|---|---|---|---|---|---|---|
| COA-N1 | Connect the strategy spine (Motivation + Strategy as linkable rows, not a new store) | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-01` | none (related capability C-02) | C-U2, C-U3, C-U5, C-U7 | architecture-buildout action (gaps G-01, G-05, G-10), realised by CAP-02 -> C-02 (`01-prior/02` §3.9); report plan §7 `CU1+CU2+CU6 (+CU8)`; no canonical COA equivalent |
| COA-N2 | Finish D1 in the schema: campaign as programme, strategy set linked to goal/outcome/capability/benefit | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-02` | COA-02 (the VS-03 chain it makes traceable; not equivalent) | C-U4, C-U5 | D1/D5 schema join (gaps G-02, G-03, G-11); report plan §7 `CU3 (+CU8)`; related to COA-02 but not equivalent |
| COA-N3 | Measure before expanding the funnel; close benefits and Phase-G evidence gaps | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-03` | COA-06 (measurement intent only; not equivalent) | C-U5 (+ tracks PT-1, PT-2) | benefit baselines BL-01…BL-05 and the 100 live contracts without review (G-06, G-07); report plan §7 `parallel track + CU4/CU8`; not canonical COA-06 (CMMI-5 configuration loop) |
| COA-N4 | Publish one programme-level ArchiMate 3.2 Motivation+Strategy model through the existing `models.*` / `architecture.artifacts_*` path | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-04` | none | C-U6, C-U9 | programme-model publication and capability-model drift closure (G-09, G-10); report plan §7 `CU7` -> C-U6 plus C-U9 (model core, `04` §9 MF-4); no canonical COA equivalent |
| COA-N5 | Register current courses of action and value-stream stages as rows that steer the portfolio and tranche review | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-05` | COA-04, COA-05, COA-06 (the content it names) | C-U5, C-U6, C-U8 | registration mechanism (gap G-05), not a course of action; report plan §7 `CU4/CU5 + CU7 read`; names V2-ROADMAP waves, C2 data governance, T20, M7, CMMI-5, which belong to COA-04/05/06 |
| COA-N6 | Keep the strategic boundary explicit as the model grows (deferred kinds stay deferred; non-goals hold) | — CLOSED 2026-12-22 (not a course of action) | `ADM-E-GAP-06` | none | none | guardrail and non-goal boundary (CON-01…CON-06); report plan §7 maps COA-N6 to guardrails §9; not a course of action |

**Canonical `COA-01…COA-07` (current, from `01-prior/02` §3.11)** — with realizing capabilities
and realized goals recomputed from the DRAFT model (`conveyor-target.archimate.json`):

| Canonical COA | Definition | Status (as printed) | Realizing capabilities (model `realization`) | Goals realized (model `realization`) |
|---|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | C-01 | GO-04, GO-08 |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | C-10, C-12, C-13, C-14, C-15 | GO-08 |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial (receipts pending; web-presence gaps 2026-12-13) | C-12, C-13, C-14, C-15 | GO-08, GO-10 |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | C-01, C-06, C-07, C-22 | GO-01, GO-02, GO-05, GO-06, GO-09, GO-12 |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | C-09 | GO-03, GO-05 |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | C-07 | GO-06 |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | C-08, C-17 | GO-07, GO-11, GO-12 |

**Result (2026-12-22, session 19):** 6 prior rows, **0 mapped to a canonical COA and 6 CLOSED** —
each prior proposal is disposed as *not a course of action* (an architecture-buildout action, a
schema join, a measurement programme, a model publication, a registration mechanism, or a
guardrail boundary) with its related canonical COA named where the content matches
(`ADM-E-GAP-01…06` closed); no canonical COA is equivalent to any prior COA-N proposal, no mapping
is invented. All 7 canonical COAs are covered in §2.3 with realization edges
(`ADM-E-GAP-07` closed 2026-12-22, below).

### 2.2 `gap_analysis` matrix artefact content (populated) `[S]`

**Artefact binding.** `artifact_type_key: gap_analysis` · `artifact_kind: matrix` ·
`phase_code: e` · `plateau: hld` · status **draft — prepared package content**. Twelve entries
`G-01…G-12` (the prior gap analysis `01-prior/02` §5), each with its package disposition and
status; matrix `axis_b` names the disposition owner or track.

| Gap | Target / disposition (`axis_b`) | Gap and package disposition | Status |
|---|---|---|---|
| G-01 | C-U9 / C-U6 (models.* graph) | Motivation/Strategy no first-class rows -> one `models.*` graph; typed rows authoritative and bound by `trace_link`; C-U9 publishes the programme model core and C-U6 binds it | DECIDED — delivery pending |
| G-02 | C-U4 (join anchors, proposed) | strategy_set, campaign, lead unanchored -> C-U4 join anchors (proposed; renumbered at pickup — not landed at head) add nullable scope anchors with tenant-composite FKs; strict `campaign.create` requires a published COA element; `campaign.get\|list` | DECIDED — delivery pending |
| G-03 | C-U5 (benefits.trace) | benefit_link text columns -> `benefits.trace` resolves `capability_ref`, `strategic_objective`, `operational_outcome` at read time with `unlinked[]`; no FK rewrite; C-U5 merges prior CU8 | DECIDED — delivery pending |
| G-04 | P-U1 / P-U2 (PF-1 v5) | two conflicting principle catalogues -> one PF-1 v5 catalogue in a fresh namespace, crosswalk and duplicate guard; P-U1 snapshot, P-U2 re-key and lint; owner decisions R-01/R-02 | DELIVERED — #3146; snapshot `docs/architecture/principles/catalogue.v5.json` present |
| G-05 | C-U9 (stages and COA elements) | flat SAFe value_stream and no COA table -> stages are `value_stream` elements `meta.key='st-xx'`; COAs are model-only `course_of_action` elements; C-U9 publishes; C-U4 join anchors (proposed; renumbered at pickup — not landed at head) provide the anchors | DECIDED — delivery pending |
| G-06 | PT-1 (benefit baselines) | baselines mostly unmeasured (seed B1–B12; BL-01…BL-05) -> PT-1 measures them; `benefits.trace` states `unlinked`; no benefit target invented | OPEN — parallel programme track PT-1 |
| G-07 | PT-2 / CHG-01 (compliance review coverage) | 100 of 151 live contracts carry no compliance review (measured 2026-12-16) -> PT-2; six compliance categories and waiver/PDCA cycle (P-BA-06); change unit CHG-01 and a `request_for_architecture` prepared in §3 (live-pending) | OPEN — parallel programme track PT-2; prepared change unit CHG-01 |
| G-08 | COA-02 / COA-03 / COA-05 | marketing/content value stream incomplete (M2 paused ADR 0037; M3 deferred ruling 26; W1 partial; newsletter/nurture absent; M7 draft) -> carried by current canonical COA-02, COA-03, COA-05; no new unit | OPEN — carried by canonical COA-02/03/05 |
| G-09 | C-U0 / C-U1 (capability catalogue) | capability catalogue drift (static 17-capability model; 0187 merge vs D79/§8.2) -> one capability definition, two usages; C-U0 reconciles docs and re-points; C-U1 domain vocabulary (migration `0288_capability_domain_vocabulary.sql` present on the lane) | DECIDED — C-U1 migration present; C-U0 pending |
| G-10 | C-U9 / C-U6 (programme model) | model layer underused for the programme's own strategy -> C-U9 publishes the programme model core; C-U6 binds and mirrors; the package drafts `conveyor-target.archimate.json` (143 elements, 270 relationships, 4 views, DRAFT) | DECIDED — draft authored; live publish pending |
| G-11 | C-U4 (join anchors, proposed) | tenant/product-application subject identity unmodelled -> C-U4 join anchors (proposed; renumbered at pickup — not landed at head) add nullable programme/portfolio/project anchors with tenant-composite FKs on `strategy_set` and `campaign` | DECIDED — delivery pending |
| G-12 | build product (`coverage.json`) | `docs/design/data/coverage.json` not tracked -> gitignored build product (`.gitignore` `docs/design/data/*`), built and checked by `scripts/build-coverage.py --check`; not a missing file or gap | RESOLVED — package explanation |

Sources for every row are the corresponding `01-prior/02` §5 entry plus the decision/unit record
named in the disposition (`00-decisions/02` §6–§7, `00-decisions/03` §3–§4, `UNITS.md`,
`DECISION-REGISTER.md` §1a, `migrations/0288_capability_domain_vocabulary.sql`, `.gitignore`,
`scripts/build-coverage.py`); the exact source string per entry is in
`ADM-PHASE-ARTEFACTS.json` `phase_e.artefacts[0].entries[*].value.source`.

### 2.3 `candidate_solutions` catalogue artefact content (populated) `[S]`

**Artefact binding.** `artifact_type_key: candidate_solutions` · `artifact_kind: catalog` ·
`phase_code: e` · `plateau: hld` · status **draft — prepared package content**. Seven entries
`COA-01…COA-07` (the canonical current courses of action, `01-prior/02` §3.11); catalog `axis_b`
is empty. The realizing capabilities and realized goals are recomputed from the DRAFT model's
`capability -[realization]-> course_of_action` and `course_of_action -[realization]-> goal` edges
so an invented pair is refused. On 2026-12-22 (session 19) the four courses that had no realization
edge (COA-03, COA-04, COA-05, COA-07) were given capability and goal realization edges authored
from the COA definitions (`01-prior/02` §3.11) and the capability `meta.goals` — 24 `realization`
edges in `conveyor-target.archimate.json`; the table below is recomputed from the model.

| Entry | Name | Status | Realizing capabilities | Goals realized | Realization gap |
|---|---|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | C-01 | GO-04, GO-08 | — |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | C-10, C-12, C-13, C-14, C-15 | GO-08 | — |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial | C-12, C-13, C-14, C-15 | GO-08, GO-10 | — |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | C-01, C-06, C-07, C-22 | GO-01, GO-02, GO-05, GO-06, GO-09, GO-12 | — |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | C-09 | GO-03, GO-05 | — |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | C-07 | GO-06 | — |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | C-08, C-17 | GO-07, GO-11, GO-12 | — |

Definitions, evidence strings and per-entry sources are in `01-prior/02` §3.11 and
`ADM-PHASE-ARTEFACTS.json` `phase_e.artefacts[1].entries`.

### 2.4 Phase E gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-E-GAP-01` | COA-N1 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (architecture-buildout action mapped to units C-U2/C-U3/C-U7 (+C-U5), realised by CAP-02 -> C-02); no canonical COA equivalent | `01-prior/02` §7 item 1; `01-prior/01` §7 |
| `ADM-E-GAP-02` | COA-N2 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (D1/D5 schema join delivered by C-U4 (+C-U5); related to COA-02, not equivalent) | `01-prior/02` §7 item 2; `01-prior/01` §7 |
| `ADM-E-GAP-03` | COA-N3 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (benefit-baseline and compliance-coverage programme PT-1/PT-2; related to COA-06, not equivalent) | `01-prior/02` §7 item 3; `UNITS.md` §3 |
| `ADM-E-GAP-04` | COA-N4 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (programme-model publication delivered by C-U6/C-U9) | `01-prior/02` §7 item 4; `UNITS.md` §1 |
| `ADM-E-GAP-05` | COA-N5 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (registration mechanism delivered by C-U5/C-U6/C-U8; content names COA-04/05/06) | `01-prior/02` §7 item 5, §3.11 |
| `ADM-E-GAP-06` | COA-N6 canonical equivalent | **closed 2026-12-22**: disposition CLOSED — not a course of action (guardrail/non-goal boundary CON-01…CON-06) | `01-prior/02` §7 item 6, §3.7 |
| `ADM-E-GAP-07` | Capability/goal realization edges for COA-03, COA-04, COA-05, COA-07 | **closed 2026-12-22 (session 19)**: 24 `realization` edges added to `conveyor-target.archimate.json` (COA-03: C-12, C-13, C-14, C-15 → GO-08, GO-10; COA-04: C-01, C-06, C-07, C-22 → GO-01, GO-02, GO-05, GO-06, GO-09, GO-12; COA-05: C-09 → GO-03, GO-05; COA-07: C-08, C-17 → GO-07, GO-11, GO-12), authored from the definitions and capability `meta.goals`; candidate_solutions recomputed from the model | `TRACEABILITY.md`; `05-model/conveyor-target.archimate.json` |
| `ADM-E-GAP-08` | Other Phase E artefacts | **closed 2026-12-22 (session 19)**: `project_context_diagram` (§2.5) and `benefits_diagram` (§2.6) authored; `solution_concept` is the seeded Phase A type (phase a / plateau psa) authored in §4.5–§4.6 (`ADM-A-GAP-07` closed) | `00-decisions/02` §4B; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-E-GAP-09` | Live artefact rows and Board approval | **closed 2026-12-25 — live-executed (session 30)**: the 4 Phase E artefact rows (`gap_analysis`, `candidate_solutions`, `project_context_diagram`, `benefits_diagram`) were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json` |


### 2.5 `project_context_diagram` artefact content (populated)

**Artefact binding.** `artifact_type_key: project_context_diagram` · `artifact_kind: diagram` ·
`phase_code: e` · `plateau: hld` · status **draft — prepared package content**. Fourteen entries
`P-U1`, `C-U1`, `C-U2`, `C-U3`, `C-U0`, `P-U2`, `C-U9`, `C-U4`, `C-U5`, `C-U7`, `C-U8`, `P-U3`,
`C-U6`, `DU4` — the 14 canonical delivery units of `UNITS.md` §1 as the work package, each
against the organisation, functions, services, applications, data and technology it touches; the
definitions are `UNITS.md` §1 and `00-decisions/02` §6, `00-decisions/03` §3–§4.

| Work package | Scope (one line) | Organisation | Services / applications | Data / technology |
|---|---|---|---|---|
| `P-U1` | Publish PF-1 v5 principles catalogue and SPEC §3 projection | Programme governance seats; Architecture Board | `architecture.artifacts_*`, `check-principles` lint | principle rows of the catalogue; PostgreSQL 19 record database |
| `C-U1` | Domain vocabulary 9→7 and DB-truth 21-capability catalogue (`0288_capability_domain_vocabulary.sql`) | Programme governance seats; delivery teams and agent sessions | `capabilities.portfolio`, capability actions | capability rows; PostgreSQL 19 record database |
| `C-U2` | Trace bridge `trace_link` END_TYPES 10→18 and trace meta column (`0233_trace_link_meta.sql`) | Programme governance seats; delivery teams and agent sessions | `trace_links.create/list/view` | `trace_link` rows; PostgreSQL 19 record database |
| `C-U3` | Model-backed ADM artefacts, phase-gate staleness and Board `subject_kind='model'` | Architecture Board; programme governance seats | `architecture.artifacts_*`, `architecture.board_decide` | `architecture_artifact` rows; PostgreSQL 19 record database |
| `C-U0` | Capability definition reconciliation docs, SPEC §8.2/D79 and framework map re-point | Programme governance seats; Architecture Board | capability definitions in SPEC §8.2 | `docs/SPEC_V2.md`; `seed/output-standard.json` (docs/governance) |
| `P-U2` | `AP-##` namespace/ID migration + `check-principles` lint | Programme governance seats | `check-principles` lint | principle identifiers `AP-##` (v5 catalogue); docs/model/code |
| `C-U9` | Publish programme Motivation/Strategy model core | Architecture Board; programme governance seats | `models.validate/publish/render`, `models.traceability` | model element/relationship/view rows; PostgreSQL 19 record database |
| `C-U4` | Join anchors (`0281_strategy_architecture_join.sql`) + strict `campaign.create` + `campaign.get\|list` | Programme governance seats; marketing/sales staff and product-application audiences | `campaign.create`, `campaign.get\|list` | `strategy_set`, `campaign`, `lead` anchor columns; PostgreSQL 19 record database |
| `C-U5` | `benefits.trace` read incl. `benefit_link` text-ref resolution | BCM; programme governance seats | `benefits.trace` | `benefit_link`, `benefit_profile` rows; PostgreSQL 19 record database |
| `C-U7` | `strategy-architect` skill + viewpoints + allowlist tests | Architecture Board; delivery teams and agent sessions | skill allowlists; `models.*` viewpoint edges | strategy viewpoint keys; skill/docs |
| `C-U8` | Console Motivation & Strategy tab + benefit rail + Playwright | Programme governance seats; marketing/sales staff and product-application audiences | `apps/web` `/design/adm` tab | benefit rail and strategy views; Leptos 0.9.0-rc2 csr/WASM bundle (port 8930) |
| `P-U3` | Derivation/realization refresh, phase-gate refusal, evidence truth | Architecture Board; programme governance seats | `architecture.phases_advance` refusal; derivation checks | derivation and realization entries; docs/code |
| `C-U6` | Bind published model to campaigns/benefits/strategy sets with live authoring, mirror and binding check | Programme governance seats; delivery teams and agent sessions | `models.traceability` bindings; mirror check | bindings and mirror `content_hash`; PostgreSQL 19 record database |
| `DU4` | Contract migration drop `business_capability` (`0284_drop_business_capability.sql`) | Programme governance seats; delivery teams and agent sessions | migrations contract step | `business_capability` dropped; PostgreSQL 19 record database |

Every entry's full field set and source is in `ADM-PHASE-ARTEFACTS.json`
`phase_e.artefacts[*].entries` (`project_context_diagram`).

### 2.6 `benefits_diagram` artefact content (populated)

**Artefact binding.** `artifact_type_key: benefits_diagram` · `artifact_kind: diagram` ·
`phase_code: e` · `plateau: hld` · status **draft — prepared package content**. Fourteen entries:
the four outcomes the package defines (`OUT-04`, `OUT-05`, `OUT-07`, `OUT-10`) realizing their
goals in the DRAFT model; the benefit labels the goal names carry (`B1`, `B2`, `B3`, `B4`, `B5`,
`B6`, `B8`, `B11`, `B12`); and the `benefits.trace` measurement path (`C-U5`). `B7`, `B9`, `B10`
are not defined in any package source and stay GAP; `BL-01…BL-05` baselines are unmeasured
(`G-06`) — no target or measurement is invented (`ARCHITECTURE-VISION.md` §10).

| Entry | Kind | Name / goal | Measurement |
|---|---|---|---|
| `OUT-04` | outcome | OUT-04 Every decision auditable (O3) | `outcome -[realization]-> GO-01` in the DRAFT model |
| `OUT-05` | outcome | OUT-05 Conveyor runs itself (O5) | `outcome -[realization]-> GO-05` |
| `OUT-07` | outcome | OUT-07 Marketing and sales run on governed runs (O8) | `outcome -[realization]-> GO-08` |
| `OUT-10` | outcome | OUT-10 Configuration changes measured (O11) | `outcome -[realization]-> GO-06` |
| `B1` | benefit | B1 Auditable decisions (GO-01) | baseline measurement GAP (`G-06`) |
| `B2` | benefit | B2 Less bespoke tooling (GO-07) | baseline measurement GAP (`G-06`) |
| `B3` | benefit | B3 Self-development (GO-05) | baseline measurement GAP (`G-06`) |
| `B4` | benefit | B4 Public collaboration (GO-10) | baseline measurement GAP (`G-06`) |
| `B5` | benefit | B5 One model (GO-02) | baseline measurement GAP (`G-06`) |
| `B6` | benefit | B6 Predictable delivery (GO-12) | baseline measurement GAP (`G-06`) |
| `B8` | benefit | B8 Pull-based marketing and sales on governed runs (GO-08) | baseline measurement GAP (`G-06`) |
| `B11` | benefit | B11 CMMI-5 loop standing (GO-06) | baseline measurement GAP (`G-06`) |
| `B12` | benefit | B12 Tenant-owned model and three surfaces; agent platform MCP-only (GO-11) | baseline measurement GAP (`G-06`) |
| `MEASURE` | measurement | `benefits.trace` measurement path (C-U5) | resolves `capability_ref`, `strategic_objective`, `operational_outcome`; `unlinked[]`; BL-01…BL-05 unmeasured |

Every entry's full field set and source is in `ADM-PHASE-ARTEFACTS.json`
`phase_e.artefacts[*].entries` (`benefits_diagram`).

---

## 3. Phase H — Architecture Change Management (`ADMC.3`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase H row:
facilitating capabilities **C-19**, **C-07**, **C-04**; `project_register_item(kind='change')` or
kata; `request_for_architecture`; end-of-tranche review; phase H advance records exactly one
outcome (BUILT). `docs/SPEC_V2.md` §8.1 Phase H: monitoring, new requests, lessons; exactly one
typed outcome — a change request with impact, or a kata candidate; a Request for Architecture Work
when the architecture no longer meets its purpose. Deck 1 Slide 7: "H Architecture Change
Management — Establish continuous improvement. Monitor whether the architecture practice continues
to fit the organization." `docs/plans/T9-architecture-capability.md` §4.4: a Phase-H review
records exactly one typed outcome; a review with no recorded verdict cannot close the phase.

### 3.1 Change triggers

The 7 change triggers are carried as `phase_h.change_triggers`.

| Trigger | Trigger | Instrument | Source |
|---|---|---|---|
| CT-01 | A Phase-H review records exactly one typed outcome — a change request (`project_register_item(kind='change')` with its impact block and the change gate) or a kata candidate routed to the kata lane; a review with no recorded verdict cannot close the phase | `project_register_item(kind='change')` and change gate; kata lane | `docs/plans/T9-architecture-capability.md` §4.4; `docs/SPEC_V2.md` §8.1 Phase H; `00-decisions/02` §4B |
| CT-02 | The current architecture no longer meets its purpose — raise a Request for Architecture Work | `architecture_contract(kind='request_for_architecture', phase_code='h')`; `architecture.contracts_request` | `docs/plans/T9-architecture-capability.md` §4.3–§4.4; Deck 1 Slide 15, Slide 16; `governance-baseline.md` §5 |
| CT-03 | A compliance review records a deviation (`non_conformant` or `irrelevant`) or a waiver reaches its reassessment date — reject, mitigate or date a waiver with an accepting owner; the PDCA review calendar drives reassessment | `architecture.reviews_record`; `architecture.reviews_waive`; `architecture.waivers_renew`; `architecture.waivers_close`; `architecture_review_calendar` | `governance-baseline.md` §3, §4; `docs/SPEC_V2.md` §8.1 |
| CT-04 | End-of-tranche review | tranche review gate; `project_register_item(kind='change')` or kata outcome | `00-decisions/02` §4B Phase H row; Deck 1 Slide 7 |
| CT-05 | Recorded architecture gap G-07 — 100 of 151 live contracts carry no compliance review (measured 2026-12-16) — the trigger for change unit CHG-01 | prepared `architecture_change_request`; `project_register_item(kind='change')` route (prepared, not recorded live) | `01-prior/02` §5 G-07; `governance-baseline.md` §3, §7; `UNITS.md` §3 |
| CT-06 | A new or amended architecture requirement (Phase H artefact `architecture_requirement`) or a monitoring finding and lesson from the architecture practice | `architecture_artifact(artifact_type_key='architecture_requirement')` | `docs/SPEC_V2.md` §8.1 Phase H; `crates/store/src/architecture.rs` `seed_standard_tx` |
| CT-07 | An approved change is developed by the Architecture Board into a solution architecture and submitted to the Design Board before implementation | Design Board (`governance_body` kind `design_board`, live `active` v2 `01a2c1cb-3132-7949-aac4-8533df2058cc` since 2026-12-29) reviews the `request_for_architecture` and `delivery_contract` | `governance-baseline.md` §2; Deck 1 Slide 11, Slide 16 |

### 3.2 Phase H change unit `CHG-01` and artefacts (prepared — live-pending)

**Change unit `CHG-01`.** Title: "Close the recorded compliance-review coverage gap (G-07)".
Trigger: G-07 / CT-05. Outcome kind: change request — `project_register_item(kind='change')` with
its impact block and the change gate (`docs/plans/T9-architecture-capability.md` §4.4). Status:
**prepared — live-pending**; no `project_register_item` row is recorded, no Phase-H verdict is
recorded and no approval is claimed. Source: `01-prior/02` §5 G-07; `governance-baseline.md`
§3, §7; `docs/plans/T9-architecture-capability.md` §4.4.

| Artefact | `artifact_type_key` | Kind / phase / plateau | Entries |
|---|---|---|---|
| Architecture Change Request | `architecture_change_request` | catalog / `h` / `hld` | `CHG-01`: change, trigger, gap (100 of 151 live contracts without a review), evidence, impact (scope, governance, risk), proposed outcome, route, source |
| Architecture Requirements | `architecture_requirement` | catalog / `h` / `hld` | `AR-01` every live `architecture_contract` row carries one recorded `architecture_compliance_review` level; `AR-02` each active waiver has a stored `architecture_review_calendar` row driven through PDCA `plan -> do -> check -> act` |

Both artefacts are **draft — prepared package content** (no live row, no approval, no
`content_hash`); seeded types verified against `crates/store/src/architecture.rs`
`seed_standard_tx` (`architecture_change_request` and `architecture_requirement` are seeded
catalog artefacts at phase `h`, plateau `hld`, mandatory).

### 3.3 Request for Architecture Work — live v2 (live-executed 2026-12-25); authored payload prepared

**Contract binding.** `kind: request_for_architecture` · `phase_code: h` · live contract
`01a2ab51-3d24-73b6-9fc9-53b2367a08f4` status **live v2** (approved 2026-12-25, session 30, by
Architecture Board decision `01a2ab51-54af-74a8-b352-8452e144104f` under delegation
`01a2757e-5905-778d-bf46-25155d50a106`, distinct human approver
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`; read back live). The authored package payload in
`ADM-PHASE-ARTEFACTS.json` remains **draft (prepared — not live, not approved)** and carries no
approval value. The contract kind exists in `migrations/0054_architecture.sql`
(`architecture_contract.kind` CHECK includes `request_for_architecture`) and the live profile maps
phase `h` to `request_for_architecture` (`governance-baseline.md` §5).

| Field | Content | Source |
|---|---|---|
| Title | Request for Architecture Work — compliance-review coverage gap (G-07) | Derived from G-07 |
| Business request | Request for Architecture Work for the recorded gap: 100 of 151 live `architecture_contract` rows carry no recorded compliance review (measured 2026-12-16); opens further architecture work when the current architecture no longer meets its purpose | `01-prior/02` §5 G-07; `docs/plans/T9-architecture-capability.md` §4.4; Deck 1 Slide 15 |
| Driver | G-07; PT-2 | `01-prior/02` §5; `UNITS.md` §3 |
| Scope | the 100 live `architecture_contract` rows without a compliance review; review via `architecture.reviews_record` with one compliance level per contract | `governance-baseline.md` §3 |
| Lean Canvas | **authored 2026-12-22 (session 19)** — nine blocks in §3.4: seven sourced, `revenue_streams` and `cost_structure` explicit GAP (no source states them) | Deck 1 Slide 16; §3.4; `ADM-H-GAP-03` closed |
| Reviewer | Design Board — **live `active` v2** `01a2c1cb-3132-7949-aac4-8533df2058cc` since 2026-12-29 (`governance-baseline.md` §2; `design-board-charter.md`); the sitting is not yet possible (no `meeting_type` row exists; quorum and sitting rules are not set by the adopted §2 hand-off) | `governance-baseline.md` §2; `03-sources/01-deck-togaf-adm-non-agentic.md` Slide 16 |
| Chain | `request_for_architecture -> statement_of_architecture_work -> delivery_contract -> statement_of_intent` (approved-contract trace chain) | `governance-baseline.md` §5; `docs/plans/T9-architecture-capability.md` §4.3 |

**Approval: live v2 (2026-12-25).** The Request for Architecture Work is live and approved as
recorded in `ADM-H-GAP-02`. The Design Board was opened and convened on 2026-12-29:
`architecture.board_open` then `architecture.board_decide` (`subject_kind: "board"`, decision
`approved`) under approval `01a2c1cb-4350-773f-b223-89b50c097eff`, delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; the row
`01a2c1cb-3132-7949-aac4-8533df2058cc` is `active` v2 with the commissioning authority supplied by
the owner at the live act and three member positions. `ADM-H-GAP-02` stays open — live-pending
for the Design Board sitting (no `meeting_type` row exists; quorum and sitting rules are not set
by the adopted §2 hand-off). The authored package payload carries no approval value.

### 3.4 Lean Canvas content — authored 2026-12-22 (`ADM-H-GAP-03` closed)

**Lean Canvas binding.** The business request named by deck 1 Slide 16 carries a nine-block Lean
Canvas authored 2026-12-22 (session 19, owner decision) from the package and repository sources;
it is `phase_h.lean_canvas` in `ADM-PHASE-ARTEFACTS.json`. Seven blocks cite a source; two
(`revenue_streams`, `cost_structure`) stay explicit **GAP** because no source states them — no
cell is invented.

| Block | Content | Source |
|---|---|---|
| Problem | High-level work (programme management, architecture, analysis, project management) happens between positions of different departments and the record is thin: an approval row records the decision, not the trade-offs, conditions, dissent and commitments; every handoff, decision and claim is not a durable row with an owner, a state and a proof | `SPEC_V2.md` §2, §6.8 |
| Customer segments | The organisation itself — programme governance seats, Architecture Board, delivery teams and agent sessions (SH-01…SH-08); the tenants `nonagentic`, `AHTAPol`, `w2v`; the product-application audiences of merqi.nl, raisemytickets.com, w2v | `ARCHITECTURE-VISION.md` §2; `GLOSSARY.md` |
| Unique value proposition | An organisation that is a decision system, not a chat system: every handoff, decision and claim is a durable row with an owner, a state and a proof | `SPEC_V2.md` §2 |
| Solution | TOGAF/SAFe/PMP/PMI artefacts as rows, gates and evidence; jobs as configured positions; generation is the LLM's only job, configured choices use laya; trust from instruments not confidence; the conveyor builds and runs itself under its own gates | `SPEC_V2.md` §2, §6, §8 |
| Channels | Three interaction surfaces only — `apps/web` (Leptos), `apps/walk` (Bevy), `/mcp`; the agent platform is an MCP client | `SPEC_V2.md` §2; `ARCHITECTURE-VISION.md` §4 |
| Key metrics | Benefit profiles measured against frozen baselines (GO-04); 24 active capabilities; `benefits.trace` full path or `unlinked`; measured configuration change (CMMI-5 loop, GO-06); KPI-01…KPI-07 with targets GAP | `KPI-HEATMAP-VIEW.md`; `ARCHITECTURE-VISION.md` §10; `SPEC_V2.md` §8.3 |
| Unfair advantage | The conveyor develops and operates itself under the same gates it imposes on any work (GO-05); one governed tool boundary (GO-07, single MCP boundary) | `SPEC_V2.md` §2; `05-model/conveyor-target.archimate.json` |
| Revenue streams | **GAP** — no package or repository source states a revenue model, pricing or revenue stream | no source states it |
| Cost structure | **GAP** — no source states a cost model; no IT cost per capability exists in any source (`KPI-GAP-03`) | `KPI-HEATMAP-VIEW.md`; no source states it |

### 3.5 Phase H gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-H-GAP-01` | live Phase-H change outcome | **open — live-pending**: the payload input shape was corrected in the prepared live-act pack (2026-12-25 session 31); the live `changes.request` needs a live `baseline_id` (no live baseline identified), and the Phase-H review verdict, `project_register_item(kind='change')` row or kata candidate remain owner/Board acts; `CHG-01` is prepared only | `docs/plans/T9-architecture-capability.md` §4.4; `docs/plans/architecture/preliminary/governance-baseline.md` §1 |
| `ADM-H-GAP-02` | Request for Architecture Work live/approved; Design Board row | **open — live-pending**: the Request for Architecture Work `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` went live v2 at session 30 (Architecture Board decision `01a2ab51-54af-74a8-b352-8452e144104f` under delegation `01a2757e-5905-778d-bf46-25155d50a106`, approved by distinct human approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; read back live); the Design Board row `01a2c1cb-3132-7949-aac4-8533df2058cc` is live `active` v2 since 2026-12-29 (`architecture.board_open` then `architecture.board_decide` under approval `01a2c1cb-4350-773f-b223-89b50c097eff`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; commissioning authority owner-supplied at the live act, three member positions); still live-pending: the Design Board sitting (no `meeting_type` row exists; quorum and sitting rules are not set by the adopted §2 hand-off) Requester and decider identities (live read-back 2026-12-29): the board approval `01a2c1cb-4350-773f-b223-89b50c097eff` was requested_by and decided by the same identity `01a1e8a7-8b23-76a9-9114-aafb95f7a545` by rule under delegation `01a2757d` — not an independent approval; independence rests only on the delegation document `01a2757d` (`documents.publish` gate requested `01a1cf1e`, approved human `01a1e8a7`). | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/README.md`; `docs/plans/architecture/preliminary/governance-baseline.md` §2, §5; `docs/plans/architecture/preliminary/design-board-charter.md` |
| `ADM-H-GAP-03` | Lean Canvas content | **closed 2026-12-22 (session 19)**: the nine-block Lean Canvas is authored in §3.4 and `phase_h.lean_canvas` — problem, customer_segments, unique_value_proposition, solution, channels, key_metrics and unfair_advantage each cite a source; `revenue_streams` and `cost_structure` stay explicit GAP (no source states them) | Deck 1 Slide 16; §3.4 |
| `ADM-H-GAP-04` | live `architecture_change_request` / `architecture_requirement` artefact rows and approval | **closed 2026-12-25 — live-executed (session 30)**: the 2 Phase H artefact rows (`architecture_change_request`, `architecture_requirement`) were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json` |

---

## 4. Phase A — Architecture Vision (`ADMC.3`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase A row:
facilitating capabilities **C-18**, **C-20**, **C-21**; artefacts `stakeholder_map`,
`driver_goal_objective`, `requirements_catalog`, `solution_concept`,
`statement_of_architecture_work`; phase A advance BUILT; model-backed binding (CU2). Deck 1 Slide
3: "Stakeholders, concerns, drivers, assessments and business requirements; ... Statement of
Architecture Work and approval". Slide 15: "Phase A — Statement of Architecture Work: Agree the
assignment, scope, responsibilities and acceptance criteria." Slide 40: "Develop the architecture
capability to support future enterprise ambitions... Record this scope in the Statement of
Architecture Work and the initial project architecture." `ARCHITECTURE-VISION.md` is the Phase-A
style consolidation of this package.

### 4.1 Statement of Architecture Work — live v2 (live-executed 2026-12-25); authored payload prepared

**Contract binding.** `kind: statement_of_architecture_work` · `phase_code: a` · live contract
`01a2ab51-01d4-7076-9b2f-655f40470ccb` status **live v2** (requested via `architecture.contracts_request`,
approved 2026-12-25, session 30, through Architecture Board decision
`01a2ab51-1bfd-7066-8479-e257f7747be4` under delegation `01a2757e-5905-778d-bf46-25155d50a106`,
distinct human approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; read back live). The authored
package payload in `ADM-PHASE-ARTEFACTS.json` remains **draft (prepared, live-pending approval)**
and carries no approval value. The contract kind exists in `migrations/0054_architecture.sql`; the
live profile maps phase `a` to `statement_of_architecture_work` (`governance-baseline.md` §5).
**Approval is an owner/Architecture Board act**: `architecture.contracts_request ->
architecture.board_decide -> architecture.contracts_approve` by a distinct approver (never the
requester; `T9` §4.3; `governance-baseline.md` §1, §5). **No approval value is embedded in the
authored payload**; the live approval is recorded in `ADM-A-GAP-01` (closed 2026-12-25).

| SoAW field | Prepared content | Source |
|---|---|---|
| Assignment | Phase-A assignment for the conveyor programme's own architecture capability: the #3100 decision package (owner-signed 2026-12-19) and the 14 canonical delivery units; records assignment, scope, responsibilities and acceptance criteria | `ARCHITECTURE-VISION.md` §1; `UNITS.md`; Deck 1 Slide 15; `docs/SPEC_V2.md` §8.1 Phase A; `docs/plans/T9-architecture-capability.md` §4.3 |
| Scope — in | principle catalogue PF-1 v5 in one fresh namespace (re-keyed by #3146) with `SPEC_V2.md` §3 projection; capability catalogue `C-01…C-22` (21 active; C-11 DEFERRED), `VS-01…VS-03` with `ST-01…ST-14`, `COA-01…COA-07`; one `models.*` Motivation/Strategy graph, typed rows bound by `trace_link` (END_TYPES 19 incl. `architecture_contract`; trace meta column added by owner decision R-17 via `0233_trace_link_meta.sql`), `architecture_artifact` deliverable layer; landed on the lane: C-U1 `0288_capability_domain_vocabulary.sql` and C-U2 `0233_trace_link_meta.sql`; C-U4 join anchors proposed, renumbered at pickup (not landed); DU4 drop `business_capability` not landed; no new tables; 14 canonical delivery units in waves 1–4 and tracks PT-1/PT-2 | `ARCHITECTURE-VISION.md` §1, §6, §7, §9; `DECISION-REGISTER.md` R-17; `crates/store/src/trace_link.rs`; `migrations/0288_capability_domain_vocabulary.sql`; `migrations/0233_trace_link_meta.sql`; `UNITS.md` |
| Scope — out | no new per-kind Motivation/Strategy tables, no second capability or value-stream store, no `architecture_artifact_entry` trace end (D-8; the trace meta column is added by owner decision R-17 via `0233_trace_link_meta.sql`), no FK rewrite of `benefit_link` text columns, no new tables at all; profile expansion limited to the owner decision Table B #7 (plateau and transition elements; #3115 added `plateau` and `implementation_event`; owner decision 2026-12-22 lifted the 29-kind deferral to 61 kinds / 11 relationships with the registry matrix), profile-scoped legality only (no full ArchiMate 3.2 certification or full TOGAF conformance claim); C-11 DEFERRED; TOGAF standard evolution out of scope | `ARCHITECTURE-VISION.md` §1, §4; `DECISION-REGISTER.md` R-17 |
| Responsibilities | Programme owner / SRO (SH-01): accountable, authorises mandate/brief/tranches, signs the decision record and adoption date; Architecture Board (SH-03): approves catalogue, contracts, compliance, waivers, reviews the SoAW in the architecture forum; programme architect (SH-04): prepares artefacts and contract, never signs its own contract; BCM (SH-02): benefit profile, measurement, realisation transition; programme governance seats (SH-04): planning/reporting and traceability; delivery teams and agent sessions (SH-05): bound implementers claiming units as issues/lanes; operations / on-call (SH-07): incident, runbook, postmortem, andon, release gate | `ARCHITECTURE-VISION.md` §2; `01-prior/02` §3.1; `governance-baseline.md` §1; Deck 1 Slide 16; `docs/plans/T9-architecture-capability.md` §4.3; `00-decisions/01-principles-authoritative.md` §3 |
| Acceptance criteria | one principle catalogue with `SPEC_V2.md` §3 projection equal to the snapshot; 21 active capability rows, 22 defined, 7 default domains, C-11 excluded; published model core (`COA-01…COA-07`, `VS-01…VS-03` + `ST-01…ST-14`, 21 active capability elements, Motivation spine) with `models.validate` 0 errors and `content_hash`; all 21 active capability rows and 3 SAFe value-stream rows bound with zero unbound and mirror hash equal to the revision; stale/unpublished binding refused; strict `campaign.create`; `benefits.trace` full path or `unlinked`; each mandatory phase artefact and contract resolves per the seeded standard and `adm_profile`, phase advance on approved artefacts and a live contract | `ARCHITECTURE-VISION.md` §10; `docs/SPEC_V2.md` §8.1; `docs/plans/T9-architecture-capability.md` §4.3 |
| Deliverables | the #3100 decision package (`ARCHITECTURE-VISION.md`, `DECISION-REGISTER.md`, `UNITS.md`, `TRACEABILITY.md`, `GLOSSARY.md`, `00-decisions/01–03`, `05-model`); PF-1 v5 snapshot `docs/architecture/principles/catalogue.v5.json`; capability rows and domains; published model core (C-U9); bindings and mirror (C-U6); ADM phase content `05-model/ADM-PHASES.md` | `ARCHITECTURE-VISION.md` §1, §4, §7, §9, §13; `05-model/README.md` |

**Approval: live v2 (2026-12-25).** The Statement of Architecture Work is live, approved by a
distinct human approver through the Architecture Board decision recorded in `ADM-A-GAP-01` (closed
2026-12-25); the authored package payload retains its prepared marker.

### 4.2 `stakeholder_map` matrix artefact content (populated) — edges authored 2026-12-22

**Artefact binding.** `artifact_type_key: stakeholder_map` · `artifact_kind: matrix` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Eight entries
`SH-01…SH-08` (the prior inventory, `01-prior/02` §3.1). No source stated a stakeholder
relationship pair before; on 2026-12-22 (session 19, owner decision) **eleven
`stakeholder -[influence]-> goal` edges** were authored into `conveyor-target.archimate.json`
from each stakeholder's concern (`ARCHITECTURE-VISION.md` §2) and the goal definitions — matrix
`axis_b` names the goals; `ADM-A-GAP-02` closed.

| Stakeholder | Name (`01-prior/02` §3.1) | Definition | Concern → view `[N]` (`ARCHITECTURE-VISION.md` §2) | Edge status |
|---|---|---|---|---|
| SH-01 | Programme owner / sponsoring group / SRO | Accountable for coherent capability and benefits; authorises mandate, brief, tranches | Capability and benefit realisation → this vision, roadmap, benefits | `GO-04`, `GO-09` (`influence`, authored 2026-12-22) |
| SH-02 | BCM (Business Change Manager) | Owns benefit profile, measurement and realisation transition | Benefit traceability → `benefits.trace` (C-U5), C-21 | `GO-04` (`influence`, authored 2026-12-22) |
| SH-03 | Architecture Board | Approves principles catalogue, contracts, compliance, waivers; charter + decision limits | Principles, phase gates, compliance → §5, §8, `DECISION-REGISTER.md` | `GO-01` (`influence`, authored 2026-12-22) |
| SH-04 | Programme governance seats | Programme board, PMO lead, programme manager/architect, quality manager | Planning/reporting unit and traceability → §6, `TRACEABILITY.md` | `GO-09`, `GO-12` (`influence`, authored 2026-12-22) |
| SH-05 | Delivery teams and agent sessions | Implementers bound via `job_binding`; claim units as issues/lanes | Target graph and unit waves → §4, §9, `UNITS.md` | `GO-03`, `GO-05` (`influence`, authored 2026-12-22) |
| SH-06 | Tenant operators and client tenants | Tenants `nonagentic`, `AHTAPol` (health-technology-assessment), `w2v` (media); `app_user` seats | Tenant-scoped defaults and catalogue rows → §6, §7 | `GO-11` (`influence`, authored 2026-12-22) |
| SH-07 | Operations / on-call | Incident, runbook, postmortem, andon; release gate | C-09 Software delivery → §6 | `GO-05` (`influence`, authored 2026-12-22) |
| SH-08 | Marketing/sales staff and product-application audiences | Operating staff and target audiences of merqi.nl, raisemytickets.com, w2v | VS-03 and C-10…C-15 → §6 | `GO-08` (`influence`, authored 2026-12-22) |

Status and evidence per stakeholder are carried verbatim from `01-prior/02` §3.1 in
`ADM-PHASE-ARTEFACTS.json` `phase_a.artefacts[0].entries`. **Result (2026-12-22): 8 entries, 11
authored `influence` edges (`SH-01`→`GO-04`, `GO-09`; `SH-02`→`GO-04`; `SH-03`→`GO-01`;
`SH-04`→`GO-09`, `GO-12`; `SH-05`→`GO-03`, `GO-05`; `SH-06`→`GO-11`; `SH-07`→`GO-05`;
`SH-08`→`GO-08`)**; `ADM-A-GAP-02` closed.

### 4.3 `requirements_catalog` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: requirements_catalog` · `artifact_kind: catalog` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Twenty-two
entries: the 14 requirements `RQ-01…RQ-14` (`01-prior/02` §3.6) and the 8 constraints
`CON-01…CON-08` (`01-prior/02` §3.7). `SPEC_V2.md` §8.1 types every requirement as
`condition | constraint | assumption | delta`; the package inventory did not assign one of the
four types to any `RQ`. On 2026-12-22 (session 19, owner decision) every `RQ` is typed from its
own definition (basis per entry in `value.type_basis`; `type_source` = `docs/SPEC_V2.md` §8.1)
and every `CON` carries **type `constraint`** (`01-prior/02` §3.7). Eight
`constraint/requirement -[influence]-> goal/principle` edges were authored for `CON-01…08` from
the constraint texts (`ADM-A-GAP-04` closed): `CON-01`→`AP-09`, `CON-02`→`GO-11`, `CON-03`→`AP-20`,
`CON-04`→`GO-11`, `CON-05`→`AP-13`, `CON-06`→`AP-18`, `CON-07`→`AP-11`, `CON-08`→`AP-06`.
`RQ-04`→`GO-01`, `RQ-11`→`GO-11` and `RQ-12`→`AP-14` edges were added (2026-12-22) so every
`RQ-04`, `RQ-05`, `RQ-07`, `RQ-08`, `RQ-10`, `RQ-11`, `RQ-12` is in a chain (`ADM-A-GAP-05`
closed; `RQ-05`→`AP-01`, `RQ-07`→`AP-07`, `RQ-08`→`AP-08`, `RQ-10`→`AP-10` already existed).

| Entry | Type | Name | Status (`01-prior/02`) | Source § |
|---|---|---|---|---|
| RQ-01 | `constraint` | Delivery-item standard (D69) | BUILT | §3.6 |
| RQ-02 | `constraint` | Typed ADM artefacts and phase gates (D63) | BUILT | §3.6 |
| RQ-03 | `constraint` | Benefit profile six field groups | BUILT | §3.6 |
| RQ-04 | `constraint` | Requirements Catalog types and trace links | BUILT | §3.6 |
| RQ-05 | `constraint` | Decision ladder enforcement | BUILT (T2 closed) | §3.6 |
| RQ-06 | `constraint` | Dual control on gates | BUILT | §3.6 |
| RQ-07 | `condition` | Fail closed on missing configuration | BUILT | §3.6 |
| RQ-08 | `constraint` | Every model call ledgered and budgeted | BUILT | §3.6 |
| RQ-09 | `condition` | Measured configuration change | BUILT (instruments) / CLAIMED (standing) | §3.6 |
| RQ-10 | `constraint` | Tenant policy rows over code | BUILT | §3.6 |
| RQ-11 | `constraint` | Three interaction surfaces only | BUILT | §3.6 |
| RQ-12 | `constraint` | Strategy claim evidence and person approval (M8) | BUILT | §3.6 |
| RQ-13 | `delta` | Campaign is a regular MSP programme with SAFe projects | CLAIMED (not built) | §3.6 |
| RQ-14 | `constraint` | Tenant isolation structural | BUILT | §3.6 |
| CON-01 | `constraint` | Video/render deferred | CLAIMED | §3.7 |
| CON-02 | `constraint` | Agent platform not absorbed | CLAIMED | §3.7 |
| CON-03 | `constraint` | Web harness not owned | CLAIMED | §3.7 |
| CON-04 | `constraint` | Customer care stays agent-platform work | CLAIMED | §3.7 |
| CON-05 | `constraint` | Tenant provisioning outside conveyor | CLAIMED | §3.7 |
| CON-06 | `constraint` | SAFe Large Solution excluded | CLAIMED | §3.7 |
| CON-07 | `constraint` | One service = one database = one database user | CLAIMED | §3.7 |
| CON-08 | `constraint` | No local Rust compilation | BUILT | §3.7 |

Full definitions and evidence strings are carried verbatim from `01-prior/02` §3.6/§3.7 in
`ADM-PHASE-ARTEFACTS.json` `phase_a.artefacts[1].entries`. **Result (2026-12-22): 22 entries
(14 RQ + 8 CON); RQ types assigned (11 `constraint`, 2 `condition`, 1 `delta`); CON typed
`constraint`; 11 constraint/requirement edges authored (`CON-01…08`, `RQ-04`, `RQ-11`, `RQ-12`).**

### 4.4 Phase A gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-A-GAP-01` | SoAW approval | **closed 2026-12-25 — live-executed (session 30)**: the Statement of Architecture Work `01a2ab51-01d4-7076-9b2f-655f40470ccb` is live v2 (requested via `architecture.contracts_request`, Architecture Board decision `01a2ab51-1bfd-7066-8479-e257f7747be4` under delegation `01a2757e-5905-778d-bf46-25155d50a106`, approved by distinct human approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, read back live) | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-contracts-result.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json` |
| `ADM-A-GAP-02` | `stakeholder_map` edges | **closed 2026-12-22 (session 19)**: eleven `stakeholder -[influence]-> goal` edges authored into `conveyor-target.archimate.json` from the concern→view framing and the goal definitions (§4.2); the `stakeholder_map` entries name their goal pairs | `05-model/ADM-PHASES.md` §4.2; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-03` | `requirements_catalog` RQ types | **closed 2026-12-22 (session 19)**: every `RQ-01…RQ-14` typed from its definition (11 `constraint`, `RQ-07`/`RQ-09` `condition`, `RQ-13` `delta`) with a `type_basis` per entry (§4.3) | `docs/SPEC_V2.md` §8.1; `01-prior/02` §3.6, §3.7 |
| `ADM-A-GAP-04` | constraint → goal/principle edges | **closed 2026-12-22 (session 19)**: eight `influence` edges authored (`CON-01`→`AP-09`, `CON-02`→`GO-11`, `CON-03`→`AP-20`, `CON-04`→`GO-11`, `CON-05`→`AP-13`, `CON-06`→`AP-18`, `CON-07`→`AP-11`, `CON-08`→`AP-06`) from the constraint texts (§4.3) | `05-model/ADM-PHASES.md` §4.3; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-05` | requirements in no chain | **closed 2026-12-22 (session 19)**: `RQ-04`→`GO-01`, `RQ-11`→`GO-11` and `RQ-12`→`AP-14` authored (`RQ-05`→`AP-01`, `RQ-07`→`AP-07`, `RQ-08`→`AP-08`, `RQ-10`→`AP-10` already existed); all seven requirements are in a chain | `05-model/ADM-PHASES.md` §4.3; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-06` | live `stakeholder_map` / `requirements_catalog` artefact rows and Board approval | **closed 2026-12-25 — live-executed (session 30)**: the 4 Phase A artefact rows (`stakeholder_map`, `requirements_catalog`, `driver_goal_objective`, `solution_concept`) were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json` |
| `ADM-A-GAP-07` | other Phase A artefacts (`driver_goal_objective`, `solution_concept`) | **closed 2026-12-22 (session 19)**: `driver_goal_objective` (catalog, 12 goal entries `GO-01…GO-12`, §4.5) and `solution_concept` (diagram, 8 concept entries `SC-01…SC-08`, §4.6) authored | `00-decisions/02` §4B; `crates/store/src/architecture.rs` `seed_standard_tx` |


### 4.5 `driver_goal_objective` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: driver_goal_objective` · `artifact_kind: catalog` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Twelve entries
`GO-01…GO-12`, each with its goal name and objective (the goal documentation), and the drivers
and assessments that influence it, the outcomes that realize it and the courses of action that
realize it, recomputed from the DRAFT model's `driver|assessment -[influence]-> goal`, `outcome
-[realization]-> goal` and `course_of_action -[realization]-> goal` edges; an empty list means
no source states such an edge (no edge invented).

| Goal | Drivers (`influence`) | Assessments (`influence`) | Outcomes (`realization`) | Courses of action (`realization`) |
|---|---|---|---|---|
| `GO-01` | DR-02, DR-07 | AS-03 | OUT-04 | — |
| `GO-02` | — | — | — | — |
| `GO-03` | — | — | — | — |
| `GO-04` | DR-02 | AS-08 | OUT-04 | COA-01 |
| `GO-05` | DR-04 | — | OUT-05 | — |
| `GO-06` | DR-04 | — | OUT-10 | COA-06 |
| `GO-07` | — | — | — | — |
| `GO-08` | DR-05 | AS-04 | OUT-07 | COA-01, COA-02 |
| `GO-09` | — | — | — | — |
| `GO-10` | — | — | — | — |
| `GO-11` | DR-08 | — | — | — |
| `GO-12` | — | — | — | — |

Full fields are in `ADM-PHASE-ARTEFACTS.json` `phase_a.artefacts[*].entries`
(`driver_goal_objective`).

### 4.6 `solution_concept` diagram artefact content (populated)

**Artefact binding.** `artifact_type_key: solution_concept` · `artifact_kind: diagram` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Eight entries
`SC-01…SC-08`: one record (`SC-01`), three interaction surfaces (`SC-02`), the Strategy→work
package chain (`SC-03`), the capability catalogue (`SC-04`), governance (`SC-05`), benefits
(`SC-06`), the 14 delivery units (`SC-07`) and the governed tool estate (`SC-08`). Phase E names
`solution_concept` too (`00-decisions/02` §4B); its seeded type is phase a / plateau psa and this
artefact is that type (§2.6 `ADM-E-GAP-08` closed).

| Entry | Name |
|---|---|
| `SC-01` | One record: one Postgres record database, one models.* graph, one action registry |
| `SC-02` | Three interaction surfaces: apps/web, apps/walk, /mcp |
| `SC-03` | The chain: Strategy -> Tactical -> Project -> Work package |
| `SC-04` | The capability catalogue: 24 active capabilities, 3 value streams, 7 courses of action |
| `SC-05` | Governance: Architecture Board, contracts and phase gates |
| `SC-06` | Benefits: benefit profiles, baselines, transitions and benefits.trace |
| `SC-07` | Delivery: 14 canonical units in four waves |
| `SC-08` | Governed tool estate and one MCP boundary |

Descriptions and sources per entry are in `ADM-PHASE-ARTEFACTS.json`
`phase_a.artefacts[*].entries` (`solution_concept`).

---

## 5. Gap register and verification

**Gap register (53 rows):** `ADM-D-GAP-01…ADM-D-GAP-04` (§1.8), `ADM-E-GAP-01…ADM-E-GAP-09`
(§2.4), `ADM-H-GAP-01…ADM-H-GAP-04` (§3.5), `ADM-A-GAP-01…ADM-A-GAP-07` (§4.4),
`ADM-F-GAP-01…ADM-F-GAP-04` (§6.4), `ADM-G-GAP-01…ADM-G-GAP-07` (§7.6),
`ADM-P-GAP-01…ADM-P-GAP-07` (§8.4), `ADM-C-GAP-01…ADM-C-GAP-07` (§9.6),
`ADM-B-GAP-01…ADM-B-GAP-04` (§10.4). No target, COA mapping, edge, type, Lean Canvas cell,
migration id, compliance level, profile row, live review or approval is invented; every prepared
item is live-pending.

**Closure state (53 rows):** **43 closed** — 2 by migration 0285 (`ADM-D-GAP-01/02`), 30 by
authored content on 2026-12-22 (`ADM-D-GAP-03`, `ADM-E-GAP-01…08`, `ADM-H-GAP-03`,
`ADM-A-GAP-02…05/07`, `ADM-F-GAP-01/02`, `ADM-G-GAP-01…04`, `ADM-P-GAP-01…03`,
`ADM-C-GAP-01…04`, `ADM-B-GAP-01`, `ADM-B-GAP-03`), 1 closed locally on 2026-12-23
(`ADM-C-GAP-06`, the organisation-context conceptual description in
`docs/design/architecture/data-architecture.md` §3.11 — a documentation change, no live act),
**9 live-executed on 2026-12-25 (session 30)** (`ADM-A-GAP-01`, `ADM-A-GAP-06`, `ADM-C-GAP-05`,
`ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-H-GAP-04`, `ADM-P-GAP-04`, `ADM-P-GAP-05`, `ADM-P-GAP-07`),
and **1 live-executed on 2026-12-29** (`ADM-B-GAP-04`: the CONVEYOR-STRATEGY Business-layer model
published revision seq 4, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, Architecture Board decision
`01a2c1d3-5330-7088-b654-dd660e51e942`, validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1` ok) —
and **10 open — live-pending** (`ADM-B-GAP-02`, `ADM-C-GAP-07`, `ADM-F-GAP-03`,
`ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`, `ADM-H-GAP-01`, `ADM-H-GAP-02`,
`ADM-P-GAP-06`).

**Verification (offline, no network, no database, no cargo compile):**

```sh
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_adm_phases.py
python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.2
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.3
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.5
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.6
```

`05-model/check_adm_phases.py` checks this page and `ADM-PHASE-ARTEFACTS.json`: the seeded
artefact standard (`crates/store/src/architecture.rs` `seed_standard_tx`), the contract kinds
(`migrations/0054_architecture.sql`), every source citation resolving to a repository or package
file, the technology baseline/target kinds, the populated `technology_standards` entries and
version grounding, the six-row COA reconciliation, the 12-row `gap_analysis` and 7-row
`candidate_solutions` content against the model edges, the change triggers and prepared contracts
(no false approval), the 8-row `stakeholder_map` plus 22-row `requirements_catalog` against the
model (the 2026-12-22 authored `sh-`/`con-`/RQ/COA edges), the 26-entry
`implementation_migration_plan` catalogue, measured migration ledger and phase-F gate, the
13-entry `compliance_review` catalogue, six compliance levels, review/waiver/PDCA calendar, gate
refusals, adopted governance baseline, prepared #3185 acts and contract chain, the tailored
`adm_profile` content checked field-by-field against the read-only `profile_get` receipt and the
`adm_profile` schema, the 34-term terminology register (each quote found in its cited source), the
architecture capability project plan (5 projects / 11 milestones / 28 work packages against
`PROGRAMME.md`), the three mandatory Preliminary artefacts (`principles_catalog`,
`principle_derivation`, `principle_realization`) and the three Phase C diagram artefacts under the
seeded `conceptual_data`, `logical_data` and `data_dissemination` types plus the mandatory
`data_entity_catalog`, the committed-HEAD measured state, the Phase B `business_capability_map`,
the optional Business-layer view bindings and notation keys, the mandatory seeded key coverage
(every mandatory `artifact_type_key` has prepared content or a named `ADM-*-GAP-NN` row) and the
gap-register closure state (53 rows: 43 closed, 10 live-pending). `scripts/ci/tests/adm_phase_coverage.sh`
runs one scenario per `@verify` id (`ADMC.1…ADMC.6`) and includes negative fixtures proving the
checker refuses tampered content.

---

## 6. Phase F — Migration Planning (`ADMC.4`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase F row:
facilitating capabilities **C-20**, **C-01**, **C-02**; artefacts `implementation_migration_plan`,
`business_capability_map`; `delivery_contract` (after F); `plateau-plan.md`; phase F advance +
delivery_contract (BUILT). `docs/SPEC_V2.md` §8.1 Phase F: roadmap, increments, dependencies,
cost/benefit; the migration and delivery contracts; contract: migration contract. Deck 1 Slide 7:
"F Migration Planning — Plan the organizational transformation. Report progress. Define the
project plan, milestones, stakeholder agreements and requirements." `03 addendum A` §A: Phase F
is Migration Planning — "plan the organizational transformation; report progress; define the
project plan, milestones, stakeholder agreements and requirements". `ARCHITECTURE-VISION.md` §8
Phase F row.

**Seeded standard `[S]`.** `implementation_migration_plan` — "Implementation and Migration Plan",
`catalog`, phase `f`, plateau `hld`, mandatory (`crates/store/src/architecture.rs`
`seed_standard_tx`). The Phase B `business_capability_map` is the other artefact named by
`02 §4B`; the Phase-F contract kind is `delivery_contract`
(`docs/plans/architecture/preliminary/governance-baseline.md` §5; the live `adm_profile`
`conveyor-software-delivery` v3 maps `f` → `delivery_contract`). The phase gate requires the
mandatory approved artefact and a live contract and refuses `architecture_artifact_missing` /
`architecture_contract_not_live` (`crates/store/src/architecture.rs`;
`crates/actions/src/architecture.rs`).

### 6.1 `implementation_migration_plan` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: implementation_migration_plan` ·
`artifact_kind: catalog` · `phase_code: f` · `plateau: hld` · status **draft — prepared package
content** (no live row, no approval, no `content_hash`). Twenty-six entries in
`ADM-PHASE-ARTEFACTS.json` `phase_f.artefact.entries`: five evolution phases (`IMP-00`…`IMP-04`),
four delivery waves (`WAVE-1`…`WAVE-4`), eight measured migration files (`MIG-01`…`MIG-08`) and
nine plateau roadmap entries (`PL-01`…`PL-09`). Every entry cites its source path and section in
`ADM-PHASE-ARTEFACTS.json`; an unsourced cell is explicit GAP.

#### 6.1.1 Evolution phases 0–4 (`00-decisions/03-data-architecture-evolution.md` §6)

| Entry | Phase | Units | Schema change | Content change | Acceptance check |
|---|---|---|---|---|---|
| `IMP-00` | Phase 0 — Authority and reconciliation | P-U1; C-U0; DU5; owner decisions | none | PF-1 v5 artefact + snapshot + receipt (live); capability-model projection data | check-principles.py; receipt test; check-p0-notation.py; build-coverage.py --check; owner decision row |
| `IMP-01` | Phase 1 — Graph bridge and join schema | C-U2; C-U1 (DU1, DU2); C-U3 | 0226 composite tenant anchors; 0227 seven default domains and remap; code-only END_TYPES 18; board model | seven default domains per tenant; legacy nine deleted when unreferenced; principles_catalog v5 keys | check-migration-ledger.py --check; preflight; trace_link end tests; capabilities tests; check-data-architecture.py --check; composite-FK foreign-tenant tests |
| `IMP-02` | Phase 2 — Catalogue, model core, strategy join | C-U1; DU3; C-U9; C-U4; C-U5; CU8; C-U7; C-U6 | none new | 21 active C rows (22 defined); published model core (COA/VS/ST/21 C/Motivation/AP) before strict campaign; anchors set on strategy sets/campaigns; trace links; benefits.trace reads resolved or unlinked | capabilities.list\|get 21 active rows + 7 default domains; campaign/benefit-trace tests; skill allowlist test |
| `IMP-03` | Phase 3 — Conveyor's own model bindings and mirror | C-U6; C-U7; DU6; C-U5 | none | bindings of the published model to campaigns/benefits/strategy sets; 21+3+14+7+20 elements; model-backed Phase A/B artefacts; committed snapshot | models.validate 0 errors; models.traceability all 21 active bound; one active traces per row and element; unique meta.key per model; phases_advance(a,b); snapshot hash equals revision; Playwright spec |
| `IMP-04` | Phase 4 — Contract | DU4 | 0228 DROP business_capability | catalogue entry removed (295 tables) | migration apply; check-data-architecture --check; framework_targets test + output-standard concept check; rollback plan backward_compatible=false |

#### 6.1.2 Waves 1–4 (`UNITS.md` §3; `00-decisions/06-final-review-readiness.md` §1)

| Entry | Wave | Units | Parallel / sequential precondition |
|---|---|---|---|
| `WAVE-1` | Wave 1 | P-U1 · C-U1 · C-U2 · C-U3 | none (owner sign-off signed 2026-12-19 in `DECISION-REGISTER.md`) |
| `WAVE-2` | Wave 2 | C-U0 · P-U2 · C-U9 · C-U4 | C-U0 after P-U1; P-U2 after C-U0; C-U9 after C-U1, C-U2, C-U3, P-U1; C-U4 after C-U2, C-U1, C-U9; C-U1 and C-U4 share `crates/store/src/migrate.rs`, `data-entities.json` and `data-architecture.md` so they cannot be parallel PRs |
| `WAVE-3` | Wave 3 | C-U5 · C-U7 · C-U8 · P-U3 | C-U5 after C-U4; C-U7 after C-U5; C-U8 after C-U3, C-U4, C-U5; P-U3 after P-U2 |
| `WAVE-4` | Wave 4 | C-U6 · DU4 | C-U6 after C-U7 and last of the code chain; DU4 later release after C-U1/C-U4 shipped and one release |

#### 6.1.3 Measured migration files (`migrations/`; `crates/store/src/migrate.rs`)

| Entry | Migration id | File | Unit | State |
|---|---|---|---|---|
| `MIG-01` | `0233` | `migrations/0233_trace_link_meta.sql` | C-U2 | present; vector `(233, trace link meta)`; nullable `trace_link.meta` jsonb, no entry-level trace end (R-17/D-8) |
| `MIG-02` | `0288` | `migrations/0288_capability_domain_vocabulary.sql` | C-U1 (absorbs DU2) | present; vector `(288, capability domain vocabulary)`; renumbered from 0232 then 0240 to 0268, then to 0284, to 0285 at the 2026-12-23 merge over main's 0269_tool_timeout_bound_1500.sql, to 0287 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0288 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql; seven default domains and 9→7 remap |
| `MIG-03` | `0280` | `migrations/0280_waiver_review_calendar.sql` | conveyor#3153 | present; vector `(280, waiver review calendar)`; renumbered from 0235 then 0241 to 0269 and to 0270 at the 2026-12-23 merge, to 0272 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0280 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql; `architecture_review_calendar` with PDCA stages `plan | do | check | act` |
| `MIG-04` | `0281` | `migrations/0281_strategy_architecture_join.sql` | C-U4 (absorbs DU1) | present; vector `(281, strategy architecture join)`; renumbered from planned 0226 then 0239 to 0242, to 0270 and to 0271 at the 2026-12-23 merge, to 0280 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0281 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql; tenant-composite scope anchors |
| `MIG-05` | `0282` | `migrations/0282_phase_b_business_artifact_types.sql` | #3111 WP-14 BA1.3 | present; vector `(282, phase b business artifact types)`; three Phase B artifact_type rows |
| `MIG-06` | `0283` | `migrations/0283_waiver_review_calendar_tenant_fk.sql` | #3339 WFK.1–WFK.2 | present; vector `(283, waiver review calendar tenant fk)`; renumbered from planned 0240 then 0244, to 0272 and to 0280 at the 2026-12-23 merge, to 0282 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0283 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql; `(tenant_id, waiver_id)` composite FK |
| `MIG-07` | `0284` | `migrations/0284_drop_business_capability.sql` | DU4 / R-15 | present; vector `(284, drop business capability)`; renumbered at pickup from planned 0228 then 0245, to 0280 and to 0281 at the 2026-12-23 merge, to 0283 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0284 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql; contract, `backward_compatible=false`, not executed |
| `MIG-08` | `0285` | `migrations/0285_phase_d_technology_artifact_types.sql` | #3157 follow-up | present; vector `(285, phase d technology artifact types)`; six Phase D artifact_type rows; renumbered from 0246 to 0281 and to 0282 at the 2026-12-23 merge, to 0284 at the 2026-12-24 second merge over main's 0271_tool_row_timeout_backfill_rls.sql and to 0285 at the 2026-12-24 third merge over main's 0272_slot_sync_secret_trigger.sql (after `0257_locale_catalog.sql`); at HEAD `ab804c052d` the highest committed migration is `0349_mcp_session.sql` (335 committed migration files, vector ends 349; next free 0350) |

#### 6.1.4 Plateau roadmap (`docs/plans/architecture/plateau-plan.md` §1–§5)

| Entry | Plateau key | Tranches | Projects | Views fixed / exit evidence |
|---|---|---|---|---|
| `PL-01` | `P-programme-2026` | none (as-is) | none (reads every seed row) | as-is business, application, data, technology; coverage record committed (81 rows) |
| `PL-02` | `P-programme-D1-spine` | 0–3 | 16 | organisation/plan spine, decision ledger, action registry, tool platform, PM job; seed exits T0–T3, coverage regenerated (G-04) |
| `PL-03` | `P-programme-D2-governance` | 4–6 | 20 | ADM/artefacts, forums, cadence, board/card, requirements, documents, operations, agent direct interface, procedures; seed exits T4–T6 |
| `PL-04` | `P-programme-D3-knowledge` | 7–9 | 9 | knowledge and memory, MCP tasks, connectors, procedure engine, eval/benchmark/hillclimb, compiled prompt; seed exits T7–T9; G-05 one-run-path evidence |
| `PL-05` | `P-programme-D4-loop` | 10–13 | 9 | accountability/RACI, kata, development project, organisational memory, tool authoring/BYO, one-organisation loop, agent layer record; seed exits T10–T13; T12 acceptance (G-03) |
| `PL-06` | `P-programme-D5-product` | 14–15 | 20 | merqi definition/audit/design, web presence, sales/marketing services, content, content tool estate and video, CMMI-5 loop, blog and asset registers; seed exits T14–T15; licences/metering (TS-09) |
| `PL-07` | `P-programme-TARGET` | 16 | 1 | retirement with parity evidence; four product applications untouched (D4); seed exit T16 parity per service, signed drop register, live probes pass |
| `PL-08` | `P-tranche-00` … `P-tranche-16` | 0–16 | seed `meta.tranche` membership | architecture at exit (`state-by-tranche.md` §2–§3) and declared artefact set; seed exit plus artefact set; no typed artefact row (`plateau-plan.md` §5.2 item 3) |
| `PL-09` | 6 declared project plateaus; 69 of 75 projects declare none | GEMBA-WALK, T19, T19F, T20, M5T (PSA + HLD); W1 (HLD proposed) | 6 of 75 | PSA-set + HLD-set per `plateau-plan.md` §1.4; no project declares SD; project acceptance; no typed artefact row |

### 6.2 Measured migration ledger

At the committed HEAD `ab804c052d` (re-measured 2027-01-02) the committed `migrations/` tree ends at
`migrations/0349_mcp_session.sql` (335 committed migration files; version 349), and the expected vector in
`crates/store/src/migrate.rs` ends at `(\s*349,\s*"mcp session")` (it pins `(285, "phase d technology artifact types")`). The highest
version is **349**; the next free id is **0350** (re-check `migrations/README.md` and
`migrate.rs` at pickup). Main's `0267_tenant_service_endpoint_contract_drop.sql`,
`0268_dev_gate_set.sql`, `0269_tool_timeout_bound_1500.sql` and `0270_tool_row_timeout_backfill.sql` kept their numbers at the 2026-12-23 and 2026-12-24 merges, and the lane's old 0267/0268 were
renumbered to `0287_skill_assessment_links.sql` and `0288_capability_domain_vocabulary.sql` (its whole block moved to `0280`–`0289` at the 2026-12-24 third merge, with `0330_sales_acceptance_invoice_bridge.sql` added at the 2026-12-25 session; `0329_turn_client_key.sql` and `0332_wbs_dependency.sql` added at the 2026-12-26 merges, `0333_surface_action_nonce.sql`–`0338_run_started_by.sql` renumbered above 0332 at the 2026-12-28 Batch A fold, `0339_telegram_bot_identity.sql` added after, and `0349_mcp_session.sql` added on 2027-01-02 above the live reservations `0340`–`0348`). The decisions' planned ids renumbered to real landed files: planned
`0226` (C-U4) → `migrations/0281_strategy_architecture_join.sql`, planned `0227` (C-U1) →
`migrations/0288_capability_domain_vocabulary.sql`, planned `0228` (DU4) →
`migrations/0284_drop_business_capability.sql`; the related landed files are `0233`,
`0280`, `0281`, `0282`, `0283`, `0284`, `0285`, `0286`, `0287`, `0288`, `0289`, `0290` and `0247`–`0257`. The later `0247`–`0250` migrations (sales pipeline, SDR conversation, GTM engine and improvement baseline) and `0251`–`0257` (lineage gap closure, data maturity improvement, proposals pricing contracts, demand sequences, campaign diagnostics, CRM typed links and locale catalog) , `0258`–`0261`, `0263`–`0272` and `0280`–`0328`, `0329_turn_client_key.sql`, `0330_sales_acceptance_invoice_bridge.sql`, `0331_tranche_reopen.sql`, `0332_wbs_dependency.sql`, `0333_surface_action_nonce.sql`, `0334_portfolio_recommendation_truth.sql`, `0335_authoring_promote_provenance.sql`, `0336_slot_sync_replay.sql`, `0337_capability_agent_timeout_bound_1560.sql`, `0338_run_started_by.sql`, `0339_telegram_bot_identity.sql` and `0349_mcp_session.sql` (campaign budget, ICP/GTM/campaign management, pricing acceptance, campaign performance and discovery, artifact-type chart extent, ICP document composite FKs and append-only, tenant-composite document FKs and board/list FKs, campaign budget FK and role check, tenant service endpoint contract drop, dev gate set, tool timeout bound 1500 (main), tool row timeout backfill (main), tool row timeout backfill RLS (main), slot sync secret trigger (main), waiver review calendar, strategy architecture join, Phase B business artifact types, waiver review calendar tenant FK, drop business capability, Phase D technology artifact types, architecture standard diagram types, skill assessment links, capability domain vocabulary, produce QC result, sales acceptance invoice bridge) are committed at HEAD; migration id `0262` was never committed (the ids skip 0262). `migrations/README.md`: an applied migration is never edited,
expand/contract is mandatory, and a new file moves the `migrate.rs` vector checked by
`scripts/check-migration-ledger.py --check`. No
migration is executed by this package.

### 6.3 Plateau roadmap summary

`docs/plans/architecture/plateau-plan.md` defines 7 programme plateaus (`P-programme-2026`,
`P-programme-D1-spine`…`P-programme-D5-product`, `P-programme-TARGET`), 17 tranche plateaus
(`P-tranche-00`…`P-tranche-16`) and 6 declared project plateaus (GEMBA-WALK, T19, T19F, T20, M5T
PSA + HLD; W1 HLD proposed); 69 of 75 seed projects declare no plateau and no project declares
SD. All are documents only: no programme or tranche plateau has a typed `architecture_artifact`
row (`plateau-plan.md` §5.2 items 1–3); no delivery status or baseline is claimed (§7).

### 6.4 Phase F gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-F-GAP-01` | `implementation_migration_plan` artefact content | **closed 2026-12-22**: seeded type (catalog/f/hld, mandatory) and this 26-entry prepared catalogue (`IMP-00…IMP-04`, `WAVE-1…WAVE-4`, `MIG-01…MIG-08`, `PL-01…PL-09`); prepared only, no live artefact row | `00-decisions/03-data-architecture-evolution.md` §6; `UNITS.md` §3; `docs/plans/architecture/plateau-plan.md` §2; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-F-GAP-02` | Migration id mapping and highest migration measurement | **closed 2026-12-22** (re-measured 2027-01-02): planned 0226/0227/0228 landed as 0281/0288/0284; committed ledger at HEAD `ab804c052d` ends at `0349_mcp_session.sql` (335 committed migration files; vector pin 349, next free 0350); migrations 0251–0257, 0258–0261, 0263–0272 and 0284–0339 and 0349 are committed and included (0340–0348 are live reservations on other lanes) | `migrations/README.md`; `crates/store/src/migrate.rs`; `migrations/0349_mcp_session.sql` |
| `ADM-F-GAP-03` | Transition plateau typed rows | **open — live-pending**: the plateau row content is authored in the prepared live-act pack (2026-12-25 session 31); live typed `architecture_artifact` rows are pending the project ids and the Board's answers to `plateau-plan.md` Q5/Q8 (the 7 programme and 17 tranche plateaus exist as documents only; 69 of 75 projects declare no plateau and no project declares SD) | `docs/plans/architecture/plateau-plan.md` §5.2; `migrations/0054_architecture.sql` |
| `ADM-F-GAP-04` | Live `implementation_migration_plan` artefact row, Board approval and Phase-F `delivery_contract` | **open — live-pending**: at session 30 the `implementation_migration_plan` artefact row was created, approved by a distinct human approver and an Architecture Board decision, and read back approved; the delivery contract body is authored in the prepared live-act pack (2026-12-25 session 31), and the contract request, `phases_advance` and gate approvals are live-pending | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `migrations/0054_architecture.sql`; `docs/plans/architecture/preliminary/governance-baseline.md` §5; `crates/actions/src/architecture.rs` |

---

## 7. Phase G — Implementation Governance (`ADMC.4`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase G row:
facilitating capabilities **C-19**, **C-03**, **C-09**; `architecture_compliance_review` per
delivery project (`architecture.reviews_record`), `architecture_waiver`, design gate
`pm.route_gate`; one compliance level; waiver owner + date (BUILT). `docs/SPEC_V2.md` §8.1
Phase G: a per-delivery compliance review against the governing contract, its compliance level
and its waivers; per-delivery compliance. Deck 1 Slide 7: "G Implementation Governance — Execute
the transformation." `03 addendum A` §A: Phase G is Implementation Governance.
`ARCHITECTURE-VISION.md` §8 Phase G row.

**Seeded standard `[S]`.** `compliance_review` — "Phase-G Compliance Review", `catalog`,
phase `g`, plateau `hld`, mandatory (`crates/store/src/architecture.rs` `seed_standard_tx`).
Phase-G contract kind: `statement_of_intent` (`docs/plans/architecture/preliminary/governance-baseline.md`
§5; the live `adm_profile` `conveyor-software-delivery` v3 maps `g` → `statement_of_intent`); the
compliance-review subject is the live `delivery_contract` (after F). `assert_phase_g_tx` requires
a live `delivery_contract`, its one compliance review, an active unexpired waiver when the level
is `non_conformant` or `irrelevant`, and a live `statement_of_intent`
(`crates/store/src/architecture.rs`; `docs/plans/T9-architecture-capability.md` §4.4).

### 7.1 `compliance_review` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: compliance_review` · `artifact_kind: catalog` ·
`phase_code: g` · `plateau: hld` · status **draft — prepared package content** (no live row, no
approval, no `content_hash`). Thirteen entries `CR-01`…`CR-13` in `ADM-PHASE-ARTEFACTS.json`
`phase_g.artefact.entries`.

#### 7.1.1 Six compliance levels

`crates/domain/src/architecture.rs` `COMPLIANCE_LEVELS`; `migrations/0054_architecture.sql`
`architecture_compliance_review.level` CHECK; `docs/plans/architecture/preliminary/governance-baseline.md` §3.

| Entry | Level | TOGAF compliance category definition |
|---|---|---|
| `CR-01` | `irrelevant` | Irrelevant — no features in common; the question of conformance does not arise. |
| `CR-02` | `consistent` | Consistent — common features follow the specification; some specified features missing, extra features exist. |
| `CR-03` | `compliant` | Compliant — some specified features missing, but all implemented features are covered by and in accordance with the specification. |
| `CR-04` | `conformant` | Conformant — all specified features implemented in accordance with the specification, but some more features are implemented not in accordance with it. |
| `CR-05` | `fully_conformant` | Fully Conformant — full correspondence; all specified features implemented in accordance, no uncovered features. |
| `CR-06` | `non_conformant` | Non-conformant — any of the above where some specified features are implemented not in accordance; needs an active unexpired waiver at the Phase-G gate. |

#### 7.1.2 Review, waiver, calendar, gate, baseline, prepared acts and chain

| Entry | Content |
|---|---|
| `CR-07` | Compliance review record: `architecture_compliance_review` — one review per `(tenant, project, contract)` (`UNIQUE (tenant_id, project_id, contract_id)`), one typed level, `findings`, `evidence`, optional `outcome` kind `change` or `kata`, `reviewed_by`; `architecture.reviews_record` / `architecture.reviews_list`; `architecture.reviews_record` refuses `409 requester_is_reviewer` when the reviewer is the contract requester and requires `delegation_ref`; RLS enabled and forced (`migrations/0054_architecture.sql`; `governance-baseline.md` §3; `crates/actions/src/architecture.rs`). |
| `CR-08` | Waiver record: `architecture_waiver` — `review_id`, accepting `owner_user_id`, `reason`, `cost_impact`, `risk_impact`, `reassessment_at`, status `active | expired | closed`; `architecture.reviews_waive`, `architecture.waivers_list`, `architecture.waivers_renew`, `architecture.waivers_close`; refuses `requester_is_waiver_owner` and `reviewer_is_waiver_owner`; high or unrecognised risk requires an approved `architecture_board` decision about the review (`board_approval_required`); a waiver without an owner and a reassessment date is refused (`migrations/0054_architecture.sql`; `governance-baseline.md` §4; `crates/actions/src/architecture.rs`; `crates/store/src/architecture.rs`). |
| `CR-09` | PDCA review calendar: `architecture_review_calendar` (`migrations/0280_waiver_review_calendar.sql`) — `waiver_id`, `next_review_at`, `pdca_stage` CHECK `plan | do | check | act`, `cadence`, `owner_user_id`, `reviewer_user_id`, `status` `scheduled | active | completed | cancelled`; tenant-composite FK in `migrations/0283_waiver_review_calendar_tenant_fk.sql`; lifecycle: `architecture.reviews_waive` records the row at stage `plan` (scheduled) and advances to `do` (active), `architecture.waivers_renew` advances to `check` with the new reassessment date, `architecture.waivers_close` advances to `act` as completed; read by `list_review_calendar_tx`; `governance.dashboard` commitments kind `waiver_reassessment` (`governance-baseline.md` §4; `crates/store/src/architecture.rs`). |
| `CR-10` | Phase G design gate: requires a live `delivery_contract`, its one compliance review, an active unexpired waiver when the level is `non_conformant` or `irrelevant`, and a live `statement_of_intent`; refusals `architecture_contract_missing`, `architecture_review_missing`, `architecture_review_non_conformant`, `architecture_soi_missing`, `architecture_artifact_missing`, `architecture_contract_not_live`, `architecture_artifact_model_stale` (`crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs`; `crates/store/src/snapshot.rs`; `docs/plans/T9-architecture-capability.md` §4.4). |
| `CR-11` | Adopted governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md` version 2, status `adopted`, adopted 2026-12-19 (`P-BA-06`; Table B #4 and #5) — Architecture Board charter, Design Board hand-off (Design Board `active` v2 `01a2c1cb-3132-7949-aac4-8533df2058cc` since 2026-12-29), six compliance categories, waiver and PDCA cycle (one live cycle executed 2026-12-29), contract chain, governance & compliance integration; residual live-pending gaps recorded in §7 (Design Board sitting, SoI gate live proof, G-07 coverage). |
| `CR-12` | Prepared live acts (#3185): `docs/evidence/architecture-buildout/phase-g-compliance-coverage/` status `prepared-live-pending`; read-only measurement of 2026-12-22 (153 live contracts, 175 compliance reviews, 53 live contracts with a review, 100 live contracts without a review, 127 projects, 54 with a live contract, 73 without a live contract, 0 waivers, 0 self-reviews); prepared 100-row review/disposition plan and 73-project contract plan (16 `request_and_approve_contract`, 57 `record_explicit_reason_no_live_contract_required`); seven blockers in `evidence.json`; no live write claimed. |
| `CR-13` | Contract chain: the four contract kinds `statement_of_architecture_work`, `delivery_contract`, `statement_of_intent`, `request_for_architecture`; approved order `request_for_architecture` → `statement_of_architecture_work` → `delivery_contract` → `statement_of_intent`; `approve_contract_tx` writes a `trace_link` `derives` edge between `architecture_contract` ends; `assert_phase_g_tx` requires a live `statement_of_intent` (`governance-baseline.md` §5; `migrations/0054_architecture.sql`; `docs/plans/T9-architecture-capability.md` §4.3–§4.4). |

### 7.2 Compliance review, waiver and PDCA review calendar mechanics

- **Review record** `architecture_compliance_review` (`migrations/0054_architecture.sql`):
  `tenant_id`, `project_id`, `contract_id`, `level` (six-value CHECK), `findings`, `evidence`,
  `outcome` (JSON object kind `change | kata` when present), `reviewed_by`, `reviewed_at`,
  `version`; one review per `(tenant, project, contract)`; RLS enabled and forced.
- **Waiver record** `architecture_waiver` (`migrations/0054_architecture.sql`): `review_id`
  attached to an existing compliance review, `owner_user_id` NOT NULL, `reason` NOT NULL,
  `cost_impact`, `risk_impact`, `reassessment_at` NOT NULL, status `active | expired | closed`;
  RLS enabled and forced.
- **Review calendar** `architecture_review_calendar` (`migrations/0280_waiver_review_calendar.sql`;
  tenant-composite FK `migrations/0283_waiver_review_calendar_tenant_fk.sql`): one row per
  `(tenant_id, waiver_id)`, `next_review_at`, `pdca_stage` CHECK **plan | do | check | act**,
  `cadence`, `owner_user_id`, `reviewer_user_id`, `status` `scheduled | active | completed |
  cancelled`; due index `(tenant_id, next_review_at, id)`; RLS enabled and forced.
- **PDCA lifecycle:** `architecture.reviews_waive` → `waive_tx` records the calendar row at stage
  `plan` (scheduled) and advances it to `do` (active) as the waiver is recorded; `architecture.waivers_renew`
  → `renew_waiver_tx` advances it to `check` with the new reassessment date; `architecture.waivers_close`
  → `close_waiver_tx` advances it to `act` as `completed`; `list_review_calendar_tx` returns the
  tenant-scoped calendar; `governance.dashboard` commitments carry the rows as kind
  `waiver_reassessment`. Source: `docs/plans/architecture/preliminary/governance-baseline.md` §4;
  `crates/actions/src/architecture.rs`; `crates/store/src/architecture.rs`.
- **Refusals:** `architecture.reviews_record` refuses `409 requester_is_reviewer`; `architecture.reviews_waive`
  refuses `requester_is_waiver_owner` and `reviewer_is_waiver_owner` and requires
  `board_approval_required` for high or unrecognised risk; `architecture.contracts_approve` refuses
  `requester_is_approver` and `board_approval_required`; `architecture.reviews_record` requires
  `delegation_ref`. Source: `crates/actions/src/architecture.rs`; `governance-baseline.md` §3–§4.

### 7.3 Phase-G gate refusals

The one Phase-G design gate is shared by `architecture.phases_advance(g)` and the PM's design
gate (`pm.route_gate`); it evaluates `evaluate_design_gate_g` / `assert_phase_g_tx`
(`crates/store/src/architecture.rs`).

| Refusal code | Trigger | Where |
|---|---|---|
| `architecture_contract_missing` | no live `delivery_contract` for the project (`DesignContractMissing`) | `crates/store/src/architecture.rs` `GateRefusal`; `crates/actions/src/architecture.rs` |
| `architecture_review_missing` | the live delivery contract has no compliance review (`ComplianceReviewMissing`) | `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `architecture_review_non_conformant` | the review is `non_conformant` or `irrelevant` and no active unexpired waiver covers it (`ComplianceWaiverMissing`) | `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `architecture_soi_missing` | no live `statement_of_intent` for the project (`StatementOfIntentMissing`) | `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs`; `docs/plans/T9-architecture-capability.md` §4.4 |
| `architecture_artifact_missing` | a mandatory approved artefact for the phase is missing (`MissingMandatory`) | `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `architecture_contract_not_live` | a required contract is not live (`ContractNotLive`) | `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `architecture_artifact_model_stale` | a model-backed artefact binding is stale or superseded (409 `ArchitectureRule::ArtifactModelSuperseded`; `artifact_model_stale` 422 on create/update) | `crates/actions/src/architecture.rs`; `crates/store/src/snapshot.rs` |

### 7.4 Adopted governance baseline

`docs/plans/architecture/preliminary/governance-baseline.md` version 2, status `adopted`,
adopted by the owner on 2026-12-19 (`P-BA-06`; Table B #4 and #5): the Architecture Board charter
(live `governance_body(kind='architecture_board')` row `conveyor-architecture-board`, version 2),
the Design Board hand-off (Design Board `governance_body` row `01a2c1cb-3132-7949-aac4-8533df2058cc`
`active` v2 since 2026-12-29; `docs/plans/architecture/preliminary/design-board-charter.md`),
the six compliance categories mapped to the review level, the waiver/PDCA cycle (one live cycle
executed 2026-12-29: review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60`, waiver
`01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` closed v3, calendar `01a2c1cb-9f46-7610-80d2-ddb4c49a081a`
completed v4), the four-kind contract chain (`statement_of_architecture_work` A,
`delivery_contract` after F, `statement_of_intent` G, `request_for_architecture` H) and the
integration in the governance & compliance capability (#2983). The governance procedures
PR-ARCH-11…PR-ARCH-14 were published 2026-12-26 (read back `procedures.get`: status `published`,
version 1, lock_version 2). Open gaps recorded in §7: the Design Board sitting (no `meeting_type`
row exists; quorum and sitting rules are not set by the adopted §2 hand-off), the contract-chain
trace_link and SoI gate live proof pending
(`docs/evidence/governance-baseline/soi-gate-live-proof-prepared.md`), and G-07 coverage (100 of
153 live contracts carry no compliance review, measured 2026-12-22; one review recorded 2026-12-29).

### 7.5 Prepared PT-2 coverage acts (#3185, read-only)

`docs/evidence/architecture-buildout/phase-g-compliance-coverage/` is a prepared evidence and
decision pack (issue #3185), status **prepared — live-pending**. Its read-only measurement of
2026-12-22 (tenant `nonagentic`, PostgreSQL 19 primary, image digest recorded in `evidence.json`)
found **153 live contracts**, 175 compliance reviews, **53** live contracts with a compliance
review, **100 of 153** live contracts without a compliance review, 127 projects (54 with a live
contract, **73** without), 0 waivers and 0 self-reviews; uncovered contracts by phase: `a` 98,
`f` 1, `h` 1; review levels: `compliant` 128, `consistent` 40, `conformant` 4, `non_conformant` 3;
projects by `meta.adm_phase`: G 55, none 50, A 12, Preliminary 8, B 1, C 1. The historical
2026-12-16 study (173 reviews covering 51 of 151 live contracts; 100 uncovered) is superseded.
The prepared plans are a 100-row review/disposition plan (`architecture.reviews_record`,
`architecture.reviews_waive`, `architecture.contracts_supersede`) and a 73-project contract plan
(16 `request_and_approve_contract`, 57 `record_explicit_reason_no_live_contract_required`); seven
blockers are recorded in `evidence.json` (three review-plan and four project-plan). **No live
write, contract, compliance review, waiver, project meta, owner, approval or signature row was
written**; every live act in `prepared-live-acts.md` is `live-pending`.

### 7.6 Phase G gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-G-GAP-01` | Phase-G `compliance_review` artefact content | **closed 2026-12-22**: seeded type (catalog/g/hld, mandatory) and this 13-entry prepared catalogue (`CR-01…CR-13`: six levels, review/waiver/calendar, gate refusals, governance baseline, prepared #3185 acts, contract chain); no live review claimed | `crates/store/src/architecture.rs` `seed_standard_tx`; `crates/domain/src/architecture.rs`; `migrations/0054_architecture.sql`; `governance-baseline.md` §3; `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md` |
| `ADM-G-GAP-02` | Review, waiver and PDCA calendar mechanics | **closed 2026-12-22**: six levels (`COMPLIANCE_LEVELS` and `migrations/0054_architecture.sql` CHECK); `architecture_compliance_review`, `architecture_waiver`; `architecture_review_calendar` (0280) with tenant-composite FK (0283); PDCA stage `plan | do | check | act` wired through `reviews_waive`, `waivers_renew`, `waivers_close`; read `list_review_calendar_tx` and governance dashboard commitments | `crates/domain/src/architecture.rs`; `migrations/0054_architecture.sql`; `migrations/0280_waiver_review_calendar.sql`; `migrations/0283_waiver_review_calendar_tenant_fk.sql`; `governance-baseline.md` §3–§4; `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `ADM-G-GAP-03` | Adopted governance baseline and Phase-G gate refusals | **closed 2026-12-22**: `governance-baseline.md` version 2 status `adopted` (2026-12-19, `P-BA-06`); refusals `architecture_soi_missing`, `architecture_review_missing`, `architecture_artifact_model_stale`, `architecture_review_non_conformant`, `architecture_contract_missing`, `architecture_artifact_missing`, `architecture_contract_not_live` recorded from code | `docs/plans/architecture/preliminary/governance-baseline.md` §1–§7; `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs`; `crates/store/src/snapshot.rs`; `docs/plans/T9-architecture-capability.md` §4.4 |
| `ADM-G-GAP-04` | Prepared #3185 coverage acts recorded | **closed 2026-12-22**: read-only measurement 2026-12-22 (153 live contracts, 175 reviews, 53 covered, 100 uncovered, 127 projects, 54 with live, 73 without, 0 waivers, 0 self-reviews), 100-row review plan, 73-project contract plan, status `prepared-live-pending`; no live write claimed | `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md`; `evidence.json`; `prepared-live-acts.md` |
| `ADM-G-GAP-05` | Live Design Board, waiver lifecycle and SoI gate live proof | **open — live-pending**: the Design Board `governance_body` row `01a2c1cb-3132-7949-aac4-8533df2058cc` is live `active` v2 since 2026-12-29 (opened via `architecture.board_open`, convened by `architecture.board_decide` under approval `01a2c1cb-4350-773f-b223-89b50c097eff`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`); the waiver cycle ran live 2026-12-29 (review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` `non_conformant`, waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` closed v3, calendar `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` completed v4; dashboard waivers `{total: 1, closed: 1}`); PR-ARCH-11…PR-ARCH-14 were published 2026-12-26 (`procedures.get`: status `published`, version 1, lock_version 2); still live-pending: the SoI gate live proof (`soi-gate-live-proof-prepared.md`, status pending) and the Design Board sitting (no `meeting_type` row exists; quorum and sitting rules are not set by the adopted §2 hand-off) | `docs/plans/architecture/preliminary/governance-baseline.md` §2, §4, §5, §7; `docs/evidence/governance-baseline/soi-gate-live-proof-prepared.md`; `docs/evidence/governance-baseline/waiver-pdca-live-proof-prepared.md`; `docs/plans/architecture/preliminary/design-board-charter.md`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/README.md` |
| `ADM-G-GAP-06` | Live `compliance_review` artefact row and approvals | **open — live-pending**: at session 30 the `compliance_review` catalogue artefact row was created, approved by a distinct human approver and an Architecture Board decision, and read back approved; on 2026-12-29 `architecture.reviews_record` (reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester) recorded the `non_conformant` review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` on the M2 delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8` and `architecture.reviews_waive` recorded waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` (closed v3); still live-pending: wider live review coverage (G-07, `ADM-G-GAP-07`) | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `migrations/0054_architecture.sql`; `docs/plans/architecture/preliminary/governance-baseline.md` §3, §4, §7; `crates/actions/src/architecture.rs`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/README.md` |
| `ADM-G-GAP-07` | G-07 live compliance-review coverage | **open — live-pending**: the read-only measurement of 2026-12-22 read 100 of 153 live contracts without a compliance review (53 with; 175 reviews; 0 waivers; 0 self-reviews) and 73 of 127 projects without a live contract; on 2026-12-29 one review (`01a2c1cb-8cbe-7880-bc06-7a7a6025ac60`, `non_conformant`) and one closed waiver (`01a2c1cb-9f0e-74bb-8364-75ab8fa9caad`) were recorded on the M2 delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8`, leaving the coverage gap open — live-pending; the remaining owner/distinct-reviewer acts (one `architecture.reviews_record` per uncovered contract by an actor distinct from the requester, or an owned waiver `architecture.reviews_waive`, or a superseded disposition with a recorded reason) have not run | `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md`; `evidence.json`; `prepared-live-acts.md`; `governance-baseline.md` §3, §7; `ARCHITECTURE-VISION.md` §3, §8; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/README.md` |

---

## 8. Preliminary — establishment (`ADMC.5`)

**Source framing `[S]`.** `docs/SPEC_V2.md` §8.1: the Preliminary phase establishes the architecture capability before architecture work starts — six things: the architecture principles, the tailored ADM (`adm_profile`), the repository and artefact standard, the Architecture Board, governance/contracts/waivers, and the maturity and skills baseline. `docs/plans/T9-architecture-capability.md` §4.4: a phase advance needs the phase's mandatory approved artefacts and a live contract. Deck 1 Slide 40: "Develop the architecture capability to support future enterprise ambitions". `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2 measures the six foundations; `docs/plans/architecture-buildout/PROGRAMME.md` §2–§3 records the tranche-17 architecture capability projects (five ARCH projects, 11 milestones, 28 work packages); `docs/plans/architecture/architecture-roles-and-capabilities.md` §1–§5 splits the architecture roles into two capabilities.

**Seeded standard `[S]`.** The three seeded `artifact_type` rows at phase `preliminary` / plateau `psa` are `principles_catalog` (Principles Catalog, `principles_catalog`, mandatory), `principle_derivation` (Principle Derivation Diagram, `diagram`, mandatory) and `principle_realization` (Principle Realization Diagram, `diagram`, mandatory) (`crates/store/src/architecture.rs` `seed_standard_tx`, 64 rows; 47 before migration 0286). `ADM-P-GAP-07` records that the two diagrams are not claimed as live/typed artefacts. By owner decision 2026-12-23 the two further Preliminary seeded types exist locally in the standard through migration 0286 / `seed_standard_tx`: `terminology_register` (Terminology Register, `catalog`, `preliminary`/`psa`) and `project_plan` (Architecture Capability Project Plan, `catalog`, `preliminary`/`psa`); `ADM-P-GAP-04` and `ADM-P-GAP-05` stay open — live-pending because no live artefact row or approval is claimed.

### 8.1 Tailored `adm_profile` content — live-adopted profile cited, no new row

**Live-adopted profile (cited from the read-only receipt, `profile_get`).** `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` records the adopted profile:

| Field | Cited value | Source |
|---|---|---|
| key | `conveyor-software-delivery` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| name | Conveyor software delivery — tailored ADM | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| id | `01a1f2c1-14c1-74c5-a078-eef117c4f82c` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| version | 3 | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| status | `adopted` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| adopted_at | `2026-11-19T07:50:26.220655Z` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| board_decision_id | `01a1f2c8-e26f-79ce-a082-5526648a47c5` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| phase_set | preliminary, a, b, c, d, e, f, g, h | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |
| contract_kinds | `a` → `statement_of_architecture_work`; `f` → `delivery_contract`; `g` → `statement_of_intent`; `h` → `request_for_architecture` | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get` |

The live `adm_profile` table (`migrations/0054_architecture.sql` §2 lines 48–72) holds `id`, `tenant_id`, `key`, `name`, `phase_set`, `artifact_requirements`, `contract_kinds`, `status` CHECK `draft | adopted | retired`, `adopted_at`, `board_decision_id`, `version`, `created_at`, `updated_at`; RLS is enabled and forced. The package claims no new profile row and no approval; the live-adopted values are cited, the comparison is prepared.

**Per-phase requirement summary (prepared comparison).** The receipt's `artifact_requirements` covers a/psa, b/hld, c/hld, d/hld and preliminary/psa only; the seeded mandatory set from `seed_standard_tx` is listed beside it. e, f, g and h have no receipt entry (`ADM-P-GAP-06`), so none is invented.

| Phase | Plateau | Receipt `artifact_requirements` | Seeded mandatory (`seed_standard_tx`) | Contract kind (live `contract_kinds`) |
|---|---|---|---|---|
| preliminary | psa | `principles_catalog`, `principle_derivation`, `principle_realization` | `principles_catalog`, `principle_derivation`, `principle_realization` | — (none) |
| a | psa | `stakeholder_map`, `driver_goal_objective`, `requirements_catalog`, `solution_concept` | `stakeholder_map`, `driver_goal_objective`, `requirements_catalog`, `solution_concept` | `statement_of_architecture_work` |
| b | hld | `business_capability_map` | `business_capability_map` | — (none) |
| c | hld | `data_entity_catalog` | `data_entity_catalog` | — (none) |
| d | hld | `technology_standards` | `technology_standards` | — (none) |
| e | hld | — (none in receipt) | `gap_analysis`, `candidate_solutions`, `project_context_diagram`, `benefits_diagram` | — (none) |
| f | hld | — (none in receipt) | `implementation_migration_plan` | `delivery_contract` |
| g | hld | — (none in receipt) | `compliance_review` | `statement_of_intent` |
| h | hld | — (none in receipt) | `architecture_change_request`, `architecture_requirement` | `request_for_architecture` |

The 2026-12-10 receipt's `profile_get.standard` reads 36 rows because it predates `class_diagram`/`sequence_diagram` (migration 0168); the committed standard is 64 rows in `seed_standard_tx` (47 before migration 0286 added 17) (`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §1). `ADM-P-GAP-06` records the live tail: the receipt has no e/f/g/h requirement entry and a 36-row standard read.

### 8.2 Terminology register

The **terminology register** is prepared package content. By owner decision 2026-12-23 the standard `artifact_type` row exists locally in migration 0286 / `seed_standard_tx`: key `terminology_register` (Terminology Register, `artifact_kind: catalog`, phase `preliminary`, plateau `psa`); the committed seeded standard now reads 64 rows (47 rows before migration 0286's 17 diagram and Preliminary rows, which add this row and `project_plan`). The register content carries no live artefact row, publish or approval — `ADM-P-GAP-04` stays open — live-pending; the live act is `architecture.artifacts_create` then `architecture.artifacts_approve` by a distinct approver for the seeded type. Every term has a definition and a verbatim `quote` validated against its cited committed source (`ADM-P-GAP-02` closed 2026-12-22). The register carries 34 terms `TERM-01…TERM-34`.

| Term id | Term | Definition | Source |
|---|---|---|---|
| `TERM-01` | ADM phases | TOGAF ADM phases: Preliminary, A Architecture Vision, B Business Architecture, C Data Architecture, D Technology Architecture, E Opportunities & Solutions, F Migration Planning, G Implementation Governance, H Architecture Change Management, plus continuous Requirements Management. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-02` | Preliminary phase | The ADM phase that establishes the architecture capability before architecture work starts: six foundations (principles, tailored ADM, repository and artefact standard, Architecture Board, governance/contracts/waivers, maturity and skills). | `docs/SPEC_V2.md §8.1` |
| `TERM-03` | Tailored ADM / adm_profile | The tenant's tailored ADM stored in adm_profile: phase_set, artifact_requirements (which artefacts are mandatory per phase and plateau) and contract_kinds (which contract closes each phase); the Board adopts the profile. | `docs/SPEC_V2.md §8.1` |
| `TERM-04` | Architecture Board | The Architecture Board is a position set with authority rows (governance_body kind architecture_board) carrying membership, charter, commissioning authority and decision limits. | `docs/SPEC_V2.md §8.1` |
| `TERM-05` | Design Board | The body that receives the Architecture Board's approved change as a solution architecture before implementation, reviews a Request for Architecture Work and owns solution design and delivery commitments on the delivery_contract (live `governance_body` `active` v2 `01a2c1cb-3132-7949-aac4-8533df2058cc` since 2026-12-29; the sitting gap — no `meeting_type` row; quorum and sitting rules not set by the §2 hand-off — remains). | `docs/plans/architecture/preliminary/governance-baseline.md §2` |
| `TERM-06` | architecture_artifact | The ADM deliverable layer table (0054): a typed artefact with phase_code, plateau, entries (architecture_artifact_entry) and links (architecture_artifact_link). | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-07` | artifact_type | The standard of seeded artefact types (per tenant): key, name, artifact_kind, phase_code, plateau, mandatory and position; 64 rows in seed_standard_tx. | `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md §1` |
| `TERM-08` | principles_catalog | architecture_artifact.artifact_kind='principles_catalog' — the governed §8.1 form of the principle catalogue (PF-1 v5 on project PLATFORM, phase preliminary, plateau psa). | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-09` | AP-## | Architecture principle / system invariant entry of PF-1 v5; legacy P# and PR-## ids are retired. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-10` | architecture_contract | architecture_contract carries the four TOGAF contract kinds across the ADM (statement_of_architecture_work, delivery_contract, statement_of_intent, request_for_architecture). | `docs/SPEC_V2.md §8.1` |
| `TERM-11` | statement_of_architecture_work | Phase A contract: Statement of Architecture Work — assignment, scope, responsibilities, acceptance criteria; distinct from the designs produced under it. | `docs/SPEC_V2.md §8.1` |
| `TERM-12` | delivery_contract | Delivery contract (after Phase F): delivery commitments and the method for assessing compliance; the compliance-review subject and its gate. | `docs/SPEC_V2.md §8.1` |
| `TERM-13` | statement_of_intent | Statement of intent / business usage agreement (Phase G): implementation governance; intended use, ownership, measures of effectiveness. | `docs/SPEC_V2.md §8.1` |
| `TERM-14` | request_for_architecture | Request for Architecture Work (Phase H): further architecture work, reviewed by the Design Board; the business request with its Lean Canvas. | `docs/SPEC_V2.md §8.1` |
| `TERM-15` | architecture_compliance_review | architecture_compliance_review records one typed compliance review per (tenant, project, contract): a review records exactly one of the standard's relationships between the project and the architecture specification. | `docs/SPEC_V2.md §8.1` |
| `TERM-16` | compliance levels | The six compliance levels: irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant. | `docs/SPEC_V2.md §8.1` |
| `TERM-17` | architecture_waiver | architecture_waiver accepts a deviation for a defined period: naming the accepting asset owner, the reason, the additional cost and risk, and the reassessment date. | `docs/SPEC_V2.md §8.1` |
| `TERM-18` | PDCA governance cycle | The PDCA governance cycle (Plan, Do, Check, Act) driving waiver review and reassessment; stored in architecture_review_calendar with pdca_stage plan\|do\|check\|act. | `docs/plans/architecture/preliminary/governance-baseline.md §4` |
| `TERM-19` | RCDA | RCDA — Risk and Cost Driven Architecture — drives solution-architecture decisions by prioritising risk and cost. | `docs/plans/architecture/preliminary/rcda-practice.md §1` |
| `TERM-20` | architecture runway | The architecture runway practice: the unit of runway is an enabler feature, with a measurable nonfunctional_requirement and a trace_link to the architecture_artifact. | `docs/plans/architecture/preliminary/rcda-practice.md §3` |
| `TERM-21` | nonfunctional_requirement | A nonfunctional_requirement row carries an ISO/IEC 25010 quality attribute, a measurable target and its measurement, scoped to exactly one programme, project or enabler feature. | `docs/SPEC_V2.md §8.2` |
| `TERM-22` | architecture maturity model | The architecture maturity model: an assessment scoring nine dimensions on 0–5 (none, initial, under development, defined, managed, measured), with a baseline and milestones. | `docs/SPEC_V2.md §8.1` |
| `TERM-23` | Architecture Skills Framework | The Architecture Skills Framework assesses seven categories (general; business; architecture; programme_management; it_knowledge; technical; legal) at a proficiency level per role. | `docs/SPEC_V2.md §8.1` |
| `TERM-24` | plateau | A TOGAF transition-architecture timeframe state; in this package the architecture_artifact field plateau (psa\|hld\|sd), now also a profile kind. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-25` | content_hash / graph_hash | content_hash: identity of a published model revision produced by models.publish, frozen graph hash; graph_hash: the published-graph hash named in an artefact binding. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-26` | trace_link | trace_link: polymorphic edge table (from_type, from_id, to_type, to_id, kind) binding typed rows, model elements and operational records; append-only in place. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-27` | model_element / meta.key | model_element / meta.key: a model element's canonical key in model_element.meta.key and human label in name; unique per model. | `docs/conveyor-strategy-architecture-2026-12-19/00-decisions/03-data-architecture-evolution.md §3.1` |
| `TERM-28` | capability (row) | capability (row): authoritative definition of an active catalogue capability — one row in capability (0187) with code, portfolio_id, domain_id and meta.catalogue_id='business'. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-29` | capability_domain | capability_domain: L1 capability domain table holding 7 seeded per-tenant default codes, tenant-editable labels and extension. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-30` | value_stream (ArchiMate element) | value_stream (ArchiMate element): Strategy-layer element vs-01…vs-03 with stage elements composed by composition and sequenced by flow; bound to the SAFe row by trace_link. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-31` | course_of_action | course_of_action: Strategy-layer element COA-01…COA-07, model-only (no table), read through benefits.trace and capabilities.portfolio. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-32` | governed_asset | governed_asset: generic governed row (0002; kinds include principle, requirement) with revision history. | `docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md §2` |
| `TERM-33` | architecture_artifact_entry | architecture_artifact_entry: the row form of an artefact's entries — (axis_a, axis_b, value) — so a catalogue is queryable and a matrix is joinable. | `docs/SPEC_V2.md §8.1` |
| `TERM-34` | architecture_artifact_link | architecture_artifact_link: artefact-to-artefact dependency edges (derivation \| realization \| reuse \| dependency). | `docs/SPEC_V2.md §8.1` |

Every row's verbatim `quote` is carried in `ADM-PHASE-ARTEFACTS.json` `phase_preliminary.terminology_register.terms[*].quote`; the checker requires the quote to occur in the cited file.

### 8.3 Architecture capability project plan

The **architecture capability project plan** is prepared package content from the read-only snapshot `docs/plans/architecture-buildout/PROGRAMME.md` (verified 2026-12-21) and the Preliminary assessment and role documents: programme `conveyor buildout` (`01a1d039-0d24-7d16-ae52-4841e96ccfac`, tenant `nonagentic`), tranche `17` `Tranche 17 — Architecture buildout` (`01a29281-cf55-7e8a-82bb-903f1b6a28e5`), five ARCH projects, 11 milestones `MS-01…MS-11` and 28 work packages `WP-01…WP-28`. The PROGRAMME snapshot note records that the #3184 activation ran 2026-12-21 (`docs/evidence/architecture-buildout/t17-activation/journal.md`); this package claims no live project, WBS, artefact or approval row (`ADM-P-GAP-03` closed; `ADM-P-GAP-05` live-pending). By owner decision 2026-12-23 the standard `artifact_type` row for the plan exists locally in migration 0286 / `seed_standard_tx`: key `project_plan` (Architecture Capability Project Plan, `artifact_kind: catalog`, phase `preliminary`, plateau `psa`); the plan content remains prepared package content and `ADM-P-GAP-05` stays open — live-pending, with no live artefact row or approval claimed.

| Project | Project id | ADM phase | Milestones | Work packages | Project-brief output (2026-12-21 snapshot) |
|---|---|---|---:|---:|---|
| `ARCH-PRELIM` | `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` | Preliminary | 2 | 6 | absent: 0 docs / 0 artefacts / 0 deliverables / 0 baselines [Q8] |
| `ARCH-PRINCIPLES` | `01a29282-42d1-725f-b781-b520b50b6b6b` | Preliminary | 2 | 3 | absent: 0 / 0 / 0 / 0 [Q8] |
| `ARCH-DATA` | `01a29282-637c-76e6-8ce2-c2f8c39a71f4` | C | 2 | 5 | absent: 0 / 0 / 0 / 0 [Q8] |
| `ARCH-MODEL` | `01a29282-86e1-788b-8aaf-0b0dae1aa37d` | A | 3 | 7 | absent: 0 / 0 / 0 / 0 [Q8] |
| `ARCH-BIZ` | `01a29282-a9f9-7212-8798-0311e8be4fc7` | B | 2 | 7 | absent: 0 / 0 / 0 / 0 [Q8] |

| Milestone id | Project | Milestone | Work packages |
|---|---|---|---|
| `MS-01` | `ARCH-PRELIM` | M1 — Preliminary governance and capability baseline complete | `P1.M1.1`, `P1.M1.2`, `P1.M1.3`, `P1.M1.4` |
| `MS-02` | `ARCH-PRELIM` | M2 — Artefact metadata and ADM phase coverage enforced | `P1.M2.1`, `P1.M2.2` |
| `MS-03` | `ARCH-PRINCIPLES` | M1 — PF-1 v5 published and citations re-keyed | `P2.M1.1`, `P2.M1.2` |
| `MS-04` | `ARCH-PRINCIPLES` | M2 — Derivation, realization and evidence truth | `P2.M2.1` |
| `MS-05` | `ARCH-DATA` | M1 — Capability catalogue and data truth live | `P3.M1.1`, `P3.M1.2`, `P3.M1.3` |
| `MS-06` | `ARCH-DATA` | M2 — Strategy anchors and legacy contract convergence | `P3.M2.1`, `P3.M2.2` |
| `MS-07` | `ARCH-MODEL` | M1 — Model-backed ADM artefacts and trace bridge | `P4.M1.1`, `P4.M1.2` |
| `MS-08` | `ARCH-MODEL` | M2 — Programme Motivation/Strategy model core and benefit trace | `P4.M2.1`, `P4.M2.2` |
| `MS-09` | `ARCH-MODEL` | M3 — Strategy skill, console and model binding | `P4.M3.1`, `P4.M3.2`, `P4.M3.3` |
| `MS-10` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | `P5.M1.1`, `P5.M1.2`, `P5.M1.3`, `P5.M1.4`, `P5.M1.5` |
| `MS-11` | `ARCH-BIZ` | M2 — Live ADM gate enforced and T9 closure findings delivered | `P5.M2.1`, `P5.M2.2` |

| WP id | WBS id | Project | Milestone | Title | Issue(s) |
|---|---|---|---|---|---|
| `WP-01` | `P1.M1.1` | `ARCH-PRELIM` | M1 — Preliminary governance and capability baseline complete | complete the architecture governance baseline — Design Board, procedures, contract chain and waiver PDCA | #3153 |
| `WP-02` | `P1.M1.2` | `ARCH-PRELIM` | M1 — Preliminary governance and capability baseline complete | harden the maturity and skills assessment surface — duplicate group, maturity plan, job linkage and owner | #3154 |
| `WP-03` | `P1.M1.3` | `ARCH-PRELIM` | M1 — Preliminary governance and capability baseline complete | publish the RCDA procedure drafts and exercise the architecture runway backlog | #3155 |
| `WP-04` | `P1.M1.4` | `ARCH-PRELIM` | M1 — Preliminary governance and capability baseline complete | give the Preliminary foundations their Claude Code harness skills and runtime agent-layer wiring | #3156 |
| `WP-05` | `P1.M2.1` | `ARCH-PRELIM` | M2 — Artefact metadata and ADM phase coverage enforced | enforce the mandatory artefact metadata in the C-02/C-U3 artefact unit | #3152 |
| `WP-06` | `P1.M2.2` | `ARCH-PRELIM` | M2 — Artefact metadata and ADM phase coverage enforced | close the ADM phase coverage gaps — Phase D, Phase E, Phase H and Phase A content | #3157 |
| `WP-07` | `P2.M1.1` | `ARCH-PRINCIPLES` | M1 — PF-1 v5 published and citations re-keyed | P-U1 re-author PF-1 v5 principles catalogue (the full PF-1 v5 range; see PROGRAMME.md) with repo re-key | #3146 (primary), #3158 |
| `WP-08` | `P2.M1.2` | `ARCH-PRINCIPLES` | M1 — PF-1 v5 published and citations re-keyed | refactor compliance reviews that cite old P# IDs from written reports into GitHub issues (R-03) | #3120 |
| `WP-09` | `P2.M2.1` | `ARCH-PRINCIPLES` | M2 — Derivation, realization and evidence truth | P-U3 derivation/realization refresh, phase-gate refusal and evidence truth | #3161 |
| `WP-10` | `P3.M1.1` | `ARCH-DATA` | M1 — Capability catalogue and data truth live | C-U1 domain vocabulary 9→7 and DB-truth 21-capability catalogue (0232) | #3147 |
| `WP-11` | `P3.M1.2` | `ARCH-DATA` | M1 — Capability catalogue and data truth live | database-is-the-truth refactor — drop the capability seed import, add the trace meta column, drop business_capability, archive the retired seed script and fold the retired data principles (R-02/R-04/R-12/R-14/R-15/R-16/R-17) | #3117 |
| `WP-12` | `P3.M1.3` | `ARCH-DATA` | M1 — Capability catalogue and data truth live | C-U0 capability definition reconciliation docs, SPEC §8.2/D79 and framework map re-point | #3150 |
| `WP-13` | `P3.M2.1` | `ARCH-DATA` | M2 — Strategy anchors and legacy contract convergence | C-U4 0226 join anchors, strict campaign.create and campaign.get\|list | #3159 |
| `WP-14` | `P3.M2.2` | `ARCH-DATA` | M2 — Strategy anchors and legacy contract convergence | DU4 contract migration 0228 drop business_capability | #3165 |
| `WP-15` | `P4.M1.1` | `ARCH-MODEL` | M1 — Model-backed ADM artefacts and trace bridge | C-U2 trace_link END_TYPES 10→18 and trace meta column (0233) | #3148 |
| `WP-16` | `P4.M1.2` | `ARCH-MODEL` | M1 — Model-backed ADM artefacts and trace bridge | C-U3 model-backed ADM artefacts, phase-gate staleness and Board subject_kind=model | #3149 |
| `WP-17` | `P4.M2.1` | `ARCH-MODEL` | M2 — Programme Motivation/Strategy model core and benefit trace | C-U9 publish the programme Motivation/Strategy model core (COA/VS/ST/21 capabilities/AP-01…AP-20) | #3151 |
| `WP-18` | `P4.M2.2` | `ARCH-MODEL` | M2 — Programme Motivation/Strategy model core and benefit trace | C-U5 benefits.trace read and benefit_link text-ref resolution | #3160 |
| `WP-19` | `P4.M3.1` | `ARCH-MODEL` | M3 — Strategy skill, console and model binding | C-U7 strategy-architect skill, viewpoints and allowlist tests | #3162 |
| `WP-20` | `P4.M3.2` | `ARCH-MODEL` | M3 — Strategy skill, console and model binding | C-U8 console Motivation & Strategy tab, benefit rail and Playwright | #3163 |
| `WP-21` | `P4.M3.3` | `ARCH-MODEL` | M3 — Strategy skill, console and model binding | C-U6 bind published model to campaigns, benefits and strategy sets with live authoring, mirror and binding check | #3164 |
| `WP-22` | `P5.M1.1` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | adopt the Phase B Business layer in C-U9/C-U6 with new roles, RACI and bound views (P-BA-01/02/03/04/08) | #3111 |
| `WP-23` | `P5.M1.2` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | extend the profile with the plateau kind and transition/Implementation & Migration elements (Table B #7) | #3115 |
| `WP-24` | `P5.M1.3` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | author the adopted Table C strategy artefacts — BMC, three-horizon, SWOT/Balanced Scorecard, workshop sequence, Enterprise Continuum and industry templates | #3116 |
| `WP-25` | `P5.M1.4` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | author the OUT catalogue, keep both OUT-04 goal edges and run the source-grounded edge pass (GAP-06/GAP-08) | #3119 |
| `WP-26` | `P5.M1.5` | `ARCH-BIZ` | M1 — Phase B business layer and strategy artefacts authored | author the architecture KPI set, capability heat-map criteria and Goal/Objective/Service view (P-BA-05) | #3121 |
| `WP-27` | `P5.M2.1` | `ARCH-BIZ` | M2 — Live ADM gate enforced and T9 closure findings delivered | apply the ADM phase gate and Preliminary approval on the programme's architecture-governed projects | #3137 |
| `WP-28` | `P5.M2.2` | `ARCH-BIZ` | M2 — Live ADM gate enforced and T9 closure findings delivered | T9 board and contracts owns the four P1 findings v1-p81-4, v1-p81-5, v1-w2a-3 and v1-w2a-4 | #3067 |

**Roles and capabilities** (`docs/plans/architecture/architecture-roles-and-capabilities.md` §1–§3).

| Role | Runtime key | Capability | Skill | Mandate |
|---|---|---|---|---|
| Strategic architect | `strategic_architect` | Line-management (strategic) | `strategic-architect` | Turns strategic intent into the strategic architecture: drivers→capabilities→value streams→target; business model, operating model, go-to-market, three-horizon and enterprise-continuum artefacts |
| Enterprise architect | `enterprise_architect` | Line-management (strategic + tactical) | `enterprise-architect` | Owns the enterprise architecture baseline and target, the gap closure, the plateau/tranche roadmap, the tailored ADM profile, the taxonomy and artefact standard, the repository, the governance calendar, maturity/skills and Board support |
| Programme architect | `programme_architect` | Change-management (programme, MSP) | `programme-architect` | Runs the architecture contract chain inside a programme/tranche: Statement of Architecture Work, Request for Architecture Work, delivery contract, phase advance, Phase-G compliance review, waiver/PDCA, just-in-time architecture decisions and the runway at programme level |
| Solution (project) architect | `solution_architect` | Change-management (project, SAFe) | `solution-architect` | Designs one delivery: analysis and architecture inception, options, typed artefacts, delivery contract request, RCDA decision cycle, just-in-time architecture in the sprint/PI, architecture-runway enabler intake |
| Domain architect | `domain_architect` | Line-management (strategic + tactical) | — | a bounded domain's baseline/target and standards conformance, under the enterprise architect |
| System architect | `system_architect` | Change-management (project, SAFe) | — | a system's architecture inside a delivery, under the solution architect |

| Capability | Key | Definition | Role owners |
|---|---|---|---|
| Line-management architecture (continuous) | `line-management-architecture` | The organisation's standing architecture practice at the strategic and tactical levels. It is always on: it does not wait for a project; it sets and maintains the strategic architecture, the enterprise baseline/target, the standards and the roadmap that projects consume. | `strategic_architect`, `enterprise_architect`, `domain_architect` |
| Change-management architecture (non-continuous) | `change-management-architecture` | The architecture working inside the change machine — programmes (MSP) and projects/sprints/PIs (SAFe) — following their processes and procedures. It delivers the architecture just in time for the change and feeds the runway enablers that keep the change machine fed. | `programme_architect`, `solution_architect`, `system_architect` |

**Six Preliminary foundations** (`docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2).

| Foundation | State (as measured 2026-12-19) |
|---|---|
| Principles catalogue | BUILT: architecture_artifact(type='principles_catalog'), entries, Board approval; PF-1 v5 full range adopted 2026-12-19 (R-01/R-02) and re-authored by #3146: snapshot docs/architecture/principles/catalogue.v5.json |
| Tailored ADM profile | BUILT: adm_profile (migrations/0054_architecture.sql:48-72), architecture.profile_get/profile_tailor; live adopted profile conveyor-software-delivery v3, adopted 2026-11-19, phase set preliminary–h, contract kinds a→SoAW, f→delivery_contract, g→statement_of_intent, h→request_for_architecture |
| Artefact standard + repository | BUILT: artifact_type seeded rows (crates/store/src/architecture.rs seed_standard_tx), architecture_artifact* tables, 11 architecture.artifacts_* actions + types_create + repository_search; taxonomy and mandatory metadata standard adopted 2026-12-19 (Table B #6, artifact-taxonomy-and-metadata.md) |
| Architecture Board | BUILT: governance_body(kind=architecture_board); live row conveyor-architecture-board active v2; Design Board live: governance_body(kind=design_board) `01a2c1cb-3132-7949-aac4-8533df2058cc` active v2 since 2026-12-29 (design-board-charter.md); sitting gap: no `meeting_type` row, quorum and sitting rules not set by the §2 hand-off |
| Governance, compliance, contracts, waivers | BUILT: architecture_contract (4 kinds), architecture_compliance_review (6 levels), architecture_waiver; governance-baseline.md adopted 2026-12-19 (P-BA-06); review calendar migration 0280/0283 |
| Maturity + Skills Framework + capability project plan | INSTRUMENTS BUILT: architecture_maturity (9 dims 0–5), architecture_skill_assessment (7 categories); recorded baseline in docs/evidence/t9-live/architecture-reads-20261210T194140Z.json; maturity model and Skills Framework adopted 2026-12-19 (Table B #2/#3); the capability project plan is the tranche-17 WBS (five ARCH projects, 11 milestones, 28 work packages) |

### 8.4 Preliminary gaps

| Gap | Closure state and content | Source |
|---|---|---|
| `ADM-P-GAP-01` | Tailored adm_profile content: closed 2026-12-22 — authored in ADM-PHASES.md §8.1 and phase_preliminary.adm_profile: the live adopted profile conveyor-software-delivery v3 (id 01a1f2c1-14c1-74c5-a078-eef117c4f82c, status adopted, version 3, adopted_at 2026-11-19T07:50:26.220655Z, board_decision_id 01a1f2c8-e26f-79ce-a082-5526648a47c5, phase_set preliminary–h, contract_kinds a→statement_of_architecture_work / f→delivery_contract / g→statement_of_intent / h→request_for_architecture, artifact_requirements for a/b/c/d/preliminary) is cited from the read-only receipt; the adm_profile schema is grounded in migration 0054; the per-phase mandatory artefact summary comes from seed_standard_tx; no new profile row or approval is claimed. | docs/evidence/t9-live/architecture-reads-20261210T194140Z.json profile_get; migrations/0054_architecture.sql; crates/store/src/architecture.rs seed_standard_tx; docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md §1 |
| `ADM-P-GAP-02` | Terminology register: closed 2026-12-22 — 34 terms TERM-01…TERM-34 authored in ADM-PHASES.md §8.2 and phase_preliminary.terminology_register, each with a definition, a verbatim quote and a committed source citation; no definition is invented and no new decision is made; no seeded artifact_type key exists for a terminology register (ADM-P-GAP-04). | docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md; docs/SPEC_V2.md §8.1, §8.2; docs/plans/architecture/preliminary/governance-baseline.md; docs/plans/architecture/preliminary/rcda-practice.md; docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md; docs/conveyor-strategy-architecture-2026-12-19/00-decisions/03-data-architecture-evolution.md §3.1 |
| `ADM-P-GAP-03` | Architecture capability project plan: closed 2026-12-22 — prepared plan content authored in ADM-PHASES.md §8.3 and phase_preliminary.capability_project_plan from PROGRAMME.md (tranche 17, five ARCH projects, 11 milestones MS-01…MS-11, 28 work packages WP-01…WP-28) and the preliminary-phase-assessment foundations and roles (6 roles, 2 capabilities); prepared package content only, no live row claimed (ADM-P-GAP-05). | docs/plans/architecture-buildout/PROGRAMME.md; docs/plans/architecture/preliminary/preliminary-phase-assessment.md §2, §4; docs/plans/architecture/architecture-roles-and-capabilities.md §1–§5 |
| `ADM-P-GAP-04` | Terminology register live artefact row and approval: closed 2026-12-25 — live-executed (session 30). The `terminology_register` artefact row was created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-P-GAP-05` | Project plan live artefact row and approval: closed 2026-12-25 — live-executed (session 30). The `project_plan` artefact row was created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-P-GAP-06` | Live profile coverage for phases e, f, g, h and the 64-row standard: open — live-pending. The 64-row seeded standard read-back was done live at session 30; `architecture.profile_tailor` targets the adopted immutable profile `conveyor-software-delivery` v3 (an adopted profile cannot be tailored), so a Board-adopted profile version recording the e/f/g/h requirement sets remains live-pending. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` `profile_get`; `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §1; `crates/store/src/architecture.rs` `seed_standard_tx`; `migrations/0054_architecture.sql` |
| `ADM-P-GAP-07` | Principle Derivation and Principle Realization typed artefacts: closed 2026-12-25 — live-executed (session 30). The `principle_derivation` and `principle_realization` artefact rows were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json`; `crates/store/src/architecture.rs` `seed_standard_tx` |

### 8.5 Mandatory Preliminary artefacts — `principles_catalog`, `principle_derivation`, `principle_realization` (prepared)

**Artefact bindings (prepared package content — live-pending).** The three seeded mandatory
Preliminary types (`preliminary`/`psa`, `crates/store/src/architecture.rs` `seed_standard_tx`) are
prepared in `phase_preliminary.artefacts` from the committed PF-1 v5 catalogue snapshot and the
existing authored P0 preliminary derivation and realization views. No live artefact row, publish
or approval is claimed; `ADM-P-GAP-07` stays open — live-pending.

| `artifact_type_key` | Kind / phase / plateau | Entries | Source |
|---|---|---|---|
| `principles_catalog` | `principles_catalog` / `preliminary` / `psa`, mandatory | 33 entries (the PF-1 v5 catalogue sequence: `AP-01` through `AP-20` core principles plus the 13 data principles; categories `system_invariant` 10, `architecture_principle` 10, `data_principle` 13), each with its short name, category, statement and derivation list | `docs/architecture/principles/catalogue.v5.json`; `docs/architecture/principles/successor-page.v5.md` (cites the governed principles_catalog artefact id `01a29265-dc42-7a32-9421-fda93f18518e`; no live row claimed) |
| `principle_derivation` | `diagram` / `preliminary` / `psa`, mandatory | 33 entries from the catalogue derivation lists, each citing the P0 preliminary view `view-principle-derivation`; P0 artefact binding `docs/architecture/p0/artefacts/principle_derivation.json`; second authored instance `docs/architecture/gemba-walk/models/preliminary_psa.archimate.json` | `docs/architecture/principles/catalogue.v5.json`; `docs/architecture/p0/models/preliminary_psa.archimate.json`; `docs/architecture/p0/artefacts/principle_derivation.json`; `docs/architecture/gemba-walk/artefacts/principle_derivation.json` |
| `principle_realization` | `diagram` / `preliminary` / `psa`, mandatory | 33 entries from the catalogue realization evidence lists, each citing the P0 preliminary view `view-principle-realization`; P0 artefact binding `docs/architecture/p0/artefacts/principle_realization.json`; second authored instance `docs/architecture/gemba-walk/models/preliminary_psa.archimate.json` | `docs/architecture/principles/catalogue.v5.json`; `docs/architecture/p0/models/preliminary_psa.archimate.json`; `docs/architecture/p0/artefacts/principle_realization.json`; `docs/architecture/gemba-walk/artefacts/principle_realization.json` |

Every entry carries a `source` citation; the P0 preliminary model has 47 elements and 76
relationships across 2 views and the GEMBA-WALK preliminary model is a second existing instance,
not a live row. No live artefact row, content hash or approval is claimed.

---

## 9. Phase C — Data Architecture (`ADMC.5`)

**Source framing `[S]`.** `docs/SPEC_V2.md` §8.1 Phase C: Data Entity/Data Component Catalog; Data Entity/Business Function and Application/Data matrices; Conceptual, Logical and Data Dissemination diagrams. `00-decisions/03-data-architecture-evolution.md` §A (enhancement addendum): Phase C is Data Architecture (with application architecture); its content is the as-is catalogue/counts (§2), target graph/identifiers/readers (§3), migrations `0226`/`0227`/`0228` (§4), contents and governance acts (§5) — and the GAP was that only an ER `erDiagram` exists and no conceptual, logical or data-dissemination view is produced. `docs/design/architecture/data-architecture.md` §3 (conceptual model), §4 (logical model), §10 (generated physical catalogue) and §11 (external stores — the dissemination view) are the source document; `docs/plans/architecture/data-architecture-review.md` measures the full-scope landscape.

**Seeded standard `[S]`.** Phase C seeded `artifact_type` rows from `seed_standard_tx` (64 rows; 47 before migration 0286): `data_entity_catalog` (Data Entity/Data Component Catalog, `catalog`, c/hld, mandatory); `data_entity_business_function`, `application_data` (matrices, c/hld, non-mandatory); `conceptual_data` (Conceptual Data Diagram, `diagram`, c/hld, non-mandatory); `logical_data` (Logical Data Diagram, `diagram`, c/hld, non-mandatory); `data_dissemination` (Data Dissemination Diagram, `diagram`, c/hld, non-mandatory). The three views below use exactly those seeded keys; no new `artifact_type_key`, table or migration is added. `ADM-C-GAP-07` records the mandatory `data_entity_catalog` live row and the open review findings.

### 9.1 Measured state at committed HEAD `ab804c052d`

All counts are measured from the committed tree at HEAD `ab804c052d` (committed `docs/design/architecture/data-entities.json`, `docs/plans/architecture/data-architecture-review.md` §1–§2.1 and the committed `crates/store/src/migrate.rs` pin). Migrations `0251`–`0339` and `0349` are committed at this HEAD and included (0340–0348 are live reservations on other lanes), with `0262` never committed (`ADM-C-GAP-04` closed 2026-12-22).

| Measure | Value |
|---|---|
| tables | 423 |
| bounded contexts | 13 |
| columns | 5304 |
| core entities | 28 |
| glossary terms | 2022 |
| tenancy allowlist tables | 14 |
| force-RLS tables | 409 |
| FK relationships / entities with FK | 1130 on 384 |
| lifecycle | mutable 263, append-only 149, configuration 11 |
| classification | internal 297, confidential 113, restricted 12, public 1 |
| retention | tenant-lifetime 309, permanent 100, operational 12, snapshot-window 2 |
| external stores | 7 |
| committed migration files | 335 |
| highest committed migration | `migrations/0349_mcp_session.sql` (version 349; committed `migrate.rs` pin 349; next free committed id `0350`) |
| measured head | `ab804c052d` |

Context table counts: `delivery` 58, `spine` 47, `work` 88, `knowledge` 99, `architecture` 39, `inference` 29, `organisation` 21, `eval` 12, `operations` 10, `kata` 7, `benefits` 6, `benchmark` 4, `licensing` 3 (sum 423).

Recorded note: Context counts are measured from the committed data-entities.json at HEAD `ab804c052d` and match docs/plans/architecture/data-architecture-review.md §2.1 (delivery 58, spine 47, work 88, knowledge 99, architecture 39, inference 29, organisation 21, eval 12, operations 10, kata 7, benefits 6, benchmark 4, licensing 3; sum 423). The conceptual model §3 of data-architecture.md now describes all 13 bounded contexts: §3.1–§3.10 describe 12 and §3.11 (added 2026-12-23) describes the organisation context (21 tables), closing `ADM-C-GAP-06` locally (a documentation change, no live act).

### 9.2 `conceptual_data` diagram artefact content (prepared)

**Artefact binding.** `artifact_type_key: conceptual_data` · `artifact_kind: diagram` · `phase_code: c` · `plateau: hld` · seeded non-mandatory · status **draft — prepared package content** (no live row, no approval, no `content_hash`). Ten entries `CD-01…CD-10` follow the ten conceptual-model sections of `docs/design/architecture/data-architecture.md` §3.1–§3.10. Twelve of the thirteen bounded contexts are described in §3.1–§3.10; the `organisation` context (21 tables) has its own §3.11 subsection added 2026-12-23 (`ADM-C-GAP-06` closed locally); the ten `conceptual_data` entries `CD-01…CD-10` follow the ten original sections and do not invent an organisation entry.

| Entry | Contexts | Section | Name | Concepts | Measured tables |
|---|---|---|---|---|---|
| `CD-01` | `spine` (47) | §3.1 | Tenancy and identity | tenant, app_user, membership, platform_admin, invite, tenant_role_scope, secret, host_registry | 47 |
| `CD-02` | `delivery` (58) | §3.2 | Programme and delivery | programme, programme_tranche, project, development_project, programme_tranche_review, programme_baseline, project_baseline, project_dependency, project_register_item, wbs_node, proof_policy, proof, repository, project_repository, stakeholder_profile, project_stakeholder, lesson | 58 |
| `CD-03` | `architecture` (39) | §3.3 | Architecture | artifact_type, adm_profile, architecture_artifact, architecture_contract, architecture_compliance_review, architecture_waiver, architecture_maturity, model, model_element, model_relationship, model_validation_run, model_view, view_connection, view_object, governed_asset, revision, principle_conflict, quality_evaluation, governance_body, trace_link | 39 |
| `CD-04` | `work` (88) | §3.4 | Work and execution | board, list, card, card_type, card_ledger, run, run_step, process, process_step, workflow, task, task_list, conversation, conversation_turn | 88 |
| `CD-05` | `spine` (47) | §3.5 | Governance and decisions | approval, approval_decision, approval_policy, decision, gate_refusal | 47 |
| `CD-06` | `knowledge` (99) | §3.6 | Knowledge and procedures | document, authoring_asset, authoring_intake, knowledge_retrieval, procedure, process | 99 |
| `CD-07` | `benefits` (6) | §3.7 | Benefits | benefit_profile, benefit_link, benefit_measurement, benefit_transition | 6 |
| `CD-08` | `inference` (29) | §3.8 | Inference and tools | tenant_inference_endpoint, laya_inference_config, inference_call, prompt, tool, toolkit, tool_source, tool_binding, tool_call, runner_run, runner_artefact, capability | 29 |
| `CD-09` | `kata` (7), `eval` (12), `benchmark` (4) | §3.9 | Improvement and evaluation | kata, eval, benchmark_* | 23 |
| `CD-10` | `operations` (10), `licensing` (3) | §3.10 | Operations and licensing | andon_state, coach_interruption, coach_remedy, feedback, metric_threshold, metric_reconciliation, app_licence, commercial_price | 13 |

### 9.3 `logical_data` diagram artefact content (prepared)

**Artefact binding.** `artifact_type_key: logical_data` · `artifact_kind: diagram` · `phase_code: c` · `plateau: hld` · seeded non-mandatory · status **draft — prepared package content** (no live row, no approval, no `content_hash`). Twelve entries `LD-01…LD-12` follow `docs/design/architecture/data-architecture.md` §4.1–§4.4 and §5–§12 with the measured counts above.

| Entry | Section | Name | Rule / measured facts |
|---|---|---|---|
| `LD-01` | §4.1 | Keys, scope and versioning | Every table has a uuidv7() primary key unless it is a natural-key table; a tenant-scoped row carries tenant_id uuid NOT NULL DEFAULT app_current_tenant() and the RLS policy enforces it; a mutable aggregate carries version bigint with If-Match; a foreign key is the relationship of record. |
| `LD-02` | §4.2 | Cardinalities the schema enforces | One membership per (tenant, user); one platform-admin grant per user; one published process per (tenant, card type, key); one live root run per card and one live child run per (parent run, step) with run depth capped at 3; one schedule per (tenant_id, kind, name); one live job per (tenant, kind, dedupe_key); one governance body membership per (tenant, body, user); one approval decision per gate and user. |
| `LD-03` | §4.3 | The core ERD | diagrams/er-canonical.mmd is generated from the catalogue's core entities and their foreign keys: the readable backbone of tenancy, delivery hierarchy, work and execution, architecture record, governance, benefits and the tool ledger (28 core entities). |
| `LD-04` | §4.4 | Ownership: the bounded contexts | Each table belongs to exactly one bounded context; the catalogue is grouped by the 13 contexts: spine 47, architecture 39, delivery 58, organisation 21, work 88, knowledge 99, inference 29, benefits 6, kata 7, operations 10, benchmark 4, eval 12, licensing 3 (measured at committed HEAD ab804c052d). |
| `LD-05` | §5 | Tenancy and the RLS boundary | Every tenant-scoped table enables and forces RLS with one tenant_isolation policy; 14 tables are deliberately global and named in tenancy_allowlist: app_user, commercial_price, data_classification_class, data_retention_class, dependency_registry, gate_kind, host_registry, master_entity, mcp_session, platform_admin, signup_approvals, source_of_truth_matrix, tenant, worker_heartbeat (409 force-RLS, 14 none at committed HEAD). |
| `LD-06` | §6 | Lifecycle, retention and deletion | Every table carries a declared lifecycle_class (mutable 263, append-only 149, configuration 11 at committed HEAD; 0 soft-delete); retention_class is permanent, tenant-lifetime, operational, snapshot-window or external-policy; classifications are internal, confidential, restricted and public; --check refuses a declaration that contradicts its columns. |
| `LD-07` | §7 | Invariants the schema holds | A state transition passes through a gate (decision and approval, dual control); an approved architecture_artifact diagram carries a document and a viewpoint and a catalogue carries entries; the outbox event is the only fan-out; migrations are forward-only with the ledger checked before every push. |
| `LD-08` | §8 | Lineage and provenance | The record carries its own evidence chain through card_ledger, decision and approval, run/run_step and tool_call, revision, audit_event, eval_trace and event; trace_link is the one many-to-many across governed assets, cards and model elements; a provenance question is answered by joining those ledgers, never by a second shadow history. |
| `LD-09` | §9 | The canonical ERD | The canonical ERD is generated from the catalogue's core entities and foreign keys (er-canonical.mmd, rendered to light and dark SVGs by docs/design/scripts/build-architecture-diagrams.sh). |
| `LD-10` | §10 | Physical catalogue (generated) | The generated physical catalogue: 423 tables in 13 bounded contexts, 5304 columns, 28 core entities, 2022 glossary terms, 1130 foreign-key relationships on 384 entities, 14 tenancy_allowlist tables (409 force-RLS, 14 none), 335 committed migration files ending 0349_mcp_session.sql at HEAD ab804c052d. |
| `LD-11` | §11 | External stores (the dissemination view) | The catalogue's external_stores inventory names the seven persistent stores outside the record DB: the four apps/* service stores (research, licenses, inference-router, scientific), strata, MinIO and the served record; each carries owner, boundary, retention_class and access_path. |
| `LD-12` | §12 | How this stays true | A schema change is a new migrations/*.sql file; scripts/check-data-architecture.py --check derives the new table and column set and fails unless the catalogue documents every table and column and its glossary and external-store inventory are complete; --write regenerates the physical catalogue and ERD; the gate runs in scripts/ci/design-pack.sh and the policy job of .github/workflows/ci-public.yml. |

### 9.4 `data_dissemination` diagram artefact content (prepared)

**Artefact binding.** `artifact_type_key: data_dissemination` · `artifact_kind: diagram` · `phase_code: c` · `plateau: hld` · seeded non-mandatory · status **draft — prepared package content** (no live row, no approval, no `content_hash`). Ten entries `DD-01…DD-10`: seven external stores from `data-entities.json` `external_stores` and three dissemination/storage/ownership rules from `docs/plans/architecture/data-architecture-review.md` §3.2, §3.3, §3.8.

| Entry | Store / axis | Category | Owner / rule | Retention |
|---|---|---|---|---|
| `DD-01` | `apps/research` | `external_store` · `service-database` | research-service-owner — The research service's own Postgres store under apps/research: media collections/items/download jobs and the discovery graph (10 tables); outside the conveyor record DB, reached only through typed actions and transports. | `external-policy` |
| `DD-02` | `apps/licenses` | `external_store` · `service-database` | licensing-service-owner — The licensing service's own store under apps/licenses: apps, bundles, licences, plans, regions, tenants, tokens and grants (22 public tables); conveyor holds only the app_licence snapshot. | `external-policy` |
| `DD-03` | `apps/inference-router` | `external_store` · `service-database` | inference-router-owner — The inference router's own store under apps/inference-router: prompt canary routing, replay log, tenant inference policy/audit, the router inference_call ledger and laya shadow (9 tables); the record inference_call ledger keeps a pinned copy. | `external-policy` |
| `DD-04` | `apps/scientific` | `external_store` · `service-database` | scientific-service-owner — The scientific client's store under apps/scientific: reviews, corpus versions, deduplication runs/clusters/resolutions, screening, extraction datasets, observations, assertions, evidence snapshots, outbox and jobs (47 tables); referenced from the record by pinned ids. | `external-policy` |
| `DD-05` | `strata` | `external_store` · `knowledge-store` | strata-owner — The shared strata knowledge store (strata_rag/strata_ingest): documents, chunks, stores, packs and embeddings; conveyor stores only pins and ledgers (capability_knowledge, procedure.knowledge_pack_ref, process.knowledge_pack_ref, document.external_ref, knowledge_retrieval, work_package_memory) and never copies strata rows. | `external-policy` |
| `DD-06` | `minio` | `external_store` · `object-store` | platform-storage-owner — Object storage written directly by the conveyor storage adapter (D57, SPEC_V2 §11.10): mandatory tenant/<tenant_id>/ prefix, SSE-S3 AES256, SHA-256 on write and verified on read, capped objects; default bucket conveyor-documents; referenced by document.object_key/content_hash and runner_artefact.object_key/sha256. | `tenant-lifetime` |
| `DD-07` | `served-record` | `external_store` · `served-record` | record-publisher-owner — The served record snapshot and design pack: record_snapshot, record_state, record_refresh and record_page (written by the record worker from record rows), the published design pack docs/design/data/*.json and generated standards pages; a dissemination projection, never a second system of record. | `snapshot-window` |
| `DD-08` | `§3.8` | `dissemination_rule` | One system of record per fact; exchange by typed action or outbox event, never by joining another service's tables (see the data principles in `docs/design/architecture/data-architecture.md` §2). External service stores and strata are behind typed actions/tool broker; MinIO under the tenant prefix with hash and cap; the served record/design pack is conveyor's dissemination view and must record provenance (see the data principles in `docs/design/architecture/data-architecture.md` §2). Published outputs and record pages carry a doc id/hash/version and a snapshot version; the public pack is a projection, never a second owner. | — |
| `DD-09` | `§3.3` | `dissemination_rule` | Storage classes: record mutable aggregate, record append-only fact, history, served snapshot and pages, object bytes, knowledge (strata), external service DBs and execution references; classification classes public, internal, confidential and restricted (measured: public 1, internal 297, confidential 113, restricted 12 at committed HEAD ab804c052d); retention classes permanent, tenant-lifetime, operational, snapshot-window and external-policy (tenant-lifetime 309, permanent 100, operational 12, snapshot-window 2). | — |
| `DD-10` | `§3.2` | `dissemination_rule` | The domain map names eleven domains with system of record, consumer, integration seam and master entities: tenancy/identity/permissions; programme/portfolio/delivery; work/runs/decisions/approvals; architecture/governance artefacts; documents and bytes; domain knowledge; model calls; licensing and charging; research and scientific evidence; tool execution/coding/cluster; served record and design pack. The data-entities.json catalogue carries one owner per table and per column. | — |

### 9.5 `data_entity_catalog` catalogue artefact content (prepared, mandatory)

**Artefact binding.** `artifact_type_key: data_entity_catalog` · `artifact_kind: catalog` ·
`phase_code: c` · `plateau: hld` · seeded mandatory · status **draft — prepared package content**
(no live row, no approval, no `content_hash`). The catalogue content is 13 entries, one per bounded
context, carrying the pinned table count and the core entity list from the committed catalogue at
`ab804c052d`; `docs/design/architecture/data-architecture.md` §1.1 names the
`docs/design/architecture/data-entities.json` catalogue as the data family's one owner and §4.4 and
§10 are the context and physical-catalogue source. No live `data_entity_catalog` row or approval is
claimed (`ADM-C-GAP-07` live-pending).

| Context (`axis_a`) | Owns | Tables | Core entities |
|---|---|---:|---|
| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder | 47 | `app_user`, `approval`, `approval_decision`, `decision`, `membership`, `tenant` |
| `architecture` | ADM artefacts, models, governance, requirements and their revisions | 39 | `architecture_artifact`, `artifact_type`, `model` |
| `delivery` | Programme, tranche, project and unit delivery records | 58 | `development_project`, `programme`, `programme_tranche`, `project`, `project_register_item`, `wbs_node` |
| `organisation` | Jobs, departments, positions, authority and decision forums | 21 | — |
| `work` | Boards, cards, runs, processes and conversations | 88 | `board`, `card`, `list`, `process`, `process_step`, `run` |
| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval | 99 | `document`, `procedure` |
| `inference` | Model providers, prompts, tools, runners and agent capabilities | 29 | `tool`, `tool_call` |
| `benefits` | Benefit profiles, links, measurements and transitions | 6 | `benefit_profile` |
| `kata` | Continuous-improvement cycles and their measurements | 7 | `kata`, `kata_revert` |
| `operations` | Andon, coaching, feedback and operational metrics | 10 | — |
| `benchmark` | Benchmark suites, cases and runs | 4 | — |
| `eval` | Evaluation cases, runs, grades and traces | 12 | — |
| `licensing` | App licences and commercial pricing | 3 | — |

The 13 contexts sum to 423 tables (the pinned measured state in §9.1); the core entity lists total
28 core entities. Sources: `docs/design/architecture/data-architecture.md` §4.4, §10;
`docs/design/architecture/data-entities.json` `contexts`; `crates/store/src/architecture.rs`
`seed_standard_tx`; `ADM-C-GAP-07`.

### 9.6 Phase C gaps

| Gap | Closure state and content | Source |
|---|---|---|
| `ADM-C-GAP-01` | Conceptual data view: closed 2026-12-22 — authored as the conceptual_data diagram artefact content in ADM-PHASES.md §9.2 and phase_c.artefacts[0] (seeded type conceptual_data, diagram/c/hld, non-mandatory; 10 entries CD-01…CD-10 from data-architecture.md §3.1–§3.10 with measured context table counts); prepared package content only, no live artefact row claimed. | docs/design/architecture/data-architecture.md §3; docs/design/architecture/data-entities.json; crates/store/src/architecture.rs seed_standard_tx |
| `ADM-C-GAP-02` | Logical data view: closed 2026-12-22 — authored as the logical_data diagram artefact content in ADM-PHASES.md §9.3 and phase_c.artefacts[1] (seeded type logical_data, diagram/c/hld, non-mandatory; 12 entries LD-01…LD-12 from data-architecture.md §4–§12 with measured counts); prepared package content only, no live artefact row claimed. | docs/design/architecture/data-architecture.md §4, §5, §6, §7, §8, §9, §10, §11, §12; docs/design/architecture/data-entities.json; crates/store/src/architecture.rs seed_standard_tx |
| `ADM-C-GAP-03` | Data dissemination view: closed 2026-12-22 — authored as the data_dissemination diagram artefact content in ADM-PHASES.md §9.4 and phase_c.artefacts[2] (seeded type data_dissemination, diagram/c/hld, non-mandatory; 10 entries DD-01…DD-10: 7 external stores from data-entities.json external_stores and 3 rules from data-architecture-review.md §3.2, §3.3, §3.8); prepared package content only, no live artefact row claimed. | docs/design/architecture/data-entities.json external_stores; docs/plans/architecture/data-architecture-review.md §3.2, §3.3, §3.8; docs/design/architecture/data-architecture.md §11; crates/store/src/architecture.rs seed_standard_tx |
| `ADM-C-GAP-04` | Measured data-architecture state at committed HEAD: closed 2026-12-22 — re-measured 2027-01-02 from the committed tree at HEAD ab804c052d in phase_c.measured_state: 423 tables, 13 contexts (delivery 58, spine 47, work 88, knowledge 99, architecture 39, inference 29, organisation 21, eval 12, operations 10, kata 7, benefits 6, benchmark 4, licensing 3), 5304 columns, 28 core entities, 2022 glossary terms, 14 tenancy_allowlist (409 force-RLS, 14 none), 1130 foreign-key relationships on 384 entities, lifecycle 263 mutable / 149 append-only / 11 configuration, 335 committed migration files ending 0349_mcp_session.sql (committed migrate.rs pin 349); migrations 0251–0339 and 0349 committed and included (0340–0348 live reservations on other lanes; 0262 never committed). | docs/design/architecture/data-entities.json; docs/plans/architecture/data-architecture-review.md §1, §2.1; docs/design/architecture/data-architecture.md §4.4, §10; migrations/0289_produce_qc_result.sql; migrations/0333_surface_action_nonce.sql; migrations/0334_portfolio_recommendation_truth.sql; migrations/0335_authoring_promote_provenance.sql; migrations/0336_slot_sync_replay.sql; migrations/0337_capability_agent_timeout_bound_1560.sql; migrations/0338_run_started_by.sql; migrations/0339_telegram_bot_identity.sql; migrations/0349_mcp_session.sql; crates/store/src/migrate.rs |
| `ADM-C-GAP-05` | Live `conceptual_data`, `logical_data` and `data_dissemination` artefact rows and Board approval: closed 2026-12-25 — live-executed (session 30). The 3 Phase C artefact rows were created through `architecture.artifacts_create`, approved by a distinct human approver and an Architecture Board decision under delegation `01a2757e-5905-778d-bf46-25155d50a106`, and read back approved. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-artifacts-state.json` |
| `ADM-C-GAP-06` | Conceptual model coverage of the organisation bounded context: closed-locally 2026-12-23 — `docs/design/architecture/data-architecture.md` §3.11 authors the `organisation` bounded context (21 tables, measured in committed data-entities.json) strictly from `data-entities.json` and the migration comments: industry, department, job/job_catalogue/job_department/job_release/job_binding, organisation_layer/organisation_layer_setting, job_authority, position/position_authority/position_delegation, raci_assignment, meeting/meeting_type/meeting_agenda_item/meeting_attendance/meeting_position, collaboration_request and message_thread. This is a documentation change with no live act; the live Phase C artefact rows remain live-pending under `ADM-C-GAP-05`. | docs/design/architecture/data-architecture.md §3, §4.4; docs/design/architecture/data-entities.json |
| `ADM-C-GAP-07` | Live `data_entity_catalog` artefact row and open data-architecture review findings: open — live-pending. At session 30 the `data_entity_catalog` artefact row (13 bounded-context entries) was created, approved by a distinct human approver and an Architecture Board decision, and read back approved; `data-architecture-review.md` §4 records the open findings DA-R01…DA-R10 (metadata, lineage, governance, master data, full scope, doc drift, maturity, lifecycle, provenance, quality), and the C2 roadmap units #2781–#2784 plus the H3 owner decision remain live-pending. | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/s30-live-readback.json`; `docs/plans/architecture/data-architecture-review.md` §4, §5, §7; `docs/design/architecture/data-entities.json` |

---

## 10. Phase B — Business Architecture (`ADMC.6`)

**Source framing `[S]`.** `00-decisions/02-capability-catalogue-decision.md` §4B Phase B row:
facilitating capabilities **C-20**, **C-18**, **C-02**; artefacts `business_capability_map`
(22 defined / 21 active C-IDs + VS/stages + capability↔stage matrix), capability/value_stream/COA
elements; phase B advance requires `business_capability_map` (BUILT). `docs/SPEC_V2.md` §8.1
Phase B names the Business Service/Function, Process/Event/Control/Product, Value Stream, Business
Capabilities, Value Stream Stages, Contract/Measure catalogs; the Business Interaction,
Actor/Role, Value Stream/Capability, Strategy/Capability, Capability/Organization matrices; and
the Business Footprint, Business Service/Information, Functional Decomposition, Product Lifecycle,
Business Model Canvas, Business Capability Map, Value Stream Map, Goal/Objective/Service, Business
Use Case, Process Flow and Event diagrams. Deck 1 Slide 4, Slide 41 and Slide 42 name the Phase B
deliverables (architecture terminology and definitions; adapted ADM and RCDA; stakeholder
viewpoints and views; architecture framework; RACI accountability matrix; architecture performance
metrics and KPIs; governance framework). `BUSINESS-ARCHITECTURE.md` §1–§14 is the Phase B source
of record (`P-BA-01…P-BA-08` owner-decided 2026-12-19); `05-model/BUSINESS-VIEWPOINTS.md` mirrors
the Business-layer model views; the companion model (published live 2026-12-29, revision seq 4)
and bindings are in `docs/architecture/conveyor-strategy/`.

**Seeded standard `[S]`.** `crates/store/src/architecture.rs` `seed_standard_tx` (64 rows) seeds
`business_capability_map` — Business Capability Map, `diagram`, phase `b`, plateau `hld`,
**mandatory**; and the optional `b`/`hld` diagram types `business_use_case`, `process_flow`,
`business_footprint`, `functional_decomposition` and `value_stream_stages` (the three view types
are seeded by `migrations/0282_phase_b_business_artifact_types.sql`;
`crates/actions/tests/architecture_phase_review.rs` pins the mandatory preliminary/a/b/c sets).
The live profile `conveyor-software-delivery` v3 maps no contract kind to phase `b` (§8.1 table).
No new table, migration or live artefact row is added by this section; every item is
**prepared — live-pending**.

### 10.1 `business_capability_map` artefact content (prepared)

**Artefact binding.** `artifact_type_key: business_capability_map` · `artifact_kind: diagram` ·
`phase_code: b` · `plateau: hld` · seeded mandatory · status **draft — prepared package content**
(no live row, no approval, no `content_hash`). Twenty-four entries `C-01…C-24` over the
seven canonical domains (`programme_benefits`, `strategy_architecture`, `organisation_governance`,
`delivery_operations`, `market_content`, `measurement_data`, `platform_tools`); `C-11` Sales
opened with M3 on 2026-12-27 (`DEC-M3-DEFERRAL`), `C-23` Research (OD-34) and `C-24` HR staffing
(OD-36) were added 2026-12-27. **Model companion:**
`docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (Business-layer model,
published live 2026-12-29, revision seq 4: 173 elements / 336 relationships / 5 views, view
`view-business-capability-map`, viewpoint
"Capability Map"; binding `docs/architecture/conveyor-strategy/artefacts/business_capability_map.json`;
manifest `docs/architecture/conveyor-strategy/manifest.json`). Sources:
`docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` §4, §6, §7;
`docs/conveyor-strategy-architecture-2026-12-19/05-model/BUSINESS-VIEWPOINTS.md` (a), (b);
`docs/architecture/conveyor-strategy/models/business_hld.archimate.json`.

| Capability | Domain | Business service | Function | Definition |
|---|---|---|---|---|
| `C-01` | `programme_benefits` | `BS-01` | `BF-03` | Hold the portfolio, programme, tranche, WBS and baseline rows that set what is in flight and how it is reviewed. |
| `C-02` | `strategy_architecture` | `BS-02` | `BF-01` | Run the tailored TOGAF ADM (Preliminary, A-H) over the profile-legal models.* graph and architecture_artifact repository, producing model-backed artefacts, plateaus and architecture contracts. |
| `C-03` | `delivery_operations` | `BS-03` | `BF-05` | Charter, plan, baseline, gate and close a project of any project type. |
| `C-04` | `delivery_operations` | `BS-04` | `BF-06` | Carry a §5.8 work package (story, Gherkin, INVEST, DoD) through card, run, approval and evidence. |
| `C-05` | `organisation_governance` | `BS-05` | `BF-07` | Convene a typed meeting resolving agenda items into approvals with quorum, rule and minutes; Board sittings. |
| `C-06` | `organisation_governance` | `BS-06` | `BF-07` | Name one accountable and >=1 responsible seat per subject with authority solver and delegation. |
| `C-07` | `measurement_data` | `BS-07` | `BF-08` | Baseline process performance, analyse measured deviation, version a configuration change and record the adoption decision (CMMI-5 loop). |
| `C-08` | `platform_tools` | `BS-08` | `BF-09` | Own the tool estate (toolkit versions, bindings, credential profiles, effect classes, tool_call ledger) through one broker. |
| `C-09` | `delivery_operations` | `BS-09` | `BF-10` | Run a development project lane -> PR -> CI -> review -> merge -> deploy -> live verify with rollback; operate incidents/runbooks/postmortems. |
| `C-10` | `market_content` | `BS-10` | `BF-11` | Turn a tenant brief into pull-based campaign and content work whose leads are typed cards. |
| `C-11` | `market_content` | `BS-11` | `BF-11` | Turns a qualified lead into a governed typed sales card and runs the sales procedure. |
| `C-12` | `market_content` | `BS-12` | `BF-11` | Produce text, documents, stills, audio and website content and the asset/editing studio. |
| `C-13` | `market_content` | `BS-13` | `BF-11` | Analyse content for QC, performance and research as evidence for a gate. |
| `C-14` | `market_content` | `BS-14` | `BF-11` | Review a site/application and produce a redesign without owning the runtime. |
| `C-15` | `market_content` | `BS-15` | `BF-11` | Author a page spec, review it and publish versioned content into the shared website harness. |
| `C-16` | `measurement_data` | `BS-16` | `BF-12` | Pin knowledge packs, query domain knowledge, promote lessons into reviewed memory. |
| `C-17` | `platform_tools` | `BS-17` | `BF-13` | Serve the agent platform as an MCP consumer and bind agent capabilities through channels without absorbing its runtime. |
| `C-18` | `strategy_architecture` | `BS-18` | `BF-01` | Author, validate and publish the Motivation + Strategy layers in one profile-legal models.* graph, and trace each element to the operational record it governs. |
| `C-19` | `strategy_architecture` | `BS-19` | `BF-02` | Decide and enforce architecture: Board sittings, phase gates, Phase-G compliance reviews, waivers with owner + review date, principle conformance to AP-01..AP-20. |
| `C-20` | `strategy_architecture` | `BS-20` | `BF-03` | Hold the capability catalogue, value streams and courses of action as the planning unit and trace COA -> architecture contract -> work package -> delivery unit -> evidence -> benefit. |
| `C-21` | `programme_benefits` | `BS-21` | `BF-04` | Define benefit profiles and the benefits map, measure baselines and targets, plan transitions and record whether operational improvement was realised. |
| `C-22` | `measurement_data` | `BS-22` | `BF-14` | Hold the canonical data entity catalogue, ownership matrix, classification, retention, lineage, master-data identity and quality rules as one governed Phase-C model. |
| `C-23` | `measurement_data` | `BS-23` | `BF-12` | Runs a field-neutral research capability — protocol, corpus, evidence, appraisal, synthesis, publication — as conveyor rows, actions and profiles. |
| `C-24` | `organisation_governance` | `BS-24` | `BF-07` | Runs a staffing case from role research through candidate review to an approved hire and seat binding under the HR desk authority boundary. |

The entries trace each capability to its realizing business service and function from
`BUSINESS-ARCHITECTURE.md` §4, §6 and §7; every entry's full field set (including model element
`c-xx`, value streams, stages, owner role and `source`) is carried in `ADM-PHASE-ARTEFACTS.json`
`phase_b.artefacts[0].entries`. `C-11`, `C-23` and `C-24` are active entries; no target or edge is invented.

### 10.2 Business-layer view bindings (prepared, optional)

**Artefact bindings.** The seeded optional `b`/`hld` diagram types `business_footprint`,
`functional_decomposition` and `value_stream_stages` are recorded from the existing authored
CONVEYOR-STRATEGY bindings and all five bound model views (the package binding entries stay
**draft — prepared package content**; the model is published live 2026-12-29, revision seq 4;
`ADM-B-GAP-03` closed 2026-12-22, `ADM-B-GAP-04` closed 2026-12-29).
Sources: `docs/architecture/conveyor-strategy/manifest.json`; `docs/architecture/conveyor-strategy/README.md`;
`docs/architecture/conveyor-strategy/models/business_hld.archimate.json`;
`docs/conveyor-strategy-architecture-2026-12-19/05-model/BUSINESS-VIEWPOINTS.md` (c)–(h).

| `artifact_type_key` | View | Viewpoint | Binding | Objects / connections |
|---|---|---|---|---|
| `business_footprint` | `view-business-footprint` | Business Footprint | `docs/architecture/conveyor-strategy/artefacts/business_footprint.json` | 113 / 222 |
| `business_footprint` | `view-actor-role-process` | Business Footprint | `docs/architecture/conveyor-strategy/artefacts/actor_role_process.json` | 68 / 103 |
| `functional_decomposition` | `view-functional-decomposition` | Functional Decomposition | `docs/architecture/conveyor-strategy/artefacts/functional_decomposition.json` | 98 / 136 |
| `value_stream_stages` | `view-value-stream-process` | Value Stream | `docs/architecture/conveyor-strategy/artefacts/value_stream_stages.json` | 36 / 56 |

### 10.3 Optional Phase B notation keys (GAP — not authored)

`business_use_case` (Business Use Case Diagram) and `process_flow` (Process Flow Diagram) are
seeded optional `diagram`/`b`/`hld` non-mandatory keys. Neither has prepared content and none is
invented: Business Use Case is a UML subject outside this ArchiMate Phase B (`BUSINESS-ARCHITECTURE.md`
§12); Process Flow is partial — the process map lives in `BUSINESS-ARCHITECTURE.md` §8 and §14 and
`BUSINESS-VIEWPOINTS.md` mirrors it, but no BPMN process flow is authored (§12). Both are recorded in
`phase_b.notation` with status **GAP — optional notation key; not authored** (no entries);
`ADM-B-GAP-02` stays open — live-pending. No use-case or BPMN content is fabricated.

### 10.4 Phase B gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-B-GAP-01` | `business_capability_map` prepared content | **closed 2026-12-22**: seeded mandatory type `business_capability_map` (diagram/b/hld) and the prepared 24-entry capability map in §10.1 and `phase_b.artefacts[0]` over the 24 active capabilities `C-01…C-24` (`C-11` opened with M3 on 2026-12-27, `C-23` Research, `C-24` HR staffing), sourced from `BUSINESS-ARCHITECTURE.md` §4, §6, §7, `BUSINESS-VIEWPOINTS.md` (a) and the DRAFT CONVEYOR-STRATEGY model (173 elements / 336 relationships / 5 views); prepared package content only, no live artefact row claimed | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` §4, §6, §7; `docs/conveyor-strategy-architecture-2026-12-19/05-model/BUSINESS-VIEWPOINTS.md`; `docs/architecture/conveyor-strategy/models/business_hld.archimate.json`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-B-GAP-02` | Optional Phase B notation keys `business_use_case` and `process_flow` prepared content | **open — live-pending** (optional, not authored): both keys are seeded diagram/b/hld non-mandatory types; no prepared use-case or BPMN process-flow content exists and none is invented — Business Use Case is a UML subject outside this ArchiMate Phase B and Process Flow has only the Mermaid process map (`BUSINESS-ARCHITECTURE.md` §8, §12, §14; `BUSINESS-VIEWPOINTS.md`); authoring either optional key is an owner decision; no live row or prepared content is claimed | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` §8, §12, §14; `docs/conveyor-strategy-architecture-2026-12-19/05-model/BUSINESS-VIEWPOINTS.md`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-B-GAP-03` | Business-layer view bindings `business_footprint`, `functional_decomposition` and `value_stream_stages` | **closed 2026-12-22**: recorded from the existing authored DRAFT CONVEYOR-STRATEGY bindings `artefacts/business_footprint.json` (`view-business-footprint`) and `artefacts/actor_role_process.json` (`view-actor-role-process`, bound as `business_footprint`), `artefacts/functional_decomposition.json` (`view-functional-decomposition`) and `artefacts/value_stream_stages.json` (`view-value-stream-process`); migration 0282 creates the three `artifact_type` rows and all five model views are bound; prepared package content only, no live row, publish or approval claimed | `docs/architecture/conveyor-strategy/manifest.json`; `docs/architecture/conveyor-strategy/README.md`; `docs/architecture/conveyor-strategy/artefacts/`; `migrations/0282_phase_b_business_artifact_types.sql` |
| `ADM-B-GAP-04` | Live Phase B artefact rows, published Business-layer model and Board approval | **closed 2026-12-29 — live-executed**: at session 30 the 4 Phase B artefact rows (`business_capability_map`, `business_footprint`, `functional_decomposition`, `value_stream_stages`) were created and approved by a distinct human approver and an Architecture Board decision, and read back approved; the CONVEYOR-STRATEGY business model `01a2ab48-538a-7352-9853-81191838d917` (173 elements / 336 relationships / 5 views, 24 active capabilities) is synced to the committed graph and **published** on 2026-12-29 — model version 8, head_revision 4, published_revision_id `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes (the session-30 422 refusal over the then 262,144-byte `revision.content` cap was resolved by the 512 KiB cap; the 2026-12-26 seq 1 revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab` is superseded). The Architecture Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` approved the published revision (subject_kind model, decided by rule via delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`), and the validation run `01a2c1d3-44d5-780f-b3c9-a054e94890e1` is `ok` with findings `[]` and the same content_hash Requester and decider identities (live read-back 2026-12-29): the board approval was requested_by and decided by the same identity `01a1cf1e-09dd-7580-99cc-de395f3e86cc` by rule under delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` — not an independent approval; independence rests only on the delegation document `01a2757d` (`documents.publish` gate `01a2757d-f10c-78ad-8f1e-9844331f94cd`: requested `01a1cf1e`, approved human `01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the validation run was requested by actor `01a1cf1e` and executed by the ruleset `conveyor-archimate-3.2-v1` v2 (no human validator). | `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3111/readback-FINAL.txt`; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3111/62-readback-models_get-FINAL.out.txt`; `docs/architecture/conveyor-strategy/README.md`; `docs/architecture/conveyor-strategy/models/business_hld.archimate.json`; `migrations/0054_architecture.sql` |
