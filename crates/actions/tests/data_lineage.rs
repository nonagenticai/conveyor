//! The end-to-end lineage read model (`data.lineage_query`) — conveyor#2783.
//!
//! `@verify=DATA-LIN.1` — the query returns the provenance path for a document, an output page,
//! a card with a run and a strata pack, every edge citing its table, column and reference/hash.
//! `@verify=DATA-LIN.2` — a declared edge whose recorded reference is missing is refused as
//! speculation: the answer names the gap and `proven` is false.
//! `@verify=DATA-LIN.3` — a record page resolves to its snapshot version, path, sha256 and its
//! cited documents with their content hashes.
//! `@verify=DATA-LIN.4` — the gap register names each known gap as closed by evidence or open
//! with its owner.
//! `@verify=DATA-LIN.5` — the lineage query is a registered `data.*` operation.
//! `@verify=DATA-LIN.6` — knowledge.query persists each contributing pack's fetched leaf ids
//! and the lineage read model exposes knowledge_retrieval -> knowledge_leaf -> strata_pack
//! evidence edges with the `fetched_not_persisted_leaf_ids` gap closed.
//! `@verify=DATA-LIN.7` — the loose ledger references are closed honestly: single-target refs
//! by tenant-composite FKs, shape checks where typed, and polymorphic/correlation/external refs
//! validated by the typed reference registry, with the `loose_ledger_references` gap closed.
//!
//! `cargo test -p conveyor-actions --test data_lineage`.

use crate::support;

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::lineage::{REFERENCE_REGISTRY, ReferenceClosure, reference_spec};
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";
const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

struct Fixture {
    project: Uuid,
    board: Uuid,
    card: Uuid,
    run: Uuid,
    run_step: Uuid,
    inference: Uuid,
    document: Uuid,
    attachment: Uuid,
    strata_pack: String,
    capability: Uuid,
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-data-lineage-{}", Uuid::now_v7())),
        trace_id: Some("trace-data-lineage".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> (u16, Value) {
    let outcome: InvokeOutcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, action, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} failed: {}", error.detail));
    (outcome.status, outcome.body)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn seed_lineage(pg: &support::Pg, seeded: &support::Seeded) -> Fixture {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped fixture tx");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Lineage project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("lin-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name)
         VALUES ($1, $2, 'Lineage board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&mut *tx)
    .await
    .expect("list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Lineage card', 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&mut *tx)
    .await
    .expect("card");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status)
         VALUES ($1, $2, $3, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    let run_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'data.lineage_query', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .fetch_one(&mut *tx)
    .await
    .expect("run step");
    let inference: Uuid = sqlx::query_scalar(
        "INSERT INTO inference_call (tenant_id, caller_kind, run_id, run_step_id, model, prompt_sha256)
         VALUES ($1, 'agent_run', $2, $3, 'test-model', $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(run_step)
    .bind(HASH_B)
    .fetch_one(&mut *tx)
    .await
    .expect("inference call");
    sqlx::query(
        "INSERT INTO card_ledger (tenant_id, card_id, kind, body)
         VALUES ($1, $2, 'claim', 'lineage fixture')",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .execute(&mut *tx)
    .await
    .expect("card ledger");
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, project_id, card_id, kind, title, status, content_hash, body,
              published_at, publishable, category, unit, created_by, updated_by)
         VALUES ($1, $2, $3, 'document', 'Lineage output', 'active', $4, '# Lineage output',
                 now(), true, 'evidence', '2783', $5, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(card)
    .bind(HASH_A)
    .bind(seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("document");
    let attachment: Uuid = sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, parent_document_id, kind, title, status)
         VALUES ($1, $2, 'attachment', 'Lineage attachment', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(document)
    .fetch_one(&mut *tx)
    .await
    .expect("attachment");

    let strata_pack = format!(
        "store-{}/job-{}",
        Uuid::now_v7().simple(),
        Uuid::now_v7().simple()
    );
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Lineage capability', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("lin.cap.{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    sqlx::query(
        "INSERT INTO capability_knowledge (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, $3, 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(&strata_pack)
    .execute(&mut *tx)
    .await
    .expect("capability knowledge");
    sqlx::query(
        "INSERT INTO procedure (tenant_id, key, title, knowledge_pack_ref)
         VALUES ($1, $2, 'Lineage SOP', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(format!("lin.sop.{}", Uuid::now_v7().simple()))
    .bind(&strata_pack)
    .execute(&mut *tx)
    .await
    .expect("procedure");
    sqlx::query(
        "INSERT INTO document (tenant_id, kind, title, status, content_hash, external_ref)
         VALUES ($1, 'document', 'Lineage source', 'active', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(HASH_B)
    .bind(&strata_pack)
    .execute(&mut *tx)
    .await
    .expect("strata source document");
    tx.commit().await.expect("commit fixture");

    Fixture {
        project,
        board,
        card,
        run,
        run_step,
        inference,
        document,
        attachment,
        strata_pack,
        capability,
    }
}

fn constraint_of(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .map(str::to_owned)
}

fn assert_evidence_on_every_edge(edges: &[Value], label: &str) {
    for edge in edges {
        let evidence = &edge["evidence"];
        for field in ["table", "column", "value"] {
            let value = evidence[field].as_str().unwrap_or("");
            assert!(
                !value.is_empty(),
                "{label}: edge lacks evidence.{field}: {edge}"
            );
        }
    }
}

fn find_relation<'a>(edges: &'a [Value], relation: &str) -> Option<&'a Value> {
    edges
        .iter()
        .find(|edge| edge["relation"].as_str() == Some(relation))
}

fn has_relation_between(
    edges: &[Value],
    relation: &str,
    from_type: &str,
    from_id: &str,
    to_type: &str,
    to_id: &str,
) -> bool {
    edges.iter().any(|edge| {
        edge["relation"].as_str() == Some(relation)
            && edge["from"]["node_type"].as_str() == Some(from_type)
            && edge["from"]["id"].as_str() == Some(from_id)
            && edge["to"]["node_type"].as_str() == Some(to_type)
            && edge["to"]["id"].as_str() == Some(to_id)
    })
}

/// `@verify=DATA-LIN.1`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_1_provenance_paths_for_document_output_card_run_and_pack() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = seed_lineage(&pg, &seeded).await;
    let document_id = fixture.document.to_string();
    let card_id = fixture.card.to_string();
    let run_id = fixture.run.to_string();
    let project_id = fixture.project.to_string();
    let output_path = format!("docs/output-{document_id}.html");

    // Document: ancestors (card/project) and descendants (the output page and attachment).
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "document", "subject_id": document_id.clone()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert_eq!(answer["subject"]["node_type"], "document");
    assert!(answer["proven"].as_bool() == Some(true), "{answer}");
    let ancestors = answer["ancestors"].as_array().expect("document ancestors");
    let descendants = answer["descendants"]
        .as_array()
        .expect("document descendants");
    assert!(!ancestors.is_empty() && !descendants.is_empty(), "{answer}");
    assert_evidence_on_every_edge(ancestors, "document ancestors");
    assert_evidence_on_every_edge(descendants, "document descendants");
    assert!(
        has_relation_between(
            ancestors,
            "produces_document",
            "card",
            &card_id,
            "document",
            &document_id,
        ),
        "card -> document edge missing: {answer}"
    );
    assert!(
        has_relation_between(
            ancestors,
            "owns_document",
            "project",
            &project_id,
            "document",
            &document_id,
        ),
        "project -> document edge missing: {answer}"
    );
    let output_edge = find_relation(descendants, "renders_output_page")
        .unwrap_or_else(|| panic!("document -> output page edge missing: {answer}"));
    assert_eq!(output_edge["to"]["node_type"], "output_page");
    assert_eq!(output_edge["to"]["path"], output_path);
    assert_eq!(output_edge["evidence"]["table"], "document");
    assert_eq!(output_edge["evidence"]["column"], "id");
    assert_eq!(output_edge["evidence"]["value"], document_id);
    assert_eq!(output_edge["evidence"]["sha256"], HASH_A);
    assert!(
        find_relation(descendants, "has_attachment").is_some(),
        "document -> attachment edge missing: {answer}"
    );

    // Output page: ancestors resolve to its document and the document's sources; descendants
    // include the embedded attachment.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "output_page", "subject_id": output_path.clone()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert_eq!(answer["subject"]["node_type"], "output_page");
    assert_eq!(answer["subject"]["path"], output_path);
    assert_eq!(answer["subject"]["sha256"], HASH_A);
    let ancestors = answer["ancestors"].as_array().expect("output ancestors");
    let descendants = answer["descendants"]
        .as_array()
        .expect("output descendants");
    assert_evidence_on_every_edge(ancestors, "output page ancestors");
    assert_evidence_on_every_edge(descendants, "output page descendants");
    assert!(
        has_relation_between(
            ancestors,
            "renders_output_page",
            "document",
            &document_id,
            "output_page",
            &output_path,
        ),
        "output page -> document evidence missing: {answer}"
    );
    assert!(
        ancestors
            .iter()
            .any(|edge| edge["from"]["node_type"] == "card" && edge["from"]["id"] == card_id),
        "the document's card ancestor is not on the output page path: {answer}"
    );
    assert!(
        has_relation_between(
            descendants,
            "embeds_attachment",
            "output_page",
            &output_path,
            "document",
            &fixture.attachment.to_string(),
        ),
        "output page -> attachment edge missing: {answer}"
    );

    // Card with a run: ancestors include the board/list and descendants include the run, its
    // step and the inference call.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "card", "subject_id": card_id.clone()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert_eq!(answer["subject"]["node_type"], "card");
    assert!(answer["proven"].as_bool() == Some(true), "{answer}");
    let ancestors = answer["ancestors"].as_array().expect("card ancestors");
    let descendants = answer["descendants"].as_array().expect("card descendants");
    assert_evidence_on_every_edge(ancestors, "card ancestors");
    assert_evidence_on_every_edge(descendants, "card descendants");
    assert!(
        has_relation_between(
            ancestors,
            "holds_card",
            "board",
            &fixture.board.to_string(),
            "card",
            &card_id,
        ),
        "board -> card edge missing: {answer}"
    );
    assert!(
        has_relation_between(descendants, "has_run", "card", &card_id, "run", &run_id,),
        "card -> run edge missing: {answer}"
    );
    assert!(
        has_relation_between(
            descendants,
            "has_step",
            "run",
            &run_id,
            "run_step",
            &fixture.run_step.to_string(),
        ),
        "run -> step edge missing: {answer}"
    );
    assert!(
        has_relation_between(
            descendants,
            "invokes_inference",
            "run",
            &run_id,
            "inference_call",
            &fixture.inference.to_string(),
        ),
        "run -> inference edge missing: {answer}"
    );

    // Run: ancestors are the card and project; descendants include the step and inference call.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "run", "subject_id": run_id.clone()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let ancestors = answer["ancestors"].as_array().expect("run ancestors");
    let descendants = answer["descendants"].as_array().expect("run descendants");
    assert_evidence_on_every_edge(ancestors, "run ancestors");
    assert_evidence_on_every_edge(descendants, "run descendants");
    assert!(
        has_relation_between(ancestors, "has_run", "card", &card_id, "run", &run_id),
        "run ancestor card missing: {answer}"
    );
    assert!(
        has_relation_between(
            ancestors,
            "owns_run",
            "project",
            &project_id,
            "run",
            &run_id
        ),
        "run ancestor project missing: {answer}"
    );
    assert!(
        has_relation_between(
            descendants,
            "has_step",
            "run",
            &run_id,
            "run_step",
            &fixture.run_step.to_string(),
        ),
        "run descendant step missing: {answer}"
    );

    // Strata pack: ancestors are the ingest source and paired procedure; descendants include the
    // capability that binds it.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "strata_pack", "subject_id": fixture.strata_pack.clone()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert_eq!(answer["subject"]["node_type"], "strata_pack");
    let ancestors = answer["ancestors"].as_array().expect("pack ancestors");
    let descendants = answer["descendants"].as_array().expect("pack descendants");
    assert_evidence_on_every_edge(ancestors, "strata pack ancestors");
    assert_evidence_on_every_edge(descendants, "strata pack descendants");
    assert!(
        find_relation(ancestors, "paired_knowledge_pack").is_some(),
        "strata pack -> procedure provenance missing: {answer}"
    );
    assert!(
        find_relation(ancestors, "ingested_to_pack").is_some(),
        "strata pack ingest document missing: {answer}"
    );
    assert!(
        has_relation_between(
            descendants,
            "binds_capability_knowledge",
            "strata_pack",
            &fixture.strata_pack,
            "capability",
            &fixture.capability.to_string(),
        ),
        "strata pack -> capability edge missing: {answer}"
    );
}

/// #3153 P2: a trace_link whose ends are `architecture_contract` rows resolves both contract
/// nodes in the lineage walk (no false `trace_link_target_missing` gap), including the
/// contract-to-contract chain edge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_trace_link_architecture_contract_end_resolves() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = seed_lineage(&pg, &seeded).await;
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped fixture tx");
    let delivery: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'f', 'Lineage delivery contract', 'live')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(fixture.project)
    .fetch_one(&mut *tx)
    .await
    .expect("delivery contract");
    let intent: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'statement_of_intent', 'g', 'Lineage statement of intent', 'live')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(fixture.project)
    .fetch_one(&mut *tx)
    .await
    .expect("statement of intent");
    for (from_type, from_id, to_type, to_id) in [
        ("card", fixture.card, "architecture_contract", delivery),
        (
            "architecture_contract",
            delivery,
            "architecture_contract",
            intent,
        ),
    ] {
        sqlx::query(
            "INSERT INTO trace_link (tenant_id, from_type, from_id, to_type, to_id, kind)
             VALUES ($1, $2, $3, $4, $5, 'traces')",
        )
        .bind(seeded.tenant_id)
        .bind(from_type)
        .bind(from_id)
        .bind(to_type)
        .bind(to_id)
        .execute(&mut *tx)
        .await
        .expect("insert trace link");
    }
    tx.commit().await.expect("commit fixture");

    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({
            "subject_type": "card",
            "subject_id": fixture.card.to_string(),
            "direction": "descendants",
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let gaps = answer["gaps"].as_array().expect("gaps");
    assert!(
        gaps.iter()
            .all(|gap| gap["code"] != "trace_link_target_missing"),
        "the architecture_contract trace end resolved to a false missing-target gap: {answer}"
    );
    assert!(
        answer["proven"].as_bool() == Some(true),
        "the resolved contract chain is proven: {answer}"
    );
    let descendants = answer["descendants"].as_array().expect("descendants");
    assert!(
        has_relation_between(
            descendants,
            "trace_link:traces",
            "architecture_contract",
            &delivery.to_string(),
            "architecture_contract",
            &intent.to_string(),
        ),
        "the contract-to-contract edge is resolved: {answer}"
    );
    let edge = descendants
        .iter()
        .find(|edge| {
            edge["relation"] == "trace_link:traces" && edge["to"]["id"] == intent.to_string()
        })
        .unwrap_or_else(|| panic!("the contract-to-contract edge is present: {answer}"));
    assert_eq!(edge["to"]["node_type"], "architecture_contract", "{edge}");
    assert_eq!(edge["to"]["table"], "architecture_contract", "{edge}");
    assert_eq!(edge["to"]["label"], "Lineage statement of intent", "{edge}");
}

/// `@verify=DATA-LIN.2`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_2_unrecorded_edge_is_refused_as_speculation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped fixture tx");
    let page_sha = "c".repeat(64);
    sqlx::query(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, json)
         VALUES ($1, 1, 'source-sha-1', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(r#"{"artefacts":[]}"#)
    .execute(&mut *tx)
    .await
    .expect("snapshot");
    let path = "docs/standards/std-lineage-missing.html";
    sqlx::query(
        "INSERT INTO record_page (tenant_id, version, path, content, sha256)
         VALUES ($1, 1, $2, $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(path)
    .bind(b"<html>missing</html>".to_vec())
    .bind(&page_sha)
    .execute(&mut *tx)
    .await
    .expect("record page");
    tx.commit().await.expect("commit fixture");

    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "record_page", "subject_id": path, "version": 1}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert!(answer["proven"].as_bool() == Some(false), "{answer}");
    let gaps = answer["gaps"].as_array().expect("gaps");
    let gap = gaps
        .iter()
        .find(|gap| gap["code"] == "record_page_artefact_missing")
        .unwrap_or_else(|| panic!("the missing record artefact edge is not named: {answer}"));
    assert_eq!(gap["status"], "open");
    assert_eq!(gap["owner"], "record");
    assert!(!gap["detail"].as_str().unwrap_or("").is_empty());
    let ancestors = answer["ancestors"].as_array().expect("ancestors");
    assert!(
        !ancestors
            .iter()
            .any(|edge| edge["to"]["node_type"] == "document"),
        "an unrecorded page -> document path was claimed as proven: {answer}"
    );
}

/// `@verify=DATA-LIN.3`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_3_record_page_resolves_to_snapshot_and_cited_documents() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document_id: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped fixture tx");
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, kind, title, status, content_hash)
             VALUES ($1, 'document', 'Cited lineage document', 'active', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(HASH_A)
        .fetch_one(&mut *tx)
        .await
        .expect("cited document");
        let path = "docs/standards/std-lineage-1.html";
        let page_sha = "d".repeat(64);
        let record = json!({
            "artefacts": [{
                "id": "std-lineage-1",
                "status": "evidenced",
                "document": {"path": path, "sha256": page_sha.clone()},
                "sections": [{
                    "heading": "Outcome",
                    "status": "evidenced",
                    "sources": [{
                        "kind": "documents",
                        "pointer": "/documents",
                        "count": 1,
                        "items": [{"id": document_id.to_string(), "title": "Cited lineage document"}]
                    }]
                }]
            }]
        });
        sqlx::query(
            "INSERT INTO record_snapshot (tenant_id, version, source_sha, json)
             VALUES ($1, 2, 'source-sha-2', $2)",
        )
        .bind(seeded.tenant_id)
        .bind(record.to_string())
        .execute(&mut *tx)
        .await
        .expect("snapshot");
        sqlx::query(
            "INSERT INTO record_page (tenant_id, version, path, content, sha256)
             VALUES ($1, 2, $2, $3, $4)",
        )
        .bind(seeded.tenant_id)
        .bind(path)
        .bind(b"<html>lineage</html>".to_vec())
        .bind(&page_sha)
        .execute(&mut *tx)
        .await
        .expect("record page");
        tx.commit().await.expect("commit fixture");
        document_id
    };
    let path = "docs/standards/std-lineage-1.html";
    let page_sha = "d".repeat(64);

    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "record_page", "subject_id": path, "version": 2}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert_eq!(answer["subject"]["node_type"], "record_page");
    assert_eq!(answer["subject"]["version"], 2);
    assert_eq!(answer["subject"]["path"], path);
    assert_eq!(answer["subject"]["sha256"], page_sha);
    let ancestors = answer["ancestors"].as_array().expect("ancestors");
    assert_evidence_on_every_edge(ancestors, "record page ancestors");
    let snapshot_edge = find_relation(ancestors, "renders_record_page")
        .unwrap_or_else(|| panic!("record page -> snapshot edge missing: {answer}"));
    assert_eq!(snapshot_edge["from"]["node_type"], "record_snapshot");
    assert_eq!(snapshot_edge["from"]["version"], 2);
    assert_eq!(snapshot_edge["from"]["source_sha"], "source-sha-2");
    assert_eq!(snapshot_edge["evidence"]["table"], "record_page");
    assert_eq!(snapshot_edge["evidence"]["column"], "version");
    assert_eq!(snapshot_edge["evidence"]["value"], "2");
    let cited = find_relation(ancestors, "cited_by_artefact")
        .unwrap_or_else(|| panic!("cited document edge missing: {answer}"));
    assert_eq!(cited["from"]["node_type"], "document");
    assert_eq!(cited["from"]["id"], document_id.to_string());
    assert_eq!(cited["from"]["sha256"], HASH_A);
    assert_eq!(cited["evidence"]["table"], "record_snapshot");
    assert!(
        cited["evidence"]["column"]
            .as_str()
            .unwrap_or("")
            .contains("sources"),
        "the JSON pointer for the cited source is not recorded: {cited}"
    );
    assert_eq!(cited["evidence"]["value"], document_id.to_string());
    assert_eq!(cited["evidence"]["sha256"], HASH_A);
}

/// `@verify=DATA-LIN.4`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_4_gap_register_closes_or_names_every_known_gap() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "gaps"}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let gaps = answer["gaps"].as_array().expect("gap register rows");
    for code in [
        "record_page_to_document",
        "output_page_to_source_rows",
        "loose_ledger_references",
        "fetched_not_persisted_leaf_ids",
    ] {
        let gap = gaps
            .iter()
            .find(|gap| gap["code"] == code)
            .unwrap_or_else(|| panic!("gap register lacks {code}: {answer}"));
        let status = gap["status"].as_str().unwrap_or("");
        assert!(matches!(status, "closed" | "open"), "bad status: {gap}");
        assert!(
            !gap["owner"].as_str().unwrap_or("").is_empty(),
            "gap has no owner: {gap}"
        );
        assert!(
            !gap["detail"].as_str().unwrap_or("").is_empty(),
            "gap has no detail: {gap}"
        );
        if status == "closed" {
            assert!(
                !gap["evidence"].as_str().unwrap_or("").is_empty(),
                "closed gap lacks its evidence: {gap}"
            );
        }
    }
}

/// `@verify=DATA-LIN.5`
#[test]
fn data_lin_5_lineage_query_is_a_registered_data_operation() {
    let spec = registry()
        .get("data.lineage_query")
        .expect("data.lineage_query is registered");
    assert_eq!(spec.name.as_ref(), "data.lineage_query");
    assert_eq!(spec.kind, conveyor_actions::ActionKind::Internal);
    assert_eq!(spec.effect, conveyor_domain::Effect::Read);
    assert!(
        spec.scopes
            .iter()
            .any(|scope| scope.as_str() == "governance:read"),
        "the lineage read requires governance:read"
    );
}

/// `@verify=DATA-LIN.6`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_6_fetched_leaf_ids_are_persisted_and_linked_to_pack() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let leaf = Uuid::now_v7();
    let pack_key = format!("linpack-{}", Uuid::now_v7().simple());
    let capability: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped fixture tx");
        let capability: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, $2, 'Lineage capability', 'active') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("lin.cap.{}", Uuid::now_v7().simple()))
        .fetch_one(&mut *tx)
        .await
        .expect("capability");
        sqlx::query(
            "INSERT INTO capability_knowledge
                 (tenant_id, capability_id, pack_key, pack_version, required)
             VALUES ($1, $2, $3, 1, true)",
        )
        .bind(seeded.tenant_id)
        .bind(capability)
        .bind(&pack_key)
        .execute(&mut *tx)
        .await
        .expect("capability knowledge");
        sqlx::query(
            "INSERT INTO procedure (tenant_id, key, title, knowledge_pack_ref)
             VALUES ($1, $2, 'Lineage SOP', $3)",
        )
        .bind(seeded.tenant_id)
        .bind(format!("lin.sop.{}", Uuid::now_v7().simple()))
        .bind(&pack_key)
        .execute(&mut *tx)
        .await
        .expect("procedure");
        tx.commit().await.expect("commit fixture");
        capability
    };

    // The tenant's own strata token, so knowledge.query reaches the stub rather than refusing
    // on the missing credential.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "strata_rag.token",
        b"stub-token",
        "tenant",
    )
    .await
    .expect("seed the tenant's strata token");
    tx.commit().await.expect("commit");

    // A stub strata_rag: the pack's one leaf, and a query answer carrying that pack.
    let pack = format!("{pack_key}@1");
    let app =
        axum::Router::new()
            .route(
                "/api/platform/packs/{key}/{version}/stores",
                axum::routing::get({
                    let leaf_text = leaf.to_string();
                    move || async move {
                        axum::Json(json!({"stores": [{"id": leaf_text, "kind": "leaf"}]}))
                    }
                }),
            )
            .route(
                "/api/query",
                axum::routing::post({
                    let pack = pack.clone();
                    move |axum::Json(_body): axum::Json<Value>| {
                        let pack = pack.clone();
                        async move {
                            axum::Json(json!({"results": [{
                                "chunk_id": "chunk-lineage-6",
                                "layer": "domain",
                                "pack": pack,
                                "text": "the persisted leaf evidence",
                            }]}))
                        }
                    }
                }),
            );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);

    let (status, body) = call(
        &pg,
        &seeded,
        "knowledge.query",
        json!({
            "capability_id": capability,
            "query": "which leaf did the lineage retrieval read?",
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["packs"], json!([pack]), "{body}");

    // The fetched leaf is persisted beside the retrieval row, not only counted.
    let (stored_pack_key, pack_version, leaf_id): (String, i32, Uuid) = sqlx::query_as(
        "SELECT pack_key, pack_version, leaf_id
           FROM knowledge_retrieval_leaf WHERE tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("persisted knowledge_retrieval_leaf row");
    assert_eq!(stored_pack_key, pack_key);
    assert_eq!(pack_version, 1);
    assert_eq!(leaf_id, leaf);
    let joined: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint
           FROM knowledge_retrieval_leaf l
           JOIN knowledge_retrieval r
             ON r.tenant_id = l.tenant_id AND r.id = l.retrieval_id
          WHERE l.tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("leaf rows join their retrieval");
    assert_eq!(joined, 1, "the leaf row hangs off the retrieval row");

    // The lineage read model exposes retrieval -> leaf -> pack evidence and no open leaf gap.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({
            "subject_type": "strata_pack",
            "subject_id": pack_key.clone(),
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let gaps = answer["gaps"].as_array().expect("gaps");
    assert!(
        gaps.iter()
            .all(|gap| gap["code"] != "fetched_not_persisted_leaf_ids"),
        "the closed leaf-ids gap must not be emitted: {answer}"
    );
    assert!(
        answer["proven"].as_bool() == Some(true),
        "the persisted leaf chain is proven: {answer}"
    );
    let ancestors = answer["ancestors"].as_array().expect("pack ancestors");
    assert_evidence_on_every_edge(ancestors, "strata pack ancestors");
    let leaf_id_text = leaf.to_string();
    let leaf_edge = ancestors
        .iter()
        .find(|edge| {
            edge["relation"] == "leaf_in_pack"
                && edge["from"]["node_type"] == "knowledge_leaf"
                && edge["from"]["id"] == leaf_id_text
                && edge["to"]["node_type"] == "strata_pack"
                && edge["to"]["id"] == pack_key
        })
        .unwrap_or_else(|| panic!("knowledge_leaf -> strata_pack edge missing: {answer}"));
    assert_eq!(leaf_edge["evidence"]["table"], "knowledge_retrieval_leaf");
    assert_eq!(leaf_edge["evidence"]["column"], "pack_key");
    assert_eq!(leaf_edge["evidence"]["value"], pack_key);

    let descendants = answer["descendants"].as_array().expect("pack descendants");
    assert_evidence_on_every_edge(descendants, "strata pack descendants");
    let fetched = descendants
        .iter()
        .find(|edge| {
            edge["relation"] == "fetched_leaf"
                && edge["from"]["node_type"] == "knowledge_retrieval"
                && edge["to"]["node_type"] == "knowledge_leaf"
                && edge["to"]["id"] == leaf_id_text
        })
        .unwrap_or_else(|| panic!("knowledge_retrieval -> knowledge_leaf edge missing: {answer}"));
    assert_eq!(fetched["evidence"]["table"], "knowledge_retrieval_leaf");
    assert_eq!(fetched["evidence"]["column"], "leaf_id");
    assert_eq!(fetched["evidence"]["value"], leaf_id_text);

    // The gap register itself now marks the fetched-not-persisted gap closed with evidence.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "gaps"}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let gaps = answer["gaps"].as_array().expect("gap register rows");
    let gap = gaps
        .iter()
        .find(|gap| gap["code"] == "fetched_not_persisted_leaf_ids")
        .unwrap_or_else(|| panic!("gap register lacks fetched_not_persisted_leaf_ids: {answer}"));
    assert_eq!(gap["status"], "closed", "{gap}");
    assert!(
        !gap["evidence"].as_str().unwrap_or("").is_empty(),
        "closed gap lacks its evidence: {gap}"
    );
    assert!(
        answer["proven"].as_bool() == Some(true),
        "every recorded gap is closed by evidence: {answer}"
    );
}

/// `@verify=DATA-LIN.7`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_lin_7_loose_ledger_references_are_closed_by_fk_checks_and_registry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = seed_lineage(&pg, &seeded).await;

    let (action_invocation, event_id, audit_id) = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped fixture tx");
        let invocation: Uuid = sqlx::query_scalar(
            "INSERT INTO action_invocation
                 (tenant_id, actor_id, action, input_hash, outcome, duration_ms, trace_id)
             VALUES ($1, $2, 'data.test', 'hash-lineage-7', 'ok', 1, 'trace-lineage-7')
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("action invocation");
        sqlx::query(
            "UPDATE inference_call
                SET action_invocation_id = $1, trace_id = 'trace-lineage-7'
              WHERE tenant_id = $2 AND id = $3",
        )
        .bind(invocation)
        .bind(seeded.tenant_id)
        .bind(fixture.inference)
        .execute(&mut *tx)
        .await
        .expect("link the inference call's correlation columns");
        let event_id: Uuid = sqlx::query_scalar(
            "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id)
             VALUES ($1, 'card:lineage', 'card.updated', 'card', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(fixture.card)
        .fetch_one(&mut *tx)
        .await
        .expect("event");
        let audit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO audit_event
                 (tenant_id, actor_id, actor_kind, action, status, resource_type, resource_id)
             VALUES ($1, $2, 'user', 'cards.get', 'ok', 'card', $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .bind(fixture.card)
        .fetch_one(&mut *tx)
        .await
        .expect("audit event");
        tx.commit().await.expect("commit fixture");
        (invocation, event_id, audit_id)
    };

    // The typed reference registry declares every loose reference named by the gap register,
    // with polymorphic/correlation/external references explicitly not claimed as FKs.
    assert_eq!(REFERENCE_REGISTRY.len(), 18);
    for (table, column) in [
        ("event", "aggregate_id"),
        ("audit_event", "resource_id"),
        ("action_invocation", "trace_id"),
        ("inference_call", "run_id"),
        ("eval_trace", "eval_run_id"),
        ("runner_artefact", "object_key"),
        ("document", "external_ref"),
        ("knowledge_retrieval", "capability_id"),
        ("knowledge_retrieval", "run_id"),
        ("development_project", "issue_ref"),
        ("development_step", "evidence"),
        ("development_closure", "pr_url"),
    ] {
        let spec = reference_spec(table, column)
            .unwrap_or_else(|| panic!("REFERENCE_REGISTRY lacks {table}.{column}"));
        assert!(!spec.target.is_empty(), "{table}.{column} names no target");
    }
    assert!(matches!(
        reference_spec("event", "aggregate_id").map(|spec| spec.closure),
        Some(ReferenceClosure::Polymorphic("aggregate_type"))
    ));
    assert!(matches!(
        reference_spec("audit_event", "resource_id").map(|spec| spec.closure),
        Some(ReferenceClosure::Polymorphic("resource_type"))
    ));
    assert!(matches!(
        reference_spec("action_invocation", "trace_id").map(|spec| spec.closure),
        Some(ReferenceClosure::Correlation(_))
    ));
    assert!(matches!(
        reference_spec("knowledge_retrieval", "run_id").map(|spec| spec.closure),
        Some(ReferenceClosure::ForeignKey("knowledge_retrieval_run_fk"))
    ));
    assert!(matches!(
        reference_spec("inference_call", "run_id").map(|spec| spec.closure),
        Some(ReferenceClosure::Deliberate(_))
    ));

    // Migration 0251 exists as the schema-side closure: the constraints are present and the
    // knowledge_retrieval_leaf table carries ENABLE + FORCE RLS and its tenant_isolation policy.
    for name in [
        "eval_trace_eval_run_fk",
        "knowledge_retrieval_run_fk",
        "event_aggregate_type_not_blank",
        "audit_event_resource_type_pair",
        "action_invocation_trace_id_shape",
        "runner_artefact_key_shape",
        "document_external_ref_shape",
        "development_closure_reference_shape",
        "knowledge_retrieval_leaf_retrieval_fk",
        "knowledge_retrieval_leaf_slot_key",
    ] {
        let found: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_constraint WHERE conname = $1)")
                .bind(name)
                .fetch_one(&pg.super_pool)
                .await
                .expect("constraint lookup");
        assert!(found, "migration 0251 constraint {name} is absent");
    }
    let (rls, force_rls): (bool, bool) = sqlx::query_as(
        "SELECT c.relrowsecurity, c.relforcerowsecurity
           FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'public' AND c.relname = 'knowledge_retrieval_leaf'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("knowledge_retrieval_leaf relation");
    assert!(
        rls && force_rls,
        "knowledge_retrieval_leaf must have ENABLE + FORCE RLS"
    );
    let policy: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM pg_policies
          WHERE schemaname = 'public' AND tablename = 'knowledge_retrieval_leaf'
            AND policyname = 'tenant_isolation'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("knowledge_retrieval_leaf policy");
    assert_eq!(policy, 1);

    // Every new FK/check holds for a writer that bypasses the action layer. The attribution
    // column inference_call.run_id is deliberately not an FK (see the registry); the shape
    // checks and the two tenant-composite FKs are enforced.
    let error = sqlx::query(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome, trace_id)
         VALUES ($1, 'data.test', 'h', 'ok', ' padded ')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("action_invocation.trace_id must be trimmed non-blank");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("action_invocation_trace_id_shape"),
        "{error}"
    );

    let error = sqlx::query(
        "INSERT INTO eval_trace (tenant_id, eval_run_id, case_id, rep, turns, sha256, bytes)
         VALUES ($1, $2, $3, 0, '[]'::jsonb, 'x', 2)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .execute(&pg.super_pool)
    .await
    .expect_err("eval_trace.eval_run_id must be checked by its FK");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("eval_trace_eval_run_fk"),
        "{error}"
    );

    let error = sqlx::query(
        "INSERT INTO knowledge_retrieval (tenant_id, capability_id, packs, hits, degraded, run_id)
         VALUES ($1, $2, 0, 0, false, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .execute(&pg.super_pool)
    .await
    .expect_err("knowledge_retrieval.run_id must be checked by its FK");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("knowledge_retrieval_run_fk"),
        "{error}"
    );

    let error = sqlx::query(
        "INSERT INTO document (tenant_id, kind, title, status, external_ref)
         VALUES ($1, 'document', 'x', 'active', '  ')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("document.external_ref must be a trimmed non-blank reference");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("document_external_ref_shape"),
        "{error}"
    );

    let error = sqlx::query(
        "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id)
         VALUES ($1, 't', 't', '   ', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .execute(&pg.super_pool)
    .await
    .expect_err("event.aggregate_type must not be blank");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("event_aggregate_type_not_blank"),
        "{error}"
    );

    let error = sqlx::query(
        "INSERT INTO audit_event (tenant_id, action, status, resource_type, resource_id)
         VALUES ($1, 'cards.get', 'ok', NULL, $2)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .execute(&pg.super_pool)
    .await
    .expect_err("audit_event.resource_id needs its resource_type discriminator");
    assert_eq!(
        constraint_of(&error).as_deref(),
        Some("audit_event_resource_type_pair"),
        "{error}"
    );

    // The lineage read model resolves the correlation id through the recorded correlation
    // columns and no longer emits the old open loose-trace-id gap.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({
            "subject_type": "action_invocation",
            "subject_id": action_invocation.to_string(),
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert!(
        answer["proven"].as_bool() == Some(true),
        "the correlation edges are recorded evidence: {answer}"
    );
    let gaps = answer["gaps"].as_array().expect("gaps");
    assert!(
        gaps.iter()
            .all(|gap| gap["code"] != "loose_trace_id_reference"),
        "the closed loose trace gap must not be emitted: {answer}"
    );
    let descendants = answer["descendants"].as_array().expect("descendants");
    assert_evidence_on_every_edge(descendants, "action invocation descendants");
    let trace_edge = descendants
        .iter()
        .find(|edge| {
            edge["relation"] == "correlates_trace"
                && edge["to"]["node_type"] == "inference_call"
                && edge["to"]["id"] == fixture.inference.to_string()
        })
        .unwrap_or_else(|| panic!("trace correlation edge missing: {answer}"));
    assert_eq!(trace_edge["from"]["node_type"], "action_invocation");
    assert_eq!(trace_edge["evidence"]["table"], "action_invocation");
    assert_eq!(trace_edge["evidence"]["column"], "trace_id");
    assert_eq!(trace_edge["evidence"]["value"], "trace-lineage-7");

    // Polymorphic event aggregate: a registered type resolves to its row; a missing row is
    // still named as an open gap (never claimed proven).
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "event", "subject_id": event_id.to_string()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert!(answer["proven"].as_bool() == Some(true), "{answer}");
    let ancestors = answer["ancestors"].as_array().expect("event ancestors");
    assert_evidence_on_every_edge(ancestors, "event ancestors");
    let emitted = ancestors
        .iter()
        .find(|edge| {
            edge["relation"] == "emits_event"
                && edge["from"]["node_type"] == "card"
                && edge["from"]["id"] == fixture.card.to_string()
                && edge["to"]["id"] == event_id.to_string()
        })
        .unwrap_or_else(|| panic!("event aggregate edge missing: {answer}"));
    assert_eq!(emitted["evidence"]["table"], "event");
    assert_eq!(emitted["evidence"]["column"], "aggregate_id");
    assert_eq!(emitted["evidence"]["value"], fixture.card.to_string());

    let missing_event: Uuid = sqlx::query_scalar(
        "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id)
         VALUES ($1, 'card:missing', 'card.updated', 'card', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .fetch_one(&pg.super_pool)
    .await
    .expect("missing-target event");
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "event", "subject_id": missing_event.to_string()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert!(
        answer["proven"].as_bool() == Some(false),
        "an event whose target row is missing is not proven: {answer}"
    );
    assert!(
        answer["gaps"]
            .as_array()
            .expect("gaps")
            .iter()
            .any(|gap| { gap["code"] == "event_aggregate_missing" && gap["status"] == "open" }),
        "the missing aggregate target is named as an open gap: {answer}"
    );

    // Polymorphic audit resource resolves to its card row.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "audit_event", "subject_id": audit_id.to_string()}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    assert!(answer["proven"].as_bool() == Some(true), "{answer}");
    let ancestors = answer["ancestors"].as_array().expect("audit ancestors");
    assert_evidence_on_every_edge(ancestors, "audit event ancestors");
    let audited = ancestors
        .iter()
        .find(|edge| {
            edge["relation"] == "audited"
                && edge["from"]["node_type"] == "card"
                && edge["from"]["id"] == fixture.card.to_string()
                && edge["to"]["id"] == audit_id.to_string()
        })
        .unwrap_or_else(|| panic!("audit resource edge missing: {answer}"));
    assert_eq!(audited["evidence"]["table"], "audit_event");
    assert_eq!(audited["evidence"]["column"], "resource_id");
    assert_eq!(audited["evidence"]["value"], fixture.card.to_string());
    assert!(
        answer["gaps"]
            .as_array()
            .expect("gaps")
            .iter()
            .all(|gap| gap["code"] != "audit_event_resource_unresolved"),
        "the registered card resource resolved without a gap: {answer}"
    );

    // The gap register marks the loose-ledger-references gap closed with real evidence.
    let (status, body) = call(
        &pg,
        &seeded,
        "data.lineage_query",
        json!({"subject_type": "gaps"}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer = output(&body);
    let gap = answer["gaps"]
        .as_array()
        .expect("gap register rows")
        .iter()
        .find(|gap| gap["code"] == "loose_ledger_references")
        .unwrap_or_else(|| panic!("gap register lacks loose_ledger_references: {answer}"));
    assert_eq!(gap["status"], "closed", "{gap}");
    assert!(
        !gap["evidence"].as_str().unwrap_or("").is_empty(),
        "closed gap lacks its evidence: {gap}"
    );
    assert!(
        answer["proven"].as_bool() == Some(true),
        "every recorded gap is closed by evidence: {answer}"
    );
}
