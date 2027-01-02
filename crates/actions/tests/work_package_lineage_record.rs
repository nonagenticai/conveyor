//! Record-side work-package lineage actions (ADR 0043, conveyor#3835).
//!
//! `wbs.dependencies_set` / `wbs.dependencies_list` (typed WBS dependency edges), the typed
//! `work_package_acceptance/v1` binding on `wbs.update status=accepted`, and
//! `programme_definition_jobs.set` (the four programme-definition governance jobs).
//!
//! `cargo test -p conveyor-actions --test integration work_package_lineage_record`.

use crate::support;
use conveyor_actions::{ActionError, InvokeOutcome, Precondition};
use serde_json::{Value, json};
use support::work_package::{
    call, create_card_of_type, fixture, output, put_spec, request, request_with, text,
};
use uuid::Uuid;

async fn project_and_board(pg: &support::Pg, seeded: &support::Seeded) -> (String, String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Lineage record {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the project");
    assert_eq!(created.status, 201, "{}", created.body);
    let project = text(output(&created.body), "id");
    let view = call(
        pg,
        seeded,
        request(seeded.user_id, "projects.get", json!({"id": project})),
    )
    .await
    .expect("read the project");
    assert_eq!(view.status, 200, "{}", view.body);
    let board = text(&output(&view.body)["boards"][0], "id");
    let board_view = call(
        pg,
        seeded,
        request(seeded.user_id, "boards.get", json!({"id": board})),
    )
    .await
    .expect("read the board");
    assert_eq!(board_view.status, 200, "{}", board_view.body);
    let active = output(&board_view.body)["lists"]
        .as_array()
        .expect("the board's lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| text(&row["list"], "id"))
        .expect("an active lane");
    (project, board, active)
}

/// A `Feature` with one scenario per `@verify` id.
fn feature(verify_ids: &[&str]) -> String {
    verify_ids
        .iter()
        .fold("Feature: the work package\n".to_owned(), |text, id| {
            format!(
                "{text}\n  @verify={id}\n  Scenario: {id} holds\n    Given a work package\n    \
                 When the PR merges\n    Then the node is accepted\n"
            )
        })
}

async fn create_work_package(pg: &support::Pg, seeded: &support::Seeded) -> (String, i64) {
    create_work_package_with(pg, seeded, &[]).await
}

/// A work package whose card carries one scenario per id; with no ids it carries no scenarios.
async fn create_work_package_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    verify_ids: &[&str],
) -> (String, i64) {
    let (project, board, active) = project_and_board(pg, seeded).await;
    let (card, _card_version) = create_card_of_type(pg, seeded, &board, &active, "feature").await;
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "wbs.create",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": format!("Work package {}", Uuid::now_v7().simple()),
                "card_id": card,
            }),
        ),
    )
    .await
    .expect("create the work package");
    assert_eq!(created.status, 201, "{}", created.body);
    if !verify_ids.is_empty() {
        let spec = put_spec(pg, seeded, &card, &feature(verify_ids), None).await;
        assert_eq!(spec.status, 200, "{}", spec.body);
    }
    let id = text(output(&created.body), "id");
    let version = output(&created.body)["version"].as_i64().unwrap_or(1);
    (id, version)
}

fn merge_sha() -> String {
    "0123456789abcdef0123456789abcdef01234567".to_owned()
}

fn other_sha() -> String {
    "fedcba9876543210fedcba9876543210fedcba98".to_owned()
}

fn head_sha() -> String {
    "89abcdef0123456789abcdef0123456789abcdef".to_owned()
}

fn work_package_body(work_package: &str, verify_id: &str) -> String {
    format!(
        "## Programme\n\n| Field | Value |\n|---|---|\n| Work package | `wp:{work_package}` |\n\n\
         ## Acceptance criteria\n\n```gherkin\n@verify={verify_id}\nScenario: accepted\n  \
         Given a work package\n  When the PR merges\n  Then the node is accepted\n```\n"
    )
}

fn acceptance_record(
    work_package: &str,
    pr_number: i64,
    merge_sha: &str,
    scenarios: Value,
) -> Value {
    json!({
        "schema": "work_package_acceptance/v1",
        "work_package_id": work_package,
        "status": "accepted",
        "evidence": {
            "pr_number": pr_number,
            "merge_sha": merge_sha,
            "scenarios": scenarios,
        }
    })
}

async fn seed_repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar("INSERT INTO repository (tenant_id, url) VALUES ($1, $2) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(format!(
            "https://github.com/nonagenticai/conveyor#{}",
            Uuid::now_v7().simple()
        ))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the repository")
}

#[allow(clippy::too_many_arguments)]
async fn seed_pull_request(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository: Uuid,
    number: i64,
    body: &str,
    head_ref: &str,
    state: &str,
    merged: bool,
    merge_commit_sha: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO github_pull_request_fact
            (tenant_id, repository_id, github_id, number, title, body, state, head_ref, head_sha,
             base_ref, merged, merged_at, merge_commit_sha, html_url)
         VALUES ($1, $2, $3, $4, 'Work-package PR', $5, $6, $7, $8, 'main', $9,
                 CASE WHEN $9 THEN now() ELSE NULL END, $10, 'https://example.invalid/pr')
         ON CONFLICT (tenant_id, repository_id, number) DO UPDATE
            SET body = EXCLUDED.body, state = EXCLUDED.state, head_ref = EXCLUDED.head_ref,
                merged = EXCLUDED.merged, merged_at = EXCLUDED.merged_at,
                merge_commit_sha = EXCLUDED.merge_commit_sha",
    )
    .bind(seeded.tenant_id)
    .bind(repository)
    .bind(number + 1000)
    .bind(number)
    .bind(body)
    .bind(state)
    .bind(head_ref)
    .bind(head_sha())
    .bind(merged)
    .bind(merge_commit_sha)
    .execute(&pg.super_pool)
    .await
    .expect("insert the pull request fact");
}

async fn attempt_accept(
    pg: &support::Pg,
    seeded: &support::Seeded,
    work_package: &str,
    version: i64,
    evidence: Value,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "wbs.update",
            json!({"id": work_package, "status": "accepted", "evidence": evidence}),
            Some(Precondition::Version(version)),
        ),
    )
    .await
}

/// @verify=WPLREC.1.1 — typed `needs` edges are set, listed in both directions and replaced.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wbs_dependency_edges_set_and_list_round_trip() {
    let (pg, seeded) = fixture().await;
    let (from, _) = create_work_package(&pg, &seeded).await;
    let (a, _) = create_work_package(&pg, &seeded).await;
    let (b, _) = create_work_package(&pg, &seeded).await;

    let set = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({
                "id": from,
                "edges": [{"to": a, "kind": "needs"}, {"to": b}]
            }),
        ),
    )
    .await
    .expect("set the dependency edges");
    assert_eq!(set.status, 200, "{}", set.body);
    let edges = output(&set.body).as_array().expect("edges array");
    assert_eq!(edges.len(), 2, "{}", set.body);
    assert!(
        edges.iter().all(|edge| edge["kind"] == "needs"),
        "the absent kind defaults to needs: {}",
        set.body
    );
    assert!(edges.iter().any(|edge| edge["to_node"] == a.as_str()));
    assert!(edges.iter().any(|edge| edge["to_node"] == b.as_str()));

    let outward = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.dependencies_list", json!({"id": from})),
    )
    .await
    .expect("list the outgoing edges");
    assert_eq!(outward.status, 200, "{}", outward.body);
    assert_eq!(
        output(&outward.body)["items"].as_array().map(Vec::len),
        Some(2),
        "{}",
        outward.body
    );

    let inward = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.dependencies_list", json!({"id": a})),
    )
    .await
    .expect("list the incoming edges");
    assert_eq!(inward.status, 200, "{}", inward.body);
    let rows = output(&inward.body)["items"]
        .as_array()
        .expect("the edge items");
    assert_eq!(rows.len(), 1, "{}", inward.body);
    assert_eq!(rows[0]["from_node"], from.as_str());
    assert_eq!(rows[0]["to_node"], a.as_str());

    // A later set replaces the node's outgoing edges and leaves the other node's edges alone.
    let replaced = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": from, "edges": [{"to": b, "kind": "needs"}]}),
        ),
    )
    .await
    .expect("replace the dependency edges");
    assert_eq!(replaced.status, 200, "{}", replaced.body);
    assert_eq!(output(&replaced.body).as_array().map(Vec::len), Some(1));
    let after = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.dependencies_list", json!({"id": from})),
    )
    .await
    .expect("list the replaced edges");
    let items = output(&after.body)["items"]
        .as_array()
        .expect("the edge items");
    assert_eq!(items.len(), 1, "{}", after.body);
    assert_eq!(items[0]["to_node"], b.as_str());
}

/// @verify=WPLREC.1.2 — self, duplicate, unknown-kind, unresolved and cyclic edges are refused
/// with the node's previous edges intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wbs_dependency_edges_refuse_self_duplicate_unknown_and_cycles() {
    let (pg, seeded) = fixture().await;
    let (a, _) = create_work_package(&pg, &seeded).await;
    let (b, _) = create_work_package(&pg, &seeded).await;
    let (c, _) = create_work_package(&pg, &seeded).await;

    let first = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": a, "edges": [{"to": b, "kind": "needs"}]}),
        ),
    )
    .await
    .expect("record the base edge");
    assert_eq!(first.status, 200, "{}", first.body);

    let self_edge = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": a, "edges": [{"to": a, "kind": "needs"}]}),
        ),
    )
    .await
    .expect_err("a self-edge is refused");
    assert_eq!(self_edge.status, 422, "{}", self_edge.detail);
    assert_eq!(self_edge.errors[0].code, "self_dependency");

    let duplicate = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": a, "edges": [{"to": c}, {"to": c, "kind": "needs"}]}),
        ),
    )
    .await
    .expect_err("a duplicate edge is refused");
    assert_eq!(duplicate.status, 422, "{}", duplicate.detail);
    assert_eq!(duplicate.errors[0].code, "duplicate_dependency");

    let unknown_kind = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": a, "edges": [{"to": c, "kind": "requires"}]}),
        ),
    )
    .await
    .expect_err("an unknown kind is refused");
    assert_eq!(unknown_kind.status, 422, "{}", unknown_kind.detail);
    assert_eq!(unknown_kind.errors[0].code, "unknown_kind");

    let unresolved = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": a, "edges": [{"to": Uuid::now_v7(), "kind": "needs"}]}),
        ),
    )
    .await
    .expect_err("an absent target node is refused");
    assert_eq!(unresolved.status, 422, "{}", unresolved.detail);
    assert_eq!(unresolved.errors[0].code, "wbs_dependency_unresolved");

    let cycle = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "wbs.dependencies_set",
            json!({"id": b, "edges": [{"to": a, "kind": "needs"}]}),
        ),
    )
    .await
    .expect_err("a cycle is refused");
    assert_eq!(cycle.status, 409, "{}", cycle.detail);
    assert_eq!(cycle.code, "dependency_cycle");

    let unchanged = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.dependencies_list", json!({"id": a})),
    )
    .await
    .expect("list after the refusals");
    let items = output(&unchanged.body)["items"]
        .as_array()
        .expect("the edge items");
    assert_eq!(items.len(), 1, "{}", unchanged.body);
    assert_eq!(items[0]["to_node"], b.as_str());

    let no_partial = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.dependencies_list", json!({"id": b})),
    )
    .await
    .expect("list the cycle's source after the refusal");
    let remaining = output(&no_partial.body)["items"]
        .as_array()
        .expect("the edge items");
    assert_eq!(
        remaining.len(),
        1,
        "the refused cycle wrote an edge: {}",
        no_partial.body
    );
    assert_eq!(remaining[0]["from_node"], a.as_str());
    assert_eq!(remaining[0]["to_node"], b.as_str());
}

/// @verify=WPLREC.2.1 — a work package is accepted on its merged PR, merge SHA and receipts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn work_package_acceptance_binds_to_merged_pr_merge_sha_and_receipts() {
    let (pg, seeded) = fixture().await;
    let (wp, version) = create_work_package(&pg, &seeded).await;
    let sha = merge_sha();
    let repository = seed_repository(&pg, &seeded).await;
    let wp8: String = wp.chars().take(8).collect();
    let body = work_package_body(&wp, "WPLREC.ACCEPT.1");
    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        &body,
        &format!("wp/T0-{wp8}-acceptance"),
        "closed",
        true,
        Some(&sha),
    )
    .await;
    let acceptance = acceptance_record(
        &wp,
        4242,
        &sha,
        json!({"WPLREC.ACCEPT.1": {"result": "pass", "sha": sha}}),
    );

    let accepted = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "wbs.update",
            json!({"id": wp, "status": "accepted", "evidence": acceptance}),
            Some(Precondition::Version(version)),
        ),
    )
    .await
    .expect("accept the work package");
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    assert_eq!(
        output(&accepted.body)["status"],
        "accepted",
        "{}",
        accepted.body
    );
    assert_eq!(
        output(&accepted.body)["evidence"]["schema"],
        "work_package_acceptance/v1",
        "the typed record is stored on the node: {}",
        accepted.body
    );

    let next_version = output(&accepted.body)["version"]
        .as_i64()
        .unwrap_or(version + 1);
    let again = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "wbs.update",
            json!({"id": wp, "status": "accepted", "evidence": acceptance}),
            Some(Precondition::Version(next_version)),
        ),
    )
    .await
    .expect_err("a work package may be accepted only once");
    assert_eq!(again.status, 409, "{}", again.detail);
    assert_eq!(again.code, "work_package_already_accepted");
}

/// @verify=WPLREC.2.4 — every package listed by the one merged PR of its project is accepted on
/// that merge commit, and the shared first 8 characters of an id identify no package.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_project_pr_accepts_each_listed_package_and_no_other() {
    let (pg, seeded) = fixture().await;
    let (first, first_version) = create_work_package(&pg, &seeded).await;
    let (second, second_version) = create_work_package(&pg, &seeded).await;
    let (unlisted, unlisted_version) = create_work_package(&pg, &seeded).await;
    let sha = merge_sha();
    let repository = seed_repository(&pg, &seeded).await;
    let body = format!(
        "Rolls-up: project T0\n\n{}\n{}",
        work_package_body(&first, "WPLREC.ACCEPT.1"),
        work_package_body(&second, "WPLREC.ACCEPT.2"),
    );
    let unlisted8: String = unlisted.chars().take(8).collect();
    let first8: String = first.chars().take(8).collect();
    // The head carries the unlisted package's first 8 characters: that is no identity.
    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4250,
        &body,
        &format!("wp/T0-{unlisted8}-project"),
        "closed",
        true,
        Some(&sha),
    )
    .await;
    // An open PR of another package whose branch starts with the first package's 8 characters.
    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4251,
        &work_package_body(&unlisted, "WPLREC.ACCEPT.3"),
        &format!("wp/T0-{first8}-sibling"),
        "open",
        false,
        None,
    )
    .await;
    let receipts = json!({
        "WPLREC.ACCEPT.1": {"result": "pass", "sha": sha},
        "WPLREC.ACCEPT.2": {"result": "pass", "sha": sha},
    });

    let refused = attempt_accept(
        &pg,
        &seeded,
        &unlisted,
        unlisted_version,
        acceptance_record(&unlisted, 4250, &sha, receipts.clone()),
    )
    .await
    .expect_err("a package the project PR does not list is refused");
    assert_eq!(refused.errors[0].code, "acceptance_pr_wrong_wp");

    let partial = attempt_accept(
        &pg,
        &seeded,
        &first,
        first_version,
        acceptance_record(
            &first,
            4250,
            &sha,
            json!({"WPLREC.ACCEPT.1": {"result": "pass", "sha": sha}}),
        ),
    )
    .await
    .expect_err("a project PR with an unproven scenario accepts no package");
    assert_eq!(partial.errors[0].code, "scenario_receipt_missing");

    for (package, version) in [(&first, first_version), (&second, second_version)] {
        let accepted = attempt_accept(
            &pg,
            &seeded,
            package,
            version,
            acceptance_record(package, 4250, &sha, receipts.clone()),
        )
        .await
        .expect("each listed package is accepted on the one merge commit");
        assert_eq!(accepted.status, 200, "{}", accepted.body);
        assert_eq!(output(&accepted.body)["status"], "accepted");
    }
}

/// @verify=WPLREC.2.2 — untyped, missing, unmerged, wrong-SHA, unreceipted and open-sibling
/// acceptances are refused and the node stays open.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn work_package_acceptance_refuses_untyped_unmerged_and_unreceipted() {
    let (pg, seeded) = fixture().await;
    let (wp, version) = create_work_package(&pg, &seeded).await;
    let sha = merge_sha();
    let wrong_sha = other_sha();
    let repository = seed_repository(&pg, &seeded).await;
    let wp8: String = wp.chars().take(8).collect();

    let missing = attempt_accept(&pg, &seeded, &wp, version, json!({}))
        .await
        .expect_err("missing evidence is refused");
    assert_eq!(missing.status, 422, "{}", missing.detail);
    assert_eq!(missing.errors[0].code, "work_package_acceptance_required");

    let legacy = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        json!(["doc:proof", "test:pass"]),
    )
    .await
    .expect_err("legacy array evidence is refused");
    assert_eq!(legacy.errors[0].code, "work_package_acceptance_required");

    let wrong_schema = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        json!({
            "schema": "work_package_acceptance/v0",
            "work_package_id": wp,
            "status": "accepted",
            "evidence": {"pr_number": 4242, "merge_sha": sha, "scenarios": {}}
        }),
    )
    .await
    .expect_err("a wrong schema is refused");
    assert_eq!(
        wrong_schema.errors[0].code,
        "work_package_acceptance_required"
    );

    let wrong_wp = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        acceptance_record(
            &Uuid::now_v7().to_string(),
            4242,
            &sha,
            json!({"WPLREC.ACCEPT.1": {"result": "pass", "sha": sha}}),
        ),
    )
    .await
    .expect_err("another work package's acceptance is refused");
    assert_eq!(wrong_wp.errors[0].code, "acceptance_wrong_work_package");

    let missing_merge_sha = attempt_accept(&pg, &seeded, &wp, version, json!({
        "schema": "work_package_acceptance/v1",
        "work_package_id": wp,
        "status": "accepted",
        "evidence": {"pr_number": 4242, "scenarios": {"WPLREC.ACCEPT.1": {"result": "pass", "sha": sha}}}
    }))
    .await
    .expect_err("a missing merge SHA is refused");
    assert_eq!(
        missing_merge_sha.errors[0].code,
        "acceptance_merge_sha_missing"
    );

    let missing_scenarios = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        json!({
            "schema": "work_package_acceptance/v1",
            "work_package_id": wp,
            "status": "accepted",
            "evidence": {"pr_number": 4242, "merge_sha": sha, "scenarios": {}}
        }),
    )
    .await
    .expect_err("no receipts is refused");
    assert_eq!(
        missing_scenarios.errors[0].code,
        "acceptance_scenarios_missing"
    );

    let failed_receipt = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        acceptance_record(
            &wp,
            4242,
            &sha,
            json!({"WPLREC.ACCEPT.1": {"result": "fail", "sha": sha}}),
        ),
    )
    .await
    .expect_err("a failed receipt is refused");
    assert_eq!(failed_receipt.errors[0].code, "scenario_receipt_failed");

    let stale_receipt = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        acceptance_record(
            &wp,
            4242,
            &sha,
            json!({"WPLREC.ACCEPT.1": {"result": "pass", "sha": wrong_sha}}),
        ),
    )
    .await
    .expect_err("a stale-SHA receipt is refused");
    assert_eq!(
        stale_receipt.errors[0].code,
        "scenario_receipt_sha_mismatch"
    );

    let base = acceptance_record(
        &wp,
        4242,
        &sha,
        json!({"WPLREC.ACCEPT.1": {"result": "pass", "sha": sha}}),
    );
    let not_found = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("a PR absent from the synced facts is refused");
    assert_eq!(not_found.errors[0].code, "acceptance_pr_not_found");

    let body = work_package_body(&wp, "WPLREC.ACCEPT.1");
    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        &body,
        "feature/unmerged",
        "open",
        false,
        None,
    )
    .await;
    let not_merged = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("an unmerged PR is refused");
    assert_eq!(not_merged.errors[0].code, "acceptance_pr_not_merged");

    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        &body,
        "feature/merged-elsewhere",
        "closed",
        true,
        Some(&wrong_sha),
    )
    .await;
    let sha_mismatch = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("a wrong merge SHA is refused");
    assert_eq!(sha_mismatch.errors[0].code, "acceptance_merge_sha_mismatch");

    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        "@verify=WPLREC.ACCEPT.1\nScenario: no work package identity\n",
        "feature/other",
        "closed",
        true,
        Some(&sha),
    )
    .await;
    let wrong_wp_pr = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("a PR for another work package is refused");
    assert_eq!(wrong_wp_pr.errors[0].code, "acceptance_pr_wrong_wp");

    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        &format!("## Programme\n\n| Field | Value |\n|---|---|\n| Work package | `wp:{wp}` |\n"),
        &format!("wp/T0-{wp8}-acceptance"),
        "closed",
        true,
        Some(&sha),
    )
    .await;
    let scenarios_absent = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("a PR with no @verify scenarios is refused");
    assert_eq!(
        scenarios_absent.errors[0].code,
        "acceptance_scenarios_absent"
    );

    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4242,
        &body,
        &format!("wp/T0-{wp8}-acceptance"),
        "closed",
        true,
        Some(&sha),
    )
    .await;
    let missing_receipt = attempt_accept(
        &pg,
        &seeded,
        &wp,
        version,
        acceptance_record(
            &wp,
            4242,
            &sha,
            json!({"OTHER.SCENARIO": {"result": "pass", "sha": sha}}),
        ),
    )
    .await
    .expect_err("a receipt for another scenario is refused");
    assert_eq!(missing_receipt.errors[0].code, "scenario_receipt_missing");

    seed_pull_request(
        &pg,
        &seeded,
        repository,
        4243,
        &work_package_body(&wp, "WPLREC.ACCEPT.2"),
        &format!("wp/T0-{wp8}-sibling"),
        "open",
        false,
        None,
    )
    .await;
    let open_sibling = attempt_accept(&pg, &seeded, &wp, version, base.clone())
        .await
        .expect_err("an open sibling PR blocks acceptance");
    assert_eq!(
        open_sibling.errors[0].code,
        "acceptance_open_work_package_pr"
    );

    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "wbs.get", json!({"id": wp})),
    )
    .await
    .expect("read the refused node");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(output(&read.body)["status"], "open", "{}", read.body);
}

/// A second work package whose id shares its first eight characters with `first`, as the ids of
/// work packages made within the same minute do. It sits in the same project or in its own.
async fn sibling_of(
    pg: &support::Pg,
    seeded: &support::Seeded,
    first: &str,
    same_project: bool,
    verify_ids: &[&str],
) -> (String, i64) {
    let (made, _) = create_work_package_with(pg, seeded, verify_ids).await;
    let id = format!("{}{}", &first[..8], &Uuid::new_v4().to_string()[8..]);
    let version: i64 = sqlx::query_scalar(
        "UPDATE wbs_node SET id = $2::uuid,
                project_id = CASE WHEN $4 THEN
                    (SELECT f.project_id FROM wbs_node f WHERE f.id = $3::uuid)
                    ELSE project_id END
          WHERE id = $1::uuid RETURNING version",
    )
    .bind(&made)
    .bind(&id)
    .bind(first)
    .bind(same_project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("give the sibling its id");
    (id, version)
}

/// A PR body that names `work_packages` by their full ids and carries `verify_ids`.
fn delivery_body(work_packages: &[&str], verify_ids: &[&str]) -> String {
    let named: String = work_packages
        .iter()
        .map(|id| format!("| Work package | `wp:{id}` |\n"))
        .collect();
    format!(
        "## Programme\n\n| Field | Value |\n|---|---|\n{named}\n## Acceptance criteria\n\n\
         ```gherkin\n{}```\n",
        feature(verify_ids)
    )
}

/// One tenant's repository, its PRs and what an acceptance on them answers.
struct Delivery {
    pg: support::Pg,
    seeded: support::Seeded,
    repository: Uuid,
}

impl Delivery {
    async fn start() -> Self {
        let (pg, seeded) = fixture().await;
        let repository = seed_repository(&pg, &seeded).await;
        Self {
            pg,
            seeded,
            repository,
        }
    }

    async fn merged(&self, body: &str, head: &str) {
        let sha = merge_sha();
        seed_pull_request(
            &self.pg,
            &self.seeded,
            self.repository,
            4242,
            body,
            head,
            "closed",
            true,
            Some(&sha),
        )
        .await;
    }

    async fn open(&self, body: &str, head: &str) {
        seed_pull_request(
            &self.pg,
            &self.seeded,
            self.repository,
            4243,
            body,
            head,
            "open",
            false,
            None,
        )
        .await;
    }

    /// Accept `wp` on PR 4242 with a passing receipt for each id: the rule the stored acceptance
    /// names, or the refusal's code.
    async fn accept(&self, (wp, version): &(String, i64), receipts: &[&str]) -> String {
        let sha = merge_sha();
        let receipts: serde_json::Map<String, Value> = receipts
            .iter()
            .map(|id| ((*id).to_owned(), json!({"result": "pass", "sha": sha})))
            .collect();
        let record = acceptance_record(wp, 4242, &sha, Value::Object(receipts));
        match attempt_accept(&self.pg, &self.seeded, wp, *version, record).await {
            Ok(outcome) if outcome.status == 200 => {
                text(&output(&outcome.body)["evidence"], "scenario_rule")
            }
            Ok(outcome) => panic!("{}: {}", outcome.status, outcome.body),
            Err(refused) => refused.errors[0].code.clone(),
        }
    }
}

const FIRST: &str = "WPID.FIRST.1";
const SECOND: &str = "WPID.SECOND.1";
/// The acceptance names the rule it applied: the scenarios on the card, or those of the PR.
const CARD: &str = "card";
const PULL_REQUEST: &str = "pull_request";

/// @verify=WPID.1 — a PR accepts the work package it names, not one that shares the start of its
/// id, in the same project or in another.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pr_counts_for_the_work_package_it_names() {
    for same_project in [true, false] {
        let delivery = Delivery::start().await;
        let (pg, seeded) = (&delivery.pg, &delivery.seeded);
        let first = create_work_package(pg, seeded).await;
        let second = sibling_of(pg, seeded, &first.0, same_project, &[]).await;
        let head = format!("wp/T0-{}-delivery", &first.0[..8]);
        delivery
            .merged(&delivery_body(&[&first.0], &[FIRST]), &head)
            .await;
        assert_eq!(
            delivery.accept(&second, &[FIRST]).await,
            "acceptance_pr_wrong_wp"
        );
        assert_eq!(delivery.accept(&first, &[FIRST]).await, PULL_REQUEST);
    }
}

/// An id in running text or in a quote is a mention, not a name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pr_does_not_count_for_a_work_package_it_only_mentions() {
    let delivery = Delivery::start().await;
    let (pg, seeded) = (&delivery.pg, &delivery.seeded);
    let named = create_work_package(pg, seeded).await;
    let mentioned = create_work_package(pg, seeded).await;
    let body = format!(
        "This builds on `wp:{id}`.\n\n> | Work package | `wp:{id}` |\n\n{}",
        delivery_body(&[&named.0], &[FIRST]),
        id = mentioned.0
    );
    delivery.merged(&body, "project/T0").await;
    assert_eq!(
        delivery.accept(&mentioned, &[FIRST]).await,
        "acceptance_pr_wrong_wp"
    );
    assert_eq!(delivery.accept(&named, &[FIRST]).await, PULL_REQUEST);

    // Nor does an open PR that mentions a work package hold it back.
    delivery.open(&body, "project/T0").await;
    delivery
        .merged(&delivery_body(&[&mentioned.0], &[SECOND]), "project/T0")
        .await;
    assert_eq!(delivery.accept(&mentioned, &[SECOND]).await, PULL_REQUEST);
}

/// @verify=WPID.2 — the full id is read from the body; a branch does not say which work package a
/// PR delivers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_pr_body_carries_the_full_id() {
    let delivery = Delivery::start().await;
    let wp = create_work_package(&delivery.pg, &delivery.seeded).await;
    let head = format!("wp/T0-{}-delivery", &wp.0[..8]);
    delivery.merged(&delivery_body(&[], &[FIRST]), &head).await;
    assert_eq!(
        delivery.accept(&wp, &[FIRST]).await,
        "acceptance_pr_id_missing"
    );

    // The same branch with the full id in the body: the work package is accepted.
    delivery
        .merged(&delivery_body(&[&wp.0], &[FIRST]), &head)
        .await;
    assert_eq!(delivery.accept(&wp, &[FIRST]).await, PULL_REQUEST);
}

/// @verify=WPID.3 — an open PR holds back the work package it names, and one that names none
/// holds back every work package its branch may mean.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_pr_concerns_the_work_package_it_names() {
    let delivery = Delivery::start().await;
    let (pg, seeded) = (&delivery.pg, &delivery.seeded);
    let first = create_work_package(pg, seeded).await;
    let second = sibling_of(pg, seeded, &first.0, true, &[]).await;
    let head = format!("wp/T0-{}-delivery", &first.0[..8]);
    delivery
        .merged(&delivery_body(&[&second.0], &[SECOND]), &head)
        .await;
    delivery.open(&delivery_body(&[], &[FIRST]), &head).await;
    assert_eq!(
        delivery.accept(&second, &[SECOND]).await,
        "acceptance_open_pr_id_missing"
    );
    // It lists the work package below some text: not named, but it may well deliver it.
    let unclear = format!(
        "## Work packages\n\nDelivers:\n\n| Node |\n|---|\n| `{}` |\n",
        second.0
    );
    delivery.open(&unclear, "project/T0").await;
    assert_eq!(
        delivery.accept(&second, &[SECOND]).await,
        "acceptance_open_pr_id_missing"
    );
    delivery
        .open(&delivery_body(&[&first.0], &[FIRST]), &head)
        .await;
    assert_eq!(delivery.accept(&second, &[SECOND]).await, PULL_REQUEST);
}

/// @verify=WPID.4 — a card that carries scenarios decides which ones count: each of them, and no
/// other. A card without scenarios leaves it to the PR. A card that cannot be read is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_is_accepted_on_its_own_scenarios() {
    const OTHER_HALF: &str = "WPID.FIRST.2";
    let delivery = Delivery::start().await;
    let (pg, seeded) = (&delivery.pg, &delivery.seeded);
    let wp = create_work_package_with(pg, seeded, &[FIRST, OTHER_HALF]).await;
    let all = [FIRST, OTHER_HALF, SECOND];
    for (carried, receipts, answer) in [
        (&all[..1], &all[..1], "acceptance_scenario_not_in_pr"),
        (&all[2..], &all[2..], "acceptance_scenario_not_in_pr"),
        (&all[..], &all[..1], "scenario_receipt_missing"),
        (&all[..], &all[..], "acceptance_scenario_not_own"),
    ] {
        delivery
            .merged(&delivery_body(&[&wp.0], carried), "project/T0")
            .await;
        assert_eq!(
            delivery.accept(&wp, receipts).await,
            answer,
            "{carried:?} {receipts:?}"
        );
    }

    let set_feature = async |feature: &str| {
        let changed = sqlx::query(
            "UPDATE work_package_spec SET feature = $2
              WHERE card_id = (SELECT card_id FROM wbs_node WHERE id = $1::uuid)",
        )
        .bind(&wp.0)
        .bind(feature)
        .execute(&pg.super_pool)
        .await
        .expect("change the stored scenarios");
        assert_eq!(changed.rows_affected(), 1);
    };
    for unreadable in [
        "Feature: no tag\n\n  Scenario: one\n    Given a\n    When b\n    Then c\n",
        "Feature: no scenario\n",
        "not Gherkin",
    ] {
        set_feature(unreadable).await;
        assert_eq!(
            delivery.accept(&wp, &all).await,
            "acceptance_card_unreadable",
            "{unreadable}"
        );
    }
    set_feature(&feature(&all[..2])).await;
    assert_eq!(delivery.accept(&wp, &all[..2]).await, CARD);

    // The accepting call cannot swap the card for one without scenarios.
    let swapped = create_work_package_with(pg, seeded, &[FIRST, OTHER_HALF]).await;
    let bare = create_work_package(pg, seeded).await;
    let card: Uuid = sqlx::query_scalar("SELECT card_id FROM wbs_node WHERE id = $1::uuid")
        .bind(&bare.0)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the other card");
    delivery
        .merged(&delivery_body(&[&swapped.0], &all), "project/T0")
        .await;
    let receipts: serde_json::Map<String, Value> = all
        .iter()
        .map(|id| {
            (
                (*id).to_owned(),
                json!({"result": "pass", "sha": merge_sha()}),
            )
        })
        .collect();
    let refused = call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "wbs.update",
            json!({
                "id": swapped.0,
                "status": "accepted",
                "card_id": card,
                "evidence": acceptance_record(
                    &swapped.0, 4242, &merge_sha(), Value::Object(receipts)
                ),
            }),
            Some(Precondition::Version(swapped.1)),
        ),
    )
    .await
    .expect_err("the card is swapped");
    assert_eq!(refused.errors[0].code, "acceptance_card_changed");

    delivery
        .merged(&delivery_body(&[&bare.0], &all), "project/T0")
        .await;
    assert_eq!(
        delivery.accept(&bare, &all[..2]).await,
        "scenario_receipt_missing"
    );
    assert_eq!(delivery.accept(&bare, &all).await, PULL_REQUEST);
}

/// @verify=WPID.5 — one PR may deliver several work packages, each accepted on its own scenarios;
/// one without scenarios on its card is accepted on all scenarios of the PR.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_pr_delivers_several_work_packages() {
    let delivery = Delivery::start().await;
    let (pg, seeded) = (&delivery.pg, &delivery.seeded);
    let first = create_work_package_with(pg, seeded, &[FIRST]).await;
    let second = sibling_of(pg, seeded, &first.0, true, &[SECOND]).await;
    let bare = sibling_of(pg, seeded, &first.0, true, &[]).await;
    let both = [FIRST, SECOND];
    delivery
        .merged(
            &delivery_body(&[&first.0, &second.0, &bare.0], &both),
            "project/T0",
        )
        .await;
    assert_eq!(
        delivery.accept(&first, &both).await,
        "acceptance_scenario_not_own"
    );
    assert_eq!(delivery.accept(&first, &[FIRST]).await, CARD);
    assert_eq!(delivery.accept(&second, &[SECOND]).await, CARD);
    assert_eq!(
        delivery.accept(&bare, &[FIRST]).await,
        "scenario_receipt_missing"
    );
    assert_eq!(delivery.accept(&bare, &both).await, PULL_REQUEST);
}

/// @verify=WPLREC.3.1 — the four programme-definition jobs are recorded idempotently.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_definition_jobs_set_records_the_four_jobs_idempotently() {
    let (pg, seeded) = fixture().await;
    let jobs = json!([
        {"key": "sro", "title": "Senior Responsible Owner", "family": "programme governance"},
        {"key": "bcm", "title": "Business Change Manager", "family": "programme governance"},
        {"key": "sponsoring_group", "title": "Sponsoring Group", "family": "programme governance"},
        {"key": "board", "title": "Programme Board", "family": "programme governance"}
    ]);
    let first = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": jobs}),
        ),
    )
    .await
    .expect("record the programme-definition jobs");
    assert_eq!(first.status, 200, "{}", first.body);
    let rows = output(&first.body).as_array().expect("rows array");
    assert_eq!(rows.len(), 4, "{}", first.body);
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
    assert_eq!(keys, vec!["bcm", "board", "sponsoring_group", "sro"]);
    assert!(
        rows.iter().all(|row| row["status"] == "active"),
        "{}",
        first.body
    );
    let industry = text(&rows[0], "industry_id");
    assert!(
        rows.iter()
            .all(|row| row["industry_id"] == industry.as_str()),
        "{}",
        first.body
    );
    let versions: Vec<i64> = rows
        .iter()
        .filter_map(|row| row["version"].as_i64())
        .collect();
    assert_eq!(versions.len(), 4, "{}", first.body);

    let second = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": jobs}),
        ),
    )
    .await
    .expect("repeat the programme-definition jobs");
    assert_eq!(second.status, 200, "{}", second.body);
    let second_rows = output(&second.body).as_array().expect("rows array");
    let second_versions: Vec<i64> = second_rows
        .iter()
        .filter_map(|row| row["version"].as_i64())
        .collect();
    assert_eq!(
        second_versions, versions,
        "an unchanged repeat bumps no version: {}",
        second.body
    );

    let updated = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": [
                {"key": "sro", "title": "Senior Responsible Owner", "family": "programme governance"},
                {"key": "bcm", "title": "Business Change Manager (BCM)", "family": "programme governance"},
                {"key": "sponsoring_group", "title": "Sponsoring Group", "family": "programme governance"},
                {"key": "board", "title": "Programme Board", "family": "programme governance"}
            ]}),
        ),
    )
    .await
    .expect("update one programme-definition job");
    assert_eq!(updated.status, 200, "{}", updated.body);
    let updated_rows = output(&updated.body).as_array().expect("rows array");
    let bcm = updated_rows
        .iter()
        .find(|row| row["key"] == "bcm")
        .expect("the bcm row");
    assert_eq!(bcm["title"], "Business Change Manager (BCM)");
    assert!(
        bcm["version"].as_i64().unwrap_or(0) > versions[0],
        "the changed job's version moved: {}",
        updated.body
    );

    let industry_key: String = sqlx::query_scalar(
        "SELECT key FROM industry WHERE tenant_id = $1 AND name = 'Programme governance'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the programme_governance industry");
    assert_eq!(industry_key, "programme_governance");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_catalogue
          WHERE tenant_id = $1 AND status = 'active'
            AND job_key IN ('sro', 'bcm', 'sponsoring_group', 'board')",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the programme-definition jobs");
    assert_eq!(count, 4);
}

/// @verify=WPLREC.3.2 — invalid programme-definition job input is refused and writes no row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_definition_jobs_set_refuses_invalid_input() {
    let (pg, seeded) = fixture().await;
    let empty = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": []}),
        ),
    )
    .await
    .expect_err("an empty job set is refused");
    assert_eq!(empty.status, 422, "{}", empty.detail);
    assert_eq!(empty.errors[0].code, "required");

    let duplicate = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": [
                {"key": "sro", "title": "Senior Responsible Owner", "family": "f"},
                {"key": "sro", "title": "Duplicate", "family": "f"}
            ]}),
        ),
    )
    .await
    .expect_err("a duplicate key is refused");
    assert_eq!(duplicate.status, 422, "{}", duplicate.detail);
    assert_eq!(duplicate.errors[0].code, "duplicate_job");

    let bad_key = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": [{"key": "SRO", "title": "Senior Responsible Owner", "family": "f"}]}),
        ),
    )
    .await
    .expect_err("a malformed key is refused");
    assert_eq!(bad_key.status, 422, "{}", bad_key.detail);
    assert_eq!(bad_key.errors[0].code, "invalid_key");

    let blank_title = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "programme_definition_jobs.set",
            json!({"jobs": [{"key": "sro", "title": "   ", "family": "f"}]}),
        ),
    )
    .await
    .expect_err("a blank title is refused");
    assert_eq!(blank_title.status, 422, "{}", blank_title.detail);
    assert_eq!(blank_title.errors[0].code, "required");

    let written: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_catalogue
          WHERE tenant_id = $1 AND job_key IN ('sro', 'bcm', 'sponsoring_group', 'board')",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the programme-definition jobs");
    assert_eq!(written, 0, "a refusal wrote a job row");
}
