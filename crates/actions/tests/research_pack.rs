//! R13-A (#3423) — the capability-pack actions: install, read and list.
//!
//! @verify=R13.1 `research.pack_install` installs a built-in pack idempotently (a second call
//! answers `created: false`), `research.pack_get` reads it back by key and `research.pack_list`
//! lists the tenant's installed packs; an unknown key is a typed 422 and writes nothing.

use crate::support;

use serde_json::{Value, json};

const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }
}

/// R13.1 — install is idempotent, get reads the row by key and list carries it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pack_install_get_and_list_round_trip() {
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke("research.pack_install", json!({"key": "systematic-review"}))
        .await;
    assert_eq!(status, 200, "install: {body}");
    let installed = output(&body);
    assert_eq!(installed["created"], json!(true));
    assert_eq!(installed["pack"]["key"], json!("systematic-review"));
    assert_eq!(installed["pack"]["name"], json!("Systematic review"));

    let (status, body) = fixture
        .invoke("research.pack_install", json!({"key": "systematic-review"}))
        .await;
    assert_eq!(status, 200, "second install: {body}");
    assert_eq!(output(&body)["created"], json!(false));
    assert_eq!(
        output(&body)["pack"]["id"],
        installed["pack"]["id"],
        "the second install returns the existing row"
    );

    let (status, body) = fixture
        .invoke("research.pack_get", json!({"key": "systematic-review"}))
        .await;
    assert_eq!(status, 200, "get: {body}");
    assert_eq!(output(&body)["key"], json!("systematic-review"));
    assert!(output(&body)["definition"].is_object());

    let (status, body) = fixture.invoke("research.pack_list", json!({})).await;
    assert_eq!(status, 200, "list: {body}");
    let packs = output(&body)["packs"]
        .as_array()
        .expect("packs array")
        .clone();
    assert_eq!(packs.len(), 1, "one pack installed");
    assert_eq!(packs[0]["key"], json!("systematic-review"));

    // An unknown key is a typed 422 and writes nothing.
    let (status, body) = fixture
        .invoke("research.pack_install", json!({"key": "no-such-pack"}))
        .await;
    assert_eq!(status, 422, "unknown pack: {body}");
    let (status, body) = fixture.invoke("research.pack_list", json!({})).await;
    assert_eq!(status, 200, "list after refusal: {body}");
    assert_eq!(
        output(&body)["packs"].as_array().map(Vec::len),
        Some(1),
        "the refused install wrote nothing"
    );

    // A missing row is a typed 404.
    let (status, _) = fixture
        .invoke("research.pack_get", json!({"key": "appraisal"}))
        .await;
    assert_eq!(status, 404);

    let _ = (&fixture.pg, &fixture.seeded);
}
