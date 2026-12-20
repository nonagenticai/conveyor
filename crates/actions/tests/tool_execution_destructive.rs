//! T13 — a destructive tool executes under its gate, not merely refuses without one
//! (SPEC_V2 §11.4; issue #2092, P1.4).
//!
//! The gate's refusal half is proved by `destructive_gate.rs`. This test proves the other half:
//! an **authorised** destructive invocation reaches the handler and returns its result, and the
//! engine writes the audit row (`action_invocation`) for the call that ran. The same action
//! without a gate is still refused, so admission is the approval's, not the path's.

#[path = "support/mod.rs"]
mod support;

use serde_json::json;

// @verify=TOOL.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_destructive_tool_executes_under_its_gate() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A real object the destructive action mutates, written through the real action.
    let (status, created) = running
        .invoke(
            "secrets.create",
            "dev:alice",
            json!({"name": "destructive-audit-key", "value": "s3cr3t-value"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the object: {created}");
    let secret = created["output"]["id"]
        .as_str()
        .expect("a secret id")
        .to_owned();

    // Unauthorised: the gate refuses before the handler, and the object does not move.
    let (status, refused) = running
        .invoke(
            "secrets.rotate",
            "dev:alice",
            json!({"id": secret, "value": "s3cr3t-value-2"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 403,
        "a destructive call without a gate is refused: {refused}"
    );
    assert!(
        refused.to_string().contains("approval_required"),
        "the refusal names the gate: {refused}"
    );

    // Authorised: the same call, under an approved gate for exactly this object, executes.
    let (status, rotated) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "secrets.rotate",
            "dev:alice",
            json!({"id": secret, "value": "s3cr3t-value-2"}),
            Some("\"1\""),
        )
        .await;
    assert_eq!(
        status, 200,
        "the gated destructive call executes: {rotated}"
    );
    assert_eq!(
        rotated["output"]["version"], 2,
        "the handler ran and the version moved: {rotated}"
    );

    // The execution left its audit row; the unauthorised invocation is recorded as refused.
    // A destructive gate runs a dry pass first (the engine records it as an `ok` invocation
    // with no actor and a dry-run input); the executed call is the one carrying the caller's
    // actor. The version assertion above proves exactly one rotation.
    let executed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'secrets.rotate' AND outcome = 'ok'
            AND actor_id IS NOT NULL",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the execution's audit row");
    assert_eq!(executed, 1, "the executed call wrote exactly one audit row");

    let refused_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'secrets.rotate' AND outcome = 'refused'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the refusal's audit row");
    assert_eq!(
        refused_rows, 1,
        "the unauthorised invocation is still recorded as refused"
    );

    running.shutdown().await;
}
