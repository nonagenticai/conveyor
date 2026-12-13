//! #2423 P1 — the `proofs` snapshot family: deterministic, tenant-scoped, and explicit.
//!
//! @verify=CATA-CERT — a certificate row carries its subject, specification digest, theorem,
//! verdict, trust, link grade, link and certificate digest; the family is byte-identical across
//! two runs over one database.
//!
//! `cargo test -p conveyor-pack --test proofs_family`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

use std::path::Path;

use conveyor_pack::snapshot::{SnapshotArgs, run_with_pool};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn args(out: &Path, tenant: &str) -> SnapshotArgs {
    SnapshotArgs {
        tenant: tenant.to_owned(),
        out: out.to_path_buf(),
        outputs_dir: None,
        generated_at: Some("2026-12-13T00:00:00Z".to_owned()),
        // Absent: `read_issues` publishes an empty registry, which this family does not read.
        issues: out.join("issues.json"),
        conformance: None,
        feedback_url: "https://example.test/feedback".to_owned(),
        database_url: None,
        git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        build_time: None,
        manifest_only: false,
    }
}

fn digest(seed: char) -> String {
    seed.to_string().repeat(64)
}

/// One certificate for `tenant`, written as the superuser (fixtures bypass RLS).
async fn seed_proof(
    pool: &sqlx::PgPool,
    tenant: Uuid,
    subject: Uuid,
    seed: char,
    grade: &str,
    created_at: &str,
) {
    sqlx::query(
        "INSERT INTO proof (tenant_id, subject_type, subject_id, spec_name, spec_sha256,
                            facts_canonical, facts_sha256, lean_source, theorem, trust, verdict,
                            computation_time_ms, idempotency_key, certificate_sha256,
                            link_grade, link, created_at)
         VALUES ($1, 'card', $2, 'docs/SPEC_V2.md', $3,
                 '{\"cards\":[]}', $3, 'theorem delivery : True := by trivial', 'delivery',
                 'kernel', 'proven', 12.5, $4, $5, $6, $7, $8::timestamptz)",
    )
    .bind(tenant)
    .bind(subject)
    .bind(digest('f'))
    .bind(format!("invocation-{seed}"))
    .bind(digest(seed))
    .bind(grade)
    .bind(serde_json::json!({"kind": "lake_build", "ref": format!("sha256:{seed}")}))
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed proof");
}

/// The wrapper `snapshot.js` as JSON.
fn wrapper(out: &Path) -> Value {
    let text = std::fs::read_to_string(out.join("snapshot.js")).expect("snapshot.js");
    let body = text
        .strip_prefix("window.CONVEYOR_SNAPSHOT = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .expect("the wrapper's exact shape");
    serde_json::from_str(body).expect("the wrapper is JSON")
}

#[tokio::test]
async fn the_proofs_family_carries_every_column_and_is_deterministic() {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('nonagentic', 'Nonagentic')")
        .execute(&db.super_pool)
        .await
        .expect("tenant");
    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'nonagentic'")
        .fetch_one(&db.super_pool)
        .await
        .expect("the tenant id");

    // A second tenant's certificate must never reach this tenant's family. It is seeded as the
    // superuser (bypassing RLS); the extra run at the end of this test uses that same bypassing
    // pool, so the `WHERE tenant_id` clause — not the row-level policy — is what keeps it out.
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('other', 'Other')")
        .execute(&db.super_pool)
        .await
        .expect("the other tenant");
    let other: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'other'")
        .fetch_one(&db.super_pool)
        .await
        .expect("the other tenant id");
    seed_proof(
        &db.super_pool,
        other,
        Uuid::now_v7(),
        'e',
        "extracted",
        "2026-12-13T00:00:09Z",
    )
    .await;

    // All three grades, so the family is proven to carry the grade rather than a default.
    let subject = Uuid::now_v7();
    seed_proof(
        &db.super_pool,
        tenant,
        subject,
        'a',
        "assumed",
        "2026-12-13T00:00:01Z",
    )
    .await;
    seed_proof(
        &db.super_pool,
        tenant,
        subject,
        'b',
        "traced",
        "2026-12-13T00:00:02Z",
    )
    .await;
    seed_proof(
        &db.super_pool,
        tenant,
        subject,
        'c',
        "extracted",
        "2026-12-13T00:00:03Z",
    )
    .await;

    let first = std::env::temp_dir().join(format!("conveyor-proofs-family-a-{}", Uuid::now_v7()));
    let second = std::env::temp_dir().join(format!("conveyor-proofs-family-b-{}", Uuid::now_v7()));
    for dir in [&first, &second] {
        std::fs::create_dir_all(dir).expect("snapshot dir");
    }

    run_with_pool(&db.runtime, args(&first, "nonagentic"))
        .await
        .expect("the first snapshot");
    run_with_pool(&db.runtime, args(&second, "nonagentic"))
        .await
        .expect("the second snapshot");

    let first_bytes = std::fs::read(first.join("proofs.json")).expect("the first proofs.json");
    let second_bytes = std::fs::read(second.join("proofs.json")).expect("the second proofs.json");
    assert_eq!(
        first_bytes, second_bytes,
        "two runs over one database are byte-identical"
    );

    let family: Value = serde_json::from_slice(&first_bytes).expect("proofs.json is JSON");
    assert_eq!(family["schema"], "design-snapshot/v1");
    assert_eq!(family["generated_at"], "2026-12-13T00:00:00Z");
    let certificates = family["certificates"]
        .as_array()
        .expect("a certificates array");
    assert_eq!(certificates.len(), 3, "one row per certificate");
    assert!(
        certificates
            .iter()
            .all(|row| row["certificate_sha256"] != digest('e')),
        "another tenant's certificate must never appear in this tenant's family"
    );

    // Run once more as the SUPERUSER, which bypasses row-level security: with the policy out of
    // the way, only the query's own `WHERE tenant_id` can keep the other tenant out. This run is
    // what makes the clause load-bearing; the runtime runs above additionally exercise the policy.
    let bypass = std::env::temp_dir().join(format!("conveyor-proofs-family-c-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&bypass).expect("snapshot dir");
    run_with_pool(&db.super_pool, args(&bypass, "nonagentic"))
        .await
        .expect("the bypassing snapshot");
    let bypass_family: Value =
        serde_json::from_slice(&std::fs::read(bypass.join("proofs.json")).expect("proofs.json"))
            .expect("proofs.json is JSON");
    let bypass_certificates = bypass_family["certificates"]
        .as_array()
        .expect("a certificates array");
    assert_eq!(
        bypass_certificates.len(),
        3,
        "the WHERE clause, not the policy, keeps the other tenant out"
    );
    assert!(
        bypass_certificates
            .iter()
            .all(|row| row["certificate_sha256"] != digest('e')),
        "another tenant's certificate must never appear even with RLS bypassed"
    );

    // Newest first (the extracted row at :03 precedes the assumed row at :01).
    assert_eq!(
        certificates
            .iter()
            .map(|row| row["link_grade"].as_str().expect("a grade"))
            .collect::<Vec<_>>(),
        ["extracted", "traced", "assumed"],
    );

    // Every row carries the contract's columns and no source/facts body.
    for row in certificates {
        for key in [
            "subject_type",
            "subject_id",
            "spec_name",
            "spec_sha256",
            "theorem",
            "verdict",
            "trust",
            "link_grade",
            "link",
            "certificate_sha256",
            "created_at",
        ] {
            assert!(
                row.get(key).is_some(),
                "a certificate row is missing {key}: {row}"
            );
        }
        assert!(
            row.get("lean_source").is_none(),
            "no Lean source body: {row}"
        );
        assert!(
            row.get("facts_canonical").is_none(),
            "no canonical facts body: {row}"
        );
    }

    // The manifest names the family and hashes the exact bytes.
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(first.join("manifest.json")).expect("the manifest"))
            .expect("manifest.json is JSON");
    let entry = manifest["files"]
        .as_array()
        .expect("a files array")
        .iter()
        .find(|entry| entry["path"] == "proofs.json")
        .expect("the manifest names proofs.json");
    assert_eq!(entry["sha256"], sha256_hex(&first_bytes).as_str());
    assert_eq!(
        entry["records"].as_u64(),
        Some(3),
        "the record count is the certificate count"
    );

    // The live wrapper carries the same family.
    let live = wrapper(&first);
    assert_eq!(live["proofs"]["certificates"], family["certificates"]);

    let _ = std::fs::remove_dir_all(&first);
    let _ = std::fs::remove_dir_all(&second);
}
