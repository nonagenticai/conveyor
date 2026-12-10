//! conveyor#1725 P6: a tenant-admin registers a service destination and its sealed credential;
//! a member cannot, and nothing is written by the refused call.
//!
//! The audit and the seal are asserted on the rows, not on the response: the event names the
//! service, the destination and whether the credential moved, and the ciphertext never contains
//! the value. Validation refuses an unknown or deployment-only key, an http destination, an
//! embedded credential and an unknown input field.

mod support;

use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// @verify=mig157.2 — the edge still refuses a plaintext destination.
/// @verify=bug0157.3 — the widened table check did not widen what a tenant may write.
///
/// The table's check widens in `0162_tenant_service_endpoint_http_carry.sql` to carry the
/// record's legacy in-cluster `http` row (#1991); the action's validation is what keeps every NEW
/// destination https-only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_admin_registers_a_service_endpoint_and_credential_and_a_member_cannot() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_INFERENCE_URL");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");

    // Bob is a member of Alice's tenant: `seed` makes admins, so the refusal must be a real role.
    let bob_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:bob', 'bob@dev.invalid', 'Bob') RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert bob");
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the membership write");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(alice.tenant_id)
        .bind(bob_id)
        .execute(&mut *tx)
        .await
        .expect("insert the member");
    tx.commit().await.expect("commit the membership");

    let running = support::Running::start(&pg).await;

    // Nothing registered yet: the typed answer names the missing leg, never a guessed host.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "inference");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["resolved_url"], json!(null));
    assert_eq!(body["output"]["credential_present"], false);
    assert_eq!(body["output"]["platform_default_url"], json!(null));

    // The admin registers both halves.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm",
                "destination_url": "https://router.example/v1",
                "credential": "tok-secret-123",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"],
        json!({"service": "inference", "source": "tenant", "credential_present": true})
    );

    // The row is there under the normalised key, and the credential is sealed — never in the clear.
    let destination: String = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint");
    assert_eq!(destination, "https://router.example/v1");
    let ciphertext: Vec<u8> = sqlx::query_scalar(
        "SELECT ciphertext FROM secret WHERE tenant_id = $1 AND name = 'inference.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the sealed credential");
    assert!(
        !String::from_utf8_lossy(&ciphertext).contains("tok-secret-123"),
        "the credential was stored in the clear"
    );

    // The audit names the service, the destination and that the credential moved — never the value.
    let (event_type, payload): (String, serde_json::Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint event");
    assert_eq!(event_type, "service_endpoint.set");
    assert_eq!(payload["service"], "inference");
    assert_eq!(payload["destination_url"], "https://router.example/v1");
    assert_eq!(payload["credential_updated"], true);
    assert!(
        !payload.to_string().contains("tok-secret-123"),
        "the event leaked the credential"
    );

    // `get` now reports the tenant leg and the sealed credential; no credential value is returned.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["resolved_url"], "https://router.example/v1");
    assert_eq!(body["output"]["credential_present"], true);
    assert!(
        !body.to_string().contains("tok-secret-123"),
        "the response leaked the credential"
    );

    // `list` carries one row per registrable service, in vocabulary order.
    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body["output"]["services"]
        .as_array()
        .expect("the services array");
    assert_eq!(rows.len(), 6, "six tenant-registrable services");
    assert_eq!(rows[0]["service"], "inference");
    assert_eq!(rows[0]["source"], "tenant");
    assert_eq!(rows[0]["resolved_url"], "https://router.example/v1");
    assert_eq!(rows[1]["service"], "tts");
    assert_eq!(rows[1]["source"], "platform");
    assert_eq!(
        rows[1]["platform_default_url"],
        "https://api.nonagentic.ai/tts/"
    );

    // A member cannot register, and nothing moves.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:bob",
            json!({"service": "inference", "destination_url": "https://evil.example/v1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    let destination: String = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint after the refusal");
    assert_eq!(
        destination, "https://router.example/v1",
        "the member's write landed"
    );

    // Validation: an unknown key, a deployment-only key, an http URL, a credential embedded in
    // the URL and an unknown field are all refused before any write.
    for (input, code) in [
        (
            json!({"service": "gpt", "destination_url": "https://router.example/v1"}),
            "unknown_service",
        ),
        (
            json!({"service": "webscraper", "destination_url": "https://router.example/v1"}),
            "not_registrable",
        ),
        (
            json!({"service": "tts", "destination_url": "http://router.example/v1"}),
            "invalid_url",
        ),
        (
            json!({"service": "tts", "destination_url": "https://user:pass@router.example/v1"}),
            "credential_in_url",
        ),
        (
            json!({"service": "tts", "destination_url": "https://router.example/v1", "bogus": 1}),
            "unknown_field",
        ),
    ] {
        let (status, body) = running
            .invoke("service_endpoint.set", "dev:alice", input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["errors"][0]["code"], code, "{body}");
    }

    // Delete resets the destination and removes the sealed credential.
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["resolved_url"], json!(null));
    assert_eq!(body["output"]["credential_present"], false);

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted row");
    assert_eq!(rows, 0, "the registry row survived the delete");
    let sealed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'inference.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted credential");
    assert_eq!(sealed, 0, "the sealed credential survived the delete");
}
