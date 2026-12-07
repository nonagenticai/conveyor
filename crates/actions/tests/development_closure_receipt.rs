//! #1480 P1 and #1764 P1/P2/P3 — the closure receipt resolves what it certifies.
//!
//! #1480: the CI run and the merge ancestry resolve against GitHub.
//! CR.1 `a_fabricated_run_id_is_refused`
//! CR.2 `a_merge_sha_outside_main_is_refused`
//! guard `a_resolved_run_and_merge_close`
//!
//! #1764: the deployed digest resolves to the registry manifest and the serving probe, the live
//! check is re-observed, and a closure with no delivery evidence is refused.
//! CRR.1 `an_unserved_digest_is_refused`
//! CRR.2 `the_digest_resolves_to_the_registry_and_probe`
//! CRR.3 `the_live_check_is_reobserved`
//! CRR.4 `an_unreproducible_live_check_is_refused`
//! CRR.5 `a_closure_without_delivery_evidence_is_refused`
//!
//! The GitHub API, the registry and the live check are stubs (`support::{GitHubStub,
//! RegistryStub, ProbeStub}`). The close action reads the GitHub token and base from the
//! transport (`config_with_github`), and the registry source from the chartered project row's
//! `meta`, never the process environment.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const REVIEWER: &str = support::REVIEWER;
const RUN_ID: &str = "run-1480";
const HEAD: &str = "abcdef1";
const MERGE_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// The digest the deploy and the live check record; every source serves it unless a scenario
/// deliberately makes one disagree.
const DIGEST: &str = "sha256:serving";
const REGISTRY_REPO: &str = "nonagenticai/conveyor";
const REGISTRY_REFERENCE: &str = "latest";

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
        (400..500).contains(&status),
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
    // Kept alive for the close action's calls; the scenarios that inspect them read the
    // observations from the closure instead.
    _registry: support::RegistryStub,
    probe: support::ProbeStub,
}

/// Drive one development project to the live check. The close is the caller's call, so each
/// scenario chooses whether the run exists and what the compare answers.
async fn prepared(compare: &str) -> Prepared {
    prepared_with(compare, DIGEST, 200, DIGEST).await
}

/// [`prepared`] with the registry and probe answers a scenario needs. The deploy and live check
/// always record [`DIGEST`]; a scenario makes a source disagree with it deliberately.
async fn prepared_with(
    compare: &str,
    registry_digest: &str,
    probe_status: u16,
    probe_digest: &str,
) -> Prepared {
    let probe = support::ProbeStub::start(probe_status, probe_digest).await;
    prepared_with_probe(compare, registry_digest, probe).await
}

/// [`prepared_with`] with an already-started probe, for scenarios whose response body is
/// deliberately not the stub's JSON digest.
async fn prepared_with_probe(
    compare: &str,
    registry_digest: &str,
    probe: support::ProbeStub,
) -> Prepared {
    let pg = support::Pg::fresh().await;
    let github = support::GitHubStub::start(compare).await;
    let registry =
        support::RegistryStub::start(REGISTRY_REPO, REGISTRY_REFERENCE, registry_digest).await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &github.base)).await;

    let created = ok(
        &running,
        ALICE,
        "development_projects.charter",
        json!({
            "title": format!("Closure receipt {}", Uuid::now_v7().simple()),
            "repo": REGISTRY_REPO,
            "lane": format!("issue/1764-{}", Uuid::now_v7().simple()),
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
        json!({"name": "issue/1764-closure-digest-live-check", "base": "main"}),
    )
    .await;
    record(
        &running,
        &dev,
        "pull_request",
        json!({
            "number": 1764,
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
            // #1764: the URL the close re-observes.
            "check_url": probe.check_url(),
        }),
    )
    .await;

    // #1764: the registry source is tenant data on the chartered project row, sealed as a tenant
    // secret; it is never an action input.
    support::point_receipt_sources(
        &pg,
        seeded.tenant,
        &dev,
        &registry.base,
        REGISTRY_REPO,
        REGISTRY_REFERENCE,
    )
    .await;

    Prepared {
        pg,
        github,
        running,
        seeded,
        dev,
        _registry: registry,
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

/// @verify=CR.1 — a fabricated run id is refused, and no closure is written.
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

/// @verify=CRR.1 — a digest the registry does not serve is refused, and no closure is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unserved_digest_is_refused() {
    // The deploy and the live check record DIGEST; the registry serves a different manifest.
    let p = prepared_with("ahead", "sha256:registry-other", 200, DIGEST).await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("digest_not_in_registry"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(DIGEST),
        "the refusal names the recorded digest: {body}"
    );
    assert!(
        detail.contains("sha256:registry-other"),
        "the refusal names the observed manifest: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

/// @verify=CRR.2 — a digest both sources serve resolves, and the observed values are recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_digest_resolves_to_the_registry_and_probe() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let closure = ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(closure["deployed_digest"], json!(DIGEST), "{closure}");
    assert_eq!(
        closure["closure"]["registry_digest"],
        json!(DIGEST),
        "the registry manifest the close observed: {closure}"
    );
    assert_eq!(
        closure["closure"]["serving_digest"],
        json!(DIGEST),
        "the probe digest the close observed: {closure}"
    );

    let stored = stored_closure(&p).await;
    assert_eq!(stored["registry_digest"], json!(DIGEST), "{stored}");
    assert_eq!(stored["serving_digest"], json!(DIGEST), "{stored}");
}

/// @verify=CRR.3 — the live check is re-observed and its status, digest and time are stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_live_check_is_reobserved() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    let stored = stored_closure(&p).await;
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
        "the close actually re-observed the live check"
    );
}

/// @verify=CRR.4 — a live check that answers a different digest is refused and named.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreproducible_live_check_is_refused() {
    // The registry agrees with the recorded digest; the probe serves a different one.
    let p = prepared_with("ahead", DIGEST, 200, "sha256:not-serving").await;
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

    // A 200 body that merely contains the digest — not a JSON `digest`, no
    // `Docker-Content-Digest` header — is not an observation: the close must be refused.
    let echo_probe =
        support::ProbeStub::start_with_body(200, &format!("deployed image {DIGEST} on the node"))
            .await;
    let q = prepared_with_probe("ahead", DIGEST, echo_probe).await;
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
    assert_eq!(
        closure_count(&q).await,
        0,
        "a body that only mentions the digest does not close"
    );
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
