//! #3002 P3 S5 — the seeded development project carries a real `proof_policy`.
//!
//! `seed_programme` charters the seeded `T6` project ("Development project", issue #80) for a
//! tenant with a member and pins `proof_policy` to `docs/SPEC_V2.md` with `required: true`.
//! The seed is idempotent and never rewrites a charter or policy that already exists.
//!
//! On that seeded unit the Definition of done behaves exactly as the charter policy selects:
//! required refuses the close without a valid certificate (the typed `gate_evidence_missing`
//! refusal), advisory records the missing certificate in the closure and lets the close proceed.
//! A certificate recorded against the engine-derived unit facts then closes the required unit.
//!
//! `cargo test -p conveyor-actions --test proof_seed_policy`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

use support::proof;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;
    (pg, seeded)
}

/// One joined `proof_policy` + `development_project` row read by [`seeded_unit`].
type SeededPolicyRow = (Uuid, bool, String, String, String, Option<String>, String);

/// The seeded `T6` unit: its charter id, what the policy pinned, and the unit fixture the
/// shared proof helpers drive.
async fn seeded_unit(pg: &support::Pg, seeded: &support::Seeded) -> proof::Unit {
    conveyor_store::seed_programme::seed_programme(&pg.super_pool, Some("dev-a"))
        .await
        .expect("the programme seed");
    let rows: Vec<SeededPolicyRow> = sqlx::query_as(
        "SELECT d.id, p.required, p.spec_name, p.spec_sha256, p.required_link_grade,
                d.issue_ref, d.lane
           FROM proof_policy p
           JOIN development_project d ON d.id = p.development_project_id
           JOIN project pr ON pr.id = d.project_id
          WHERE p.tenant_id = $1 AND pr.key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(conveyor_store::seed_programme::SEEDED_DEVELOPMENT_PROJECT_KEY)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the seeded proof policy");
    assert_eq!(rows.len(), 1, "exactly one seeded proof policy");
    let (development_project_id, required, spec_name, spec_sha256, grade, issue_ref, lane) =
        rows.into_iter().next().expect("one row");
    let issue_ref = issue_ref.expect("the seeded unit names its GitHub issue");
    assert!(required, "the seeded policy requires the unit certificate");
    assert_eq!(
        spec_name,
        conveyor_store::seed_programme::SEEDED_PROOF_SPEC_NAME
    );
    assert_eq!(
        spec_sha256,
        conveyor_store::seed_programme::seeded_proof_spec_sha256()
    );
    assert_eq!(
        spec_sha256,
        conveyor_actions::proof::render::sha256_hex(include_bytes!("../../../docs/SPEC_V2.md")),
        "the seeded pin is the digest of the embedded specification"
    );
    assert_eq!(
        grade, "assumed",
        "the seed's floor is the weakest honest grade"
    );
    proof::Unit {
        development_project_id: development_project_id.to_string(),
        issue_ref,
        lane,
        head_sha: format!("{:040x}", Uuid::now_v7().as_u128()),
        digest: format!("sha256:{}", Uuid::now_v7().simple()),
    }
}

/// The seeded unit's implementer, read from the charter (never assumed from the fixture).
async fn seeded_implementer(pg: &support::Pg, development_project_id: &str) -> Uuid {
    sqlx::query_scalar("SELECT implementer_id FROM development_project WHERE id = $1")
        .bind(Uuid::parse_str(development_project_id).expect("a development project id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the seeded unit's implementer")
}

/// A seeded admin distinct from the implementer: `dev:reviewer` unless the seed made that
/// principal the implementer, in which case the second reviewer stands in.
async fn distinct_reviewer(pg: &support::Pg, implementer: Uuid) -> Uuid {
    let reviewer = support::reviewer_id(pg).await;
    let reviewer = if reviewer == implementer {
        support::reviewer_two_id(pg).await
    } else {
        reviewer
    };
    assert_ne!(
        implementer, reviewer,
        "the seeded implementer and reviewer must be distinct principals"
    );
    reviewer
}

async fn close(
    pg: &support::Pg,
    seeded: &support::Seeded,
    development_project_id: &str,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    let github = support::GitHubStub::start("ahead").await;
    if let Some((run_id, head)) =
        support::ci_evidence(pg, seeded.tenant, development_project_id).await
    {
        github.add_run(&run_id, "success", &head);
    }
    let _probe = support::seed_live_check_probe(pg, seeded.tenant, development_project_id).await;
    conveyor_actions::invoke_with_build(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "development_projects.close",
            seeded.user_id,
            json!({"development_project_id": development_project_id}),
            None,
        ),
        Default::default(),
        github.sources(),
    )
    .await
}

async fn toggle(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: Uuid,
    development_project_id: &str,
    change: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "development_projects.change_judging_surface",
            actor,
            json!({
                "development_project_id": development_project_id,
                "surface": "proof_policy",
                "change": change,
            }),
            None,
        ),
    )
    .await
}

/// The seeded policy is real, pinned to the embedded specification, and idempotent: a second
/// seed creates no second charter or policy and never rewrites the first.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_development_project_carries_a_real_proof_policy() {
    let (pg, seeded) = fixture().await;
    let _unit = seeded_unit(&pg, &seeded).await;

    let second = conveyor_store::seed_programme::seed_programme(&pg.super_pool, Some("dev-a"))
        .await
        .expect("the second programme seed");
    assert_eq!(second[0].1.created, 0, "a re-seed creates nothing");
    assert_eq!(second[0].1.updated, 0, "a re-seed updates nothing");
    let policies: i64 =
        sqlx::query_scalar("SELECT count(*) FROM proof_policy WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the proof policies");
    assert_eq!(policies, 1, "one seeded policy, never duplicated");
}

/// Required mode: the seeded unit refuses close without a certificate, and opens once the
/// certificate over the engine-derived facts is recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_required_policy_refuses_close_until_certified() {
    let (pg, seeded) = fixture().await;
    let unit = seeded_unit(&pg, &seeded).await;
    proof::drive_unit_to_live(&pg, &seeded, &unit).await;

    let refused = close(&pg, &seeded, &unit.development_project_id)
        .await
        .expect_err("a required seeded unit cannot close without its certificate");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "gate_evidence_missing", "{refused:?}");
    assert!(
        refused.detail.contains("lean_proof"),
        "the refusal names the missing kind: {refused:?}"
    );

    let (_proof_id, _digest) = proof::record_unit(&pg, &seeded, &unit).await;
    let closed = close(&pg, &seeded, &unit.development_project_id)
        .await
        .expect("the certified seeded unit closes");
    assert_eq!(closed.status, 201, "{}", closed.body);
    let dod = &output(&closed.body)["closure"]["dod"];
    assert_eq!(dod["required"], true);
    assert_eq!(dod["lean_proof"], "proven");
}

/// Advisory mode: a different principal may loosen `required`; the closure then reports the
/// missing certificate and proceeds. A re-seed never overwrites that change.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_policy_can_be_advisory_and_reports_the_missing_certificate() {
    let (pg, seeded) = fixture().await;
    let unit = seeded_unit(&pg, &seeded).await;
    let implementer = seeded_implementer(&pg, &unit.development_project_id).await;
    let reviewer = distinct_reviewer(&pg, implementer).await;

    let admitted = toggle(
        &pg,
        &seeded,
        reviewer,
        &unit.development_project_id,
        json!({"required": false}),
    )
    .await
    .expect("the reviewer may loosen the requirement");
    assert_eq!(admitted.status, 200, "{}", admitted.body);

    // The seed preserves a charter's policy: the loosened flag is not rewritten back to true.
    conveyor_store::seed_programme::seed_programme(&pg.super_pool, Some("dev-a"))
        .await
        .expect("the re-seed");
    let required: bool = sqlx::query_scalar(
        "SELECT required FROM proof_policy
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&unit.development_project_id).expect("a development project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the policy");
    assert!(!required, "the seed never rewrites an existing policy");

    proof::drive_unit_to_live(&pg, &seeded, &unit).await;
    let closed = close(&pg, &seeded, &unit.development_project_id)
        .await
        .expect("an advisory seeded unit closes");
    assert_eq!(closed.status, 201, "{}", closed.body);
    let dod = &output(&closed.body)["closure"]["dod"];
    assert_eq!(dod["required"], false);
    assert_eq!(dod["lean_proof"], "missing");
}
