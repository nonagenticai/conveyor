//! #2111 P1 — `decks.render` refuses a base that escapes before it reads the deck.
//!
//! The unit test in `crates/actions/src/deck.rs` proves the same refusal without a database;
//! this integration test binds the scenario through the action's own invocation path and proves
//! the order the issue states: the deck handed in is itself invalid, and the refusal still names
//! the `base` field — so the escaping base is checked before the deck is read.
//!
//! A base is the job's work directory: `.`, a `./…` path, or an absolute directory inside the
//! server's working directory. `/etc`, a `..` segment and an unanchored relative path are all
//! refused on the field, never resolved.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "decks.render".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-deck-base".to_owned()),
        trace_id: Some("trace-deck-base".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-deck-base".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

/// The deck is empty and would be refused on the `deck` field — so a `base` refusal proves the
/// base was checked first and no deck was read.
fn unreadable_deck(base: &str) -> Value {
    json!({
        "deck": {"title": "Never read", "slides": []},
        "format": "pptx",
        "base": base
    })
}

// @verify=M5A-DK-1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_base_that_escapes_is_refused_before_the_deck_is_read() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for base in ["/etc", "..", "a/../b"] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(seeded.user_id, unreadable_deck(base)),
        )
        .await
        .expect_err("a base that escapes is refused");

        assert_eq!(error.status, 422, "base {base:?}: {}", error.detail);
        assert_eq!(error.errors[0].field, "base", "base {base:?}");
        assert_eq!(
            error.errors[0].code, "invalid_value",
            "base {base:?}: {}",
            error.errors[0].detail
        );
    }
}
