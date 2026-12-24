//! T13 — the JobStorage action persists a job's object beyond the process that wrote it
//! (SPEC_V2 §11.10; issue #2092, P1.3).
//!
//! `storage.put` / `storage.get` are the job-facing path over [`JobStorage`]
//! (`crates/actions/src/storage_actions.rs`). This test writes through the action in the served
//! process and reads the same job scope from a **second process** — this test binary,
//! re-executed with `--exact` and pointed at the one key. An in-memory or process-static store
//! cannot pass it: the child has its own empty address space, so only a store that survives the
//! process boundary (the configured S3/MinIO backend) returns the bytes.
//!
//! The suite's default backend is `object_store`'s in-memory one, which by design cannot cross a
//! process. This test therefore runs un-ignored against a real S3-compatible endpoint started by
//! `scripts/prove-s3.sh` (or the CI equivalent) and refuses the in-memory backend explicitly, so
//! a green run means bytes were re-read by another process over HTTP with SigV4, never that a
//! fake agreed with itself. The child half is reachable only through the parent's re-exec.

use crate::support;

use base64::Engine as _;
use conveyor_actions::integrations::objects::MinioProfile;
use conveyor_actions::storage::JobStorage;
use serde_json::json;
use uuid::Uuid;

/// The parent half: write through the action, then read the same key from a fresh process.
// @verify=TOOL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_storage_round_trip_survives_a_new_process() {
    assert_ne!(
        std::env::var("CONVEYOR_S3_BACKEND").as_deref(),
        Ok("memory"),
        "this proves a store that crosses a process boundary; the in-memory backend cannot"
    );

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seal_minio_profile(&pg, seeded.tenant).await;
    let running = support::Running::start(&pg).await;

    let name = format!("cross-process-{}.txt", Uuid::now_v7().simple());
    let body = b"written by the action, read by a fresh process";
    let expected_b64 = base64::engine::general_purpose::STANDARD.encode(body);

    let (status, stored) = running
        .invoke(
            "storage.put",
            "dev:alice",
            json!({"name": name.clone(), "body_base64": &expected_b64}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the storage action writes: {stored}");
    let key = stored["output"]["key"].as_str().expect("a stored key");
    assert!(
        key.starts_with(&format!("tenant/{}/", seeded.tenant.as_uuid())),
        "the key is tenant-prefixed: {key}"
    );

    // A fresh process reads the same job scope. The child is this test binary, re-executed for
    // exactly the reader below; the environment carries the one key and the expected bytes.
    let exe = std::env::current_exe().expect("the test binary");
    let output = std::process::Command::new(exe)
        .args([
            "--exact",
            // The merged integration-test binary (issue #1893) names tests by module path.
            "tool_job_storage::the_child_process_reads_the_job_object",
            "--ignored",
            "--nocapture",
        ])
        .env("TOOL3_TENANT", seeded.tenant.as_uuid().to_string())
        .env("TOOL3_NAME", &name)
        .env("TOOL3_EXPECTED_B64", &expected_b64)
        .output()
        .expect("spawn the fresh process");
    assert!(
        output.status.success(),
        "the fresh process must read the value the action wrote\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    running.shutdown().await;
}

/// The child half: open the store in a fresh process and read the key the parent wrote.
///
/// Reachable only through the parent's `Command`. It opens the store anew and reads the bytes
/// over the configured endpoint, so the read is the store's, never a cached in-process value.
#[test]
#[ignore = "the child half of a_job_storage_round_trip_survives_a_new_process"]
fn the_child_process_reads_the_job_object() {
    let tenant =
        Uuid::parse_str(&std::env::var("TOOL3_TENANT").expect("the parent passes the tenant"))
            .expect("the tenant is a uuid");
    let name = std::env::var("TOOL3_NAME").expect("the parent passes the key name");
    let expected = std::env::var("TOOL3_EXPECTED_B64").expect("the parent passes the bytes");

    let profile: MinioProfile = serde_json::from_value(support::minio_profile_json())
        .expect("the test profile is valid JSON");
    let storage = JobStorage::from_profile(&profile)
        .expect("the sealed profile is configured in this process too");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the child runtime");
    let bytes = runtime
        .block_on(storage.get(tenant, None, None, &name))
        .expect("the fresh process reads the object the action wrote");
    let actual = base64::engine::general_purpose::STANDARD.encode(bytes);
    assert_eq!(
        actual, expected,
        "the fresh process reads back the bytes the action stored"
    );
}
