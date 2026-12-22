# DRAFT — ADM phase coverage content: Phase D, Phase E, Phase F, Phase G, Phase H and Phase A (authored #3157)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3157 ·
**Status:** **DRAFT package content, authored 2026-12-21 (Phases D, E, H, A) and expanded 2026-12-22
(session 20; Phases F, G)** — closes the ADM phase coverage gaps recorded in
`ARCHITECTURE-VISION.md` §8 (Phases A, D, E, F, G, H). This is **not a published
`architecture_artifact`** and **not a live contract**: no `content_hash`, no `model_id`, no
`view_id`, no `graph_hash`, no `render_sha256`, no database row, no approval row, no new table, no
new migration, no new `artifact_type` row and no live `models.*` / `architecture.artifacts_*` /
`architecture.contracts_*` call. Every prepared item is **live-pending**; approval is an owner or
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
catalogue and matrix entries, the COA reconciliation rows, the change triggers, and the prepared
contracts and artefacts. `05-model/check_adm_phases.py` validates both files offline
(`python3 -I 05-model/check_adm_phases.py`).

**Model counts.** `05-model/conveyor-target.archimate.json` is **143 elements / 263 relationships / 4 views**
(DRAFT; 24 `realization` edges added 2026-12-22 session 19 for the COA realization pass §2.3;
no element added by #3157). The Phase D technology architecture model is a separate project
(`CONVEYOR-TECHNOLOGY`, `docs/architecture/conveyor-technology/`, §1.4, 37 elements / 17
relationships / 3 views, added 2026-12-22 session 19).

**Sources.** `00-decisions/02-capability-catalogue-decision.md` §4B (ADM cycle) and §6 (prior CU
crosswalk); `00-decisions/03-data-architecture-evolution.md` §3.1, §3.3, §4.1; `01-prior/02-strategy-motivation-analysis.md`
§3.1, §3.6, §3.7, §3.11, §4, §5, §7; `01-prior/01-strategy-motivation-report-plan.md` §7;
`docs/plans/architecture/preliminary/governance-baseline.md` §1–§7;
`docs/plans/T9-architecture-capability.md` §4.3–§4.4; `docs/SPEC_V2.md` §8.1, §10.1, §10.2, §10.6;
`03-sources/01-deck-togaf-adm-non-agentic.md` Slides 5, 6, 7, 15, 16, 40; repository files named
per row; `crates/store/src/architecture.rs` (`seed_standard_tx`, the seeded artefact standard);
`migrations/0054_architecture.sql` (the four contract kinds); `00-decisions/03-data-architecture-evolution.md`
§6–§7; `UNITS.md`; `docs/plans/architecture/plateau-plan.md` §1–§5;
`docs/evidence/architecture-buildout/phase-g-compliance-coverage/` (the #3185 prepared evidence
pack); `migrations/0241_waiver_review_calendar.sql`; `migrations/0244_waiver_review_calendar_tenant_fk.sql`;
`crates/domain/src/architecture.rs` (`COMPLIANCE_LEVELS`); `crates/actions/src/architecture.rs`;
`crates/store/src/migrate.rs`; `migrations/README.md`.

## 0. Authored artefacts — counts

| Part | Scenario | Authored content | Counts |
|---|---|---|---|
| 1 — Phase D, Technology Architecture | `ADMC.1` | Technology baseline (§1.1), technology target (§1.2), populated `technology_standards` catalogue artefact (§1.3), the `CONVEYOR-TECHNOLOGY` model and three views (§1.4), the `technology_portfolio` catalog (§1.5) and the `application_technology_matrix` / `system_technology_matrix` matrices (§1.6–§1.7) | 18 baseline items; 12 target items; 20 `technology_standards` entries; 37 model elements / 17 relationships / 3 views; 30 `technology_portfolio` entries; 17 application and 13 system matrix entries; 4 gaps: `ADM-D-GAP-01…03` closed (`ADM-D-GAP-01/02` by migration 0246, `ADM-D-GAP-03` by the model 2026-12-22), `ADM-D-GAP-04` open (live-pending) |
| 2 — Phase E, Opportunities and Solutions | `ADMC.2` | COA-N reconciliation (§2.1), populated `gap_analysis` matrix (§2.2), `candidate_solutions` catalogue (§2.3), `project_context_diagram` (§2.5) and `benefits_diagram` (§2.6) | 6 COA-N rows (0 mapped to a canonical COA, 6 CLOSED dispositions); `gap_analysis` 12 entries `G-01…G-12`; `candidate_solutions` 7 entries `COA-01…COA-07` with 24 realization edges; `project_context_diagram` 14 entries; `benefits_diagram` 14 entries; 9 gaps `ADM-E-GAP-01…ADM-E-GAP-09` (E-01…08 closed, E-09 live-pending) |
| 3 — Phase H and Phase A | `ADMC.3` | Change triggers, change unit `CHG-01` and artefacts, prepared `request_for_architecture` contract and the Lean Canvas (§3); prepared Statement of Architecture Work, populated `stakeholder_map`, `requirements_catalog`, `driver_goal_objective` and `solution_concept` (§4) | 7 change triggers; 1 change unit `CHG-01`; 2 change artefacts; 1 `request_for_architecture` contract (prepared, live-pending); 9 Lean Canvas blocks (7 sourced, 2 GAP); 1 Statement of Architecture Work (prepared, live-pending approval); `stakeholder_map` 8 entries (11 authored edges); `requirements_catalog` 22 entries (14 typed RQ + 8 CON); `driver_goal_objective` 12 entries; `solution_concept` 8 entries; 4 Phase H gaps `ADM-H-GAP-01…ADM-H-GAP-04` (H-03 closed); 7 Phase A gaps `ADM-A-GAP-01…ADM-A-GAP-07` (A-02…05, 07 closed) |
| 4 — Phase F, Migration Planning | `ADMC.4` | Prepared `implementation_migration_plan` catalogue (§6): evolution phases 0–4, waves 1–4, measured migration files and plateau roadmap; measured migration ledger at HEAD `b6d109b07c` | 26 entries (`IMP-00…IMP-04` 5; `WAVE-1…WAVE-4` 4; `MIG-01…MIG-08` 8; `PL-01…PL-09` 9); highest committed migration `0246_phase_d_technology_artifact_types.sql` (vector ends 246); 4 gaps `ADM-F-GAP-01…ADM-F-GAP-04` (F-01/02 closed, F-03/04 live-pending) |
| 5 — Phase G, Implementation Governance | `ADMC.4` | Prepared `compliance_review` catalogue (§7): six compliance levels, review/waiver/PDCA review calendar, Phase-G gate refusals, adopted governance baseline, prepared #3185 coverage acts and contract chain | 13 entries `CR-01…CR-13`; 7 gaps `ADM-G-GAP-01…ADM-G-GAP-07` (G-01…04 closed, G-05…07 live-pending, incl. G-07 live coverage 100 of 153) |

**Remaining gaps:** 35 recorded GAP rows across the six phases, **23 closed and 12 open — live-pending**. Closed: `ADM-D-GAP-01…02` by migration 0246; 21 rows by authored content on 2026-12-22 — `ADM-D-GAP-03` by the `CONVEYOR-TECHNOLOGY` model, `ADM-E-GAP-01…06` by the CLOSED COA-N dispositions, `ADM-E-GAP-07` by 24 realization edges, `ADM-E-GAP-08` by the two Phase E artefacts, `ADM-H-GAP-03` by the Lean Canvas, `ADM-A-GAP-02` by 11 stakeholder edges, `ADM-A-GAP-03` by the RQ types, `ADM-A-GAP-04` by 8 constraint edges, `ADM-A-GAP-05` by the RQ chain edges, `ADM-A-GAP-07` by the `driver_goal_objective` and `solution_concept` artefacts, `ADM-F-GAP-01` by the `implementation_migration_plan` catalogue, `ADM-F-GAP-02` by the measured migration ledger, and `ADM-G-GAP-01…04` by the `compliance_review` catalogue, mechanics, gate refusals/governance baseline and the prepared #3185 acts. Live-pending (12): `ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-H-GAP-01`, `ADM-H-GAP-02`, `ADM-H-GAP-04`, `ADM-A-GAP-01`, `ADM-A-GAP-06`, `ADM-F-GAP-03`, `ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`. No target, COA mapping, edge, type, Lean Canvas cell, migration id, compliance level, live review or approval is invented.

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

**Seeded standard `[S]`.** The seeded `artifact_type` standard carries `technology_standards` — Technology Standards Catalog, `catalog`, phase `d`, plateau `hld`, mandatory (`crates/store/src/architecture.rs` `seed_standard_tx`). On 2026-12-22 (session 18) migration `0246_phase_d_technology_artifact_types.sql` and `seed_standard_tx` added the other six Phase D types named by `SPEC_V2.md` §8.1, all non-mandatory at `d`/`hld`: `technology_portfolio` (catalog), `application_technology_matrix` and `system_technology_matrix` (matrices), and `platform_decomposition`, `processing` and `environments_locations` (diagrams — the TOGAF standard's "Environments and Locations" is one diagram; the earlier "four diagrams" count is corrected to three). `ADM-D-GAP-01` and `ADM-D-GAP-02` are therefore closed; the seeded rows are standard rows, not authored artefacts, so no live artefact row is claimed.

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
| TECH-B-11 | `system_software` | Rust 1.100.0 toolchain on Debian 12 slim | Rust 1.100.0 (edition 2024; rustfmt, clippy) on `mirror.gcr.io/library/debian:12-slim` pinned by digest; `ARG RUST_TOOLCHAIN=1.100.0` | `rust-toolchain.toml`; `Cargo.toml`; `Dockerfile` |
| TECH-B-12 | `technology_service` | MCP surface `/mcp` | `rmcp 3.9.0` streamable HTTP server/client; agent platform acts as an MCP consumer; licence bearer; MCP tasks | `Cargo.toml`; `docs/SPEC_V2.md` §0.3, §10.2 |
| TECH-B-13 | `artifact` | Leptos web UI bundle (`apps/web`) | `conveyor-web`, Leptos `0.9.0-rc1` csr/WASM; `cargo-leptos 0.3.11`; `wasm-bindgen 0.2.130`; binaryen `version_123`; static site at `/out/site` | `docs/decisions/0001-ui-stack.md`; `apps/web/Cargo.toml`; `Cargo.toml`; `Dockerfile` |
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
| TECH-T-01 | `system_software` | One Postgres record database, one schema | the only system of record; one service = one database = one database user (CON-07); no new table; landed on the lane: C-U1 `0240_capability_domain_vocabulary.sql` and C-U2 `0233_trace_link_meta.sql` (trace meta column, R-17), both expand-only; C-U4 join anchors proposed, renumbered at pickup (not landed); DU4 drop `business_capability` not landed | `00-decisions/03-data-architecture-evolution.md` §1, §4; `ARCHITECTURE-VISION.md` §7; `migrations/0240_capability_domain_vocabulary.sql`; `migrations/0233_trace_link_meta.sql` |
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
| TECH-T-12 | `artifact` | Technology standards catalogue (Phase D, HLD) | this `technology_standards` artefact is the applied standard set for build and runtime (Rust 1.100.0, PostgreSQL 19, PgBouncer, Redis, MinIO, Leptos, Bevy, rmcp, Debian 12 slim, port 8930) | `05-model/ADM-PHASES.md` §1; `crates/store/src/architecture.rs` `seed_standard_tx` |

### 1.3 `technology_standards` catalogue artefact (populated) `[S]`

**Artefact binding.** `artifact_type_key: technology_standards` · `artifact_kind: catalog` ·
`phase_code: d` · `plateau: hld` · status **draft — prepared package content** (no live row, no
approval, no `content_hash`). Because `technology_standards` is a catalog, `axis_b` is empty on
every entry and the category lives in the entry value.

| Entry | Category | Standard | Applied value | Source |
|---|---|---|---|---|
| TS-01 | language-toolchain | Rust toolchain pinned 1.100.0 | channel 1.100.0; edition 2024; workspace `rust-version` 1.100.0; components rustfmt, clippy | `rust-toolchain.toml`; `Cargo.toml`; `Dockerfile` |
| TS-02 | server-runtime | Axum on Tokio | `axum 0.8.9`; `tokio 1.53.3`; `tower 0.5`; `tower-http 0.7.1`; single binary `conveyor` | `Cargo.toml`; `apps/server/Cargo.toml` |
| TS-03 | database | PostgreSQL 19 with pgvector and sqlx 0.9.0 | `pgvector/pgvector:0.8.7-pg19`; `sqlx 0.9.0` (runtime-tokio, tls-rustls, postgres, migrate, macros, json, uuid, chrono, rust_decimal); `sqlx::migrate!` | `compose.yaml`; `Cargo.toml`; `migrations/README.md` |
| TS-04 | pooling | PgBouncer v1.26.1-p0 transaction pooling | `edoburu/pgbouncer:v1.26.1-p0`; transaction mode; SCRAM; reset query per release | `compose.yaml`; `docs/SPEC.md` 5.9 Deployment |
| TS-05 | event-bus | Redis 8.10.1-alpine nudge bus | `library/redis:8.10.1-alpine`; no persistence; Postgres is the only system of record | `compose.yaml`; `docs/SPEC_V2.md` §10.6 |
| TS-06 | object-storage | MinIO S3 API | tenant-prefixed keys, server-side encryption, content hash, size cap; storage adapter only | `docs/SPEC_V2.md` §10.1, §10.2, §11.10 |
| TS-07 | web-ui | Leptos CSR/WASM (`apps/web`) | `leptos 0.9.0-rc1` (csr); `leptos_router 0.9.0-rc1`; `wasm-bindgen 0.2.130`; `cargo-leptos 0.3.11`; `wasm-bindgen-cli 0.2.130`; binaryen `version_123` | `docs/decisions/0001-ui-stack.md`; `Cargo.toml`; `apps/web/Cargo.toml`; `Dockerfile` |
| TS-08 | game-ui | Bevy-only game UI; `bevy_ecs =0.20.1` | Bevy-only game UI (ADR 0027); normal web UI stays Leptos; `bevy_ecs =0.20.1` in `crates/walk-world` built to wasm32; `apps/walk` static sub-site at `/walk/` | `docs/decisions/0027-bevy-game-ui.md`; `docs/decisions/0021-gemba-walk-client.md`; `crates/walk-world/Cargo.toml`; `Dockerfile` |
| TS-09 | mcp | rmcp 3.9.0 streamable HTTP | `rmcp 3.9.0` server/client; surface `/mcp`; agent platform is an MCP consumer | `Cargo.toml`; `docs/SPEC_V2.md` §0.3, §10.2 |
| TS-10 | api-schema | utoipa and schemars ActionSpec projection | `utoipa 6.0.0`; `utoipa-axum 0.3.0`; `schemars 1.2.3`; `inventory 0.3.25`; `sha2 0.11.1` | `Cargo.toml`; `docs/SPEC_V2.md` §10.4 |
| TS-11 | tls-crypto | rustls with aws-lc-rs | `tokio-rustls 0.26.6` (aws_lc_rs); `reqwest 0.13.5` (rustls); sqlx tls-rustls; webpki-roots deliberately absent | `Cargo.toml`; `Dockerfile` |
| TS-12 | auth-tokens | jsonwebtoken 12.0.0 (aws_lc_rs) | `jsonwebtoken 12.0.0`; auth-code + PKCE S256; access token in memory | `Cargo.toml`; `docs/decisions/0001-ui-stack.md` |
| TS-13 | markdown-publish | pulldown-cmark 0.13.6 | one publish-time Markdown to HTML renderer; raw HTML neutralised | `Cargo.toml` |
| TS-14 | observability | tracing and metrics | `tracing 0.1.44`; `tracing-subscriber 0.3.23`; `metrics 0.25.1`; `metrics-exporter-prometheus 0.19.0` | `Cargo.toml` |
| TS-15 | serialization-config | serde, serde_json, serde-saphyr, toml | `serde 1.0.229`; `serde_json 1.0.157`; `serde-saphyr =3.0.0`; `toml 1.2.1`; `include_dir 0.7.4` | `Cargo.toml` |
| TS-16 | identifiers-math-time | uuid, chrono, rust_decimal, statrs | `uuid 1.28.0` (v7, v5); `chrono 0.4.45`; `rust_decimal 1.43.0`; `statrs 0.19.1` | `Cargo.toml` |
| TS-17 | container-runtime | Debian 12 slim multi-stage image on port 8930 | base `mirror.gcr.io/library/debian:12-slim` pinned by digest; one image serves API + static web + walk wasm; port 8930 | `Dockerfile`; `docs/SPEC_V2.md` §10.6; `compose.yaml` |
| TS-18 | migrations | `sqlx::migrate!` embedded migrations; expand/contract mandatory | migrations embedded at compile time; applied files never edited; ledger check | `migrations/README.md`; `scripts/check-migration-ledger.py`; `Dockerfile` |
| TS-19 | archimate-profile | `conveyor-archimate-3.2-v1` | 61 element kinds / 11 relationship kinds; the ArchiMate 3.2 registry relationship matrix (11,443 allowed triples; ruleset version 2); profile-scoped legality only; constraints in the package model are `requirement` with `meta.type='constraint'`; stages are `value_stream` elements `meta.key='st-xx'` | `crates/domain/src/profile/archimate.rs`; `05-model/check_model.py` |
| TS-20 | ci-gate | `preflight.yml` compile/lint verdict; no local Rust compilation | GitHub-hosted `.github/workflows/preflight.yml`; local static gate `scripts/ci/early-gate.sh`; CON-08 | `.github/workflows/preflight.yml`; `scripts/ci/early-gate.sh`; `01-prior/02-strategy-motivation-analysis.md` §3.7 |

### 1.4 Technology architecture model `[N]`

**Model binding.** `project_key: CONVEYOR-TECHNOLOGY` · `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`
· `phase_code: d` · `plateau: hld` · status **DRAFT offline model** (no `models.validate`, `models.publish`
or `models.render`; no live `content_hash`). Authored 2026-12-22 (session 19) to close `ADM-D-GAP-03`;
`scripts/model-artefacts.py --check --project CONVEYOR-TECHNOLOGY` exits 0.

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
`docs/architecture/conveyor-technology/manifest.json`). The model publishes nothing: prepared
package content, live-pending. The Motivation/Strategy model `conveyor-target.archimate.json` is
143 elements / 263 relationships / 4 views).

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
| `TECH-B-10` | `TECH-B-11` | built with | Rust 1.100.0 on Debian 12 slim; one image serves API + static web + walk wasm |
| `TECH-B-10` | `TECH-B-12` | exposes | MCP surface `/mcp`; rmcp 3.9.0 streamable HTTP server/client |
| `TECH-B-10` | `TECH-B-16` | hosts | in-process tool broker; no sidecar, no new port |
| `TECH-B-10` | `TECH-B-18` | applies | `sqlx::migrate!` embeds migrations/; an applied migration is never edited |
| `TECH-B-13` | `TECH-B-01` | served by | static site copied to `/out/site`; the static web bundle is served by the same image |
| `TECH-B-13` | `TECH-B-11` | built with | Leptos 0.9.0-rc1 csr/WASM; cargo-leptos 0.3.11; wasm-bindgen 0.2.130 |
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
| `ADM-D-GAP-01` | Technology Portfolio catalog | **closed 2026-12-22**: `technology_portfolio` is a seeded `artifact_type` row (migration 0246, catalog/d/hld, non-mandatory); no authored artefact row yet (prepared only) | `docs/SPEC_V2.md` §8.1; `migrations/0246_phase_d_technology_artifact_types.sql`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-D-GAP-02` | Application/Technology and System/Technology matrices; Platform Decomposition, Processing, Environments and Locations diagrams | **closed 2026-12-22**: `application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing` and `environments_locations` are seeded `artifact_type` rows (migration 0246, d/hld, non-mandatory); no authored artefact row yet (prepared only) | `docs/SPEC_V2.md` §8.1; `migrations/0246_phase_d_technology_artifact_types.sql`; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-D-GAP-03` | Technology-layer model elements | **closed 2026-12-22 (session 19)**: the Phase D Technology Architecture model is authored as the `CONVEYOR-TECHNOLOGY` project (`docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; 37 elements — the 18 baseline items `TECH-B-01…TECH-B-18`, the 12 target items `TECH-T-01…TECH-T-12` and the processing/location elements derived from them — 17 matrix-legal relationships and the three Phase D views, §1.4); the DRAFT Motivation/Strategy model is 143 elements / 263 relationships / 4 views; offline draft, no live publish | `docs/architecture/conveyor-technology/manifest.json`; `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; `05-model/ADM-PHASES.md`; `crates/domain/src/profile/archimate.rs` |
| `ADM-D-GAP-04` | Live `technology_standards` artefact row and Board approval | **open — live-pending**: no live `technology_standards` or other Phase D artefact row and no Architecture Board approval are recorded (the same holds for `technology_portfolio`, the two matrices and the three diagram views); prepared package content only, and the DRAFT `CONVEYOR-TECHNOLOGY` model publishes nothing. The standard's common metadata (owner, reviewer, review date, version, published document) is resolved only when the rows are created through `architecture.artifacts_create` and approved by the Board | `migrations/0054_architecture.sql`; `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2 |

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
| G-09 | C-U0 / C-U1 (capability catalogue) | capability catalogue drift (static 17-capability model; 0187 merge vs D79/§8.2) -> one capability definition, two usages; C-U0 reconciles docs and re-points; C-U1 domain vocabulary (migration `0240_capability_domain_vocabulary.sql` present on the lane) | DECIDED — C-U1 migration present; C-U0 pending |
| G-10 | C-U9 / C-U6 (programme model) | model layer underused for the programme's own strategy -> C-U9 publishes the programme model core; C-U6 binds and mirrors; the package drafts `conveyor-target.archimate.json` (143 elements, 263 relationships, 4 views, DRAFT) | DECIDED — draft authored; live publish pending |
| G-11 | C-U4 (join anchors, proposed) | tenant/product-application subject identity unmodelled -> C-U4 join anchors (proposed; renumbered at pickup — not landed at head) add nullable programme/portfolio/project anchors with tenant-composite FKs on `strategy_set` and `campaign` | DECIDED — delivery pending |
| G-12 | build product (`coverage.json`) | `docs/design/data/coverage.json` not tracked -> gitignored build product (`.gitignore` `docs/design/data/*`), built and checked by `scripts/build-coverage.py --check`; not a missing file or gap | RESOLVED — package explanation |

Sources for every row are the corresponding `01-prior/02` §5 entry plus the decision/unit record
named in the disposition (`00-decisions/02` §6–§7, `00-decisions/03` §3–§4, `UNITS.md`,
`DECISION-REGISTER.md` §1a, `migrations/0240_capability_domain_vocabulary.sql`, `.gitignore`,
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
| `ADM-E-GAP-09` | Live artefact rows and Board approval | no live `gap_analysis` / `candidate_solutions` row or approval is recorded; prepared package content only | `migrations/0054_architecture.sql`; `preliminary-phase-assessment.md` §2 |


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
| `C-U1` | Domain vocabulary 9→7 and DB-truth 21-capability catalogue (`0240_capability_domain_vocabulary.sql`) | Programme governance seats; delivery teams and agent sessions | `capabilities.portfolio`, capability actions | capability rows; PostgreSQL 19 record database |
| `C-U2` | Trace bridge `trace_link` END_TYPES 10→18 and trace meta column (`0233_trace_link_meta.sql`) | Programme governance seats; delivery teams and agent sessions | `trace_links.create/list/view` | `trace_link` rows; PostgreSQL 19 record database |
| `C-U3` | Model-backed ADM artefacts, phase-gate staleness and Board `subject_kind='model'` | Architecture Board; programme governance seats | `architecture.artifacts_*`, `architecture.board_decide` | `architecture_artifact` rows; PostgreSQL 19 record database |
| `C-U0` | Capability definition reconciliation docs, SPEC §8.2/D79 and framework map re-point | Programme governance seats; Architecture Board | capability definitions in SPEC §8.2 | `docs/SPEC_V2.md`; `seed/output-standard.json` (docs/governance) |
| `P-U2` | `AP-##` namespace/ID migration + `check-principles` lint | Programme governance seats | `check-principles` lint | principle identifiers `AP-##` (v5 catalogue); docs/model/code |
| `C-U9` | Publish programme Motivation/Strategy model core | Architecture Board; programme governance seats | `models.validate/publish/render`, `models.traceability` | model element/relationship/view rows; PostgreSQL 19 record database |
| `C-U4` | Join anchors (`0242_strategy_architecture_join.sql`) + strict `campaign.create` + `campaign.get\|list` | Programme governance seats; marketing/sales staff and product-application audiences | `campaign.create`, `campaign.get\|list` | `strategy_set`, `campaign`, `lead` anchor columns; PostgreSQL 19 record database |
| `C-U5` | `benefits.trace` read incl. `benefit_link` text-ref resolution | BCM; programme governance seats | `benefits.trace` | `benefit_link`, `benefit_profile` rows; PostgreSQL 19 record database |
| `C-U7` | `strategy-architect` skill + viewpoints + allowlist tests | Architecture Board; delivery teams and agent sessions | skill allowlists; `models.*` viewpoint edges | strategy viewpoint keys; skill/docs |
| `C-U8` | Console Motivation & Strategy tab + benefit rail + Playwright | Programme governance seats; marketing/sales staff and product-application audiences | `apps/web` `/design/adm` tab | benefit rail and strategy views; Leptos 0.9.0-rc1 csr/WASM bundle (port 8930) |
| `P-U3` | Derivation/realization refresh, phase-gate refusal, evidence truth | Architecture Board; programme governance seats | `architecture.phases_advance` refusal; derivation checks | derivation and realization entries; docs/code |
| `C-U6` | Bind published model to campaigns/benefits/strategy sets with live authoring, mirror and binding check | Programme governance seats; delivery teams and agent sessions | `models.traceability` bindings; mirror check | bindings and mirror `content_hash`; PostgreSQL 19 record database |
| `DU4` | Contract migration drop `business_capability` (`0245_drop_business_capability.sql`) | Programme governance seats; delivery teams and agent sessions | migrations contract step | `business_capability` dropped; PostgreSQL 19 record database |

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
| CT-07 | An approved change is developed by the Architecture Board into a solution architecture and submitted to the Design Board before implementation | Design Board (`governance_body` kind `design_board` — prepared, not live) reviews the `request_for_architecture` and `delivery_contract` | `governance-baseline.md` §2; Deck 1 Slide 11, Slide 16 |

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

### 3.3 Request for Architecture Work — prepared contract (prepared — live-pending)

**Contract binding.** `kind: request_for_architecture` · `phase_code: h` · status **draft
(prepared — not live, not approved)**. The contract kind exists in
`migrations/0054_architecture.sql` (`architecture_contract.kind` CHECK includes
`request_for_architecture`) and the live profile maps phase `h` to `request_for_architecture`
(`governance-baseline.md` §5).

| Field | Content | Source |
|---|---|---|
| Title | Request for Architecture Work — compliance-review coverage gap (G-07) | Derived from G-07 |
| Business request | Request for Architecture Work for the recorded gap: 100 of 151 live `architecture_contract` rows carry no recorded compliance review (measured 2026-12-16); opens further architecture work when the current architecture no longer meets its purpose | `01-prior/02` §5 G-07; `docs/plans/T9-architecture-capability.md` §4.4; Deck 1 Slide 15 |
| Driver | G-07; PT-2 | `01-prior/02` §5; `UNITS.md` §3 |
| Scope | the 100 live `architecture_contract` rows without a compliance review; review via `architecture.reviews_record` with one compliance level per contract | `governance-baseline.md` §3 |
| Lean Canvas | **authored 2026-12-22 (session 19)** — nine blocks in §3.4: seven sourced, `revenue_streams` and `cost_structure` explicit GAP (no source states them) | Deck 1 Slide 16; §3.4; `ADM-H-GAP-03` closed |
| Reviewer | Design Board — **prepared, live-pending** (`governance-baseline.md` §2; `design-board-charter.md`; no Design Board row is recorded) | `governance-baseline.md` §2; `03-sources/01-deck-togaf-adm-non-agentic.md` Slide 16 |
| Chain | `request_for_architecture -> statement_of_architecture_work -> delivery_contract -> statement_of_intent` (approved-contract trace chain) | `governance-baseline.md` §5; `docs/plans/T9-architecture-capability.md` §4.3 |

**Approval: prepared — live-pending.** Review belongs to the Design Board (prepared, live-pending);
no approval row, `approved_by` or `approved_at` is claimed.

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
| Key metrics | Benefit profiles measured against frozen baselines (GO-04); 21 active capabilities; `benefits.trace` full path or `unlinked`; measured configuration change (CMMI-5 loop, GO-06); KPI-01…KPI-07 with targets GAP | `KPI-HEATMAP-VIEW.md`; `ARCHITECTURE-VISION.md` §10; `SPEC_V2.md` §8.3 |
| Unfair advantage | The conveyor develops and operates itself under the same gates it imposes on any work (GO-05); one governed tool boundary (GO-07, single MCP boundary) | `SPEC_V2.md` §2; `05-model/conveyor-target.archimate.json` |
| Revenue streams | **GAP** — no package or repository source states a revenue model, pricing or revenue stream | no source states it |
| Cost structure | **GAP** — no source states a cost model; no IT cost per capability exists in any source (`KPI-GAP-03`) | `KPI-HEATMAP-VIEW.md`; no source states it |

### 3.5 Phase H gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-H-GAP-01` | live Phase-H change outcome | the phase-H review verdict, `project_register_item(kind='change')` row or kata candidate is an owner/Board act; CHG-01 is prepared only | `docs/plans/T9-architecture-capability.md` §4.4; `governance-baseline.md` §1 |
| `ADM-H-GAP-02` | Request for Architecture Work live/approved; Design Board row | not requested, approved or live; the Design Board charter is prepared, live-pending | `governance-baseline.md` §2, §5; `design-board-charter.md` |
| `ADM-H-GAP-03` | Lean Canvas content | **closed 2026-12-22 (session 19)**: the nine-block Lean Canvas is authored in §3.4 and `phase_h.lean_canvas` — problem, customer_segments, unique_value_proposition, solution, channels, key_metrics and unfair_advantage each cite a source; `revenue_streams` and `cost_structure` stay explicit GAP (no source states them) | Deck 1 Slide 16; §3.4 |
| `ADM-H-GAP-04` | live `architecture_change_request` / `architecture_requirement` artefact rows and approval | prepared package content only | `migrations/0054_architecture.sql`; `preliminary-phase-assessment.md` §2 |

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

### 4.1 Statement of Architecture Work — prepared, live-pending approval

**Contract binding.** `kind: statement_of_architecture_work` · `phase_code: a` · status **draft
(prepared — live-pending approval; not live)**. The contract kind exists in
`migrations/0054_architecture.sql`; the live profile maps phase `a` to
`statement_of_architecture_work` (`governance-baseline.md` §5). **Approval is an owner/Architecture
Board act**: `architecture.contracts_request -> architecture.board_decide ->
architecture.contracts_approve` by a distinct approver (never the requester; `T9` §4.3;
`governance-baseline.md` §1, §5). **No approval row, `approved_by` or `approved_at` is claimed**;
the status is prepared and the approval is live-pending.

| SoAW field | Prepared content | Source |
|---|---|---|
| Assignment | Phase-A assignment for the conveyor programme's own architecture capability: the #3100 decision package (owner-signed 2026-12-19) and the 14 canonical delivery units; records assignment, scope, responsibilities and acceptance criteria | `ARCHITECTURE-VISION.md` §1; `UNITS.md`; Deck 1 Slide 15; `docs/SPEC_V2.md` §8.1 Phase A; `docs/plans/T9-architecture-capability.md` §4.3 |
| Scope — in | principle catalogue PF-1 v5 in one fresh namespace (re-keyed by #3146) with `SPEC_V2.md` §3 projection; capability catalogue `C-01…C-22` (21 active; C-11 DEFERRED), `VS-01…VS-03` with `ST-01…ST-14`, `COA-01…COA-07`; one `models.*` Motivation/Strategy graph, typed rows bound by `trace_link` (END_TYPES 19 incl. `architecture_contract`; trace meta column added by owner decision R-17 via `0233_trace_link_meta.sql`), `architecture_artifact` deliverable layer; landed on the lane: C-U1 `0240_capability_domain_vocabulary.sql` and C-U2 `0233_trace_link_meta.sql`; C-U4 join anchors proposed, renumbered at pickup (not landed); DU4 drop `business_capability` not landed; no new tables; 14 canonical delivery units in waves 1–4 and tracks PT-1/PT-2 | `ARCHITECTURE-VISION.md` §1, §6, §7, §9; `DECISION-REGISTER.md` R-17; `crates/store/src/trace_link.rs`; `migrations/0240_capability_domain_vocabulary.sql`; `migrations/0233_trace_link_meta.sql`; `UNITS.md` |
| Scope — out | no new per-kind Motivation/Strategy tables, no second capability or value-stream store, no `architecture_artifact_entry` trace end (D-8; the trace meta column is added by owner decision R-17 via `0233_trace_link_meta.sql`), no FK rewrite of `benefit_link` text columns, no new tables at all; profile expansion limited to the owner decision Table B #7 (plateau and transition elements; #3115 added `plateau` and `implementation_event`; owner decision 2026-12-22 lifted the 29-kind deferral to 61 kinds / 11 relationships with the registry matrix), profile-scoped legality only (no full ArchiMate 3.2 certification or full TOGAF conformance claim); C-11 DEFERRED; TOGAF standard evolution out of scope | `ARCHITECTURE-VISION.md` §1, §4; `DECISION-REGISTER.md` R-17 |
| Responsibilities | Programme owner / SRO (SH-01): accountable, authorises mandate/brief/tranches, signs the decision record and adoption date; Architecture Board (SH-03): approves catalogue, contracts, compliance, waivers, reviews the SoAW in the architecture forum; programme architect (SH-04): prepares artefacts and contract, never signs its own contract; BCM (SH-02): benefit profile, measurement, realisation transition; programme governance seats (SH-04): planning/reporting and traceability; delivery teams and agent sessions (SH-05): bound implementers claiming units as issues/lanes; operations / on-call (SH-07): incident, runbook, postmortem, andon, release gate | `ARCHITECTURE-VISION.md` §2; `01-prior/02` §3.1; `governance-baseline.md` §1; Deck 1 Slide 16; `docs/plans/T9-architecture-capability.md` §4.3; `00-decisions/01-principles-authoritative.md` §3 |
| Acceptance criteria | one principle catalogue with `SPEC_V2.md` §3 projection equal to the snapshot; 21 active capability rows, 22 defined, 7 default domains, C-11 excluded; published model core (`COA-01…COA-07`, `VS-01…VS-03` + `ST-01…ST-14`, 21 active capability elements, Motivation spine) with `models.validate` 0 errors and `content_hash`; all 21 active capability rows and 3 SAFe value-stream rows bound with zero unbound and mirror hash equal to the revision; stale/unpublished binding refused; strict `campaign.create`; `benefits.trace` full path or `unlinked`; each mandatory phase artefact and contract resolves per the seeded standard and `adm_profile`, phase advance on approved artefacts and a live contract | `ARCHITECTURE-VISION.md` §10; `docs/SPEC_V2.md` §8.1; `docs/plans/T9-architecture-capability.md` §4.3 |
| Deliverables | the #3100 decision package (`ARCHITECTURE-VISION.md`, `DECISION-REGISTER.md`, `UNITS.md`, `TRACEABILITY.md`, `GLOSSARY.md`, `00-decisions/01–03`, `05-model`); PF-1 v5 snapshot `docs/architecture/principles/catalogue.v5.json`; capability rows and domains; published model core (C-U9); bindings and mirror (C-U6); ADM phase content `05-model/ADM-PHASES.md` | `ARCHITECTURE-VISION.md` §1, §4, §7, §9, §13; `05-model/README.md` |

**Approval: prepared — live-pending approval.** No live contract row, Board decision or approval
is recorded; the approval is an owner/Architecture Board act.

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
| `ADM-A-GAP-01` | SoAW approval | live-pending: no `architecture_contract` row, Board decision or approval is recorded; approval is an owner/Architecture Board act | `governance-baseline.md` §1, §5; `docs/plans/T9-architecture-capability.md` §4.3 |
| `ADM-A-GAP-02` | `stakeholder_map` edges | **closed 2026-12-22 (session 19)**: eleven `stakeholder -[influence]-> goal` edges authored into `conveyor-target.archimate.json` from the concern→view framing and the goal definitions (§4.2); the `stakeholder_map` entries name their goal pairs | `05-model/ADM-PHASES.md` §4.2; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-03` | `requirements_catalog` RQ types | **closed 2026-12-22 (session 19)**: every `RQ-01…RQ-14` typed from its definition (11 `constraint`, `RQ-07`/`RQ-09` `condition`, `RQ-13` `delta`) with a `type_basis` per entry (§4.3) | `docs/SPEC_V2.md` §8.1; `01-prior/02` §3.6, §3.7 |
| `ADM-A-GAP-04` | constraint → goal/principle edges | **closed 2026-12-22 (session 19)**: eight `influence` edges authored (`CON-01`→`AP-09`, `CON-02`→`GO-11`, `CON-03`→`AP-20`, `CON-04`→`GO-11`, `CON-05`→`AP-13`, `CON-06`→`AP-18`, `CON-07`→`AP-11`, `CON-08`→`AP-06`) from the constraint texts (§4.3) | `05-model/ADM-PHASES.md` §4.3; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-05` | requirements in no chain | **closed 2026-12-22 (session 19)**: `RQ-04`→`GO-01`, `RQ-11`→`GO-11` and `RQ-12`→`AP-14` authored (`RQ-05`→`AP-01`, `RQ-07`→`AP-07`, `RQ-08`→`AP-08`, `RQ-10`→`AP-10` already existed); all seven requirements are in a chain | `05-model/ADM-PHASES.md` §4.3; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-06` | live `stakeholder_map` / `requirements_catalog` artefact rows and Board approval | prepared package content only | `migrations/0054_architecture.sql`; `preliminary-phase-assessment.md` §2 |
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
| `SC-04` | The capability catalogue: 21 active capabilities, 3 value streams, 7 courses of action |
| `SC-05` | Governance: Architecture Board, contracts and phase gates |
| `SC-06` | Benefits: benefit profiles, baselines, transitions and benefits.trace |
| `SC-07` | Delivery: 14 canonical units in four waves |
| `SC-08` | Governed tool estate and one MCP boundary |

Descriptions and sources per entry are in `ADM-PHASE-ARTEFACTS.json`
`phase_a.artefacts[*].entries` (`solution_concept`).

---

## 5. Gap register and verification

**Gap register (35 rows):** `ADM-D-GAP-01…ADM-D-GAP-04` (§1.8), `ADM-E-GAP-01…ADM-E-GAP-09`
(§2.4), `ADM-H-GAP-01…ADM-H-GAP-04` (§3.5), `ADM-A-GAP-01…ADM-A-GAP-07` (§4.4),
`ADM-F-GAP-01…ADM-F-GAP-04` (§6.4), `ADM-G-GAP-01…ADM-G-GAP-07` (§7.6). No target, COA mapping,
edge, type, Lean Canvas cell, migration id, compliance level, live review or approval is
invented; every prepared item is live-pending.

**Closure state (35 rows):** **23 closed** — 2 by migration 0246 (`ADM-D-GAP-01/02`) and 21 by
authored content on 2026-12-22 (`ADM-D-GAP-03`, `ADM-E-GAP-01…08`, `ADM-H-GAP-03`,
`ADM-A-GAP-02…05/07`, `ADM-F-GAP-01/02`, `ADM-G-GAP-01…04`) — and **12 open — live-pending**
(`ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-H-GAP-01/02/04`, `ADM-A-GAP-01/06`, `ADM-F-GAP-03/04`,
`ADM-G-GAP-05/06/07`).

**Verification (offline, no network, no database, no cargo compile):**

```sh
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_adm_phases.py
python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.2
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.3
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4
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
refusals, adopted governance baseline, prepared #3185 acts and contract chain, and the
gap-register closure state (23 rows closed, 12 rows live-pending). `scripts/ci/tests/adm_phase_coverage.sh`
runs one scenario per `@verify` id (`ADMC.1…ADMC.4`) and includes negative fixtures proving the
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
| `MIG-02` | `0240` | `migrations/0240_capability_domain_vocabulary.sql` | C-U1 (absorbs DU2) | present; vector `(240, capability domain vocabulary)`; renumbered from 0232 then 0240; seven default domains and 9→7 remap |
| `MIG-03` | `0241` | `migrations/0241_waiver_review_calendar.sql` | conveyor#3153 | present; vector `(241, waiver review calendar)`; `architecture_review_calendar` with PDCA stages `plan | do | check | act` |
| `MIG-04` | `0242` | `migrations/0242_strategy_architecture_join.sql` | C-U4 (absorbs DU1) | present; vector `(242, strategy architecture join)`; renumbered from planned 0226 then 0239 to 0242; tenant-composite scope anchors |
| `MIG-05` | `0243` | `migrations/0243_phase_b_business_artifact_types.sql` | #3111 WP-14 BA1.3 | present; vector `(243, phase b business artifact types)`; three Phase B artifact_type rows |
| `MIG-06` | `0244` | `migrations/0244_waiver_review_calendar_tenant_fk.sql` | #3339 WFK.1–WFK.2 | present; vector `(244, waiver review calendar tenant fk)`; renumbered from planned 0240; `(tenant_id, waiver_id)` composite FK |
| `MIG-07` | `0245` | `migrations/0245_drop_business_capability.sql` | DU4 / R-15 | present; vector `(245, drop business capability)`; renumbered at pickup from planned 0228; contract, `backward_compatible=false`, not executed |
| `MIG-08` | `0246` | `migrations/0246_phase_d_technology_artifact_types.sql` | #3157 follow-up | present; vector `(246, phase d technology artifact types)`; highest committed migration at HEAD `b6d109b07c`; six Phase D artifact_type rows |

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

At the authored HEAD `b6d109b07c` (measured 2026-12-22) the committed `migrations/` tree ends at
`migrations/0246_phase_d_technology_artifact_types.sql`, and the expected vector in
`crates/store/src/migrate.rs` ends at `(246, "phase d technology artifact types")`. The highest
version is **246**; the next free id at authoring is **0247** (re-check `migrations/README.md` and
`migrate.rs` at pickup). The decisions' planned ids renumbered to real landed files: planned
`0226` (C-U4) → `migrations/0242_strategy_architecture_join.sql`, planned `0227` (C-U1) →
`migrations/0240_capability_domain_vocabulary.sql`, planned `0228` (DU4) →
`migrations/0245_drop_business_capability.sql`; the related landed files are `0233`, `0241`,
`0243`, `0244` and `0246`. `migrations/README.md`: an applied migration is never edited,
expand/contract is mandatory, and a new file moves the `migrate.rs` vector checked by
`scripts/check-migration-ledger.py --check`. The shared working tree at authoring also carries
peer-session untracked migrations above 0246 that are not in the committed `migrate.rs` vector;
they belong to other lanes, are excluded from this plan and are re-checked at pickup. No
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
| `ADM-F-GAP-02` | Migration id mapping and highest migration measurement | **closed 2026-12-22**: planned 0226/0227/0228 landed as 0242/0240/0245; committed ledger at HEAD `b6d109b07c` ends at `0246_phase_d_technology_artifact_types.sql` (vector pin 246, next free 0247 at authoring); peer untracked files above 0246 excluded and re-checked at pickup | `migrations/README.md`; `crates/store/src/migrate.rs`; `migrations/0246_phase_d_technology_artifact_types.sql` |
| `ADM-F-GAP-03` | Transition plateau typed rows | **open — live-pending**: the 7 programme and 17 tranche plateaus are documents only; 69 of 75 projects declare no plateau and no project declares SD; the live act is typed `architecture_artifact` rows through `architecture.artifacts_create` / `architecture.artifacts_approve` after the Board answers `plateau-plan.md` Q5/Q8 | `docs/plans/architecture/plateau-plan.md` §5.2 |
| `ADM-F-GAP-04` | Live `implementation_migration_plan` artefact row, Board approval and Phase-F `delivery_contract` | **open — live-pending**: no live artefact row, no `delivery_contract` row for phase `f` and no Board approval are recorded; the live acts are `architecture.artifacts_create` / `architecture.artifacts_approve` and `architecture.contracts_request` / `architecture.contracts_approve` (with `architecture.board_decide` for the delivery contract), then `architecture.phases_advance` | `migrations/0054_architecture.sql`; `docs/plans/architecture/preliminary/governance-baseline.md` §5; `crates/actions/src/architecture.rs`; `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2 |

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
| `CR-09` | PDCA review calendar: `architecture_review_calendar` (`migrations/0241_waiver_review_calendar.sql`) — `waiver_id`, `next_review_at`, `pdca_stage` CHECK `plan | do | check | act`, `cadence`, `owner_user_id`, `reviewer_user_id`, `status` `scheduled | active | completed | cancelled`; tenant-composite FK in `migrations/0244_waiver_review_calendar_tenant_fk.sql`; lifecycle: `architecture.reviews_waive` records the row at stage `plan` (scheduled) and advances to `do` (active), `architecture.waivers_renew` advances to `check` with the new reassessment date, `architecture.waivers_close` advances to `act` as completed; read by `list_review_calendar_tx`; `governance.dashboard` commitments kind `waiver_reassessment` (`governance-baseline.md` §4; `crates/store/src/architecture.rs`). |
| `CR-10` | Phase G design gate: requires a live `delivery_contract`, its one compliance review, an active unexpired waiver when the level is `non_conformant` or `irrelevant`, and a live `statement_of_intent`; refusals `architecture_contract_missing`, `architecture_review_missing`, `architecture_review_non_conformant`, `architecture_soi_missing`, `architecture_artifact_missing`, `architecture_contract_not_live`, `architecture_artifact_model_stale` (`crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs`; `crates/store/src/snapshot.rs`; `docs/plans/T9-architecture-capability.md` §4.4). |
| `CR-11` | Adopted governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md` version 2, status `adopted`, adopted 2026-12-19 (`P-BA-06`; Table B #4 and #5) — Architecture Board charter, Design Board hand-off (prepared, live-pending), six compliance categories, waiver and PDCA cycle, contract chain, governance & compliance integration; five open gaps recorded in §7. |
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
- **Review calendar** `architecture_review_calendar` (`migrations/0241_waiver_review_calendar.sql`;
  tenant-composite FK `migrations/0244_waiver_review_calendar_tenant_fk.sql`): one row per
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
the Design Board hand-off (prepared, live-pending; `docs/plans/architecture/preliminary/design-board-charter.md`),
the six compliance categories mapped to the review level, the waiver/PDCA cycle, the four-kind
contract chain (`statement_of_architecture_work` A, `delivery_contract` after F,
`statement_of_intent` G, `request_for_architecture` H) and the integration in the governance &
compliance capability (#2983). Open gaps recorded in §7: no live Design Board
`governance_body` row, no live waiver receipt (`architecture.waivers_close` and
`architecture.waivers_renew` UNPROVEN), the contract-chain trace_link and SoI gate live proof
pending (`docs/evidence/governance-baseline/soi-gate-live-proof-prepared.md`), G-07 coverage and
the governance procedures not published.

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
| `ADM-G-GAP-02` | Review, waiver and PDCA calendar mechanics | **closed 2026-12-22**: six levels (`COMPLIANCE_LEVELS` and `migrations/0054_architecture.sql` CHECK); `architecture_compliance_review`, `architecture_waiver`; `architecture_review_calendar` (0241) with tenant-composite FK (0244); PDCA stage `plan | do | check | act` wired through `reviews_waive`, `waivers_renew`, `waivers_close`; read `list_review_calendar_tx` and governance dashboard commitments | `crates/domain/src/architecture.rs`; `migrations/0054_architecture.sql`; `migrations/0241_waiver_review_calendar.sql`; `migrations/0244_waiver_review_calendar_tenant_fk.sql`; `governance-baseline.md` §3–§4; `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs` |
| `ADM-G-GAP-03` | Adopted governance baseline and Phase-G gate refusals | **closed 2026-12-22**: `governance-baseline.md` version 2 status `adopted` (2026-12-19, `P-BA-06`); refusals `architecture_soi_missing`, `architecture_review_missing`, `architecture_artifact_model_stale`, `architecture_review_non_conformant`, `architecture_contract_missing`, `architecture_artifact_missing`, `architecture_contract_not_live` recorded from code | `docs/plans/architecture/preliminary/governance-baseline.md` §1–§7; `crates/store/src/architecture.rs`; `crates/actions/src/architecture.rs`; `crates/store/src/snapshot.rs`; `docs/plans/T9-architecture-capability.md` §4.4 |
| `ADM-G-GAP-04` | Prepared #3185 coverage acts recorded | **closed 2026-12-22**: read-only measurement 2026-12-22 (153 live contracts, 175 reviews, 53 covered, 100 uncovered, 127 projects, 54 with live, 73 without, 0 waivers, 0 self-reviews), 100-row review plan, 73-project contract plan, status `prepared-live-pending`; no live write claimed | `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md`; `evidence.json`; `prepared-live-acts.md` |
| `ADM-G-GAP-05` | Live Design Board, waiver lifecycle and SoI gate live proof | **open — live-pending**: no live `design_board` `governance_body` row; no live waiver receipt (`waivers_close`/`waivers_renew` UNPROVEN); SoI gate live proof pending; governance procedures unpublished; live acts are `architecture.board_open`, the waiver cycle with read-back and the prepared SoI proof | `governance-baseline.md` §2, §4, §5, §7; `docs/evidence/governance-baseline/soi-gate-live-proof-prepared.md`; `docs/evidence/governance-baseline/waiver-pdca-live-proof-prepared.md`; `docs/plans/architecture/preliminary/design-board-charter.md` |
| `ADM-G-GAP-06` | Live `compliance_review` artefact row and approvals | **open — live-pending**: no live `compliance_review` artefact row, Board approval or live review/waiver is recorded; live acts are `architecture.artifacts_create` / `architecture.artifacts_approve`, `architecture.reviews_record` by an actor distinct from the requester, `architecture.reviews_waive` when needed and read-back via `architecture.reviews_list` / `architecture.waivers_list` | `migrations/0054_architecture.sql`; `governance-baseline.md` §3–§4, §7; `crates/actions/src/architecture.rs`; `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2 |
| `ADM-G-GAP-07` | G-07 live compliance-review coverage | **open — live-pending**: read-only measurement 2026-12-22 found 100 of 153 live contracts without a compliance review (53 with; 175 reviews; 0 waivers; 0 self-reviews) and 73 of 127 projects without a live contract; historical 2026-12-16 study 100 of 151 is superseded; prepared review-plan and project-plan live acts are unexecuted; live act is one `architecture.reviews_record` per uncovered contract by a distinct actor, or an owned waiver/superseded disposition with recorded reason; no live review is claimed | `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md`; `evidence.json`; `prepared-live-acts.md`; `governance-baseline.md` §3, §7; `ARCHITECTURE-VISION.md` §3, §8 |
