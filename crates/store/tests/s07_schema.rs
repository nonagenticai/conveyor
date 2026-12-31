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

use crate::support;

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

/// Unit 5: `eval_subject_kind_check` carries all six members (including `prompt`) and
/// `eval_prompt_subject_pin` requires a prompt subject's `prompt_ref` to be a `<key>@<version>`
/// pin. Existing kinds remain insertable without a prompt_ref.
#[tokio::test]
async fn eval_subject_kind_check_carries_prompt_and_the_pin_rule() {
    let db = support::TestDb::fresh().await;
    let tenant = support::seed_tenant(&db.super_pool, "s07-eval-prompt")
        .await
        .tenant;

    let definitions: Vec<(String, String)> = sqlx::query_as(
        "SELECT conname, pg_get_constraintdef(oid)
           FROM pg_constraint
          WHERE conrelid = 'eval'::regclass
            AND conname IN ('eval_subject_kind_check', 'eval_prompt_subject_pin')
          ORDER BY conname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read eval CHECK constraints");
    let kind_def = definitions
        .iter()
        .find(|(name, _)| name == "eval_subject_kind_check")
        .map(|(_, definition)| definition.clone())
        .expect("eval_subject_kind_check must exist");
    for member in [
        "completions",
        "copilot",
        "process",
        "external",
        "agent_run",
        "prompt",
    ] {
        assert!(
            kind_def.contains(&format!("'{member}'")),
            "eval_subject_kind_check must carry `{member}`: {kind_def}"
        );
    }
    let pin_def = definitions
        .iter()
        .find(|(name, _)| name == "eval_prompt_subject_pin")
        .map(|(_, definition)| definition.clone())
        .expect("eval_prompt_subject_pin must exist");
    assert!(
        pin_def.contains("prompt_ref") && pin_def.contains("subject_kind") && pin_def.contains('@'),
        "the pin CHECK ties prompt_ref to subject_kind='prompt': {pin_def}"
    );

    // Every pre-existing subject kind is still insertable without a prompt_ref.
    for kind in ["completions", "copilot", "process", "external", "agent_run"] {
        let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
            "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
             VALUES ($1, $2, $3, 'completions.create') RETURNING id",
        )
        .bind(tenant)
        .bind(format!("old kind {kind}"))
        .bind(kind)
        .fetch_one(&db.super_pool)
        .await;
        assert!(
            inserted.is_ok(),
            "subject_kind `{kind}` must remain valid: {inserted:?}"
        );
    }

    // A prompt subject without a pin, or with a non-pin spelling, is refused by the CHECK.
    for prompt_ref in [
        None,
        Some("classifier"),
        Some("classifier@0"),
        Some("classifier@01"),
        Some("Classifier@1"),
    ] {
        let refused = sqlx::query(
            "INSERT INTO eval (tenant_id, name, subject_kind, entry_action, prompt_ref)
             VALUES ($1, 'bad prompt', 'prompt', 'completions.create', $2)",
        )
        .bind(tenant)
        .bind(prompt_ref)
        .execute(&db.super_pool)
        .await;
        assert!(
            refused.is_err(),
            "prompt subject prompt_ref {prompt_ref:?} must be refused by eval_prompt_subject_pin"
        );
    }

    // A prompt subject with a proper pin is accepted.
    let accepted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action, prompt_ref)
         VALUES ($1, 'prompt subject', 'prompt', 'completions.create', 'classifier@2')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await;
    assert!(
        accepted.is_ok(),
        "a pinned prompt subject must insert: {accepted:?}"
    );
}

/// (e) The ledger records every shipped migration and never a reserved number (S06a ships no 0006).
///
/// Structural, not a frozen list (#1426): the applied set must be ordered, duplicate-free and
/// exactly the `migrations/` directory's set, and the directory must carry every version it once
/// shipped (the `KNOWN_MAX` ratchet) with no gap outside the reserved numbers. The one ledger a
/// new migration must edit is `crates/store/src/migrate.rs`, kept in step with the files by
/// `scripts/check-migration-ledger.py`; this test is not a second copy, so a stale tree cannot red
/// the queue on a frozen vector here.
///
/// @verify=JPRICE.1 — the embedded ledger and the migrations directory agree, including the
/// Jeveration price migration 0273, above the reserved gaps 0232 and 0247-0266.
#[tokio::test]
async fn the_migration_ledger_is_gapless_apart_from_the_reserved_gaps() {
    let db = support::TestDb::fresh().await;

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("read _sqlx_migrations");
    println!("_sqlx_migrations: {versions:?}");
    let files = migration_file_versions();
    let problems = ledger_problems(&versions, &files, KNOWN_MAX);
    assert!(
        problems.is_empty(),
        "migration ledger: {problems:#?}\napplied: {versions:?}\nfiles:   {files:?}"
    );
    assert!(
        versions.contains(&7),
        "0007_requirements.sql must be recorded"
    );
    assert!(
        !versions.contains(&6),
        "version 6 is reserved for S06a, which ships no migration; found {versions:?}"
    );
}

/// The numbers deliberately absent from the sequence.
///
/// 6 is S06a, which ships no migration. 84 and 87 were the lane's numbers before the #526
/// integration merge renumbered its files above main's; they are retired, not missing.
/// 135–139 ship with the #1590–#1594 lane: 135/136 are the numbers main reserved for it, and
/// its 137–138 renumbered to 138–139 above #1575's 0134 and conveyor#1577's 0137 at the
/// integration merge. 217–222 are reserved for the #3044 memory lane (its migrations
/// 0217–0222); the conversation-surface lane starts at 0223. 262 was skipped during the
/// 2026-12-22 session-23 migration allocation and never shipped (0261 is followed by 0263);
/// it stays reserved so the shipped numbers 0263–0266 keep matching the lane's pins and docs.
/// Reserved numbers stay allowed whether or not the owning lane has landed, so this test is
/// green before and after it. The merged agent-plan round shipped 0333-0337 after main's 0329,
/// 0330 and 0331 and the carrier's 0332_wbs_dependency; 0338_run_started_by.sql (the C1 delivery
/// lane) ships beside them. 0343 and 0344 are reserved permanently (0343 unused and 0344
/// owner_chat abandoned); 0339 is #4692, 0340 WEBSITE-PROSPECTS, 0341 #4616 and 0342 #4618, and
/// new work starts from 0348.
const RESERVED_GAPS: [i64; 12] = [6, 84, 87, 217, 218, 219, 220, 221, 222, 262, 343, 344];

/// Numbers held by another in-flight lane on this branch alone: 0339 is telegram_bot_identity
/// (PR #4692) and 0340 is lead_held_enquiry (project/WEBSITE-PROSPECTS); this lane carries
/// 0341_register_agent_account.sql (0342 #4618 is above the tree's max, not a gap). Remove an
/// entry once that number is on main.
const IN_FLIGHT_GAPS: [i64; 2] = [339, 340];

/// The highest version this test knows when it was written. A migration above it needs no edit
/// here — but every known version below it must exist, so deleting the highest migration file
/// (which leaves a gapless directory and an equal applied set) cannot pass silently.
const KNOWN_MAX: i64 = 130;

/// The versions the `migrations/` directory ships, from `NNNN_description.sql` filenames.
///
/// The test runs from the crate directory; the migration directory is the repository's.
fn migration_file_versions() -> Vec<i64> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    let mut versions: Vec<i64> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .filter_map(|entry| {
            let entry = entry.expect("a migrations directory entry");
            let name = entry
                .file_name()
                .into_string()
                .expect("a UTF-8 migration filename");
            let stem = name.strip_suffix(".sql")?;
            let (version, _) = stem.split_once('_')?;
            Some(version.parse::<i64>().expect("a numeric version prefix"))
        })
        .collect();
    versions.sort_unstable();
    versions
}

/// Migrations 0339 and 0340 still apply after this lane's 0341 has already been applied.
///
/// The branch carries `0341_register_agent_account.sql` while 0339 (telegram_bot_identity,
/// PR #4692) and 0340 (lead_held_enquiry, project/WEBSITE-PROSPECTS) land on their own lanes.
/// Applying a migrator whose top is 0341 first, then the full set including 0339 and 0340 on the
/// same database, must end with all three recorded in version order: 0341 stays applied and the
/// two earlier numbers apply beside it, not above it.
#[tokio::test]
async fn the_migration_order_keeps_0339_and_0340_before_0341() {
    let db = support::TestDb::fresh_at(338).await;
    let repo_migrations = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    // Stage 1: the branch's own migrations (no 0339/0340); 0341 becomes the top.
    let branch = sqlx::migrate::Migrator::new(repo_migrations.as_path())
        .await
        .expect("read the branch migrations");
    branch.run(&db.owner).await.expect("apply through 0341");
    let after_0341: Vec<i64> = sqlx::query_scalar(
        "SELECT version FROM _sqlx_migrations WHERE version >= 330 ORDER BY version",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read the ledger after 0341");
    assert!(after_0341.contains(&341), "0341 is applied: {after_0341:?}");
    assert!(
        !after_0341.contains(&339),
        "0339 is not applied yet: {after_0341:?}"
    );
    assert!(
        !after_0341.contains(&340),
        "0340 is not applied yet: {after_0341:?}"
    );

    // Stage 2: the full set, with the two earlier lanes' files added beside the branch's.
    let dir = std::env::temp_dir().join(format!(
        "conveyor-migration-order-{}-{}",
        std::process::id(),
        Uuid::now_v7().simple()
    ));
    std::fs::create_dir_all(&dir).expect("create the temporary migrations directory");
    for entry in std::fs::read_dir(&repo_migrations).expect("read the repository migrations") {
        let entry = entry.expect("a migration entry");
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|ext| ext.to_string_lossy() == "sql")
        {
            std::fs::copy(&path, dir.join(entry.file_name())).expect("copy the migration");
        }
    }
    for (name, body) in [
        (
            "0339_telegram_bot_identity.sql",
            "-- proof placeholder for 0339 (telegram_bot_identity, PR #4692)\nSELECT 1;\n",
        ),
        (
            "0340_lead_held_enquiry.sql",
            "-- proof placeholder for 0340 (lead_held_enquiry, project/WEBSITE-PROSPECTS)\nSELECT 1;\n",
        ),
    ] {
        std::fs::write(dir.join(name), body).expect("write the earlier lane's migration");
    }
    let full = sqlx::migrate::Migrator::new(dir.as_path())
        .await
        .expect("read the full migrations directory");
    let result = full.run(&db.owner).await;
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("apply 0339 and 0340 beside the applied 0341");

    let tail: Vec<(i64, bool)> = sqlx::query_as(
        "SELECT version, success FROM _sqlx_migrations
          WHERE version IN (339, 340, 341) ORDER BY version",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read the migration ledger tail");
    assert_eq!(
        tail,
        vec![(339, true), (340, true), (341, true)],
        "0339 and 0340 apply beside the already-applied 0341, in version order"
    );
    let top: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version DESC LIMIT 3")
            .fetch_all(&db.super_pool)
            .await
            .expect("read the ledger top");
    assert_eq!(
        top,
        vec![341, 340, 339],
        "the ledger ends with 0341, 0340, 0339"
    );
}

/// The structure the ledger must hold, as named problems (empty means sound).
///
/// Pure, so each rule has a case below that feeds it a synthetic list.
fn ledger_problems(applied: &[i64], files: &[i64], known_max: i64) -> Vec<String> {
    let mut problems = Vec::new();

    if let Some(problem) = ordering_problem("applied", applied) {
        problems.push(problem);
    }
    if let Some(problem) = ordering_problem("migrations/", files) {
        problems.push(problem);
    }

    let mut applied_set = applied.to_vec();
    applied_set.sort_unstable();
    applied_set.dedup();
    if applied_set != files {
        let missing: Vec<i64> = files
            .iter()
            .copied()
            .filter(|version| !applied_set.contains(version))
            .collect();
        let absent: Vec<i64> = applied_set
            .iter()
            .copied()
            .filter(|version| !files.contains(version))
            .collect();
        problems.push(format!(
            "the applied set is not the migrations/ set: on disk but not applied {missing:?}, applied but not on disk {absent:?}"
        ));
    }

    let missing_known: Vec<i64> = (1..=known_max)
        .filter(|version| {
            !RESERVED_GAPS.contains(version)
                && !IN_FLIGHT_GAPS.contains(version)
                && !files.contains(version)
        })
        .collect();
    if !missing_known.is_empty() {
        problems.push(format!(
            "migrations/ is missing versions it once shipped: {missing_known:?}"
        ));
    }

    if let Some(max) = files.iter().copied().max() {
        let gaps: Vec<i64> = (1..=max)
            .filter(|version| {
                !RESERVED_GAPS.contains(version)
                    && !IN_FLIGHT_GAPS.contains(version)
                    && !files.contains(version)
            })
            .collect();
        if !gaps.is_empty() {
            problems.push(format!(
                "migrations/ has a gap above the reserved numbers: missing {gaps:?}"
            ));
        }
    }

    problems
}

/// `Some` when the list is not strictly increasing — which also makes it duplicate-free.
fn ordering_problem(label: &str, versions: &[i64]) -> Option<String> {
    for pair in versions.windows(2) {
        if pair[0] >= pair[1] {
            return Some(format!(
                "{label} is not strictly increasing: {} then {}",
                pair[0], pair[1]
            ));
        }
    }
    None
}

#[cfg(test)]
mod ledger_problems_cases {
    use super::{IN_FLIGHT_GAPS, RESERVED_GAPS, ledger_problems};

    /// The synthetic ceiling the cases ratchet against.
    const KNOWN: i64 = 12;

    /// A small sound set: contiguous from 1, with the reserved numbers absent.
    fn sound() -> Vec<i64> {
        (1..=KNOWN)
            .filter(|version| !RESERVED_GAPS.contains(version) && !IN_FLIGHT_GAPS.contains(version))
            .collect()
    }

    #[test]
    fn a_sound_set_has_no_problems() {
        let set = sound();
        assert_eq!(ledger_problems(&set, &set, KNOWN), Vec::<String>::new());
    }

    #[test]
    fn a_missing_migration_file_names_the_gap() {
        let mut files = sound();
        files.retain(|version| *version != 10);
        let problems = ledger_problems(&files, &files, KNOWN);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("missing") && problem.contains("10")),
            "{problems:#?}"
        );
    }

    #[test]
    fn a_duplicate_version_is_refused() {
        let mut files = sound();
        let last = *files.last().expect("non-empty");
        files.insert(files.len() - 1, last);
        let problems = ledger_problems(&files, &files, KNOWN);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("strictly increasing")),
            "{problems:#?}"
        );
    }

    #[test]
    fn an_applied_version_without_a_file_is_refused() {
        let files = sound();
        let mut applied = files.clone();
        applied.insert(0, KNOWN + 1);
        let problems = ledger_problems(&applied, &files, KNOWN);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("not on disk") && problem.contains("13")),
            "{problems:#?}"
        );
    }

    #[test]
    fn deleting_the_highest_known_migration_is_refused() {
        let mut files = sound();
        files.pop();
        let problems = ledger_problems(&files, &files, KNOWN);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("missing versions it once shipped")),
            "{problems:#?}"
        );
    }

    #[test]
    fn a_migration_above_the_ratchet_needs_no_edit() {
        let mut files = sound();
        files.push(KNOWN + 1);
        let problems = ledger_problems(&files, &files, KNOWN);
        assert_eq!(problems, Vec::<String>::new());
    }
}
