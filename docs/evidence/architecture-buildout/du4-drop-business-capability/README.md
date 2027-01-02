---
document: evidence/architecture-buildout/du4-drop-business-capability
version: 1
status: deployed
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3165
rationale: "DU4 (#3165) contract migration drops the retired duplicate business_capability table after one release with no reader, ensures the framework map and checks resolve business capability to capability, and records the non-additive rollback plan (backward_compatible=false with restore_path). Deployed on 2026-12-25; the plan was corrected on 2027-01-02."
---

# DU4 — drop `business_capability` contract migration (deployed)

**Status: deployed.** The release of `b9b96f9849` applied migration 0284 on 2026-12-25
(`docs/evidence/RELEASE-b9b96f98498a9100e40c5ad7c14a1a578d8c70e9.md`). The sections "What was
prepared" and "Verify" are the record of 2026-12-22; `evidence.json` is of that day too.

## What was prepared (2026-12-22)

- **Contract migration:** `migrations/0284_drop_business_capability.sql` — a clean
  `DROP TABLE business_capability;` (no `CASCADE`; the only inbound FK is its own self-parent FK
  in `0145`, and its indexes, policy, constraints, comment and grants fall with the table).
  Renumbered at pickup from the planned `0228`; at the 2026-12-23 merge over main's `0269_tool_timeout_bound_1500.sql` it moved from `0280` to `0281`.
- **Ledger:** `crates/store/src/migrate.rs` carries `(284, "drop business capability")`.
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

`rollback-plan.json` was written before the deploy and was wrong in four places until 2027-01-02:
it had no `prior_digest`, so the product refused it as a rollback step; it gave migration 278 and
generation 276; and it said that nothing was deployed. It now holds what can be shown:

- **Before:** image `sha256:127ac58e…` of `f43fafa3ab`, schema generation 279.
- **After:** image `sha256:554abea0…` of `b9b96f9849`, schema generation 289, which contains 0284.
- **Boundary:** `backward_compatible: false`. An application-only rollback is refused
  (`schema_restore_required` by `RollbackBoundary::decide`).
- **Way back today:** not by restore. The nightly dump is kept three times; the oldest one on the
  backup host is of 2026-12-31 (read on 2027-01-02; the copy at the other site could not be read). A
  restore would also lose everything recorded since the deploy. If the table is ever needed, a new
  migration creates it and fills it from `capability`, where 0187 put every row.
- **Not tested:** neither the restore nor that forward repair was run.

`crates/actions/tests/arch_rollback_plan.rs` puts the file, unchanged, through the product's rule.

## Verify

The script of 2026-12-22 is now `archive/ci-theatre/scripts/ci/tests/arch_drop_business_capability.sh`.

- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.1`
- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.2`
- `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.3`
