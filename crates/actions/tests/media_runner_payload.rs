// @verify=redo-185 — the typed job envelope is re-proven at the package head (#1656 P5).
//! The media job envelope the runner dispatch reads (#185).
//!
//! `apps/server/src/runner_dispatch.rs::instruction_for` builds an `Instruction` from exactly two
//! keys of the `job.payload` — `inputs` and `outputs` — and `apps/media/src/common/runner.rs`
//! uploads only a declared name. So a media action that emits neither produces a pod that cannot
//! read a file and cannot persist one, and the job still reports success.
//!
//! These tests assert on the row the dispatcher will read, not on the action's return value: the
//! `job.payload` is the contract between the two.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};

/// A 16-byte ISO-BMFF header: the `ftyp` box at bytes 4..8 is what `video/mp4` is verified by.
/// The executors never run in this file — what matters is that the store accepts footage at all.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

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

#[tokio::test]
async fn render_html_declares_its_closed_output_set() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.render_html",
            "dev:alice",
            json!({"html": "<p>one page</p>"}),
            None,
            None,
            None,
        )
        .await;
    // An enqueue is a read of the job table plus one insert; the action is not a creation.
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.render_html").await;
    let outputs = payload["outputs"]
        .as_array()
        .expect("the payload declares an output set");
    assert_eq!(outputs.len(), 1, "{payload}");
    // browser/render.rs:78 writes `{name}.{format}`; the action's default is `render.pdf`.
    assert_eq!(outputs[0]["name"], json!("render.pdf"));
    assert_eq!(outputs[0]["content_type"], json!("application/pdf"));
    assert_eq!(outputs[0]["max_bytes"], json!(256 * 1024 * 1024));
    assert_eq!(
        payload["inputs"].as_array().map(Vec::len),
        Some(0),
        "inline html needs no input document: {payload}"
    );
    // The payload is the dispatcher's own type, not merely JSON that happens to agree.
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.outputs.len(), 1);
    assert!(envelope.inputs.is_empty());
    assert_eq!(
        envelope
            .params
            .as_ref()
            .and_then(|params| params.get("html"))
            .and_then(Value::as_str),
        Some("<p>one page</p>")
    );
}

#[tokio::test]
async fn a_document_becomes_a_pinned_input() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "two seconds of nothing",
                "content_type": "video/mp4",
                "content_base64": base64(&tiny_mp4()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document_id = created["output"]["id"].as_str().expect("document id");
    let content_hash = created["output"]["content_hash"]
        .as_str()
        .expect("the store hashed the bytes");

    let (status, body) = running
        .invoke(
            "media.probe_video",
            "dev:alice",
            json!({"input": "clip.mp4", "documents": {"clip.mp4": document_id}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.probe_video").await;
    let inputs = payload["inputs"]
        .as_array()
        .expect("the payload declares its inputs");
    assert_eq!(inputs.len(), 1, "{payload}");
    assert_eq!(inputs[0]["name"], json!("clip.mp4"));
    assert_eq!(inputs[0]["document_id"], json!(document_id));
    // The hash is the one the pod re-checks its download against, so it must be the row's own.
    assert_eq!(inputs[0]["sha256"], json!(content_hash));
    assert_eq!(inputs[0]["content_type"], json!("video/mp4"));
    assert_eq!(
        inputs[0]["bytes"],
        json!(tiny_mp4().len()),
        "the executor's size hint comes from the row"
    );
    // probe_video's answer IS the result document, so it declares no artefact.
    assert_eq!(
        payload["outputs"].as_array().map(Vec::len),
        Some(0),
        "{payload}"
    );
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.inputs.len(), 1);
    assert!(envelope.outputs.is_empty());
    assert_eq!(
        envelope.inputs[0].document_id.to_string(),
        document_id,
        "the input pins the row the pod downloads"
    );
}

#[tokio::test]
async fn compile_video_accepts_inputs_paths_for_declared_documents() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "compile clip",
                "content_type": "video/mp4",
                "content_base64": base64(&tiny_mp4()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document_id = created["output"]["id"].as_str().expect("document id");

    let (status, body) = running
        .invoke(
            "media.compile_video",
            "dev:alice",
            json!({
                "documents": {"clip.mp4": document_id},
                "shots": [{"id": "s1", "seconds": 1.0, "video_url": "inputs/clip.mp4"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.compile_video").await;
    // The declared input key is the bare file name the runner writes under work_dir/inputs/.
    assert_eq!(payload["inputs"][0]["name"], json!("clip.mp4"), "{payload}");
    assert_eq!(
        payload["inputs"][0]["document_id"],
        json!(document_id),
        "{payload}"
    );
    // The executor resolves the param relative to work_dir, so it must name `inputs/<file>`.
    assert_eq!(
        payload["params"]["shots"][0]["video_url"],
        json!("inputs/clip.mp4"),
        "{payload}"
    );
    assert!(
        payload["params"].get("documents").is_none(),
        "documents never enter executor params: {payload}"
    );
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload).expect("the dispatcher reads this payload");
    assert_eq!(envelope.inputs[0].name, "clip.mp4");
    assert_eq!(
        envelope
            .params
            .as_ref()
            .expect("the envelope carries params")["shots"][0]["video_url"],
        json!("inputs/clip.mp4")
    );
}

#[tokio::test]
async fn a_document_the_tenant_does_not_have_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.probe_video",
            "dev:alice",
            json!({"input": "clip.mp4", "documents": {"clip.mp4": uuid::Uuid::new_v4()}}),
            None,
            None,
            None,
        )
        .await;
    // A typed refusal, not a 500 and not a job that starts only to fail its first download.
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("does not have"),
        "{body}"
    );
}

#[tokio::test]
async fn bytes_that_are_not_the_declared_type_are_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "not a video",
                "content_type": "video/mp4",
                "content_base64": base64(b"<html><body>nope</body></html>"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 415, "{body}");
}

// ── media.run_gherkin: a card's own spec ────────────────────────────────────────────────

const TWO_SCENARIOS: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n\n  @verify=V2\n  Scenario: the second part\n    Given a work package\n    When the second part is executed\n    Then the second scenario passes\n";

/// A §5.8-valid spec whose scenario is an outline: the domain validator accepts it and expands
/// the example rows, but the CDP executor's closed grammar refuses `Scenario Outline`.
const OUTLINE_SPEC: &str = "Feature: the outlined work package\n\n  @verify=O1\n  Scenario Outline: the page has a heading\n    Given I open \"<path>\"\n    When I scroll down 10\n    Then I expect to see \"<text>\"\n\n    Examples:\n      | path        | text    |\n      | /tmp/a.html | hello   |\n      | /tmp/b.html | goodbye |\n";

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

/// A card with a stored two-scenario spec. `cards.spec_put` serves any card, so the default
/// project's `feature` card is enough; the action reads only the spec.
async fn project_card_and_spec(running: &support::Running) -> String {
    project_card_with_spec(running, TWO_SCENARIOS).await
}

/// The same project-and-card fixture over an arbitrary stored feature.
async fn project_card_with_spec(running: &support::Running, feature: &str) -> String {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Gherkin card"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = created["output"]["id"]
        .as_str()
        .expect("project")
        .to_owned();
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("board")
        .to_owned();
    let (status, board_view) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board_view}");
    let list = board_view["output"]["lists"][1]["list"]["id"]
        .as_str()
        .expect("lane")
        .to_owned();
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board,
                "list_id": list,
                "name": "Gherkin card",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = card["output"]["id"].as_str().expect("card").to_owned();
    let (status, spec) = running
        .invoke(
            "cards.spec_put",
            "dev:alice",
            json!({
                "card_id": card_id,
                "story_persona": "a delivery team",
                "story_action": "the executor to run the card's own scenario",
                "story_benefit": "the job is bound to the card's spec",
                "feature": feature,
                "dor": ready_dor(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{spec}");
    card_id
}

/// @verify=bdd-exec-card-scenario — a card and a scenario key replace the pasted feature.
#[tokio::test]
async fn run_gherkin_card_mode_enqueues_the_specs_scenario() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let card = project_card_and_spec(&running).await;

    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "card_id": card,
                "scenario": "the-first-part",
                "target_url": "file:///tmp/parity.html",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.run_gherkin").await;
    let params = &payload["params"];
    assert_eq!(
        params["scenario"],
        json!("the first part"),
        "the executor matches the resolved name, not the key: {payload}"
    );
    assert!(
        params["feature"]
            .as_str()
            .unwrap_or_default()
            .contains("@verify=V1"),
        "the card's own feature is what the job carries: {payload}"
    );
    let feature = params["feature"].as_str().unwrap_or_default();
    assert!(
        feature.contains("Scenario: the first part"),
        "the selected scenario is sent as its own document: {payload}"
    );
    assert!(
        !feature.contains("the second part"),
        "the unselected scenario is not in the job: {payload}"
    );
    assert_eq!(
        params["card_id"],
        json!(card),
        "the card id binds the job to the card that asked for it: {payload}"
    );
    assert_eq!(
        payload["outputs"][0]["name"],
        json!("report.json"),
        "the run declares the report it writes: {payload}"
    );
    assert_eq!(
        payload["outputs"][0]["content_type"],
        json!("application/json")
    );
}

/// An outline is accepted by the domain validator and expanded; card mode must send the selected
/// example row as a plain scenario the executor can parse, never the `Scenario Outline` document
/// (the executor's closed grammar refuses the outline keyword by name).
#[tokio::test]
async fn run_gherkin_card_mode_expands_the_selected_outline_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let card = project_card_with_spec(&running, OUTLINE_SPEC).await;

    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "card_id": card,
                "scenario": "O1",
                "target_url": "file:///tmp/parity.html",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.run_gherkin").await;
    let params = &payload["params"];
    let feature = params["feature"].as_str().expect("the resolved feature");
    assert_eq!(
        params["scenario"],
        json!("the page has a heading [/tmp/a.html, hello]"),
        "the first example row is the resolved scenario: {payload}"
    );
    assert!(
        feature.contains("Scenario: the page has a heading [/tmp/a.html, hello]"),
        "the row is sent as a plain scenario: {payload}"
    );
    assert!(
        feature.contains("Given I open \"/tmp/a.html\""),
        "the placeholder is substituted: {payload}"
    );
    assert!(
        feature.contains("Then I expect to see \"hello\""),
        "the Then step carries the example cell: {payload}"
    );
    assert!(
        feature.contains("@verify=O1"),
        "the citation survives for a reader: {payload}"
    );
    assert!(
        !feature.contains("Scenario Outline") && !feature.contains("<path>"),
        "the executor never sees the outline document: {payload}"
    );
    assert!(
        !feature.contains("/tmp/b.html") && !feature.contains("goodbye"),
        "only the selected row is in the job: {payload}"
    );
}

/// A spec row written before the validator refused a `Background` cannot run in card mode: the
/// stored feature is re-validated when the card is read, the refusal is typed, and no job is
/// enqueued — the background steps can never be silently dropped.
///
/// @verify=spec-legacy-card-mode — card mode answers the stored row's typed 409, not a 422.
#[tokio::test]
async fn run_gherkin_card_mode_refuses_a_stored_rule_background_spec() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let card = project_card_and_spec(&running).await;

    // Replace the stored feature with a Rule-scoped Background document, as a row written
    // before the validator refused it (`cards.spec_put` now refuses to write one).
    let legacy = "Feature: a rule background\n  Rule: a rule\n    Background:\n      Given a shared precondition\n    @verify=P2-rb\n    Scenario: one scenario\n      Given a card\n      When the spec is written\n      Then one row exists\n";
    sqlx::query(
        "UPDATE work_package_spec SET feature = $1
          WHERE tenant_id = $2 AND card_id = $3::uuid",
    )
    .bind(legacy)
    .bind(seeded.tenant_id)
    .bind(&card)
    .execute(&pg.super_pool)
    .await
    .expect("the legacy spec row");

    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "card_id": card,
                "scenario": "the-first-part",
                "target_url": "file:///tmp/parity.html",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"],
        json!("work_package_spec_unsupported"),
        "{body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("Background"),
        "the refusal names the Background: {body}"
    );
    assert!(
        body["detail"].as_str().unwrap_or_default().contains(&card),
        "the refusal names the card: {body}"
    );
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'media.run_gherkin'")
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    assert_eq!(jobs, 0, "a refused card mode enqueues nothing");
}

/// @verify=bdd-exec-unknown-key — a key the card does not declare is refused before any job.
#[tokio::test]
async fn run_gherkin_card_mode_refuses_an_unknown_scenario_before_enqueue() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let card = project_card_and_spec(&running).await;

    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "card_id": card,
                "scenario": "not-a-scenario",
                "target_url": "file:///tmp/parity.html",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"],
        json!("work_package_scenario_unknown"),
        "{body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("neither a scenario key"),
        "{body}"
    );

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'media.run_gherkin'")
        .fetch_one(&mut *tx)
        .await
        .expect("count jobs");
    tx.commit().await.expect("commit");
    assert_eq!(jobs, 0, "a refused citation opens no browser session");
}

/// @verify=DF-U5.3 — a featured Background login, one shared context per feature and the
/// select/upload/set_viewport/wait_for keywords reach the executor, with session and login sealed
/// into job secrets rather than left in the payload.
#[tokio::test]
async fn gherkin_session_reuse_and_step_keywords() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;

    let feature = concat!(
        "Feature: session reuse\n",
        "\n",
        "  Background:\n",
        "    Given I open \"file:///tmp/login.html\"\n",
        "    When I type \"alice\" into \"#user\"\n",
        "    And I click \"#submit\"\n",
        "\n",
        "  Scenario: choose and upload\n",
        "    Given I open \"file:///tmp/app.html\"\n",
        "    When I select \"north\" from \"#region\"\n",
        "    And I upload \"/tmp/report.txt\" into \"label=\"Upload\"\"\n",
        "    And I set the viewport to 1280 x 720\n",
        "    And I wait for \"text=\"Ready\"\" within 5000 ms\n",
        "    Then I expect to see \"Uploaded\"\n",
        "\n",
        "  Scenario: reuse the session\n",
        "    Given I open \"file:///tmp/app.html\"\n",
        "    Then I expect to see \"Signed in\"\n",
    );

    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "feature": feature,
                "target_url": "file:///tmp/app.html",
                "allow_network": true,
                "session": {
                    "cookies": [{
                        "name": "sid",
                        "value": "cookie-secret",
                        "domain": "example.test",
                        "path": "/"
                    }],
                    "origins": []
                },
                "login": {
                    "url": "https://example.test/login",
                    "username": "alice",
                    "password": "password-secret",
                    "username_selector": "#user",
                    "password_selector": "#pass",
                    "submit_selector": "#submit",
                    "success_selector": "#home"
                },
                "viewport": {"width": 1280, "height": 720},
                "video": true,
                "marks": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let payload = latest_payload(&pg, seeded.tenant, "media.run_gherkin").await;
    let params = &payload["params"];
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "the executor receives the work-directory session path: {payload}"
    );
    assert_eq!(
        params["login"],
        json!("inputs/login.json"),
        "the executor receives the work-directory login path: {payload}"
    );
    let session_secret = params["session_secret"]
        .as_str()
        .expect("the session is sealed under a generated secret name");
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the login is sealed under a generated secret name");
    assert!(session_secret.starts_with("media.session."), "{payload}");
    assert!(login_secret.starts_with("media.login."), "{payload}");
    let rendered = payload.to_string();
    assert!(
        !rendered.contains("cookie-secret"),
        "the cookie never enters the job payload: {rendered}"
    );
    assert!(
        !rendered.contains("password-secret"),
        "the password never enters the job payload: {rendered}"
    );
    assert_eq!(params["viewport"]["width"], json!(1280), "{payload}");
    assert_eq!(params["viewport"]["height"], json!(720), "{payload}");
    assert_eq!(params["marks"], json!(true), "{payload}");
    assert_eq!(params["video"], json!(true), "{payload}");
    let feature = params["feature"].as_str().expect("the feature text");
    assert!(feature.contains("Background:"), "{payload}");
    for keyword in [
        "I select",
        "I upload",
        "I set the viewport to",
        "I wait for",
    ] {
        assert!(feature.contains(keyword), "{keyword}: {payload}");
    }
}

/// @verify=DF-U7.2 — a `wait_until` at a future instant enqueues the job held until that instant
/// (`job.run_after`), and malformed, past or out-of-range waits are refused with a field-scoped
/// code and no job.
#[tokio::test]
async fn wait_until_sets_run_after_for_the_window() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;

    let wait_at = chrono::Utc::now() + chrono::Duration::seconds(120);
    let wait_text = wait_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let expected = chrono::DateTime::parse_from_rfc3339(&wait_text)
        .expect("the test timestamp is RFC 3339")
        .with_timezone(&chrono::Utc);

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>scheduled recording</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "part_id": "wait001",
                "wait_until": wait_text,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (run_after, payload): (chrono::DateTime<chrono::Utc>, Value) = sqlx::query_as(
        "SELECT run_after, payload FROM job WHERE kind = 'media.record_browser' \
         ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&mut *tx)
    .await
    .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    assert_eq!(
        run_after, expected,
        "the stored job row holds run_after at the wait_until instant"
    );
    assert!(
        payload["params"].get("wait_until").is_none(),
        "wait_until is consumed by the action and never reaches the executor: {payload}"
    );

    // run_gherkin carries the same scheduling field.
    let gherkin_wait = chrono::Utc::now() + chrono::Duration::seconds(180);
    let gherkin_text = gherkin_wait.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let gherkin_expected = chrono::DateTime::parse_from_rfc3339(&gherkin_text)
        .expect("the gherkin timestamp is RFC 3339")
        .with_timezone(&chrono::Utc);
    let (status, body) = running
        .invoke(
            "media.run_gherkin",
            "dev:alice",
            json!({
                "feature": "Feature: scheduled\n\n  Scenario: hold\n    Given I open \"file:///tmp/scheduled.html\"\n",
                "target_url": "file:///tmp/scheduled.html",
                "wait_until": gherkin_text,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (gherkin_run_after,): (chrono::DateTime<chrono::Utc>,) = sqlx::query_as(
        "SELECT run_after FROM job WHERE kind = 'media.run_gherkin' ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&mut *tx)
    .await
    .expect("the run_gherkin action enqueued a job");
    tx.commit().await.expect("commit");
    assert_eq!(gherkin_run_after, gherkin_expected);

    // Invalid, past and out-of-range waits are refused by field, and create no job.
    let past = (chrono::Utc::now() - chrono::Duration::seconds(60))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    for bad in [
        "not-a-timestamp".to_string(),
        past,
        "2999-01-01T00:00:00Z".to_string(),
    ] {
        let (status, body) = running
            .invoke(
                "media.record_browser",
                "dev:alice",
                json!({
                    "html": "<p>refused</p>",
                    "duration_ms": 1000,
                    "width": 320,
                    "height": 240,
                    "wait_until": bad.clone(),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{bad}: {body}");
        assert_eq!(
            body["errors"][0]["field"],
            json!("wait_until"),
            "{bad}: {body}"
        );
        assert_eq!(
            body["errors"][0]["code"],
            json!("invalid_value"),
            "{bad}: {body}"
        );
    }
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'media.record_browser'")
            .fetch_one(&mut *tx)
            .await
            .expect("count the recorded jobs");
    tx.commit().await.expect("commit");
    assert_eq!(
        count, 1,
        "the refused waits enqueued nothing; only the scheduled recording exists"
    );
}

/// DI-5.3 — `wait_until` schedules the job inside the requested window under a mocked clock:
/// against an injected `now` the parser accepts exactly `(now, now + 7 days]` and refuses a
/// malformed, past or out-of-range timestamp by field, and the action stores the requested
/// instant as the job's `run_after` — the scheduler holds the job while the clock is before the
/// window and starts it once the clock reaches it.
// @verify=DI-5.3
#[tokio::test]
async fn wait_until_mocked_clock_holds_and_starts_in_window() {
    use chrono::{DateTime, Duration, SecondsFormat, Utc};

    // ── mocked clock: the pure parser boundary ─────────────────────────────────────────────
    let mock_now = DateTime::parse_from_rfc3339("2026-12-15T12:00:00Z")
        .expect("the mock clock instant is RFC 3339")
        .with_timezone(&Utc);
    assert_eq!(
        conveyor_actions::media::parse_wait_until_at(None, mock_now)
            .expect("no wait_until requests no schedule"),
        None
    );
    let wait_at = mock_now + Duration::minutes(15);
    let wait_text = wait_at.to_rfc3339_opts(SecondsFormat::Secs, true);
    assert_eq!(
        conveyor_actions::media::parse_wait_until_at(Some(wait_text.as_str()), mock_now)
            .expect("a timestamp inside the window is accepted"),
        Some(wait_at)
    );
    let padded = format!("  {wait_text}  ");
    assert_eq!(
        conveyor_actions::media::parse_wait_until_at(Some(padded.as_str()), mock_now)
            .expect("surrounding whitespace is trimmed"),
        Some(wait_at)
    );
    let max_ahead =
        mock_now + Duration::seconds(conveyor_actions::media::WAIT_UNTIL_MAX_AHEAD_SECS);
    let max_text = max_ahead.to_rfc3339_opts(SecondsFormat::Secs, true);
    assert_eq!(
        conveyor_actions::media::parse_wait_until_at(Some(max_text.as_str()), mock_now)
            .expect("the 7-day bound is inclusive"),
        Some(max_ahead)
    );
    for (raw, detail) in [
        (
            "not-a-timestamp".to_string(),
            "must be an RFC 3339 timestamp",
        ),
        (
            mock_now.to_rfc3339_opts(SecondsFormat::Secs, true),
            "must be in the future",
        ),
        (
            (mock_now - Duration::seconds(1)).to_rfc3339_opts(SecondsFormat::Secs, true),
            "must be in the future",
        ),
        (
            (max_ahead + Duration::seconds(1)).to_rfc3339_opts(SecondsFormat::Secs, true),
            "must be at most 7 days ahead",
        ),
    ] {
        let error = conveyor_actions::media::parse_wait_until_at(Some(raw.as_str()), mock_now)
            .expect_err("the out-of-window timestamp is refused");
        assert_eq!(error.status, 422, "{raw}: {}", error.detail);
        assert_eq!(error.errors.len(), 1, "{raw}: {:?}", error.errors);
        assert_eq!(error.errors[0].field, "wait_until", "{raw}");
        assert_eq!(error.errors[0].code, "invalid_value", "{raw}");
        assert!(
            error.errors[0].detail.contains(detail),
            "{raw}: {:?}",
            error.errors
        );
    }

    // ── the action enqueues the job with the requested `run_after` ─────────────────────────
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;

    let requested_text =
        (Utc::now() + Duration::seconds(5)).to_rfc3339_opts(SecondsFormat::Millis, true);
    let requested = DateTime::parse_from_rfc3339(&requested_text)
        .expect("the requested instant is RFC 3339")
        .with_timezone(&Utc);
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>scheduled under a mocked clock</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "part_id": "waitdi53",
                "wait_until": requested_text,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let job_id: uuid::Uuid = body["output"]["job_id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("the action returned the scheduled job id");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (run_after, payload): (chrono::DateTime<chrono::Utc>, Value) =
        sqlx::query_as("SELECT run_after, payload FROM job WHERE id = $1")
            .bind(job_id)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued the scheduled job");
    tx.commit().await.expect("commit");
    assert_eq!(
        run_after, requested,
        "the stored job holds the requested run_after instant"
    );
    assert!(
        payload["params"].get("wait_until").is_none(),
        "wait_until is consumed by the action and never reaches the executor: {payload}"
    );

    // Before the window opens the scheduler refuses to start the job.
    let early = conveyor_store::jobs::claim_with(
        &pg.runtime,
        seeded.tenant,
        60,
        Some(&["media.record_browser"]),
    )
    .await
    .expect("claim before the window");
    assert!(
        early.is_none(),
        "run_after in the future holds the job until the window opens: {:?}",
        early.map(|job| job.id)
    );

    // Once the clock reaches the requested instant the scheduler starts it inside the window.
    let remaining = (requested - Utc::now()).to_std().unwrap_or_default();
    tokio::time::sleep(remaining + std::time::Duration::from_millis(100)).await;
    let claimed = conveyor_store::jobs::claim_with(
        &pg.runtime,
        seeded.tenant,
        60,
        Some(&["media.record_browser"]),
    )
    .await
    .expect("claim after the window")
    .expect("the scheduler starts the job once the requested window opens");
    assert_eq!(claimed.id, job_id, "the scheduled job is the one claimed");
    assert_eq!(claimed.status, "running", "the claim starts the job");
    assert_eq!(
        claimed.run_after, requested,
        "the claim keeps the requested run_after instant"
    );
    assert!(
        claimed.updated_at >= requested,
        "the job never starts before its run_after: {} < {requested}",
        claimed.updated_at
    );
    assert!(
        claimed.updated_at - requested <= Duration::seconds(10),
        "the job starts promptly inside the requested window: {} vs {requested}",
        claimed.updated_at
    );
}

/// The recording action declares the container it will write (`webm`/`gif`
/// included) and the legacy screen-step png/clip artefacts matching `browser/record.rs`.
#[tokio::test]
async fn record_browser_declares_its_container_and_screen_step_outputs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>screen clips</p>",
                "part_id": "screen001",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "output_format": "webm",
                "record_clips": true,
                "steps": [
                    {"capture_id": "before"},
                    {"action": "wait", "capture_id": "after", "settle_ms": 10}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let outputs: Vec<(String, String)> = payload["outputs"]
        .as_array()
        .expect("the payload declares an output set")
        .iter()
        .map(|output| {
            (
                output["name"].as_str().expect("output name").to_owned(),
                output["content_type"]
                    .as_str()
                    .expect("output content type")
                    .to_owned(),
            )
        })
        .collect();
    assert_eq!(
        outputs,
        vec![
            ("screen001.webm".to_owned(), "video/webm".to_owned()),
            ("before.png".to_owned(), "image/png".to_owned()),
            ("before.mp4".to_owned(), "video/mp4".to_owned()),
            ("after.png".to_owned(), "image/png".to_owned()),
            ("after.mp4".to_owned(), "video/mp4".to_owned()),
        ],
        "{payload}"
    );
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload).expect("the dispatcher reads this payload");
    assert_eq!(envelope.outputs.len(), 5);
}

/// @verify=DF-U1.3 — an unknown recording step kind (or an unknown field on a known kind) is
/// refused with a field-scoped code before any input is sealed or a job enqueued.
#[test]
fn an_unknown_record_step_kind_is_refused() {
    use conveyor_actions::media::RecordBrowserIn;

    // Validation runs in `params()` before the action seals any input or enqueues a job, so a
    // refusal here never creates a `media.record_browser` row.
    let input: RecordBrowserIn = serde_json::from_value(json!({
        "html": "<p>a page</p>",
        "duration_ms": 1000,
        "width": 1280,
        "height": 720,
        "steps": [
            {"kind": "click", "selector": "#first"},
            {"kind": "teleport", "selector": "#nowhere"},
        ],
    }))
    .expect("the outer input shape deserializes");
    let error = input.params().expect_err("an unknown step kind is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert!(
        error.errors.iter().any(|field| {
            field.field == "steps.1.kind"
                && field.code == "invalid_value"
                && field.detail.contains("teleport")
        }),
        "the refusal is field-scoped to steps.1.kind: {:?}",
        error.errors
    );

    // A known kind with an unknown field is refused with that field's path too.
    let input: RecordBrowserIn = serde_json::from_value(json!({
        "html": "<p>a page</p>",
        "duration_ms": 1000,
        "width": 1280,
        "height": 720,
        "steps": [{"kind": "click", "selector": "#first", "teleport": true}],
    }))
    .expect("the outer input shape deserializes");
    let error = input
        .params()
        .expect_err("an unknown step field is refused");
    assert!(
        error
            .errors
            .iter()
            .any(|field| field.field == "steps.0.teleport"),
        "{:?}",
        error.errors
    );
}
