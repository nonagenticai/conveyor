//! @verify=B07.5 / @verify=B07.6 / @verify=B07.7 / @verify=VR.1 / @verify=VR.2 / @verify=VR.3 /
//! @verify=BVT.1 / @verify=BVT.2 / @verify=BVT.4 / @verify=BVT.5 / @verify=BVT.6 —
//! `blog.verify_retrieval` is pinned to the merge SHA, refuses an unmerged PR, treats a running
//! run as UNVERIFIED, follows the live care-bus source-scoped run route with the knowledge tenant
//! header, confirms retrieval through the public webchat session/message/citation contract, and
//! refuses an unlisted secret, non-https/private/unlisted endpoint or followed redirect.

#[path = "blog_support.rs"]
mod blog_support;
#[path = "support/mod.rs"]
mod support;

use conveyor_actions::registry;
use serde_json::{Value, json};
use uuid::Uuid;

const SLUG: &str = "lineage-article";
const PAGE_URL: &str = "https://example.test/blog/lineage-article";
const MERGE_SHA: &str = "merge-sha-M";
const HEAD_SHA: &str = "head-sha-7";
const SOURCE_ID: &str = "11111111-1111-4111-8111-111111111111";
const KNOWLEDGE_TENANT_ID: &str = "22222222-2222-4222-8222-222222222222";
const CHAT_WIDGET_KEY: &str = "wk_abcdefghijklmnopqrstuvwx";
const CHAT_ORIGIN: &str = "https://nonagentic.ai";
const QUESTION: &str = "How many pull requests does one lineage article need?";
const ARGUMENT: &str = "one branch and one pull request";
const PNG_1X1: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
];

struct Fixture {
    repository_id: Uuid,
    github: blog_support::GitHubStub,
    site: blog_support::SiteStub,
}

async fn fixture(pg: &support::Pg, seeded: &support::Seeded) -> Fixture {
    fixture_with_credential(pg, seeded, None).await
}

async fn fixture_with_credential(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_credential: Option<&[u8]>,
) -> Fixture {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "site.token",
        b"test-site-bearer",
        "tenant",
    )
    .await
    .expect("the site bearer secret");
    let credential_secret_id = match repository_credential {
        Some(bytes) => Some(
            conveyor_store::secret::create_secret_tx(
                &mut tx,
                seeded.tenant,
                "github.read",
                bytes,
                "tenant",
            )
            .await
            .expect("the repository credential secret")
            .id,
        ),
        None => None,
    };
    let repository = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id,
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");

    let github = blog_support::GitHubStub::start().await;
    github.add_merged_pull(7, MERGE_SHA, HEAD_SHA, "blog/lineage-article");
    github.add_commit(MERGE_SHA, "tree-M");
    let article = format!("blog/{SLUG}.html");
    let research = format!("docs/blog/research/{SLUG}.toml");
    let og = format!("assets/og/blog-{SLUG}.png");
    let sitemap = format!("<urlset><url><loc>{PAGE_URL}</loc></url></urlset>");
    github.add_tree(
        "tree-M",
        &[
            (article.as_str(), b"<!doctype html><h1>Lineage</h1>"),
            (research.as_str(), b"[[claim]]\nid = \"c1\"\n"),
            (og.as_str(), PNG_1X1),
            ("dist/sitemap.xml", sitemap.as_bytes()),
        ],
    );
    let site = blog_support::SiteStub::start().await;
    Fixture {
        repository_id: repository.id,
        github,
        site,
    }
}

fn input(fixture: &Fixture, run_id: Option<&str>, chat: Option<Value>) -> Value {
    json!({
        "repository_id": fixture.repository_id,
        "pr_number": 7,
        "slug": SLUG,
        "page_url": PAGE_URL,
        "knowledge_source_id": SOURCE_ID,
        "knowledge_tenant_id": KNOWLEDGE_TENANT_ID,
        "site_base": fixture.site.base.clone(),
        "bearer_secret": "site.token",
        "resync_run_id": run_id,
        "chat": chat,
    })
}

fn chat_input(fixture: &Fixture) -> Value {
    json!({
        "url": fixture.site.base,
        "widget_key": CHAT_WIDGET_KEY,
        "origin": CHAT_ORIGIN,
        "question": QUESTION,
        "argument": ARGUMENT,
    })
}

async fn verify(
    pg: &support::Pg,
    seeded: &support::Seeded,
    fixture: &Fixture,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.verify_retrieval", seeded.user_id, input),
        Default::default(),
        fixture.github.sources(),
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_merge_sha() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("verify reads the merged tree");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["merged"], json!(true));
    assert_eq!(
        output["evidence_sha"],
        json!(MERGE_SHA),
        "pinned to the merge SHA"
    );

    // It read the merge commit, not the branch head or the PR head.
    let merge_commit_path = format!("/git/commits/{MERGE_SHA}");
    let head_commit_path = format!("/git/commits/{HEAD_SHA}");
    let paths: Vec<String> = fixture
        .github
        .calls()
        .into_iter()
        .map(|call| call.path)
        .collect();
    assert!(
        paths
            .iter()
            .any(|path| path.ends_with(merge_commit_path.as_str())),
        "read the merge commit: {paths:?}"
    );
    assert!(
        !paths
            .iter()
            .any(|path| path.ends_with(head_commit_path.as_str())),
        "never read the PR head: {paths:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unmerged_refused_queued_unverified() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    // A second PR that is still open with no merge SHA.
    fixture.github.add_open_pull(8, "blog/other", "head-sha-8");

    // (a) An unmerged PR is refused: merged=false and no evidence SHA.
    let mut unmerged = input(&fixture, None, None);
    unmerged["pr_number"] = json!(8);
    let error = verify(&pg, &seeded, &fixture, unmerged)
        .await
        .expect_err("an unmerged PR cannot verify");
    assert_eq!(error.status, 409);
    assert_eq!(error.code, "pr_not_merged");
    assert!(error.detail.contains("merged=false"), "{}", error.detail);

    // (b) A still-running resync run is UNVERIFIED, never a pass.
    fixture.site.set_run_status("running");
    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, Some("run-1"), None))
        .await
        .expect("a running run answers");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], json!("unverified"));
    assert_eq!(output["reason"], json!("run_pending"));
    assert_eq!(output["run"]["terminal"], json!(false));
    assert_eq!(output["run"]["id"], json!("run-1"));
}

/// @verify=VR.2 — the bounded re-query follows the live care-bus run route and asks the public
/// webchat session/message protocol, accepting the page from `citations[].provenance.source_url`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retrieval_confirmed_after_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    fixture.site.set_answer(json!({
        "text": "Lineage proves one branch and one pull request.",
        "citations": [{
            "title": "Lineage article",
            "provenance": {"source_url": PAGE_URL},
        }],
    }));

    // Fire step: the resync is posted and the run is recorded; the action does not poll.
    let fired = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("the fire step");
    assert_eq!(fired.status, 200, "{}", fired.body);
    let fired = &fired.body["output"];
    assert_eq!(fired["status"], json!("unverified"));
    assert_eq!(fired["reason"], json!("resync_queued"));
    assert_eq!(fired["resync"]["accepted"], json!(true));
    assert_eq!(fired["resync"]["status"], json!(202));
    assert_eq!(fired["resync"]["run_id"], json!("run-1"));
    let resync_path = format!("/api/internal/knowledge/sources/{SOURCE_ID}/resync");
    let run_path = format!("/api/internal/knowledge/sources/{SOURCE_ID}/run");
    assert_eq!(
        fixture.site.count("POST", &resync_path),
        1,
        "one resync fired"
    );
    assert_eq!(
        fixture.site.count("GET", &run_path),
        0,
        "the fire step never polls the run"
    );
    // The resync carried the care-bus refresh bearer and the knowledge tenant header.
    let resync = fixture
        .site
        .calls()
        .into_iter()
        .find(|call| call.method == "POST" && call.path == resync_path)
        .expect("the resync call");
    assert_eq!(resync.body, json!({}));
    assert_eq!(
        resync.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    assert_ne!(KNOWLEDGE_TENANT_ID, seeded.tenant_id.to_string());
    assert_eq!(
        resync.header("x-active-tenant-id"),
        Some(KNOWLEDGE_TENANT_ID)
    );

    // Re-query: the run is completed, the webchat answer cites this page via provenance and
    // states the argument.
    let outcome = verify(
        &pg,
        &seeded,
        &fixture,
        input(&fixture, Some("run-1"), Some(chat_input(&fixture))),
    )
    .await
    .expect("the re-query");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], json!("verified"), "{}", output);
    assert_eq!(output["sitemap"], json!(true));
    assert_eq!(output["run"]["terminal"], json!(true));
    assert_eq!(output["run"]["status"], json!("completed"));
    assert_eq!(output["run"]["id"], json!("run-1"));
    assert_eq!(output["citation"]["cited_this_page"], json!(true));
    assert_eq!(output["citation"]["states_argument"], json!(true));
    assert!(output["missing"].as_array().expect("missing").is_empty());

    // The bounded re-query read the source-scoped newest-run route with the care-bus auth.
    let calls = fixture.site.calls();
    let run_call = calls
        .iter()
        .find(|call| call.method == "GET" && call.path == run_path)
        .expect("the source-scoped run read");
    assert_eq!(
        run_call.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    assert_eq!(
        run_call.header("x-active-tenant-id"),
        Some(KNOWLEDGE_TENANT_ID)
    );
    assert_eq!(fixture.site.count("GET", &run_path), 1);

    // The webchat session: widget key and Origin only; never the care-bus bearer/tenant headers.
    let session_call = calls
        .iter()
        .find(|call| call.method == "POST" && call.path == "/api/webchat/sessions")
        .expect("the webchat session call");
    assert_eq!(session_call.body, json!({"widget_key": CHAT_WIDGET_KEY}));
    assert_eq!(session_call.header("origin"), Some(CHAT_ORIGIN));
    assert_eq!(session_call.header("authorization"), None);
    assert_eq!(session_call.header("x-active-tenant-id"), None);

    // The webchat message: live request shape, Origin, session bearer and no care-bus headers.
    let message_call = calls
        .iter()
        .find(|call| call.method == "POST" && call.path == "/api/webchat/messages")
        .expect("the webchat message call");
    assert_eq!(message_call.header("origin"), Some(CHAT_ORIGIN));
    assert_eq!(
        message_call.header("authorization"),
        Some("Bearer session-token-1")
    );
    assert_eq!(message_call.header("x-active-tenant-id"), None);
    assert_eq!(message_call.body["widget_key"], json!(CHAT_WIDGET_KEY));
    assert_eq!(message_call.body["visitor_id"], json!("conveyor-verify"));
    let message_id = message_call.body["message_id"]
        .as_str()
        .expect("message_id is a string");
    assert!(
        (8..=64).contains(&message_id.len())
            && message_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
        "message_id must match the edge's [A-Za-z0-9_-]{{8,64}}: {message_id}"
    );
    assert_eq!(
        message_call.body["messages"],
        json!([{"role": "user", "text": QUESTION}])
    );
}

/// @verify=VR.1 — the bounded re-query reads the source-scoped care-bus route and refuses a
/// non-UUID source id or a newest run that is not the recorded run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resync_run_read_uses_source_route() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    // (a) A slug-shaped source id is refused before any remote call.
    let mut slug_source = input(&fixture, Some("run-7"), None);
    slug_source["knowledge_source_id"] = json!("site-blog");
    let refused = verify(&pg, &seeded, &fixture, slug_source)
        .await
        .expect_err("a non-UUID source id is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "knowledge_source_id" && error.code == "invalid_source_id"),
        "{:?}",
        refused.errors
    );
    assert!(
        fixture.site.calls().is_empty(),
        "no site call for a bad source id"
    );
    assert!(
        fixture.github.calls().is_empty(),
        "no GitHub call for a bad source id"
    );

    // (b) The read uses GET /api/internal/knowledge/sources/{id}/run and parses SourceRun.
    fixture.site.set_run_id("run-7");
    fixture.site.set_run_status("completed");
    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, Some("run-7"), None))
        .await
        .expect("the source-scoped run read answers");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["run"]["id"], json!("run-7"));
    assert_eq!(output["run"]["status"], json!("completed"));
    assert_eq!(output["run"]["terminal"], json!(true));
    assert_eq!(output["reason"], json!("citation_unchecked"));

    let run_path = format!("/api/internal/knowledge/sources/{SOURCE_ID}/run");
    let calls = fixture.site.calls();
    let run_call = calls
        .iter()
        .find(|call| call.method == "GET" && call.path == run_path)
        .expect("the source-scoped run read");
    assert_eq!(
        run_call.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    assert_eq!(
        run_call.header("x-active-tenant-id"),
        Some(KNOWLEDGE_TENANT_ID)
    );
    assert!(
        calls.iter().all(|call| !call
            .path
            .starts_with("/api/internal/knowledge/resync/runs/")),
        "never the old run-id route: {calls:?}"
    );

    // (c) The route answers the newest run; a different run id is not this run's outcome.
    fixture.site.set_run_id("run-other");
    let mismatch = verify(&pg, &seeded, &fixture, input(&fixture, Some("run-7"), None))
        .await
        .expect_err("a newest run that is not the recorded run is refused");
    assert_eq!(mismatch.status, 502, "{mismatch:?}");
    assert_eq!(mismatch.code, "site_protocol", "{mismatch:?}");
    assert!(
        mismatch.detail.contains("run-other") && mismatch.detail.contains("run-7"),
        "{}",
        mismatch.detail
    );
}

/// @verify=BVT.1 — the care-bus resync and source-run reads carry the knowledge tenant from the
/// input, never conveyor's own tenant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn knowledge_tenant_header_contract() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    assert_ne!(KNOWLEDGE_TENANT_ID, seeded.tenant_id.to_string());
    let fixture = fixture(&pg, &seeded).await;

    let fired = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("the fire step");
    assert_eq!(fired.status, 200, "{}", fired.body);

    fixture.site.set_run_id("run-1");
    fixture.site.set_run_status("completed");
    let queried = verify(&pg, &seeded, &fixture, input(&fixture, Some("run-1"), None))
        .await
        .expect("the re-query");
    assert_eq!(queried.status, 200, "{}", queried.body);

    let resync_path = format!("/api/internal/knowledge/sources/{SOURCE_ID}/resync");
    let run_path = format!("/api/internal/knowledge/sources/{SOURCE_ID}/run");
    let calls = fixture.site.calls();
    let resync = calls
        .iter()
        .find(|call| call.method == "POST" && call.path == resync_path)
        .expect("the resync call");
    assert_eq!(
        resync.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    assert_eq!(
        resync.header("x-active-tenant-id"),
        Some(KNOWLEDGE_TENANT_ID)
    );
    let run = calls
        .iter()
        .find(|call| call.method == "GET" && call.path == run_path)
        .expect("the source-scoped run read");
    assert_eq!(run.header("authorization"), Some("Bearer test-site-bearer"));
    assert_eq!(run.header("x-active-tenant-id"), Some(KNOWLEDGE_TENANT_ID));
    let conveyor_tenant = seeded.tenant_id.to_string();
    assert!(
        calls
            .iter()
            .all(|call| call.header("x-active-tenant-id") != Some(conveyor_tenant.as_str())),
        "conveyor's tenant is never sent as X-Active-Tenant-Id: {calls:?}"
    );
}

/// @verify=BVT.2 — a knowledge tenant id that is not a bare non-nil UUID is refused before any
/// GitHub or care-bus call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_knowledge_tenant_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    for bad in [
        "",
        "site-blog",
        "00000000-0000-0000-0000-000000000000",
        "22222222222242228222222222222222",
    ] {
        let mut bad_input = input(&fixture, None, None);
        bad_input["knowledge_tenant_id"] = json!(bad);
        let refused = verify(&pg, &seeded, &fixture, bad_input)
            .await
            .expect_err("a bad knowledge tenant is refused");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
        assert!(
            refused.errors.iter().any(|error| {
                error.field == "knowledge_tenant_id" && error.code == "invalid_tenant_id"
            }),
            "{:?}",
            refused.errors
        );
        assert!(
            fixture.github.calls().is_empty(),
            "no GitHub call for a bad tenant"
        );
        assert!(
            fixture.site.calls().is_empty(),
            "no care-bus call for a bad tenant"
        );
    }

    // The conveyor's own tenant is refused as the care-bus knowledge tenant.
    let mut same_tenant = input(&fixture, None, None);
    same_tenant["knowledge_tenant_id"] = json!(seeded.tenant_id.to_string());
    let refused = verify(&pg, &seeded, &fixture, same_tenant)
        .await
        .expect_err("the conveyor tenant is refused as the knowledge tenant");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| {
            error.field == "knowledge_tenant_id"
                && error.code == "invalid_tenant_id"
                && error.detail.contains("distinct")
        }),
        "{:?}",
        refused.errors
    );
    assert!(
        fixture.github.calls().is_empty(),
        "no GitHub call when the knowledge tenant equals conveyor's"
    );
    assert!(
        fixture.site.calls().is_empty(),
        "no care-bus call when the knowledge tenant equals conveyor's"
    );
}

/// @verify=BVT.4 — a bearer_secret outside the allowlist is refused before any GitHub or site call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bearer_secret_must_be_allowlisted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    for bad in ["other.secret", "github.read", "", "site.token "] {
        let mut bad_input = input(&fixture, None, None);
        bad_input["bearer_secret"] = json!(bad);
        let refused = verify(&pg, &seeded, &fixture, bad_input)
            .await
            .expect_err("an unlisted secret name is refused");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
        assert!(
            refused.errors.iter().any(|error| {
                error.field == "bearer_secret" && error.code == "secret_not_allowed"
            }),
            "{:?}",
            refused.errors
        );
        assert!(
            fixture.github.calls().is_empty(),
            "no GitHub call for a bad secret name"
        );
        assert!(
            fixture.site.calls().is_empty(),
            "no care-bus call for a bad secret name"
        );
    }
}

/// @verify=BVT.5 — site_base and chat.url must be https, public, userinfo-free hosts from the
/// explicit field allowlist.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_endpoints_must_be_https_public_and_allowlisted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    for (label, bad) in [
        ("non-https", "http://cust.nonagentic.ai"),
        ("userinfo", "https://user:pass@cust.nonagentic.ai"),
        ("private", "https://10.0.0.1"),
        ("link-local", "https://169.254.169.254"),
        ("unallowed host", "https://evil.example.com"),
        ("cross-origin chat host", "https://chat.nonagentic.ai"),
    ] {
        let mut bad_input = input(&fixture, None, None);
        bad_input["site_base"] = json!(bad);
        let refused = verify(&pg, &seeded, &fixture, bad_input)
            .await
            .expect_err("a bad site_base must be refused");
        assert_eq!(refused.status, 422, "{label}: {refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{label}: {refused:?}");
        assert!(
            refused
                .errors
                .iter()
                .any(|error| { error.field == "site_base" && error.code == "url_not_allowed" }),
            "{label}: {:?}",
            refused.errors
        );
        assert!(
            fixture.github.calls().is_empty(),
            "{label}: no GitHub call for a bad site_base"
        );
        assert!(
            fixture.site.calls().is_empty(),
            "{label}: no care-bus call for a bad site_base"
        );
    }

    for (label, bad) in [
        ("non-https", "http://chat.nonagentic.ai"),
        ("userinfo", "https://user:pass@chat.nonagentic.ai"),
        ("private", "https://10.0.0.1"),
        ("unallowed host", "https://evil.example.com"),
        ("cross-origin site host", "https://cust.nonagentic.ai"),
    ] {
        let mut chat = chat_input(&fixture);
        chat["url"] = json!(bad);
        let refused = verify(&pg, &seeded, &fixture, input(&fixture, None, Some(chat)))
            .await
            .expect_err("a bad chat.url must be refused");
        assert_eq!(refused.status, 422, "{label}: {refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{label}: {refused:?}");
        assert!(
            refused
                .errors
                .iter()
                .any(|error| { error.field == "chat.url" && error.code == "url_not_allowed" }),
            "{label}: {:?}",
            refused.errors
        );
        assert!(
            fixture.github.calls().is_empty(),
            "{label}: no GitHub call for a bad chat.url"
        );
        assert!(
            fixture.site.calls().is_empty(),
            "{label}: no care-bus call for a bad chat.url"
        );
    }
}

/// @verify=BVT.6 — a redirect answer from care-bus is not followed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn redirects_are_not_followed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    fixture
        .site
        .set_resync_redirect("https://evil.example.com/steal");
    let refused = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect_err("a redirect is refused, never followed");
    assert_eq!(refused.status, 502, "{refused:?}");
    assert_eq!(refused.code, "resync_refused", "{refused:?}");
    assert!(refused.detail.contains("302"), "{}", refused.detail);
    let calls = fixture.site.calls();
    assert_eq!(calls.len(), 1, "one call, no followed redirect: {calls:?}");
    assert_eq!(calls[0].method, "POST");
    assert!(calls[0].path.ends_with("/resync"));
    assert!(
        calls.iter().all(|call| !call.path.contains("steal")),
        "the redirect target was never contacted: {calls:?}"
    );
}

/// @verify=VR.3 — a citation of a sibling page sharing the canonical URL as a prefix is not
/// this page; the answer is unverified with citation_not_this_page.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn citation_must_match_this_page() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    let sibling = format!("{PAGE_URL}-notes");
    fixture.site.set_answer(json!({
        "text": format!("Lineage proves one branch and one pull request. See {sibling}"),
        "citations": [{
            "title": "Lineage notes",
            "provenance": {"source_url": sibling},
        }],
    }));

    let outcome = verify(
        &pg,
        &seeded,
        &fixture,
        input(&fixture, Some("run-1"), Some(chat_input(&fixture))),
    )
    .await
    .expect("the re-query answers");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], json!("unverified"), "{}", output);
    assert_eq!(output["reason"], json!("citation_not_this_page"));
    assert_eq!(output["citation"]["cited_this_page"], json!(false));
    assert_eq!(output["citation"]["states_argument"], json!(true));
}

/// @verify=B07.6 — a verify pinned to a merge SHA GitHub no longer reports refuses
/// `merge_sha_moved` before reading the merged tree.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pinned_merge_sha_moved_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    let mut moved = input(&fixture, None, None);
    moved["merge_sha"] = json!("stale-merge-sha");
    let error = verify(&pg, &seeded, &fixture, moved)
        .await
        .expect_err("a merge SHA that moved is refused");
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "merge_sha_moved", "{error:?}");
    assert_eq!(
        error.detail,
        format!(
            "PR #7 now reports merge SHA {MERGE_SHA}, not the pinned stale-merge-sha; \
             re-read `blog.pr_status` before verifying"
        ),
        "the refusal names both SHAs with no stray whitespace"
    );
    assert!(
        fixture
            .github
            .calls()
            .iter()
            .all(|call| !call.path.contains("/git/")),
        "no merged-tree read after the pinned SHA moved: {:?}",
        fixture.github.calls()
    );
}

/// @verify=GA.10 — `blog.verify_retrieval` prefers the repository credential over the
/// deployment read token when one is configured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repository_credential_is_preferred_for_reads() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture_with_credential(&pg, &seeded, Some(b"repo-credential-token")).await;
    // github.sources() supplies a deployment read token; the repository credential wins.
    assert!(fixture.github.sources().github_read_token.is_some());

    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("verify reads the merged tree with the repository credential");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let calls = fixture.github.calls();
    let pull_call = calls
        .iter()
        .find(|call| call.method == "GET" && call.path.ends_with("/pulls/7"))
        .expect("the PR read");
    assert_eq!(
        pull_call.header("authorization"),
        Some("Bearer repo-credential-token"),
        "the repository credential wins over the deployment read token"
    );
    assert!(
        calls
            .iter()
            .all(|call| call.header("authorization") != Some("Bearer test-github-token")),
        "the deployment read token is never sent when a repository credential is configured"
    );
}
