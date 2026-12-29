# Migrations

`sqlx` embeds every `*.sql` file here at compile time (`crates/store/src/migrate.rs`). The
server's `migrate` init container applies them before the application starts; the file name's
leading number is the version, and an applied migration is **never edited** — its checksum is
part of the ledger and `sqlx` refuses a changed checksum (`VersionMismatch`). Add a new file
instead.

## Expand/contract is mandatory

Every migration must be **expand/contract**: backward-compatible with the immediately prior
release. The runtime migrator (`crates/store/src/migrate.rs`) takes its tolerance from the one
rule table, `APPLIED_VERSION_RULES` in `crates/domain/src/development.rs`: a successfully
applied version the running binary does not embed is tolerated, so an application-only rollback
can start the prior release against the newer schema (issue #669). That tolerance is only sound
under this obligation:

- **Allowed (expand):** new tables, new nullable columns or columns with defaults, new
  indexes, new constraints that old rows satisfy.
- **Forbidden in one step (contract):** renames, drops, narrowing type changes, and any change
  that makes the prior release's reads or writes fail. Do those in a later release, after the
  previous release no longer runs — split into an expand migration now and a contract migration
  once the old code is gone.

## Rollback across a migration

A deploy's rollback plan records `backward_compatible`, which `RollbackBoundary::decide`
(`crates/domain/src/development.rs`) turns into the one typed boundary decision the deploy gate
and the rollback action both read:

- `true` — the deploy's migrations are additive; an application-only rollback may serve the
  prior digest, and its evidence names **both digests and the applied migration generation**
  (`migration_generation`, the max applied version at deploy time).
- `false` — the deploy contains a non-additive migration; an application-only rollback is
  **refused** (`schema_restore_required`). The plan must name the `restore_path`: restoring the
  database to the matching schema generation through the gated ops path, with the restore
  recorded as the rollback evidence.

The `migrate` init container also re-applies `scripts/grants-runtime.sql` after every run; a
new table is invisible to `conveyor_runtime` until that happens, so never grant from inside a
migration.

## A new file moves one ledger

Adding a migration changes one assertion that pins the embedded set — miss it and the shard that
owns it goes red after the push, not before:

- `crates/store/src/migrate.rs` — the expected `MIGRATOR` vector in
  `embedded_migrations_are_exactly_the_s0_set`; `scripts/check-migration-ledger.py` checks it
  against the files before the push.

`crates/store/tests/s07_schema.rs` carries no list (#1426): it reads the directory at test time
and asserts order, uniqueness, the applied set equal to the directory, and that every version up
to its `KNOWN_MAX` still exists. A migration above `KNOWN_MAX` needs no edit there; deleting one
it knows fails.

A new action moves a third: every registered action needs a sample in
`crates/actions/tests/parity_http_mcp.rs` (`samples(&ctx)`), or the parity sweep names it as
missing.

## Lane migration-number reservations

Parallel lanes in one repository must not pick migration numbers by guesswork. A lane claims the
next contiguous block above the highest number reserved by any active lane branch or the latest
committed migration and records the block in the **Reserved blocks** table below before adding a
migration file. Reserved blocks are pairwise disjoint, and a lane may add migrations only inside
its own reserved block. The block is reserved for the lane's whole life; unused numbers are
released only when the lane merges.

### Reserved blocks

Every block reserved up to `0331` has merged, and the migrations `0267`–`0331` are committed in
this directory. The rows below are the only live reservations. A new lane reserves the next
contiguous block, starting at the next free number stated under the table, before adding a
migration file, and records the block's files here.

| Lane branch | Reserved block | Migration files |
|---|---|---|
| `issue/3835-work-package-lineage-record` | `0332`–`0332` | `0332_wbs_dependency.sql` (`wbs_dependency`, the typed WBS-to-WBS dependency edge table for the work-package `needs` graph, conveyor#3835) |
| `lane/c1-delivery-charter-workspace` | `0338`–`0338` | `0338_run_started_by.sql` (`run.started_by`, the run's starter so a run-scoped delivery gate refuses their decision, conveyor#4371 Batch B finding 3; reserved above Batch A's `0333`–`0337`) |

Merged through `0331_tranche_reopen.sql`. The latest migration is `0338_run_started_by.sql`;
the next free number is `0339`.
