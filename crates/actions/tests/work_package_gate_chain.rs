//! The work-package `card_done` gate chain (conveyor#2679).
//!
//! Owner-mandated order: BDD/Lean code -> laya gate (must accept) -> at least one independent
//! reviewer agent approves -> a human approves via MCP, Telegram or the UI, with the pending
//! request multicast to every bound surface. A human cannot override a laya refusal; the
//! builder/requester cannot decide its own close; a human approval without a reviewer agent is
//! refused. The chain rides the existing ladder `decision` table and the existing
//! `approval_decision` writer — no second decision store.
//!
//! Run: `cargo test -p conveyor-actions --test work_package_gate_chain`.

use crate::person_decides::agent_operated_approver;
use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::{ChannelAuthority, Role};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use support::work_package::*;
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

struct Wp {
    pg: support::Pg,
    seeded: support::Seeded,
    card: String,
    version: i64,
    run: String,
    done: String,
}

/// A delivery work package with a two-scenario spec, a succeeded run and the active/done lanes.
async fn work_package() -> Wp {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    for scenario in ["the-first-part", "the-second-part"] {
        record_runner_step(&pg, &seeded, &card, &run, scenario).await;
    }
    Wp {
        pg,
        seeded,
        card,
        version,
        run,
        done,
    }
}

/// Configure the tenant's `card_done` decision policy + laya config + token and point the
/// process at a stub answering `score` for the ladder's one question.
async fn configure_card_done_laya(wp: &Wp, score: f64) -> support::LayaStub {
    let stub = support::LayaStub::start(json!({
        "answers": {"decision": {"score": score}}
    }))
    .await;
    support::register_service_endpoint(
        &wp.pg,
        wp.seeded.tenant,
        "decision_model",
        &stub.base,
        None,
    )
    .await;
    let policy = call(
        &wp.pg,
        &wp.seeded,
        request(
            wp.seeded.user_id,
            "decision_policies.create",
            json!({
                "kind": "card_done",
                "gate": null,
                "threshold": 0.8,
                "fail_policy": "closed",
                "action": "block"
            }),
        ),
    )
    .await
    .expect("create the card_done policy");
    assert_eq!(policy.status, 201, "{}", policy.body);
    let config = call(
        &wp.pg,
        &wp.seeded,
        request(
            wp.seeded.user_id,
            "laya_configs.create",
            json!({"model_ref": "jev-latest", "timeout_ms": 2500}),
        ),
    )
    .await
    .expect("create the laya config");
    assert_eq!(config.status, 201, "{}", config.body);
    let mut tx = begin_scoped(&wp.pg.runtime, wp.seeded.tenant)
        .await
        .expect("scope the laya token");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        wp.seeded.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
    stub
}

/// Open the card's `card_done` gate with per-scenario evidence (`ScenarioEvidenceIn` shape).
async fn open_gate(wp: &Wp) -> String {
    let gate = request_scenario_gate(
        &wp.pg,
        &wp.seeded,
        &wp.card,
        json!([
            {"scenario": "the-first-part", "run_id": wp.run.clone()},
            {"scenario": "the-second-part", "run_id": wp.run.clone()},
        ]),
    )
    .await
    .expect("open the work-package card_done gate");
    assert_eq!(gate.status, 200, "{}", gate.body);
    text(output(&gate.body), "id")
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

fn decide_request(
    actor: Uuid,
    actor_kind: &str,
    authority: Authority,
    gate: &str,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "approvals.decide".to_owned(),
        input: json!({
            "approval_id": gate,
            "decision": "approve",
            "note": "approved by the test principal"
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority,
        request_id: Some(format!("rid-chain-{}", Uuid::now_v7())),
        trace_id: Some("trace-chain".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None,
    }
}

async fn agent_principal(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> Uuid {
    seed_role_agent(pg, seeded, key, "development").await
}

async fn human_principal(pg: &support::Pg, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ($1, $2, 'human')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(format!("test:{name}"))
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a human principal")
}

/// Give `human` an active tenant position whose authoritative job key is `job_key`.
async fn give_human_role(
    pg: &support::Pg,
    seeded: &support::Seeded,
    human: Uuid,
    job_key: &str,
) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, $2, 'Delivery')
         ON CONFLICT (tenant_id, key) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("ind-{job_key}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the industry row");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', $2, 'active', '{}'::jsonb)
         ON CONFLICT (tenant_id, industry_id, job_key) DO UPDATE SET status = 'active'
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job_key)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the job catalogue row");
    sqlx::query_scalar(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, job_id, holder_user_id, title, status)
         VALUES ($1, 'line', 'tenant', $2, $3, $4, 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(human)
    .bind(format!("{job_key} seat"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the human's role seat")
}

async fn agent_approval_attempt(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    gate: &str,
) -> Result<InvokeOutcome, ActionError> {
    let agent = agent_principal(pg, seeded, key).await;
    call(
        pg,
        seeded,
        decide_request(
            agent,
            "agent",
            Authority::Channel(ChannelAuthority::new("mcp", None, Default::default())),
            gate,
        ),
    )
    .await
}

async fn approval_status(pg: &support::Pg, seeded: &support::Seeded, gate: &str) -> String {
    sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(gate)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the approval status")
}

async fn decision_rows(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
) -> Vec<(String, String, Option<Value>)> {
    sqlx::query_as(
        "SELECT decision, decided_by_kind, via
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2::uuid
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the gate decisions")
}

async fn bind_channel(pg: &support::Pg, seeded: &support::Seeded, kind: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the channel binding");
    let binding = conveyor_store::channel::upsert_binding_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::channel::NewChannelBinding::new(kind, "default"),
    )
    .await
    .expect("bind the channel");
    tx.commit().await.expect("commit the binding");
    binding.id
}

fn dod_verified(spec: &Value) -> std::collections::BTreeMap<String, bool> {
    spec["work_package_spec"]["dod"]
        .as_array()
        .expect("the DoD rows")
        .iter()
        .map(|row| {
            (
                text(row, "scenario"),
                row["verified"].as_bool().expect("a verified flag"),
            )
        })
        .collect()
}

/// Resolve the reviewer agent's decision without asserting success, for the refusal tests.
async fn reviewer_agent_attempt(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
) -> Result<InvokeOutcome, ActionError> {
    let agent = reviewer_agent_id(pg, seeded).await;
    call(
        pg,
        seeded,
        decide_request(
            agent,
            "agent",
            Authority::Channel(ChannelAuthority::new("mcp", None, Default::default())),
            gate,
        ),
    )
    .await
}

async fn laya_decisions(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Vec<(String, String, Option<String>, Option<String>)> {
    sqlx::query_as(
        "SELECT kind, rung, outcome, input_hash
           FROM decision
          WHERE tenant_id = $1 AND card_id = $2::uuid AND rung = 'laya'
          ORDER BY created_at DESC, id DESC",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the card's laya decisions")
}

/// @verify=WPE2E.P2.3 — laya accepts -> independent reviewer agent -> human approves -> done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPGATE.1
async fn laya_accept_reviewer_agent_human_approve_reaches_done() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;

    // ScenarioEvidenceIn wrote the per-scenario evidence the DoD reads.
    let (evidence, source) = approval_meta(&wp.pg, &wp.seeded, &gate).await;
    let rows = evidence
        .expect("the gate evidence")
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        rows.len(),
        2,
        "one scenario evidence row per acceptance scenario"
    );
    assert_eq!(source.as_deref(), Some("asserted"));

    // Opening the gate ran the real three-call laya path over the BDD spec and its evidence,
    // and the decision is bound to the approval/spec-evidence digest.
    let digest = card_done_digest(&wp.pg, &wp.seeded, &gate)
        .await
        .expect("the gate has a digest");
    let laya = laya_decisions(&wp.pg, &wp.seeded, &wp.card).await;
    assert_eq!(laya.len(), 1, "one laya decision for the gate: {laya:?}");
    assert_eq!(laya[0].0, "card_done", "the decision kind is card_done");
    assert_eq!(laya[0].1, "laya");
    assert_eq!(laya[0].2.as_deref(), Some("accepted"));
    assert_eq!(laya[0].3.as_deref(), Some(digest.as_str()));

    approve_as_reviewer_agent(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(
        approval_status(&wp.pg, &wp.seeded, &gate).await,
        "pending",
        "the reviewer agent recommendation is recorded, not a resolution"
    );

    let human = support::reviewer_id(&wp.pg).await;
    let decided = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", Authority::Role, &gate),
    )
    .await
    .expect("the human approval runs");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(output(&decided.body)["status"], "approved");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "approved");
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(rows.len(), 2, "one reviewer agent + one human decision");
    assert!(
        rows.iter()
            .any(|(decision, kind, _)| decision == "approve" && kind == "agent"),
        "the reviewer agent decision is recorded: {rows:?}"
    );
    assert!(
        rows.iter().any(|(decision, kind, via)| {
            decision == "approve"
                && kind == "human"
                && via
                    .as_ref()
                    .and_then(|value| value.get("channel"))
                    .and_then(Value::as_str)
                    == Some("web")
        }),
        "the human decision records via.channel = web: {rows:?}"
    );

    let moved = move_to_done(&wp.pg, &wp.seeded, &wp.card, wp.version, &wp.done)
        .await
        .expect("the chain closes the work package");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], wp.done);

    let view = call(
        &wp.pg,
        &wp.seeded,
        request(
            wp.seeded.user_id,
            "cards.get",
            json!({ "id": wp.card.clone() }),
        ),
    )
    .await
    .expect("read the card");
    assert_eq!(view.status, 200, "{}", view.body);
    let verified = dod_verified(output(&view.body));
    assert_eq!(verified.get("the-first-part"), Some(&true), "{view:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{view:?}");
}

/// @verify=WPE2E.P3.2 — a laya refusal blocks the close even with a human approval recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPGATE.2
async fn laya_refused_blocks_even_with_human_approval() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.1).await;
    let gate = open_gate(&wp).await;
    let laya = laya_decisions(&wp.pg, &wp.seeded, &wp.card).await;
    assert_eq!(laya.len(), 1, "the gate evaluation recorded one decision");
    assert_eq!(laya[0].2.as_deref(), Some("refused"));

    // Neither the reviewer agent nor the human can advance the gate past the refusal.
    let reviewer = reviewer_agent_attempt(&wp.pg, &wp.seeded, &gate).await;
    let reviewer = reviewer.expect_err("a laya refusal blocks the reviewer agent decision");
    assert_eq!(reviewer.status, 422, "{}", reviewer.detail);
    assert_eq!(reviewer.code, "card_done_laya_refused");

    let human = support::reviewer_id(&wp.pg).await;
    let refused = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("a human cannot override the laya refusal");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_laya_refused");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");
    assert!(decision_rows(&wp.pg, &wp.seeded, &gate).await.is_empty());

    // Even a stored approved gate with a human decision cannot move the card: the move itself
    // re-reads the laya chain.
    sqlx::query("UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(wp.seeded.tenant_id)
        .bind(&gate)
        .execute(&wp.pg.super_pool)
        .await
        .expect("force the approval row approved");
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, note, decided_by_kind)
         VALUES ($1, $2::uuid, $3, 'approve', 'override attempt', 'human')",
    )
    .bind(wp.seeded.tenant_id)
    .bind(&gate)
    .bind(human)
    .execute(&wp.pg.super_pool)
    .await
    .expect("the forced human decision");
    let moved = move_to_done(&wp.pg, &wp.seeded, &wp.card, wp.version, &wp.done)
        .await
        .expect_err("the done move refuses the laya refusal");
    assert_eq!(moved.status, 422, "{}", moved.detail);
    assert_eq!(moved.code, "card_done_laya_refused");
}

/// A laya decision of another kind or for another digest does not satisfy the gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn laya_decision_must_be_kind_card_done_and_digest_bound() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;
    // Rewrite the recorded decision to another kind; the gate must lose its accepted laya.
    sqlx::query(
        "UPDATE decision SET kind = 'gate.precheck'
          WHERE tenant_id = $1 AND card_id = $2::uuid AND rung = 'laya'",
    )
    .bind(wp.seeded.tenant_id)
    .bind(&wp.card)
    .execute(&wp.pg.super_pool)
    .await
    .expect("change the decision kind");
    // Disable the card_done policy so the decision path does not simply re-evaluate laya.
    sqlx::query(
        "UPDATE decision_policy SET kind = 'disabled_card_done'
          WHERE tenant_id = $1 AND kind = 'card_done'",
    )
    .bind(wp.seeded.tenant_id)
    .execute(&wp.pg.super_pool)
    .await
    .expect("disable the card_done policy");

    let human = support::reviewer_id(&wp.pg).await;
    let refused = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("a laya decision of another kind does not bind the gate");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_laya_not_accepted");

    // Restore the kind but change the evidence document: the digest no longer matches either.
    sqlx::query(
        "UPDATE decision SET kind = 'card_done'
          WHERE tenant_id = $1 AND card_id = $2::uuid AND rung = 'laya'",
    )
    .bind(wp.seeded.tenant_id)
    .bind(&wp.card)
    .execute(&wp.pg.super_pool)
    .await
    .expect("restore the decision kind");
    sqlx::query(
        "UPDATE approval SET meta = jsonb_set(meta, '{evidence_source}', '\"tampered\"')
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(wp.seeded.tenant_id)
    .bind(&gate)
    .execute(&wp.pg.super_pool)
    .await
    .expect("change the evidence document");
    let refused = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("a laya decision for another spec/evidence digest does not bind the gate");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_laya_not_accepted");
}

/// @verify=WPE2E.P3.2 — the developer/builder cannot approve the card_done gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPGATE.3
async fn builder_and_developer_approval_are_refused() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;

    // A developer agent is an active catalogue agent, but not the reviewer role agent.
    let developer = agent_approval_attempt(&wp.pg, &wp.seeded, "developer", &gate)
        .await
        .expect_err("the developer agent cannot approve the close gate");
    assert_eq!(developer.status, 403, "{}", developer.detail);
    assert_eq!(developer.code, "card_done_reviewer_not_independent");

    // A name that merely contains "review" is not the reviewer role agent.
    let spoof = agent_principal(&wp.pg, &wp.seeded, "reviewer_spoof").await;
    let refused_spoof = call(
        &wp.pg,
        &wp.seeded,
        decide_request(
            spoof,
            "agent",
            Authority::Channel(ChannelAuthority::new("mcp", None, Default::default())),
            &gate,
        ),
    )
    .await
    .expect_err("a name-shaped agent is not an authoritative reviewer");
    assert_eq!(refused_spoof.status, 403, "{}", refused_spoof.detail);
    assert_eq!(refused_spoof.code, "card_done_reviewer_not_independent");

    // An independent reviewer agent may still record its recommendation.
    approve_as_reviewer_agent(&wp.pg, &wp.seeded, &gate).await;

    // The card's builder (its assignee) is refused even as a human.
    let builder = human_principal(&wp.pg, "builder").await;
    sqlx::query("UPDATE card SET assignee_id = $3 WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(wp.seeded.tenant_id)
        .bind(&wp.card)
        .bind(builder)
        .execute(&wp.pg.super_pool)
        .await
        .expect("assign the builder");
    let refused = call(
        &wp.pg,
        &wp.seeded,
        decide_request(builder, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("the builder cannot approve its own card");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_builder_cannot_decide");

    // A human holding an excluded QA/PM/developer role is refused too.
    let qa = human_principal(&wp.pg, "qa-human").await;
    give_human_role(&wp.pg, &wp.seeded, qa, "qa_engineer").await;
    let refused_qa = call(
        &wp.pg,
        &wp.seeded,
        decide_request(qa, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("a human QA role holder cannot decide the close");
    assert_eq!(refused_qa.status, 403, "{}", refused_qa.detail);
    assert_eq!(refused_qa.code, "card_done_role_excluded");

    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(
        rows.len(),
        1,
        "only the reviewer agent decision was recorded"
    );
    assert_eq!(rows[0].1.as_str(), "agent");
}

/// A human approval without any reviewer-agent recommendation is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_reviewer_blocks_human_approval() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;

    let human = support::reviewer_id(&wp.pg).await;
    let refused = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", Authority::Role, &gate),
    )
    .await
    .expect_err("a human approval without a reviewer agent is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_reviewer_missing");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");
    assert!(decision_rows(&wp.pg, &wp.seeded, &gate).await.is_empty());
}

/// A reviewer agent's reject is advisory: it is recorded, resolves nothing and leaves the gate
/// pending for the human quorum.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reviewer_agent_reject_is_advisory() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;
    let agent = reviewer_agent_id(&wp.pg, &wp.seeded).await;
    let mut rejected = decide_request(
        agent,
        "agent",
        Authority::Channel(ChannelAuthority::new("mcp", None, Default::default())),
        &gate,
    );
    rejected.input["decision"] = json!("reject");
    let outcome = call(&wp.pg, &wp.seeded, rejected)
        .await
        .expect("the reviewer agent rejection is recorded");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(output(&outcome.body)["status"], "pending");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "reject");
    assert_eq!(rows[0].1, "agent");
}

/// An agent-operated account in the work package's reviewer seat can store a recommendation. It is
/// no independent review and no acceptance: a person accepts once a reviewer agent approved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_operated_reviewers_recommendation_does_not_carry_the_acceptance() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;
    let (operated, _) = agent_operated_approver(&wp.pg, &wp.seeded).await;
    let seat = give_human_role(&wp.pg, &wp.seeded, operated, "reviewer").await;
    sqlx::query(
        "WITH node AS (
             INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
             SELECT c.tenant_id, b.project_id, 'work_package', 'The reviewed package', c.id
               FROM card c JOIN board b ON b.id = c.board_id WHERE c.id = $2::uuid
             RETURNING id)
         UPDATE position SET scope_kind = 'work_package', work_package_id = node.id
           FROM node WHERE position.id = $1",
    )
    .bind(seat)
    .bind(&wp.card)
    .execute(&wp.pg.super_pool)
    .await
    .expect("seat the account as the package's reviewer");
    let decide = |account: Uuid| {
        let request = decide_request(account, "user", Authority::Role, &gate);
        call(&wp.pg, &wp.seeded, request)
    };

    let recommended = decide(operated)
        .await
        .expect("the recommendation is stored");
    assert_eq!(recommended.status, 200, "{}", recommended.body);
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        (rows[0].0.as_str(), rows[0].1.as_str()),
        ("approve", "agent")
    );
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");

    let person = support::reviewer_id(&wp.pg).await;
    let refused = decide(person)
        .await
        .expect_err("no independent reviewer approved");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_reviewer_missing");

    approve_as_reviewer_agent(&wp.pg, &wp.seeded, &gate).await;
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "pending");
    decide(person).await.expect("a person accepts");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "approved");
}

/// The pending human request is multicast to every eligible surface: telegram with its grant,
/// the human web inboxes that may decide, never the requester, never sendless MCP (MCP reads
/// card-scoped gates through `tasks/get`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPGATE.4
async fn multicast_records_eligible_telegram_and_web_deliveries() {
    let wp = work_package().await;
    let _web = bind_channel(&wp.pg, &wp.seeded, "web").await;
    let telegram = bind_channel(&wp.pg, &wp.seeded, "telegram").await;
    let _mcp = bind_channel(&wp.pg, &wp.seeded, "mcp").await;
    let gate = open_gate(&wp).await;
    let gate_id = Uuid::parse_str(&gate).expect("gate id");

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT d.channel_kind, d.recipient_ref
           FROM delivery d
           JOIN message m ON m.tenant_id = d.tenant_id AND m.id = d.message_id
          WHERE d.tenant_id = $1 AND m.correlation_id = $2
            AND m.kind = 'interaction-requested'
          ORDER BY d.channel_kind, d.recipient_ref",
    )
    .bind(wp.seeded.tenant_id)
    .bind(gate_id)
    .fetch_all(&wp.pg.super_pool)
    .await
    .expect("the multicast deliveries");
    assert!(
        rows.contains(&("telegram".to_owned(), format!("binding:{telegram}"))),
        "the granted telegram binding receives the request: {rows:?}"
    );
    assert!(
        rows.iter().all(|(channel, _)| channel.as_str() != "mcp"),
        "sendless MCP bindings are not pushed: {rows:?}"
    );
    assert!(
        rows.iter().all(|(channel, recipient)| {
            channel.as_str() != "web" || !recipient.starts_with("binding:")
        }),
        "web deliveries go to human inboxes, not a web binding: {rows:?}"
    );
    assert!(
        rows.iter().all(|(channel, recipient)| {
            !(channel.as_str() == "web" && recipient == &wp.seeded.user_id.to_string())
        }),
        "the requester is not notified on a gate they cannot decide: {rows:?}"
    );
    let reviewer = support::reviewer_id(&wp.pg).await.to_string();
    assert!(
        rows.contains(&("web".to_owned(), reviewer)),
        "an eligible human web inbox receives the request: {rows:?}"
    );

    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND card_id = $2::uuid AND gate = 'card_done'",
    )
    .bind(wp.seeded.tenant_id)
    .bind(&wp.card)
    .fetch_one(&wp.pg.super_pool)
    .await
    .expect("the approval count");
    assert_eq!(
        approvals, 1,
        "multicast does not duplicate the approval state"
    );
}

/// A channel grant that no longer permits `approvals.decide` makes its active binding
/// ineligible; the requester is excluded from the web fallback in every case.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn multicast_respects_channel_grants() {
    let wp = work_package().await;
    let telegram = bind_channel(&wp.pg, &wp.seeded, "telegram").await;
    let mut tx = begin_scoped(&wp.pg.runtime, wp.seeded.tenant)
        .await
        .expect("scope the channel grant");
    conveyor_store::rbac::set_channel_policy_tx(
        &mut tx,
        wp.seeded.tenant,
        "telegram",
        &[("approvals.decide", false)],
    )
    .await
    .expect("revoke approvals.decide for telegram");
    tx.commit().await.expect("commit the channel grant");
    let gate = open_gate(&wp).await;
    let gate_id = Uuid::parse_str(&gate).expect("gate id");

    let telegram_deliveries: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM delivery d
           JOIN message m ON m.tenant_id = d.tenant_id AND m.id = d.message_id
          WHERE d.tenant_id = $1 AND m.correlation_id = $2
            AND d.channel_kind = 'telegram' AND d.recipient_ref = $3",
    )
    .bind(wp.seeded.tenant_id)
    .bind(gate_id)
    .bind(format!("binding:{telegram}"))
    .fetch_one(&wp.pg.super_pool)
    .await
    .expect("count telegram deliveries");
    assert_eq!(
        telegram_deliveries, 0,
        "an ungranted telegram binding is not offered the gate"
    );
    let requester_deliveries: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM delivery d
           JOIN message m ON m.tenant_id = d.tenant_id AND m.id = d.message_id
          WHERE d.tenant_id = $1 AND m.correlation_id = $2
            AND d.channel_kind = 'web' AND d.recipient_ref = $3",
    )
    .bind(wp.seeded.tenant_id)
    .bind(gate_id)
    .bind(wp.seeded.user_id.to_string())
    .fetch_one(&wp.pg.super_pool)
    .await
    .expect("count requester deliveries");
    assert_eq!(
        requester_deliveries, 0,
        "the requester cannot decide, so they are not offered it"
    );
}

/// A losing offer (`insert_dispatch_tx == false`) rolls back its message, delivery and job so
/// no orphan rows remain.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_duplicate_offer_rolls_back_its_message_and_delivery() {
    let wp = work_package().await;
    let gate = open_gate(&wp).await;
    let gate_id = Uuid::parse_str(&gate).expect("gate id");
    let recipient = support::reviewer_id(&wp.pg).await.to_string();
    let before_messages: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message WHERE tenant_id = $1")
            .bind(wp.seeded.tenant_id)
            .fetch_one(&wp.pg.super_pool)
            .await
            .expect("message count");
    let before_deliveries: i64 =
        sqlx::query_scalar("SELECT count(*) FROM delivery WHERE tenant_id = $1")
            .bind(wp.seeded.tenant_id)
            .fetch_one(&wp.pg.super_pool)
            .await
            .expect("delivery count");
    let pending = conveyor_store::interaction::PendingApproval {
        id: gate_id,
        gate: "card_done".to_owned(),
        kind: "card_dod".to_owned(),
        eval_id: None,
        card_id: None,
        requested_by: None,
        description: None,
        proposed_answer: None,
        requires_answer: false,
    };
    let mut tx = begin_scoped(&wp.pg.runtime, wp.seeded.tenant)
        .await
        .expect("scope the duplicate offer");
    conveyor_actions::control::approvals::offer_card_done_request_tx(
        &mut tx,
        wp.seeded.tenant,
        &pending,
        "duplicate offer",
        "web",
        &recipient,
        None,
    )
    .await
    .expect("the duplicate offer is a no-op");
    tx.commit().await.expect("commit the duplicate offer");
    let after_messages: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message WHERE tenant_id = $1")
            .bind(wp.seeded.tenant_id)
            .fetch_one(&wp.pg.super_pool)
            .await
            .expect("message count");
    let after_deliveries: i64 =
        sqlx::query_scalar("SELECT count(*) FROM delivery WHERE tenant_id = $1")
            .bind(wp.seeded.tenant_id)
            .fetch_one(&wp.pg.super_pool)
            .await
            .expect("delivery count");
    assert_eq!(after_messages, before_messages, "no orphan message");
    assert_eq!(after_deliveries, before_deliveries, "no orphan delivery");
}

/// @verify=WPE2E.P3.2 — the human decision through Telegram records `via.channel`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn telegram_human_decision_is_accepted_and_records_channel() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;
    approve_as_reviewer_agent(&wp.pg, &wp.seeded, &gate).await;

    let human = support::reviewer_id(&wp.pg).await;
    let authority = Authority::Channel(ChannelAuthority::new(
        "telegram",
        Some("tg:99".to_owned()),
        Default::default(),
    ));
    let decided = call(
        &wp.pg,
        &wp.seeded,
        decide_request(human, "user", authority, &gate),
    )
    .await
    .expect("the Telegram human decision runs");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(output(&decided.body)["status"], "approved");
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "approved");
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    let via = rows
        .iter()
        .find(|(_, kind, _)| kind == "human")
        .and_then(|(_, _, via)| via.as_ref())
        .expect("the human decision's via document");
    assert_eq!(via.get("channel").and_then(Value::as_str), Some("telegram"));
    assert_eq!(via.get("sender_ref").and_then(Value::as_str), Some("tg:99"));

    let moved = move_to_done(&wp.pg, &wp.seeded, &wp.card, wp.version, &wp.done)
        .await
        .expect("the Telegram-approved chain closes the work package");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// @verify=WPE2E.P3.2 — the human decision through MCP records `via.channel = mcp` and remains
/// a human role-authorized decision, not a machine channel grant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_human_decision_is_accepted_and_records_channel() {
    let _env = support::LAYA_ENV.lock().await;
    let wp = work_package().await;
    let _stub = configure_card_done_laya(&wp, 0.95).await;
    let gate = open_gate(&wp).await;
    approve_as_reviewer_agent(&wp.pg, &wp.seeded, &gate).await;

    let running = support::Running::start(&wp.pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:reviewer").await;
    let result = mcp
        .call(
            "approvals_decide",
            json!({
                "approval_id": gate.clone(),
                "decision": "approve",
                "note": "approved by the human via MCP"
            }),
            None,
        )
        .await;
    assert_ne!(
        result.get("isError").and_then(Value::as_bool),
        Some(true),
        "the MCP human decision must not be an error result: {result}"
    );
    assert_eq!(approval_status(&wp.pg, &wp.seeded, &gate).await, "approved");
    let rows = decision_rows(&wp.pg, &wp.seeded, &gate).await;
    let via = rows
        .iter()
        .find(|(_, kind, _)| kind == "human")
        .and_then(|(_, _, via)| via.as_ref())
        .expect("the human decision's via document");
    assert_eq!(via.get("channel").and_then(Value::as_str), Some("mcp"));

    let moved = move_to_done(&wp.pg, &wp.seeded, &wp.card, wp.version, &wp.done)
        .await
        .expect("the MCP-approved chain closes the work package");
    assert_eq!(moved.status, 200, "{}", moved.body);
    running.shutdown().await;
}
