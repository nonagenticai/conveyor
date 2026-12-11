# R09 — The typed evidence ledger

Unit: #1979. Programme rollup: #1940. Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured 2026-12-09. Depends on B04, B06, B07.

## Context

R09 owns BLOG-SPEC §4 (citation discipline), §5 (evidence discipline) and §13 rows 5 and 15, together with the persistence half of §15 steps 2–4. It moves the dossier ledger from the content-addressed document B04's pilot ships to the five typed tables B04 designed — `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence` and `blog_review` — makes the rows authoritative, adds `blog.claims_query` for cross-article reads, and writes the evidence ledger at the review and publish gates. The document is demoted to the export/interchange form and, once the differential test proves the two readers agree, the document reader is deleted.

## Current state

- `blog.dossier_merge` stores a content-addressed document and writes no rows (`crates/actions/src/blog/mod.rs:429-597`; `write_dossier` at `:271-325`). The issue body records it as "document only" (`crates/actions/src/blog/mod.rs:309-380`).
- The module header states the pilot has no `blog_*` table (`crates/actions/src/blog/mod.rs:10-15`); no `blog_*` table exists anywhere under `migrations/` (issue #1979 P5).
- `blog.review_certify` writes no `blog_review` row: it records a rejection through `review.reject` and returns `{publication_state, accepted}` (`crates/actions/src/blog/mod.rs:1032-1098`, P6).
- No `blog_article_evidence` writer exists; publish preparation writes no evidence rows (issue #1979 P6).
- Migrations are sqlx-embedded and expand/contract: the leading number is the version, an applied file is never edited, and a changed checksum is `VersionMismatch` (`migrations/README.md:3-7`); expand adds tables, nullable or defaulted columns, indexes and constraints old rows satisfy, while renames and drops are a later contract migration (`migrations/README.md:9-23`).
- A new table moves one ledger: the expected `MIGRATOR` vector in `crates/store/src/migrate.rs` and `scripts/check-migration-ledger.py` must agree, and `scripts/grants-runtime.sql` is re-applied after every migrate, so a new table is invisible to `conveyor_runtime` until it runs (`migrations/README.md:39-41`, `:45-53`). `migrations/0156_review_item.sql` is the RLS-and-grant exemplar the issue cites (issue #1979 References).
- `blog.start` caps `claim_batches` at three (`crates/actions/src/blog_start.rs:62` `CLAIM_BATCH_CAP = 3`); R07 lifts the cap and R09 must persist the merged rows that replace the fixed batch.

## Target design

One expand migration adds the five tables exactly as B04 § Five typed tables (`docs/plans/blog/B04-dossier-data-model.md:75-132`):

- `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence`, `blog_review`, each with `tenant_id uuid not null default app_current_tenant()`, `ENABLE` and `FORCE ROW LEVEL SECURITY`, and a dossier identity in its unique key. `dossier_id` is the **content-addressed UUID** (`Uuid::new_v5(NAMESPACE_URL, "conveyor:blog.dossier:{tenant}:{sha256}")`), with `dossier_slug` and `document_id` as separate lookup columns; the key on claim and open-question is `unique (tenant_id, dossier_id, stable_id)`, and evidence/review keep their article keys plus `dossier_sha256`. One helper, `dossier_identity(tenant, toml)`, derives the id and sha for every writer and reader.
- The migration is expand-only: new tables, their indexes and constraints, no drop or rename (`migrations/README.md:11-23`).
- Grants: `scripts/grants-runtime.sql` names the five tables; the migrator re-applies it, so no GRANT is issued from inside the migration (`migrations/README.md:39-41`).

Ledger move, in one transaction:

- `blog.dossier_merge` writes the document and the claim/artefact/open-question rows inside the same `PgConnection` transaction the handler already holds (`crates/actions/src/blog/mod.rs:440`), so a failure mid-write leaves neither.
- Row idempotency is the unique key, not a UUID: a repeat merge is `INSERT … ON CONFLICT DO NOTHING`, matching the document's content-addressed UUIDv5 idempotency (`blog/mod.rs:278-284`).
- Readers switch to rows: `blog.dossier_validate`, `blog.check` row 15, `blog.claim_map` and `blog.dossier_slice` read the rows; the TOML is export/interchange only.
- New `blog.claims_query` filters the ledger by `stable_id`, `source_id`, `article_slug`, `kind` (the artefact kind) and `since`, and returns each claim with its dossier and stable id, deterministically ordered.
- `blog.review_certify` writes one `blog_review` row (checklist version, dossier sha, findings); a second identical certify is a no-op against `unique (tenant_id, article_slug, checklist_version, dossier_sha256)`.
- Publish preparation writes `blog_article_evidence` beat-to-claim rows only when a passing `blog_review` row exists, once; with no passing row, publish is refused and no row is written.

After the differential test proves rows and document agree on the pilot dossiers, the document reader (`read_dossier` TOML path) is deleted from every ledger action: `dossier_validate`, `dossier_slice`, `blog.check` row 15 and `blog.claim_map` derive the identity from the bytes they are given and read rows; a missing row set is `dossier_not_merged`, and a sha mismatch is `dossier_sha_mismatch`, never a fallback. The split after the switch: the rows are authoritative for claims, artefacts and open questions; the immutable dossier bytes remain authoritative for `meta` (slug/title/series/RQs) and for the export document, because the evidence schema deliberately has no dossier table. That is one authority per fact, not two readers of the same fact.

## Critical assessment

- **The tables do not exist and no migration ships them.** B04 designed corpus mode but wrote no migration ("Corpus mode is designed, not migrated", `B04-dossier-data-model.md:216-217`); R09 is the migration, not a description of one.
- **Two writes in one transaction is the defect to keep out.** Writing the document and then the rows in separate transactions is exactly what R09.4 forces: the action already owns one `tx`, so the rows and the document must share it or a mid-write failure leaves a half-ledger.
- **RLS is load-bearing, not decoration.** Without `FORCE ROW LEVEL SECURITY` and the `app_current_tenant()` default, tenant B reads tenant A's rows; `0156` is the exemplar to copy, not a new pattern.
- **Idempotency moves from the id to the key.** The document is idempotent because its id is `UUIDv5(tenant, sha256)`; rows have `gen_random_uuid()` primary keys, so the unique key plus `ON CONFLICT DO NOTHING` is the only thing stopping a repeat merge from doubling the ledger.
- **Deleting the document reader before the differential is a regression hidden as cleanup.** The two readers must agree on the pilot dossiers first (R09.5); deleting early removes the evidence of divergence instead of the divergence.
- **Rejected:** a second ledger, a hand-rolled import of the old document ledger (the issue's scope correction forbids "old-ledger import"), and a migration that drops the document column in the same release (that is a later contract migration).

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `migrations/0NNN_blog_evidence.sql` | expand migration (to create) | five tables, tenant RLS, dossier unique keys, indexes |
| `scripts/grants-runtime.sql` | edit | grant the five tables to `conveyor_runtime` |
| `crates/actions/src/blog/mod.rs` `blog_dossier_merge` | edit | rows + document in one `tx`; `ON CONFLICT DO NOTHING` |
| `blog.claims_query` | builtin action (to create) | `{source_id, tenant}` → claims with dossier and stable id |
| `blog_review` writer in `blog.review_certify` | edit | one row per `(article, checklist_version, dossier_sha256)` |
| `blog_article_evidence` writer | edit in publish preparation | passing review → beat-to-claim rows once |
| `crates/store/tests/blog_evidence.rs` | test (to create) | R09.1, R09.2 |
| `crates/actions/tests/blog_evidence.rs` | test (extend) | R09.4–R09.8 |

## Acceptance criteria

```gherkin
Feature: The evidence ledger is typed

  @verify=R09.1
  Scenario: The five tables carry tenant and dossier keys
    Given the new migration
    When it is applied
    Then blog_claim, blog_artefact, blog_open_question, blog_article_evidence and blog_review exist
    And each has tenant_id defaulting to app_current_tenant, forced RLS and a dossier identity in its unique key
    Verify: crates/store/tests/blog_evidence.rs::five_tables_carry_tenant_and_dossier_keys — asserts the five tables, the app_current_tenant default, forced RLS and each unique key.

  @verify=R09.2
  Scenario: A cross-tenant read is refused
    Given rows in tenant A
    When tenant B reads them
    Then zero rows return and an unscoped write is refused by RLS
    Verify: crates/store/tests/blog_evidence.rs::cross_tenant_read_refused — reads as tenant B and asserts zero rows and a refused unscoped write.

  @verify=R09.3
  Scenario: The migration ledger moves together
    Given the new migration file
    When the ledger checks run
    Then the embedded MIGRATOR vector and scripts/check-migration-ledger.py agree
    And scripts/grants-runtime.sql names the five tables
    Verify: python3 scripts/check-migration-ledger.py — compares the embedded MIGRATOR vector with the files and asserts the five table grants.

  @verify=R09.4
  Scenario: Merge writes rows and document together
    Given a typed research reference
    When blog.dossier_merge runs and is then forced to fail mid-write
    Then either both the document and the claim/artefact/open-question rows commit or neither is left
    Verify: crates/actions/tests/blog_evidence.rs::merge_rows_and_document_atomic — forces a mid-write failure and asserts neither the document nor the rows remain.

  @verify=R09.5
  Scenario: The row and document readers agree
    Given the pilot dossiers
    When both readers run
    Then blog.dossier_validate, row 15 of blog.check, blog.claim_map and blog.dossier_slice return identical findings from rows and from the document
    Verify: crates/actions/tests/blog_evidence.rs::row_and_document_readers_agree — asserts identical findings from the rows and from the document.

  @verify=R09.6
  Scenario: Cross-article claim query
    Given two dossiers citing the same source
    When blog.claims_query filters by source_id
    Then both claims return with their dossier and stable ids
    Verify: crates/actions/tests/blog_evidence.rs::claims_query_by_source — asserts both claims, each with its dossier and stable id.

  @verify=R09.7
  Scenario: Certify writes the review row
    Given a passing certify
    When it is recorded
    Then one blog_review row carries the checklist version, dossier sha and findings
    And a second identical certify writes no duplicate
    Verify: crates/actions/tests/blog_evidence.rs::certify_writes_one_review_row — asserts one row, then a second identical certify leaves the count at one.

  @verify=R09.8
  Scenario: Evidence is written only for a certified article
    Given a publish preparation with no passing review row
    When publish is prepared
    Then no blog_article_evidence row is written and publish is refused
    And with a passing row the beat-to-claim rows are written once
    Verify: crates/actions/tests/blog_evidence.rs::evidence_written_only_after_pass — asserts no row and a refusal without a passing review, and one set of rows with it.
```

Verify R09.1: `crates/store/tests/blog_evidence.rs::five_tables_carry_tenant_and_dossier_keys` (to create)
Verify R09.2: `crates/store/tests/blog_evidence.rs::cross_tenant_read_refused` (to create)
Verify R09.3: `python3 scripts/check-migration-ledger.py`
Verify R09.4: `crates/actions/tests/blog_evidence.rs::merge_rows_and_document_atomic` (to create)
Verify R09.5: `crates/actions/tests/blog_evidence.rs::row_and_document_readers_agree` (to create)
Verify R09.6: `crates/actions/tests/blog_evidence.rs::claims_query_by_source` (to create)
Verify R09.7: `crates/actions/tests/blog_evidence.rs::certify_writes_one_review_row` (to create)
Verify R09.8: `crates/actions/tests/blog_evidence.rs::evidence_written_only_after_pass` (to create)

## Dependencies

| Edge | Type | What R09 needs |
|---|---|---|
| B04 | hard | the five table schemas, the stable-id rule and the dossier identity (`B04-dossier-data-model.md:75-132,143-169`) |
| B06 | hard | `blog_review` is written at the review gate; the checklist version and findings shape |
| B07 | hard | the publish gate that writes `blog_article_evidence` only after a passing review |
| R07 | upstream | the merged rows R09 persists are the per-claim research output |
| R08 | upstream | the convergence and certify that produce the `blog_review` verdict |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- Token counting, chunking and a token-budgeted slicer (B08).
- Importing the old document ledger (the issue's scope correction forbids it).
- Widening document content types or the 1 MiB output cap (B08).
- The per-claim research and per-sentence review actions (R07, R08).
- Cross-tenant evidence reuse and publication (B07).
- Forking the site checker; a divergent rule is a Rust defect (B04).

## Open questions

1. **Backfill vs re-merge.** Does the migration backfill the pilot dossiers from their documents, or does the pilot corpus re-merge from source evidence? The issue forbids an old-ledger import, which points to re-merge; the pilot rows then appear only after a fresh `blog.dossier_merge`.
2. **`blog_review` grain.** One row per certify run, or one row per checklist item in `findings` jsonb? Metrics read the per-run jsonb today; a per-item row would change the unique key.
3. **`app_current_tenant()` existence.** The scenarios name an `app_current_tenant` default; `0156` is the exemplar to confirm whether that exact function exists or the estate uses a different name.
4. **`blog.claims_query` scope.** Is the cross-article read tenant-scoped only, or does publication need a tenant-crossing read? The scenario is tenant-scoped.
