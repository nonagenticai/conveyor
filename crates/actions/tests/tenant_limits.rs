//! RQ-10 — the tenant's limit settings are checked when they are written, so a setting that
//! crosses a hard ceiling or is misspelt is refused and the stored settings do not change.

use crate::support;

use serde_json::json;

const TOKEN: &str = "dev:alice";

#[tokio::test]
async fn a_limit_past_its_ceiling_is_refused_and_nothing_is_stored() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let legal = json!({"max_concurrency": 4});
    let (status, body) =
        support::put_tenant_setting(&running, TOKEN, "benchmark_limits", legal.clone()).await;
    assert_eq!(status, 200, "{body}");
    let version = body["output"]["version"].as_i64().expect("version");

    for (section, value, field, code) in [
        (
            "benchmark_limits",
            json!({"max_concurrency": 11}),
            "settings.benchmark_limits.max_concurrency",
            "invalid_value",
        ),
        (
            "benchmark_limits",
            json!({"max_concurency": 4}),
            "settings.benchmark_limits.max_concurency",
            "unknown_field",
        ),
        (
            "eval_climb",
            json!({"plateau_k": 2}),
            "settings.eval_climb.plateau_k",
            "invalid_value",
        ),
    ] {
        let (status, body) = support::put_tenant_setting(&running, TOKEN, section, value).await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["errors"][0]["field"], field, "{body}");
        assert_eq!(body["errors"][0]["code"], code, "{body}");
    }

    let (status, body) = running
        .invoke("tenants.get", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["version"], version, "{body}");
    assert_eq!(body["output"]["settings"]["benchmark_limits"], legal);
    assert!(
        body["output"]["settings"].get("eval_climb").is_none(),
        "{body}"
    );
    running.shutdown().await;
}
