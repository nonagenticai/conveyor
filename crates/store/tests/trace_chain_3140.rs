//! SPEC_V2 §8.5 trace chain — requirement → artefact → contract → charter → WBS → card → run →
//! evidence, with the new `architecture_contract`, `wbs_node` and `approval` ends.
//!
//! `cargo test -p conveyor-store --test trace_chain_3140`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::trace_link::{NewTraceLink, TraceRoot, insert_trace_link_tx, view_trace_tx};
use serde_json::json;
use uuid::Uuid;

/// RULESP2.1 — the trace chain resolves architecture_contract, wbs_node and approval ends and
/// `view_trace_tx` returns the whole chain from the requirement root.
#[tokio::test]
async fn the_trace_view_walks_the_full_chain_from_requirement_to_evidence() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "trace-chain-3140").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    // The chain's rows, in the tenant: architecture artefact, approved architecture contract,
    // approved charter, WBS deliverable, the seeded card/run, one step, one runner artefact and
    // one governed tool call (the evidence end).
    let artefact_row: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title, status)
         VALUES ($1, $2, 'a', 'psa', 'catalog', 'Chain artefact', 'approved')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the architecture artefact");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'g', 'Chain contract', 'live')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the architecture contract");
    let charter: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, status)
         VALUES ($1, 'charter', 'chain-charter', 'Chain charter', 'approved')
         RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the charter");
    let wbs: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'deliverable', 'Chain deliverable')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the WBS deliverable");

    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'cards.get', 'succeeded') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the run step");

    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, status)
         VALUES ($1, 'run.execute', $2, $3, 'succeeded') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(format!("run:{}", seed.run))
    .bind(json!({"run_id": seed.run}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the run.execute job");
    let attempt: Uuid = sqlx::query_scalar(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status)
         VALUES ($1, $2, 1, 'test:latest', 'test', 'test-run', '{}'::jsonb, 'succeeded')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(job)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the runner attempt");
    let runner_artefact: Uuid = sqlx::query_scalar(
        "INSERT INTO runner_artefact
             (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
         VALUES ($1, $2, 'summary.txt', repeat('a', 64), 12, 'text/plain', 'run/summary.txt')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(attempt)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the runner artefact");
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner)
         VALUES ($1, 'chain_test', 1, 'Chain trace', 'chain_test', 'test') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the toolkit");
    let tool: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, handler_action)
         VALUES ($1, $2, 'call', '{}'::jsonb, 'read', 'tools.probe') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(toolkit)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the tool");
    let evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_call
             (tenant_id, run_id, run_step_id, card_id, tool_id, tool_key, toolkit_key,
              toolkit_version, input_hash, status, latency_ms, http_status)
         VALUES ($1, $2, $3, $4, $5, 'chain_test.call', 'chain_test', 1, repeat('b', 64), 'ok', 5, 200)
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.run)
    .bind(step)
    .bind(seed.card)
    .bind(tool)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the governed tool call");

    // Every chain edge goes through the tenant-scoped writer, which resolves both ends and
    // checks the end-type vocabulary: requirement → artefact → contract → charter → WBS → card
    // → run → step → evidence, plus the approval end.
    let edges = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let pairs = [
            (
                "governed_asset",
                seed.asset,
                "architecture_artifact",
                artefact_row,
            ),
            (
                "architecture_artifact",
                artefact_row,
                "architecture_contract",
                contract,
            ),
            ("architecture_contract", contract, "governed_asset", charter),
            ("governed_asset", charter, "wbs_node", wbs),
            ("wbs_node", wbs, "card", seed.card),
            ("card", seed.card, "run", seed.run),
            ("run", seed.run, "step", step),
            ("step", step, "artefact", runner_artefact),
            ("artefact", runner_artefact, "evidence", evidence),
            ("card", seed.card, "approval", seed.approval),
        ];
        let mut created = Vec::new();
        for (from_type, from_id, to_type, to_id) in pairs {
            let edge = insert_trace_link_tx(
                &mut tx,
                tenant,
                &NewTraceLink::new(from_type, from_id, to_type, to_id),
            )
            .await
            .unwrap_or_else(|error| panic!("{from_type} -> {to_type}: {error}"));
            created.push(edge.id);
        }
        tx.commit().await.expect("commit the chain");
        created
    };

    let view = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let view = view_trace_tx(&mut tx, tenant, TraceRoot::Requirement(seed.asset))
            .await
            .expect("the requirement view");
        tx.rollback().await.expect("roll back the read");
        view
    };
    assert!(!view.truncated, "the chain is under every cap");
    let has_node = |node_type: &str, id: Uuid| {
        view.nodes
            .iter()
            .any(|node| node.node_type == node_type && node.id == id)
    };
    assert!(has_node("governed_asset", seed.asset), "requirement node");
    assert!(
        has_node("architecture_artifact", artefact_row),
        "artefact node"
    );
    assert!(has_node("architecture_contract", contract), "contract node");
    assert!(has_node("governed_asset", charter), "charter node");
    assert!(has_node("wbs_node", wbs), "WBS node");
    assert!(has_node("card", seed.card), "card node");
    assert!(has_node("run", seed.run), "run node");
    assert!(has_node("step", step), "step node");
    assert!(has_node("artefact", runner_artefact), "artefact row node");
    assert!(has_node("evidence", evidence), "evidence node");
    assert!(has_node("approval", seed.approval), "approval node");
    for edge in &edges {
        assert!(
            view.edges.iter().any(|row| row.id == *edge),
            "chain edge {edge} is returned by the view"
        );
    }
    assert!(view.cards.iter().any(|card| card.id == seed.card));
    assert!(view.runs.iter().any(|run| run.id == seed.run));
    assert!(view.steps.iter().any(|step_row| step_row.id == step));
    assert!(view.artefacts.iter().any(|row| row.id == runner_artefact));
    assert!(
        view.evidence
            .iter()
            .any(|row| row.id == evidence && row.run_id == Some(seed.run))
    );
}
