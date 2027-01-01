-- scripts/grants-runtime.sql — re-applied by the `migrate` subcommand AFTER the last
-- migration. A table created by a later slice is otherwise invisible to conveyor_runtime.
--
-- The same block is at the end of 0001_platform.sql so a database migrated by any path is
-- correct once; this file is what keeps it correct after every later migration.
--
-- ORDER MATTERS: the schema-wide GRANT first, then the revokes. Reversed, the GRANT re-grants
-- the append-only columns and the guarantees silently disappear.
GRANT USAGE ON SCHEMA public TO conveyor_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO conveyor_runtime;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO conveyor_runtime;
REVOKE ALL ON _sqlx_migrations FROM conveyor_runtime;
REVOKE UPDATE, DELETE ON audit_event FROM conveyor_runtime;
-- `event` and `action_invocation` are immutable facts: the outbox row is written once and
-- the invocation record is history. DELETE stays on `event` — `event.prune`
-- (and `job.prune` on `job`) deletes by retention.
REVOKE UPDATE ON event FROM conveyor_runtime;
-- S13 (CONTRACT §7): the ONE write an event takes after it is appended is the relay's
-- publication cursor (`published_at`, `bus_stream_id`). Granted at COLUMN level, so the row's
-- topic/type/payload/aggregate stay immutable to the runtime role and a `SET payload = …`
-- remains a permission error. The relay's UPDATE is exactly these two columns
-- (`crates/store/src/bus.rs::mark_published_tx`); widening this list is what would re-open the
-- append-only guarantee this file exists to keep.
GRANT UPDATE (published_at, bus_stream_id) ON event TO conveyor_runtime;
REVOKE UPDATE ON action_invocation FROM conveyor_runtime;
-- No code path deletes a tenant or an app_user; `tenant` is the isolation anchor and
-- `app_user` is the identity the memberships point at. A DELETE grant here is only a way to
-- lose both.
REVOKE DELETE ON tenant, app_user FROM conveyor_runtime;

-- `message` is an append-only fact (data-arch §2.6): a message is written once per send. DELETE
-- stays — message retention prunes one once its deliveries are gone.
-- 2026-11-08: `audience_member` was dropped by migration 0011, so it is no longer named here; a
-- REVOKE against a missing relation makes the post-migration grant pass fail.
REVOKE UPDATE ON message FROM conveyor_runtime;

-- S07: `quality_evaluation` is the append-only score history (S07 §5.5, data-arch §2.7). A
-- re-score INSERTs; nothing edits a past evaluation. UPDATE and DELETE are both withheld —
-- DELETE has no retention path (the table is `ret none`), so a granted DELETE would only be a
-- way to erase the evidence for a number that was published.
REVOKE UPDATE, DELETE ON quality_evaluation FROM conveyor_runtime;

-- `approval_decision` is the recorded quorum: a decision is INSERTed once and read by the
-- status derivation, never edited or erased. (The `approval` row it belongs to is the mutable
-- one; the decision rows are the evidence.)
REVOKE UPDATE, DELETE ON approval_decision FROM conveyor_runtime;

-- `trace_link` is an edge: S07 deletes and recreates one (`trace_links.delete` keeps DELETE),
-- and nothing updates one in place.
REVOKE UPDATE ON trace_link FROM conveyor_runtime;

-- ⚠️ `revision` is deliberately NOT revoked. It looks append-only, but two code paths write it:
-- `model.prune`/`revision` retention DELETEs, and publishing supersedes the previous row with
-- `UPDATE revision SET status = 'superseded'` (`crates/store/src/model.rs:1248`). Revoking
-- either grant would make supersede or retention fail at runtime.

-- T0 (0039): `job_release` is the immutable compiled release (SPEC_V2 §4.4, §10.3). Publishing
-- again writes a NEW row; the only update a live row may take is retirement. The runtime role
-- keeps UPDATE on the three bookkeeping columns only, and no DELETE at all — an application bug
-- cannot rewrite the hash/snapshot that a binding and its runs pin.
REVOKE UPDATE, DELETE ON job_release FROM conveyor_runtime;
GRANT UPDATE (status, version, updated_at) ON job_release TO conveyor_runtime;

-- T13 (0052): `tool_call` is the broker's ledger — one row per call that reached a resolved tool,
-- written once with its input hash and sizes. A call refused by the input schema is recorded too
-- (#2412, 0174): a `refused` row carries the redacted, capped input and no `tool.called` event. A
-- retry INSERTs a new row; nothing edits a past call, and a run's retention removes the link (the
-- FK is ON DELETE SET NULL) rather than the evidence. UPDATE and DELETE are withheld from the
-- runtime role.
REVOKE UPDATE, DELETE ON tool_call FROM conveyor_runtime;

-- T4 (0057): `coach_remedy` is the interruption's one remedy — written once, never edited, and
-- never erased (the card and the interruption carry the history). UPDATE and DELETE are withheld
-- from the runtime role, so an application bug cannot rewrite what the coach decided.
REVOKE UPDATE, DELETE ON coach_remedy FROM conveyor_runtime;

-- T5 (0066): the six Gets and the held-out measurement are the kata's evidence. A Get is written
-- once and the measurement is the number a person adopts against; UPDATE and DELETE are withheld
-- so an application bug cannot rewrite either (the `kata` row carries the mutable stage).
REVOKE UPDATE, DELETE ON kata_get, kata_measurement FROM conveyor_runtime;

-- T5 P2/P3 (0067): the revert and the adoption are append-only evidence — a regression's reason
-- and a person's decision are never edited or erased.
REVOKE UPDATE, DELETE ON kata_revert, kata_adoption FROM conveyor_runtime;

-- T6 (0068): a development project's step evidence and closure record are the audit trail the
-- self-development path is judged on. A step is written once (the unique key says so) and the
-- closure links what was delivered; UPDATE and DELETE are withheld so an application bug cannot
-- rewrite either. The `development_project` charter row stays mutable for its status.
REVOKE UPDATE, DELETE ON development_step, development_closure FROM conveyor_runtime;

-- Delivery proofs (#744, 0076): a certificate is the evidence a gate resolves, so it is written
-- once and never edited. A re-verification re-reads the row; neither UPDATE nor DELETE is granted,
-- because either would make a stored certificate describable as something the prover never said.
REVOKE UPDATE, DELETE ON proof FROM conveyor_runtime;

-- ⚠️ Never name a table here that a migration later than the oldest `TestDb::fresh_at(N)` caller
-- creates, unless it is a REVOKE of an existing table's grant. This file is re-applied by the
-- partial-migration harness against a prior release's schema, so `GRANT … ON <new table>` fails
-- 42P01 (`relation "<table>" does not exist`) in every backfill test below that migration
-- (#1992/#2025: `app_capture` broke the 0124 and 0141 backfills this way). New tables are covered
-- by the schema-wide GRANT at the top; a table that must stay mutable needs no line here — or,
-- as below, the grant must be guarded by `to_regclass` so an earlier schema skips it.
-- R09 (#1979, 0167): the typed blog evidence ledger. The schema-wide GRANT above already covers
-- the five new tables; the explicit block keeps the names in this file so a new table cannot
-- quietly arrive ungranted. UPDATE stays because `blog_open_question.status` is a transition
-- ('open' -> 'resolved' | 'waived'); the other rows are written once and re-inserted with
-- ON CONFLICT DO NOTHING. The runtime grants are re-applied after EVERY migration, including a
-- partial migration in a test that stops before 0167, so each grant is guarded by `to_regclass`:
-- the five tables may not exist yet at that point (conveyor#1979).
DO $$
DECLARE
    evidence_table text;
BEGIN
    FOREACH evidence_table IN ARRAY ARRAY[
        'blog_claim', 'blog_artefact', 'blog_open_question',
        'blog_article_evidence', 'blog_review'
    ] LOOP
        IF to_regclass(format('public.%I', evidence_table)) IS NOT NULL THEN
            EXECUTE format(
                'GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.%I TO conveyor_runtime',
                evidence_table
            );
        END IF;
    END LOOP;
END $$;


-- #2377: the U3/U2 append-only ledger rows; #2779 P3 adds strategy_brand_fact. The schema-wide GRANT above covers these tables;
-- the revokes keep email_send, email_suppression, lead_capture, the coaching conversation ledger,
-- the book email log and the memory record exclusion ledger append-only. Guarded with to_regclass
-- because this file is re-applied after every migration, including partial migrations that stop before 0185.
DO $$
DECLARE
    append_only_table text;
BEGIN
    FOREACH append_only_table IN ARRAY ARRAY[
        'email_send', 'email_suppression', 'lead_capture',
        'book_coaching_conversation', 'book_email_log',
        'strategy_brand_fact', 'lead_qualification', 'lead_handover',
        'memory_record_exclusion',
        -- T6 (conveyor#3177): the GitHub channel's fact history is the record of every previous
        -- fact; it is append-only, so an application bug cannot rewrite or erase history.
        'github_fact_history',
        -- C1-D1 #3342 (0250) and Wave E 2026-12-22 local build-out (0248): append-only
        -- mechanism records keep history immutable for the runtime role.
        'improvement_baseline', 'sdr_conversation_export', 'sdr_qualification', 'sdr_handover',
        'contact_company_link', 'gtm_run_step', 'gtm_measurement',
        -- Session 21 (2026-12-22 local build-out): append-only diagnostics, sequence step and
        -- execution ledgers, persisted knowledge leaf ids, typed CRM lead links and proposal
        -- claim/line records keep history immutable for the runtime role.
        'campaign_diagnostic', 'demand_sequence_step', 'demand_sequence_step_execution',
        'knowledge_retrieval_leaf', 'lead_link', 'sales_proposal_claim', 'sales_proposal_line',
        -- Session 23 (2026-12-22 local build-out): the append-only campaign budget
        -- crossing link, campaign lifecycle transition log, campaign targets/members.
        'campaign_budget_approval', 'campaign_transition', 'campaign_target', 'campaign_member',
        -- Session 23 second batch (2026-12-22): pricing quotes/lines/templates and acceptance
        -- events, campaign performance reports and discovery records are append-only by trigger.
        'sales_quote', 'sales_quote_line', 'sales_document_template',
        'sales_proposal_acceptance', 'sales_contract_acceptance',
        'campaign_performance_report', 'discovery_record',
        -- Session 28 (GTM G3, migration 0289): direct produce.qc invocation results are
        -- append-only by trigger; the runtime role may insert but never rewrite.
        'produce_qc_result',
        -- R2 of the research capability (0248): a registered bibliographic source record is a
        -- fact; a correction is a new record, never an edit.
        'research_source',
        -- R3 of the research capability (0249): an evidence location and a claim->evidence link
        -- are facts pinned by a content hash; a correction is a new row, never an edit.
        'research_evidence', 'research_claim_evidence',
        -- R7 of the research capability (0253): a terminology mapping is immutable; a changed
        -- mapping is a new mapping claim.
        'research_terminology_mapping',
        -- R8 of the research capability (0254): a search strategy, an extraction proposal and
        -- an appraisal draft are append-only proposal records; a change is a new row.
        'research_search_strategy', 'research_extraction_proposal', 'research_appraisal_draft',
        -- R9-A of the research capability (0255): a strategy claim's citation of an accepted
        -- research claim or evidence row is a fact; a change is a new citation.
        'strategy_claim_research',
        -- R20-A of the research capability (0279): a rights grant is an append-only override
        -- row; a changed grant is a new row and the latest one wins.
        'research_rights_grant',
        -- R20-C of the research capability (0280): a diagnostic decision is an append-only
        -- verdict on one analysis run; the latest row wins.
        'research_diagnostic_decision',
        -- R20-P of the research capability (0282): the extraction acceptance and appraisal
        -- judgement outcomes of the two human-only phase gates are append-only facts.
        'research_extraction_acceptance', 'research_appraisal_judgement',
        -- R20-Q of the research capability (0283): a verification pass over a hash-pinned
        -- evidence set is an append-only fact.
        'research_verification_run',
        -- R20-M of the research capability (0286): a field-provenance row is an append-only
        -- fact; a corrected provenance is a new row.
        'research_field_provenance',
        -- R20-G of the research capability (0288): a study grouping and its members are
        -- append-only facts.
        'research_object', 'research_object_member',
        -- R20-K of the research capability (0289): a surveillance check is an append-only fact.
        'research_surveillance_check',
        -- #4773 (0349): an erasure's receipt, its plan and the fingerprint of an erased address are
        -- append-only facts; `lead_erasure_apply_locked` alone marks the receipt as applied.
        'lead_erasure', 'lead_erasure_item', 'erased_address_fingerprint'
    ] LOOP
        IF to_regclass(format('public.%I', append_only_table)) IS NOT NULL THEN
            EXECUTE format(
                'REVOKE UPDATE, DELETE ON TABLE public.%I FROM conveyor_runtime',
                append_only_table
            );
        END IF;
    END LOOP;
END $$;

-- R1 of the research capability (0247): a research profile version is an immutable definition.
-- The only in-place transition is the lifecycle columns (`status`, the activation stamps, the
-- optimistic `version` and `updated_at`), so the runtime role keeps UPDATE on those columns only
-- and no DELETE — an application bug cannot rewrite a definition a project pinned. Guarded by
-- to_regclass because this file is re-applied after every migration, including partial
-- migrations that stop before 0247.
DO $$
BEGIN
    IF to_regclass('public.research_profile_version') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_profile_version FROM conveyor_runtime;
        GRANT UPDATE (status, activated_by, activated_at, version, updated_at)
            ON TABLE public.research_profile_version TO conveyor_runtime;
    END IF;
END $$;

-- R2 of the research capability (0248): a protocol version is an immutable statement (the
-- runtime keeps UPDATE on the lock lifecycle columns only); a corpus version's content is the
-- seal (`status`, `member_hashes`, `content_hash`, the seal stamps), frozen by the
-- `research_corpus_version_sealed_immutable` trigger once sealed; a corpus member cannot be
-- deleted. Guarded by to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_protocol_version') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_protocol_version FROM conveyor_runtime;
        GRANT UPDATE (status, locked_by, locked_at, approval_id, version, updated_at)
            ON TABLE public.research_protocol_version TO conveyor_runtime;
    END IF;
    IF to_regclass('public.research_corpus_version') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_corpus_version FROM conveyor_runtime;
        GRANT UPDATE (status, member_hashes, content_hash, sealed_by, sealed_at, version, updated_at)
            ON TABLE public.research_corpus_version TO conveyor_runtime;
    END IF;
    IF to_regclass('public.research_corpus_member') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_corpus_member FROM conveyor_runtime;
    END IF;
END $$;

-- R-hardening (0270): the identity parent rows cascade `ON DELETE CASCADE` to the immutable
-- version rows (`research_profile_version`, `research_protocol_version`,
-- `research_corpus_version`). The runtime role holds no DELETE on the three parent identities,
-- so an application bug cannot erase pinned version history through a parent cascade; the 0270
-- BEFORE DELETE triggers refuse the cascade at the database too. Guarded by to_regclass for
-- partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_profile') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_profile FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_protocol') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_protocol FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_corpus') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_corpus FROM conveyor_runtime;
    END IF;
END $$;

-- R3 of the research capability (0249): an observation and a claim have immutable content; the
-- runtime keeps UPDATE on the lifecycle columns only (state, the acceptance/rejection/supersede
-- stamps, the optimistic `version` and `updated_at`) and no DELETE — an application bug cannot
-- rewrite an accepted row, and a correction is a superseding row. The `research_*_immutable`
-- triggers refuse a content rewrite or an illegal transition at the database too. Guarded by
-- to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_observation') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_observation FROM conveyor_runtime;
        GRANT UPDATE (state, accepted_by, accepted_at, approval_id, rejected_by, rejected_at,
                      rejection_reason, superseded_by, superseded_at, supersede_approval_id,
                      version, updated_at)
            ON TABLE public.research_observation TO conveyor_runtime;
    END IF;
    IF to_regclass('public.research_claim') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_claim FROM conveyor_runtime;
        GRANT UPDATE (state, accepted_by, accepted_at, approval_id, rejected_by, rejected_at,
                      rejection_reason, superseded_by, superseded_at, supersede_approval_id,
                      version, updated_at)
            ON TABLE public.research_claim TO conveyor_runtime;
    END IF;
END $$;

-- R4 of the research capability (0250): screening decisions, adjudications, scores, the
-- completion result and the dedupe members/resolutions are append-only facts; the assignment,
-- conflict and policy rows move only through their lifecycle columns (the migration's rewrite
-- triggers refuse the rest), and neither they nor the dedupe clusters are deleted. The dedupe
-- cluster keeps UPDATE: resolving a cluster locks its row with `SELECT ... FOR UPDATE` (which
-- PostgreSQL's privilege check requires UPDATE) while the 0264 rewrite trigger refuses every
-- actual write; DELETE stays revoked. Guarded by to_regclass for partial migrations.
DO $$
DECLARE
    append_only_table text;
BEGIN
    FOREACH append_only_table IN ARRAY ARRAY[
        'research_screening_decision', 'research_screening_adjudication',
        'research_screening_score', 'research_screening_result',
        'research_dedupe_member', 'research_dedupe_resolution'
    ] LOOP
        IF to_regclass(format('public.%I', append_only_table)) IS NOT NULL THEN
            EXECUTE format(
                'REVOKE UPDATE, DELETE ON TABLE public.%I FROM conveyor_runtime',
                append_only_table
            );
        END IF;
    END LOOP;
    IF to_regclass('public.research_screening_assignment') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_screening_assignment FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_screening_conflict') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_screening_conflict FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_screening_policy') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_screening_policy FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_dedupe_cluster') IS NOT NULL THEN
        REVOKE DELETE ON TABLE public.research_dedupe_cluster FROM conveyor_runtime;
    END IF;
END $$;

-- R5 of the research capability (0251): an analysis specification is a content-addressed
-- immutable definition and an analysis run is an append-only execution record with its
-- manifest; neither is edited, so the runtime role holds no UPDATE and no DELETE on either.
-- Guarded by to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_analysis_spec') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_analysis_spec FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_analysis_run') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_analysis_run FROM conveyor_runtime;
    END IF;
END $$;

-- R6 of the research capability (0252): a research output freezes its snapshot and template at
-- insert; the runtime keeps UPDATE on the lifecycle columns only (the compile and publish
-- stamps) and no DELETE, and the `research_output_guard` trigger refuses the rest. Guarded by
-- to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_output') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_output FROM conveyor_runtime;
        GRANT UPDATE (status, documents, artifact_hash, manifest, manifest_hash,
                      governed_asset_id, publication_approval_id, published_by, published_at,
                      supersedes_id, withdrawn_by, withdrawn_at, withdraw_reason, updated_at)
            ON TABLE public.research_output TO conveyor_runtime;
    END IF;
END $$;

-- R9-B of the research capability (0256): an import batch, its records and an export bundle are
-- append-only; the runtime role holds no UPDATE and no DELETE on any of the three. Guarded by
-- to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.research_import_batch') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_import_batch FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_import_record') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_import_record FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_export') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_export FROM conveyor_runtime;
    END IF;
END $$;

-- R12 of the research capability (0257): an evidence snapshot and a dedupe run are append-only;
-- the runtime role holds no UPDATE and no DELETE on either. Guarded by to_regclass for partial
-- migrations.
DO $$
BEGIN
    IF to_regclass('public.research_evidence_snapshot') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_evidence_snapshot FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_dedupe_run') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_dedupe_run FROM conveyor_runtime;
    END IF;
END $$;

-- R13-A of the research capability (0258): an installed capability pack is append-only; the
-- runtime role holds no UPDATE and no DELETE on the row. Guarded by to_regclass for partial
-- migrations.
DO $$
BEGIN
    IF to_regclass('public.research_pack') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_pack FROM conveyor_runtime;
    END IF;
END $$;

-- R13-B of the research capability (0259): an executed search-strategy run is append-only; the
-- runtime role holds no UPDATE and no DELETE on the row. Guarded by to_regclass for partial
-- migrations.
DO $$
BEGIN
    IF to_regclass('public.research_search_run') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_search_run FROM conveyor_runtime;
    END IF;
END $$;

-- R15-D of the research capability (0262): the brand-fact research citation link and the
-- ordinary guideline registry are append-only; the runtime role holds no UPDATE and no DELETE
-- on either row. Guarded by to_regclass for partial migrations.
DO $$
BEGIN
    IF to_regclass('public.strategy_brand_fact_research') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.strategy_brand_fact_research FROM conveyor_runtime;
    END IF;
    IF to_regclass('public.research_guideline') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.research_guideline FROM conveyor_runtime;
    END IF;
END $$;

-- conveyor#3772 (0336_slot_sync_replay.sql): the attempt/replay history is append-only; the
-- runtime role holds no UPDATE and no DELETE on a history row. Guarded by to_regclass for
-- partial migrations.
DO $$
BEGIN
    IF to_regclass('public.slot_sync_outbox_history') IS NOT NULL THEN
        REVOKE UPDATE, DELETE ON TABLE public.slot_sync_outbox_history FROM conveyor_runtime;
    END IF;
END $$;
