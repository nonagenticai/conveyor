# Model anchor surface — C-U6 residual (#3164)

Status: source-complete locally; Rust runtime tests pending `preflight.yml`/CI (no local compile
or live DB/API call was made). No new migration: `model.programme_id` / `model.portfolio_id`,
the tenant-composite FKs and `model_scope_anchor_check` already exist in
`migrations/0272_strategy_architecture_join.sql`.

## User story

As a programme architect, I want the programme model to carry its `programme_id` or
`portfolio_id` anchor through `models.create`, `models.update`, `models.get` and `models.list`,
so that the C-U6 binding check reads the anchor from the model record itself rather than a
legacy `meta.programme_id` fallback and the model can be at most one of project, programme or
portfolio.

## Acceptance criteria (Gherkin)

```gherkin
@verify=CU6.10
Scenario: the model store carries programme and portfolio anchors
  Given migration 0242 provides model.programme_id, model.portfolio_id and model_scope_anchor_check
  When a model is created or updated through the store with a programme or portfolio anchor
  Then the anchor is stored and read back on ModelRecord
  And an update may set, clear or switch an anchor
  And more than one anchor is refused with ModelStoreError::MultipleAnchors before the statement runs
  And anchor_database_error defensively maps a model_scope_anchor_check database error to the same named error
    (validation refuses first, so the mapping is not reached through the store; direct SQL hits SQLSTATE 23514)

@verify=CU6.11
Scenario: the models action surface creates and returns anchors
  Given a tenant programme and a tenant portfolio exist
  When models.create is called with programme_id or portfolio_id
  Then the response carries the anchor and the other anchors are absent
  And models.get and models.list return the same anchors on ModelOut

@verify=CU6.12
Scenario: more than one anchor is refused and updates set or clear an anchor
  Given a model, a programme, a portfolio and a project in one tenant
  When models.create or models.update is called with more than one anchor
  Then the call is refused 422 with the named model-anchor-conflict error
  And errors[] names only the anchor fields actually set (for example project_id and programme_id)
  And no model row is written or changed
  When models.create or models.update names a foreign tenant's programme_id or portfolio_id
  Then the call is refused 404 and no row is written or changed
  When models.update sends programme_id null or clears one anchor while setting another
  Then the anchor is cleared or switched atomically
  And a direct SQL insert with two anchors still fails with SQLSTATE 23514
```

## Definition of Ready (INVEST)

| Criterion | Evidence |
|---|---|
| Independent | Touches the model store/action family only; no new migration; no shared `lib.rs`/registry change. |
| Negotiable | Outcome is anchor carriage and at-most-one enforcement; internal representation (double-option patch, named error) is settled at delivery. |
| Valuable | Removes the C-U6 residual where `model.programme_id`/`portfolio_id` were readable only by raw SQL and had no action writer. |
| Estimable | Baseline: `crates/store/src/model.rs`, `crates/actions/src/model/{documents,models,mod}.rs`; harness `scripts/ci/tests/arch_programme_model_bindings.sh`. |
| Small | One work package (WP-A2); eight Rust files changed in `1ef8bedaa6` (store: `model.rs`, `parent.rs`, `tests/s08_models.rs`; actions: `model/{mod,models,documents,exchange}.rs` and `tests/arch_model_bindings.rs`), one harness file and this note. |
| Testable | Every scenario has `@verify=CU6.10..12`, a Rust test in `crates/actions/tests/arch_model_bindings.rs`, and a static harness check. |

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| CU6.10 | Static harness exit 0 (`ok: CU6.10`) with function-body assertions and a negative fixture; store fields/validation present in `crates/store/src/model.rs`; store test `cu6_store_carries_model_anchors_and_enforces_at_most_one` source-complete. Runtime test pending preflight/CI. | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.10` |
| CU6.11 | Static harness exit 0 (`ok: CU6.11`) with function-body assertions (absent anchors omitted, not null) and a negative fixture; action fields/outputs present in `crates/actions/src/model/documents.rs` and `models.rs`; test `cu6_models_surface_create_and_output_carry_anchors` source-complete. Runtime test pending preflight/CI. | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.11` |
| CU6.12 | Static harness exit 0 (`ok: CU6.12`) with function-body assertions (conflicting field names, create and update foreign-anchor refusals) and a negative fixture; named `model-anchor-conflict` validation in `crates/actions/src/model/mod.rs`; test `cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear` source-complete. Runtime test pending preflight/CI. | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.12` |

CU6.1–CU6.9 remain green under the same harness.

## Notes

- `models.update` uses absent-unchanged, `null`-clear and UUID-set for all three anchors
  (`project_id`, `programme_id`, `portfolio_id`), matching the repository's
  `deserialize_present` pattern.
- `store::Parent::Portfolio` was added to the tenant-scoped parent resolver; `Parent::Programme`
  already existed.
- `ModelOut` adds `programme_id` and `portfolio_id` (omitted when absent, like `project_id`);
  `served-spec.lock.json` refresh remains pending a built binary (documented staleness for this
  lane; not attempted here, and the file is intentionally untouched).
- `model-anchor-conflict`'s `errors[]` names the anchor fields actually set in schema order
  (`project_id`, `programme_id`, `portfolio_id`), not a fixed field; field code is
  `at_most_one_anchor`. The store-level `ModelStoreError::MultipleAnchors` map (where the store
  does not know which anchors collided) reports all three anchor fields.
- `anchor_database_error` maps a `model_scope_anchor_check` database error to
  `ModelStoreError::MultipleAnchors`, but `validate_model_anchors` runs before every store write,
  so no store path reaches that mapping; the Rust tests assert the database CHECK directly as
  SQLSTATE `23514` on a raw insert.
- The `crates/actions/tests/parity_http_mcp.rs` `seed_model` compile fix (literal `NewModel`
  needed `programme_id: None, portfolio_id: None`) landed in integration commit `d89a876a4b`
  (bisect note: it is not part of WP-A2's changed-file set).
