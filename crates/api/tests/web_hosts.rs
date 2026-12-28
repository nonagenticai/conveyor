//! The two-host serving contract (CR-WALK-001 / ADR 0024).
//!
//! The game host is a hard boundary: the router-level gate refuses the operator surfaces
//! (`/mcp`, `/design`) and `/config.json` answers the game client; the operator host is
//! unchanged and its legacy `/walk/*` prefix 308s to the configured game origin. These go
//! through `app()` so the axum route/fallback ordering is the real one, not a unit stub.

use crate::support;

use std::sync::OnceLock;

use support::{Pg, Running};

const WALK_HOST: &str = "conveyor.conveyor.svc.cluster.local";
const GAME_HOST: &str = "game.nonagentic.ai";
const OPERATOR_HOST: &str = "conveyor.nonagentic.ai";

/// A baked site tree (`CONVEYOR_WEB_ROOT`) shared by this test binary: the operator index and
/// asset, the Bevy game tree, and the walk SPA under `walk/`. Set once before any request.
fn static_root() -> &'static std::path::PathBuf {
    static ROOT: OnceLock<std::path::PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = std::env::temp_dir().join(format!("conveyor-web-hosts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (relative, body) in [
            ("index.html", "<!doctype html><title>operator</title>"),
            ("src/operator.js", "console.log('operator');"),
            ("game/index.html", "<!doctype html><title>game</title>"),
            ("game/platform.js", "console.log('game');"),
            ("walk/index.html", "<!doctype html><title>walk</title>"),
            ("walk/style.css", "body{}"),
            ("walk/src/main.js", "console.log('walk');"),
            ("walk/data/world.json", "{\"rooms\":[]}"),
        ] {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("site dir");
            std::fs::write(path, body).expect("site file");
        }
        // SAFETY: set once, before any request in this test binary reads the root; the tree is
        // immutable afterwards.
        unsafe { std::env::set_var("CONVEYOR_WEB_ROOT", &root) };
        root
    })
}

fn game_config(pg: &Pg) -> conveyor_api::config::Config {
    let mut config = support::config(pg);
    // The production operator client, so the per-host assertion is meaningful.
    config.auth.oidc_client_id = "conveyor-web".to_owned();
    config.game_hosts = vec![GAME_HOST.to_owned()];
    config.auth.oidc_game_client_id = Some("conveyor-game".to_owned());
    config.game_public_url = Some("https://game.nonagentic.ai".to_owned());
    config
        .validate_auth()
        .expect("the game host and its client id are a valid pair");
    config
}

/// The deployed shape plus the cluster-reachable walk origin: the operator and walk clients
/// stay distinct, and dev auth is off so `/config.json` carries the deployed Keycloak issuer.
fn walk_config(pg: &Pg) -> conveyor_api::config::Config {
    let mut config = game_config(pg);
    config.walk_hosts = vec![WALK_HOST.to_owned()];
    config.auth.dev_auth = false;
    config.auth.oidc_issuer = Some("https://auth.nonagentic.ai/realms/conveyor".to_owned());
    config
        .validate_auth()
        .expect("a walk host beside the game host with the shared walk client id");
    config
}

// @verify=WH.1
#[test]
fn the_walk_host_config_fails_closed_and_shares_the_walk_client() {
    use std::collections::HashMap;
    fn cfg(pairs: &[(&str, &str)]) -> Result<conveyor_api::Config, conveyor_api::ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        conveyor_api::Config::from_lookup(|key| map.get(key).cloned())
    }

    let off = cfg(&[("CONVEYOR_DEV_AUTH", "1")]).unwrap();
    assert!(
        off.walk_hosts.is_empty(),
        "the walk origin is off by default"
    );
    assert!(!off.is_walk_host("conveyor.conveyor.svc.cluster.local"));

    let hosts_only = cfg(&[
        ("CONVEYOR_DEV_AUTH", "1"),
        ("CONVEYOR_WALK_HOSTS", "conveyor.conveyor.svc.cluster.local"),
    ])
    .unwrap();
    assert!(
        matches!(
            hosts_only.validate_auth().unwrap_err(),
            conveyor_api::ConfigError::Invalid {
                name: "CONVEYOR_GAME_OIDC_CLIENT_ID",
                ..
            }
        ),
        "a walk host without the walk client must fail closed"
    );

    let walk = cfg(&[
        ("CONVEYOR_DEV_AUTH", "1"),
        (
            "CONVEYOR_WALK_HOSTS",
            " Conveyor.Conveyor.Svc.Cluster.Local:8930 , walk.example.test ",
        ),
        ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
    ])
    .unwrap();
    walk.validate_auth()
        .expect("a walk host and the walk client are valid without a game host");
    assert_eq!(
        walk.walk_hosts,
        vec![
            "conveyor.conveyor.svc.cluster.local".to_owned(),
            "walk.example.test".to_owned(),
        ]
    );
    assert!(walk.is_walk_host("conveyor.conveyor.svc.cluster.local:8930"));
    assert!(!walk.is_walk_host("game.nonagentic.ai"));
    assert_eq!(walk.game_client_id(), Some("conveyor-game"));

    let overlap = cfg(&[
        ("CONVEYOR_DEV_AUTH", "1"),
        ("CONVEYOR_GAME_HOSTS", "walk.nonagentic.ai"),
        ("CONVEYOR_WALK_HOSTS", "walk.nonagentic.ai"),
        ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
    ])
    .unwrap();
    assert!(
        matches!(
            overlap.validate_auth().unwrap_err(),
            conveyor_api::ConfigError::Invalid {
                name: "CONVEYOR_WALK_HOSTS",
                ..
            }
        ),
        "one host cannot serve both the game tree and the walk SPA"
    );
}

struct RawResponse {
    status: u16,
    content_type: String,
    body: String,
}

/// One request with an explicit `Host` and no redirect following, so the host dispatch and a
/// 308 are observed directly instead of being hidden by a client.
async fn raw(running: &Running, method: reqwest::Method, path: &str, host: &str) -> RawResponse {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a no-redirect client");
    let response = client
        .request(method, format!("{}{}", running.base(), path))
        .header("host", host)
        .send()
        .await
        .expect("the request");
    RawResponse {
        status: response.status().as_u16(),
        content_type: response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned(),
        body: response.text().await.expect("the body"),
    }
}

#[tokio::test]
async fn the_game_host_refuses_operator_surfaces_and_answers_its_own_client() {
    let _ = static_root();
    let pg = Pg::fresh().await;
    let running = Running::start_with_config(game_config(&pg)).await;
    let game = [("host", "game.nonagentic.ai")];
    let operator = [("host", "conveyor.nonagentic.ai")];

    // /mcp is a real axum route, so only the outer middleware can refuse it.
    let (status, _) = running
        .http(reqwest::Method::POST, "/mcp", None, &game, None)
        .await;
    assert_eq!(status, 404, "the game host must not answer /mcp");

    // The game host's /config.json is its own public client.
    let (status, body) = running
        .http(reqwest::Method::GET, "/config.json", None, &game, None)
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["client_id"], "conveyor-game", "{body}");

    // The operator host keeps the operator client.
    let (status, body) = running
        .http(reqwest::Method::GET, "/config.json", None, &operator, None)
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["client_id"], "conveyor-web", "{body}");

    // The operator host keeps its MCP surface: not the gate's 404.
    let (status, _) = running
        .http(reqwest::Method::POST, "/mcp", None, &operator, None)
        .await;
    assert_ne!(status, 404, "the operator host still routes /mcp");

    // The legacy prefix is a 308 to configuration, with the query preserved. A client that
    // follows redirects would land on the live game host and hide the response under test.
    let (status, location) =
        redirect(&running, "/walk/portfolio?x=1", "conveyor.nonagentic.ai").await;
    assert_eq!(status, 308);
    assert_eq!(
        location.as_deref(),
        Some("https://game.nonagentic.ai/portfolio?x=1")
    );

    // A hostile Host cannot move the redirect: it is configuration, not the request.
    let (status, location) = redirect(&running, "/walk/portfolio", "attacker.example").await;
    assert_eq!(status, 308);
    assert_eq!(
        location.as_deref(),
        Some("https://game.nonagentic.ai/portfolio")
    );
}

// @verify=WH.2
#[tokio::test]
async fn the_walk_host_serves_the_walk_spa_and_answers_the_walk_client() {
    let _ = static_root();
    let pg = Pg::fresh().await;
    let running = Running::start_with_config(walk_config(&pg)).await;
    let host = [("host", WALK_HOST)];

    // Deep links, including the walk's own /design/* routes, serve the walk entry document.
    for path in ["/", "/portfolio", "/design/adm", "/boards"] {
        let response = raw(&running, reqwest::Method::GET, path, WALK_HOST).await;
        assert_eq!(response.status, 200, "{path}");
        assert!(
            response.content_type.starts_with("text/html"),
            "{path}: {}",
            response.content_type
        );
        assert!(
            response.body.contains("<title>walk</title>"),
            "{path} must serve the walk SPA, not the operator or Bevy tree: {}",
            response.body
        );
    }

    for (path, content_type, body) in [
        ("/style.css", "text/css; charset=utf-8", "body{}"),
        (
            "/src/main.js",
            "text/javascript; charset=utf-8",
            "console.log('walk');",
        ),
        (
            "/data/world.json",
            "application/json; charset=utf-8",
            "{\"rooms\":[]}",
        ),
    ] {
        let response = raw(&running, reqwest::Method::GET, path, WALK_HOST).await;
        assert_eq!(response.status, 200, "{path}");
        assert_eq!(response.content_type, content_type, "{path}");
        assert_eq!(response.body, body, "{path}");
    }

    // A missing walk asset is a 404, never the SPA entry.
    let missing = raw(&running, reqwest::Method::GET, "/src/missing.js", WALK_HOST).await;
    assert_eq!(missing.status, 404, "a missing walk asset is a 404");
    assert!(
        !missing.body.contains("<title>walk</title>"),
        "a missing asset must not fall back to the walk index"
    );

    // `/config.json` names the deployed issuer and the walk's own public client.
    let (status, body) = running
        .http(reqwest::Method::GET, "/config.json", None, &host, None)
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["client_id"], "conveyor-game", "{body}");
    assert_eq!(
        body["issuer"], "https://auth.nonagentic.ai/realms/conveyor",
        "{body}"
    );
    assert_eq!(body["dev_auth"], false, "{body}");
}

// @verify=WH.3
#[tokio::test]
async fn the_walk_host_keeps_health_and_api_and_refuses_mcp() {
    let _ = static_root();
    let pg = Pg::fresh().await;
    let running = Running::start_with_config(walk_config(&pg)).await;

    // Health and API routes are unaffected by the walk host's static tree.
    let health = raw(&running, reqwest::Method::GET, "/health", WALK_HOST).await;
    assert_eq!(health.status, 200, "/health on the walk host");
    assert!(
        health.content_type.starts_with("application/json"),
        "/health stays JSON: {}",
        health.content_type
    );
    assert!(!health.body.contains("<title>walk</title>"));

    let api = raw(&running, reqwest::Method::GET, "/api/nope", WALK_HOST).await;
    assert_eq!(
        api.status, 404,
        "an unknown API route stays a problem document"
    );
    assert!(
        api.content_type.starts_with("application/problem+json"),
        "{}",
        api.content_type
    );
    assert!(!api.body.contains("<title>walk</title>"));

    let me = raw(&running, reqwest::Method::GET, "/api/me", WALK_HOST).await;
    assert_eq!(me.status, 401, "/api/me without a token is 401");

    let mcp = raw(&running, reqwest::Method::POST, "/mcp", WALK_HOST).await;
    assert_eq!(mcp.status, 404, "the walk host must not answer /mcp");
}

// @verify=WH.4
#[tokio::test]
async fn the_operator_redirect_and_game_host_are_unchanged_with_a_walk_host() {
    let _ = static_root();
    let pg = Pg::fresh().await;
    let running = Running::start_with_config(walk_config(&pg)).await;

    // The operator host keeps the operator tree and the operator client, and its /walk/* 308
    // still points at the configured game origin.
    let operator_index = raw(&running, reqwest::Method::GET, "/", OPERATOR_HOST).await;
    assert_eq!(operator_index.status, 200);
    assert!(
        operator_index.body.contains("<title>operator</title>"),
        "{}",
        operator_index.body
    );
    let operator = [("host", OPERATOR_HOST)];
    let (status, body) = running
        .http(reqwest::Method::GET, "/config.json", None, &operator, None)
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["client_id"], "conveyor-web", "{body}");
    let (status, location) = redirect(&running, "/walk/portfolio?x=1", OPERATOR_HOST).await;
    assert_eq!(status, 308);
    assert_eq!(
        location.as_deref(),
        Some("https://game.nonagentic.ai/portfolio?x=1")
    );

    // The game host still serves the Bevy game tree and its own client and refuses /design/*.
    let game_index = raw(&running, reqwest::Method::GET, "/", GAME_HOST).await;
    assert_eq!(game_index.status, 200);
    assert!(
        game_index.body.contains("<title>game</title>"),
        "{}",
        game_index.body
    );
    let platform = raw(&running, reqwest::Method::GET, "/platform.js", GAME_HOST).await;
    assert_eq!(platform.status, 200);
    assert_eq!(platform.body, "console.log('game');");
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/config.json",
            None,
            &[("host", GAME_HOST)],
            None,
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["client_id"], "conveyor-game", "{body}");
    let design = raw(&running, reqwest::Method::GET, "/design/adm", GAME_HOST).await;
    assert_eq!(design.status, 404, "the game host keeps refusing /design");
    let mcp = raw(&running, reqwest::Method::POST, "/mcp", GAME_HOST).await;
    assert_eq!(mcp.status, 404, "the game host keeps refusing /mcp");
}

/// The status and `Location` of a request whose redirects are NOT followed.
async fn redirect(running: &Running, path: &str, host: &str) -> (u16, Option<String>) {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a no-redirect client");
    let response = client
        .get(format!("{}{}", running.base(), path))
        .header("host", host)
        .send()
        .await
        .expect("the request");
    (
        response.status().as_u16(),
        response
            .headers()
            .get("location")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
    )
}
