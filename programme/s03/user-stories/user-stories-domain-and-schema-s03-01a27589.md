---
document_id: "01a27589-e0ba-7188-a274-1295eb5d635b"
version: 1
title: "User stories — Domain and schema (S03)"
project: "S03"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:12.596641+00:00"
---

# User stories — Domain and schema (S03)

## Personas

- **The route builder (S04–S06)** — builds routes and actions on the aggregates; must never invent a rule the domain does not hold.
- **The board user** — drags a card between lanes and archives it; sees the refusal when the card type's matrix forbids the move.
- **The worker** — claims a card with a fencing token and must be its only live holder.
- **The approver** — decides a gate and must not double-record the decision.
- **The governance owner (S07)** — transitions a governed asset through draft, review, approval, supersession and archive.
- **The platform operator** — runs `migrate` on a fresh database and on an existing one.
- **The tenancy reviewer** — proves R8: tenancy is typed and the database refuses a forged tenant.
- **The schema reviewer** — second reader; checks all 14 tables against data-arch §2.3/§2.4 line by line.

## Stories

- As a route builder, I want all fourteen aggregates as total Rust functions, so that a route or action never invents a transition rule.
- As a board user, I want a move refused when the card type's matrix has no entry for it, so that lanes are enforced rather than advisory.
- As a board user, I want archive to be one invariant — a stamp that leaves every hot index — so that the board scan cannot carry two archive notions.
- As a worker, I want exactly one live claim per card, renewed with a fence, so that two workers can never both hold the card.
- As an approver, I want one pending approval per (run, gate), so that a decision cannot be recorded twice.
- As a run owner, I want a terminal run to refuse every further transition, so that status history cannot be rewritten.
- As a governance owner, I want a superseded asset to name its successor in the same statement, so that the immediate CHECK cannot be violated.
- As the platform operator, I want one idempotent migration that brings a fresh database and an existing one to the same 14 tables, so that no later slice invents a table.
- As the tenancy reviewer, I want every store function to take a typed `TenantId` under FORCE RLS, so that isolation is the database's refusal and not the caller's memory.
- As the schema reviewer, I want the 14 table bodies to be §2.3/§2.4 column-for-column, so that a deviation is a contract change and not a review finding.

## Scenarios

```gherkin
@verify=S03.1
Scenario: a matrix-permitted move succeeds and a forbidden move is refused with 409
  Given a feature card in an Active list and the delivery project_type row's matrix
  When the card is moved to Waiting
  Then may_move returns Ok(Move)
  And a move from Intake straight to Done returns MoveNotAllowed and 409 card-move-not-allowed
  And an absent card type, row or matrix entry denies

@verify=S03.2
Scenario: an archived card always sits in an archive list
  Given a random sequence of card, list and kind operations
  When a card is archived or restored
  Then archived_at.is_some() implies list.kind is archive
  And restore off a non-archive list is refused

@verify=S03.3
Scenario: thirty-two workers race one card and exactly one is granted
  Given 32 distinct users at the current version for one unleased card
  When each calls claim_card_tx
  Then exactly one returns ClaimGranted with claim_fence and version, and the other 31 return None
  And the holder's same-assignee re-claim and fence renewal succeed while a stranger at the current version is refused
  And a stale-fence completion writes nothing

@verify=S03.4
Scenario: sixteen concurrent approvals leave exactly one pending
  Given a run and gate with no pending approval
  When 16 concurrent insert_approval_tx calls run
  Then one returns Ok and fifteen return ApprovalConflict
  And the pending count for that (run, gate) is 1

@verify=S03.5
Scenario: a terminal run refuses every further transition
  Given a run in succeeded, failed or cancelled
  When transition_run_tx is called with any RunStatus
  Then the domain refuses and the row is unchanged
  And uq_run_live admits at most one live root run per card

@verify=S03.6
Scenario: the card table carries no state or status column
  Given the applied 0002_domain.sql
  When information_schema.columns is queried for table card and column_name in ('state','status')
  Then zero rows return
  And an insta snapshot of serde_json::to_value(&Card) pins the field set
  And grep for the word state in 0002_domain.sql returns 0

@verify=S03.7
Scenario: a runtime session scoped to tenant A cannot see or forge tenant B
  Given rows for tenants A and B in all 14 tables
  When the connection runs as conveyor_runtime with app_current_tenant() = A
  Then B's rows are absent from every one of the 14 tables
  And an insert forged with tenant_id = B fails the WITH CHECK
  And the table owner sees 0 rows under FORCE and a superuser sees both

@verify=S03.8
Scenario: the migration is idempotent and the schema is one transaction
  Given a fresh database
  When migrate runs and then runs a second time
  Then _sqlx_migrations holds two applied rows and the second run exits 0 with that table unchanged
  And the file has 14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY and zero CREATE TYPE statements
```

## Verify

- `@verify=S03.1` — `cargo test -p conveyor-domain board`
- `@verify=S03.2` — `cargo test -p conveyor-domain board` (proptest (a), 256 cases)
- `@verify=S03.3` — `cargo test -p conveyor-store --test claim_race`
- `@verify=S03.4` — `cargo test -p conveyor-store --test approval_race`
- `@verify=S03.5` — `cargo test -p conveyor-store --test transitions`
- `@verify=S03.6` — `psql -tAc "select column_name from information_schema.columns where table_name='card' and column_name in ('state','status')"` (0 rows, connection from DATABASE_MIGRATE_URL); plus `grep -niE '\bstate\b' migrations/0002_domain.sql` (0)
- `@verify=S03.7` — `cargo test -p conveyor-store --test rls_domain`
- `@verify=S03.8` — `cargo run -p conveyor-server -- migrate` twice, then `psql -tAc 'select count(*) from _sqlx_migrations'` (2); `grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` (14); `grep -ci 'create type' migrations/0002_domain.sql` (0)

## Links

- Plan: `docs/plans/slices/S03-domain-schema.md` §3, §5, §6, §7, §9.
- Spec: `docs/SPEC.md` §5.3, §6, §8 S3, §11 R8/R10; `02-DATA-ARCHITECTURE` §2.3/§2.4 and §4.
- Record: `migrations/0002_domain.sql`, `crates/domain/src/`, `crates/store/src/`, `crates/store/tests/`.

## Notes

Reconstructed on 2026-11-28 for standard v4 from the S03 plan and the built tree. S03 has no issue list; the plan is the build record. The scenarios are the plan §7 properties (a)–(d) plus the RLS, card-state and migration gates. No test was re-run for this reconstruction.
