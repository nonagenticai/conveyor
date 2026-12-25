# C2 — Inception analysis

Project: C2 — Data governance and management (the data maturity roadmap) · Track: maturity · Tranche: 15 · Plan: `docs/SPEC_V2.md` §12 C2
Baseline: 2026-12-15, measured at `main@cb09be41de` in `docs/plans/architecture/data-architecture-review.md` and `docs/plans/architecture/data-maturity-roadmap.md`.

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-15
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C2 — Data governance and management · plan `docs/plans/maturity/C2-data-governance-and-management.md` · tranche 15
- **Rationale:** establish what exists and what is reused for data governance, lineage, master data and metadata — current state, build-versus-reuse decisions and the risks the architecture must answer.
- **Published document:** pending — this file is the draft body.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** current-state rows, reuse sources, build-vs-reuse decisions, risks.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.2, §10.1, §12 C2 and D87; reuses the catalogue, ledgers and instruments below; depends on T9 and T11.
- **Links:** `docs/SPEC_V2.md` §0.2, §10.1, §12 C2; the project plan; the review and roadmap; sibling inception documents.

## Current state

C2 adds no instrument and no second store. Its current state is the state of the catalogue, the
ledgers and the governance instruments it assembles (measured in `data-architecture-review.md` §2
and §4).

**built (row, catalogue and gate level).**

- The record catalogue and gate: `docs/design/architecture/data-entities.json` (239 tables, 13 contexts, 8 global allowlist tables); `scripts/check-data-architecture.py --check/--write` replays 183 migrations and refuses drift; the generated ERD and the physical catalogue in `docs/design/architecture/data-architecture.md`.
- The evidence ledgers: `event`, `audit_event`, `action_invocation`, `approval_decision`, `trace_link`, `revision`, `inference_call`, `eval_trace`, `decision`, `runner_run`/`runner_artefact`, `card_ledger`, `tool_call`, `knowledge_retrieval`, `gate_refusal` (and `schedule`, `idempotency_key`).
- The served record: `record_snapshot`, `record_state`, `record_refresh`, `record_page`; the output pages and the design pack.
- The MinIO contract: `document.object_key`/`content_hash`, `runner_artefact.object_key`/`sha256`; tenant prefix, SSE, hash and caps (D57, §11.10).
- The governance instruments: `governance_body`, `approval`, `decision`, `metric_threshold`, `architecture_maturity`, `metrics.maturity` (TOGAF architecture and C0–C5 process maturity — distinct from data maturity).
- The bounded cross-ledger read: `trace_links.view`, rooted at a requirement or run (`crates/actions/src/governance/trace.rs`).

**absent or partial (findings `DA-R01`–`DA-R10`).**

- `DA-R01`: metadata is table-level only — no column dictionary, glossary, owner, classification or retention in `data-entities/v1`; notes on 3 of 239 tables.
- `DA-R02`: lineage is prose (§8); `trace_links.view` excludes `inference_call`, `audit_event`, `action_invocation`, `card_ledger`, `knowledge_retrieval`, `decision`, `revision`.
- `DA-R03`: no data owner/steward, classification, data-quality rule, retention policy or data-incident rows.
- `DA-R04`: no master entity register, source-of-truth matrix or cross-system identity crosswalk.
- `DA-R05`: the external stores (`apps/*` 24 migration files / 88 tables), `strata`, MinIO and the served record are not in the catalogue.
- `DA-R08`: lifecycle class is a column-name heuristic; retention is prune constants and snapshot-n=2.
- `DA-R09`: record-page provenance is indirect; `DA-R10`: no data-quality measures or incidents.

## Reuse sources

- `docs/design/architecture/data-architecture.md` and `data-entities.json` — the Phase C data principles AP-21…AP-26, the catalogue and the drift gate.
- `scripts/check-data-architecture.py` — the migration replay and the refusal vocabulary every unit extends.
- `crates/store/src/trace_link.rs`, `crates/actions/src/governance/trace.rs` — the existing bounded trace read.
- `migrations/0054_architecture.sql`, `migrations/0059_metrics.sql`, `crates/actions/src/metrics/mod.rs` — the governance/maturity/threshold instruments.
- `docs/plans/architecture/data-architecture-review.md` and `data-maturity-roadmap.md` — the measured baseline and the horizon plan.

## Build-versus-reuse decisions

- **Extend the catalogue, not a second catalogue.** `data-entities/v2` derives from the migrations and authors what SQL cannot say; no second data dictionary.
- **Derive lineage, do not write a second history.** The lineage read model joins the recorded ledgers and stored references; no lineage-only write path.
- **Governance as rows, measures read time.** Ownership, classification, retention class, quality rule and incident are rows; values are computed at read time (D37); no metric table.
- **Identity by crosswalk, never copy.** A pinned `(entity, record_id) → (system, external_ref)` reference; no external row copied.
- **Distinct from the existing maturity instruments.** `architecture_maturity` (TOGAF nine dimensions 0–5) and `metrics.maturity` (C0–C5 process evidence) stay; data maturity is the roadmap's read model (H3).

## Risks

- **Second-store drift** — each proposed row is subject to the composition proof; a measure is never stored.
- **Gate load** — the catalogue replay and row checks stay cheap and bounded.
- **Classification false confidence** — an unclassified column is denied in publication, never public.
- **Lineage speculation** — an edge cites recorded evidence or is reported as a missing gap.
- **Crosswalk authority** — a merge requires a recorded approval; deterministic rules only propose.
