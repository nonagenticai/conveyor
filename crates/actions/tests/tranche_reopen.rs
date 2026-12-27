//! conveyor#3728 — the governed `tranches.reopen` action; conveyor#4282 — the planned genesis
//! tranche authorisation.
//!
//! A closed or authorised tranche returns to `planned`, the programme's genesis tranche is
//! re-authorised, or a planned genesis tranche is authorised (conveyor#4282), only under an
//! approved human `tranche.reopen` gate naming the tranche. The reopen clears the prior
//! authorisation fields, records the reason and decision reference on the gate that authorised
//! it, emits a `spine.changed` event, and refuses every other state or missing gate without
//! writing.

use crate::support;

use conveyor_actions::spine::TRANCHE_REOPEN_GATE;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::{begin_scoped, spine};
use serde_json::{Value, json};
use uuid::Uuid;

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
        request_id: Some("rid-tranche-reopen".to_owned()),
        trace_id: Some("trace-tranche-reopen".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn programme(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(tenant_id)
        .bind(format!("Reopen {}", Uuid::now_v7().simple()))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the programme")
}

async fn tranche(
    pg: &support::Pg,
    tenant_id: Uuid,
    programme: Uuid,
    number: i32,
    state: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(number)
    .bind(state)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche")
}

async fn project(pg: &support::Pg, tenant_id: Uuid, programme: Uuid, tranche: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id)
         VALUES ($1, $2, 'Reopen project', 'active', $3, $4) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("RO-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

/// An approval row in the given state with one decision row when asked.
async fn gate_approval(
    pg: &support::Pg,
    tenant_id: Uuid,
    gate: &str,
    status: &str,
    target: &str,
    decision: Option<(&str, &str)>,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, $2, 'gate', $3, jsonb_build_object('target', $4::text))
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(gate)
    .bind(status)
    .bind(target.to_owned())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approval");
    if let Some((decision, kind)) = decision {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(tenant_id)
        .bind(id)
        .bind(support::reviewer_id(pg).await)
        .bind(decision)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("insert the approval decision");
    }
    id
}

/// An active document the reopen may cite as its decision; `published` controls whether it is
/// a valid published decision when inserted.
async fn decision_document(
    pg: &support::Pg,
    tenant_id: Uuid,
    publisher: Uuid,
    published: bool,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status, category, published_at, published_by)
         VALUES ($1, 'tranche reopen decision', 'document', 'active', 'decision',
                 CASE WHEN $2::boolean THEN now() ELSE NULL END,
                 CASE WHEN $2::boolean THEN $3 ELSE NULL END)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(published)
    .bind(publisher)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the decision document")
}

/// An approved `tranche.reopen` gate whose approve decision is a `rule` decision, optionally
/// naming a `delegation_ref`.
async fn rule_gate(
    pg: &support::Pg,
    tenant_id: Uuid,
    target: &str,
    delegation_ref: Option<&str>,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, $2, 'gate', 'approved', jsonb_build_object('target', $3::text))
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(TRANCHE_REOPEN_GATE)
    .bind(target.to_owned())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the rule gate");
    let via = delegation_ref.map(|reference| json!({"delegation_ref": reference}));
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
         VALUES ($1, $2, $3, 'approve', 'rule', $4)",
    )
    .bind(tenant_id)
    .bind(id)
    .bind(support::reviewer_id(pg).await)
    .bind(via)
    .execute(&pg.super_pool)
    .await
    .expect("insert the rule decision");
    id
}

/// The tranche row's state, authorisation fields and version as one JSON object.
async fn tranche_row(pg: &support::Pg, tenant_id: Uuid, tranche: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT jsonb_build_object(
                    'state', state,
                    'authorised_at', authorised_at,
                    'authorisation_review_id', authorisation_review_id,
                    'authorisation_approval_id', authorisation_approval_id,
                    'review_at', review_at,
                    'version', version)
           FROM programme_tranche
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the tranche row")
}

async fn approval_meta(pg: &support::Pg, tenant_id: Uuid, approval: Uuid) -> Value {
    sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(approval)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the approval meta")
}

async fn continue_review(pg: &support::Pg, tenant_id: Uuid, tranche: Uuid, user: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(tranche)
    .bind(user)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the continue review")
}

fn reopen_request(
    actor: Uuid,
    tranche: Uuid,
    approval: Uuid,
    to_state: Option<&str>,
    reason: &str,
    decision_ref: Option<Uuid>,
) -> InvokeRequest {
    let mut input = json!({
        "tranche_id": tranche,
        "approval_id": approval,
        "reason": reason,
    });
    if let Some(to_state) = to_state {
        input["to_state"] = json!(to_state);
    }
    if let Some(decision_ref) = decision_ref {
        input["decision_ref"] = json!(decision_ref);
    }
    request(actor, "tranches.reopen", input)
}

fn assert_approval_missing(error: &conveyor_actions::ActionError) {
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "approval_id", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "approval_missing",
        "{:?}",
        error.errors
    );
}

/// @verify=TRANCHE.REOPEN.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_tranche_reopens_to_planned_under_its_gate() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let review = continue_review(&pg, seeded.tenant_id, tranche, seeded.user_id).await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    // Prior authorisation fields the reopen must clear.
    sqlx::query(
        "UPDATE programme_tranche
            SET authorised_at = now(), review_at = now(),
                authorisation_review_id = $3, authorisation_approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(review)
    .bind(gate)
    .execute(&pg.super_pool)
    .await
    .expect("seed the prior authorisation fields");
    let before = tranche_row(&pg, seeded.tenant_id, tranche).await;
    let version_before = before["version"].as_i64().expect("a version");
    let decision_ref = decision_document(&pg, seeded.tenant_id, seeded.user_id, true).await;

    // `to_state` omitted defaults to planned.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            gate,
            None,
            "the remediation reset returns the tranche to planned",
            Some(decision_ref),
        ),
    )
    .await
    .expect("an approved tranche.reopen gate reopens the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let out = output(&outcome.body);
    assert_eq!(out["state"], "planned", "{}", outcome.body);
    assert_eq!(out["authorised_at"], Value::Null, "{}", outcome.body);
    assert_eq!(
        out["authorisation_review_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(
        out["authorisation_approval_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(out["review_at"], Value::Null, "{}", outcome.body);
    assert_eq!(
        out["version"].as_i64(),
        Some(version_before + 1),
        "{}",
        outcome.body
    );

    let after = tranche_row(&pg, seeded.tenant_id, tranche).await;
    assert_eq!(after["state"], "planned", "{after}");
    assert_eq!(after["authorised_at"], Value::Null, "{after}");
    assert_eq!(after["authorisation_review_id"], Value::Null, "{after}");
    assert_eq!(after["authorisation_approval_id"], Value::Null, "{after}");
    assert_eq!(after["review_at"], Value::Null, "{after}");
    assert_eq!(after["version"], json!(version_before + 1), "{after}");

    // The reopen record lives on the gate that authorised it.
    let meta = approval_meta(&pg, seeded.tenant_id, gate).await;
    assert_eq!(
        meta["reopen"]["reopen_approval_id"],
        json!(gate.to_string()),
        "{meta}"
    );
    assert_eq!(
        meta["reopen"]["tranche_id"],
        json!(tranche.to_string()),
        "{meta}"
    );
    assert_eq!(meta["reopen"]["to_state"], json!("planned"), "{meta}");
    assert_eq!(
        meta["reopen"]["reason"],
        json!("the remediation reset returns the tranche to planned"),
        "{meta}"
    );
    assert_eq!(
        meta["reopen"]["decision_ref"],
        json!(decision_ref.to_string()),
        "{meta}"
    );
    assert!(meta["reopen"]["reopened_at"].is_string(), "{meta}");

    // The event records the reopen.
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'programme_tranche'
            AND aggregate_id = $2 AND payload->>'op' = 'reopened'",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the reopen events");
    assert_eq!(events, 1, "one spine.changed event records the reopen");

    // `tranches.list` reads the tranche back as planned.
    let listed = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "tranches.list",
            json!({"programme_id": programme}),
        ),
    )
    .await
    .expect("tranches.list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed.body)["items"]
        .as_array()
        .expect("tranche items");
    let row = items
        .iter()
        .find(|row| row["id"] == json!(tranche.to_string()))
        .unwrap_or_else(|| panic!("the reopened tranche is listed: {}", listed.body));
    assert_eq!(row["state"], "planned", "{row}");
}

/// @verify=TRANCHE.REOPEN.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reopen_without_its_approved_gate_is_refused() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let before = tranche_row(&pg, seeded.tenant_id, tranche).await;
    let target = tranche.to_string();

    // A cited approval that does not exist.
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            Uuid::now_v7(),
            None,
            "no gate",
            None,
        ),
    )
    .await
    .expect_err("a reopen citing an unknown approval is refused");
    assert_approval_missing(&error);
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, tranche).await,
        before,
        "a refused reopen changed the tranche row"
    );

    // An approved gate opened for another action.
    let wrong_gate = gate_approval(
        &pg,
        seeded.tenant_id,
        "tranches.review",
        "approved",
        &target,
        Some(("approve", "human")),
    )
    .await;
    // The right gate, still pending.
    let pending = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "pending",
        &target,
        Some(("approve", "human")),
    )
    .await;
    // An approved `tranche.reopen` gate that names a different object.
    let wrong_target = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &Uuid::now_v7().to_string(),
        Some(("approve", "human")),
    )
    .await;
    // An approved gate only a machine decided is not a human authorisation.
    let machine_only = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &target,
        Some(("approve", "agent")),
    )
    .await;

    for (approval, label) in [
        (wrong_gate, "an approved gate for another action"),
        (pending, "a pending gate"),
        (wrong_target, "an approved gate naming another tranche"),
        (machine_only, "a machine-only decision"),
    ] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            reopen_request(seeded.user_id, tranche, approval, None, "no gate", None),
        )
        .await
        .expect_err("a reopen without its approved gate is refused");
        assert_eq!(error.status, 422, "{label}: {}", error.detail);
        assert_eq!(error.errors.len(), 1, "{label}: {:?}", error.errors);
        assert_eq!(
            error.errors[0].field, "approval_id",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            error.errors[0].code, "approval_missing",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            tranche_row(&pg, seeded.tenant_id, tranche).await,
            before,
            "{label}: a refused reopen changed the tranche row"
        );
        assert!(
            approval_meta(&pg, seeded.tenant_id, approval)
                .await
                .get("reopen")
                .is_none(),
            "{label}: a refused reopen recorded a reopen on its approval"
        );
    }
}

/// @verify=TRANCHE.REOPEN.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_that_cannot_be_reopened_is_refused() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, tranche).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(seeded.user_id, tranche, gate, None, "cannot reopen", None),
    )
    .await
    .expect_err("a planned tranche cannot be reopened");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_reopenable", "{}", error.detail);
    assert!(
        error.detail.contains("planned"),
        "the refusal names the state: {}",
        error.detail
    );
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, tranche).await,
        before,
        "a refused reopen changed the tranche row"
    );
    assert!(
        approval_meta(&pg, seeded.tenant_id, gate)
            .await
            .get("reopen")
            .is_none(),
        "a refused reopen recorded a reopen on its approval"
    );
}

/// @verify=TRANCHE.REOPEN.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_authorised_tranche_returns_to_planned() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "authorised").await;
    let review = continue_review(&pg, seeded.tenant_id, tranche, seeded.user_id).await;
    sqlx::query(
        "UPDATE programme_tranche
            SET authorised_at = now(), authorisation_review_id = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(review)
    .execute(&pg.super_pool)
    .await
    .expect("seed the authorisation");
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let project = project(&pg, seeded.tenant_id, programme, tranche).await;
    let before = tranche_row(&pg, seeded.tenant_id, tranche).await;
    let version_before = before["version"].as_i64().expect("a version");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            gate,
            Some("planned"),
            "the tranche returns to the remediation sequence",
            None,
        ),
    )
    .await
    .expect("an approved tranche.reopen gate returns the authorised tranche to planned");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let out = output(&outcome.body);
    assert_eq!(out["state"], "planned", "{}", outcome.body);
    assert_eq!(out["authorised_at"], Value::Null, "{}", outcome.body);
    assert_eq!(
        out["authorisation_review_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(
        out["authorisation_approval_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(
        out["version"].as_i64(),
        Some(version_before + 1),
        "{}",
        outcome.body
    );

    // A project start in that tranche is refused 409 tranche_not_authorised.
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "projects.execute",
            json!({"project_id": project}),
        ),
    )
    .await
    .expect_err("a project in the reopened planned tranche cannot start");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_authorised", "{}", error.detail);
}

/// @verify=TRANCHE.REOPEN.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_genesis_tranche_is_authorised_under_the_gate() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let _next = tranche(&pg, seeded.tenant_id, programme, 1, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &genesis.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let project = project(&pg, seeded.tenant_id, programme, genesis).await;
    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;
    let version_before = before["version"].as_i64().expect("a version");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            genesis,
            gate,
            Some("authorised"),
            "the remediation reset re-authorises the genesis tranche",
            None,
        ),
    )
    .await
    .expect("an approved tranche.reopen gate authorises the genesis tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let out = output(&outcome.body);
    assert_eq!(out["state"], "authorised", "{}", outcome.body);
    assert!(out["authorised_at"].is_string(), "{}", outcome.body);
    assert_eq!(
        out["authorisation_approval_id"],
        json!(gate.to_string()),
        "{}",
        outcome.body
    );
    assert_eq!(
        out["authorisation_review_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(out["review_at"], Value::Null, "{}", outcome.body);
    assert_eq!(
        out["version"].as_i64(),
        Some(version_before + 1),
        "{}",
        outcome.body
    );

    let row = tranche_row(&pg, seeded.tenant_id, genesis).await;
    assert_eq!(row["state"], "authorised", "{row}");
    assert!(row["authorised_at"].is_string(), "{row}");
    assert_eq!(
        row["authorisation_approval_id"],
        json!(gate.to_string()),
        "{row}"
    );
    assert_eq!(row["authorisation_review_id"], Value::Null, "{row}");
    assert_eq!(row["review_at"], Value::Null, "{row}");

    let meta = approval_meta(&pg, seeded.tenant_id, gate).await;
    assert_eq!(
        meta["reopen"]["reopen_approval_id"],
        json!(gate.to_string()),
        "{meta}"
    );
    assert_eq!(meta["reopen"]["to_state"], json!("authorised"), "{meta}");
    assert_eq!(meta["reopen"]["decision_ref"], Value::Null, "{meta}");

    // A project start in the re-authorised genesis tranche passes the tranche-authorised guard.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped transaction");
    let allowed =
        spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "the re-authorised genesis tranche admits a project start: {allowed:?}"
    );
}

/// @verify=TRANCHE.REOPEN.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_genesis_tranche_cannot_be_authorised_by_reopen() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let _first = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let second = tranche(&pg, seeded.tenant_id, programme, 1, "closed").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &second.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, second).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            second,
            gate,
            Some("authorised"),
            "only the genesis tranche can be re-authorised",
            None,
        ),
    )
    .await
    .expect_err("a non-genesis tranche cannot be re-authorised by reopen");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_reopen_not_genesis", "{}", error.detail);
    assert!(
        error.detail.contains("genesis"),
        "the refusal names the genesis-only rule: {}",
        error.detail
    );
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, second).await,
        before,
        "a refused reopen changed the tranche row"
    );
    assert!(
        approval_meta(&pg, seeded.tenant_id, gate)
            .await
            .get("reopen")
            .is_none(),
        "a refused reopen recorded a reopen on its approval"
    );
}

/// A cited `decision_ref` must name an active, published `decision` document in the tenant;
/// a dangling UUID, an unpublished document or a non-decision document is refused without
/// writing the tranche or the approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_ref_must_name_a_published_decision_document() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, tranche).await;
    let dangling = Uuid::now_v7();
    let unpublished = decision_document(&pg, seeded.tenant_id, seeded.user_id, false).await;
    let not_a_decision = decision_document(&pg, seeded.tenant_id, seeded.user_id, true).await;
    sqlx::query("UPDATE document SET category = 'note' WHERE id = $1")
        .bind(not_a_decision)
        .execute(&pg.super_pool)
        .await
        .expect("change the category");

    for (label, reference) in [
        ("a dangling uuid", dangling),
        ("an unpublished decision", unpublished),
        ("a non-decision document", not_a_decision),
    ] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            reopen_request(
                seeded.user_id,
                tranche,
                gate,
                None,
                "invalid decision reference",
                Some(reference),
            ),
        )
        .await
        .expect_err("a decision_ref that is not a published decision is refused");
        assert_eq!(error.status, 422, "{label}: {}", error.detail);
        assert_eq!(error.errors.len(), 1, "{label}: {:?}", error.errors);
        assert_eq!(
            error.errors[0].field, "decision_ref",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            error.errors[0].code, "decision_ref_invalid",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            tranche_row(&pg, seeded.tenant_id, tranche).await,
            before,
            "{label}: a refused reopen changed the tranche row"
        );
        assert!(
            approval_meta(&pg, seeded.tenant_id, gate)
                .await
                .get("reopen")
                .is_none(),
            "{label}: a refused reopen recorded a reopen on its approval"
        );
    }
}

/// Mirror of `spine_gates::a_delegated_rule_decision_resumes_under_a_published_decision` for
/// the reopen gate: a rule decision naming an active published `decision` delegation is
/// accepted, while a rule without a delegation and a rule naming an unpublished document are
/// refused as approval_missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_rule_decision_reopens_under_a_published_decision() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let tranche = tranche(&pg, seeded.tenant_id, programme, 0, "closed").await;
    let target = tranche.to_string();
    let delegation = decision_document(&pg, seeded.tenant_id, seeded.user_id, false).await;

    let no_delegation = rule_gate(&pg, seeded.tenant_id, &target, None).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            no_delegation,
            None,
            "a rule without a delegation",
            None,
        ),
    )
    .await
    .expect_err("a rule decision without a delegation cannot reopen a tranche");
    assert_approval_missing(&error);

    let unpublished = rule_gate(
        &pg,
        seeded.tenant_id,
        &target,
        Some(&delegation.to_string()),
    )
    .await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            unpublished,
            None,
            "an unpublished delegation",
            None,
        ),
    )
    .await
    .expect_err("a rule decision under an unpublished delegation cannot reopen a tranche");
    assert_approval_missing(&error);

    sqlx::query("UPDATE document SET published_at = now(), published_by = $2 WHERE id = $1")
        .bind(delegation)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("publish the delegation");
    let published = rule_gate(
        &pg,
        seeded.tenant_id,
        &target,
        Some(&delegation.to_string()),
    )
    .await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            published,
            None,
            "a delegated rule decision reopens the tranche",
            None,
        ),
    )
    .await
    .expect("a delegated rule decision reopens the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["state"],
        "planned",
        "{}",
        outcome.body
    );

    let (kind, via): (String, Value) =
        sqlx::query_as("SELECT decided_by_kind, via FROM approval_decision WHERE approval_id = $1")
            .bind(published)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the delegated decision");
    assert_eq!(kind, "rule", "a delegated decision is a rule, never human");
    assert_eq!(via["delegation_ref"], json!(delegation.to_string()));
}

/// @verify=GENESIS.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_planned_genesis_tranche_is_authorised_under_its_gate() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let _next = tranche(&pg, seeded.tenant_id, programme, 1, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &genesis.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let decision_ref = decision_document(&pg, seeded.tenant_id, seeded.user_id, true).await;
    let project = project(&pg, seeded.tenant_id, programme, genesis).await;
    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;
    let version_before = before["version"].as_i64().expect("a version");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            genesis,
            gate,
            Some("authorised"),
            "the A4 act authorises the re-baselined genesis tranche",
            Some(decision_ref),
        ),
    )
    .await
    .expect("an approved tranche.reopen gate authorises a planned genesis tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let out = output(&outcome.body);
    assert_eq!(out["state"], "authorised", "{}", outcome.body);
    assert!(out["authorised_at"].is_string(), "{}", outcome.body);
    assert_eq!(
        out["authorisation_approval_id"],
        json!(gate.to_string()),
        "{}",
        outcome.body
    );
    assert_eq!(
        out["authorisation_review_id"],
        Value::Null,
        "{}",
        outcome.body
    );
    assert_eq!(out["review_at"], Value::Null, "{}", outcome.body);
    assert_eq!(
        out["version"].as_i64(),
        Some(version_before + 1),
        "{}",
        outcome.body
    );

    let row = tranche_row(&pg, seeded.tenant_id, genesis).await;
    assert_eq!(row["state"], "authorised", "{row}");
    assert!(row["authorised_at"].is_string(), "{row}");
    assert_eq!(
        row["authorisation_approval_id"],
        json!(gate.to_string()),
        "{row}"
    );
    assert_eq!(row["authorisation_review_id"], Value::Null, "{row}");
    assert_eq!(row["review_at"], Value::Null, "{row}");

    // The reopen record lives on the gate that authorised it.
    let meta = approval_meta(&pg, seeded.tenant_id, gate).await;
    assert_eq!(
        meta["reopen"]["reopen_approval_id"],
        json!(gate.to_string()),
        "{meta}"
    );
    assert_eq!(
        meta["reopen"]["tranche_id"],
        json!(genesis.to_string()),
        "{meta}"
    );
    assert_eq!(meta["reopen"]["to_state"], json!("authorised"), "{meta}");
    assert_eq!(
        meta["reopen"]["decision_ref"],
        json!(decision_ref.to_string()),
        "{meta}"
    );
    assert!(meta["reopen"]["reopened_at"].is_string(), "{meta}");

    // The event records the reopen.
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'programme_tranche'
            AND aggregate_id = $2 AND payload->>'op' = 'reopened'",
    )
    .bind(seeded.tenant_id)
    .bind(genesis)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the reopen events");
    assert_eq!(events, 1, "one spine.changed event records the reopen");

    // A project start in the authorised genesis tranche passes the tranche-authorised guard.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped transaction");
    let allowed =
        spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "the authorised genesis tranche admits a project start: {allowed:?}"
    );
}

/// @verify=GENESIS.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_planned_genesis_authorisation_without_its_approved_gate_is_refused() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;
    let target = genesis.to_string();

    // A cited approval that does not exist.
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            genesis,
            Uuid::now_v7(),
            Some("authorised"),
            "no gate",
            None,
        ),
    )
    .await
    .expect_err("a planned genesis authorisation citing an unknown approval is refused");
    assert_approval_missing(&error);
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, genesis).await,
        before,
        "a refused authorisation changed the tranche row"
    );

    // An approved gate opened for another action.
    let wrong_gate = gate_approval(
        &pg,
        seeded.tenant_id,
        "tranches.review",
        "approved",
        &target,
        Some(("approve", "human")),
    )
    .await;
    // The right gate, still pending.
    let pending = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "pending",
        &target,
        Some(("approve", "human")),
    )
    .await;
    // An approved `tranche.reopen` gate that names a different object.
    let wrong_target = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &Uuid::now_v7().to_string(),
        Some(("approve", "human")),
    )
    .await;
    // An approved gate only a machine decided is not a human authorisation.
    let machine_only = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &target,
        Some(("approve", "agent")),
    )
    .await;

    for (approval, label) in [
        (wrong_gate, "an approved gate for another action"),
        (pending, "a pending gate"),
        (wrong_target, "an approved gate naming another tranche"),
        (machine_only, "a machine-only decision"),
    ] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            reopen_request(
                seeded.user_id,
                genesis,
                approval,
                Some("authorised"),
                "no gate",
                None,
            ),
        )
        .await
        .expect_err("a planned genesis authorisation without its approved gate is refused");
        assert_eq!(error.status, 422, "{label}: {}", error.detail);
        assert_eq!(error.errors.len(), 1, "{label}: {:?}", error.errors);
        assert_eq!(
            error.errors[0].field, "approval_id",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            error.errors[0].code, "approval_missing",
            "{label}: {:?}",
            error.errors
        );
        assert_eq!(
            tranche_row(&pg, seeded.tenant_id, genesis).await,
            before,
            "{label}: a refused authorisation changed the tranche row"
        );
        assert!(
            approval_meta(&pg, seeded.tenant_id, approval)
                .await
                .get("reopen")
                .is_none(),
            "{label}: a refused authorisation recorded a reopen on its approval"
        );
    }
}

/// @verify=GENESIS.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_planned_non_genesis_tranche_cannot_be_authorised_by_reopen() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let _genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let second = tranche(&pg, seeded.tenant_id, programme, 1, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &second.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, second).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            second,
            gate,
            Some("authorised"),
            "a planned non-genesis tranche cannot be authorised by reopen",
            None,
        ),
    )
    .await
    .expect_err("a planned non-genesis tranche cannot be authorised by reopen");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_reopenable", "{}", error.detail);
    assert!(
        error.detail.contains("planned"),
        "the refusal names the state: {}",
        error.detail
    );
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, second).await,
        before,
        "a refused authorisation changed the tranche row"
    );
    assert!(
        approval_meta(&pg, seeded.tenant_id, gate)
            .await
            .get("reopen")
            .is_none(),
        "a refused authorisation recorded a reopen on its approval"
    );
}

/// @verify=GENESIS.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_planned_genesis_cannot_reopen_to_planned_and_closed_paths_are_unchanged() {
    let (pg, seeded) = fixture().await;

    // A planned genesis tranche cannot reopen to planned (explicit or omitted `to_state`).
    let programme_a = programme(&pg, seeded.tenant_id).await;
    let planned_genesis = tranche(&pg, seeded.tenant_id, programme_a, 0, "planned").await;
    let gate_a = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &planned_genesis.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, planned_genesis).await;
    for to_state in [None, Some("planned")] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            reopen_request(
                seeded.user_id,
                planned_genesis,
                gate_a,
                to_state,
                "a planned genesis cannot return to planned",
                None,
            ),
        )
        .await
        .expect_err("a planned genesis tranche cannot be reopened to planned");
        assert_eq!(error.status, 409, "{}", error.detail);
        assert_eq!(error.code, "tranche_not_reopenable", "{}", error.detail);
        assert!(
            error.detail.contains("planned"),
            "the refusal names the state: {}",
            error.detail
        );
        assert_eq!(
            tranche_row(&pg, seeded.tenant_id, planned_genesis).await,
            before,
            "a refused reopen changed the tranche row"
        );
        assert!(
            approval_meta(&pg, seeded.tenant_id, gate_a)
                .await
                .get("reopen")
                .is_none(),
            "a refused reopen recorded a reopen on its approval"
        );
    }

    // A closed genesis tranche still authorises under its gate (unchanged).
    let programme_b = programme(&pg, seeded.tenant_id).await;
    let closed_genesis = tranche(&pg, seeded.tenant_id, programme_b, 0, "closed").await;
    let _next = tranche(&pg, seeded.tenant_id, programme_b, 1, "planned").await;
    let gate_b = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &closed_genesis.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            closed_genesis,
            gate_b,
            Some("authorised"),
            "the closed genesis tranche still authorises",
            None,
        ),
    )
    .await
    .expect("a closed genesis tranche still authorises under its gate");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["state"],
        "authorised",
        "{}",
        outcome.body
    );

    // A closed non-genesis tranche is still refused `tranche_reopen_not_genesis` (unchanged).
    let programme_c = programme(&pg, seeded.tenant_id).await;
    let _first = tranche(&pg, seeded.tenant_id, programme_c, 0, "closed").await;
    let second = tranche(&pg, seeded.tenant_id, programme_c, 1, "closed").await;
    let gate_c = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &second.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            second,
            gate_c,
            Some("authorised"),
            "a closed non-genesis tranche is still refused",
            None,
        ),
    )
    .await
    .expect_err("a closed non-genesis tranche cannot be re-authorised by reopen");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_reopen_not_genesis", "{}", error.detail);
}
