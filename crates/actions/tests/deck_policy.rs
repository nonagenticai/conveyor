//! WP-M6 (D3) — `produce.deck` and `decks.render` are governed by the tenant approval policy.
//!
//! @verify=D3POL.1 `produce.deck` and `decks.render` declare an `approval_target`; the strict
//!                 human-only default answers `approval_policies.get` (`required` / `human` /
//!                 `forbidden`, never `not_applicable`), `approval_policies.set` records the
//!                 tenant's decision for them (and still refuses an ungated action such as
//!                 `cards.get`), and an earned auto waiver round-trips.
//! @verify=D3POL.2 an invocation honours the gate: with no policy row a valid deck render is
//!                 refused `403 approval_required`; an approved approval for the computed
//!                 `deck/<format>/<sha256>` target admits it; an approval for another target is
//!                 refused `403 approval_wrong_target`; and an in-force earned auto waiver admits
//!                 the call without an approval.
//!
//! Source-complete integration tests; compile/runtime verdict belongs to preflight/CI
//! (`cargo test -p conveyor-actions --test integration deck_policy::` after `tests/all.rs`
//! declares this module).

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

const DECKS_RENDER: &str = "decks.render";
const PRODUCE_DECK: &str = "produce.deck";

fn deck_input(format: &str, title: &str) -> Value {
    json!({
        "deck": {
            "title": title,
            "slides": [
                {"layout": "title", "title": title, "subtitle": "Synthetic"},
                {"layout": "bullets", "title": "Points", "bullets": ["one", "two"]}
            ]
        },
        "format": format
    })
}

fn request_as(actor: Uuid, action: &str, input: Value, approval_id: Option<Uuid>) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-deck-policy".to_owned()),
        trace_id: Some("trace-deck-policy".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<UsageContext>,
    }
}

fn deck_request(
    actor: Uuid,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> InvokeRequest {
    let mut request = request_as(actor, action, input, approval_id);
    request.authority = Authority::Role;
    request
}

/// An APPROVED gate for `gate` whose `meta.target` is `target`.
async fn approved(pg: &support::Pg, tenant: TenantId, gate: &str, target: &str) -> Uuid {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the approval insert");
    let new = conveyor_store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: gate.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({"target": target}),
    };
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// The canonical target the action itself computes for `input`.
fn deck_target(action: &str, input: &Value) -> String {
    let spec = registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is registered"));
    let target = spec
        .approval_target
        .unwrap_or_else(|| panic!("{action} declares an approval target"));
    (target.compute)(input).unwrap_or_else(|detail| panic!("{action}: no target: {detail}"))
}

/// Open a gate through `approvals.request` (which computes the target) and approve it.
async fn request_approved_deck_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: &Value,
) -> Uuid {
    let opened = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_as(
            seeded.user_id,
            "approvals.request",
            json!({
                "gate": action,
                "kind": "action",
                "action": action,
                "input": input,
                "required_decisions": 1,
                "evidence_waiver_reason": "test fixture: the deck gate's subject is its target"
            }),
            None,
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("approvals.request {action}: {}", error.detail));
    let approval_id = opened.body["output"]["id"]
        .as_str()
        .expect("the gate id")
        .parse::<Uuid>()
        .expect("a uuid");
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the approval update");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval_id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the approval");
    approval_id
}

async fn policy(pg: &support::Pg, seeded: &support::Seeded, action: &str) -> Value {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_as(
            seeded.user_id,
            "approval_policies.get",
            json!({"action": action}),
            None,
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("approval_policies.get {action}: {}", error.detail))
    .body["output"]
        .clone()
}

async fn seed_earned_waiver(pg: &support::Pg, tenant: TenantId, action: &str) {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the earned waiver");
    conveyor_store::approval_policy::set(
        &mut tx,
        tenant,
        &conveyor_store::approval_policy::ApprovalPolicy {
            action: action.to_owned(),
            approval: conveyor_store::approval_policy::ApprovalRequirement::Waived,
            self_approval: conveyor_store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the earned waiver");
    tx.commit().await.expect("commit the earned waiver");
}

/// @verify=D3POL.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d3pol_1_deck_actions_are_governed_by_approval_policy() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // Both deck actions answer with the strict human-only default, never not_applicable.
    for action in [DECKS_RENDER, PRODUCE_DECK] {
        let view = policy(&pg, &seeded, action).await;
        assert_eq!(view["approval"], json!("required"), "{action}: {view}");
        assert_eq!(
            view["self_approval"],
            json!("forbidden"),
            "{action}: {view}"
        );
        assert_eq!(view["approver_kind"], json!("human"), "{action}: {view}");
        assert_eq!(view["required_decisions"], json!(1), "{action}: {view}");
    }

    // The policy write is accepted (no longer refused as non-destructive/non-governed).
    let set = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_as(
            seeded.user_id,
            "approval_policies.set",
            json!({
                "action": PRODUCE_DECK,
                "approval": "required",
                "self_approval": "forbidden"
            }),
            None,
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("approval_policies.set {PRODUCE_DECK}: {}", error.detail));
    assert_eq!(set.body["output"]["approval"], json!("required"));
    assert_eq!(set.body["output"]["approver_kind"], json!("human"));
    let view = policy(&pg, &seeded, PRODUCE_DECK).await;
    assert_eq!(view["approval"], json!("required"), "{view}");

    // An earned auto waiver for decks.render is written through the gated policy action: the
    // policy change itself names an approved `approval_policies.set` gate for this action.
    let approval_id = approved(&pg, seeded.tenant, "approval_policies.set", DECKS_RENDER).await;
    let waived = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_as(
            seeded.user_id,
            "approval_policies.set",
            json!({
                "action": DECKS_RENDER,
                "approval": "waived",
                "self_approval": "forbidden",
                "approver_kind": "auto",
                "conditions": {"max_reverts": 0},
                "expires_at": (chrono::Utc::now() + chrono::Duration::days(1)).to_rfc3339()
            }),
            Some(approval_id),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("approval_policies.set {DECKS_RENDER}: {}", error.detail));
    assert_eq!(waived.body["output"]["approval"], json!("waived"));
    let view = policy(&pg, &seeded, DECKS_RENDER).await;
    assert_eq!(view["approval"], json!("waived"), "{view}");
    assert_eq!(view["approver_kind"], json!("auto"), "{view}");

    // An action with no approval target keeps the old refusal.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_as(
            seeded.user_id,
            "approval_policies.set",
            json!({"action": "cards.get", "approval": "required", "self_approval": "forbidden"}),
            None,
        ),
    )
    .await
    .expect_err("an ungated action still has no approval to waive");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.errors[0].field, "action", "{refused:?}");
}

/// @verify=D3POL.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d3pol_2_deck_invocation_honours_the_gate() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let input = deck_input("pdf", "Governed Deck");

    // Default (no policy row): the strict human-only gate refuses an unapproved call.
    for action in [DECKS_RENDER, PRODUCE_DECK] {
        let refused = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            deck_request(seeded.user_id, action, input.clone(), None),
        )
        .await
        .expect_err("a governed deck action refuses without an approval");
        assert_eq!(refused.status, 403, "{action}: {}", refused.detail);
        assert_eq!(refused.code, "approval_required", "{action}");
    }

    // An approved approval naming the computed target admits each action.
    for action in [DECKS_RENDER, PRODUCE_DECK] {
        let approval_id = request_approved_deck_gate(&pg, &seeded, action, &input).await;
        let outcome = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            deck_request(seeded.user_id, action, input.clone(), Some(approval_id)),
        )
        .await
        .unwrap_or_else(|error| panic!("{action} with its approved gate: {}", error.detail));
        assert_eq!(outcome.status, 200, "{action}: {}", outcome.body);
        assert_eq!(outcome.body["output"]["format"], json!("pdf"), "{action}");
    }

    // An approval for another deck input authorises nothing.
    let other_input = deck_input("pptx", "Another Deck");
    let other_approval = request_approved_deck_gate(&pg, &seeded, PRODUCE_DECK, &other_input).await;
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request(
            seeded.user_id,
            PRODUCE_DECK,
            input.clone(),
            Some(other_approval),
        ),
    )
    .await
    .expect_err("an approval for another target is refused");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "approval_wrong_target", "{refused:?}");

    // The computed target is deterministic and binds the input.
    assert_eq!(
        deck_target(DECKS_RENDER, &input),
        deck_target(PRODUCE_DECK, &input),
        "the two deck names share one target computation"
    );
    assert_ne!(
        deck_target(DECKS_RENDER, &input),
        deck_target(DECKS_RENDER, &other_input)
    );

    // An in-force earned auto waiver admits the call without an approval.
    seed_earned_waiver(&pg, seeded.tenant, PRODUCE_DECK).await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request(seeded.user_id, PRODUCE_DECK, input.clone(), None),
    )
    .await
    .expect("the earned waiver admits produce.deck without an approval");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    // The waiver is per action: decks.render still demands its approval.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request(seeded.user_id, DECKS_RENDER, input, None),
    )
    .await
    .expect_err("a waiver for produce.deck must not admit decks.render");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
}
