# WP-S2 — C2 H3 data maturity (H3-D1, H3-D2, H3-D3)

**Status: prepared — local only; live-pending. No live migration, API, DB or deployment claim;
no owner/approval row is written here.** The Rust compile/lint verdict is pending preflight (no
local cargo compile was run). Nothing in this note records an approval, an adoption decision or
a live measurement.

Roadmap: `docs/plans/architecture/data-maturity-roadmap.md` §3 H3 (read-only; owned by peer).

## What is prepared

### H3-D1 — data maturity read model (`metrics.data_maturity`)

- `crates/actions/src/metrics/data_maturity.rs` (new, mounted by
  `crates/actions/src/metrics/mod.rs`): an internal read action in the existing `metrics.*`
  family (`scopes = ["portfolio:read"]`, `effect = "read"`, `idempotent = true`) that computes
  the ten roadmap dimensions at read time:
  `data_architecture_and_modelling`, `metadata_management`, `data_governance_and_ownership`,
  `data_lineage_and_provenance`, `master_and_reference_data`, `data_quality`,
  `security_tenancy_and_classification`, `lifecycle_and_retention`,
  `integration_and_dissemination`, `measurement_and_improvement`.
- Evidence is read fresh on every call from the embedded catalogue (`data-entities/v2`), the
  committed lineage gap register, and the tenant's rows: governance ownership/classification/
  retention, quality rules/thresholds/incidents, master entity register/matrix/crosswalk,
  `trace_link`, C1 `improvement_baseline`, and the data-governance assurance-calendar review
  references. The output reports each dimension's level (1–5), level label, rule text and the
  evidence figures used; `mode` is `"read_time"`.
- No level is stored: no new table or column, and the action issues no write SQL. The store read
  is `crates/store/src/data_governance.rs::data_maturity_evidence_tx` (tenant-scoped counts).
- Tests: unit tests in `metrics/data_maturity.rs` (pure recomputation) and integration
  `DATA-MAT.1` in `crates/actions/tests/data_maturity.rs` (mounted from
  `crates/actions/tests/data_quality.rs` because `tests/all.rs` is outside the slice
  allowlist), proving the read-time profile changes after governance/quality rows are added and
  no `data_maturity*` table or level column exists.

### H3-D2 — C1 baseline link and assurance-calendar review reference

- `migrations/0252_data_maturity_improvement.sql` (new): a tenant-composite trigger
  `data_incident_improvement_baseline_guard` validates that a systemic `data_incident` carrying
  `evidence.improvement_baseline_id` names a uuid of an `improvement_baseline` row (migration
  0250) in the same tenant, plus a partial index for lookup.
  - **Design choice:** the link travels in the existing documented `data_incident.evidence`
    jsonb under `improvement_baseline_id`, validated by the actions and enforced at the
    database by the trigger, instead of a new column/FK. This keeps the link tenant-composite
    and database-enforced while adding no tracked table, column, constraint or relationship, so
    the canonical catalogue (`docs/design/architecture/data-entities.json`, outside this
    slice's allowlist) stays in drift-gate agreement without an edit.
- `crates/actions/src/data_quality.rs` and `crates/store/src/data_quality.rs`:
  `data.incident_open` and `data.incident_close` accept `improvement_baseline_id`, validate it
  exists in the tenant and refuse it on a non-systemic incident
  (`improvement_baseline_requires_systemic`); `IncidentOut` reports
  `improvement_baseline_id`; `close_incident_tx` preserves/merges the evidence key.
- **Assurance-calendar review reference:** `data.retention_set` and
  `data.classification_set` accept an optional `review` (`review_at`, `reviewer_user_id`,
  `note`). The reference is recorded as an existing `compliance_obligation` row with framework
  `data-governance` and deterministic clause `retention:<policy>` or
  `classification:<table>[.<column>]` (`crates/store/src/data_governance.rs`,
  `upsert_data_review_tx` / `list_data_reviews_tx`), whose `review_at` date the existing
  compliance commitments calendar reads — no second calendar store. `RetentionOut` /
  `ClassificationOut` report `review_at`, read back in the list actions as well.
- Read model: the measurement and quality rules report the baseline link; lifecycle and
  security report the retention/access review references.
- Tests: `DATA-MAT.2` in `crates/actions/tests/data_maturity.rs` covers non-systemic refusal,
  unknown/foreign-tenant baseline refusal, the trigger's direct-write refusal, open/close with
  kata preserving the baseline, levels rising to 5, and the review references in
  `compliance_obligation` and the list outputs.

### H3-D3 — external-store inventory (verify only)

Already enforced by `scripts/check-data-architecture.py` (`REQUIRED_EXTERNAL_STORES`,
`EXTERNAL_STORE_FIELDS`, `_external_store_gaps`) and `docs/design/architecture/data-entities.json`
(seven stores with owner, boundary, retention_class, access_path). `DATA-MAT.3` in
`scripts/ci/tests/data_maturity.sh` asserts the inventory and the checker source; no change to
the inventory was needed.

## Verification (local, read-only / offline)

| Command | Result |
|---|---|
| `bash scripts/ci/tests/data_maturity.sh` | exit 0 — DATA-MAT.1, DATA-MAT.2, DATA-MAT.3 ok (3 passed, 0 failed) |
| `bash scripts/ci/tests/data_governance_quality.sh` | exit 0 — DATA-GOV.3, DATA-GOV.4 ok (2 passed, 0 failed) |
| `rustfmt --edition 2024 --check` on edited Rust files | exit 0 |
| `bash scripts/ci/early-gate.sh` | exit 0 — early-gate: OK |
| `git diff --check` | exit 0 |
| `bash scripts/ci/tests/data_metadata_management.sh` | red in the shared worktree on **peer** in-progress migrations (`0251_lineage_gap_closure.sql`, `0253_proposals_pricing_contracts.sql`, `0257_locale_catalog.sql`) not yet reflected in the catalogue; scoped `check-data-architecture.py --check` with baseline migrations plus `0252_data_maturity_improvement.sql` exits 0 (324 tables, 4031 columns, clean) |

No Rust compile/test was run locally (constraint; preflight pending). No live DB was touched.

## Integration notes (for main-thread wiring, outside this slice's allowlist)

- `crates/store/src/migrate.rs` ledger needs the `0252` entry (`"data maturity improvement"`),
  and the `adm_phase_coverage.sh` / highest-migration pins need updating; both files are
  outside the allowlist and untouched.
- `docs/design/data/actions.json`, `served-spec.lock.json`, `crates/actions/tests/registry.rs`
  and `crates/actions/tests/parity_http_mcp.rs` need the new `metrics.data_maturity` action
  registered/regenerated; the new optional input fields on `data.incident_*`,
  `data.retention_set` and `data.classification_set` and the new output fields should be
  reflected in the generated action registry/served spec.
- No catalogue regeneration is required for migration 0252 (it adds no tracked table/column).
- A dedicated `crates/actions/tests/data_maturity.rs` module is mounted from
  `crates/actions/tests/data_quality.rs`; moving the `mod` line to `tests/all.rs` is optional
  housekeeping.
