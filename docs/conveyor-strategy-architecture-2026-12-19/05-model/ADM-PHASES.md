# DRAFT — ADM phase coverage content: Phase D, Phase E, Phase H and Phase A (authored #3157)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3157 ·
**Status:** **DRAFT package content, authored 2026-12-21** — closes the ADM phase coverage gaps
recorded in `ARCHITECTURE-VISION.md` §8 (Phases A, D, E, H). This is **not a published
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

**Model unchanged.** `05-model/conveyor-target.archimate.json` stays **143 elements / 217
relationships / 4 views** (DRAFT; no element or edge added by #3157). In particular `sh-01…sh-08`
and `con-01…con-08` remain edge-less, as `TRACEABILITY.md` GAP-01/GAP-03 and
`scripts/ci/tests/out_catalogue_edges.sh OUTG.3` require. The Phase D technology architecture
model is a separate project (`CONVEYOR-TECHNOLOGY`, `docs/architecture/conveyor-technology/`,
§1.4, 37 elements / 17 relationships / 3 views, added 2026-12-22 session 19).

**Sources.** `00-decisions/02-capability-catalogue-decision.md` §4B (ADM cycle) and §6 (prior CU
crosswalk); `00-decisions/03-data-architecture-evolution.md` §3.1, §3.3, §4.1; `01-prior/02-strategy-motivation-analysis.md`
§3.1, §3.6, §3.7, §3.11, §4, §5, §7; `01-prior/01-strategy-motivation-report-plan.md` §7;
`docs/plans/architecture/preliminary/governance-baseline.md` §1–§5;
`docs/plans/T9-architecture-capability.md` §4.3–§4.4; `docs/SPEC_V2.md` §8.1, §10.1, §10.2, §10.6;
`03-sources/01-deck-togaf-adm-non-agentic.md` Slides 5, 6, 7, 15, 16, 40; repository files named
per row; `crates/store/src/architecture.rs` (`seed_standard_tx`, the seeded artefact standard);
`migrations/0054_architecture.sql` (the four contract kinds).

## 0. Authored artefacts — counts

| Part | Scenario | Authored content | Counts |
|---|---|---|---|
| 1 — Phase D, Technology Architecture | `ADMC.1` | Technology baseline (§1.1), technology target (§1.2), populated `technology_standards` catalogue artefact (§1.3), the `CONVEYOR-TECHNOLOGY` model and three views (§1.4), the `technology_portfolio` catalog (§1.5) and the `application_technology_matrix` / `system_technology_matrix` matrices (§1.6–§1.7) | 18 baseline items; 12 target items; 20 `technology_standards` entries; 37 model elements / 17 relationships / 3 views; 30 `technology_portfolio` entries; 17 application and 13 system matrix entries; 4 gaps: `ADM-D-GAP-01…03` closed (`ADM-D-GAP-01/02` by migration 0246, `ADM-D-GAP-03` by the model 2026-12-22), `ADM-D-GAP-04` open (live-pending) |
| 2 — Phase E, Opportunities and Solutions | `ADMC.2` | COA-N reconciliation (§2.1), populated `gap_analysis` matrix (§2.2) and `candidate_solutions` catalogue (§2.3) | 6 COA-N rows (0 mapped to a canonical COA, 6 explicit GAP); `gap_analysis` 12 entries `G-01…G-12`; `candidate_solutions` 7 entries `COA-01…COA-07`; 9 gaps `ADM-E-GAP-01…ADM-E-GAP-09` |
| 3 — Phase H and Phase A | `ADMC.3` | Change triggers, change unit `CHG-01` and artefacts, prepared `request_for_architecture` contract (§3); prepared Statement of Architecture Work, populated `stakeholder_map` and `requirements_catalog` (§4) | 7 change triggers; 1 change unit `CHG-01`; 2 change artefacts (`architecture_change_request`, `architecture_requirement`); 1 `request_for_architecture` contract (prepared, live-pending); 1 Statement of Architecture Work (prepared, live-pending approval); `stakeholder_map` 8 entries (0 source-stated edges, 8 explicit GAP); `requirements_catalog` 22 entries (14 RQ + 8 CON); 4 Phase H gaps `ADM-H-GAP-01…ADM-H-GAP-04`; 7 Phase A gaps `ADM-A-GAP-01…ADM-A-GAP-07` |

**Remaining gaps:** 22 explicit GAP rows across the four phases: `ADM-D-GAP-01…ADM-D-GAP-04` (4, of which `ADM-D-GAP-01` and `ADM-D-GAP-02` were closed by migration 0246 on 2026-12-22 — the six Phase D types are seeded — and `ADM-D-GAP-03` was closed by the `CONVEYOR-TECHNOLOGY` model on 2026-12-22; `ADM-D-GAP-04` stays open live-pending),
`ADM-E-GAP-01…ADM-E-GAP-09` (9), `ADM-H-GAP-01…ADM-H-GAP-04` (4),
`ADM-A-GAP-01…ADM-A-GAP-07` (7). No target, edge, type, Lean Canvas cell or approval is invented.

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
| TECH-B-01 | `node` | Kubernetes cluster — conveyor namespace | `conveyor` namespace, ingress `conveyor.nonagentic.ai`, PgBouncer pool entry, gitops `rust-service.yml` CI archetype; runtime pods serve the single binary on port 8930 | `docs/SPEC.md` 5.9 Deployment; `docs/design/STUDIO-SPEC.md` |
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
| TECH-B-18 | `artifact` | Embedded Postgres migration set | `sqlx::migrate!` embeds `migrations/`; an applied migration is never edited; expand/contract mandatory; ledger `scripts/check-migration-ledger.py --check` | `migrations/README.md`; `scripts/check-migration-ledger.py`; `Dockerfile` |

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
unchanged (143 elements / 217 relationships / 4 views).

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
| `ADM-D-GAP-03` | Technology-layer model elements | **closed 2026-12-22 (session 19)**: the Phase D Technology Architecture model is authored as the `CONVEYOR-TECHNOLOGY` project (`docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; 37 elements — the 18 baseline items `TECH-B-01…TECH-B-18`, the 12 target items `TECH-T-01…TECH-T-12` and the processing/location elements derived from them — 17 matrix-legal relationships and the three Phase D views, §1.4); the DRAFT Motivation/Strategy model stays 143 elements / 217 relationships / 4 views; offline draft, no live publish | `docs/architecture/conveyor-technology/manifest.json`; `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; `05-model/ADM-PHASES.md`; `crates/domain/src/profile/archimate.rs` |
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
| COA-N1 | Connect the strategy spine (Motivation + Strategy as linkable rows, not a new store) | — explicit GAP | `ADM-E-GAP-01` | none (related capability C-02) | C-U2, C-U3, C-U5, C-U7 | architecture-buildout action (gaps G-01, G-05, G-10), realised by CAP-02 -> C-02 (`01-prior/02` §3.9); report plan §7 `CU1+CU2+CU6 (+CU8)`; no canonical COA equivalent |
| COA-N2 | Finish D1 in the schema: campaign as programme, strategy set linked to goal/outcome/capability/benefit | — explicit GAP | `ADM-E-GAP-02` | COA-02 (the VS-03 chain it makes traceable; not equivalent) | C-U4, C-U5 | D1/D5 schema join (gaps G-02, G-03, G-11); report plan §7 `CU3 (+CU8)`; related to COA-02 but not equivalent |
| COA-N3 | Measure before expanding the funnel; close benefits and Phase-G evidence gaps | — explicit GAP | `ADM-E-GAP-03` | COA-06 (measurement intent only; not equivalent) | C-U5 (+ tracks PT-1, PT-2) | benefit baselines BL-01…BL-05 and the 100 live contracts without review (G-06, G-07); report plan §7 `parallel track + CU4/CU8`; not canonical COA-06 (CMMI-5 configuration loop) |
| COA-N4 | Publish one programme-level ArchiMate 3.2 Motivation+Strategy model through the existing `models.*` / `architecture.artifacts_*` path | — explicit GAP | `ADM-E-GAP-04` | none | C-U6, C-U9 | programme-model publication and capability-model drift closure (G-09, G-10); report plan §7 `CU7` -> C-U6 plus C-U9 (model core, `04` §9 MF-4); no canonical COA equivalent |
| COA-N5 | Register current courses of action and value-stream stages as rows that steer the portfolio and tranche review | — explicit GAP | `ADM-E-GAP-05` | COA-04, COA-05, COA-06 (the content it names) | C-U5, C-U6, C-U8 | registration mechanism (gap G-05), not a course of action; report plan §7 `CU4/CU5 + CU7 read`; names V2-ROADMAP waves, C2 data governance, T20, M7, CMMI-5, which belong to COA-04/05/06 |
| COA-N6 | Keep the strategic boundary explicit as the model grows (deferred kinds stay deferred; non-goals hold) | — explicit GAP | `ADM-E-GAP-06` | none | none | guardrail and non-goal boundary (CON-01…CON-06); report plan §7 maps COA-N6 to guardrails §9; not a course of action |

**Canonical `COA-01…COA-07` (current, from `01-prior/02` §3.11)** — with realizing capabilities
and realized goals recomputed from the DRAFT model (`conveyor-target.archimate.json`):

| Canonical COA | Definition | Status (as printed) | Realizing capabilities (model `realization`) | Goals realized (model `realization`) |
|---|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | C-01 | GO-04, GO-08 |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | C-10, C-12, C-13, C-14, C-15 | GO-08 |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial (receipts pending; web-presence gaps 2026-12-13) | GAP (`GAP-05`) | GAP (`GAP-05`) |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | GAP (`GAP-05`) | GAP (`GAP-05`) |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | GAP (`GAP-05`) | GAP (`GAP-05`) |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | C-07 | GO-06 |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | GAP (`GAP-05`) | GAP (`GAP-05`) |

**Result:** 6 prior rows, **0 mapped to a canonical COA and 6 explicit GAP** (`ADM-E-GAP-01…06`);
all 7 canonical COAs are covered in §2.3; four canonical COAs (COA-03, COA-04, COA-05, COA-07)
have no realization edge (`ADM-E-GAP-07`; `TRACEABILITY.md` GAP-05). No canonical COA is
equivalent to any prior COA-N proposal; no mapping is invented.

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
| G-10 | C-U9 / C-U6 (programme model) | model layer underused for the programme's own strategy -> C-U9 publishes the programme model core; C-U6 binds and mirrors; the package drafts `conveyor-target.archimate.json` (143 elements, 217 relationships, 4 views, DRAFT) | DECIDED — draft authored; live publish pending |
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
so an invented pair is refused; the four courses with no realization edge carry an explicit
`GAP-05` marker.

| Entry | Name | Status | Realizing capabilities | Goals realized | Realization gap |
|---|---|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | C-01 | GO-04, GO-08 | — |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | C-10, C-12, C-13, C-14, C-15 | GO-08 | — |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial | — | — | GAP-05 — no capability realization edge in any chain |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | — | — | GAP-05 — no capability realization edge in any chain |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | — | — | GAP-05 — no capability realization edge in any chain |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | C-07 | GO-06 | — |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | — | — | GAP-05 — no capability realization edge in any chain |

Definitions, evidence strings and per-entry sources are in `01-prior/02` §3.11 and
`ADM-PHASE-ARTEFACTS.json` `phase_e.artefacts[1].entries`.

### 2.4 Phase E gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-E-GAP-01` | COA-N1 canonical equivalent | architecture-buildout action mapped to units C-U2/C-U3/C-U7 (+C-U5); no canonical COA equivalent | `01-prior/02` §7 item 1; `01-prior/01` §7 |
| `ADM-E-GAP-02` | COA-N2 canonical equivalent | D1/D5 schema join delivered by C-U4 (+C-U5); related to COA-02, not equivalent | `01-prior/02` §7 item 2; `01-prior/01` §7 |
| `ADM-E-GAP-03` | COA-N3 canonical equivalent | benefit-baseline and compliance-coverage programme (PT-1/PT-2); related to COA-06, not equivalent | `01-prior/02` §7 item 3; `UNITS.md` §3 |
| `ADM-E-GAP-04` | COA-N4 canonical equivalent | programme-model publication delivered by C-U6/C-U9 | `01-prior/02` §7 item 4; `UNITS.md` §1 |
| `ADM-E-GAP-05` | COA-N5 canonical equivalent | registration mechanism delivered by C-U5/C-U6/C-U8; content names COA-04/05/06 | `01-prior/02` §7 item 5, §3.11 |
| `ADM-E-GAP-06` | COA-N6 canonical equivalent | guardrail/non-goal boundary (CON-01…CON-06), not a course of action | `01-prior/02` §7 item 6, §3.7 |
| `ADM-E-GAP-07` | Capability/goal realization edges for COA-03, COA-04, COA-05, COA-07 | four canonical COAs have no realization edge in any chain (`TRACEABILITY.md` GAP-05); recorded in their candidate_solutions entries | `TRACEABILITY.md`; `05-model/conveyor-target.archimate.json` |
| `ADM-E-GAP-08` | Other Phase E artefacts | `project_context_diagram` and `benefits_diagram` (02 §4B Phase E) are not authored in this slice; `solution_concept` is named by 02 §4B Phase E but seeded at phase a / plateau psa | `00-decisions/02` §4B; `crates/store/src/architecture.rs` `seed_standard_tx` |
| `ADM-E-GAP-09` | Live artefact rows and Board approval | no live `gap_analysis` / `candidate_solutions` row or approval is recorded; prepared package content only | `migrations/0054_architecture.sql`; `preliminary-phase-assessment.md` §2 |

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
| Lean Canvas | **GAP** — deck 1 Slide 16 names the business request with its Lean Canvas; no Lean Canvas content is stated in any package source, so no cell is invented | Deck 1 Slide 16; `ADM-H-GAP-03` |
| Reviewer | Design Board — **prepared, live-pending** (`governance-baseline.md` §2; `design-board-charter.md`; no Design Board row is recorded) | `governance-baseline.md` §2; `03-sources/01-deck-togaf-adm-non-agentic.md` Slide 16 |
| Chain | `request_for_architecture -> statement_of_architecture_work -> delivery_contract -> statement_of_intent` (approved-contract trace chain) | `governance-baseline.md` §5; `docs/plans/T9-architecture-capability.md` §4.3 |

**Approval: prepared — live-pending.** Review belongs to the Design Board (prepared, live-pending);
no approval row, `approved_by` or `approved_at` is claimed.

### 3.4 Phase H gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-H-GAP-01` | live Phase-H change outcome | the phase-H review verdict, `project_register_item(kind='change')` row or kata candidate is an owner/Board act; CHG-01 is prepared only | `docs/plans/T9-architecture-capability.md` §4.4; `governance-baseline.md` §1 |
| `ADM-H-GAP-02` | Request for Architecture Work live/approved; Design Board row | not requested, approved or live; the Design Board charter is prepared, live-pending | `governance-baseline.md` §2, §5; `design-board-charter.md` |
| `ADM-H-GAP-03` | Lean Canvas content | deck 1 Slide 16 names the Lean Canvas only; no content in any source, every cell GAP | Deck 1 Slide 16 |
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

### 4.2 `stakeholder_map` matrix artefact content (populated) — explicit GAP edges

**Artefact binding.** `artifact_type_key: stakeholder_map` · `artifact_kind: matrix` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Eight entries
`SH-01…SH-08` (the prior inventory, `01-prior/02` §3.1); matrix `axis_b` is `GAP` on every row
because **no source states a stakeholder relationship pair**. `TRACEABILITY.md` GAP-01 records
zero edges for `SH-01…SH-08`; the skill pin `stakeholder -[influence]-> goal` is a legal kind,
not a pair (`05-model/README.md` gap 3). The ARCHITECTURE-VISION §2 concern→view column is new
framing `[N]`, recorded as context and not as an edge. **No edge is added to the model**
(`sh-01…sh-08` remain edge-less; enforced by `out_catalogue_edges.sh OUTG.3` and
`check_adm_phases.py`).

| Stakeholder | Name (`01-prior/02` §3.1) | Definition | Concern → view `[N]` (`ARCHITECTURE-VISION.md` §2) | Edge status |
|---|---|---|---|---|
| SH-01 | Programme owner / sponsoring group / SRO | Accountable for coherent capability and benefits; authorises mandate, brief, tranches | Capability and benefit realisation → this vision, roadmap, benefits | GAP — no source-stated pair |
| SH-02 | BCM (Business Change Manager) | Owns benefit profile, measurement and realisation transition | Benefit traceability → `benefits.trace` (C-U5), C-21 | GAP — no source-stated pair |
| SH-03 | Architecture Board | Approves principles catalogue, contracts, compliance, waivers; charter + decision limits | Principles, phase gates, compliance → §5, §8, `DECISION-REGISTER.md` | GAP — no source-stated pair |
| SH-04 | Programme governance seats | Programme board, PMO lead, programme manager/architect, quality manager | Planning/reporting unit and traceability → §6, `TRACEABILITY.md` | GAP — no source-stated pair |
| SH-05 | Delivery teams and agent sessions | Implementers bound via `job_binding`; claim units as issues/lanes | Target graph and unit waves → §4, §9, `UNITS.md` | GAP — no source-stated pair |
| SH-06 | Tenant operators and client tenants | Tenants `nonagentic`, `AHTAPol` (health-technology-assessment), `w2v` (media); `app_user` seats | Tenant-scoped defaults and catalogue rows → §6, §7 | GAP — no source-stated pair |
| SH-07 | Operations / on-call | Incident, runbook, postmortem, andon; release gate | C-09 Software delivery → §6 | GAP — no source-stated pair |
| SH-08 | Marketing/sales staff and product-application audiences | Operating staff and target audiences of merqi.nl, raisemytickets.com, w2v | VS-03 and C-10…C-15 → §6 | GAP — no source-stated pair |

Status and evidence per stakeholder are carried verbatim from `01-prior/02` §3.1 in
`ADM-PHASE-ARTEFACTS.json` `phase_a.artefacts[0].entries`. **Result: 8 entries, 0 source-stated
edges, 8 explicit GAP edge cells** (`ADM-A-GAP-02`; `TRACEABILITY.md` GAP-01).

### 4.3 `requirements_catalog` catalogue artefact content (populated)

**Artefact binding.** `artifact_type_key: requirements_catalog` · `artifact_kind: catalog` ·
`phase_code: a` · `plateau: psa` · status **draft — prepared package content**. Twenty-two
entries: the 14 requirements `RQ-01…RQ-14` (`01-prior/02` §3.6) and the 8 constraints
`CON-01…CON-08` (`01-prior/02` §3.7). `SPEC_V2.md` §8.1 types every requirement as
`condition | constraint | assumption | delta`; the package inventory does **not** assign one of
the four types to any `RQ`, so every `RQ` entry carries **type GAP** (not invented); every `CON`
entry carries **type `constraint`** (`01-prior/02` §3.7: constraints are `requirement` tagged
`meta.type='constraint'`; `constraint` is a profile kind since the 2026-12-22 matrix completion, the package still binds constraints as typed requirements). Constraint → goal/principle edges stay
explicit GAP (`ADM-A-GAP-04`; `TRACEABILITY.md` GAP-03) and no edge is added to the model.

| Entry | Type | Name | Status (`01-prior/02`) | Source § |
|---|---|---|---|---|
| RQ-01 | GAP | Delivery-item standard (D69) | BUILT | §3.6 |
| RQ-02 | GAP | Typed ADM artefacts and phase gates (D63) | BUILT | §3.6 |
| RQ-03 | GAP | Benefit profile six field groups | BUILT | §3.6 |
| RQ-04 | GAP | Requirements Catalog types and trace links | BUILT | §3.6 |
| RQ-05 | GAP | Decision ladder enforcement | BUILT (T2 closed) | §3.6 |
| RQ-06 | GAP | Dual control on gates | BUILT | §3.6 |
| RQ-07 | GAP | Fail closed on missing configuration | BUILT | §3.6 |
| RQ-08 | GAP | Every model call ledgered and budgeted | BUILT | §3.6 |
| RQ-09 | GAP | Measured configuration change | BUILT (instruments) / CLAIMED (standing) | §3.6 |
| RQ-10 | GAP | Tenant policy rows over code | BUILT | §3.6 |
| RQ-11 | GAP | Three interaction surfaces only | BUILT | §3.6 |
| RQ-12 | GAP | Strategy claim evidence and person approval (M8) | BUILT | §3.6 |
| RQ-13 | GAP | Campaign is a regular MSP programme with SAFe projects | CLAIMED (not built) | §3.6 |
| RQ-14 | GAP | Tenant isolation structural | BUILT | §3.6 |
| CON-01 | `constraint` | Video/render deferred | CLAIMED | §3.7 |
| CON-02 | `constraint` | Agent platform not absorbed | CLAIMED | §3.7 |
| CON-03 | `constraint` | Web harness not owned | CLAIMED | §3.7 |
| CON-04 | `constraint` | Customer care stays agent-platform work | CLAIMED | §3.7 |
| CON-05 | `constraint` | Tenant provisioning outside conveyor | CLAIMED | §3.7 |
| CON-06 | `constraint` | SAFe Large Solution excluded | CLAIMED | §3.7 |
| CON-07 | `constraint` | One service = one database = one database user | CLAIMED | §3.7 |
| CON-08 | `constraint` | No local Rust compilation | BUILT | §3.7 |

Full definitions and evidence strings are carried verbatim from `01-prior/02` §3.6/§3.7 in
`ADM-PHASE-ARTEFACTS.json` `phase_a.artefacts[1].entries`. **Result: 22 entries (14 RQ + 8 CON);
RQ types explicit GAP; CON typed `constraint`; 0 edges added.**

### 4.4 Phase A gaps

| Gap | What is missing | Why it stays a gap | Source |
|---|---|---|---|
| `ADM-A-GAP-01` | SoAW approval | live-pending: no `architecture_contract` row, Board decision or approval is recorded; approval is an owner/Architecture Board act | `governance-baseline.md` §1, §5; `docs/plans/T9-architecture-capability.md` §4.3 |
| `ADM-A-GAP-02` | `stakeholder_map` edges | no source states a stakeholder relationship pair for `SH-01…SH-08`; the skill pin is a legal kind, not a pair; 8 explicit GAP entries, no model edge (GAP-01) | `TRACEABILITY.md`; `05-model/README.md` |
| `ADM-A-GAP-03` | `requirements_catalog` RQ types | no package source assigns `condition \| constraint \| assumption \| delta` to `RQ-01…RQ-14`; RQ types stay GAP; CON typed `constraint` | `docs/SPEC_V2.md` §8.1; `01-prior/02` §3.6, §3.7 |
| `ADM-A-GAP-04` | constraint → goal/principle edges | no source states a constraint relationship pair; constraints stay unconnected (GAP-03), no edge added | `TRACEABILITY.md`; `05-model/conveyor-target.archimate.json` |
| `ADM-A-GAP-05` | requirements in no chain | RQ-04, RQ-05, RQ-07, RQ-08, RQ-10, RQ-11 and RQ-12 have no relationship edge in any chain (GAP-10) | `TRACEABILITY.md`; `01-prior/02` §4 |
| `ADM-A-GAP-06` | live `stakeholder_map` / `requirements_catalog` artefact rows and Board approval | prepared package content only | `migrations/0054_architecture.sql`; `preliminary-phase-assessment.md` §2 |
| `ADM-A-GAP-07` | other Phase A artefacts (`driver_goal_objective`, `solution_concept`) | not authored in this slice | `00-decisions/02` §4B; `crates/store/src/architecture.rs` `seed_standard_tx` |

---

## 5. Gap register and verification

**Gap register (24 rows):** `ADM-D-GAP-01…ADM-D-GAP-04` (§1.8), `ADM-E-GAP-01…ADM-E-GAP-09`
(§2.4), `ADM-H-GAP-01…ADM-H-GAP-04` (§3.4), `ADM-A-GAP-01…ADM-A-GAP-07` (§4.4). No target,
COA mapping, edge, type, Lean Canvas cell or approval is invented; every prepared item is
live-pending.

**Verification (offline, no network, no database, no cargo compile):**

```sh
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_adm_phases.py
python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.2
bash scripts/ci/tests/adm_phase_coverage.sh ADMC.3
```

`05-model/check_adm_phases.py` checks this page and `ADM-PHASE-ARTEFACTS.json`: the seeded
artefact standard (`crates/store/src/architecture.rs` `seed_standard_tx`), the contract kinds
(`migrations/0054_architecture.sql`), every source citation resolving to a repository or package
file, the technology baseline/target kinds, the populated `technology_standards` entries and
version grounding, the six-row COA reconciliation, the 12-row `gap_analysis` and 7-row
`candidate_solutions` content against the model edges, the change triggers and prepared contracts
(no false approval), and the 8-row `stakeholder_map` plus 22-row `requirements_catalog` against
the model (zero `sh-`/`con-` edges). `scripts/ci/tests/adm_phase_coverage.sh` runs one scenario
per `@verify` id and includes negative fixtures proving the checker refuses tampered content.
