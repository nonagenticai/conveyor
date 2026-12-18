## Goal

The MEM-1…MEM-11 memory-system repairs land on `main` through one unit PR with a green compile/lint preflight and the twelve acceptance tests executed, instead of sitting unpushed on one machine.

## Plan / audit source

- `docs/SPEC_V2.md` §4.5, §7.6, §7.7, D20, D28, D36, D85, T8, T12
- `docs/KNOWLEDGE-MEMORY.md` — work-package memory, cold digest, recall and lesson promotion contract
- `docs/design/STUDIO-SPEC.md` § Memory workbench
- `docs/plans/slices/S15-capability-knowledge-memory.md`
- `docs/plans/03-DELIVERY.md` § Issue content contract

## Programme

| Field | Value |
|---|---|
| Tranche | `0` — programme tooling; no project deliverable moves |
| Brief | `docs/plans/03-DELIVERY.md` § Issue content contract |
| ADM phase/plateau | — (no architecture change; memory subsystem schema, store and read models) |
| Benefits | enabling — the memory record other subsystems read (provenance, prune safety, lesson integrity, prompt framing) is sound after eleven measured defects are repaired |

## Claim

| Field | Value |
|---|---|
| Branch | — |
| HEAD | — |
| Session | — |
| Updated | — |
| Adopted-from | — |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/SPEC_V2.md` §4.5, §7.6, §7.7 | main@0f8a645d09 |
| Design | `docs/KNOWLEDGE-MEMORY.md` | main@0f8a645d09 |
| Design | `docs/design/STUDIO-SPEC.md` § Memory | main@0f8a645d09 |
| Contract | `docs/plans/03-DELIVERY.md` § Issue content contract | main@0f8a645d09 |
| Code | `crates/store/src/memory.rs`, `crates/store/src/memory_records.rs`, `crates/store/src/lesson.rs`, `crates/store/src/run.rs`, `crates/store/src/prune.rs`, `crates/store/src/spine.rs` | lane/memory-defects@8a76c5f74f |
| Code | `crates/actions/src/memory/{mod,recall,records,remember,store,digest_rebuild}.rs`, `crates/actions/src/{lesson,review,annotations}.rs`, `crates/actions/src/documents/ingest.rs`, `crates/actions/src/integrations/strata.rs` | lane/memory-defects@8a76c5f74f |
| Code | `apps/server/src/memory_consolidate.rs`, `crates/domain/src/{memory,prompt}.rs`, `apps/web/src/screens/memory.rs` | lane/memory-defects@8a76c5f74f |
| Data | `migrations/0217_active_memory.sql`, `migrations/0218_prune_fk_safety.sql`, `migrations/0219_tenant_memory_store.sql`, `migrations/0220_memory_provenance.sql`, `migrations/0221_lesson_integrity.sql`, `migrations/0222_read_model_indexes.sql` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/memory.rs::superseded_rows_leave_hot_prompt_and_consolidation_while_history_keeps_them` | lane/memory-defects@8a76c5f74f |
| Test | `crates/actions/tests/knowledge_read_models.rs::record_expire_hides_the_record_with_expired_status` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/s16_prune.rs::run_prune_detaches_children_and_evidence_of_an_old_run` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/prompt_catalogue.rs::agent_v2_frames_memory_and_prior_steps_as_untrusted_data` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/memory.rs::two_consecutive_consolidations_produce_one_cumulative_digest` | lane/memory-defects@8a76c5f74f |
| Test | `apps/server/tests/memory_consolidate.rs::concurrent_consolidations_create_one_tenant_store` | lane/memory-defects@8a76c5f74f |
| Test | `crates/actions/tests/knowledge_read_models.rs::recall_drops_stale_cold_hits_with_a_digest_stale_diagnostic` | lane/memory-defects@8a76c5f74f |
| Test | `crates/actions/tests/knowledge_read_models.rs::remember_is_idempotent_by_client_key_and_validates_meta_and_run` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/lesson.rs::blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/lesson.rs::promoting_an_already_promoted_lesson_reprojects_a_deleted_source` | lane/memory-defects@8a76c5f74f |
| Test | `crates/store/tests/memory_records_plan.rs::list_records_plan_uses_tenant_created_indexes_without_subplans` | lane/memory-defects@8a76c5f74f |
| Test | `crates/actions/tests/knowledge_read_models.rs::digest_rebuild_dry_run_then_confirmed_write_and_no_op` | lane/memory-defects@8a76c5f74f |
| Issue | #3044 | open — this unit, adopted and repaired |
| Issue | #3045 | open — sibling conversation-surface lane; related only for migration numbering |

## Baseline

- Code: `main@0f8a645d09ea91e6af8cdeb2a459c6ff755e6a75`, merged into the branch at `7d103ec3b2`; measured 2026-12-18
- Docs: `docs/plans/03-DELIVERY.md` at `main@0f8a645d09` (blob `3d055769afecbad5567fb57157f004be7e88589c`); `docs/SPEC_V2.md` (blob `abd12479aba7429d8644da16c5c9fac133ba317f`); `docs/plans/01-CONTRACT.md` (blob `23b5e2b074780cf489cd21de71462009f149e922`); `docs/plans/02-DATA-ARCHITECTURE.md` (blob `3d36e877a910687e08bfb65db0dc55e6c81ce2e3`); `docs/KNOWLEDGE-MEMORY.md` (blob `4074b8f1768c61acf2533740812713e5b9c9f820`)
- Branch: `lane/memory-defects` at `8a76c5f74f`, local only (not pushed, no upstream); worktree `/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/lane-memory-defects`; base/merge-base `origin/main` `0f8a645d09`; no issue branch yet.
- Main migration head is `0216_process_step_wait_kind.sql`; this branch adds `0217`–`0222`.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1–P8 — MEM-1…MEM-11 implemented | IMPLEMENTED on branch; server binary compiled | branch diff is 99 files, +29,394/−1,163 across store, actions, domain, server, web, docs plus migrations `0217`–`0222`; the server binary built via the sanctioned `cargo-guard` interactive route at `8a76c5f74f`; no local test execution (owner rule) |
| Offline gates at branch head | DONE | `early-gate.sh`, `check-registry-invariants.py --check` (1178 actions), `scripts/ci/tests/registry_gen.sh` (37/37), `check-migration-ledger.py --check` (219 migrations), `check-skills.py --check`, `check-data-architecture.py --check`, `check-data-governance.py --check`, `data_metadata_management.sh`, `build-walk-coverage.py --check --game` (1178 actions, gaps 0), `walk_coverage.sh`, `walk_grounding.sh`, `served-spec-lock.sh --check` (1221 operations), `verify-claims.py --check`, `verify-claims.py --writes`, `action-residuals.py --check`, `ci/tests/test_verify_claims.py` (53 tests), `build-v2-coverage.py --check`, `cargo metadata --locked`, `rustfmt --edition 2024 --check`, `git diff --check` — all exit 0 |
| Compile, lint and executed tests | PARTIAL | the `conveyor` server lib/bin rebuilt with `cargo-guard` at `8a76c5f74f` (lane-unique configs) → exit 0, 5m47s; `served-spec-lock.sh --check` passes against that binary; clippy/all-targets and every test execution remain for `preflight.yml` (first compile/lint verdict) and PR CI |
| Generated artifacts | CURRENT | `served-spec.lock.json` regenerated from the built binary (1221 operations: +`memory.digest_rebuild`, +`memory.record_expire`); walk census re-frozen at 1178 actions with exemptions for the two new actions and a real delivery signer; claims ledger carries both actions as write-class with read-proof evidence from the built server's served manifest and write bindings; `v2-coverage` refreshed |

## User story

As a conveyor operator, I want the eleven MEM-1…MEM-11 memory-system repairs merged behind a compile verdict and executed acceptance tests, so that work-package memory recall, consolidation, lesson promotion and run pruning are sound and durable on `main`.

## Parts and acceptance criteria

### P1 — Active memory: supersession, expiry and status derivation (MEM-1)
`docs/KNOWLEDGE-MEMORY.md` § Cold (semantic recall) · `migrations/0217_active_memory.sql`.
Requirement: one shared active-memory predicate hides superseded, expired and not-yet-valid rows from hot recall, prompt selection, consolidation and cold validation while history stays visible and `memory.record_expire` sets the validity window.

```gherkin
Feature: active work-package memory

  @verify=memdef.1
  Scenario: superseded, expired and not-yet-valid rows leave recall and consolidation while history keeps them
    Given a card with active, superseded, expired and future-valid memory rows
    When prompt selection, hot recall and consolidation read the card
    Then only active rows are selected and the read model keeps every row with its derived status

  @verify=memdef.2
  Scenario: memory.record_expire expires a record and refuses invalid targets
    Given an active memory record
    When memory.record_expire runs on it, or on a lesson or a derived digest row
    Then the record is expired and hidden from recall while a lesson or derived digest is refused 422
```

Verify: `cargo test -p conveyor-store --test memory superseded_rows_leave_hot_prompt_and_consolidation_while_history_keeps_them` — memdef.1
Verify: `cargo test -p conveyor-actions --test knowledge_read_models record_expire_hides_the_record_with_expired_status` — memdef.2

### P2 — Run prune detaches children and evidence (MEM-2)
`migrations/0218_prune_fk_safety.sql` · `crates/store/src/prune.rs`.
Requirement: `run.prune` deletes an old terminal run while detaching surviving evidence (memory, decisions, annotations, coach rows, child runs, workflow steps) instead of failing on a foreign key.

```gherkin
Feature: run retention pruning

  @verify=memdef.3
  Scenario: pruning a run with memory, steps, decisions, annotations, approvals and a child run succeeds
    Given an old terminal run with dependent evidence rows and a child run
    When run.prune runs
    Then the run is deleted, its surviving evidence rows carry null run links, and a pending-gate run is skipped
```

Verify: `cargo test -p conveyor-store --test s16_prune run_prune_detaches_children_and_evidence_of_an_old_run` — memdef.3

### P3 — Prompt framing, bounded selection and manifest (MEM-3)
`docs/SPEC_V2.md` §7.7 · `crates/domain/src/prompt.rs` · `crates/store/src/memory.rs`.
Requirement: memory and prior-step text render inside a data-only block escaped against newlines and headings, prompt selection is bounded in SQL with a capped manifest history and step entries, and the seeded draft `agent@2` names memory and prior steps as untrusted with a character budget.

```gherkin
Feature: prompt compilation memory framing

  @verify=memdef.4
  Scenario: memory and prior-step text cannot break out and the manifest stays bounded
    Given memory and prior-step rows containing newlines or headings and an oversized card history
    When a recipe compiles the prompt
    Then the text renders escaped in the data-only block, history cap and step entries appear in the manifest, and agent@2 enforces its 60,000-character budget
```

Verify: `cargo test -p conveyor-store --test prompt_catalogue agent_v2_frames_memory_and_prior_steps_as_untrusted_data` — memdef.4

### P4 — Cumulative digest and durable consolidation (MEM-4, MEM-5)
`docs/SPEC_V2.md` §7.6 · `apps/server/src/memory_consolidate.rs` · `migrations/0219_tenant_memory_store.sql`.
Requirement: consolidation builds one cumulative digest over all active non-digest rows with byte-safe truncation, content-hash no-op and empty-set retirement, ingests it under a stable retry identity into the tenant's one memory store, and keeps the newest ingest with a guarded best-effort prune.

```gherkin
Feature: cumulative work-package digest

  @verify=memdef.5
  Scenario: consecutive consolidations produce one cumulative digest with truncation metadata and retirement
    Given a card whose active rows grow between consolidations and include multibyte bodies
    When consolidation runs twice or the active set becomes empty
    Then the newest digest covers all active rows, truncation is marked and recorded, unchanged hashes are a no-op, and an empty set writes a retirement marker

  @verify=memdef.6
  Scenario: consolidation is durable and the guarded prune never removes a newer digest
    Given concurrent consolidations of one card and a strata stub modelling prune semantics
    When the jobs run, retry or race
    Then one tenant store and one ingest occur, the committed digest records the newest run, and a stale prune is skipped under the per-card lock
```

Verify: `cargo test -p conveyor-store --test memory two_consecutive_consolidations_produce_one_cumulative_digest` — memdef.5
Verify: `cargo test -p conveyor-server --test memory_consolidate concurrent_consolidations_create_one_tenant_store` — memdef.6

### P5 — Cold-recall consistency and memory write provenance (MEM-6, MEM-7)
`docs/KNOWLEDGE-MEMORY.md` § Recall · `migrations/0220_memory_provenance.sql`.
Requirement: `memory.recall` validates cold hits against the current digest and live active rows with `digest_stale` diagnostics, reserved `conveyor:` source ids are refused on ingest, and memory writes validate run/card/project provenance and are idempotent by `client_key`.

```gherkin
Feature: cold recall and memory write provenance

  @verify=memdef.7
  Scenario: cold recalls drop stale hits and report un-ingested digests while reserved source ids are refused
    Given a card with an older or un-ingested digest and a query naming its memory
    When memory.recall runs, or documents.ingest names a conveyor: source id
    Then stale hits are dropped with digest_stale warnings and the reserved source id is refused

  @verify=memdef.8
  Scenario: memory.remember is idempotent by client key and validates provenance
    Given a memory write with a client_key and run/card/project identifiers
    When the call is repeated or given a blank key or mismatched run
    Then the repeat returns the original row and invalid provenance is refused 422
```

Verify: `cargo test -p conveyor-actions --test knowledge_read_models recall_drops_stale_cold_hits_with_a_digest_stale_diagnostic` — memdef.7
Verify: `cargo test -p conveyor-actions --test knowledge_read_models remember_is_idempotent_by_client_key_and_validates_meta_and_run` — memdef.8

### P6 — Lesson integrity, execution capture and promotion projection (MEM-8, MEM-9)
`docs/SPEC_V2.md` §7.6 · `migrations/0221_lesson_integrity.sql` · `crates/store/src/lesson.rs`.
Requirement: lesson finding-key uniqueness is partial (blank keys allowed, non-blank duplicates conflict 409), failed root runs propose one execution lesson with reopen/adopt semantics, retro evidence counts distinct anchors, and promotion projects an enabled reviewed source passage in the same transaction, repairing missing or stale projections.

```gherkin
Feature: lesson integrity and promotion

  @verify=memdef.9
  Scenario: blank finding keys coexist and duplicate non-blank keys conflict
    Given lessons proposed under one cadence with blank and duplicated finding keys
    When the inserts run and a failed root run records an execution lesson
    Then blank keys coexist, a duplicate non-blank key returns the typed conflict, and one proposed execution lesson is recorded

  @verify=memdef.10
  Scenario: promoting a reviewed lesson projects its source and passage and repairs a missing projection
    Given a reviewed lesson, including an already-promoted one whose source row was deleted or whose passage is stale
    When lessons.promote runs
    Then the lesson, governed asset, source row and reviewed passage commit together and re-projection repairs the projection
```

Verify: `cargo test -p conveyor-store --test lesson blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique` — memdef.9
Verify: `cargo test -p conveyor-store --test lesson promoting_an_already_promoted_lesson_reprojects_a_deleted_source` — memdef.10

### P7 — Memory read-model plans and indexes (MEM-10)
`migrations/0222_read_model_indexes.sql` · `crates/store/src/memory_records.rs`.
Requirement: records-list/get/successors queries apply as-of status derivation, push filters into the arms and use the tenant-created, exclusion and supersession indexes without correlated subplans or a full sort.

```gherkin
Feature: memory read-model query plans

  @verify=memdef.11
  Scenario: the read-model plans use the new indexes with no subplan and no executing sort
    Given a tenant with memory and lesson rows and list/get/successors filters
    When EXPLAIN runs on the production SQL with sequential and bitmap scans disabled
    Then the plans use the 0222 tenant-created indexes, the exclusion index and the supersession index, with no SubPlan and no sort in an executing subtree
```

Verify: `cargo test -p conveyor-store --test memory_records_plan list_records_plan_uses_tenant_created_indexes_without_subplans` — memdef.11

### P8 — Curation actions, registry mirrors and docs (MEM-11)
`docs/design/data/actions.json` · `crates/actions/src/memory/digest_rebuild.rs` · `apps/web/src/screens/memory.rs`.
Requirement: `memory.digest_rebuild` is a dry-run-by-default action that writes after confirm, retries an un-ingested digest, retires an empty active set, and the registry mirrors and documentation list both new actions accurately.

```gherkin
Feature: memory curation and registry surface

  @verify=memdef.12
  Scenario: memory.digest_rebuild previews, confirms, retries and retires
    Given a card with a locally rebuilt or un-ingested digest or no active rows
    When memory.digest_rebuild is invoked as a dry run and then with confirm
    Then the dry run writes nothing, confirm writes or retires the digest, and a repeat is a content-hash no-op
```

Verify: `cargo test -p conveyor-actions --test knowledge_read_models digest_rebuild_dry_run_then_confirmed_write_and_no_op` — memdef.12

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3045 | sibling conversation-surface lane; migration numbering only matters if both land together (`main` head is 0216; this branch carries 0217–0222) | open |
| related | #3046 | open walk coverage issue; no ordering | open |

## Definition of ready

- [x] **Independent** — one branch `lane/memory-defects` carries every MEM-1…MEM-11 file; no `blocked-by`; migrations `0217`–`0222` sit over `main`'s `0216`, and #3045 touches separate crates.
- [x] **Negotiable** — the outcome fixed is the eleven repairs merged with a compile verdict and executed acceptance; delivery decides commit/PR mechanics and any renumbering if `main` advances.
- [x] **Valuable** — closes the measured memory defects (superseded/expired recall, prune FK failure, cumulative digest loss, prompt injection framing, cold-recall staleness, write provenance, lesson promotion/execution capture, read-model plans) in the record other subsystems read.
- [x] **Estimable** — baseline `main@0f8a645d09` and branch `8a76c5f74f`; the changed crates, six migrations and twelve backing tests are named in the branch diff and handoff.
- [x] **Small** — one issue, one branch, one PR; the eleven units share files and migrations and are validated together.
- [x] **Testable** — twelve `@verify=memdef.N` scenarios each bind one changed Rust test tagged in the tree and one executable `cargo test -p … --test …` route.
- [x] Baseline named and the doc blob shas recorded.
- [x] Every spec/plan/code/test reference resolves at its ref; every `#N` resolves.
- [x] Dependencies complete, typed and cited; no `Blocker:` line because the issue is ready.
- [x] One-PR scope, file-disjoint from other ready issues or explicitly sequenced.
- [x] Scope corrections applied — no local compiling `cargo`; `preflight.yml` is the compile verdict; served-spec lock, walk census and claims intake use real artifacts/evidence, never fabricated.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=memdef.1` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test memory superseded_rows_leave_hot_prompt_and_consolidation_while_history_keeps_them` |
| `@verify=memdef.2` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-actions --test knowledge_read_models record_expire_hides_the_record_with_expired_status` |
| `@verify=memdef.3` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test s16_prune run_prune_detaches_children_and_evidence_of_an_old_run` |
| `@verify=memdef.4` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test prompt_catalogue agent_v2_frames_memory_and_prior_steps_as_untrusted_data` |
| `@verify=memdef.5` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test memory two_consecutive_consolidations_produce_one_cumulative_digest` |
| `@verify=memdef.6` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-server --test memory_consolidate concurrent_consolidations_create_one_tenant_store` |
| `@verify=memdef.7` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-actions --test knowledge_read_models recall_drops_stale_cold_hits_with_a_digest_stale_diagnostic` |
| `@verify=memdef.8` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-actions --test knowledge_read_models remember_is_idempotent_by_client_key_and_validates_meta_and_run` |
| `@verify=memdef.9` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test lesson blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique` |
| `@verify=memdef.10` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test lesson promoting_an_already_promoted_lesson_reprojects_a_deleted_source` |
| `@verify=memdef.11` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-store --test memory_records_plan list_records_plan_uses_tenant_created_indexes_without_subplans` |
| `@verify=memdef.12` | pending at PR head (command, result and SHA recorded then) | `cargo test -p conveyor-actions --test knowledge_read_models digest_rebuild_dry_run_then_confirmed_write_and_no_op` |

- [ ] Every scenario passes at the PR head; the table has one row per scenario with filled evidence.
- [ ] `preflight.yml` green at the exact head; PR `ci-public` green; `served-spec.lock.json` regenerated from the built binary or CI artifact.
- [ ] Walk census/map/exemptions and claims intake updated with real evidence only; `gate-affected.sh` run at the exact head; one non-draft PR `Closes #3044` merged.
- [ ] Docs updated; migrations and ledger consistent; action registry mirrors (`actions.json`, `registry.rs`, `parity_http_mcp.rs`, `crates/api/src/lib.rs`) updated.

## Out of scope

- `sources.publish` / capability knowledge pins as a strata pack; lineage subject kinds for memory/lesson; copilot memory context; release-scoped memory policy table; tenant erasure.
- MEM-9 live backfill call for pre-existing promoted lessons (enabler `lessons.promote` re-projection is implemented); optional `0223` FK-supporting indexes; web e2e execution requires the built web app.
- No old-system freeze/dump/shutdown, 348-flow retirement, old-ledger import, 218-item parity or old-service rollback is in scope.

## Deployment prerequisite

No — the schema migrations `0217`–`0222` and code land with the normal release; no separate deployment gate is required for this unit.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Should `agent@2` be activated for existing tenants? | owner | Keep seeded as draft; `agent@1` unchanged; framing is the safety fix. |
| 2 | If `main` advances past 0216 before merge, who renumbers? | delivery | Renumber `0217`–`0222` above the new main head on this branch as prior sessions did. |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=memdef.1` | `cargo test -p conveyor-store --test memory superseded_rows_leave_hot_prompt_and_consolidation_while_history_keeps_them` | pending at PR head | — |
| `@verify=memdef.2` | `cargo test -p conveyor-actions --test knowledge_read_models record_expire_hides_the_record_with_expired_status` | pending at PR head | — |
| `@verify=memdef.3` | `cargo test -p conveyor-store --test s16_prune run_prune_detaches_children_and_evidence_of_an_old_run` | pending at PR head | — |
| `@verify=memdef.4` | `cargo test -p conveyor-store --test prompt_catalogue agent_v2_frames_memory_and_prior_steps_as_untrusted_data` | pending at PR head | — |
| `@verify=memdef.5` | `cargo test -p conveyor-store --test memory two_consecutive_consolidations_produce_one_cumulative_digest` | pending at PR head | — |
| `@verify=memdef.6` | `cargo test -p conveyor-server --test memory_consolidate concurrent_consolidations_create_one_tenant_store` | pending at PR head | — |
| `@verify=memdef.7` | `cargo test -p conveyor-actions --test knowledge_read_models recall_drops_stale_cold_hits_with_a_digest_stale_diagnostic` | pending at PR head | — |
| `@verify=memdef.8` | `cargo test -p conveyor-actions --test knowledge_read_models remember_is_idempotent_by_client_key_and_validates_meta_and_run` | pending at PR head | — |
| `@verify=memdef.9` | `cargo test -p conveyor-store --test lesson blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique` | pending at PR head | — |
| `@verify=memdef.10` | `cargo test -p conveyor-store --test lesson promoting_an_already_promoted_lesson_reprojects_a_deleted_source` | pending at PR head | — |
| `@verify=memdef.11` | `cargo test -p conveyor-store --test memory_records_plan list_records_plan_uses_tenant_created_indexes_without_subplans` | pending at PR head | — |
| `@verify=memdef.12` | `cargo test -p conveyor-actions --test knowledge_read_models digest_rebuild_dry_run_then_confirmed_write_and_no_op` | pending at PR head | — |
