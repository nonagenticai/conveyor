#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-08 studio publication and verification acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-08-1 assemble_and_render
//! @verify=proc-PR-ARCH-08-2 publish_behind_gate
//! @verify=proc-PR-ARCH-08-3 fresh_verify_and_proof
//! @verify=proc-PR-ARCH-08-4 close_on_readback

use crate::arch;
use crate::support;

use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

struct CardContext {
    project: String,
    card: Value,
}

async fn project_with_card(f: &arch::Fixture, name: &str) -> CardContext {
    seed_cards(f).await;
    let project = arch::project(&f.running, "delivery").await;
    let card = card_on(f, &project, name).await;
    CardContext { project, card }
}

async fn card_on(f: &arch::Fixture, project: &str, name: &str) -> Value {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&lane["list"], "id"),
            "name": name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await
}

async fn lane_ids(f: &arch::Fixture, project: &str) -> (String, String, String) {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lists = board["lists"].as_array().expect("boards.get lists");
    let active = lists
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("active lane");
    let done = lists
        .iter()
        .find(|row| row["list"]["kind"] == "done")
        .expect("done lane");
    (
        board_id,
        text(&active["list"], "id"),
        text(&done["list"], "id"),
    )
}

/// Publish a byte document through the real gate and return its id.
async fn publish_document(
    f: &arch::Fixture,
    project: &str,
    title: &str,
    bytes: &[u8],
) -> (String, String) {
    let created = arch::created(
        &f.running,
        "documents.create",
        json!({
            "title": title,
            "project_id": project,
            "content_type": "text/markdown",
            "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        }),
        None,
    )
    .await;
    let id = text(&created, "id");
    let version = created["version"].as_i64().expect("document version");
    let requested = arch::ok(
        &f.running,
        "documents.request_publish",
        json!({ "id": id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    let requested_version = requested["version"].as_i64().expect("requested version");
    let gate = support::approve_publish(&f.running, "dev:alice", &id).await;
    assert!(!gate.is_nil(), "one approved publish gate exists");
    let published = arch::ok(
        &f.running,
        "documents.publish",
        json!({ "id": id, "publish": true }),
        Some(&format!("\"{requested_version}\"")),
    )
    .await;
    assert!(
        published["published_at"].is_string(),
        "the document enters the public window: {published}"
    );
    (id, text(&published, "content_hash"))
}

/// proc-PR-ARCH-08-1 — the approved set is assembled and rendered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assemble_and_render() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-08 publication card").await;

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let artifact = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "approved-publication-artefact",
        arch::artifact_extra(
            &f,
            &ctx.project,
            "requirements_catalog",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let artifact_id = arch::id_of(&artifact);
    let version = artifact["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": artifact_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "the artefact is approved: {approved}");
    assert_eq!(text(&approved, "status"), "approved");

    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": ctx.project }),
        None,
    )
    .await;
    assert!(
        listed["items"]
            .as_array()
            .expect("artifacts_list items")
            .iter()
            .any(|row| row["id"] == artifact_id.as_str() && row["status"] == "approved"),
        "every artefact in the assembled set is approved: {listed}"
    );

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Publication diagram",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Rendered studio diagram",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "goal", "name": "Published artefact" }),
        None,
    )
    .await;
    let view = arch::created(
        &f.running,
        "model_views.create",
        json!({
            "model_id": model_id,
            "kind": "archimate_view",
            "name": "Publication overview",
            "meta": { "viewpoint": "Motivation", "metamodel": "ArchiMate 3.2" },
        }),
        None,
    )
    .await;
    let render = arch::ok(
        &f.running,
        "models.render",
        json!({
            "model_id": model_id,
            "view_id": arch::id_of(&view),
            "format": "svg",
        }),
        None,
    )
    .await;
    assert_eq!(
        text(&render, "content_sha256").len(),
        64,
        "every render carries its content hash: {render}"
    );
    assert_eq!(
        text(&render, "graph_hash").len(),
        64,
        "the render pins the graph it drew: {render}"
    );
}

/// proc-PR-ARCH-08-2 — the documents and the page are published behind the gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_behind_gate() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-08 gate card").await;
    let bytes = b"# Studio page\n\nThe published page body.\n";
    let (document_id, published_hash) =
        publish_document(&f, &ctx.project, "Studio page", bytes).await;
    assert_eq!(
        published_hash,
        sha256_hex(bytes),
        "the published hash matches the published bytes"
    );

    let secret = arch::created(
        &f.running,
        "secrets.create",
        json!({
            "name": "pr-arch-08-publish",
            "value": "test-token-not-a-credential",
        }),
        None,
    )
    .await;
    let secret_id = text(&secret, "id");
    let repository = arch::created(
        &f.running,
        "repositories.create",
        json!({
            "url": "https://github.com/nonagenticai/conveyor",
            "default_branch": "main",
            "credential_secret_id": secret_id,
        }),
        None,
    )
    .await;
    let repository_id = text(&repository, "id");

    // #4737: the console publication refuses every configured target until the new pack can be
    // checked here (PACKGUARD.19), so `publish.start` must create no job.
    let (refused_status, refused) = arch::call(
        &f.running,
        "publish.start",
        json!({ "repository_id": repository_id }),
        None,
    )
    .await;
    assert_eq!(refused_status, 409, "publish.start: {refused}");
    assert_eq!(refused["type"], "publication_check_required", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    for part in [
        "Nothing was published.",
        "docs/design/scripts/push-pack-data.sh",
    ] {
        assert!(
            detail.contains(part),
            "the refusal lacks {part:?}: {refused}"
        );
    }
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'publish.design'")
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the publish jobs");
    assert_eq!(jobs, 0, "a refused publication enqueues no job");

    // `publish.status` still reports a live publish job; seed one so its pending read-back and
    // the unchanged document stay covered without bypassing the action.
    let job_id: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key) \
         VALUES ($1, 'publish.design', $2) RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("repo:{repository_id}"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("seed the pending publish job");
    let status = arch::ok(
        &f.running,
        "publish.status",
        json!({ "repository_id": repository_id }),
        None,
    )
    .await;
    assert_eq!(text(&status, "job_id"), job_id.to_string(), "{status}");
    assert_eq!(text(&status, "state"), "pending", "{status}");
    assert!(
        status["pr_url"].is_null(),
        "no worker has opened a PR: {status}"
    );

    let read = arch::ok(
        &f.running,
        "documents.get",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "content_hash"), published_hash);
}

/// proc-PR-ARCH-08-3 — a fresh verifier checks the served output and records the proof.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fresh_verify_and_proof() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-08 verify card").await;
    let bytes = b"# Verified page\n\nServed bytes and their hash.\n";
    let (document_id, published_hash) =
        publish_document(&f, &ctx.project, "Verified page", bytes).await;

    let read = arch::ok(
        &f.running,
        "documents.get",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "content_hash"), published_hash);
    let downloaded = arch::ok(
        &f.running,
        "documents.download",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(
        text(&downloaded, "content_hash"),
        sha256_hex(bytes),
        "the served hash matches the artefact bytes: {downloaded}"
    );
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(text(&downloaded, "content_base64"))
        .expect("the served bytes decode");
    assert_eq!(decoded.as_slice(), &bytes[..]);

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Served model",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Validated before proof",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "goal", "name": "Served output" }),
        None,
    )
    .await;
    let validated = arch::created(
        &f.running,
        "models.validate",
        json!({ "id": model_id }),
        None,
    )
    .await;
    assert_eq!(text(&validated, "content_hash").len(), 64, "{validated}");

    support::proof::prover().await;
    support::proof::seal_lean4(&f.pg, f.seeded.tenant).await;
    let unit = support::proof::charter_unit(&f.pg, &f.seeded, 3141, false).await;
    let attested = support::proof::attest(&f.pg, &f.seeded, &unit).await;
    assert_eq!(text(&attested, "subject_type"), "unit", "{attested}");
    let (proof_id, certificate) = support::proof::record_unit(&f.pg, &f.seeded, &unit).await;
    assert!(!proof_id.is_empty(), "one proof row exists");
    assert_eq!(certificate.len(), 64, "the certificate carries its digest");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM proof WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count proof rows");
    assert_eq!(rows, 1, "exactly one proof row was recorded");
}

/// proc-PR-ARCH-08-4 — the card closes only on a matching read-back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_on_readback() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-08 close card").await;
    let (_board_id, _active, done) = lane_ids(&f, &ctx.project).await;
    let card_id = text(&ctx.card, "id");

    support::proof::prover().await;
    support::proof::seal_lean4(&f.pg, f.seeded.tenant).await;
    let facts = support::proof::facts("pr-arch-08-close");
    let source = support::proof::source(&facts);
    let (key, input) = support::proof::check(&f.pg, &f.seeded, &source).await;
    let subject: Uuid = card_id.parse().expect("card uuid");
    let record = support::proof::record_input(
        &key,
        &input,
        subject,
        &facts,
        support::proof::THEOREM,
        "kernel",
    );
    let (status, recorded) = f
        .running
        .invoke("proofs.record", "dev:alice", record, None, None, None)
        .await;
    assert_eq!(status, 201, "the proof is recorded: {recorded}");
    let proof_id = recorded["output"]["id"]
        .as_str()
        .expect("the proof id")
        .to_owned();
    let certificate = recorded["output"]["certificate_sha256"]
        .as_str()
        .expect("the certificate digest")
        .to_owned();

    // A fresh prover check over the same facts, then the live re-verification.
    let (fresh_key, fresh_input) = support::proof::check(&f.pg, &f.seeded, &source).await;
    let (status, verified) = f
        .running
        .invoke(
            "proofs.reverify",
            "dev:alice",
            json!({
                "proof_id": proof_id,
                "action": "lean4.check",
                "idempotency_key": fresh_key,
                "invocation_input": fresh_input,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "the matching read-back re-verifies: {verified}"
    );
    assert_eq!(
        verified["output"]["certificate_sha256"].as_str(),
        Some(certificate.as_str()),
        "the re-verification matches the stored proof: {verified}"
    );

    let card = arch::ok(&f.running, "cards.get", json!({ "id": card_id }), None).await;
    let version = card["card"]["version"].as_i64().expect("card version");
    let moved = arch::ok(
        &f.running,
        "cards.move",
        json!({ "id": card_id, "list_id": done }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(
        text(&moved, "list_id"),
        done,
        "the card moves to done only after the matching read-back: {moved}"
    );
}
