//! R09.1–R09.3: the typed blog evidence ledger's schema, RLS and ledger gates.
//!
//! `cargo test -p conveyor-store --test blog_evidence`.
//!
//! The vantage points are the ones `proof_rls.rs` established: the superuser writes and inspects
//! the catalogue (it bypasses RLS, the positive control), and every assertion about visibility
//! runs as `conveyor_runtime` in a scoped transaction, which is the production read path.

#[path = "support/mod.rs"]
mod support;

use chrono::NaiveDate;
use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, blog_evidence};
use serde_json::json;

const TABLES: [&str; 5] = [
    "blog_claim",
    "blog_artefact",
    "blog_open_question",
    "blog_article_evidence",
    "blog_review",
];

/// 64 hex characters, as every dossier digest check requires.
fn digest(seed: char) -> String {
    seed.to_string().repeat(64)
}

/// A content-addressed dossier id (the UUIDv5 the merge computes) and its human slug.
const DOSSIER_ONE: &str = "11111111-1111-5111-8111-111111111111";
const DOSSIER_TWO: &str = "22222222-2222-5222-8222-222222222222";

fn identity<'a>(id: &'a str, slug: &'a str) -> blog_evidence::DossierIdentity<'a> {
    blog_evidence::DossierIdentity {
        id,
        slug,
        document_id: None,
    }
}

fn claim(stable_id: &str, ordinal: i32, source_id: Option<&str>) -> blog_evidence::NewClaim {
    blog_evidence::NewClaim {
        stable_id: stable_id.to_owned(),
        ordinal,
        claim_text: format!("claim {stable_id}"),
        source_id: source_id.map(str::to_owned),
        chapters: source_id.map(|_| vec!["ch. 12".to_owned()]),
        pages: source_id.map(|_| "pp. 128-131".to_owned()),
        quote: source_id.map(|_| "an hour lost at the bottleneck".to_owned()),
        quote_page: source_id.map(|_| 130),
    }
}

fn artefact(claim_stable_id: &str) -> blog_evidence::NewArtefact {
    blog_evidence::NewArtefact {
        claim_stable_id: claim_stable_id.to_owned(),
        kind: "migration".to_owned(),
        reference: "migrations/0167_blog_evidence.sql".to_owned(),
        observed_date: NaiveDate::from_ymd_opt(2026, 12, 9).expect("a valid date"),
        note: None,
    }
}

fn question(stable_id: &str) -> blog_evidence::NewOpenQuestion {
    blog_evidence::NewOpenQuestion {
        stable_id: stable_id.to_owned(),
        question_text: "is the edition confirmed?".to_owned(),
    }
}

/// @verify=R09.1 — the five tables exist with the tenant default, forced RLS and the dossier keys.
#[tokio::test]
async fn five_tables_carry_tenant_and_dossier_keys() {
    let db = support::TestDb::fresh().await;

    for table in TABLES {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_class row: {error}"));
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");

        let default: Option<String> = sqlx::query_scalar(
            "SELECT column_default FROM information_schema.columns \
              WHERE table_schema = 'public' AND table_name = $1 AND column_name = 'tenant_id'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: tenant_id default: {error}"));
        assert!(
            default
                .as_deref()
                .is_some_and(|value| value.contains("app_current_tenant")),
            "{table}: tenant_id must default to app_current_tenant(), got {default:?}"
        );

        let policies: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies \
              WHERE schemaname = 'public' AND tablename = $1 AND policyname = 'tenant_isolation'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_policies: {error}"));
        assert_eq!(
            policies, 1,
            "{table}: the tenant_isolation policy is missing"
        );

        // The dossier identity is NOT NULL wherever the table carries one.
        let required: Vec<String> = match table {
            "blog_claim" | "blog_open_question" => {
                vec![
                    "dossier_id".to_owned(),
                    "dossier_slug".to_owned(),
                    "dossier_sha256".to_owned(),
                    "stable_id".to_owned(),
                ]
            }
            "blog_review" => vec![
                "dossier_id".to_owned(),
                "dossier_slug".to_owned(),
                "dossier_sha256".to_owned(),
            ],
            _ => Vec::new(),
        };
        if !required.is_empty() {
            let not_null: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM information_schema.columns \
                  WHERE table_schema = 'public' AND table_name = $1 \
                    AND column_name = ANY($2) AND is_nullable = 'NO'",
            )
            .bind(table)
            .bind(&required)
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{table}: dossier columns: {error}"));
            assert_eq!(
                not_null,
                required.len() as i64,
                "{table}: a dossier identity column is missing or nullable"
            );
        }

        // The unique key carries the dossier identity (or the article key on the two satellite
        // tables), and every key naming `claim_id` carries `tenant_id` too (an FK target is not an
        // isolation boundary: FK checks bypass RLS).
        let key: &[&str] = match table {
            "blog_claim" | "blog_open_question" => &["tenant_id", "dossier_id", "stable_id"],
            "blog_artefact" => &["tenant_id", "claim_id", "kind", "ref"],
            "blog_article_evidence" => &["tenant_id", "article_slug", "claim_id", "beat"],
            "blog_review" => &[
                "tenant_id",
                "article_slug",
                "checklist_version",
                "dossier_sha256",
            ],
            other => panic!("unexpected table {other}"),
        };
        // The exact columns and their order, from the unique index itself: a substring match on
        // `pg_get_constraintdef` would accept the wrong column set. `blog_claim` also carries the
        // composite `(tenant_id, id)` unique target its references use, hence the membership test.
        let indexes: Vec<Vec<String>> = sqlx::query_scalar(
            "SELECT array_agg(a.attname ORDER BY k.ord) \
               FROM pg_index i \
               CROSS JOIN LATERAL unnest(i.indkey::smallint[]) WITH ORDINALITY AS k(attnum, ord) \
               JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = k.attnum \
              WHERE i.indrelid = $1::regclass AND i.indisunique AND NOT i.indisprimary \
              GROUP BY i.indexrelid",
        )
        .bind(table)
        .fetch_all(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: unique index columns: {error}"));
        let expected: Vec<String> = key.iter().map(|column| (*column).to_owned()).collect();
        assert!(
            indexes.contains(&expected),
            "{table}: no unique index carries exactly {expected:?}, got {indexes:?}"
        );
    }
}

/// @verify=R09.2 — tenant B reads none of tenant A's rows, and an unscoped write is refused by RLS.
#[tokio::test]
async fn cross_tenant_read_refused() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "blog-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "blog-rls-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");
    let sha = digest('a');

    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    let written = blog_evidence::insert_merged_dossier_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_ONE, "the-goal-is-throughput"),
        &sha,
        &[claim("c01", 1, Some("goldratt-goal-30th"))],
        &[artefact("c01")],
        &[question("q01")],
    )
    .await
    .expect("merge A's dossier");
    assert_eq!(written.claims.len(), 1, "A's merge must return its claim");
    assert_eq!(
        written.artefacts.len(),
        1,
        "A's merge must return its artefact"
    );
    assert_eq!(
        written.open_questions.len(),
        1,
        "A's merge must return its open question"
    );
    tx.commit().await.expect("commit A's dossier");

    // B's scope is blind to A's rows.
    let mut tx = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("scope a transaction to B");
    let b_rows = blog_evidence::read_dossier_tx(&mut tx, tenant_b, DOSSIER_ONE)
        .await
        .expect("read the dossier as B");
    assert!(
        b_rows.claims.is_empty() && b_rows.artefacts.is_empty() && b_rows.open_questions.is_empty(),
        "tenant B must read zero rows from tenant A's dossier"
    );
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM blog_claim")
        .fetch_one(&mut *tx)
        .await
        .expect("count blog_claim as B");
    assert_eq!(visible, 0, "tenant B must see none of tenant A's claims");
    tx.rollback().await.expect("roll back B's read scope");

    // No tenant scope means app_current_tenant() is NULL, so the WITH CHECK never passes.
    let refused = sqlx::query(
        "INSERT INTO blog_claim \
             (tenant_id, dossier_id, dossier_slug, dossier_sha256, stable_id, ordinal, claim_text) \
         VALUES ($1, $2, 'the-goal-is-throughput', $3, 'c99', 9, 'unscoped')",
    )
    .bind(a.tenant)
    .bind(DOSSIER_ONE)
    .bind(&sha)
    .execute(&db.runtime)
    .await;
    assert!(
        refused.is_err(),
        "an unscoped write must be refused by RLS, not inserted"
    );

    // A single-column FK would not hold here: PostgreSQL's FK checks bypass RLS, so a tenant-B
    // row could name tenant A's claim, and A deleting that claim would cascade into B's row.
    // The composite (tenant_id, claim_id) FK must refuse it. Insert a claim as A first.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    let claim_a = sqlx::query_scalar::<_, sqlx::types::Uuid>(
        "INSERT INTO blog_claim \
             (tenant_id, dossier_id, dossier_slug, dossier_sha256, stable_id, ordinal, claim_text) \
         VALUES ($1, $2, 'the-goal-is-throughput', $3, 'c77', 7, 'tenant A claim') \
         RETURNING id",
    )
    .bind(a.tenant)
    .bind(DOSSIER_ONE)
    .bind(&sha)
    .fetch_one(&mut *tx)
    .await
    .expect("insert a claim as tenant A");
    tx.commit().await.expect("commit A's claim");

    // B's insert naming A's claim is refused by the composite FK (SQLSTATE 23503), not merely
    // made invisible by RLS.
    let mut tx = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("scope a transaction to B");
    let refused = sqlx::query(
        "INSERT INTO blog_artefact (tenant_id, claim_id, kind, ref, observed_date) \
         VALUES ($1, $2, 'deployment', 'conveyor#1979', DATE '2026-12-10')",
    )
    .bind(b.tenant)
    .bind(claim_a)
    .execute(&mut *tx)
    .await;
    let sqlstate = refused.as_ref().err().and_then(|error| match error {
        sqlx::Error::Database(error) => error.code().map(|code| code.into_owned()),
        _ => None,
    });
    assert_eq!(
        sqlstate.as_deref(),
        Some("23503"),
        "tenant B must not reference tenant A's claim through the FK, got {refused:?}"
    );
    tx.rollback().await.expect("roll back B's refused insert");

    // The same artefact under tenant A's own scope is accepted.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    let accepted = sqlx::query(
        "INSERT INTO blog_artefact (tenant_id, claim_id, kind, ref, observed_date) \
         VALUES ($1, $2, 'deployment', 'conveyor#1979', DATE '2026-12-10')",
    )
    .bind(a.tenant)
    .bind(claim_a)
    .execute(&mut *tx)
    .await;
    assert!(
        accepted.is_ok(),
        "tenant A must reference its own claim, got {accepted:?}"
    );
    tx.rollback().await.expect("roll back A's artefact insert");
}

/// The typed reads serve the dossier, the cross-article query and the idempotent writers.
#[tokio::test]
async fn typed_reads_and_idempotent_writers() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "blog-reads-a").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let sha_one = digest('a');
    let sha_two = digest('b');

    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");

    let one = blog_evidence::insert_merged_dossier_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_ONE, "article-one"),
        &sha_one,
        &[claim("c01", 1, Some("goldratt-goal-30th"))],
        &[artefact("c01")],
        &[],
    )
    .await
    .expect("merge article one");
    let claim_one = one.claims.first().expect("one claim").id;

    let two = blog_evidence::insert_merged_dossier_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_TWO, "article-two"),
        &sha_two,
        &[claim("c07", 1, Some("goldratt-goal-30th"))],
        &[],
        &[],
    )
    .await
    .expect("merge article two");
    let claim_two = two.claims.first().expect("one claim").id;

    // A repeat merge is a no-op and resolves the same rows.
    let repeat = blog_evidence::insert_merged_dossier_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_ONE, "article-one"),
        &sha_one,
        &[claim("c01", 1, Some("goldratt-goal-30th"))],
        &[artefact("c01")],
        &[],
    )
    .await
    .expect("repeat merge");
    assert_eq!(repeat.claims.len(), 1, "a repeat merge doubles no claim");
    assert_eq!(
        repeat.artefacts.len(),
        1,
        "a repeat merge doubles no artefact"
    );

    // Both dossiers' claims cite the same source, each with its dossier and stable id.
    let citing = blog_evidence::claims_by_source_tx(&mut tx, tenant_a, "goldratt-goal-30th")
        .await
        .expect("claims by source");
    assert_eq!(citing.len(), 2, "both claims citing the source must return");
    assert_eq!(citing[0].dossier_id, DOSSIER_ONE);
    assert_eq!(citing[0].dossier_slug, "article-one");
    assert_eq!(citing[1].dossier_id, DOSSIER_TWO);
    assert_eq!(citing[1].dossier_slug, "article-two");
    assert_eq!(citing[0].stable_id, "c01");
    assert_eq!(citing[1].stable_id, "c07");

    let stable = blog_evidence::claims_by_stable_id_tx(&mut tx, tenant_a, "c07")
        .await
        .expect("claims by stable id");
    assert_eq!(stable.len(), 1, "c07 exists in one dossier");
    assert_eq!(stable[0].dossier_id, DOSSIER_TWO);
    assert_eq!(stable[0].dossier_slug, "article-two");

    // The article read joins through the evidence rows; a second insert is a no-op.
    let first = blog_evidence::insert_article_evidence_tx(
        &mut tx,
        tenant_a,
        "article-one",
        &[blog_evidence::NewArticleEvidence {
            claim_id: claim_one,
            beat: "claim".to_owned(),
        }],
    )
    .await
    .expect("insert evidence");
    assert_eq!(first, 1, "the first evidence insert writes one row");
    let second = blog_evidence::insert_article_evidence_tx(
        &mut tx,
        tenant_a,
        "article-one",
        &[blog_evidence::NewArticleEvidence {
            claim_id: claim_one,
            beat: "claim".to_owned(),
        }],
    )
    .await
    .expect("repeat evidence insert");
    assert_eq!(second, 0, "a repeated evidence insert writes no row");
    let placed = blog_evidence::claims_by_article_tx(&mut tx, tenant_a, "article-one")
        .await
        .expect("claims by article");
    assert_eq!(placed.len(), 1, "article one places one claim");
    assert_eq!(placed[0].beat, "claim");
    assert_eq!(placed[0].claim.stable_id, "c01");

    // The review row is idempotent against its unique key.
    let review = blog_evidence::NewReview {
        article_slug: "article-one".to_owned(),
        checklist_version: "2026-12-07".to_owned(),
        dossier_sha256: sha_one.clone(),
        reviewer: "reviewer@example.test".to_owned(),
        verdict: "pass".to_owned(),
        findings: json!([{"check": "citation", "verdict": "pass"}]),
    };
    let recorded = blog_evidence::insert_review_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_ONE, "article-one"),
        &review,
    )
    .await
    .expect("record review");
    let again = blog_evidence::insert_review_tx(
        &mut tx,
        tenant_a,
        identity(DOSSIER_ONE, "article-one"),
        &review,
    )
    .await
    .expect("repeat review");
    assert_eq!(
        recorded.id, again.id,
        "a repeat certify returns the same row"
    );
    let reviews: i64 = sqlx::query_scalar("SELECT count(*) FROM blog_review")
        .fetch_one(&mut *tx)
        .await
        .expect("count reviews");
    assert_eq!(reviews, 1, "a repeat certify writes no duplicate");

    // A claim from another tenant is refused before any evidence row is written.
    let b = support::seed_tenant(&db.super_pool, "blog-reads-b").await;
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");
    let mut tx_b = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("scope a transaction to B");
    let refused = blog_evidence::insert_article_evidence_tx(
        &mut tx_b,
        tenant_b,
        "article-one",
        &[blog_evidence::NewArticleEvidence {
            claim_id: claim_two,
            beat: "claim".to_owned(),
        }],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(blog_evidence::BlogEvidenceError::UnknownClaim(id)) if id == claim_two
        ),
        "another tenant's claim must not be referenced, got {refused:?}"
    );
    tx_b.rollback().await.expect("roll back B's scope");

    tx.commit().await.expect("commit the reads fixture");
}

/// @verify=R09.3 — the embedded MIGRATOR ledger and the runtime grants agree with the files.
#[test]
fn migration_ledger_check_passes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the repository root is two levels above crates/store");
    let output = std::process::Command::new("python3")
        .arg(root.join("scripts/check-migration-ledger.py"))
        .arg("--check")
        .current_dir(root)
        .output()
        .expect("run scripts/check-migration-ledger.py (is python3 on PATH?)");
    assert!(
        output.status.success(),
        "check-migration-ledger.py --check failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
