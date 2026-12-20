//! conveyor#2122 — every reviewable artefact class has a read, and one queue spans them.
//!
//! `cargo test -p conveyor-actions --test artifact_review`
//!
//! P1: `docs/plans/merqi/M2/artifact-review-surfaces.md` names, for each of the five artefact
//! classes, the read that reaches it. `every_artefact_class_has_a_review_route` parses that table
//! and fails on a row whose read is neither a registered action nor an existing screen file;
//! `the_gap_is_the_cross_project_union` proves the four queue classes are one read.
//!
//! P2: `review.artifacts` returns one item per artefact across every project of the tenant —
//! `the_queue_returns_every_class_across_projects` seeds all four kinds in two projects and opens
//! each by its ids; `the_queue_is_tenant_scoped` proves the tenant boundary and the filter.

#[path = "support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The matrix this slice's P1 proof reads.
const MATRIX: &str = "docs/plans/merqi/M2/artifact-review-surfaces.md";

/// The four classes `review.artifacts` unions.
const KINDS: [&str; 4] = ["document", "delivery-manifest", "run-review", "annotation"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn request(action: &str, input: Value, actor_kind: &str, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn invoke_action(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, "user", seeded.user_id),
    )
    .await
}

/// The queue's items for one call — every item the tenant holds that the input does not exclude.
async fn artifacts(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> Vec<Value> {
    let out = invoke_action(pg, seeded, "review.artifacts", input)
        .await
        .expect("the queue reads");
    assert_eq!(out.status, 200, "{}", out.body);
    out.body["output"]["items"]
        .as_array()
        .expect("items[]")
        .to_vec()
}

// ── fixtures — every INSERT runs in a tenant-scoped transaction ─────────────────────────────

async fn insert_project(pg: &support::Pg, seeded: &support::Seeded, key: &str, name: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .bind(name)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    tx.commit().await.expect("commit");
    id
}

async fn insert_run(pg: &support::Pg, seeded: &support::Seeded, project_id: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit");
    id
}

/// A document whose author has requested a publish decision — the `document` class.
async fn insert_publish_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
    title: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, status, publish_requested_at) \
         VALUES ($1, $2, 'document', $3, 'active', now()) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(title)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the publish-requested document");
    tx.commit().await.expect("commit");
    id
}

/// An export categorised as the delivery manifest — the `delivery-manifest` class.
async fn insert_manifest_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
    title: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, category, title) \
         VALUES ($1, $2, 'export', 'delivery-manifest', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(title)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the delivery manifest");
    tx.commit().await.expect("commit");
    id
}

/// An open `review_item` on the run — the `run-review` class.
async fn insert_review_item(pg: &support::Pg, seeded: &support::Seeded, run_id: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO review_item (tenant_id, run_id, requested_by) VALUES ($1, $2, $3) \
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .bind(seeded.user_id.to_string())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the open review item");
    tx.commit().await.expect("commit");
    id
}

/// An open annotation on a run stage — returns `(annotation_id, run_step_id)`, the `item_id` and
/// `stage_id` the `annotation` class must carry.
async fn insert_annotation(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run_id: Uuid,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let stage_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action) \
         VALUES ($1, $2, 1, 'media.probe_video') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run step");
    let annotation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body, timecode_ms) \
         VALUES ($1, $2, $3, $4, 'trim the intro', 42000) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .bind(stage_id)
    .bind(seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the open annotation");
    tx.commit().await.expect("commit");
    (annotation_id, stage_id)
}

/// The run's fallback title: the store names an uncarded run `Run <first 8 of its id>`.
fn run_title(run_id: Uuid) -> String {
    format!("Run {}", &run_id.simple().to_string()[..8])
}

/// The matrix's `(class, read, kind)` rows, in order. Header and separator are skipped.
fn matrix_rows(text: &str) -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 3 {
            continue;
        }
        let class = cells[0];
        let is_rule = !class.is_empty() && class.chars().all(|c| c == '-' || c == ':' || c == ' ');
        if class == "class" || is_rule {
            continue;
        }
        rows.push((class.to_owned(), cells[1].to_owned(), cells[2].to_owned()));
    }
    rows
}

// ── P1: the surface matrix ─────────────────────────────────────────────────────────────────

/// @verify=P17.1.1 — every artefact class names a registered action or an existing screen file.
#[test]
fn every_artefact_class_has_a_review_route() {
    let text = std::fs::read_to_string(repo_root().join(MATRIX))
        .unwrap_or_else(|error| panic!("the M2 artefact-review matrix must exist: {error}"));
    let rows = matrix_rows(&text);
    assert_eq!(
        rows.len(),
        5,
        "the matrix names exactly the five artefact classes: {rows:?}"
    );

    let names = registry().names();
    for (class, read, kind) in &rows {
        assert!(!kind.is_empty(), "row {class:?} names no kind");
        let tokens: Vec<&str> = read.split('`').skip(1).step_by(2).collect();
        assert!(!tokens.is_empty(), "row {class:?} names no read");
        for token in &tokens {
            let reached = if token.ends_with(".rs") {
                repo_root().join(token).is_file()
            } else {
                names.iter().any(|name| name == token)
            };
            assert!(
                reached,
                "row {class:?}: `{token}` is neither a registered action nor an existing screen file"
            );
        }
        if tokens.contains(&"review.artifacts") {
            assert!(
                KINDS.contains(&kind.as_str()),
                "row {class:?}: `{kind}` is not a review.artifacts kind"
            );
        }
    }
}

/// @verify=P17.1.2 — the gap is the cross-project union; one read returns all four kinds.
#[test]
fn the_gap_is_the_cross_project_union() {
    let actions = registry();
    let names = actions.names();

    // The two reads that existed before the queue: a run-only inbox and a per-kind document list.
    for required in ["review.inbox", "documents.list"] {
        assert!(
            names.contains(&required),
            "`{required}` is the existing read this queue subsumes across projects"
        );
    }
    assert!(
        names.contains(&"review.artifacts"),
        "the cross-project queue is registered"
    );

    // The only read whose input or output schema names all four classes is `review.artifacts`.
    let holders: Vec<&str> = actions
        .iter()
        .filter(|spec| spec.effect.as_str() == "read")
        .filter(|spec| {
            let haystack = format!("{} {}", spec.input_schema(), spec.output_schema());
            KINDS.iter().all(|kind| haystack.contains(*kind))
        })
        .map(|spec| spec.static_name())
        .collect();
    assert_eq!(
        holders,
        vec!["review.artifacts"],
        "exactly one read returns all four kinds; got {holders:?}"
    );
}

// ── P2: the cross-project queue ───────────────────────────────────────────────────────────

/// @verify=P17.2.1 — one item per artefact across two projects, each with the ids its opener needs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_returns_every_class_across_projects() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let atlas = insert_project(&pg, &seeded, "ATLAS", "Atlas").await;
    let beacon = insert_project(&pg, &seeded, "BEACON", "Beacon").await;

    let reviewed_run = insert_run(&pg, &seeded, atlas).await;
    let annotated_run = insert_run(&pg, &seeded, beacon).await;

    let pending = insert_publish_document(&pg, &seeded, atlas, "Q4 report").await;
    let manifest = insert_manifest_document(&pg, &seeded, beacon, "Delivery manifest").await;
    let review_item = insert_review_item(&pg, &seeded, reviewed_run).await;
    let (annotation, stage) = insert_annotation(&pg, &seeded, annotated_run).await;

    let items = artifacts(&pg, &seeded, json!({})).await;
    assert_eq!(
        items.len(),
        4,
        "one item per seeded artefact, across both projects: {items:?}"
    );

    let of_kind = |kind: &str| {
        items
            .iter()
            .find(|item| item["kind"] == kind)
            .unwrap_or_else(|| panic!("no `{kind}` item in {items:?}"))
    };

    let document = of_kind("document");
    assert_eq!(document["project_id"], atlas.to_string());
    assert_eq!(document["project_name"], "Atlas");
    assert_eq!(document["title"], "Q4 report");
    assert_eq!(document["document_id"], pending.to_string());
    assert!(
        document["run_id"].is_null(),
        "a document opens by its document_id"
    );
    assert!(document["item_id"].is_null());
    assert!(document["body"].is_null());
    assert!(document["author_id"].is_null());
    assert!(document["timecode_ms"].is_null());

    let manifest_item = of_kind("delivery-manifest");
    assert_eq!(manifest_item["project_id"], beacon.to_string());
    assert_eq!(manifest_item["project_name"], "Beacon");
    assert_eq!(manifest_item["title"], "Delivery manifest");
    assert_eq!(manifest_item["document_id"], manifest.to_string());

    let review = of_kind("run-review");
    assert_eq!(review["project_id"], atlas.to_string());
    assert_eq!(review["project_name"], "Atlas");
    assert_eq!(review["title"], run_title(reviewed_run));
    assert_eq!(review["run_id"], reviewed_run.to_string());
    assert_eq!(
        review["item_id"],
        review_item.to_string(),
        "the decision acts on the review_item"
    );
    assert!(review["document_id"].is_null());
    assert!(review["body"].is_null());
    assert!(review["author_id"].is_null());
    assert!(review["timecode_ms"].is_null());

    let annotated = of_kind("annotation");
    assert_eq!(annotated["project_id"], beacon.to_string());
    assert_eq!(annotated["project_name"], "Beacon");
    assert_eq!(annotated["title"], run_title(annotated_run));
    assert_eq!(annotated["run_id"], annotated_run.to_string());
    assert_eq!(annotated["item_id"], annotation.to_string());
    assert_eq!(
        annotated["stage_id"],
        stage.to_string(),
        "the annotation names the annotated stage"
    );
    assert_eq!(annotated["body"], "trim the intro", "{annotated}");
    assert_eq!(
        annotated["author_id"],
        seeded.user_id.to_string(),
        "{annotated}"
    );
    assert_eq!(annotated["timecode_ms"], 42_000, "{annotated}");

    for item in &items {
        assert!(
            item["created_at"].is_string(),
            "every item names its age: {item}"
        );
        assert!(
            item["age_seconds"].as_i64().expect("age_seconds") >= 0,
            "age is never negative: {item}"
        );
    }
}

/// A detached annotation keeps its own body, author and timecode while naming no run or stage.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_carries_a_detached_annotations_own_body_author_and_timecode() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let project = insert_project(&pg, &seeded, "DETACH", "Detached").await;
    let run = insert_run(&pg, &seeded, project).await;
    let (annotation, _stage) = insert_annotation(&pg, &seeded, run).await;

    // A pruned run/step leaves the annotation in place, detached from both.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE run_annotation SET run_id = NULL, run_step_id = NULL WHERE id = $1")
        .bind(annotation)
        .execute(&mut *tx)
        .await
        .expect("detach the annotation");
    tx.commit().await.expect("commit");

    let items = artifacts(&pg, &seeded, json!({ "kind": "annotation" })).await;
    assert_eq!(
        items.len(),
        1,
        "only the detached annotation is queued: {items:?}"
    );
    let detached = &items[0];
    assert_eq!(detached["kind"], "annotation");
    assert_eq!(detached["item_id"], annotation.to_string());
    assert!(
        detached["run_id"].is_null(),
        "a detached annotation names no run: {detached}"
    );
    assert!(
        detached["stage_id"].is_null(),
        "a detached annotation names no stage: {detached}"
    );
    assert_eq!(detached["title"], "Detached annotation");
    assert_eq!(detached["body"], "trim the intro");
    assert_eq!(
        detached["author_id"],
        seeded.user_id.to_string(),
        "the author survives the run prune: {detached}"
    );
    assert_eq!(detached["timecode_ms"], 42_000);
}

/// @verify=P17.2.2 — another tenant never appears; the project filter narrows to one project.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_is_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;

    // Tenant A: two projects, three artefacts (a run review and a document in the first, a
    // document in the second).
    let a_one = insert_project(&pg, &a, "A-ONE", "Alpha").await;
    let a_two = insert_project(&pg, &a, "A-TWO", "Aster").await;
    let run_a = insert_run(&pg, &a, a_one).await;
    insert_review_item(&pg, &a, run_a).await;
    insert_publish_document(&pg, &a, a_one, "Alpha report").await;
    insert_publish_document(&pg, &a, a_two, "Aster report").await;

    // Tenant B: the same shapes, in a second tenant.
    let b_one = insert_project(&pg, &b, "B-ONE", "Bravo").await;
    let run_b = insert_run(&pg, &b, b_one).await;
    insert_review_item(&pg, &b, run_b).await;
    insert_publish_document(&pg, &b, b_one, "Bravo report").await;

    let a_all = artifacts(&pg, &a, json!({})).await;
    assert_eq!(a_all.len(), 3, "tenant A holds three artefacts: {a_all:?}");
    for item in &a_all {
        let project = item["project_id"].as_str().expect("a project-scoped item");
        assert!(
            project == a_one.to_string() || project == a_two.to_string(),
            "tenant B's project leaked into A's queue: {item}"
        );
    }

    let narrowed = artifacts(&pg, &a, json!({ "project_id": a_one })).await;
    assert_eq!(
        narrowed.len(),
        2,
        "the project filter keeps that project's run review and document: {narrowed:?}"
    );
    for item in &narrowed {
        assert_eq!(
            item["project_id"],
            a_one.to_string(),
            "the project filter narrows to the named project: {item}"
        );
    }

    let b_all = artifacts(&pg, &b, json!({})).await;
    assert_eq!(b_all.len(), 2, "tenant B holds two artefacts: {b_all:?}");
    for item in &b_all {
        assert_eq!(
            item["project_id"],
            b_one.to_string(),
            "tenant A's project leaked into B's queue: {item}"
        );
    }
}
