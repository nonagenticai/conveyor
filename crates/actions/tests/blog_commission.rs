//! B02 (#1714): commissioning and claim — plus the active-claim narrowing (#2986).
//!
//! Each test carries its own `@verify` tag on the test function. The GitHub/path reads are faked
//! by a local listener supplied through `IntegrationSources`; the project, card and run are real
//! DB rows.

#[path = "support/mod.rs"]
mod support;

#[path = "support/blog_claim.rs"]
mod blog_claim;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const ROW: &str = "B-042";
const SLUG: &str = "rework-is-the-only-measure-that-matters";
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

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
}

/// A tenant, and when `full` is set the catalogue and the four blog processes, so the article
/// run can really start.
async fn fixture(full: bool) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    if full {
        store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
            .await
            .expect("the catalogue seed");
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

async fn precreate_project(fixture: &Fixture, key: &str) -> Uuid {
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.seeded.tenant)
        .await
        .expect("scoped tx");
    let mut project = store::project::NewProject::new(key, "Pre-created article project");
    project.project_type_code = Some("blog_article".to_owned());
    project.owner_user_id = Some(fixture.seeded.user_id);
    let project = store::project::ensure_project_tx(&mut tx, fixture.seeded.tenant, &project)
        .await
        .expect("pre-create the project");
    tx.commit().await.expect("commit");
    project.id
}

/// @verify=B02.1 — an unclaimed row commissions: `unclaimed` with four clear signals, and one
/// project/card/run through the by-key read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unclaimed_row_starts() {
    let fixture = fixture(true).await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW,
            SLUG,
            "research",
            "`goldratt-goal`",
            "RQ-1",
            "open",
        )]));

    let check = call(
        &fixture,
        "blog.commission_check",
        json!({"backlog_row": ROW, "slug": SLUG, "source_ref": "main"}),
    )
    .await
    .expect("the check runs");
    let check = output(&check);
    assert_eq!(check["verdict"], "unclaimed", "{check}");
    assert_eq!(check["assignment_count"], 1, "{check}");
    for signal in ["branches", "prs", "commits", "paths"] {
        assert_eq!(
            check["signals"][signal]["state"], "clear",
            "all four signals are recorded: {signal} in {check}"
        );
    }

    // The project exists BEFORE the start, so the start has to resolve it through the
    // tenant-scoped by-key read rather than create a second one.
    let key = conveyor_actions::blog_start::binding_key(ROW, SLUG);
    let existing = precreate_project(&fixture, &key).await;

    let started = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "project_key": key,
            "brief": {
                "claim": "The rework on a card predicts its lead time better than a utilisation figure.",
                "rqs": ["RQ-1:supports"],
                "sources": ["goldratt-goal"],
                "artefacts": ["conveyor/pull/1", "metric:rework_rate"],
                "dependency": "the first ledger reading",
                "why_now": "the reading landed this tranche",
                "audience": "leader",
                "word_target": 1500
            },
            "claim_batches": 1
        }),
    )
    .await
    .expect("the row commissions");
    assert_eq!(started.status, 201, "{}", started.body);
    let started = output(&started);
    assert_eq!(
        started["project_id"],
        existing.to_string(),
        "the start resolved the pre-existing project by key"
    );
    assert!(started["card_id"].as_str().is_some(), "{started}");
    assert!(started["run_id"].as_str().is_some(), "{started}");

    assert_eq!(count(&fixture, "project").await, 1);
    assert_eq!(count(&fixture, "card").await, 1);
    assert_eq!(count(&fixture, "run").await, 1);

    let lane: Uuid = sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("the card's lane");
    assert_eq!(
        started["lanes"]["DOING"],
        lane.to_string(),
        "the card moved to DOING"
    );
}

/// @verify=B02.2 — a subject assigned twice is `duplicate_subject` before any claim signal, and
/// the start writes no project, card or run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_subject_refused() {
    let fixture = fixture(false).await;
    fixture.stub.set_backlog(blog_claim::backlog(&[
        blog_claim::backlog_row(ROW, SLUG, "research", "—", "RQ-1", "open"),
        blog_claim::backlog_row("B-057", SLUG, "research", "—", "RQ-6", "open"),
    ]));

    for row in [ROW, "B-057"] {
        let check = call(
            &fixture,
            "blog.commission_check",
            json!({"backlog_row": row, "slug": SLUG, "source_ref": "main"}),
        )
        .await
        .expect("the check runs");
        let check = output(&check);
        assert_eq!(check["verdict"], "duplicate_subject", "{check}");
        assert_eq!(check["assignment_count"], 2, "{check}");
        assert_eq!(
            check["signals"]["branches"]["state"], "not_read",
            "a duplicate subject reads no claim signal: {check}"
        );
    }

    let refused = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "claim_batches": 1
        }),
    )
    .await
    .expect_err("a duplicate subject is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "blog.duplicate_subject", "{refused:?}");
    assert_eq!(count(&fixture, "project").await, 0);
    assert_eq!(count(&fixture, "card").await, 0);
    assert_eq!(count(&fixture, "run").await, 0);
}

const PREP_ROW: &str = "B-023";
const PREP_SLUG: &str = "visual-management-visible-without-asking";
const PINNED_SHA: &str = "1111111111111111111111111111111111111111";

fn check_input(row: &str, slug: &str) -> Value {
    json!({"backlog_row": row, "slug": slug, "source_ref": "main"})
}

/// @verify=VCP.1 — the merged prep PR (#321 shape) and the research dossier/captures at the ref
/// do not block the open row: closed PRs, their head branches, contained commits and
/// `docs/blog/research/` paths are pre-commission evidence, not active claims.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prep_row_and_research_at_ref_is_unclaimed() {
    let fixture = fixture(false).await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            PREP_ROW,
            PREP_SLUG,
            "origins",
            "`imai-gemba-kaizen`",
            "RQ-8",
            "open",
        )]))
        .branch(format!("publish/{PREP_SLUG}"))
        .pull_with_state(
            321,
            "closed",
            format!("blog: pilot prep for {PREP_SLUG}"),
            format!("publish/{PREP_SLUG}"),
            Some("adds the row, captures and dossier"),
        )
        .commit(
            "c0ffee1234567890abcdef1234567890abcdef12",
            format!("prep {PREP_SLUG} row and captures"),
        )
        .set_compare(
            PINNED_SHA,
            "c0ffee1234567890abcdef1234567890abcdef12",
            "behind",
        )
        .path(format!("docs/blog/research/{PREP_SLUG}.toml"))
        .path(format!("docs/blog/research/{PREP_SLUG}/web/index.json"))
        .path(format!(
            "docs/blog/research/{PREP_SLUG}/web/tps-lorem-3f94779e.md"
        ));

    let check = call(
        &fixture,
        "blog.commission_check",
        check_input(PREP_ROW, PREP_SLUG),
    )
    .await
    .expect("the check runs");
    let check = output(&check);
    assert_eq!(check["verdict"], "unclaimed", "{check}");
    assert_eq!(check["assignment_count"], 1, "{check}");
    for signal in ["branches", "prs", "commits", "paths"] {
        assert_eq!(
            check["signals"][signal]["state"], "clear",
            "closed/contained/pre-commission evidence is ignored: {signal} in {check}"
        );
    }
}

/// @verify=VCP.2 — an open prep PR still blocks the row; only an open PR is an active claim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_prep_pr_blocks() {
    let fixture = fixture(false).await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            PREP_ROW,
            PREP_SLUG,
            "origins",
            "`imai-gemba-kaizen`",
            "RQ-8",
            "open",
        )]))
        .open_pull(
            321,
            format!("Prep {PREP_SLUG}"),
            "lane/pilot-b-023-row",
            None,
        );

    let check = call(
        &fixture,
        "blog.commission_check",
        check_input(PREP_ROW, PREP_SLUG),
    )
    .await
    .expect("the check runs");
    let check = output(&check);
    assert_eq!(check["verdict"], "claimed", "{check}");
    assert_eq!(check["signals"]["prs"]["state"], "matched", "{check}");
    assert!(
        check["signals"]["prs"]["matches"][0]
            .as_str()
            .is_some_and(|line| line.starts_with("#321 ")),
        "{check}"
    );
}

/// @verify=VCP.3 — a closed PR, its still-present head branch, and commits whose compare against
/// the reference is `behind` or `identical` do not block; an unrelated `blog/` path is clear.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merged_pr_and_mainline_commits_do_not_block() {
    let fixture = fixture(false).await;
    let first = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let second = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW,
            SLUG,
            "research",
            "`goldratt-goal`",
            "RQ-1",
            "open",
        )]))
        .branch(format!("publish/{SLUG}"))
        .pull_with_state(
            12,
            "closed",
            format!("draft {SLUG}"),
            format!("publish/{SLUG}"),
            None,
        )
        .commit(first, format!("draft {SLUG} article"))
        .commit(second, format!("revise {SLUG} article"))
        .set_compare(PINNED_SHA, first, "behind")
        .set_compare(PINNED_SHA, second, "identical")
        .path("blog/unrelated-article.html");

    let check = call(&fixture, "blog.commission_check", check_input(ROW, SLUG))
        .await
        .expect("the check runs");
    let check = output(&check);
    assert_eq!(check["verdict"], "unclaimed", "{check}");
    for signal in ["branches", "prs", "commits", "paths"] {
        assert_eq!(check["signals"][signal]["state"], "clear", "{check}");
    }
}

/// @verify=VCP.4 — a non-open row is not claimable, and the published append pair (same id/slug,
/// one `published` row) counts as one assignment, never `duplicate_subject`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_open_row_status_not_claimable() {
    let fixture = fixture(false).await;
    // The conveyor publish appends a `published` row for the same id/slug under ## Published.
    fixture.stub.set_backlog(blog_claim::backlog(&[
        blog_claim::backlog_row(ROW, SLUG, "research", "—", "RQ-1", "open"),
        blog_claim::backlog_row(ROW, SLUG, "research", "—", "RQ-1", "published 2026-12-15"),
    ]));

    let check = call(&fixture, "blog.commission_check", check_input(ROW, SLUG))
        .await
        .expect("the check runs");
    let check = output(&check);
    assert_eq!(
        check["verdict"], "claimed",
        "a published row is not claimable: {check}"
    );
    assert_eq!(
        check["assignment_count"], 1,
        "the publish append pair is one assignment: {check}"
    );
    assert_eq!(
        check["signals"]["branches"]["state"], "not_read",
        "the register already answered claimed: {check}"
    );

    // A claimed/drafting status is likewise not claimable.
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW,
            SLUG,
            "research",
            "—",
            "RQ-1",
            "claimed 2026-12-17 alice",
        )]));
    let check = call(&fixture, "blog.commission_check", check_input(ROW, SLUG))
        .await
        .expect("the check runs");
    assert_eq!(output(&check)["verdict"], "claimed", "{}", check.body);
}

/// @verify=GA.11 — the tenant `github.token` secret accepts the JSON App credential; the
/// backlog read mints one installation token and never calls `GET /user`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_credential_tenant_secret_reads_backlog() {
    let fixture = fixture(false).await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW, SLUG, "research", "—", "RQ-1", "open",
        )]));
    let credential = blog_claim::app_credential_json();
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.seeded.tenant)
        .await
        .expect("scoped tx");
    store::secret::create_secret_tx(
        &mut tx,
        fixture.seeded.tenant,
        "github.token",
        credential.as_bytes(),
        "tenant",
    )
    .await
    .expect("the tenant github.token secret");
    tx.commit().await.expect("commit");

    let outcome = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        request(
            fixture.seeded.user_id,
            "blog.commission_check",
            json!({"backlog_row": ROW, "slug": SLUG, "source_ref": "main"}),
        ),
        Default::default(),
        fixture.stub.sources_without_read_token(),
    )
    .await
    .expect("the check runs with the App credential");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(output(&outcome)["verdict"], "unclaimed", "{}", outcome.body);

    let calls = fixture.stub.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.method == "GET" && call.path == "/user"),
        "an App credential must never call GET /user"
    );
    let mints: Vec<_> = calls
        .iter()
        .filter(|call| {
            call.method == "POST" && call.path == "/app/installations/131797507/access_tokens"
        })
        .collect();
    assert_eq!(mints.len(), 1, "one installation token mint");
    let mint_auth = mints[0].authorization.as_deref().expect("App JWT");
    assert!(mint_auth.starts_with("Bearer eyJ"), "{mint_auth}");
    let backlog_call = calls
        .iter()
        .find(|call| call.path.ends_with("/contents/docs/blog/BACKLOG.md"))
        .expect("the backlog read");
    assert_eq!(
        backlog_call.authorization.as_deref(),
        Some("Bearer ghs_installation_token"),
        "the backlog read uses the minted installation token"
    );
}
