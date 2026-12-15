//! `media.verify_selectors` (#2745): the selector corpus, pending reasons, derived counts, the
//! one-selector-form refusal before a browser starts, and stored corpus/browser-pass documents
//! without secrets.
//!
//! @verify=SEL.1 — a selector row is proven with its match count, visibility and evidence.
//! @verify=SEL.2 — a pending row keeps its typed reason and never reads as proven; counts derive.
//! @verify=SEL.3 — compound and presence-only selectors are refused before the browser runs.
//! @verify=SEL.6 — the corpus and browser-pass documents carry evidence and no secrets.

mod support;

use base64::Engine as _;
use conveyor_actions::integrations::objects::Objects;
use conveyor_media::browser::selector_probe::{
    self, PageSnapshot, PageState, RowSnapshot, ScreenshotRef,
};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const ACTION: &str = "media.verify_selectors";

/// The `job` row the dispatcher claims, newest first for that kind.
async fn latest_payload(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = $1")
        .bind(ACTION)
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

async fn secret_names(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> Vec<String> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM secret ORDER BY name")
        .fetch_all(&mut *tx)
        .await
        .expect("read the secret table");
    tx.commit().await.expect("commit");
    names
}

async fn create_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    object_key: Option<String>,
}

async fn stored_document_bytes(pg: &support::Pg, id: &str) -> Vec<u8> {
    let uuid = Uuid::parse_str(id).expect("a uuid document id");
    let row: DocumentRow = sqlx::query_as("SELECT object_key FROM document WHERE id = $1")
        .bind(uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stored document row");
    let key = row.object_key.expect("the row addresses stored bytes");
    let objects = Objects::from_env().expect("the test object backend");
    objects
        .get(&key)
        .await
        .expect("the stored object bytes")
        .to_vec()
}

fn fixture_params(selectors: Value) -> Value {
    json!({
        "pages": [{
            "id": "home",
            "url": "file:///tmp/selector-fixture.html",
            "scene_id": "home",
        }],
        "selectors": selectors,
    })
}

/// @verify=SEL.1 — a matching row is proven_live with match_count 1 and visible_count 1, a
/// non-matching row is failed with match_count 0, the corpus carries page title, URL, observed
/// time and deployed SHA, and the counts add up to the row total.
#[tokio::test]
async fn selector_probe_records_proven_pending_and_failed_rows() {
    let params = fixture_params(json!([
        {
            "id": "heading",
            "page": "home",
            "element": "Fixture heading",
            "selector": "#heading",
            "expected_status": "proven_live"
        },
        {
            "id": "missing",
            "page": "home",
            "element": "Missing element",
            "selector": "#missing",
            "expected_status": "failed"
        }
    ]));
    let plan = selector_probe::Plan::parse(&params).expect("the plan parses");
    let pages = vec![PageSnapshot {
        page_id: "home".to_string(),
        url: "file:///tmp/selector-fixture.html".to_string(),
        title: Some("Fixture page".to_string()),
        state: PageState::Captured,
        screenshots: vec![ScreenshotRef {
            scene_id: "home".to_string(),
            file: "home.png".to_string(),
            sha256: "a".repeat(64),
            bytes: 128,
        }],
    }];
    let rows = vec![
        RowSnapshot {
            row_id: "heading".to_string(),
            match_count: 1,
            visible_count: 1,
            first_match_visible: true,
            error: None,
        },
        RowSnapshot {
            row_id: "missing".to_string(),
            match_count: 0,
            visible_count: 0,
            first_match_visible: false,
            error: None,
        },
    ];
    let corpus = selector_probe::build_corpus(
        &plan,
        "2026-12-15T12:00:00Z",
        Some("deployed-sha-f7"),
        &pages,
        &rows,
    );
    let corpus_rows = corpus["rows"].as_array().expect("rows");
    let heading = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("heading"))
        .expect("heading row");
    assert_eq!(heading["status"], json!("proven_live"), "{corpus}");
    assert_eq!(heading["match_count"], json!(1), "{heading}");
    assert_eq!(heading["visible_count"], json!(1), "{heading}");
    assert_eq!(heading["page_title"], json!("Fixture page"), "{heading}");
    assert_eq!(
        heading["url"],
        json!("file:///tmp/selector-fixture.html"),
        "{heading}"
    );
    assert_eq!(
        heading["observed_at"],
        json!("2026-12-15T12:00:00Z"),
        "{heading}"
    );
    assert_eq!(
        heading["deployed_sha"],
        json!("deployed-sha-f7"),
        "{heading}"
    );
    let missing = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("missing"))
        .expect("missing row");
    assert_eq!(missing["status"], json!("failed"), "{corpus}");
    assert_eq!(missing["match_count"], json!(0), "{missing}");
    let counts = &corpus["counts"];
    assert_eq!(counts["proven_live"], json!(1), "{corpus}");
    assert_eq!(counts["pending"], json!(0), "{corpus}");
    assert_eq!(counts["failed"], json!(1), "{corpus}");
    assert_eq!(counts["total"], json!(2), "{corpus}");
    let sum = counts["proven_live"].as_u64().unwrap()
        + counts["pending"].as_u64().unwrap()
        + counts["failed"].as_u64().unwrap();
    assert_eq!(sum, counts["total"].as_u64().unwrap(), "{corpus}");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(ACTION, "dev:alice", params, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body["output"]["job_id"].is_string(),
        "the result names the enqueued job: {body}"
    );
    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    let outputs = payload["outputs"]
        .as_array()
        .expect("the job declares its outputs");
    let names: Vec<&str> = outputs
        .iter()
        .filter_map(|output| output["name"].as_str())
        .collect();
    for expected in ["corpus.json", "browser-pass.md", "home.png"] {
        assert!(names.contains(&expected), "{expected}: {payload}");
    }
    assert_eq!(
        payload["params"]["selectors"][0]["selector"],
        json!("#heading"),
        "{payload}"
    );
}

/// @verify=SEL.2 — a pending row stays pending with its recorded reason, an unconfigured
/// credential or unreachable target yields a typed failed state rather than a green row, and the
/// derived counts always add up to the row total.
#[tokio::test]
async fn pending_rows_keep_their_reason_and_counts_derive() {
    let params = json!({
        "pages": [
            {"id": "home", "url": "file:///tmp/selector-fixture.html"},
            {"id": "protected", "url": "file:///tmp/protected.html", "requires_auth": true},
            {"id": "down", "url": "file:///tmp/down.html"}
        ],
        "selectors": [
            {"id": "heading", "page": "home", "element": "Heading", "selector": "#heading"},
            {
                "id": "owner",
                "page": "home",
                "element": "Owner control",
                "selector": "#owner",
                "expected_status": "pending",
                "pending_reason": "owner_only"
            },
            {
                "id": "video",
                "page": "home",
                "element": "Video action",
                "selector": "#video",
                "expected_status": "pending",
                "pending_reason": "no_video_provider"
            },
            {
                "id": "secret",
                "page": "protected",
                "element": "Protected title",
                "selector": "#secret"
            },
            {"id": "down", "page": "down", "element": "Down heading", "selector": "#down"}
        ]
    });
    let plan = selector_probe::Plan::parse(&params).expect("the plan parses");
    let pages = vec![
        PageSnapshot {
            page_id: "home".to_string(),
            url: "file:///tmp/selector-fixture.html".to_string(),
            title: Some("Home".to_string()),
            state: PageState::Captured,
            screenshots: Vec::new(),
        },
        PageSnapshot {
            page_id: "protected".to_string(),
            url: "file:///tmp/protected.html".to_string(),
            title: None,
            state: PageState::Unconfigured(
                "no session or login credentials were supplied for this page".to_string(),
            ),
            screenshots: Vec::new(),
        },
        PageSnapshot {
            page_id: "down".to_string(),
            url: "file:///tmp/down.html".to_string(),
            title: None,
            state: PageState::Unreachable("the browser could not load the page".to_string()),
            screenshots: Vec::new(),
        },
    ];
    let rows = vec![RowSnapshot {
        row_id: "heading".to_string(),
        match_count: 1,
        visible_count: 1,
        first_match_visible: true,
        error: None,
    }];
    let corpus = selector_probe::build_corpus(&plan, "2026-12-15T12:00:00Z", None, &pages, &rows);
    let corpus_rows = corpus["rows"].as_array().expect("rows");
    let owner = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("owner"))
        .expect("owner row");
    assert_eq!(owner["status"], json!("pending"), "{corpus}");
    assert_eq!(owner["reason"], json!("owner_only"), "{owner}");
    let video = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("video"))
        .expect("video row");
    assert_eq!(video["status"], json!("pending"), "{corpus}");
    assert_eq!(video["reason"], json!("no_video_provider"), "{video}");
    for row in corpus_rows
        .iter()
        .filter(|row| row["id"] != json!("heading"))
    {
        assert_ne!(
            row["status"],
            json!("proven_live"),
            "a pending or failed row never reads as proven: {row}"
        );
    }
    let secret = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("secret"))
        .expect("protected row");
    assert_eq!(secret["status"], json!("failed"), "{secret}");
    assert_eq!(secret["state"], json!("unconfigured"), "{secret}");
    assert_eq!(
        secret["reason"],
        json!("unconfigured_credential"),
        "{secret}"
    );
    let down = corpus_rows
        .iter()
        .find(|row| row["id"] == json!("down"))
        .expect("down row");
    assert_eq!(down["status"], json!("failed"), "{down}");
    assert_eq!(down["state"], json!("blocked"), "{down}");
    assert_eq!(down["reason"], json!("unreachable"), "{down}");
    let counts = &corpus["counts"];
    assert_eq!(counts["proven_live"], json!(1), "{corpus}");
    assert_eq!(counts["pending"], json!(2), "{corpus}");
    assert_eq!(counts["failed"], json!(2), "{corpus}");
    assert_eq!(counts["total"], json!(5), "{corpus}");
    let sum = counts["proven_live"].as_u64().unwrap()
        + counts["pending"].as_u64().unwrap()
        + counts["failed"].as_u64().unwrap();
    assert_eq!(sum, counts["total"].as_u64().unwrap(), "{corpus}");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            ACTION,
            "dev:alice",
            fixture_params(json!([{
                "id": "owner",
                "page": "home",
                "element": "Owner control",
                "selector": "#owner",
                "expected_status": "pending",
                "pending_reason": "owner_only"
            }])),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    assert_eq!(
        payload["params"]["selectors"][0]["pending_reason"],
        json!("owner_only"),
        "{payload}"
    );
    let before = job_count(&pg, seeded.tenant).await;
    let (status, body) = running
        .invoke(
            ACTION,
            "dev:alice",
            fixture_params(json!([{
                "id": "owner",
                "page": "home",
                "element": "Owner control",
                "selector": "#owner",
                "expected_status": "pending"
            }])),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("pending_reason"),
        "the refusal names the missing pending reason: {body}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        before,
        "a refused pending row enqueues nothing"
    );
}

/// @verify=SEL.3 — a descendant combinator or presence-only attribute selector is refused with
/// selector_not_supported by the action and by the executor's parser before any browser starts.
#[tokio::test]
async fn one_selector_form_is_enforced_before_the_browser_runs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    assert_eq!(job_count(&pg, seeded.tenant).await, 0, "no job yet");

    for selector in [
        "#a .b",
        "div > p",
        "[data-testid]",
        "article:has(h1)",
        "h1, h2",
    ] {
        let input = fixture_params(json!([{
            "id": "row",
            "page": "home",
            "element": "Compound",
            "selector": selector
        }]));
        let (status, body) = running
            .invoke(ACTION, "dev:alice", input.clone(), None, None, None)
            .await;
        assert_eq!(status, 422, "{selector}: {body}");
        let rendered = body.to_string();
        assert!(
            rendered.contains("selector_not_supported"),
            "{selector}: expected selector_not_supported: {body}"
        );
        assert!(
            rendered.contains(selector),
            "{selector}: the refusal names the selector: {body}"
        );

        let error = selector_probe::Plan::parse(&input)
            .expect_err("the executor parser refuses the compound selector");
        assert!(
            error.to_string().contains("selector_not_supported"),
            "{selector}: {error}"
        );
        assert!(error.to_string().contains(selector), "{selector}: {error}");
    }
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "no browser job was enqueued for a refused row"
    );

    let (status, body) = running
        .invoke(
            ACTION,
            "dev:alice",
            json!({
                "pages": [{"id": "home", "url": "file:///tmp/selector-fixture.html"}],
                "selectors": [{
                    "id": "row",
                    "page": "home",
                    "element": "Heading",
                    "selector": "#heading"
                }],
                "unknown_member": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a closed-schema refusal enqueues nothing"
    );
}

/// @verify=SEL.6 — the stored corpus and browser-pass documents carry the page URL, counts,
/// observed time and pending verdicts, and a secret scan of the documents, result and filenames
/// finds no credential, cookie, OTP code or Keychain value.
#[tokio::test]
async fn corpus_and_browser_pass_documents_are_stored_without_secrets() {
    let observed_at = "2026-12-15T12:34:56Z";
    let plan = selector_probe::Plan::parse(&json!({
        "pages": [{
            "id": "home",
            "url": "https://app.example.test/home",
            "scene_id": "home"
        }],
        "allow_network": true,
        "selectors": [
            {"id": "heading", "page": "home", "element": "Heading", "selector": "#heading"},
            {
                "id": "owner",
                "page": "home",
                "element": "Owner panel",
                "selector": "#owner",
                "expected_status": "pending",
                "pending_reason": "owner_only"
            },
            {
                "id": "missing",
                "page": "home",
                "element": "Missing element",
                "selector": "#missing",
                "expected_status": "failed"
            }
        ]
    }))
    .expect("the plan parses");
    let pages = vec![PageSnapshot {
        page_id: "home".to_string(),
        url: "https://app.example.test/home".to_string(),
        title: Some("Home".to_string()),
        state: PageState::Captured,
        screenshots: vec![ScreenshotRef {
            scene_id: "home".to_string(),
            file: "home.png".to_string(),
            sha256: "b".repeat(64),
            bytes: 42,
        }],
    }];
    let rows = vec![
        RowSnapshot {
            row_id: "heading".to_string(),
            match_count: 1,
            visible_count: 1,
            first_match_visible: true,
            error: None,
        },
        RowSnapshot {
            row_id: "missing".to_string(),
            match_count: 0,
            visible_count: 0,
            first_match_visible: false,
            error: None,
        },
    ];
    let corpus =
        selector_probe::build_corpus(&plan, observed_at, Some("deployed-sha-f7"), &pages, &rows);
    let corpus_bytes =
        selector_probe::render_corpus_document(&corpus).expect("the corpus document renders");
    let browser_pass = selector_probe::render_browser_pass_document(&corpus);

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let corpus_id = create_document(
        &running,
        "Selector corpus 2026-12-15",
        "application/json",
        &corpus_bytes,
    )
    .await;
    let pass_id = create_document(
        &running,
        "Browser pass 2026-12-15",
        "text/markdown",
        browser_pass.as_bytes(),
    )
    .await;
    let stored_corpus = String::from_utf8(stored_document_bytes(&pg, &corpus_id).await)
        .expect("the stored corpus is UTF-8");
    let stored_pass = String::from_utf8(stored_document_bytes(&pg, &pass_id).await)
        .expect("the stored browser pass is UTF-8");

    for document in [&stored_corpus, &stored_pass] {
        assert!(
            document.contains("https://app.example.test/home"),
            "the document carries the page URL: {document}"
        );
        assert!(
            document.contains(observed_at),
            "the document carries the observed time: {document}"
        );
        assert!(
            document.contains("proven_live"),
            "the document carries the derived counts: {document}"
        );
    }
    assert!(
        stored_pass.contains("owner_only"),
        "the browser pass carries the pending verdict: {stored_pass}"
    );
    assert!(
        stored_pass.contains("Owner runs this selector"),
        "the browser pass carries the owner action: {stored_pass}"
    );
    assert!(stored_corpus.contains("\"total\": 3"), "{stored_corpus}");

    let secrets = [
        "SECRET-COOKIE-VALUE-F7",
        "SECRET-PASSWORD-VALUE-F7",
        "SECRET-TOTP-SECRET-F7",
        "SECRET-KEYCHAIN-VALUE-F7",
    ];
    let login = json!({
        "url": "https://app.example.test/login",
        "username": "alice",
        "password": "SECRET-PASSWORD-VALUE-F7",
        "username_selector": "#user",
        "password_selector": "#pass",
        "submit_selector": "#signin",
        "success_selector": "#home",
        "otp": {
            "otp_selector": "#otp",
            "totp_secret": "SECRET-TOTP-SECRET-F7"
        }
    });
    let session = json!({
        "cookies": [{
            "name": "sid",
            "value": "SECRET-COOKIE-VALUE-F7",
            "domain": "app.example.test",
            "path": "/"
        }],
        "origins": [{
            "origin": "https://app.example.test",
            "localStorage": [{"name": "keychain", "value": "SECRET-KEYCHAIN-VALUE-F7"}]
        }]
    });
    let (status, body) = running
        .invoke(
            ACTION,
            "dev:alice",
            json!({
                "pages": [{
                    "id": "home",
                    "url": "file:///tmp/selector-fixture.html",
                    "scene_id": "home"
                }],
                "selectors": [{
                    "id": "heading",
                    "page": "home",
                    "element": "Heading",
                    "selector": "#heading",
                    "expected_status": "proven_live"
                }],
                "session": session,
                "login": login,
                "deployed_sha": "deployed-sha-f7"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["corpus_document"],
        json!("corpus.json"),
        "{body}"
    );
    assert_eq!(
        body["output"]["browser_pass_document"],
        json!("browser-pass.md"),
        "{body}"
    );
    assert_eq!(body["output"]["screenshots"], json!(["home.png"]), "{body}");

    let payload = latest_payload(&pg, seeded.tenant, ACTION).await;
    let params = &payload["params"];
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "{payload}"
    );
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    let session_secret = params["session_secret"]
        .as_str()
        .expect("the session is sealed under a generated secret name");
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the login is sealed under a generated secret name");
    assert!(session_secret.starts_with("media.session."), "{payload}");
    assert!(login_secret.starts_with("media.login."), "{payload}");
    assert!(
        params.get("otp").is_none(),
        "a TOTP login needs no human answer and reserves no otp transfer: {payload}"
    );
    let names = secret_names(&pg, seeded.tenant).await;
    assert_eq!(
        names.len(),
        2,
        "the session and login are sealed: {names:?}"
    );
    assert!(names.contains(&session_secret.to_owned()), "{names:?}");
    assert!(names.contains(&login_secret.to_owned()), "{names:?}");

    let outputs: Vec<&str> = payload["outputs"]
        .as_array()
        .expect("outputs")
        .iter()
        .filter_map(|output| output["name"].as_str())
        .collect();
    let filenames = format!("{}\n{}\n{}", outputs.join("\n"), corpus_id, pass_id);
    let scanned = format!(
        "{body}\n{payload}\n{stored_corpus}\n{stored_pass}\n{filenames}\nSelector corpus \
         2026-12-15\nBrowser pass 2026-12-15"
    );
    for secret in secrets {
        assert!(
            !scanned.contains(secret),
            "the secret {secret} leaked into the result, documents or filenames"
        );
    }
}
