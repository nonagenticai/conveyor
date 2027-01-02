#![forbid(unsafe_code)]
//! The snapshot refuses an issue registry it cannot prove belongs to its tenant.
//!
//! An issue registry input is `{"schema":"issue-registry/v1","provenance":{"tenant":…,
//! "source":…},"issues":[…]}`. A registry fetched for another tenant, or one that declares no
//! provenance at all, must never be injected into this tenant's programme; the accepted
//! registry's provenance carries the content hash of its `issues` array.
//!
//! `cargo test -p conveyor-pack --test issue_registry`.

use crate::common;

use std::path::{Path, PathBuf};

use conveyor_pack::snapshot::{SnapshotArgs, SnapshotError, run_with_pool};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const SOURCE: &str = "github:nonagenticai/conveyor";

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn args(out: &Path, issues: PathBuf, tenant: &str) -> SnapshotArgs {
    SnapshotArgs {
        tenant: tenant.to_owned(),
        out: out.to_path_buf(),
        outputs_dir: None,
        generated_at: Some("2026-11-23T00:00:00Z".to_owned()),
        issues,
        conformance: None,
        feedback_url: "https://example.test/feedback".to_owned(),
        database_url: None,
        git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        build_time: None,
        manifest_only: false,
    }
}

fn write_registry(path: &Path, tenant: &str, issues: &[Value]) {
    std::fs::write(
        path,
        serde_json::to_string(&json!({
            "schema": "issue-registry/v1",
            "provenance": {"tenant": tenant, "source": SOURCE},
            "issues": issues,
        }))
        .expect("registry json"),
    )
    .expect("write the registry");
}

/// The wrapper `snapshot.js` as JSON: `window.CONVEYOR_SNAPSHOT = {…};`.
fn wrapper(out: &Path) -> Value {
    let text = std::fs::read_to_string(out.join("snapshot.js")).expect("snapshot.js");
    let body = text
        .strip_prefix("window.CONVEYOR_SNAPSHOT = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .expect("the wrapper's exact shape");
    serde_json::from_str(body).expect("the wrapper is JSON")
}

#[tokio::test]
async fn issue_registry_must_name_this_tenant_and_is_hashed() {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('nonagentic', 'Nonagentic')")
        .execute(&db.super_pool)
        .await
        .expect("tenant");

    let out = std::env::temp_dir().join(format!("conveyor-issue-registry-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&out).expect("snapshot dir");
    let issues_path = out.join("issues.json");

    // (a) Another tenant's registry is refused, and the message names both tenants.
    write_registry(&issues_path, "other", &[]);
    let error = run_with_pool(&db.runtime, args(&out, issues_path.clone(), "nonagentic"))
        .await
        .expect_err("a registry fetched for another tenant must be refused");
    assert!(
        matches!(&error, SnapshotError::IssuesTenantMismatch { declared, requested }
            if declared == "other" && requested == "nonagentic"),
        "the refusal is a tenant mismatch: {error}"
    );
    let message = error.to_string();
    assert!(
        message.contains("other") && message.contains("nonagentic"),
        "the refusal names both tenants: {message}"
    );

    // (b) A registry with no provenance is refused.
    std::fs::write(&issues_path, r#"{"issues": []}"#).expect("write issues");
    let error = run_with_pool(&db.runtime, args(&out, issues_path.clone(), "nonagentic"))
        .await
        .expect_err("a registry with no provenance must be refused");
    assert!(
        matches!(error, SnapshotError::IssuesProvenanceMissing { .. }),
        "the refusal is a missing provenance: {error}"
    );
    assert!(
        error.to_string().contains("issues.json"),
        "the refusal names the registry: {error}"
    );

    // (c) The matching registry is accepted, and the published provenance names the tenant,
    // the source and the hash of the very `issues` array the programme carries.
    let issues = json!([{
        "number": 901,
        "title": "one",
        "state": "OPEN",
        "labels": [],
        "url": "https://example.test/issues/901"
    }]);
    write_registry(
        &issues_path,
        "nonagentic",
        issues.as_array().expect("issues array"),
    );
    run_with_pool(&db.runtime, args(&out, issues_path, "nonagentic"))
        .await
        .expect("a matching registry is accepted");
    let provenance = &wrapper(&out)["programme"]["issue_registry"]["provenance"];
    assert_eq!(provenance["tenant"], "nonagentic");
    assert_eq!(provenance["source"], SOURCE);
    let expected = sha256_hex(
        serde_json::to_string(&issues)
            .expect("serialize the issues array")
            .as_bytes(),
    );
    assert_eq!(provenance["sha256"], expected.as_str());

    let _ = std::fs::remove_dir_all(&out);
}

/// Every file of a snapshot of `nonagentic` without a registry file, with the registry it carries.
async fn without_a_file(db: &common::TestDb, out: &Path) -> Result<Value, SnapshotError> {
    run_with_pool(&db.runtime, args(out, PathBuf::new(), "nonagentic")).await?;
    let programme = std::fs::read_to_string(out.join("programme.json")).expect("programme.json");
    let programme: Value = serde_json::from_str(&programme).expect("the programme is JSON");
    let registry = programme["issue_registry"].clone();
    assert_eq!(
        wrapper(out)["programme"]["issue_registry"],
        registry,
        "the wrapper and the file carry one registry"
    );
    Ok(registry)
}

/// @verify=RWR.17 — without `--issues` the snapshot carries the tenant's stored issue list, with the
/// state names every reader compares with; a file still comes first, and a tenant whose repository
/// cannot be told is refused instead of published without issues.
#[tokio::test]
async fn a_snapshot_without_a_registry_file_carries_the_stored_list() {
    let db = common::TestDb::fresh().await;
    let tenants: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('nonagentic', 'Nonagentic'), ('other', 'Other')
         RETURNING id",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("tenants");
    let out = std::env::temp_dir().join(format!("conveyor-stored-registry-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&out).expect("snapshot dir");

    // No repository, then a repository without a stored list: an empty registry.
    let empty = json!({"issues": []});
    assert_eq!(without_a_file(&db, &out).await.expect("a snapshot"), empty);
    let add_repository = "INSERT INTO repository (tenant_id, url) VALUES ($1, $2) RETURNING id";
    let mut repositories = Vec::new();
    for tenant in &tenants {
        let id: Uuid = sqlx::query_scalar(add_repository)
            .bind(tenant)
            .bind("https://github.com/nonagenticai/conveyor")
            .fetch_one(&db.super_pool)
            .await
            .expect("a repository");
        repositories.push(id);
    }
    assert_eq!(without_a_file(&db, &out).await.expect("a snapshot"), empty);

    // The rows as the service stores them: GitHub's lower-case states.
    let add_list = "INSERT INTO issue_registry_snapshot
                        (tenant_id, repository_id, issues, loaded_at)
                    VALUES ($1, $2, $3, '2027-01-02T19:23:19Z')";
    let stored = json!([
        {"number": 7, "title": "open", "state": "open", "labels": [{"name": "feedback"}], "prs": [
            {"number": 8, "state": "closed", "merged": true},
            {"number": 9, "state": "closed", "merged": false},
            {"number": 10, "state": "open", "merged": false},
        ]},
        {"number": 6, "title": "closed", "state": "closed", "labels": [], "prs": []},
    ]);
    let foreign = json!([{"number": 1, "title": "foreign", "state": "open", "labels": []}]);
    for (index, rows) in [&stored, &foreign].into_iter().enumerate() {
        sqlx::query(add_list)
            .bind(tenants[index])
            .bind(repositories[index])
            .bind(rows.to_string())
            .execute(&db.super_pool)
            .await
            .expect("a stored list");
    }
    let registry = without_a_file(&db, &out).await.expect("a snapshot");
    let mut published = stored.clone();
    published[0]["state"] = json!("OPEN");
    published[0]["prs"][0]["state"] = json!("MERGED");
    published[0]["prs"][1]["state"] = json!("CLOSED");
    published[0]["prs"][2]["state"] = json!("OPEN");
    published[1]["state"] = json!("CLOSED");
    assert_eq!(registry["issues"], published);
    assert_eq!(registry["schema"], "issue-registry/v1");
    let provenance = &registry["provenance"];
    assert_eq!(provenance["tenant"], "nonagentic");
    assert_eq!(provenance["source"], SOURCE);
    assert_eq!(provenance["generated_at"], "2027-01-02T19:23:19+00:00");
    assert_eq!(
        provenance["sha256"],
        sha256_hex(registry["issues"].to_string().as_bytes()).as_str()
    );
    assert_eq!(
        wrapper(&out)["programme"]["feedback"][0]["number"],
        7,
        "the feedback list reads the same rows"
    );

    // A file comes before the stored list.
    let file = out.join("issues.json");
    write_registry(
        &file,
        "nonagentic",
        &[json!({"number": 901, "state": "OPEN"})],
    );
    run_with_pool(&db.runtime, args(&out, file.clone(), "nonagentic"))
        .await
        .expect("a snapshot with a file");
    assert_eq!(
        wrapper(&out)["programme"]["issue_registry"]["issues"][0]["number"],
        901
    );
    std::fs::remove_file(&file).expect("remove the file");

    // Two repositories and none of them primary: the snapshot names the choice it needs.
    let _: Uuid = sqlx::query_scalar(add_repository)
        .bind(tenants[0])
        .bind("https://github.com/nonagenticai/nonagentic_homepage")
        .fetch_one(&db.super_pool)
        .await
        .expect("a second repository");
    let error = without_a_file(&db, &out)
        .await
        .expect_err("an ambiguous repository is refused");
    assert!(
        matches!(error, SnapshotError::IssuesRepository(_)),
        "the refusal is about the repository: {error}"
    );
    assert!(error.to_string().contains("--issues"), "{error}");

    let _ = std::fs::remove_dir_all(&out);
}
