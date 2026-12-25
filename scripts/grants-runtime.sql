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
        'produce_qc_result'
    ] LOOP
        IF to_regclass(format('public.%I', append_only_table)) IS NOT NULL THEN
            EXECUTE format(
                'REVOKE UPDATE, DELETE ON TABLE public.%I FROM conveyor_runtime',
                append_only_table
            );
        END IF;
    END LOOP;
END $$;
