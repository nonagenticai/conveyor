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
next contiguous block above the highest number reserved by any active lane branch and records the
block in the **Reserved blocks** table below before adding a migration file. Reserved blocks are
pairwise disjoint, and a lane may add migrations only inside its own reserved block. The block is
reserved for the lane's whole life; unused numbers are released only when the lane merges.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
| `lane/self-development` | `0267`–`0268` | `0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql` |
| `issue/3501-image-broker-timeout` | `0269`–`0269` | `0269_tool_timeout_bound_1500.sql` |
| `issue/3532-image-row-timeout-backfill` | `0270`–`0270` | `0270_tool_row_timeout_backfill.sql` |
| `issue/3538-image-row-timeout-rls-backfill` | `0271`–`0271` | `0271_tool_row_timeout_backfill_rls.sql` |
| `issue/3533-tenant-services-followups` | `0272`–`0272` | `0272_slot_sync_secret_trigger.sql` |
| `issue/3439-jeveration-promotion` | `0273`–`0273` | `0273_jeveration_price.sql` |
| `issue/3392-prompt-parts-preparation` | `0274`–`0277` | `0274_project_tranche_membership_backfill.sql`, `0275_prompt_prepare_policy.sql`, `0276_prompt_compaction_call_role.sql`, `0277_tenant_removal.sql` |
| `issue/3563-timeout-budget-1500` | `0278`–`0279` | `0278_tool_row_timeout_backfill_general.sql`, `0279_capability_agent_timeout_bound_1500.sql` |
| `lane/architecture-buildout` | `0280`–`0289` | `0280_waiver_review_calendar.sql`, `0281_strategy_architecture_join.sql`, `0282_phase_b_business_artifact_types.sql`, `0283_waiver_review_calendar_tenant_fk.sql`, `0284_drop_business_capability.sql`, `0285_phase_d_technology_artifact_types.sql`, `0286_architecture_standard_diagram_types.sql`, `0287_skill_assessment_links.sql`, `0288_capability_domain_vocabulary.sql`, `0289_produce_qc_result.sql` (the lane's block moved from `0278`–`0287` to `0280`–`0289` at the 2026-12-24 sixth merge over main's `0274`–`0279`; `0289` adds the direct `produce.qc` result read model) |
| `issue/3765-turn-idempotency` | `0329`–`0329` | `0329_turn_client_key.sql` (`conversation_turn.client_turn_id` and `request_hash` plus the per-conversation partial unique index for copilot turn idempotency, conveyor#3765) |
| `issue/3728-tranche-reopen` | `0331`–`0331` | `0331_tranche_reopen.sql` (`programme_tranche.authorisation_approval_id` for the governed `tranches.reopen` action, conveyor#3728; renumbered from 0290 to 0329 over the research lane's 0290–0328 at the 2026-12-26 batch-3 merge, then to 0331 over main's 0329 turn-client-key migration at the 2026-12-26 origin/main merge) |
| `lane/architecture-buildout` (renumbered tail) | `0330`–`0330` | `0330_sales_acceptance_invoice_bridge.sql` (the sales-acceptance → ERP invoice bridge; renumbered from 0291 over the research lane's 0290–0328 at the 2026-12-26 batch-3 merge) |
| `lane/research-capability` | `0290`–`0328` | `0290_research_profile.sql`, `0291_research_protocol_corpus.sql`, `0292_research_evidence.sql`, `0293_research_screening.sql`, `0294_research_analysis.sql`, `0295_research_output.sql`, `0296_research_terminology_mapping.sql`, `0297_research_tools.sql`, `0298_research_consumers.sql`, `0299_research_compat.sql`, `0300_research_compat_gaps.sql`, `0301_research_packs.sql`, `0302_research_search_run.sql`, `0303_research_analysis_methods.sql`, `0304_research_analysis_methods_2.sql`, `0305_research_brand_guideline.sql`, `0306_department_industry_name.sql`, `0307_dedupe_cluster_append_only.sql`, `0308_research_vocabularies.sql`, `0309_research_analysis_psa_appraisal.sql`, `0310_research_terminology_mapping_metadata.sql`, `0311_job_industry_key.sql`, `0312_research_screening_conflict_reopen.sql`, `0313_research_immutable_parent_delete.sql`, `0314_research_r19_guards.sql`, `0315_research_r20_gate_guards.sql`, `0316_research_rights_grant.sql`, `0317_research_diagnostic_decision.sql`, `0318_research_output_withdraw.sql`, `0319_research_acceptance_gates.sql`, `0320_research_verification_run.sql`, `0321_research_terminology_release_pin.sql`, `0322_research_proposal_bundle.sql`, `0323_research_field_provenance.sql`, `0324_research_bitemporal.sql`, `0325_research_object.sql`, `0326_research_source_surveillance.sql`, `0327_research_synthesis_survival_methods.sql`, `0328_research_output_guard_publication_fix.sql` (renumbered from the lane's `0247`–`0266` and `0280`–`0298` at the 2026-12-25 merge over main's `0247`–`0266` and `0280`–`0289`) |
| `issue/3835-work-package-lineage-record` | `0332`–`0332` | `0332_wbs_dependency.sql` (`wbs_dependency`, the typed WBS-to-WBS dependency edge table for the work-package `needs` graph, conveyor#3835) |

| `issue/3766-agent-plan-round` | `0333`–`0333` | `0333_surface_action_nonce.sql` (`surface_action_nonce` replay-containment table, composite unique key and RLS, conveyor#3766; renumbered from 0331 over main's 0330 and 0331, then to 0333 over the carrier's 0332 wbs_dependency at the 2026-12-28 carrier merge) |
| `issue/3770-portfolio-truthful` | `0334`–`0334` | `0334_portfolio_recommendation_truth.sql` (portfolio recommendation evidence fingerprint, computed time and acceptance attribution, conveyor#3770; renumbered from 0332, then to 0334) |
| `issue/3771-media-promotion` | `0335`–`0335` | `0335_authoring_promote_provenance.sql` (queued-media promotion claim/lease and provenance columns, conveyor#3771; renumbered from 0333, then to 0335) |
| `issue/3772-slot-sync-replay` | `0336`–`0336` | `0336_slot_sync_replay.sql` (operator replay history, attribution and failed partial index for `slot_sync_outbox`, conveyor#3772; renumbered from 0334, then to 0336) |
| `issue/3769-router-judge` | `0337`–`0337` | `0337_capability_agent_timeout_bound_1560.sql` (`capability_agent.timeout_secs` bound raised 1,500 s → 1,560 s, conveyor#3769 P6; renumbered from 0335, then to 0337) |

The next free number after the reserved blocks is `0338`.
### Observed unmerged migrations pending renumber

The table below records collisions observed on 2026-12-22 on other active lane branches. These
ranges are **not** reserved blocks: they overlap each other and they pre-date this rule, and each
owning lane is pending its own renumber into the next free block above `0331` when it integrates.
Only the **Reserved blocks** table above claims numbers.

| Lane branch | Observed unmerged range | State |
|---|---|---|
| `lane/prompt-management-followup` | `0240`–`0242` | pending renumber |
| `issue/3353-agent-platform-adoption` | `0244`–`0246` | pending renumber |

The latest migration is `0337_capability_agent_timeout_bound_1560.sql`; the next free number is
`0338`.
