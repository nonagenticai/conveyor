//! #1480 P1, #1764 and #2310 Design A — the closure receipt resolves what it certifies.
//!
//! #1480: the CI run and the merge ancestry resolve against GitHub.
//! CR.1 `a_fabricated_run_id_is_refused`
//! CR.2 `a_merge_sha_outside_main_is_refused`
//! CF-1480.1 `a_merge_sha_that_is_not_the_pr_merge_commit_is_refused` (#3369)
//! guard `a_resolved_run_and_merge_close`
//!
//! #2310 Design A: the serving service reports its deployment-injected digest on the public
//! `/health` route and the close re-observes the recorded `check_url` unauthenticated; no
//! registry manifest or `project.meta.receipt_sources` source is consulted.
//! PDR.2 `the_public_digest_route_confirms_the_closure_without_receipt_sources`
//! PDR.3 `an_unreproducible_live_check_is_refused`
//! PDR.4 `a_live_check_without_a_check_url_is_refused`
//! PDR.5 `an_unusable_check_url_is_a_typed_refusal`
//! CRR.5 `a_closure_without_delivery_evidence_is_refused`
//!
//! The GitHub API and the public digest route are stubs (`support::{GitHubStub, ProbeStub}`).
//! The close action reads the GitHub token and base from the transport (`config_with_github`).

use crate::blog_support;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const REVIEWER: &str = support::REVIEWER;
const RUN_ID: &str = "run-1480";
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MERGE_SHA: &str = HEAD;
/// A different merge commit the PR could carry: `MERGE_SHA` is then only a main ancestor.
const OTHER_MERGE_COMMIT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// The PR number the `prepared` fixture records.
const PR_NUMBER: u64 = 1764;
/// The digest the deploy and the live check record; the public route serves it unless a
/// scenario deliberately makes it disagree.
const DIGEST: &str = "sha256:serving";
const REPO: &str = "nonagenticai/conveyor";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn ok(running: &support::Running, token: &str, action: &str, input: Value) -> Value {
    let (status, body) = running.invoke(action, token, input, None, None, None).await;
    assert!(
        (200..300).contains(&status),
        "{action} refused: {status} {body}"
    );
    output(&body).clone()
}

async fn refused(
    running: &support::Running,
    token: &str,
    action: &str,
    input: Value,
) -> (u16, Value) {
    let (status, body) = running.invoke(action, token, input, None, None, None).await;
    assert!(
        (400..600).contains(&status),
        "{action} must be refused: {status} {body}"
    );
    (status, body)
}

async fn record(running: &support::Running, dev: &str, step: &str, evidence: Value) {
    ok(
        running,
        ALICE,
        "development_projects.record_step",
        json!({
            "development_project_id": dev,
            "step": step,
            "evidence": evidence,
        }),
    )
    .await;
}

async fn decide(running: &support::Running, approval_id: &str) {
    ok(
        running,
        REVIEWER,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
}

struct Prepared {
    pg: support::Pg,
    github: support::GitHubStub,
    running: support::Running,
    seeded: support::Seeded,
    dev: String,
    probe: support::ProbeStub,
}

/// Drive one development project to the live check. The close is the caller's call, so each
/// scenario chooses whether the run exists and what the compare answers.
async fn prepared(compare: &str) -> Prepared {
    prepared_with(compare, 200, DIGEST).await
}

/// [`prepared`] with the public digest route's answers a scenario needs. The deploy and live
/// check always record [`DIGEST`]; a scenario makes the route disagree with it deliberately.
async fn prepared_with(compare: &str, probe_status: u16, probe_digest: &str) -> Prepared {
    let probe = support::ProbeStub::start(probe_status, probe_digest).await;
    prepared_with_probe(compare, probe).await
}

/// [`prepared_with`] with an already-started probe, for scenarios whose response body is
/// deliberately not the stub's JSON digest.
async fn prepared_with_probe(compare: &str, probe: support::ProbeStub) -> Prepared {
    prepared_with_credential(compare, probe, "test-github-read-token").await
}

/// [`prepared_with_probe`] with a chosen `GITHUB_READ_TOKEN` value.
async fn prepared_with_credential(
    compare: &str,
    probe: support::ProbeStub,
    credential: &str,
) -> Prepared {
    let pg = support::Pg::fresh().await;
    let github = support::GitHubStub::start(compare).await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed_board_template(&pg, seeded.tenant).await;
    let running = support::Running::start_with_config(support::config_with_github_credential(
        &pg,
        &github.base,
        credential,
    ))
    .await;

    let created = ok(
        &running,
        ALICE,
        "development_projects.charter",
        json!({
            "title": format!("Closure receipt {}", Uuid::now_v7().simple()),
            "repo": REPO,
            "lane": format!("issue/2310-{}", Uuid::now_v7().simple()),
            "implementer_id": seeded.user_id,
            "acceptance_command": "true",
        }),
    )
    .await;
    let dev = created["id"]
        .as_str()
        .expect("a development project id")
        .to_owned();

    record(
        &running,
        &dev,
        "branch",
        json!({"name": "issue/2310-public-digest-route", "base": "main"}),
    )
    .await;
    record(
        &running,
        &dev,
        "pull_request",
        json!({
            "number": PR_NUMBER,
            "url": "https://github.com/nonagenticai/conveyor/pull/1764",
            "head_sha": HEAD,
        }),
    )
    .await;
    record(
        &running,
        &dev,
        "ci",
        json!({"run_id": RUN_ID, "sha": HEAD, "verdict": "green"}),
    )
    .await;

    // The review must be decided by a principal other than the implementer (Alice).
    let review = ok(
        &running,
        ALICE,
        "development_projects.review_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        review["approval_id"]
            .as_str()
            .expect("a review approval id"),
    )
    .await;
    let merge = ok(
        &running,
        ALICE,
        "development_projects.merge_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        merge["approval_id"].as_str().expect("a merge approval id"),
    )
    .await;

    record(&running, &dev, "merge", json!({"merge_sha": MERGE_SHA})).await;
    record(
        &running,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:prior",
            "method": "redeploy the prior image digest",
            "tested": true,
            "evidence": ["the prior digest served /health in the rehearsal"],
            "backward_compatible": true,
        }),
    )
    .await;
    let deploy = ok(
        &running,
        ALICE,
        "development_projects.deploy_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        deploy["approval_id"]
            .as_str()
            .expect("a deploy approval id"),
    )
    .await;
    record(
        &running,
        &dev,
        "deploy",
        json!({"digest": DIGEST, "migration_generation": 100}),
    )
    .await;
    record(
        &running,
        &dev,
        "live_verify",
        json!({
            "health_status": 200,
            "serving_digest": DIGEST,
            "acceptance_command": "true",
            "acceptance_exit": 0,
            // #2310 Design A: the public digest route the close re-observes.
            "check_url": probe.check_url(),
        }),
    )
    .await;

    Prepared {
        pg,
        github,
        running,
        seeded,
        dev,
        probe,
    }
}

async fn closure_count(p: &Prepared) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.owner)
    .await
    .expect("count the closure rows")
}

async fn stored_closure(p: &Prepared) -> Value {
    sqlx::query_scalar(
        "SELECT closure FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.super_pool)
    .await
    .expect("the closure row")
}

async fn project_meta(p: &Prepared) -> Value {
    sqlx::query_scalar(
        "SELECT p.meta
           FROM project p
           JOIN development_project d ON d.project_id = p.id
          WHERE d.tenant_id = $1 AND d.id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.super_pool)
    .await
    .expect("the chartered project row")
}

/// @verify=CR.1 — a fabricated run id is refused, and no closure is written.
/// @verify=T6-WP2.3 — a closure names a hosted CI run that resolves, or is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fabricated_run_id_is_refused() {
    let p = prepared("ahead").await;
    // No run is registered: the stub answers 404, as GitHub does for a fabricated id.
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("ci_run_unresolved"), "{body}");
    assert!(
        body["detail"].as_str().unwrap_or_default().contains(RUN_ID),
        "the refusal names the run id: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

/// @verify=CR.2 — a merge sha outside main is refused, and no closure is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_sha_outside_main_is_refused() {
    let p = prepared("diverged").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("merge_sha_not_in_main"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(MERGE_SHA),
        "the refusal names the merge sha: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

/// @verify=CF-1480.1 — a merge_sha that is an ancestor of main but not the merged PR's merge
/// commit is refused with a named 409, and a merge_sha equal to the PR's merge commit closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_sha_that_is_not_the_pr_merge_commit_is_refused() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    // The PR is merged, but at another commit: MERGE_SHA is only an ancestor of main.
    p.github.add_pull(PR_NUMBER, true, Some(OTHER_MERGE_COMMIT));
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"],
        json!("merge_sha_not_pr_merge_commit"),
        "{body}"
    );
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(MERGE_SHA),
        "the refusal names the recorded merge sha: {body}"
    );
    assert!(
        detail.contains(OTHER_MERGE_COMMIT),
        "the refusal names the PR's merge commit: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");

    // An unmerged PR is refused even when GitHub reports a same-sha merge_commit_sha (it fills
    // one with a test-merge commit on an open PR): the merge must actually have happened.
    p.github.add_pull(PR_NUMBER, false, Some(MERGE_SHA));
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"],
        json!("merge_sha_not_pr_merge_commit"),
        "{body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");

    // A merge_sha equal to the merged PR's merge commit is accepted.
    p.github.add_pull(PR_NUMBER, true, Some(MERGE_SHA));
    let closure = ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(closure["merge_sha"], json!(MERGE_SHA), "{closure}");
    let resolution: Value = sqlx::query_scalar(
        "SELECT closure->'receipt_resolution' FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.super_pool)
    .await
    .expect("the closure row");
    assert_eq!(
        resolution["pull_request"]["number"],
        json!(PR_NUMBER),
        "the observed pull request: {resolution}"
    );
    assert_eq!(
        resolution["pull_request"]["merge_commit_sha"],
        json!(MERGE_SHA),
        "the observed PR merge commit: {resolution}"
    );
    // #3369: the GitHub pull lookup asked for the recorded PR number, never a default.
    let requested = p.github.requested_pulls();
    assert!(
        !requested.is_empty() && requested.iter().all(|number| *number == PR_NUMBER),
        "the close looks up the recorded PR number {PR_NUMBER}: {requested:?}"
    );
}

/// #4335 — a `GITHUB_READ_TOKEN` that holds the App credential closes with a minted installation
/// token, and the credential itself is never sent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_app_credential_read_token_closes_with_a_minted_token() {
    let probe = support::ProbeStub::start(200, DIGEST).await;
    let credential = blog_support::app_credential_json();
    let p = prepared_with_credential("ahead", probe, &credential).await;
    p.github.add_run(RUN_ID, "success", HEAD);
    ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;

    let sent = p.github.authorizations();
    let (mints, reads): (Vec<_>, Vec<_>) = sent
        .iter()
        .partition(|(path, _)| path.ends_with("/access_tokens"));
    assert!(!mints.is_empty(), "an installation token was minted");
    assert!(!reads.is_empty(), "the receipt was read from GitHub");
    for (path, value) in reads {
        assert_eq!(value, "Bearer ghs_installation_token", "{path}");
    }
    for (path, value) in &sent {
        assert!(!value.contains("private_key"), "{path} carried the key");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resolved_run_and_merge_close() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let closure = ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(closure["ci_run_id"], json!(RUN_ID), "{closure}");
    assert_eq!(closure["merge_sha"], json!(MERGE_SHA), "{closure}");

    let resolution: Value = sqlx::query_scalar(
        "SELECT closure->'receipt_resolution' FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.super_pool)
    .await
    .expect("the closure row");
    assert_eq!(resolution["run"]["id"], json!(RUN_ID), "{resolution}");
    assert_eq!(
        resolution["run"]["head_sha"],
        json!(HEAD),
        "the observed run head: {resolution}"
    );
    assert_eq!(
        resolution["ancestry"]["main"],
        json!("ahead"),
        "the observed ancestry: {resolution}"
    );
}

/// @verify=PDR.2 — no registry receipt sources are needed; the public digest route confirms the
/// closure and its observation is recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_public_digest_route_confirms_the_closure_without_receipt_sources() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);

    let meta = project_meta(&p).await;
    assert!(
        meta.get("receipt_sources").is_none(),
        "the project carries no receipt_sources: {meta}"
    );

    let closure = ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(closure["deployed_digest"], json!(DIGEST), "{closure}");
    assert_eq!(
        closure["closure"]["serving_digest"],
        json!(DIGEST),
        "the probe digest the close observed: {closure}"
    );
    assert!(
        closure["closure"].get("registry_digest").is_none(),
        "no registry source is consulted under Design A: {closure}"
    );

    let stored = stored_closure(&p).await;
    assert_eq!(stored["serving_digest"], json!(DIGEST), "{stored}");
    let observed = &stored["live_check_observed"];
    assert_eq!(observed["status"], json!(200), "{stored}");
    assert_eq!(observed["digest"], json!(DIGEST), "{stored}");
    assert!(
        observed["url"]
            .as_str()
            .unwrap_or_default()
            .ends_with("/health"),
        "the observation names the URL it probed: {stored}"
    );
    assert!(
        observed["checked_at"]
            .as_str()
            .is_some_and(|at| !at.is_empty()),
        "the observation records when it ran: {stored}"
    );
    assert_eq!(
        p.probe.hits.get(),
        1,
        "the close actually re-observed the public digest route unauthenticated"
    );
}

/// @verify=PDR.3 — a route that answers another digest, a non-200, or no digest refuses the
/// closure with the typed `live_check_unreproducible` and writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreproducible_live_check_is_refused() {
    // The public route serves a different digest.
    let p = prepared_with("ahead", 200, "sha256:not-serving").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("live_check_unreproducible"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("sha256:not-serving"),
        "the refusal names the observed digest: {body}"
    );
    assert!(
        detail.contains(DIGEST),
        "the refusal names the expected digest: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");

    // A non-200 answer is not an observation even when its body carries the digest.
    let q = prepared_with("ahead", 503, DIGEST).await;
    q.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &q.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": q.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("live_check_unreproducible"), "{body}");
    assert!(
        body["detail"].as_str().unwrap_or_default().contains("503"),
        "the refusal names the observed status: {body}"
    );
    assert_eq!(closure_count(&q).await, 0, "no closure is written");

    // An unstamped deployment serves `{"status":"ok"}` with no digest: the close refuses.
    let without = support::ProbeStub::start_without_digest(200).await;
    let r = prepared_with_probe("ahead", without).await;
    r.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &r.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": r.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("live_check_unreproducible"), "{body}");
    assert_eq!(
        closure_count(&r).await,
        0,
        "a route with no digest does not close"
    );

    // A 200 body that merely contains the digest — not a JSON `digest`, no
    // `Docker-Content-Digest` header — is not an observation: the close must be refused.
    let echo_probe =
        support::ProbeStub::start_with_body(200, &format!("deployed image {DIGEST} on the node"))
            .await;
    let s = prepared_with_probe("ahead", echo_probe).await;
    s.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &s.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": s.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("live_check_unreproducible"), "{body}");
    assert_eq!(
        closure_count(&s).await,
        0,
        "a body that only mentions the digest does not close"
    );
}

/// @verify=PDR.4 — `live_verify` requires a `check_url` at record time, and a legacy row without
/// one still refuses the closure with the typed `live_check_unreproducible`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_check_without_a_check_url_is_refused() {
    let p = prepared("ahead").await;
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.record_step",
        json!({
            "development_project_id": p.dev,
            "step": "live_verify",
            "evidence": {
                "health_status": 200,
                "serving_digest": DIGEST,
                "acceptance_command": "true",
                "acceptance_exit": 0,
            },
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("action-invalid-input"), "{body}");
    assert!(
        body["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("check_url"),
        "the recording refusal names check_url: {body}"
    );

    // Reproduce a legacy row: a step recorded once, without check_url (the immutable row cannot
    // be corrected), so the close refuses it.
    let q = prepared("ahead").await;
    q.github.add_run(RUN_ID, "success", HEAD);
    sqlx::query(
        "UPDATE development_step
            SET evidence = evidence - 'check_url'
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'live_verify'",
    )
    .bind(q.seeded.tenant_id)
    .bind(Uuid::parse_str(&q.dev).expect("a development project uuid"))
    .execute(&q.pg.super_pool)
    .await
    .expect("blank the legacy live check's check_url");
    let (status, body) = refused(
        &q.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": q.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("live_check_unreproducible"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("check_url"),
        "the closure refusal names check_url: {body}"
    );
    assert_eq!(closure_count(&q).await, 0, "no closure is written");
}

/// @verify=PDR.5 — an unusable `check_url` (not http(s)) is the typed resolution refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unusable_check_url_is_a_typed_refusal() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    sqlx::query(
        "UPDATE development_step
            SET evidence = evidence || '{\"check_url\":\"ftp://conveyor.invalid/health\"}'::jsonb
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'live_verify'",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .execute(&p.pg.super_pool)
    .await
    .expect("point the live check at an unusable URL");
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(
        body["type"],
        json!("receipt_resolution_unavailable"),
        "{body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

/// @verify=CRR.5 — a closure with no run, merge or digest is refused and names what is missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_without_delivery_evidence_is_refused() {
    let p = prepared("ahead").await;
    // The steps exist (they are required), but carry no delivery evidence. The SQL bypasses the
    // record action's evidence validation, reproducing a legacy row the close must not bless.
    for (step, field) in [
        ("ci", "run_id"),
        ("merge", "merge_sha"),
        ("deploy", "digest"),
        ("live_verify", "serving_digest"),
    ] {
        sqlx::query(
            "UPDATE development_step SET evidence = evidence - $3::text
              WHERE tenant_id = $1 AND development_project_id = $2 AND step = $4",
        )
        .bind(p.seeded.tenant_id)
        .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
        .bind(field)
        .bind(step)
        .execute(&p.pg.super_pool)
        .await
        .expect("blank the step's delivery evidence");
    }
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("delivery_evidence_missing"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    for field in ["ci_run_id", "merge_sha", "deployed_digest"] {
        assert!(detail.contains(field), "the refusal names {field}: {body}");
    }
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}
