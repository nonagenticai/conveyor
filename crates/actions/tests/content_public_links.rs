//! CONTENT WP4 (conveyor#2944) — `content.public_link_check`.
//!
//! `@verify=contentwp4.7` `public_non_fork_allowlisted`: a public, non-fork repository with an
//! allowlisted licence passes; a private repository, a fork, a non-allowlisted licence or a link
//! resolving to a disallowed host fails with a stable finding, offline and with optional GitHub
//! metadata.
//!
//! Run with `conveyor-actions --test content_public_links`.

use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use conveyor_store as store;
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn codes(out: &Value) -> Vec<String> {
    out["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|finding| finding["code"].as_str().expect("finding code").to_owned())
        .collect()
}

// ── the optional GitHub metadata stub ─────────────────────────────────────────────────────

type RepoMap = Arc<Mutex<BTreeMap<String, Value>>>;

async fn metadata_handler(
    axum::extract::State(repos): axum::extract::State<RepoMap>,
    request: Request,
) -> Response {
    let path = request.uri().path().to_owned();
    let _ = to_bytes(request.into_body(), usize::MAX).await;
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if segments.len() == 3 && segments[0] == "repos" {
        let slug = format!("{}/{}", segments[1], segments[2]);
        if let Some(value) = repos.lock().expect("repos").get(&slug) {
            return (axum::http::StatusCode::OK, axum::Json(value.clone())).into_response();
        }
    }
    (
        axum::http::StatusCode::NOT_FOUND,
        axum::Json(json!({"message": "Not Found"})),
    )
        .into_response()
}

async fn start_metadata_stub() -> (RepoMap, String) {
    let repos: RepoMap = Arc::new(Mutex::new(BTreeMap::new()));
    let app = Router::new()
        .fallback(metadata_handler)
        .with_state(repos.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind metadata stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (repos, format!("http://{addr}"))
}

// @verify=contentwp4.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn public_non_fork_allowlisted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let action = conveyor_actions::registry::registry()
        .get("content.public_link_check")
        .expect("content.public_link_check registered");
    assert_eq!(action.effect.as_str(), "read");

    // Offline: public, non-fork repository with an allowlisted licence passes.
    let clean = json!({
        "links": [
            {"kind": "repo", "label": "Conveyor", "url": "https://github.com/acme/public-repo"},
            {"kind": "internal", "label": "Home", "href": "/"},
            {"kind": "external", "label": "Docs", "url": "https://nonagentic.ai/docs"}
        ],
        "repository_chips": ["acme/public-repo"],
        "repository_metadata": [
            {"repository": "acme/public-repo", "private": false, "fork": false, "license": "MIT"}
        ],
        "allowlisted_licenses": ["MIT", "Apache-2.0"]
    });
    let (status, passed) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            clean.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.public_link_check: {passed}");
    let out = output(&passed);
    assert_eq!(out["ok"], json!(true), "{out}");
    assert_eq!(out["findings"], json!([]));
    assert_eq!(out["checked"], json!(4));
    assert_eq!(
        out["checklist_version"],
        json!("content.public_link_check/1")
    );

    // A caller may narrow the configured allowlists but never widen them.
    let mut widened = clean.clone();
    widened["allowlisted_hosts"] = json!(["evil.example"]);
    let (status, refused) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            widened,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "widened allowlist refused: {refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("allowlist_override_refused")
    );

    // A private repository fails with a stable finding.
    let mut input = clean.clone();
    input["repository_metadata"] = json!([
        {"repository": "acme/public-repo", "private": true, "fork": false, "license": "MIT"}
    ]);
    let (status, failed) = running
        .invoke("content.public_link_check", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{failed}");
    assert_eq!(output(&failed)["ok"], json!(false));
    assert!(
        codes(output(&failed)).contains(&"private_repository".to_owned()),
        "{failed}"
    );

    // A fork fails with a stable finding.
    let mut input = clean.clone();
    input["repository_metadata"] = json!([
        {"repository": "acme/public-repo", "private": false, "fork": true, "license": "MIT"}
    ]);
    let (status, failed) = running
        .invoke("content.public_link_check", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{failed}");
    assert_eq!(output(&failed)["ok"], json!(false));
    assert!(
        codes(output(&failed)).contains(&"fork_repository".to_owned()),
        "{failed}"
    );

    // A non-allowlisted licence fails with a stable finding.
    let mut input = clean.clone();
    input["repository_metadata"] = json!([
        {"repository": "acme/public-repo", "private": false, "fork": false, "license": "GPL-3.0"}
    ]);
    let (status, failed) = running
        .invoke("content.public_link_check", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{failed}");
    assert_eq!(output(&failed)["ok"], json!(false));
    assert!(
        codes(output(&failed)).contains(&"license_not_allowlisted".to_owned()),
        "{failed}"
    );

    // A link resolving to a disallowed host fails with a stable finding.
    let mut input = clean.clone();
    input["links"] = json!([
        {"kind": "external", "label": "Internal", "url": "https://internal.example/secret"},
        {"kind": "internal", "label": "Home", "href": "/"}
    ]);
    input["repository_chips"] = json!([]);
    let (status, failed) = running
        .invoke("content.public_link_check", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{failed}");
    assert_eq!(output(&failed)["ok"], json!(false));
    let findings = output(&failed)["findings"].as_array().expect("findings");
    let host = findings
        .iter()
        .find(|finding| finding["code"] == json!("disallowed_host"))
        .expect("disallowed_host finding");
    assert_eq!(host["rule"], json!("public_link.host"));
    assert_eq!(host["severity"], json!("error"));
    assert!(
        host["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("internal.example")
    );

    // Missing metadata offline is a stable finding too.
    let mut input = clean.clone();
    input.as_object_mut().unwrap().remove("repository_metadata");
    let (status, failed) = running
        .invoke("content.public_link_check", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{failed}");
    assert!(
        codes(output(&failed)).contains(&"metadata_missing".to_owned()),
        "{failed}"
    );

    // Optional GitHub metadata mode reads public repository metadata from GitHub.
    let (repos, base) = start_metadata_stub().await;
    repos.lock().expect("repos").insert(
        "acme/public-repo".to_owned(),
        json!({
            "private": false,
            "fork": false,
            "license": {"spdx_id": "MIT"},
            "default_branch": "main",
            "html_url": "https://github.com/acme/public-repo"
        }),
    );
    repos.lock().expect("repos").insert(
        "acme/private-repo".to_owned(),
        json!({
            "private": true,
            "fork": false,
            "license": {"spdx_id": "MIT"},
            "default_branch": "main",
            "html_url": "https://github.com/acme/private-repo"
        }),
    );
    {
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            "github.token",
            b"test-github-token",
            "tenant",
        )
        .await
        .expect("seal github token");
        tx.commit().await.expect("commit secret");
    }
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &base)).await;
    let online = json!({
        "links": [
            {"kind": "repo", "label": "Conveyor", "url": "https://github.com/acme/public-repo"},
            {"kind": "internal", "label": "Home", "href": "/"}
        ],
        "repository_chips": ["acme/public-repo"],
        "fetch_github_metadata": true
    });
    let (status, passed) = running
        .invoke("content.public_link_check", TOKEN, online, None, None, None)
        .await;
    assert_eq!(status, 200, "online metadata mode: {passed}");
    assert_eq!(output(&passed)["ok"], json!(true), "{passed}");

    let private = json!({
        "repository_chips": ["acme/private-repo", "acme/unknown-repo"],
        "fetch_github_metadata": true
    });
    let (status, failed) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            private,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "online metadata failure: {failed}");
    assert_eq!(output(&failed)["ok"], json!(false));
    let findings = codes(output(&failed));
    assert!(
        findings.contains(&"private_repository".to_owned()),
        "{failed}"
    );
    assert!(
        findings.contains(&"repository_not_found".to_owned()),
        "{failed}"
    );
    running.shutdown().await;
}
