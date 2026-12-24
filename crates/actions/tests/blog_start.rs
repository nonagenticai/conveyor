//! B02 (#1714): starting a commissioned row.
//!
//! The four scenarios are [`claimed_signal_blocks`], [`replay_returns_same_ids`],
//! [`brief_document_attached`] and [`needs_split_without_run`]; each carries its own `@verify`
//! tag on the test function. The GitHub/path reads are faked by a local listener supplied through
//! `IntegrationSources`; the project, card, brief document and run are real DB rows.

use crate::support;

use crate::blog_claim;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const ROW: &str = "B-042";
const SLUG: &str = "rework-is-the-only-measure-that-matters";
const OTHER_ROW: &str = "B-043";
const OTHER_SLUG: &str = "what-we-do-not-know-about-scale";
/// The fake transport's default `main` commit SHA (40 hex).
const DEFAULT_PINNED_SHA: &str = "1111111111111111111111111111111111111111";
struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
}

/// A tenant, optionally with the catalogue (card/board vocabulary) and the blog processes.
async fn fixture(catalogue: bool, processes: bool) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    if catalogue {
        store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
            .await
            .expect("the catalogue seed");
    }
    if processes {
        store::process_seed::apply_all(&pg.owner, seeded.tenant)
            .await
            .expect("the blog_article processes publish");
    }
    let stub = blog_claim::BlogStub::start().await;
    stub.set_taxonomy(TAXONOMY);
    Fixture { pg, seeded, stub }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(fixture: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        request(fixture.seeded.user_id, action, input),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

async fn count(fixture: &Fixture, table: &str) -> i64 {
    let sql = match table {
        "project" => "SELECT count(*) FROM project WHERE tenant_id = $1",
        "card" => "SELECT count(*) FROM card WHERE tenant_id = $1",
        "run" => "SELECT count(*) FROM run WHERE tenant_id = $1",
        other => panic!("unknown count table {other}"),
    };
    sqlx::query_scalar(sql)
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count")
}

/// A one-row register (the common case).
fn register_one_row(stub: &blog_claim::BlogStub) {
    stub.set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
        ROW,
        SLUG,
        "research",
        "`goldratt-goal`",
        "RQ-1",
        "open",
    )]));
}

fn start_brief() -> Value {
    json!({
        "claim": "Rework, not utilisation, predicts the week a card takes.",
        "rqs": ["RQ-1:context"],
        "sources": ["goldratt-goal"],
        "audience": "leader",
        "word_target": 1500
    })
}

fn start_input() -> Value {
    json!({
        "backlog_row": ROW,
        "slug": SLUG,
        "series": "research",
        "brief": start_brief(),
        "claim_batches": 1
    })
}

/// The pinned taxonomy a brief's `audience` and `word_target` are validated against. `research`
/// carries the band 1000–1800, so 5000 is out of band; `leader` is a taxonomy audience id.
const TAXONOMY: &str = r#"{
  "beats": {
    "order": ["claim", "classical", "transfer", "mechanism", "evidence", "frontier", "action"],
    "labels": {
      "claim": "The claim",
      "classical": "What the classical account says",
      "transfer": "What transfers, and what does not",
      "mechanism": "What conveyor actually does",
      "evidence": "The evidence",
      "frontier": "What is still unproven",
      "action": "What you can do next"
    }
  },
  "series": {"research": {"words": [1000, 1800]}},
  "audience": {"leader": {}, "consultant": {}, "technical": {}},
  "evidence": {"hypothesis": {}, "demonstrated": {}, "measured": {}},
  "stance": {"supports": {}, "complicates": {}, "refutes": {}, "context": {}},
  "relevance": {"primary": {}, "secondary": {}, "context": {}},
  "topics": {"throughput": {}}
}"#;

/// @verify=B02.3 — each signal tested in isolation refuses the check, an unreadable signal makes
/// the verdict `unknown`, and the start writes no project, card or run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claimed_signal_blocks() {
    let fixture = fixture(false, false).await;
    register_one_row(&fixture.stub);

    // branches
    fixture
        .stub
        .clear_artefacts()
        .branch(format!("publish/{SLUG}"));
    let check = call(
        &fixture,
        "blog.commission_check",
        json!({"backlog_row": ROW, "slug": SLUG}),
    )
    .await
    .expect("the check runs");
    assert_eq!(output(&check)["verdict"], "claimed", "{}", check.body);
    assert_eq!(
        output(&check)["signals"]["branches"]["state"],
        "matched",
        "{}",
        check.body
    );

    // open pull requests
    fixture
        .stub
        .clear_artefacts()
        .open_pull(7, format!("Draft: {SLUG}"), "publish/article", None);
    let check = call(
        &fixture,
        "blog.commission_check",
        json!({"backlog_row": ROW, "slug": SLUG}),
    )
    .await
    .expect("the check runs");
    assert_eq!(output(&check)["verdict"], "claimed", "{}", check.body);
    assert_eq!(
        output(&check)["signals"]["prs"]["state"],
        "matched",
        "{}",
        check.body
    );

    // commits
    fixture
        .stub
        .clear_artefacts()
        .commit("c0ffee1234567890", format!("draft {SLUG} article"));
    let check = call(
        &fixture,
        "blog.commission_check",
        json!({"backlog_row": ROW, "slug": SLUG}),
    )
    .await
    .expect("the check runs");
    assert_eq!(output(&check)["verdict"], "claimed", "{}", check.body);
    assert_eq!(
        output(&check)["signals"]["commits"]["state"],
        "matched",
        "{}",
        check.body
    );

    // article paths
    fixture
        .stub
        .clear_artefacts()
        .path(format!("blog/{SLUG}.html"));
    let check = call(
        &fixture,
        "blog.commission_check",
        json!({"backlog_row": ROW, "slug": SLUG}),
    )
    .await
    .expect("the check runs");
    assert_eq!(output(&check)["verdict"], "claimed", "{}", check.body);
    assert_eq!(
        output(&check)["signals"]["paths"]["state"],
        "matched",
        "{}",
        check.body
    );

    let refused = call(&fixture, "blog.start", start_input())
        .await
        .expect_err("a claimed artefact refuses the start");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "blog.claimed", "{refused:?}");
    assert!(
        refused.detail.contains("paths"),
        "the refusal names the signal that matched: {refused:?}"
    );
    assert_eq!(count(&fixture, "card").await, 0, "no card is created");

    // A signal the transport cannot read is `unknown`, never `unclaimed`; a first start writes
    // nothing.
    fixture.stub.clear_artefacts().fail("branches");
    let unknown = call(&fixture, "blog.start", start_input())
        .await
        .expect_err("an unreadable signal refuses closed");
    assert_eq!(unknown.status, 422, "{unknown:?}");
    assert_eq!(unknown.code, "blog.unknown", "{unknown:?}");
    assert_eq!(count(&fixture, "project").await, 0);
    assert_eq!(count(&fixture, "card").await, 0);
    assert_eq!(count(&fixture, "run").await, 0);
}

/// @verify=B02.4 — starting twice starts once. The replay is answered before the claim signals,
/// so the article branch/PR existing (the intended next step) does not turn the replay into a
/// refusal; and a different advisory `project_key` does not move the binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_returns_same_ids() {
    let fixture = fixture(true, true).await;
    register_one_row(&fixture.stub);

    let first = call(&fixture, "blog.start", start_input())
        .await
        .expect("the first start");
    assert_eq!(first.status, 201, "{}", first.body);
    let first = output(&first).clone();

    // The article branch exists now — the intended next step. A replay must still return the
    // commissioned ids, not a `blog.claimed` refusal.
    fixture.stub.branch(format!("publish/{SLUG}"));
    let second = call(&fixture, "blog.start", start_input())
        .await
        .expect("the replay is answered before the claim signals");
    assert_eq!(second.status, 200, "{}", second.body);
    let second = output(&second);
    assert_eq!(second["outcome"], "replayed", "{second}");
    for field in ["project_id", "card_id", "run_id", "brief_document_id"] {
        assert_eq!(first[field], second[field], "the same {field} is returned");
    }

    // A different advisory key cannot move the binding: identity is (tenant, row, slug).
    let third = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "project_key": "A-DIFFERENT-KEY",
            "claim_batches": 1
        }),
    )
    .await
    .expect("a different project_key still replays");
    assert_eq!(third.status, 200, "{}", third.body);
    let third = output(&third);
    assert_eq!(third["outcome"], "replayed", "{third}");
    for field in ["project_id", "card_id", "run_id", "brief_document_id"] {
        assert_eq!(first[field], third[field], "the same {field} is returned");
    }

    assert_eq!(count(&fixture, "project").await, 1);
    assert_eq!(count(&fixture, "card").await, 1);
    assert_eq!(count(&fixture, "run").await, 1);

    let lane: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(Uuid::parse_str(first["card_id"].as_str().expect("card id")).expect("uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the card's lane");
    assert_eq!(
        first["lanes"]["DOING"],
        lane.to_string(),
        "the card stays in DOING"
    );
}

/// @verify=B02.5 — the brief document carries all nine fields plus `claim_batches`, `audience`
/// and `word_target`, an out-of-band `word_target` is refused, and the started run's inputs
/// address the brief document's id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brief_document_attached() {
    let fixture = fixture(true, true).await;
    register_one_row(&fixture.stub);
    fixture.stub.set_taxonomy(TAXONOMY);

    // A word target outside the row's series band is refused before any project, card or run
    // is written (the research band is 1000–1800, and 5000 is far above it).
    let out_of_band = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "claim_batches": 2,
            "brief": {
                "claim": "Rework, not utilisation, predicts the week a card takes.",
                "rqs": ["RQ-1:supports", "RQ-3:context"],
                "sources": ["goldratt-goal"],
                "artefacts": ["metric:rework_rate", "conveyor/pull/42"],
                "dependency": "the first ledger reading",
                "why_now": "the first reading is now available",
                "audience": "leader",
                "word_target": 5000
            }
        }),
    )
    .await
    .expect_err("an out-of-band word_target is refused");
    assert_eq!(out_of_band.status, 422, "{out_of_band:?}");
    assert!(
        out_of_band.errors.iter().any(|error| {
            error.field == "brief.word_target" && error.code == "word_target_out_of_band"
        }),
        "the refusal names the out-of-band word target: {out_of_band:?}"
    );
    assert_eq!(
        count(&fixture, "card").await,
        0,
        "the refusal writes no card"
    );
    assert_eq!(count(&fixture, "run").await, 0, "the refusal writes no run");

    // An audience outside the pinned taxonomy is refused the same way: 422, no card, no run.
    let unknown_audience = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "claim_batches": 2,
            "brief": {
                "claim": "Rework, not utilisation, predicts the week a card takes.",
                "rqs": ["RQ-1:supports", "RQ-3:context"],
                "sources": ["goldratt-goal"],
                "artefacts": ["metric:rework_rate", "conveyor/pull/42"],
                "dependency": "the first ledger reading",
                "why_now": "the first reading is now available",
                "audience": "executive",
                "word_target": 1500
            }
        }),
    )
    .await
    .expect_err("an audience outside the taxonomy is refused");
    assert_eq!(unknown_audience.status, 422, "{unknown_audience:?}");
    assert!(
        unknown_audience.errors.iter().any(|error| {
            error.field == "brief.audience" && error.code == "vocab_unknown_audience"
        }),
        "the refusal names the unknown audience: {unknown_audience:?}"
    );
    assert_eq!(
        count(&fixture, "card").await,
        0,
        "the refusal writes no card"
    );
    assert_eq!(count(&fixture, "run").await, 0, "the refusal writes no run");

    let started = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "claim_batches": 2,
            "brief": {
                "claim": "Rework, not utilisation, predicts the week a card takes.",
                "rqs": ["RQ-1:supports", "RQ-3:context"],
                "sources": ["goldratt-goal"],
                "artefacts": ["metric:rework_rate", "conveyor/pull/42"],
                "dependency": "the first ledger reading",
                "why_now": "the first reading is now available",
                "audience": "leader",
                "word_target": 1500
            }
        }),
    )
    .await
    .expect("the row starts");
    assert_eq!(started.status, 201, "{}", started.body);
    let started = output(&started).clone();

    let (card_id, meta, body): (Uuid, Value, String) = sqlx::query_as(
        "SELECT card_id, meta, body FROM document
          WHERE tenant_id = $1 AND meta ->> 'type' = 'blog.brief'",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the brief document");
    assert_eq!(
        card_id.to_string(),
        started["card_id"],
        "attached to the card"
    );
    let brief = &meta["brief"];
    for field in [
        "row",
        "slug",
        "series",
        "claim",
        "rqs",
        "sources",
        "artefacts",
        "dependency",
        "why_now",
        "claim_batches",
        "audience",
        "word_target",
    ] {
        assert!(
            !brief[field].is_null(),
            "the brief carries {field}: {brief}"
        );
    }
    assert_eq!(brief["row"], ROW);
    assert_eq!(brief["slug"], SLUG);
    assert_eq!(brief["series"], "research");
    assert_eq!(
        brief["claim"],
        "Rework, not utilisation, predicts the week a card takes."
    );
    assert_eq!(brief["claim_batches"], 2);
    // The fields B05's Commission authors from round-trip through the stored brief.
    assert_eq!(brief["audience"], "leader");
    assert_eq!(brief["word_target"], 1500);
    let decoded: Value = serde_json::from_str(&body).expect("the body is the brief JSON");
    assert_eq!(&decoded, brief, "the stored body is the brief");

    let run_id = Uuid::parse_str(started["run_id"].as_str().expect("run id")).expect("uuid");
    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the run's inputs");
    assert_eq!(
        inputs["brief_document_id"], started["brief_document_id"],
        "the workflow's first node addresses the document id: {inputs}"
    );
    // #2574: the article process addresses the brief fields through its run inputs.
    assert_eq!(inputs["backlog_row"], json!(ROW), "{inputs}");
    assert_eq!(inputs["slug"], json!(SLUG), "{inputs}");
    assert_eq!(inputs["series"], json!("research"), "{inputs}");
    assert_eq!(
        inputs["claim"],
        json!("Rework, not utilisation, predicts the week a card takes."),
        "{inputs}"
    );
    assert_eq!(
        inputs["rqs"],
        json!(["RQ-1:supports", "RQ-3:context"]),
        "{inputs}"
    );
    assert_eq!(
        inputs["rqs_text"],
        json!("RQ-1:supports, RQ-3:context"),
        "{inputs}"
    );
    assert_eq!(inputs["sources"], json!(["goldratt-goal"]), "{inputs}");
    assert_eq!(
        inputs["artefacts"],
        json!(["metric:rework_rate", "conveyor/pull/42"]),
        "{inputs}"
    );
    assert_eq!(inputs["audience"], json!("leader"), "{inputs}");
    assert_eq!(inputs["word_target"], json!(1500), "{inputs}");
    assert_eq!(inputs["claim_batches"], json!(2), "{inputs}");
    assert_eq!(
        inputs["source_ref"],
        json!(DEFAULT_PINNED_SHA),
        "blog.start resolves the default main ref to its 40-hex commit and freezes the SHA: {inputs}"
    );
    assert!(
        inputs["published"]
            .as_str()
            .is_some_and(|date| date.len() == 10 && date.chars().nth(4) == Some('-')),
        "the commission freezes a YYYY-MM-DD published date: {inputs}"
    );
    assert_eq!(
        inputs["limits"]["cost_budget_usd"],
        json!(10.0),
        "the default spend ceiling travels with the article process: {inputs}"
    );
}

/// @verify=B02.6 — a row outside the fixed shape, or with more than eight claim
/// batches, moves to NEEDS-SPLIT and starts no run (R07 raised the cap from three to eight). The
/// R07.5 scenario's dedicated test is `crates/actions/tests/blog_evidence.rs::claim_cap_split`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn needs_split_without_run() {
    let fixture = fixture(true, false).await;
    fixture.stub.set_backlog(blog_claim::backlog(&[
        blog_claim::backlog_row(ROW, SLUG, "research", "`goldratt-goal`", "RQ-1", "open"),
        blog_claim::backlog_row(OTHER_ROW, OTHER_SLUG, "research", "—", "RQ-6", "open"),
    ]));

    let too_many_batches = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "brief": start_brief(),
            "claim_batches": 9
        }),
    )
    .await
    .expect("a split is a committed outcome, not a rollback");
    assert_eq!(too_many_batches.status, 422, "{}", too_many_batches.body);
    let split = output(&too_many_batches);
    assert_eq!(split["outcome"], "needs_split", "{split}");
    assert!(split["run_id"].is_null(), "no run id: {split}");
    assert!(
        split["needs_split_reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("claim_batches")),
        "{split}"
    );

    let wrong_shape = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": OTHER_ROW,
            "slug": OTHER_SLUG,
            "series": "research",
            "brief": start_brief(),
            "shape": "two_beat",
            "claim_batches": 1
        }),
    )
    .await
    .expect("the shape split is a committed outcome");
    assert_eq!(wrong_shape.status, 422, "{}", wrong_shape.body);
    assert!(
        output(&wrong_shape)["needs_split_reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("seven-beat")),
        "{}",
        wrong_shape.body
    );

    assert_eq!(count(&fixture, "run").await, 0, "no run is created");
    assert_eq!(count(&fixture, "card").await, 2);

    // Each project has its own board, so each card is compared with ITS call's lane id.
    for (row, outcome) in [(ROW, &too_many_batches), (OTHER_ROW, &wrong_shape)] {
        let (list_id, meta): (Uuid, Value) = sqlx::query_as(
            "SELECT list_id, meta FROM card
              WHERE tenant_id = $1 AND meta ->> 'blog_backlog_row' = $2",
        )
        .bind(fixture.seeded.tenant_id)
        .bind(row)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("the split card");
        assert_eq!(
            list_id.to_string(),
            output(outcome)["lanes"]["NEEDS-SPLIT"],
            "the {row} card sits in its board's NEEDS-SPLIT lane"
        );
        assert_eq!(meta["blog_lane"], "NEEDS-SPLIT", "{meta}");
        assert!(
            meta["needs_split_reason"]
                .as_str()
                .is_some_and(|reason| !reason.is_empty()),
            "the card records the reason: {meta}"
        );
    }
}

/// P4.8: `blog.start` resolves a named ref to a 40-hex commit SHA at commission time and freezes
/// that SHA in the run inputs; an unresolvable ref is a typed refusal before any row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_ref_is_pinned_to_a_commit() {
    let branch = "release-2026";
    let pinned = "abcdef0123456789abcdef0123456789abcdef01";
    let ok_fixture = fixture(true, true).await;
    register_one_row(&ok_fixture.stub);
    ok_fixture.stub.set_ref(branch, pinned);

    let started = call(
        &ok_fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "brief": start_brief(),
            "claim_batches": 1,
            "source_ref": branch
        }),
    )
    .await
    .expect("a resolvable branch commissions");
    assert_eq!(started.status, 201, "{}", started.body);
    let run_id =
        Uuid::parse_str(output(&started)["run_id"].as_str().expect("run id")).expect("run uuid");
    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(ok_fixture.seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&ok_fixture.pg.super_pool)
            .await
            .expect("the run's inputs");
    assert_eq!(
        inputs["source_ref"],
        json!(pinned),
        "the branch ref is resolved and the frozen input is the commit SHA: {inputs}"
    );
    assert_eq!(
        inputs["source_ref"].as_str().map(str::len),
        Some(40),
        "the frozen source_ref is a full commit SHA: {inputs}"
    );

    // An unresolvable ref refuses typed and writes no project, card or run.
    let fresh_fixture = fixture(false, false).await;
    register_one_row(&fresh_fixture.stub);
    let refused = call(
        &fresh_fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "claim_batches": 1,
            "source_ref": "no-such-branch"
        }),
    )
    .await
    .expect_err("an unresolvable ref refuses the commission");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "source_ref_unresolved", "{refused:?}");
    assert_eq!(count(&fresh_fixture, "project").await, 0);
    assert_eq!(count(&fresh_fixture, "card").await, 0);
    assert_eq!(count(&fresh_fixture, "run").await, 0);
}

/// `@verify=SEEDPLAN.3` — the shipped `blog_article.article` seed definition passes
/// `processes.publish` plan validation: a draft forked from the seeded published version publishes
/// as version 2 with the expanded templates and declared outputs intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seed_blog_article_publishes_through_processes_publish() {
    let fixture = fixture(true, true).await;

    let created = call(
        &fixture,
        "processes.create",
        json!({
            "key": "blog_article.article",
            "title": "Blog article — seed publish validation"
        }),
    )
    .await
    .expect("the seed process forks into a draft");
    assert_eq!(created.status, 201, "{}", created.body);
    let draft_id = output(&created)["id"]
        .as_str()
        .expect("the draft id")
        .to_owned();

    let published = call(
        &fixture,
        "processes.publish",
        json!({"process_id": &draft_id}),
    )
    .await
    .expect("the seed definition passes processes.publish plan validation");
    assert_eq!(published.status, 200, "{}", published.body);
    assert_eq!(
        output(&published)["version"],
        json!(2),
        "the fork publishes as version 2: {}",
        published.body
    );

    let rows: Vec<(i32, Value, Value)> = sqlx::query_as(
        "SELECT position, input_template, outputs FROM process_step
          WHERE tenant_id = $1 AND process_id = $2 ORDER BY position",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(Uuid::parse_str(&draft_id).expect("draft uuid"))
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("the published steps");
    assert_eq!(rows.len(), 9, "all nine steps are published");
    let step = |position: i32| {
        rows.iter()
            .find(|(pos, _, _)| *pos == position)
            .unwrap_or_else(|| panic!("published process has a step {position}"))
    };
    assert_eq!(
        step(2).1["vocabulary"]["taxonomy"],
        json!("{{steps.1.output.taxonomy}}"),
        "step 2 keeps the expanded vocabulary map"
    );
    assert_eq!(
        step(2).2,
        json!([
            "child_output.manifest",
            "child_output.outline",
            "child_output.beat_slices",
            "child_output.dossier.toml",
            "child_output.dossier.document_id",
            "child_output.captures",
            "child_output.latest_evidence_date"
        ]),
        "step 2 declares its research outputs"
    );
    assert_eq!(
        step(3).2.as_array().map(|items| items.len()),
        Some(25),
        "step 3 declares all 25 contract fields"
    );
    assert_eq!(
        step(4).1["contract"]["title"],
        json!("{{steps.3.output.title}}"),
        "step 4 keeps the expanded contract map"
    );
}
