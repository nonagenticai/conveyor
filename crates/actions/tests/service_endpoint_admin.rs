//! The portal-admin tenant-services operations: shared validation/sealing over a scoped
//! transaction, write-only token preservation, tenant isolation and audit attribution.

use crate::support;

use conveyor_actions::service_endpoint::{self, ServiceTestIn, ServiceWrite};
use serde_json::json;

fn write(service: &str) -> ServiceWrite {
    ServiceWrite {
        service: service.to_owned(),
        destination_url: Some("https://provider.example/v1".to_owned()),
        provider: Some("openai".to_owned()),
        api_format: Some("openai_chat".to_owned()),
        model: Some("gpt-4.1".to_owned()),
        token: Some("admin-secret-token".to_owned()),
        clear_token: None,
        settings: Some(json!({})),
    }
}

/// @verify=TSVC.ADMIN.1 — portal-admin list/set/get/delete operate on the real registry and
/// never return the sealed token; unknown keys and cross-tenant rows stay isolated.
/// @verify=TSVC.ADMIN.2 — a blank token preserves the stored credential and the probe of an
/// unconfigured service is typed `unconfigured`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_set_list_get_delete_preserve_secret_and_isolate_tenants() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;

    let initial = service_endpoint::admin_list(&pg.runtime, alice.tenant)
        .await
        .expect("admin list");
    assert!(
        initial
            .services
            .iter()
            .any(|row| row.service == "llm_medium")
    );
    let llm = initial
        .services
        .iter()
        .find(|row| row.service == "llm_medium")
        .expect("llm_medium is a catalogue row");
    assert_eq!(llm.source, "unconfigured");
    assert!(!llm.token_present);

    let saved = service_endpoint::admin_set(
        &pg.runtime,
        alice.tenant,
        "portal-actor-hash",
        write("llm_medium"),
    )
    .await
    .expect("admin set");
    assert_eq!(saved.service, "llm_medium");
    assert_eq!(saved.source, "tenant");
    assert_eq!(saved.provider.as_deref(), Some("openai"));
    assert_eq!(saved.api_format.as_deref(), Some("openai_chat"));
    assert_eq!(saved.model.as_deref(), Some("gpt-4.1"));
    assert!(saved.token_present);
    let serialized = serde_json::to_string(&saved).expect("serialize");
    assert!(!serialized.contains("admin-secret-token"));

    // The outbox event carries the actor hash and never the token.
    let (event_type, payload): (String, serde_json::Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint event");
    assert_eq!(event_type, "service_endpoint.set");
    assert_eq!(payload["actor_ref"], "portal-actor-hash");
    assert_eq!(payload["token_updated"], true);
    assert!(!payload.to_string().contains("admin-secret-token"));

    // Blank/omitted token preserves the stored credential.
    let mut update = write("llm_medium");
    update.token = Some("   ".to_owned());
    update.model = Some("gpt-4.1-mini".to_owned());
    let updated =
        service_endpoint::admin_set(&pg.runtime, alice.tenant, "portal-actor-hash", update)
            .await
            .expect("admin update");
    assert!(updated.token_present, "the stored token was preserved");
    assert_eq!(updated.model.as_deref(), Some("gpt-4.1-mini"));

    let fetched = service_endpoint::admin_get(&pg.runtime, alice.tenant, "llm_medium")
        .await
        .expect("admin get");
    assert_eq!(fetched.model.as_deref(), Some("gpt-4.1-mini"));
    assert!(fetched.token_present);

    // Another tenant cannot see Alice's registration.
    let other = service_endpoint::admin_list(&pg.runtime, bob.tenant)
        .await
        .expect("other tenant list");
    let other_llm = other
        .services
        .iter()
        .find(|row| row.service == "llm_medium")
        .expect("llm_medium row");
    assert_eq!(other_llm.source, "unconfigured");
    assert!(!other_llm.token_present);

    // A probe of an unconfigured service is typed unconfigured, with no network call.
    let probe = service_endpoint::admin_test(
        &pg.runtime,
        alice.tenant,
        ServiceTestIn {
            service: "tts".to_owned(),
            destination_url: None,
            provider: None,
            api_format: None,
            model: None,
            token: None,
            settings: None,
        },
    )
    .await
    .expect("admin test");
    assert_eq!(probe.state, "unconfigured");

    let removed = service_endpoint::admin_delete(&pg.runtime, alice.tenant, "llm_medium")
        .await
        .expect("admin delete");
    assert_eq!(removed.source, "unconfigured");
    assert!(!removed.token_present);
    let gone = service_endpoint::admin_get(&pg.runtime, alice.tenant, "llm_medium")
        .await
        .expect("admin get after delete");
    assert_eq!(gone.source, "unconfigured");
    assert!(!gone.token_present);

    let unknown = service_endpoint::admin_get(&pg.runtime, alice.tenant, "not_a_service").await;
    assert_eq!(unknown.expect_err("unknown service refused").status, 422);
}

#[test]
fn catalogue_lists_every_canonical_service_with_required_fields() {
    let definitions = service_endpoint::catalogue();
    assert_eq!(definitions.len(), 17);
    let llm = definitions
        .iter()
        .find(|entry| entry.service == "llm_medium")
        .expect("llm_medium definition");
    assert!(llm.required_fields.contains(&"token".to_owned()));
    assert!(llm.formats.contains(&"openai_chat".to_owned()));
    assert_eq!(llm.provider_label.as_deref(), Some("Provider"));
}
