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

**Back to a release from before `0346`.**

1. Run the undo script as the schema owner, while the newer release still runs:
   `psql "$DATABASE_URL" --single-transaction -v ON_ERROR_STOP=1 -f scripts/undo-0346-development-step.sql`
   Keep a copy of the script: the revert removes it from the tree.
2. It succeeded: merge the revert at once. Until the earlier release runs everywhere, a pod of the
   newer release that restarts applies `0346` again. Look when the rollout is done:
   `SELECT version FROM _sqlx_migrations WHERE version = 346;` must return no row. If it returns
   one, run the script again; if it stops this time, follow the emergency route.
3. It stopped with `a second attempt is on record`: nothing changed. Write down the projects that
   the error names. If you can wait, keep the newer release and repair forward.

**Emergency: the script stopped and the newer release must go.**

1. Merge the revert without the undo. Leave the rows, the trigger and the ledger row of `0346` as
   they are; the earlier release starts on this schema.
2. The earlier release runs safely. It sees first attempts only and the database refuses a step that
   it adds to a second attempt. Only the projects that the error names are stuck: it cannot merge,
   deploy or close them. Do not finish them by hand.
3. A pod of the newer release that restarts during the rollout finds `0346` applied and changes
   nothing. Only after a successful undo would it apply `0346` again.
4. Repair the newer release and deploy it. The stuck projects go on where they were.

Nothing runs the script by itself. If somebody forgets it, the earlier release is as safe as in the
emergency, and only projects with a second attempt are stuck.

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
| `issue/3766-agent-plan-round` | `0333`–`0333` | `0333_surface_action_nonce.sql` (`surface_action_nonce` replay-containment table, composite unique key and RLS, conveyor#3766; renumbered from 0332 over the carrier's 0332_wbs_dependency at the 2026-12-28 Batch A fold) |
| `issue/3770-portfolio-truthful` | `0334`–`0334` | `0334_portfolio_recommendation_truth.sql` (portfolio recommendation evidence fingerprint, computed time and acceptance attribution, conveyor#3770; renumbered from 0333) |
| `issue/3771-media-promotion` | `0335`–`0335` | `0335_authoring_promote_provenance.sql` (queued-media promotion claim/lease and provenance columns, conveyor#3771; renumbered from 0334) |
| `issue/3772-slot-sync-replay` | `0336`–`0336` | `0336_slot_sync_replay.sql` (operator replay history, attribution and failed partial index for `slot_sync_outbox`, conveyor#3772; renumbered from 0335) |
| `issue/3769-router-judge` | `0337`–`0337` | `0337_capability_agent_timeout_bound_1560.sql` (`capability_agent.timeout_secs` bound raised 1,500 s → 1,560 s, conveyor#3769 P6; renumbered from 0336) |
| `lane/c1-delivery-charter-workspace` | `0338`–`0338` | `0338_run_started_by.sql` (`run.started_by`, the run's starter so a run-scoped delivery gate refuses their decision, conveyor#4371 Batch B finding 3; reserved above Batch A's `0333`–`0337`) |
| `issue/4675-telegram-channel-hardening` | `0339`–`0339` | `0339_telegram_bot_identity.sql` (partial unique index enforcing one active Telegram binding per bot identity across tenants, conveyor#4675) |
| `issue/4713-delivery-authoring` | `0346`–`0346` | `0346_development_step_per_commit.sql` (a second attempt's `development_step` rows carry their commit in the step name, so a reworked change adds its own rows and the previous release never mixes two attempts; undo: `scripts/undo-0346-development-step.sql`, conveyor#4713; `0340`–`0345` are held by open lanes) |
| held for an open lane | `0347`–`0347` | no file yet; the number is given out and not free (conveyor#4626) |
| `issue/4597-standing-project-exit` | `0348`–`0348` | the standing-project declaration table; its file arrives with that lane (conveyor#4597) |

Merged through `0331_tranche_reopen.sql`. The latest migration is `0346_development_step_per_commit.sql`;
the next free number is `0349`.
