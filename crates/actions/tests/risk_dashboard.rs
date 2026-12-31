//! The risk dashboard read model (#2965): mapped 1–5 exposure scores, bands, overdue reviews,
//! residual exposure and linked mitigation work packages over the register rows in scope.
//!
//! `risks.dashboard` takes exactly one of `project_id` or `programme_id`; a programme's
//! dashboard rolls up the programme-level risks and the risks of its projects. A legacy
//! free-text probability is unscored, never an error.
//!
//! `cargo-guard.py check -p conveyor-actions --tests` compiles these; run with
//! `cargo-guard.py test -p conveyor-actions --test risk_dashboard` for the behavioural gate.

use crate::support;

use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_programme_project(
    running: &support::Running,
    programme: &str,
    title: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": title,
                "project_type_code": "delivery",
                "programme_id": programme
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A real `job_catalogue` row: a risk needs an owner (§8.4).
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let industry: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'pm', $2, 'Programme manager') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

/// A card on the project's active lane, the work package's executor.
async fn create_card(running: &support::Running, project: &str) -> String {
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = text(&output(&view)["boards"][0], "id");
    let (status, board_view) = running
        .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
        .await;
    assert_eq!(status, 200, "{board_view}");
    let lane = output(&board_view)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board_view}"));
    let lane = text(&lane["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Mitigation {}", uuid::Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

/// A `kind='work_package'` WBS node linked to the card.
async fn create_work_package(
    running: &support::Running,
    project: &str,
    card: &str,
    title: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": title,
                "card_id": card
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// Mark a work package accepted on its merged PR and typed `work_package_acceptance/v1`
/// receipt, so the dashboard's done class is exercised.
async fn accept_work_package(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    node: &str,
) {
    let (status, read) = running
        .invoke("wbs.get", TOKEN, json!({"id": node}), None, None, None)
        .await;
    assert_eq!(status, 200, "{read}");
    let etag = format!(
        "\"{}\"",
        output(&read)["version"].as_i64().expect("version")
    );
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let repository: uuid::Uuid =
        sqlx::query_scalar("INSERT INTO repository (tenant_id, url) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!(
                "https://github.com/nonagenticai/conveyor#{}",
                uuid::Uuid::now_v7().simple()
            ))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the repository");
    let pr_number: i64 = 9001;
    let body = format!(
        "## Programme\n\n| Field | Value |\n|---|---|\n| Work package | `wp:{node}` |\n\n\
         ## Acceptance criteria\n\n```gherkin\n@verify=RISK.ACCEPT.1\nScenario: accepted\n  \
         Given a work package\n  When the PR merges\n  Then the node is accepted\n```\n"
    );
    sqlx::query(
        "INSERT INTO github_pull_request_fact
            (tenant_id, repository_id, github_id, number, title, body, state, head_ref, head_sha,
             base_ref, merged, merged_at, merge_commit_sha, html_url)
         VALUES ($1, $2, $3, $4, 'Work-package PR', $5, 'closed', $6, $7, 'main', true, now(),
                 $8, 'https://example.invalid/pr')",
    )
    .bind(seeded.tenant_id)
    .bind(repository)
    .bind(pr_number + 1000)
    .bind(pr_number)
    .bind(&body)
    .bind(format!("wp/T0-{}-acceptance", &node[..8]))
    .bind(sha)
    .bind(sha)
    .execute(&pg.super_pool)
    .await
    .expect("insert the pull request fact");
    let acceptance = json!({
        "schema": "work_package_acceptance/v1",
        "work_package_id": node,
        "status": "accepted",
        "evidence": {
            "pr_number": pr_number,
            "merge_sha": sha,
            "scenarios": {"RISK.ACCEPT.1": {"result": "pass", "sha": sha}}
        }
    });
    let (status, body) = running
        .invoke(
            "wbs.update",
            TOKEN,
            json!({"id": node, "status": "accepted", "evidence": acceptance}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "accepted", "{body}");
}

/// `@verify=RISK.1` — a programme dashboard rolls up scores, overdue reviews and mitigation
/// work packages.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_dashboard_rolls_up_scores_overdue_reviews_and_mitigation_work_packages() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Risk dashboard programme").await;
    let project = create_programme_project(&running, &programme, "Risk dashboard project").await;
    let owner = owner_job(&pg, &seeded).await;
    let card = create_card(&running, &project).await;
    let work_package =
        create_work_package(&running, &project, &card, "Mitigate vendor delay").await;
    accept_work_package(&pg, &running, &seeded, &work_package).await;

    let (status, body) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "risk",
                "code": "R-01",
                "title": "Vendor delay on the shared platform",
                "probability": "likely",
                "impact": 5,
                "owner_job_id": owner,
                "review_at": "2020-01-01",
                "response": "Weekly vendor checkpoint and a fallback supplier",
                "response_category": "reduce",
                "residual_note": "A named fallback supplier absorbs the delay",
                "probability_after": "low",
                "impact_after": 2,
                "action_owner_job_id": owner,
                "links": {
                    "cards": [card],
                    "requirements": [{"kind": "objective", "ref": "reduce cycle time"}],
                    "decisions": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let risk_id = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "risks.dashboard",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    assert_eq!(dashboard["scope_kind"], "programme", "{body}");
    assert_eq!(dashboard["scope_id"], json!(programme), "{body}");
    assert!(
        dashboard["generated_on"].as_str().is_some(),
        "the dashboard carries its generation date: {body}"
    );

    let totals = &dashboard["totals"];
    assert_eq!(totals["total"], 1, "{body}");
    assert_eq!(totals["open"], 1, "{body}");
    assert_eq!(totals["overdue_reviews"], 1, "{body}");
    assert_eq!(totals["accepted"], 0, "{body}");
    assert_eq!(totals["mitigated"], 0, "{body}");

    let bands = &dashboard["by_band"];
    assert_eq!(bands["critical"], 1, "{body}");
    assert_eq!(bands["high"], 0, "{body}");
    assert_eq!(bands["medium"], 0, "{body}");
    assert_eq!(bands["low"], 0, "{body}");
    assert_eq!(bands["unscored"], 0, "{body}");

    let risks = dashboard["risks"].as_array().expect("a risk list");
    assert_eq!(risks.len(), 1, "{body}");
    let risk = &risks[0];
    assert_eq!(risk["id"], json!(risk_id), "{body}");
    assert_eq!(risk["code"], "R-01", "{body}");
    assert_eq!(risk["status"], "open", "{body}");
    assert_eq!(risk["probability"], 4, "{body}");
    assert_eq!(risk["impact"], 5, "{body}");
    assert_eq!(risk["score"], 20, "{body}");
    assert_eq!(risk["band"], "critical", "{body}");
    assert_eq!(risk["residual_probability"], 2, "{body}");
    assert_eq!(risk["residual_impact"], 2, "{body}");
    assert_eq!(risk["residual_score"], 4, "{body}");
    assert_eq!(risk["residual_band"], "low", "{body}");
    assert_eq!(risk["owner_job_id"], json!(owner.to_string()), "{body}");
    assert_eq!(risk["owner"], json!(owner.to_string()), "{body}");
    assert_eq!(risk["review_at"], "2020-01-01", "{body}");
    assert_eq!(risk["overdue"], true, "{body}");
    assert_eq!(
        risk["response"], "Weekly vendor checkpoint and a fallback supplier",
        "{body}"
    );
    assert_eq!(risk["response_category"], "reduce", "{body}");
    assert_eq!(
        risk["action_owner_job_id"],
        json!(owner.to_string()),
        "{body}"
    );
    assert_eq!(
        risk["residual_note"], "A named fallback supplier absorbs the delay",
        "{body}"
    );
    assert_eq!(risk["links"]["cards"][0], json!(card.as_str()), "{body}");
    assert_eq!(risk["version"], 1, "{body}");
    let work_packages = &risk["mitigation_work_packages"];
    assert_eq!(work_packages["total"], 1, "{body}");
    assert_eq!(work_packages["done"], 1, "{body}");
    assert_eq!(work_packages["active"], 0, "{body}");
    assert_eq!(work_packages["card_ids"], json!([card.as_str()]), "{body}");

    let inherent = dashboard["inherent_heatmap"]
        .as_array()
        .expect("the inherent heatmap");
    assert_eq!(inherent.len(), 25, "{body}");
    let cell = |heatmap: &[Value], probability: i64, impact: i64| -> i64 {
        heatmap
            .iter()
            .find(|cell| cell["probability"] == probability && cell["impact"] == impact)
            .unwrap_or_else(|| panic!("no cell {probability}x{impact} in {body}"))["count"]
            .as_i64()
            .expect("a count")
    };
    assert_eq!(cell(inherent, 4, 5), 1, "{body}");
    assert_eq!(
        inherent
            .iter()
            .map(|cell| cell["count"].as_i64().expect("a count"))
            .sum::<i64>(),
        1,
        "{body}"
    );
    let residual = dashboard["residual_heatmap"]
        .as_array()
        .expect("the residual heatmap");
    assert_eq!(residual.len(), 25, "{body}");
    assert_eq!(cell(residual, 2, 2), 1, "{body}");

    let top = dashboard["top_risks"].as_array().expect("top risks");
    assert_eq!(top.len(), 1, "{body}");
    assert_eq!(top[0]["id"], json!(risk_id), "{body}");

    let owner_load = dashboard["owner_load"].as_array().expect("owner load");
    assert_eq!(owner_load.len(), 1, "{body}");
    assert_eq!(owner_load[0]["owner"], json!(owner.to_string()), "{body}");
    assert_eq!(owner_load[0]["count"], 1, "{body}");
    assert_eq!(owner_load[0]["high_critical"], 1, "{body}");

    // The project scope answers the same single risk.
    let (status, project_body) = running
        .invoke(
            "risks.dashboard",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{project_body}");
    let project_dashboard = output(&project_body);
    assert_eq!(project_dashboard["scope_kind"], "project", "{project_body}");
    assert_eq!(
        project_dashboard["risks"]
            .as_array()
            .expect("a risk list")
            .len(),
        1,
        "{project_body}"
    );
}

/// `@verify=RISK.2` — a legacy unscored probability does not fail the dashboard.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_unscored_probability_does_not_fail_the_dashboard() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Legacy risk programme").await;
    let owner = owner_job(&pg, &seeded).await;

    let (status, body) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "risk",
                "code": "R-LEGACY",
                "title": "Legacy free-text probability",
                "probability": "sometimes / unknown legacy scale",
                "impact": 3,
                "owner_job_id": owner,
                "review_at": "2099-01-01",
                "links": {
                    "cards": [],
                    "requirements": [{"kind": "objective", "ref": "keep the dashboard up"}],
                    "decisions": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let risk_id = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "risks.dashboard",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    assert_eq!(dashboard["totals"]["total"], 1, "{body}");
    assert_eq!(dashboard["by_band"]["unscored"], 1, "{body}");
    let risks = dashboard["risks"].as_array().expect("a risk list");
    assert_eq!(risks.len(), 1, "{body}");
    let risk = &risks[0];
    assert_eq!(risk["id"], json!(risk_id), "{body}");
    assert_eq!(risk["probability"], Value::Null, "{body}");
    assert_eq!(risk["score"], Value::Null, "{body}");
    assert_eq!(risk["band"], "unscored", "{body}");
    assert_eq!(risk["residual_score"], Value::Null, "{body}");
    assert_eq!(risk["residual_band"], "unscored", "{body}");
    assert_eq!(risk["overdue"], false, "{body}");
    let inherent = dashboard["inherent_heatmap"]
        .as_array()
        .expect("the inherent heatmap");
    assert_eq!(inherent.len(), 25, "{body}");
    assert_eq!(
        inherent
            .iter()
            .map(|cell| cell["count"].as_i64().expect("a count"))
            .sum::<i64>(),
        0,
        "an unscored risk is not fabricated into a heatmap cell: {body}"
    );
}

/// The scope rule mirrors `registers.list`: exactly one of project_id or programme_id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dashboard_requires_exactly_one_scope() {
    let (_pg, running, _seeded) = fixture().await;
    let (status, body) = running
        .invoke("risks.dashboard", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    let project = "00000000-0000-0000-0000-000000000001";
    let programme = "00000000-0000-0000-0000-000000000002";
    let (status, body) = running
        .invoke(
            "risks.dashboard",
            TOKEN,
            json!({"project_id": project, "programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
}
