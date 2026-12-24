---
document: evidence/architecture-buildout/du4-drop-business-capability
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3165
rationale: "DU4 (#3165) contract migration drops the retired duplicate business_capability table after one release with no reader, ensures the framework map and checks resolve business capability to capability, and records the non-additive rollback plan (backward_compatible=false with restore_path). Prepared locally: no live migration or deploy executed."
---

# DU4 — drop `business_capability` contract migration (prepared, live-pending)

**Status: prepared — live-pending.** Owner decision: prepare locally now; no live migration
execution, no deploy, no commit or GitHub write from this session.

## What is prepared

- **Contract migration:** `migrations/0276_drop_business_capability.sql` — a clean
  `DROP TABLE business_capability;` (no `CASCADE`; the only inbound FK is its own self-parent FK
  in `0145`, and its indexes, policy, constraints, comment and grants fall with the table).
  Renumbered at pickup from the planned `0228`; at the 2026-12-23 merge over main's `0269_tool_timeout_bound_1500.sql` it moved from `0273` to `0274`.
- **Ledger:** `crates/store/src/migrate.rs` carries `(276, "drop business capability")`.
  `python3 scripts/check-migration-ledger.py --check` exits 0 (the ledger matched 241 migrations at DU4's commit; 242 after 0246).
- **Data catalogue regenerated** with the sanctioned `python3 scripts/check-data-architecture.py
  --write`: **308 tables / 3811 columns before → 307 tables / 3799 columns after** (13 bounded
  contexts, 28 core entities unchanged; the issue's "295 tables" is stale). `--check` exits 0 and
  the `business_capability` entity is gone from `data-entities.json` and the generated section of
  `data-architecture.md`; the canonical ERD did not change.
- **No reader:** no code in `crates/`, `apps/`, `scripts/` or `seed/` reads or writes the table
  at this head; remaining mentions are test assertions of the drop, historical comments, the
  unrelated `business_capability_map` artifact type and static harness fixtures.
- **Re-point verified (DU4.2):** `seed/output-standard.json` already maps concept
  `business_capability` to table `capability`; `framework_targets.rs` asserts the concept
  resolves to `capability` and adds a static drop assertion in `migrations_sql()`;
  `safe_work_items.rs` reads the `capability` comment and asserts `to_regclass('business_capability')`
  is null; `scripts/check-data-architecture.py` has no `^business_capability$` rule (its legacy
  `context_for` override stays for `arch_capability_reconcile.sh` CU0.5).

## Non-additive rollback plan (DU4.3)

`rollback-plan.json` in this directory is the prepared deploy rollback boundary in the form
`migrations/README.md` requires:

- `backward_compatible: false` — the drop is a contract (non-additive) migration; an
  application-only rollback from a database carrying 0275 is refused (`schema_restore_required`
  by `RollbackBoundary::decide`).
- `restore_path`: restore the record database to the matching schema generation immediately
  before 0276 (`migration_generation` 275) from the last verified backup/dump through the gated
  ops restore path, pin the prior image digest, and record the restore and `/health` as the
  rollback evidence.
- `deploy_executed: false`, `status: prepared-live-pending`, `tested: false` — no live deploy or
  restore is invented; the release that applies 0275 records its own digest and
  `migration_generation` live.

## Live status

**live-pending.** The migration and rollback plan are delivered and tested at the PR head. The
contract drop applies one release after C-U1 (#3147), C-U4 (#3159) and C-U0 (#3150) are live and
the prior release has no reader. No live migration, deploy or restore ran here.

## Verify

- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.1`
- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.2`
- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.3`
