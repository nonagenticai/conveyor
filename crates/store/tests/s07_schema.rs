//! S07 schema: the five requirements tables, `pg_trgm`, the three trigram indexes, tenant
//! isolation and the migration ledger.
//!
//! `cargo test -p conveyor-store --test s07_schema -- --nocapture`.
//!
//! The isolation assertions use the same harness and the same four vantage points as
//! `rls_domain.rs`: the superuser is the positive control (it bypasses RLS), the schema owner
//! with no scope proves FORCE, and `conveyor_runtime` in a scoped transaction is the
//! production read path. Every row here is written as the superuser: the claim under test is
//! the READ side — a row that exists for tenant B is invisible to tenant A.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use sqlx::{AssertSqlSafe, PgConnection, PgPool};
use uuid::Uuid;

/// The three tables `0007_requirements.sql` still owns, alphabetically.
///
/// ⚠️ 2026-11-08: `outline` and `outline_node` were in this list until migration 0011 dropped them — the S00
/// usage inventory measured them at zero (RM toc_* 0 rows, fr project_outlines 0, no `toc` operation in the
/// 348 flows).
const S07_TABLES: [&str; 3] = [
    "principle_conflict",
    "project_request",
    "quality_evaluation",
];

async fn count(pool: &PgPool, sql: String) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect("count")
}

async fn count_tx(conn: &mut PgConnection, sql: String) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(&mut *conn)
        .await
        .expect("count")
}

/// The comma-separated `'name', …` list the two `pg_catalog` probes filter on.
fn table_list() -> String {
    S07_TABLES
        .iter()
        .map(|name| format!("'{name}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// (a) FORCE RLS on all five, (b) `pg_trgm` installed, (c) the three trigram indexes.
#[tokio::test]
async fn the_five_s07_tables_force_rls_and_carry_the_trigram_indexes() {
    let db = support::TestDb::fresh().await;

    // ── (a) ENABLE and FORCE row level security on all five ─────────────────────────────
    let sql = format!(
        "SELECT relname, relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE relname IN ({})
          ORDER BY relname",
        table_list()
    );
    let flags: Vec<(String, bool, bool)> = sqlx::query_as(AssertSqlSafe(sql))
        .fetch_all(&db.super_pool)
        .await
        .expect("read pg_class row-security flags");

    let mut expected: Vec<String> = S07_TABLES.iter().map(|name| (*name).to_owned()).collect();
    expected.sort_unstable();
    let mut found: Vec<String> = flags.iter().map(|(name, _, _)| name.clone()).collect();
    found.sort_unstable();
    assert_eq!(
        found, expected,
        "the five S07 tables must exist; found {found:?}"
    );
    for (table, enabled, forced) in &flags {
        println!("{table}: enable={enabled} force={forced}");
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
    }

    // ── (b) the extension the trigram indexes depend on ─────────────────────────────────
    let trgm: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_extension WHERE extname = 'pg_trgm'")
            .fetch_one(&db.super_pool)
            .await
            .expect("read pg_extension");
    assert_eq!(
        trgm, 1,
        "0007 must install pg_trgm exactly once, saw {trgm}"
    );

    // ── (c) the three gin_trgm_ops indexes, on the right tables ─────────────────────────
    let indexes: Vec<(String, String)> = sqlx::query_as(
        "SELECT indexname, indexdef
           FROM pg_indexes
          WHERE indexname IN ('governed_asset_title_trgm_idx', 'card_name_trgm_idx',
                              'catalogue_entry_label_trgm_idx')
          ORDER BY indexname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_indexes");
    assert_eq!(
        indexes.len(),
        3,
        "all three trigram indexes must exist; found {:?}",
        indexes.iter().map(|(name, _)| name).collect::<Vec<_>>()
    );
    for (name, table) in [
        ("catalogue_entry_label_trgm_idx", "catalogue_entry"),
        ("card_name_trgm_idx", "card"),
        ("governed_asset_title_trgm_idx", "governed_asset"),
    ] {
        let def = indexes
            .iter()
            .find(|(index, _)| index == name)
            .map(|(_, def)| def)
            .unwrap_or_else(|| panic!("{name} is missing from pg_indexes"));
        println!("{name}: {def}");
        assert!(
            def.contains(&format!("ON public.{table} USING gin")),
            "{name} must be a GIN index on {table}: {def}"
        );
        assert!(
            def.contains("gin_trgm_ops"),
            "{name} must use the trigram opclass: {def}"
        );
    }
}

/// (d) A row written for tenant B exists (the superuser sees it) but is invisible to A.
#[tokio::test]
async fn tenant_b_rows_are_invisible_to_tenant_a_in_the_five_s07_tables() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "s07-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "s07-rls-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");

    // With tenant A set, all five tables are empty.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    for table in S07_TABLES {
        let n = count_tx(&mut tx, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(n, 0, "{table} must start empty for A, saw {n}");
    }
    tx.rollback().await.expect("roll back the read scope");

    // A second governed_asset for B, so the conflict names two distinct principles.
    let b_asset_2: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'principle', 'principle-s07-b-2', 'Principle B 2') RETURNING id",
    )
    .bind(b.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a second principle for B");

    // One row for B in each table, AS THE SUPERUSER: the insert raises no error (the
    // superuser is the positive control, exactly as in `rls_domain.rs`).
    sqlx::query(
        "INSERT INTO quality_evaluation (tenant_id, entity_type, entity_id, score)
         VALUES ($1, 'revision', $2, 50)",
    )
    .bind(b.tenant)
    .bind(Uuid::now_v7())
    .execute(&db.super_pool)
    .await
    .expect("insert B's quality_evaluation");
    sqlx::query(
        "INSERT INTO principle_conflict (tenant_id, principle_a_id, principle_b_id, verdict)
         VALUES ($1, $2, $3, 'incompatible')",
    )
    .bind(b.tenant)
    .bind(b.asset)
    .bind(b_asset_2)
    .execute(&db.super_pool)
    .await
    .expect("insert B's principle_conflict");
    sqlx::query(
        "INSERT INTO project_request (tenant_id, external_ref, external_origin)
         VALUES ($1, 'ext-s07-b', 'test')",
    )
    .bind(b.tenant)
    .execute(&db.super_pool)
    .await
    .expect("insert B's project_request");

    // Runtime scoped to A: none of B's rows is visible.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("re-scope a transaction to A");
    for table in S07_TABLES {
        let total = count_tx(&mut tx, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(total, 0, "A must not see B's {table} row, saw {total}");
    }
    tx.rollback().await.expect("roll back the read scope");

    // The schema owner with no scope sees nothing — that is what FORCE buys.
    for table in S07_TABLES {
        let n = count(&db.owner, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(
            n, 0,
            "the owner must see 0 rows of {table} without a scope (FORCE); saw {n}"
        );
    }

    // The superuser control sees exactly one row in each: the rows exist.
    for table in S07_TABLES {
        let n = count(&db.super_pool, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(
            n, 1,
            "the superuser control must see B's {table} row, saw {n}"
        );
    }

    // ⚠️ Everything above also passes when `ENABLE`+`FORCE` is present but the POLICY is
    // missing: PostgreSQL default-denies. So the policy is counted, and the tenant that OWNS
    // the rows reads them back through the runtime role — the two assertions a dropped
    // `CREATE POLICY` cannot survive.
    let policies: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_policies
          WHERE schemaname = 'public' AND policyname = 'tenant_isolation'
            AND tablename = ANY($1)",
    )
    .bind(S07_TABLES)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the policies");
    assert_eq!(
        policies,
        S07_TABLES.len() as i64,
        "every S07 table needs its tenant_isolation policy; a missing one default-denies \
         and would pass every assertion above"
    );

    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("re-scope a transaction to B");
    for table in S07_TABLES {
        let total = count_tx(&mut tx, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(
            total, 1,
            "B must read its own {table} row through the runtime role, saw {total}"
        );
    }
    tx.rollback().await.expect("roll back the read scope");
}

/// (e) The ledger records every shipped migration and never a 0006 (S06a ships none).
///
/// S07 added 7; S08 Part A added 8; S08 Part B adds 9 and its B2 retention slice adds 10.
/// Keep this list in step with the migration directory — its job is to make a wrong or
/// missing migration file visible, not to freeze history.
#[tokio::test]
async fn the_migration_ledger_is_gapless_apart_from_the_reserved_six() {
    let db = support::TestDb::fresh().await;

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("read _sqlx_migrations");
    println!("_sqlx_migrations: {versions:?}");
    assert!(
        versions.contains(&7),
        "0007_requirements.sql must be recorded"
    );
    assert!(
        !versions.contains(&6),
        "version 6 is reserved for S06a, which ships no migration; found {versions:?}"
    );
    assert_eq!(
        versions,
        vec![
            1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
            48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69,
            70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 85, 86, 88, 89, 90, 91, 92, 93,
            94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
            112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128,
            129, 130,
        ],
        "the applied set must be 1,2,3,4,5,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39 — only 6 is a deliberate gap (S06a ships no migration); 19 is S13's workflow table, run.workflow_id and the four run_step trace columns; 20 is S15's five capability/memory tables plus the card_type/process capability columns; 21 is S11's two forward-reference run columns; 22 is S11's kata_executor role, 23 is S06c's two indexes, 24 is S16's inference ledger and prompt audit, 25 is S17's four benchmark tables, 26 is S19's eleven eval tables plus S20's climb and the approval.eval_id sign-off column, 27 is S15's run FKs (0021 runs after 0020, so 0020 cannot declare them), 28 is the tenant role policy, invites, platform admins and the retirement of the owner role, 29 is the climb's report column, 30 is the prompt catalogue (SPEC D27), 31 is S21's per-section/per-prompt budget columns and the role source kind, 32 is S21's declared step outputs for the plan projection, 33 is the train's d23 eval caller, 34 is the train's s18 kata arm, 35 is S13's process tree (procedure→process, the SOP procedure table, process_map, the run tree, step kinds/actors, capability kinds/agent roles, run_step.judge and the bus cursor), 36 is S19's one-shot per-output grade the SOP eval inspection uses, 37 is the run tree's workflow step (a workflow parent's procedure node, 38 is S06d's connector standard (open kinds, channel_action_grant, interaction_dispatch, the service decider kind), 39 is #70's document-output columns (body, card_id, publishable) and their indexes, 40 is T0's organisation spine (industry, the department placement, job_catalogue, job_release, job_binding, the card/run pins and the decision-ladder tables), 41 is #144's runner substrate (runner_run — one row per dispatched attempt — and runner_artefact, the manifest a polled result is checked against); 42 is #156's document workflow (provenance, the publish request, promoted category/unit and the attachment kind); 43 is #160's tenant inference endpoint (the per-tenant destination the executor resolves before the platform env); 44 is T1's plan spine (the plan rows and their actions); 45 is #46's commercial price catalogue (the commercial-equivalent price per model — a platform fact: no tenant column and no RLS); 46 is T2's decision-ladder columns (rung, answer, option-set version, the policy/refinement/laya-config pins, the actor and the approval link); 47 is #265's media price (the non-token unit and its per-unit rate, and the call's own usage_unit/usage_units); 48 is #172's host registry (the bare-metal hosts conveyor may reach through their own fixed-verb agent — also a platform fact, no tenant column and no RLS); 49 is T3's PM job (the baseline's change reference, so a change request and the baseline it advanced cite each other); 50 is #282's approval policy (the tenant's decision whether one destructive action needs an approval, and whether its requester may decide its own gate — a tenant table with RLS, and a missing row is the strict default); 51 is #305's durable tranche-review record (the decision and evidence a review was taken on; 52 is #303's governed retirement path for benefit profiles and tranches (the terminal status and the reason on both rows, and the approved change a profile cites); 53 is #295's per-card append-only claim/fact ledger (ADR 0008); 54 is T9's TOGAF ADM capability (the eleven architecture tables: the typed artefact repository, the profile, the Board, the four contract kinds, compliance and waivers, maturity and skills); 55 is the tool platform; 56 is T10's cadence and tranche rows (the lesson, the demo credit and the tranche authorisation record); 55 is T13\'s tool platform (toolkit, tool, tool_binding and the append-only tool_call ledger); 57 is T4\'s coach records (the interruption with its per-signature open index, and the append-only remedy); 58 is #413\'s §10.3 gaps (procedure.action_text, process_step.action_text — the step table the spec still calls procedure_step — and card.wbs_node_id); 59 is T11's metric threshold configuration and the billing reconciliation record; 60 is T16\'s procedure-ingestion columns (the derived SOP/process source and knowledge-pack provenance, the executable PDDL domain/init/preconditions/effects and the run-step fact state, and the publication approval — no PKO tables, owner decision 2026-11-19); 61 is #508's contract requester (who requested it, so the approver must differ); 62 is S21 step 3's recipe lifecycle, section selector and memory source kind; 63 is #579's async invocation record (the submit/poll surface that lets a caller behind Cloudflare's ~100 s cap wait without holding one response open; 64 is T17's tenant asset authoring (the intake brief, the reviewed draft catalogue and the human review gate); 65 is T19's decision forum (the five meeting tables and the approval_decision participant extension); 66 is T5's kata record, its six Gets and the held-out measurement (the split is CHECKed to test); 67 is T5 P2–P4's open-time measurability gate, the pinned pre-kata procedure version, and the append-only revert and adoption evidence; 68 is T6's development project (the charter, the immutable step evidence, the closure record, the one pending development gate and the approval-policy auto-merge terms); 69 is T8's lesson lifecycle (the independent-evidence CHECK, the proposer/reviewer record and the governed-asset lesson_source source draft); 70 is T15's tool authoring and BYO (the tool_draft governed-asset kind, tool_source, the binding-scoped tool subset, tool_call.binding_id, tool_promotion and the publication quorum); 71 is #656's authored option set and the policy's fire_when (kept verbatim for production's checksum); 80 is #842's tenant feedback row, its triage columns and the tenant-isolation policy; 81 is #859's unit proof policy; 109 renumbers the lane's release layers above main's 80 (0109_release_layers.sql, the SQL unchanged from 0080); 110 renumbers the lane's tool verification above main's 81 (0110_tool_verify.sql), 81 the tool version's verification path, 82 the closed cadence state, 83 the change-impact keys, 85 the programme's shared config, 86 the L1 decision's verified laya provenance (invocation id and request/response hashes), 88 the programme risk register's project-or-programme scope, review date and response, 89 the benefit measurement readings behind a benefit's evaluation, 90 the tool-call resume token, 91 the coach interruption trigger, 92 the typed benefit measurement, 93 the approval-policy approver kind, and 94 the kata union (main's 66/67 plus the lane's kata_candidate and kata_propagation tables, and the lane's pre-registration columns); 95–102 are the lane's U5/T0–T4 migrations (job authority, run kind, work package card, register links, step decisions, laya timeout, status report, ADM E–H); 103 is the option-set union on main's 71 (origin/lifecycle, one 1-based entry store, per-entry refinements and the decision's set pins; the lane-only 87 was retired), 104 is the knowledge-retrieval ledger behind the flow's pack-hit rate (v1-w1c-6), and 105 is the gate-refusal ledger behind the never-refused flag (v1-w4b-5); 72 is #557's per-tool verification declaration and 73 is T19F's forum bindings; 79 is #836 unit-ledger proof subject (0079_lean_proof_unit_ledger.sql); 111 is #962's run-pinned instrument digest (0111_eval_run_instrument_digest.sql, v1-p93-1); 112 is #935's work-package spec (0112_work_package_spec.sql, SPEC_V2 §5.8 D69); 113 is conveyor#975's kata tenant — the improvement loop's own tenant row — and the `target_tenant_id` a kata pins to name the tenant it coaches without writing in it (renumbered above #962's 0111 and, at the merge, #935's 0112; the SQL is unchanged); 114 is #972's agent timeout bound, the capability_agent CHECK raised to the contract's 1200 s ceiling (0114_agent_timeout_bound.sql, renumbered at the merge above #975's 0113; CONTRACT §17 owner ruling 2026-11-29); 115 is #959's 1 MiB composed-output body cap, adopted with the exact bytes production had already applied (0115_document_body_size_1m.sql; #1037), and 116 is #976's contract-test instrument class and its textual threshold (0116_kata_contract_instrument.sql, renumbered at that collision, v1-p119-1); 117 is #1090's Phase C artefact set, seeded non-mandatory (0117_phase_c_artifacts.sql); 118 is #1103's Phase B notation artefact set (0118_phase_b_notation_artifacts.sql); 119 is #1130's T20 U1 position graph — the seat, its authority and delegation rows, and the one chain_of_command ancestry view (0119_organisation_position.sql); 120 is #1099's execution binding — the run's §5.8 scenario plan and the spec version it pinned, and each attempt's own keys (0120_run_scenario_binding.sql, renumbered at the merge above #1130's 0119); 121 is #1141's T20 U3 RACI assignment surface — the per-subject R/A/C/I rows over the position graph, the exactly-one-accountable partial index and the dual-control rule the store enforces (0121_organisation_raci.sql, renumbered at this integration merge above #1099's 0120); 122 is #1169's collaboration layer; 123 is #1257's portfolio hierarchy and 124 its default portfolio; 125 is #1258's andon scope (0125_andon_scope.sql, renumbered above #1257's 0123/0124 at this rebase); 126 is #1212's record snapshot (0126_record_snapshot.sql, renumbered above #1258's 0125 at this merge); 127 is #1313's terminal tranche close (0127_tranche_close.sql); 128 is conveyor#1259 P3's pause-inject-resume nudge — one row per `runs.nudge` call, `pending` -> `injected` at the executor's step boundary, with the tenant-isolation policy (0128_run_nudge.sql, renumbered above #1313's 0127 at this merge); 129 is #1389 P4's archive-exclusion on the two hot card indexes (0129_card_hot_index_archive_exclusion.sql), redefining card_assignee_lease_idx and card_tsv_idx with archived_at IS NULL; 130 is #1388's runbook marker (0130_runbook_marker.sql) — the procedure.runbook column the incident desk reads and the runbook read filters on."
    );
}
