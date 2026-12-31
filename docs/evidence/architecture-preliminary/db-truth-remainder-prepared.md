---
document: evidence/architecture-preliminary/db-truth-remainder-prepared
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3117
rationale: "DB-truth remainder record for conveyor#3117 (DBT.2 archive/retire and business_capability sequencing; DBT.4 R-04 adoption issue): the retired seed script is archived, the business_capability drop is NOT performed here and stays gated on DU4 (#3165) after one release with no reader, capability.code stays tenant-unique, and the R-04 adoption issue body is prepared and held for owner approval — no live DB or GitHub write."
---

# DB-truth remainder — prepared record (DBT.2 / DBT.4)

**Status: prepared — live-pending.** This record covers the remaining #3117 scope (re-scoped
2026-12-20): the archive of the retired `scripts/build-programme-seed.py` (DBT.2a), the
`business_capability` drop sequencing and `capability.code` uniqueness (DBT.2b), and the prepared
R-04 full-capability-catalogue adoption issue body (DBT.4). No migration is added; no live DB or
GitHub write occurs here.

## 1. Archive of the retired seed script (DBT.2a)

The archive record is `docs/evidence/architecture-preliminary/build-programme-seed-archive.md`.
`scripts/build-programme-seed.py` is absent at HEAD (deleted in `5a7d02ddd5`, #782/#841), retired
by design (R-16); `scripts/**` contains 0 references to it and no script runs on retired artifacts.

## 2. `business_capability` — NOT dropped here; gated on DU4 #3165 (DBT.2b)

- **Canonical drop contract:** DU4 **#3165** (`docs/design/data/issues.json`, open; title
  "arch: DU4 contract migration (renumbered at pickup; next free ≥ 0234) drop business_capability").
  This issue (#3117) carries only the overlapping archive/retire and adoption remainder; it does
  **not** implement the drop.
- **Sequencing constraint:** the drop completes in step with DU4 #3165 after **one full release**
  in which no code reads `business_capability` (R-15; `UNITS.md` §1 DU4; `DECISION-REGISTER.md` §1
  R-15: "drop `business_capability` only after ≥1 release in which no code reads it; keep
  `capability_tenant_code_key` tenant-unique"). DU4 was blocked on #3150 (C-U0), #3147 (C-U1) and
  #3159 (C-U4) plus that release. The owner lifted the blocker on 2026-12-22 to prepare DU4
  locally; the drop migration is renumbered at pickup from the previously planned
  `0228_drop_business_capability.sql` (the 0228 migration at HEAD is
  `0228_tenant_memory_store.sql`) and is `0284_drop_business_capability.sql`. Session 18 added
  `0285_phase_d_technology_artifact_types.sql`, session 24 added
  `0286_architecture_standard_diagram_types.sql`; main added `0267`–`0272`
  (`0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql`,
  `0269_tool_timeout_bound_1500.sql`, `0270_tool_row_timeout_backfill.sql`,
  `0271_tool_row_timeout_backfill_rls.sql`, `0272_slot_sync_secret_trigger.sql`), and at the
  2026-12-24 third merge the architecture-buildout lane's block became `0280`–`0289`; session 31
  added the sales acceptance to ERP invoice bridge, and the 2026-12-25 merge brought the
  research-capability lane's block `0290`–`0328`. At the 2026-12-26 batch-3 merge the lane's
  migrations 0290/0291 were renumbered to `0330_sales_acceptance_invoice_bridge.sql` and
  `0331_tranche_reopen.sql` over the research lane's 0290–0328, and main's turn-idempotency lane
  added `0329_turn_client_key.sql`. The carrier added `0332_wbs_dependency.sql` and the agent-plan
  round added `0333_surface_action_nonce.sql`, `0334_portfolio_recommendation_truth.sql`,
  `0335_authoring_promote_provenance.sql`, `0336_slot_sync_replay.sql` and
  `0338_run_started_by.sql` (renumbered above 0332 at the 2026-12-28 Batch A
  fold), and the Telegram hardening lane added `0339_telegram_bot_identity.sql`. At
  HEAD the highest migration id is `0339_telegram_bot_identity.sql` (334 migrations),
  so the next free migration id is **0340**.
- **Not executed here:** the #3117 remainder did not drop the table (the drop is not dropped here;
  it lives in DU4 #3165's `migrations/0284_drop_business_capability.sql`, prepared locally and
  **live-pending** — no live migration, deploy or restore ran on this lane);
  `migrations/0145_safe_work_items.sql` creates the table and
  `migrations/0187_capability_merge.sql` retains it unchanged for one release as the prior
  release's rollback path (all rows copied into `capability` with ids preserved). The new store
  reads and writes only `capability` (`crates/store/src/safe_work_items.rs:15-18`); the schema
  test `crates/actions/tests/safe_work_items.rs::capability_table_comment_disambiguates` asserts
  the table is absent after 0284 and the capability comment stands. `business_capability_map` is
  an `artifact_type` (a rendered view), not the table.
- **Gate check:** DU4's own harness is `scripts/ci/tests/arch_drop_business_capability.sh`
  (DU4.1–DU4.3, prepared-live-pending; rollback plan in
  `docs/evidence/architecture-buildout/du4-drop-business-capability/`).

## 3. `capability.code` stays tenant-unique (DBT.2b)

- `migrations/0020_capability.sql` defines
  `CONSTRAINT capability_tenant_code_key UNIQUE (tenant_id, code)` (schema line 30) — the
  tenant-unique code constraint.
- `migrations/0187_capability_merge.sql` keeps the code tenant-unique for the release (the prior
  release's seed import targets `ON CONFLICT (tenant_id, code)`; portfolio-scoped codes are only
  the DU4 contract migration's change, after the prior release no longer runs).
- `migrations/0288_capability_domain_vocabulary.sql` (C-U1) changes only the capability-domain
  vocabulary (9→7 defaults, remap, fallback trigger); it does not drop or change
  `capability_tenant_code_key`. No migration drops the constraint.

## 4. R-04 full capability catalogue adoption issue (DBT.4)

- Prepared GitHub issue body: `docs/evidence/architecture-preliminary/prepared-issues/r04-capability-catalogue-adoption.md`,
  **opened on GitHub 2026-12-21 as conveyor#3298** (owner-approved architecture buildout session; no live DB write).
- Content: the full catalogue **C-01…C-22** — **22 defined**, **21 active** (`C-01…C-10`,
  `C-12…C-22`), **C-11 DEFERRED until M3 per R-11** — the 7 L1 default domains, one definition /
  two usages, adoption date 2026-12-19 (R-04), with sources.
- Duplicate check (read-only `gh issue list --state open --search`, 2026-12-21): no existing open
  issue covers the R-04 full-catalogue adoption (#3117 is the parent, #3150 C-U0 is reconciliation,
  #3151 C-U9 is the model core).

## Verify

- `bash scripts/ci/tests/db_not_seed_refactor.sh DBT.2`
- `bash scripts/ci/tests/db_not_seed_refactor.sh DBT.4`
