//! conveyor#3728 — the governed `tranches.reopen` action; conveyor#4282 — the planned genesis
//! tranche authorisation.
//!
//! A closed or authorised tranche returns to `planned`, the programme's genesis tranche is
//! re-authorised, or a planned genesis tranche is authorised (conveyor#4282), only under an
//! approved human `tranche.reopen` gate naming the tranche. The reopen clears the prior
//! authorisation fields, records the reason and decision reference on the gate that authorised
//! it, emits a `spine.changed` event, and refuses every other state or missing gate without
//! writing.

use crate::agent_autonomy::{
    CHANGES_TO_THE_SETTING, change_the_setting, restore_the_setting, review_author, role_chosen,
};
use crate::person_decides::{agent_operated_approver, given_through, register};
use crate::support;

use conveyor_actions::spine::{TRANCHE_REOPEN_GATE, TRANCHE_RESUME_GATE};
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

    // #4677: a planned tranche is work-authorised automatically — the tranche gate admits the
    // project. Assert the gate directly so the assertion is about tranche authorisation, not
    // about whether this raw-inserted project carries a start card.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let allowed: Result<(), spine::PlanStoreError> =
        spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "a project in the reopened planned tranche is work-authorised: {allowed:?}"
    );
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

// ── the review of a tranche that was authorised again ──────────────────────────────────────

/// The fixture of the review scenarios: a running server with the catalogue, a programme and
/// its published delegation.
async fn review_fixture() -> (support::Pg, support::Running, support::Seeded, Uuid, String) {
    let (pg, seeded) = fixture().await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    (pg, running, seeded, programme, delegation)
}

/// The input of a complete review of `tranche` with `decision`.
async fn review_input(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: Uuid,
    tranche: Uuid,
    delegation: &str,
    decision: &str,
) -> Value {
    let mut evidence = support::tranche_review_evidence(pg, seeded, tranche).await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let document =
        support::tranche_review_document(running, "dev:alice", &programme.to_string()).await;
    json!({
        "id": tranche,
        "decision": decision,
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence,
    })
}

/// The gate of the review `input`, decided by [`support::REVIEWER`]. The gate also holds `input` as
/// the call it authorises, as the web sends it; an agent role reads there which document it judges.
async fn gate_naming_its_input(running: &support::Running, input: &Value) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "tranches.review",
                "kind": "action",
                "action": "tranches.review",
                "input": input,
                "proposed_input": input,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "request the tranche review gate: {body}");
    let gate: Uuid = body["output"]["id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("the tranche review gate");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "decide the tranche review gate: {body}");
    gate
}

/// Record the review `input` under `gate`.
async fn review_under(running: &support::Running, input: &Value, gate: Uuid) -> (u16, Value) {
    running
        .invoke_approved("tranches.review", "dev:alice", input.clone(), None, gate)
        .await
}

/// Review `tranche` with `continue` under its own gate, decided by the reviewer.
async fn review_continue(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: Uuid,
    tranche: Uuid,
    delegation: &str,
) -> (u16, Value) {
    let input = review_input(
        pg, running, seeded, programme, tranche, delegation, "continue",
    )
    .await;
    let gate = support::review_gate(running, "dev:alice", &input).await;
    review_under(running, &input, gate).await
}

fn assert_exit_gate_unavailable(status: u16, body: &Value) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tranche_exit_gate_unavailable", "{body}");
    let text = body.to_string();
    assert!(text.contains("#4677/#4597"), "{text}");
    assert!(text.contains("not built yet"), "{text}");
}

fn assert_gate_stale(status: u16, body: &Value) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tranche_review_approval_stale", "{body}");
}

fn assert_already_reviewed(status: u16, body: &Value) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tranche_already_reviewed", "{body}");
}

/// The tranche's reviews, oldest first, as whole rows.
async fn reviews(pg: &support::Pg, tenant_id: Uuid, tranche: Uuid) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(r) FROM programme_tranche_review r
          WHERE r.tenant_id = $1 AND r.tranche_id = $2 ORDER BY r.reviewed_at, r.id",
    )
    .bind(tenant_id)
    .bind(tranche)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tranche reviews")
}

/// Reopen `tranche` to `to_state` under an approved gate naming it.
async fn reopen(pg: &support::Pg, seeded: &support::Seeded, tranche: Uuid, to_state: &str) {
    let gate = gate_approval(
        pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            tranche,
            gate,
            Some(to_state),
            "the tranche starts again",
            None,
        ),
    )
    .await
    .expect("the tranche is reopened");
}

/// Record a complete `continue` review (the four evidence classes and a published document)
/// directly, a day in the past, so a later reopening or authorisation is newer than it.
async fn complete_continue_review(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: Uuid,
    tranche: Uuid,
) -> Uuid {
    let evidence = support::tranche_review_evidence(pg, seeded, tranche).await;
    let document =
        support::tranche_review_document(running, "dev:alice", &programme.to_string()).await;
    let document = Uuid::parse_str(&document).expect("the review document id");
    sqlx::query_scalar(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, document_id, reviewed_by, reviewed_at)
         VALUES ($1, $2, 'continue', $3, $4, $5, now() - interval '1 day')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(&evidence)
    .bind(document)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the complete review")
}

/// Record a `pause` review without its document and without one of the four evidence classes,
/// directly and a day in the past.
async fn incomplete_pause_review(pg: &support::Pg, seeded: &support::Seeded, tranche: Uuid) {
    let mut evidence = support::tranche_review_evidence(pg, seeded, tranche).await;
    evidence
        .as_object_mut()
        .expect("an evidence object")
        .remove("blueprint_alignment")
        .expect("the evidence class to leave out");
    sqlx::query(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, reviewed_by, reviewed_at)
         VALUES ($1, $2, 'pause', $3, $4, now() - interval '1 day')",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(&evidence)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the incomplete review");
}

/// @verify=TRREV.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_authorised_again_is_closed_by_a_new_review() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let before_genesis = tranche_row(&pg, tenant, genesis).await;
    let before_next = tranche_row(&pg, tenant, next).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, genesis, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_genesis);
    assert_eq!(tranche_row(&pg, tenant, next).await, before_next);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_incomplete_review_of_an_earlier_round_is_not_repaired() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "closed").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    continue_review(&pg, tenant, genesis, seeded.user_id).await;
    reopen(&pg, &seeded, genesis, "authorised").await;
    let before_row = tranche_row(&pg, tenant, genesis).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, genesis, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_row);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);

    // `pause` still records: in this round it is a review of its own, and the incomplete pause
    // of the earlier round stays as it was.
    let paused = tranche(&pg, tenant, programme, 2, "closed").await;
    incomplete_pause_review(&pg, &seeded, paused).await;
    reopen(&pg, &seeded, paused, "planned").await;
    let before = reviews(&pg, tenant, paused).await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        paused,
        &delegation,
        "pause",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let after = reviews(&pg, tenant, paused).await;
    assert_eq!(after.len(), 2, "{after:?}");
    assert_eq!(after[0], before[0], "the earlier review is unchanged");
    running.shutdown().await;
}

/// An incomplete review of the current round is repaired in place by the same decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_incomplete_pause_of_this_round_is_repaired_in_place() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "paused").await;
    incomplete_pause_review(&pg, &seeded, genesis).await;
    let before = reviews(&pg, tenant, genesis).await;
    assert!(before[0]["document_id"].is_null(), "{before:?}");
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "pause",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let after = reviews(&pg, tenant, genesis).await;
    assert_eq!(after.len(), 1, "no second review: {after:?}");
    assert_eq!(after[0]["id"], before[0]["id"]);
    assert_eq!(after[0]["document_id"], input["document_id"]);
    assert!(conveyor_domain::spine::tranche_review_has_evidence(
        &after[0]["evidence"]
    ));
    running.shutdown().await;
}

/// @verify=TRREV.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_returned_to_the_plan_is_reviewed_once_it_is_authorised() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let _genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let second = tranche(&pg, tenant, programme, 1, "planned").await;
    let third = tranche(&pg, tenant, programme, 2, "planned").await;
    let before_second = tranche_row(&pg, tenant, second).await;
    let before_third = tranche_row(&pg, tenant, third).await;
    let before_reviews = reviews(&pg, tenant, second).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, second, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, second).await, before_second);
    assert_eq!(tranche_row(&pg, tenant, third).await, before_third);
    assert_eq!(reviews(&pg, tenant, second).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_that_was_not_reopened_keeps_its_one_review() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let _genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let second = tranche(&pg, tenant, programme, 1, "planned").await;
    let _third = tranche(&pg, tenant, programme, 2, "planned").await;
    let before_row = tranche_row(&pg, tenant, second).await;
    let before_reviews = reviews(&pg, tenant, second).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, second, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, second).await, before_row);
    assert_eq!(reviews(&pg, tenant, second).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retired_tranche_takes_no_new_review() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let reviewed = tranche(&pg, tenant, programme, 0, "retired").await;
    let _unreviewed = tranche(&pg, tenant, programme, 1, "planned").await;
    let before_row = tranche_row(&pg, tenant, reviewed).await;
    let before_reviews = reviews(&pg, tenant, reviewed).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, reviewed, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, before_row);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before_reviews);

    // Nor does a decision the exit gate does not stop open a retired tranche.
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        reviewed,
        &delegation,
        "pause",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tranche_not_reviewable", "{body}");
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, before_row);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_gate_from_before_the_reopening_is_refused() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "continue",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let before_genesis = tranche_row(&pg, tenant, genesis).await;
    let before_next = tranche_row(&pg, tenant, next).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;

    let (status, body) = review_under(&running, &input, gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_genesis);
    assert_eq!(tranche_row(&pg, tenant, next).await, before_next);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);

    // A gate requested before the reopening carries no review of the reopened tranche
    // (conveyor#4617); `pause` shows it while the exit gate refuses `continue`.
    let mut pause = input.clone();
    pause["decision"] = json!("pause");
    let stale = support::review_gate(&running, "dev:alice", &pause).await;
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(genesis)
        .execute(&pg.super_pool)
        .await
        .expect("close the first round");
    reopen(&pg, &seeded, genesis, "authorised").await;
    let reopened = tranche_row(&pg, tenant, genesis).await;
    let (status, body) = review_under(&running, &pause, stale).await;
    assert_gate_stale(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, reopened);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);

    // The same review under a gate requested in this round is recorded.
    let gate = support::review_gate(&running, "dev:alice", &pause).await;
    let (status, body) = review_under(&running, &pause, gate).await;
    assert_eq!(status, 200, "{body}");
    running.shutdown().await;
}

/// @verify=TRREV.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_of_an_earlier_round_authorises_no_next_tranche() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let before_genesis = tranche_row(&pg, tenant, genesis).await;
    let before_next = tranche_row(&pg, tenant, next).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, genesis, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_genesis);
    assert_eq!(tranche_row(&pg, tenant, next).await, before_next);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_from_before_a_pause_is_refused() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    let resume = |gate: Uuid| {
        invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                seeded.user_id,
                "tranches.resume",
                json!({"tranche_id": genesis, "approval_id": gate}),
            ),
        )
    };
    let target = genesis.to_string();
    let resume_gate = || {
        gate_approval(
            &pg,
            tenant,
            TRANCHE_RESUME_GATE,
            "approved",
            &target,
            Some(("approve", "human")),
        )
    };
    let pause = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "pause",
    )
    .await;
    let mut continues = pause.clone();
    continues["decision"] = json!("continue");

    let first_review_gate = support::review_gate(&running, "dev:alice", &pause).await;
    let (status, body) = review_under(&running, &pause, first_review_gate).await;
    assert_eq!(status, 200, "{body}");
    let first_resume_gate = resume_gate().await;
    resume(first_resume_gate).await.expect("the first resume");

    // Pause and resume keep working; continue is refused and leaves the resumed row unchanged.
    let resumed = tranche_row(&pg, tenant, genesis).await;
    let paused_once = reviews(&pg, tenant, genesis).await;
    let (status, body) = review_under(&running, &continues, first_review_gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, resumed);
    assert_eq!(reviews(&pg, tenant, genesis).await, paused_once);

    // The gate the first pause was recorded under does not carry a second one.
    let (status, body) = review_under(&running, &pause, first_review_gate).await;
    assert_gate_stale(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, resumed);
    assert_eq!(reviews(&pg, tenant, genesis).await, paused_once);

    let gate = support::review_gate(&running, "dev:alice", &pause).await;
    let (status, body) = review_under(&running, &pause, gate).await;
    assert_eq!(status, 200, "{body}");
    let paused = tranche_row(&pg, tenant, genesis).await;
    assert_eq!(paused["state"], "paused", "{paused}");
    let error = resume(first_resume_gate)
        .await
        .expect_err("a gate from before the pause does not resume");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert!(
        error.detail.contains("requested before the pause"),
        "{}",
        error.detail
    );
    assert_eq!(tranche_row(&pg, tenant, genesis).await, paused);

    resume(resume_gate().await)
        .await
        .expect("the second resume");
    let resumed_again = tranche_row(&pg, tenant, genesis).await;
    let reviews_after = reviews(&pg, tenant, genesis).await;
    let gate = support::review_gate(&running, "dev:alice", &continues).await;
    let (status, body) = review_under(&running, &continues, gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, resumed_again);
    assert_eq!(reviews(&pg, tenant, genesis).await, reviews_after);
    running.shutdown().await;
}

/// @verify=TRREV.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rounds_stay_apart_when_the_clock_is_behind_the_last_review() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    let before_row = tranche_row(&pg, tenant, genesis).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, genesis, &delegation).await;
    assert_exit_gate_unavailable(status, &body);

    // The direct store seam refuses too, leaving no review row.
    let evidence = support::tranche_review_evidence(&pg, &seeded, genesis).await;
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let refused = spine::review_tranche_tx(
        &mut tx,
        seeded.tenant,
        genesis,
        "continue",
        &evidence,
        None,
        seeded.user_id,
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(conveyor_store::spine::PlanStoreError::Illegal(
                conveyor_domain::spine::PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "the store refuses continue until the exit gate exists: {refused:?}"
    );
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_row);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRREV.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_gate_from_before_the_last_return_to_the_plan_is_refused() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "authorised").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "continue",
    )
    .await;
    let mut pause = input.clone();
    pause["decision"] = json!("pause");
    // Requested between two reopenings: newer than the first and older than the last.
    reopen(&pg, &seeded, genesis, "authorised").await;
    let between = support::review_gate(&running, "dev:alice", &pause).await;
    reopen(&pg, &seeded, genesis, "planned").await;
    let before_genesis = tranche_row(&pg, tenant, genesis).await;
    let before_next = tranche_row(&pg, tenant, next).await;

    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_genesis);
    assert_eq!(tranche_row(&pg, tenant, next).await, before_next);
    assert!(reviews(&pg, tenant, genesis).await.is_empty());

    // Back in the plan the tranche has no `authorised_at`; the reopening itself makes the gate
    // stale.
    assert!(
        before_genesis["authorised_at"].is_null(),
        "{before_genesis}"
    );
    let (status, body) = review_under(&running, &pause, between).await;
    assert_gate_stale(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_genesis);
    assert!(reviews(&pg, tenant, genesis).await.is_empty());

    // A gate requested after the last reopening carries the same review.
    let gate = support::review_gate(&running, "dev:alice", &pause).await;
    let (status, body) = review_under(&running, &pause, gate).await;
    assert_eq!(status, 200, "{body}");
    running.shutdown().await;
}

/// @verify=TRREV.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_used_reopen_gate_does_not_reopen_the_tranche_again() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "closed").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    let target = genesis.to_string();
    let reopen_gate = || {
        gate_approval(
            &pg,
            tenant,
            TRANCHE_REOPEN_GATE,
            "approved",
            &target,
            Some(("approve", "human")),
        )
    };
    let reopen_under = |gate: Uuid, to_state: &'static str| {
        invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            reopen_request(
                seeded.user_id,
                genesis,
                gate,
                Some(to_state),
                "the tranche starts again",
                None,
            ),
        )
    };

    let used = reopen_gate().await;
    let outcome = reopen_under(used, "authorised")
        .await
        .expect("the gate reopens the tranche once");
    assert_eq!(output(&outcome.body)["state"], "authorised");
    let before_row = tranche_row(&pg, tenant, genesis).await;
    let before_reviews = reviews(&pg, tenant, genesis).await;
    let recorded = approval_meta(&pg, tenant, used).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, genesis, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, genesis).await, before_row);
    assert_eq!(reviews(&pg, tenant, genesis).await, before_reviews);
    assert_eq!(approval_meta(&pg, tenant, used).await, recorded);

    // Closed again, directly while the exit gate refuses `continue`: the used gate does not undo
    // that closure.
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(genesis)
        .execute(&pg.super_pool)
        .await
        .expect("close the tranche again");
    let closed = tranche_row(&pg, tenant, genesis).await;
    for to_state in ["authorised", "planned"] {
        let error = reopen_under(used, to_state)
            .await
            .expect_err("a used gate does not undo the closure");
        assert_eq!(error.status, 409, "{}", error.detail);
        assert!(
            error.detail.contains("already reopened the tranche"),
            "{}",
            error.detail
        );
        assert_eq!(tranche_row(&pg, tenant, genesis).await, closed);
        assert_eq!(approval_meta(&pg, tenant, used).await, recorded);
    }

    // A new decision reopens it.
    let outcome = reopen_under(reopen_gate().await, "authorised")
        .await
        .expect("a new gate reopens the tranche");
    assert_eq!(output(&outcome.body)["state"], "authorised");
    running.shutdown().await;
}

/// @verify=UNLOCK.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_non_retired_tranche_is_work_authorised() {
    let (pg, running, seeded, programme, _delegation) = review_fixture().await;
    let mut tranches = Vec::new();
    for number in 0..18 {
        let state = if number >= 14 {
            "retired"
        } else if number % 2 == 0 {
            "planned"
        } else {
            "authorised"
        };
        tranches.push(tranche(&pg, seeded.tenant_id, programme, number, state).await);
    }
    for number in 0..14 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id, project_type_code)
             VALUES ($1, $2, 'Work auth project', 'draft', $3, $4, 'delivery') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("WA-{}", Uuid::now_v7().simple()))
        .bind(programme)
        .bind(tranches[number as usize])
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the draft project");
        let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
        let allowed = spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, id).await;
        tx.commit().await.expect("commit");
        assert!(
            allowed.is_ok(),
            "tranche {number} is work-authorised: {allowed:?}"
        );
        let (status, body) = running
            .invoke(
                "projects.activate",
                "dev:alice",
                json!({"id": id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "tranche {number} activation: {body}");
    }

    // A retired tranche's project is refused activation and work authorisation.
    let retired: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id, project_type_code)
         VALUES ($1, $2, 'Retired project', 'draft', $3, $4, 'delivery') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("WA-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .bind(tranches[14])
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the retired project");
    let (status, refused) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": retired}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "tranche_not_authorised", "{refused}");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let refused =
        spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, retired).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(spine::PlanStoreError::Illegal(
                conveyor_domain::spine::PlanError::TrancheNotAuthorised
            ))
        ),
        "a retired tranche is refused: {refused:?}"
    );

    // Paused and stopped tranches refuse activation and work authorisation as well.
    for (number, state) in [(18i32, "paused"), (19i32, "stopped")] {
        let id = tranche(&pg, seeded.tenant_id, programme, number, state).await;
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id, project_type_code)
             VALUES ($1, $2, 'Refused project', 'draft', $3, $4, 'delivery') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("WA-{}", Uuid::now_v7().simple()))
        .bind(programme)
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the refused project");
        let (status, refused) = running
            .invoke(
                "projects.activate",
                "dev:alice",
                json!({"id": project}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{state}: {refused}");
        assert_eq!(
            refused["type"], "tranche_not_authorised",
            "{state}: {refused}"
        );
        let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
        let refused =
            spine::assert_project_tranche_authorised_tx(&mut tx, seeded.tenant, project).await;
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                refused,
                Err(spine::PlanStoreError::Illegal(
                    conveyor_domain::spine::PlanError::TrancheNotAuthorised
                ))
            ),
            "a {state} tranche is refused: {refused:?}"
        );
    }
}

/// @verify=UNLOCK.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn terminal_close_ignores_retired_successor_tranches() {
    let (pg, running, seeded, programme_id, delegation) = review_fixture().await;
    let mut tranches = Vec::new();
    for number in 0..18 {
        let state = if number < 13 {
            "closed"
        } else if number == 13 {
            "in_review"
        } else {
            "retired"
        };
        tranches.push(tranche(&pg, seeded.tenant_id, programme_id, number, state).await);
    }
    let last = tranches[13];
    let before_row = tranche_row(&pg, seeded.tenant_id, last).await;
    let before_reviews = reviews(&pg, seeded.tenant_id, last).await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme_id,
        last,
        &delegation,
        "close",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, seeded.tenant_id, last).await, before_row);
    assert_eq!(reviews(&pg, seeded.tenant_id, last).await, before_reviews);

    let second = programme(&pg, seeded.tenant_id).await;
    let mut second_tranches = Vec::new();
    for number in 0..15 {
        let state = if number < 13 {
            "closed"
        } else if number == 13 {
            "in_review"
        } else {
            "planned"
        };
        second_tranches.push(tranche(&pg, seeded.tenant_id, second, number, state).await);
    }
    let second_last = second_tranches[13];
    let before_row = tranche_row(&pg, seeded.tenant_id, second_last).await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        second,
        second_last,
        &delegation,
        "close",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(
        tranche_row(&pg, seeded.tenant_id, second_last).await,
        before_row
    );
}

// ── the 2026-12-25 record reset: a tranche returned to planned is reviewed in its new round ──

/// @verify=TRESET.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_tranche_after_reset_authorises_the_successor() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    // A planned tranche cannot be reopened: the refusal is behaviour of its own.
    let reviewed = tranche(&pg, tenant, programme, 0, "planned").await;
    let successor = tranche(&pg, tenant, programme, 1, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &reviewed.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            reviewed,
            gate,
            Some("planned"),
            "a planned tranche cannot be reopened",
            None,
        ),
    )
    .await
    .expect_err("a planned tranche cannot be reopened");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "tranche_not_reopenable", "{}", refused.detail);

    // A tranche that carries its earlier continue review is reopened to planned for its new round.
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(reviewed)
        .execute(&pg.super_pool)
        .await
        .expect("mark the tranche closed for its earlier review");
    let _earlier = complete_continue_review(&pg, &running, &seeded, programme, reviewed).await;
    reopen(&pg, &seeded, reviewed, "planned").await;
    let before_row = tranche_row(&pg, tenant, reviewed).await;
    let before_successor = tranche_row(&pg, tenant, successor).await;
    let before_reviews = reviews(&pg, tenant, reviewed).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, reviewed, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, before_row);
    assert_eq!(tranche_row(&pg, tenant, successor).await, before_successor);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRESET.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_old_continue_review_does_not_block_a_new_review_of_a_planned_tranche() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let reviewed = tranche(&pg, tenant, programme, 0, "closed").await;
    let _successor = tranche(&pg, tenant, programme, 1, "planned").await;
    let _earlier = complete_continue_review(&pg, &running, &seeded, programme, reviewed).await;
    reopen(&pg, &seeded, reviewed, "planned").await;
    let before_row = tranche_row(&pg, tenant, reviewed).await;
    let before_reviews = reviews(&pg, tenant, reviewed).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, reviewed, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, before_row);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before_reviews);
    running.shutdown().await;
}

/// @verify=TRESET.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_planned_tranche_is_not_closed_without_its_review() {
    let (pg, running, seeded, programme, _delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let reviewed = tranche(&pg, tenant, programme, 0, "closed").await;
    let successor = tranche(&pg, tenant, programme, 1, "planned").await;
    let earlier = continue_review(&pg, tenant, reviewed, seeded.user_id).await;
    reopen(&pg, &seeded, reviewed, "planned").await;
    let planned = tranche_row(&pg, tenant, reviewed).await;
    let successor_planned = tranche_row(&pg, tenant, successor).await;
    let before = reviews(&pg, tenant, reviewed).await;

    let (status, body) = running
        .invoke(
            "tranches.authorise",
            "dev:alice",
            json!({"review_id": earlier}),
            None,
            None,
            None,
        )
        .await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, planned);
    assert_eq!(tranche_row(&pg, tenant, successor).await, successor_planned);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before);
    assert_eq!(
        before.last().expect("the earlier review")["id"],
        json!(earlier.to_string()),
        "the earlier review remains in its review list: {before:?}"
    );
    running.shutdown().await;
}

/// @verify=TRESET.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tranche_already_reviewed_still_refuses_a_second_review_of_the_same_round() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let reviewed = tranche(&pg, tenant, programme, 0, "planned").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    let _last = tranche(&pg, tenant, programme, 2, "planned").await;
    let before_row = tranche_row(&pg, tenant, reviewed).await;
    let before_reviews = reviews(&pg, tenant, reviewed).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, reviewed, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, before_row);
    assert_eq!(reviews(&pg, tenant, reviewed).await, before_reviews);

    // A recorded pause is its round's one review until the tranche is resumed.
    let mut input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        reviewed,
        &delegation,
        "pause",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let paused = tranche_row(&pg, tenant, reviewed).await;
    let paused_once = reviews(&pg, tenant, reviewed).await;
    input["decision"] = json!("stop");
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_already_reviewed(status, &body);
    assert_eq!(tranche_row(&pg, tenant, reviewed).await, paused);
    assert_eq!(reviews(&pg, tenant, reviewed).await, paused_once);
    running.shutdown().await;
}

/// @verify=TRESET.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_authorised_round_still_refuses_a_second_review() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let authorised = tranche(&pg, tenant, programme, 0, "authorised").await;
    let _next = tranche(&pg, tenant, programme, 1, "planned").await;
    sqlx::query(
        "UPDATE programme_tranche SET authorised_at = now() - interval '2 days'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant)
    .bind(authorised)
    .execute(&pg.super_pool)
    .await
    .expect("authorise the tranche");
    let _review = complete_continue_review(&pg, &running, &seeded, programme, authorised).await;
    let row = tranche_row(&pg, tenant, authorised).await;
    let before = reviews(&pg, tenant, authorised).await;

    let (status, body) =
        review_continue(&pg, &running, &seeded, programme, authorised, &delegation).await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, authorised).await, row);
    assert_eq!(reviews(&pg, tenant, authorised).await, before);

    let never_returned = tranche(&pg, tenant, programme, 2, "closed").await;
    let _earlier =
        complete_continue_review(&pg, &running, &seeded, programme, never_returned).await;
    let row = tranche_row(&pg, tenant, never_returned).await;
    let before = reviews(&pg, tenant, never_returned).await;
    let (status, body) = review_continue(
        &pg,
        &running,
        &seeded,
        programme,
        never_returned,
        &delegation,
    )
    .await;
    assert_exit_gate_unavailable(status, &body);
    assert_eq!(tranche_row(&pg, tenant, never_returned).await, row);
    assert_eq!(reviews(&pg, tenant, never_returned).await, before);
    running.shutdown().await;
}

/// conveyor#4616: a tranche is authorised on a person's decision. A rule's decision under a
/// published delegation returns it to the plan, and does not authorise it.
/// Also proves PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_is_authorised_on_a_persons_decision() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let delegation = decision_document(&pg, seeded.tenant_id, seeded.user_id, true).await;
    let by_a_rule = rule_gate(
        &pg,
        seeded.tenant_id,
        &genesis.to_string(),
        Some(&delegation.to_string()),
    )
    .await;
    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            genesis,
            by_a_rule,
            Some("authorised"),
            "a rule authorises the tranche",
            None,
        ),
    )
    .await
    .expect_err("a rule's decision does not authorise a tranche");
    assert_approval_missing(&error);
    assert_eq!(tranche_row(&pg, seeded.tenant_id, genesis).await, before);

    reopen(&pg, &seeded, genesis, "authorised").await;
    let row = tranche_row(&pg, seeded.tenant_id, genesis).await;
    assert_eq!(row["state"], "authorised", "{row}");
}

/// conveyor#4616: the repair of a missing authorisation relies on the same person's decision as
/// the review it repairs.
/// Also proves PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_no_person_decided_authorises_no_successor() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "continue",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let review = reviews(&pg, tenant, genesis).await[0]["id"].clone();
    // The authorisation is missing again.
    reopen(&pg, &seeded, next, "planned").await;
    let authorise = || {
        running.invoke(
            "tranches.authorise",
            "dev:alice",
            json!({"review_id": review}),
            None,
            None,
            None,
        )
    };
    let label = |kind: &'static str| {
        sqlx::query("UPDATE approval_decision SET decided_by_kind = $2 WHERE approval_id = $1")
            .bind(gate)
            .bind(kind)
            .execute(&pg.super_pool)
    };

    label("rule").await.expect("label the decision");
    let (status, body) = authorise().await;
    assert_eq!(status, 409, "{body}");
    assert!(body.to_string().contains("no person decided"), "{body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "planned");

    label("human").await.expect("restore the label");
    let (status, body) = authorise().await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "authorised");
}

/// A tranche is not authorised on a decision that was given through an agent-operated account, also
/// when it is stored as a person's. The same gate decided by a person authorises it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_operated_accounts_decision_does_not_authorise_a_tranche() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_REOPEN_GATE,
        "approved",
        &genesis.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let person = support::reviewer_id(&pg).await;
    let (operated, _) = agent_operated_approver(&pg, &seeded).await;
    let authorise = || {
        let request = reopen_request(
            seeded.user_id,
            genesis,
            gate,
            Some("authorised"),
            "the tranche starts",
            None,
        );
        invoke(&pg.runtime, registry(), seeded.tenant, request)
    };
    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;

    given_through(&pg, gate, person, operated).await;
    let error = authorise()
        .await
        .expect_err("an agent-operated account's decision does not authorise a tranche");
    assert_approval_missing(&error);
    assert_eq!(tranche_row(&pg, seeded.tenant_id, genesis).await, before);

    given_through(&pg, gate, operated, person).await;
    authorise()
        .await
        .expect("a person's decision authorises it");
    let row = tranche_row(&pg, seeded.tenant_id, genesis).await;
    assert_eq!(row["state"], "authorised", "{row}");
}

/// The repair of a missing authorisation does not rely on a review that was decided through an
/// agent-operated account, also when the decision is stored as a person's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_through_an_agent_operated_account_authorises_no_successor() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "continue",
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let review = reviews(&pg, tenant, genesis).await[0]["id"].clone();
    // The authorisation is missing again.
    reopen(&pg, &seeded, next, "planned").await;
    let person = support::reviewer_id(&pg).await;
    let (operated, _) = agent_operated_approver(&pg, &seeded).await;
    let authorise = || {
        running.invoke(
            "tranches.authorise",
            "dev:alice",
            json!({"review_id": review}),
            None,
            None,
            None,
        )
    };

    // The stored review names the account that decided its gate.
    let decided_by = async |from: Uuid, to: Uuid| {
        given_through(&pg, gate, from, to).await;
        let moved = sqlx::query(
            "UPDATE programme_tranche_review SET reviewed_by = $3
              WHERE tranche_id = $1 AND reviewed_by = $2",
        )
        .bind(genesis)
        .bind(from)
        .bind(to)
        .execute(&pg.super_pool)
        .await
        .expect("name the reviewer");
        assert_eq!(moved.rows_affected(), 1, "one review");
    };

    decided_by(person, operated).await;
    let (status, body) = authorise().await;
    assert_eq!(status, 409, "{body}");
    assert!(body.to_string().contains("no person decided"), "{body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "planned");

    decided_by(operated, person).await;
    let (status, body) = authorise().await;
    assert_eq!(status, 200, "a person decided the review: {body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "authorised");
}

/// conveyor#4717: a tenant may give the tranche review to an agent role. The review, and the
/// repair of a missing authorisation, rely on the agent's decision while that setting stands.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_by_an_agent_role_counts_while_its_setting_stands() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let tenant = seeded.tenant_id;
    let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
    let next = tranche(&pg, tenant, programme, 1, "planned").await;
    let input = review_input(
        &pg,
        &running,
        &seeded,
        programme,
        genesis,
        &delegation,
        "continue",
    )
    .await;
    role_chosen(&pg, &seeded, "tranches.review", "quality").await;
    // The review is written by an account that neither asks for the gate nor decides it.
    let authored = sqlx::query("UPDATE document SET created_by = $2 WHERE id = $1::uuid")
        .bind(input["document_id"].as_str().expect("the review document"))
        .bind(review_author(&pg).await)
        .execute(&pg.super_pool)
        .await
        .expect("record the author of the tranche review");
    assert_eq!(authored.rows_affected(), 1);
    register(&pg, support::REVIEWER, "agent").await;
    let gate = gate_naming_its_input(&running, &input).await;

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "tranches.review", change).await;
        let (status, body) = review_under(&running, &input, gate).await;
        assert_eq!(status, 403, "{change}: {body}");
        assert_eq!(body["type"], "closure_person_required", "{change}: {body}");
        assert_eq!(
            reviews(&pg, tenant, genesis).await,
            Vec::<Value>::new(),
            "{change}"
        );
        assert_eq!(tranche_row(&pg, tenant, next).await["state"], "planned");
    }

    restore_the_setting(&pg, &seeded, "tranches.review").await;
    let (status, body) = review_under(&running, &input, gate).await;
    assert_eq!(status, 200, "the setting stands: {body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "authorised");
    let review = reviews(&pg, tenant, genesis).await[0]["id"].clone();

    // The authorisation is missing again: its repair follows the same rule.
    reopen(&pg, &seeded, next, "planned").await;
    let authorise = || {
        running.invoke(
            "tranches.authorise",
            "dev:alice",
            json!({"review_id": review}),
            None,
            None,
            None,
        )
    };
    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "tranches.review", change).await;
        let (status, body) = authorise().await;
        assert_eq!(status, 409, "{change}: {body}");
        assert!(
            body.to_string().contains("no person decided"),
            "{change}: {body}"
        );
        assert_eq!(tranche_row(&pg, tenant, next).await["state"], "planned");
    }
    restore_the_setting(&pg, &seeded, "tranches.review").await;
    let (status, body) = authorise().await;
    assert_eq!(status, 200, "the setting stands: {body}");
    assert_eq!(tranche_row(&pg, tenant, next).await["state"], "authorised");
}

/// conveyor#4717: a review that an agent role decided is recorded with the document the agent
/// judged, as it was then. After a person's decision the action's own rules for the document hold.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_by_an_agent_role_is_recorded_with_the_document_it_judged() {
    for by_an_agent in [true, false] {
        let (pg, running, seeded, programme, delegation) = review_fixture().await;
        let tenant = seeded.tenant_id;
        let genesis = tranche(&pg, tenant, programme, 0, "planned").await;
        // The tranche that `continue` authorises.
        tranche(&pg, tenant, programme, 1, "planned").await;
        let input = review_input(
            &pg,
            &running,
            &seeded,
            programme,
            genesis,
            &delegation,
            "continue",
        )
        .await;
        let document = input["document_id"].as_str().expect("the review document");
        let mut with_another = input.clone();
        with_another["document_id"] = json!(
            support::tranche_review_document(&running, "dev:alice", &programme.to_string()).await
        );
        if by_an_agent {
            role_chosen(&pg, &seeded, "tranches.review", "quality").await;
            sqlx::query("UPDATE document SET created_by = $2 WHERE id = $1::uuid")
                .bind(document)
                .bind(review_author(&pg).await)
                .execute(&pg.super_pool)
                .await
                .expect("record the author of the tranche review");
            register(&pg, support::REVIEWER, "agent").await;
        }
        let gate = gate_naming_its_input(&running, &input).await;
        if !by_an_agent {
            let (status, body) = review_under(&running, &with_another, gate).await;
            assert_eq!(status, 200, "a person's decision: {body}");
            continue;
        }

        let refused = |status: u16, body: &Value, what: &str| {
            assert_eq!(status, 409, "{what}: {body}");
            assert_eq!(
                body["type"], "tranche_review_document_changed",
                "{what}: {body}"
            );
        };
        let (status, body) = review_under(&running, &with_another, gate).await;
        refused(status, &body, "another document");
        for (step, what) in [(1, "changed"), (-1, "as it was judged")] {
            sqlx::query("UPDATE document SET version = version + $2 WHERE id = $1::uuid")
                .bind(document)
                .bind(i64::from(step))
                .execute(&pg.super_pool)
                .await
                .expect("store another revision");
            let (status, body) = review_under(&running, &input, gate).await;
            if step == 1 {
                refused(status, &body, what);
                assert_eq!(reviews(&pg, tenant, genesis).await, Vec::<Value>::new());
            } else {
                assert_eq!(status, 200, "{what}: {body}");
            }
        }
        assert_eq!(
            reviews(&pg, tenant, genesis).await[0]["document_id"],
            document
        );
    }
}

/// One published review document without a project, and a tranche in each of two programmes whose
/// review gate names it. The agent role approved both gates while no review used the document.
async fn two_gates_on_one_document(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme_id: Uuid,
    delegation: &str,
) -> Vec<(Uuid, Value, Uuid)> {
    let mut document: Option<Value> = None;
    let mut inputs = Vec::new();
    for programme in [programme_id, programme(pg, seeded.tenant_id).await] {
        let reviewed = tranche(pg, seeded.tenant_id, programme, 0, "planned").await;
        // The tranche that `continue` authorises.
        tranche(pg, seeded.tenant_id, programme, 1, "planned").await;
        let mut input = review_input(
            pg, running, seeded, programme, reviewed, delegation, "continue",
        )
        .await;
        match &document {
            Some(document) => input["document_id"] = document.clone(),
            None => {
                let named = input["document_id"].clone();
                let detached = sqlx::query(
                    "UPDATE document SET project_id = NULL, created_by = $2 WHERE id = $1::uuid",
                )
                .bind(named.as_str().expect("the review document"))
                .bind(review_author(pg).await)
                .execute(&pg.super_pool)
                .await
                .expect("take the review out of its project");
                assert_eq!(detached.rows_affected(), 1);
                document = Some(named);
            }
        }
        inputs.push((reviewed, input));
    }
    // The reviewer published the documents as a person; from here on it is the agent that decides.
    role_chosen(pg, seeded, "tranches.review", "quality").await;
    register(pg, support::REVIEWER, "agent").await;
    let mut approved = Vec::new();
    for (reviewed, input) in inputs {
        let gate = gate_naming_its_input(running, &input).await;
        approved.push((reviewed, input, gate));
    }
    approved
}

/// A review on an agent role's decision is refused because another review has its document, and it
/// leaves nothing behind.
async fn the_document_is_used(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: Uuid,
    status: u16,
    body: &Value,
) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tranche_review_document_used", "{body}");
    assert_eq!(
        reviews(pg, seeded.tenant_id, tranche).await,
        Vec::<Value>::new()
    );
    assert_eq!(
        tranche_row(pg, seeded.tenant_id, tranche).await["state"],
        "planned"
    );
}

/// conveyor#4717: a review document carries one review that an agent role decided. Two gates may
/// name it while it is unused; the second review to be recorded is refused, in any programme.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_document_carries_one_review_that_an_agent_role_decided() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let approved = two_gates_on_one_document(&pg, &running, &seeded, programme, &delegation).await;
    let [
        (first, first_input, first_gate),
        (second, second_input, second_gate),
    ] = &approved[..]
    else {
        panic!("two gates");
    };
    let (status, body) = review_under(&running, first_input, *first_gate).await;
    assert_eq!(status, 200, "the first review: {body}");
    assert_eq!(reviews(&pg, seeded.tenant_id, *first).await.len(), 1);
    let (status, body) = review_under(&running, second_input, *second_gate).await;
    the_document_is_used(&pg, &seeded, *second, status, &body).await;
}

/// The same when both are recorded at once: one is recorded and the other is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_reviews_that_an_agent_role_decided_do_not_share_a_document_at_once() {
    let (pg, running, seeded, programme, delegation) = review_fixture().await;
    let approved = two_gates_on_one_document(&pg, &running, &seeded, programme, &delegation).await;
    let [
        (first, first_input, first_gate),
        (second, second_input, second_gate),
    ] = &approved[..]
    else {
        panic!("two gates");
    };
    // Hold the document until both recordings wait for it, so that neither sees the other's review.
    let mut held = pg.super_pool.begin().await.expect("begin");
    sqlx::query("SELECT id FROM document WHERE id = $1::uuid FOR UPDATE")
        .bind(first_input["document_id"].as_str().expect("the document"))
        .execute(&mut *held)
        .await
        .expect("hold the document");
    let release = async {
        let mut waiting = 0_i64;
        for _ in 0..400 {
            waiting = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                  WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("read who waits");
            if waiting >= 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        held.rollback().await.expect("release the document");
        waiting
    };
    let (one, other, waiting) = tokio::join!(
        review_under(&running, first_input, *first_gate),
        review_under(&running, second_input, *second_gate),
        release,
    );
    assert_eq!(waiting, 2, "both wait for the document: {one:?}, {other:?}");
    let (recorded, refused, (status, body)) = if one.0 == 200 {
        (*first, *second, &other)
    } else {
        assert_eq!(other.0, 200, "one review is recorded: {one:?}, {other:?}");
        (*second, *first, &one)
    };
    the_document_is_used(&pg, &seeded, refused, *status, body).await;
    assert_eq!(reviews(&pg, seeded.tenant_id, recorded).await.len(), 1);
}

/// conveyor#4717: authorising a tranche by reopening it stays a person's, also when a policy row
/// names an agent role for that gate and the stored decision names the same role.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_setting_gives_the_authorisation_of_a_tranche_to_an_agent_role() {
    let (pg, seeded) = fixture().await;
    let programme = programme(&pg, seeded.tenant_id).await;
    let genesis = tranche(&pg, seeded.tenant_id, programme, 0, "planned").await;
    let delegation = decision_document(&pg, seeded.tenant_id, seeded.user_id, true).await;
    role_chosen(&pg, &seeded, TRANCHE_REOPEN_GATE, "quality").await;
    let gate = rule_gate(
        &pg,
        seeded.tenant_id,
        &genesis.to_string(),
        Some(&delegation.to_string()),
    )
    .await;
    sqlx::query("UPDATE approval_decision SET via = via || $2 WHERE approval_id = $1")
        .bind(gate)
        .bind(json!({"agent_role": "quality"}))
        .execute(&pg.super_pool)
        .await
        .expect("the decision names a role");
    register(&pg, support::REVIEWER, "agent").await;

    let before = tranche_row(&pg, seeded.tenant_id, genesis).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        reopen_request(
            seeded.user_id,
            genesis,
            gate,
            Some("authorised"),
            "an agent role authorises the tranche",
            None,
        ),
    )
    .await
    .expect_err("an agent role does not authorise a tranche");
    assert_approval_missing(&error);
    assert_eq!(tranche_row(&pg, seeded.tenant_id, genesis).await, before);
}
