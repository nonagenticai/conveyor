//! The Board decision's delegation is an ACTION INPUT (#1385).
//!
//! `decide_board_tx` writes the `approval_decision` row — its `decided_by_kind` and
//! `via.delegation_ref` — only when the action input carries `delegation_ref`. A caller that
//! puts it only in `evidence` used to get an approval with no decision record: the defect
//! measured on 66 live contracts. These tests pin both halves: the evidence-only shape is
//! refused with `delegation_ref_not_input`, and the input-bound shape records the rule decision.
//!
//! The invocation is the operator lane (`Authority::Internal`, a service principal with the
//! tenant-admin role), which is the lane the deployed `conveyor admin action invoke` uses: the
//! machine channel intentionally forbids the architecture family.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The operator's invocation: the pod's admin CLI (service principal, tenant-admin role).
fn operator_request(action: &str, input: Value, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-1385".to_owned()),
        trace_id: Some("trace-1385".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<UsageContext>,
    }
}

async fn service_principal(pg: &support::Pg) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ('licence:svc-1', 'svc-1', 'service') RETURNING id",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the service principal")
}

/// The published standing-delegation decision the board acts under.
async fn published_delegation(pg: &support::Pg, tenant: Uuid, approver: Uuid) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'P0', 'Programme definition')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the governance project");
    sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, project_id, title, kind, status, category, publishable,
              published_at, published_by)
         VALUES ($1, $2, 'Standing delegation', 'document', 'active', 'decision', true,
                 now(), $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(approver)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the published delegation")
}

async fn active_board(pg: &support::Pg, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO governance_body
             (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
              members, status)
         VALUES ($1, 'architecture_board', 'board', 'Conveyor Architecture Board',
                 'Approve the delivery contracts', 'P0 programme board',
                 '{\"approval\": \"contracts\"}'::jsonb,
                 '[{\"role\": \"chief architect\"}]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board")
}

async fn draft_contract(pg: &support::Pg, tenant: Uuid) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'S99', 'A delivery project')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    sqlx::query_scalar(
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title, body)
         VALUES ($1, $2, 'delivery_contract', 'f', 'A delivery contract', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the contract")
}

#[tokio::test(flavor = "multi_thread")]
async fn the_board_decision_records_the_action_input() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let service = service_principal(&pg).await;
    let delegation = published_delegation(&pg, seeded.tenant_id, seeded.user_id).await;
    let board = active_board(&pg, seeded.tenant_id).await;
    let contract = draft_contract(&pg, seeded.tenant_id).await;

    // @verify=board-decide-refuses-evidence-only — the evidence-only call answers 409 and writes nothing.
    // Evidence names a delegation the action input does not: refused, and nothing written.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        operator_request(
            "architecture.board_decide",
            json!({
                "body_id": board,
                "decision": "approved",
                "evidence": {"delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract,
            }),
            service,
        ),
    )
    .await
    .expect_err("evidence-only delegation is refused");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(
        refused.code, "delegation_ref_not_input",
        "the refusal names the misplaced field"
    );
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND meta->>'subject_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(contract.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approvals");
    assert_eq!(approvals, 0, "a refused decision writes no approval row");

    // @verify=board-decide-records-the-input — the input-bound call writes the rule decision.
    // The delegation as the action input: the decision row records the rule and its authority.
    let decided = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        operator_request(
            "architecture.board_decide",
            json!({
                "body_id": board,
                "decision": "approved",
                "delegation_ref": delegation,
                "evidence": {"delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract,
            }),
            service,
        ),
    )
    .await
    .expect("the invocation answers");
    assert_eq!(decided.status, 201, "{}", decided.body);
    let approval_id = decided.body["output"]["approval_id"]
        .as_str()
        .expect("the board approval id")
        .to_owned();
    let (kind, via_ref): (String, Option<String>) = sqlx::query_as(
        "SELECT decided_by_kind, via->>'delegation_ref' FROM approval_decision
          WHERE approval_id = $1",
    )
    .bind(Uuid::parse_str(&approval_id).expect("approval id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the decision");
    assert_eq!(
        kind, "rule",
        "a service principal under the delegation decides as rule"
    );
    assert_eq!(via_ref.as_deref(), Some(delegation.to_string().as_str()));
}

/// @verify=PBI-06.3 — AS-06.3: a contract request with incomplete metadata is refused 422 and
/// writes no contract row.
#[tokio::test(flavor = "multi_thread")]
async fn a_contract_request_without_metadata_is_refused_with_422() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let service = service_principal(&pg).await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'META', 'Contract metadata')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");

    let base = |purpose: Option<&str>, scope: Option<&str>, review_date: Option<&str>| {
        let mut input = serde_json::Map::new();
        input.insert("project_id".to_owned(), json!(project));
        input.insert("kind".to_owned(), json!("delivery_contract"));
        input.insert("phase_code".to_owned(), json!("f"));
        input.insert("title".to_owned(), json!("Delivery contract"));
        if let Some(purpose) = purpose {
            input.insert("purpose".to_owned(), json!(purpose));
        }
        if let Some(scope) = scope {
            input.insert("scope".to_owned(), json!(scope));
        }
        if let Some(review_date) = review_date {
            input.insert("review_date".to_owned(), json!(review_date));
        }
        Value::Object(input)
    };

    for (missing, input) in [
        ("purpose", base(None, Some("delivery"), Some("2027-01-15"))),
        (
            "scope",
            base(Some("govern delivery"), None, Some("2027-01-15")),
        ),
        (
            "review_date",
            base(Some("govern delivery"), Some("delivery"), None),
        ),
        (
            "blank purpose",
            base(Some("   "), Some("delivery"), Some("2027-01-15")),
        ),
    ] {
        let refused = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            operator_request("architecture.contracts_request", input, service),
        )
        .await
        .expect_err(&format!("the request missing {missing} is refused"));
        assert_eq!(refused.status, 422, "{missing}: {refused:?}");
        let rows: i64 =
            sqlx::query_scalar("SELECT count(*) FROM architecture_contract WHERE tenant_id = $1")
                .bind(seeded.tenant_id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("count contracts");
        assert_eq!(
            rows, 0,
            "a refused request missing {missing} writes no contract row"
        );
    }

    // With all three metadata fields present the request is accepted and recorded.
    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        operator_request(
            "architecture.contracts_request",
            base(
                Some("govern the delivery"),
                Some("the delivery contract"),
                Some("2027-01-15"),
            ),
            service,
        ),
    )
    .await
    .expect("a complete contract request is accepted");
    assert_eq!(created.status, 201, "{}", created.body);
    let (purpose, scope, review_date): (Option<String>, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT purpose, scope, review_date::text FROM architecture_contract
              WHERE tenant_id = $1",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the written contract metadata");
    assert_eq!(purpose.as_deref(), Some("govern the delivery"));
    assert_eq!(scope.as_deref(), Some("the delivery contract"));
    assert_eq!(review_date.as_deref(), Some("2027-01-15"));
}
