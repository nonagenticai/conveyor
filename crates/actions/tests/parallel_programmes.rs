//! conveyor#4751 — several programmes work at the same time under the one portfolio of a tenant.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::work_package::{
    call, create_card_of_type, fixture, output, put_spec, request, text,
};
use crate::support::{Pg, Seeded};

const FEATURE: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the one part\n    Given a work package\n    When it runs\n    Then it is judged\n";

/// Invoke `action` as the seeded person and return the output of a `status` answer.
async fn done(pg: &Pg, seeded: &Seeded, action: &str, input: Value, status: u16) -> Value {
    let outcome = call(pg, seeded, request(seeded.user_id, action, input))
        .await
        .unwrap_or_else(|error| panic!("{action}: {} {}", error.code, error.detail));
    assert_eq!(outcome.status, status, "{action}: {}", outcome.body);
    output(&outcome.body).clone()
}

/// An active project of the tranche.
async fn active_project(pg: &Pg, seeded: &Seeded, programme: &str, tranche: &str) -> String {
    let project = done(
        pg,
        seeded,
        "projects.create",
        json!({
            "title": format!("Parallel {}", Uuid::now_v7().simple()),
            "project_type_code": "delivery",
            "programme_id": programme,
            "tranche_id": tranche,
        }),
        201,
    )
    .await;
    let project = text(&project, "id");
    done(pg, seeded, "projects.activate", json!({"id": project}), 200).await;
    project
}

/// A ready work package of the project: its card in Doing, its plan node and its specification.
async fn ready_work_package(pg: &Pg, seeded: &Seeded, project: &str) -> String {
    let view = done(pg, seeded, "projects.get", json!({"id": project}), 200).await;
    let board = text(&view["boards"][0], "id");
    let view = done(pg, seeded, "boards.get", json!({"id": board}), 200).await;
    let doing = view["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| text(&row["list"], "id"))
        .expect("the Doing lane");
    let (card, _) = create_card_of_type(pg, seeded, &board, &doing, "feature").await;
    done(
        pg,
        seeded,
        "wbs.create",
        json!({
            "project_id": project,
            "kind": "work_package",
            "title": "Parallel work package",
            "card_id": card,
        }),
        201,
    )
    .await;
    let spec = put_spec(pg, seeded, &card, FEATURE, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    card
}

/// Two programmes under one portfolio, each with an authorised and a planned tranche, two projects
/// per tranche and a ready work package per project. A person starts all eight packages, and all
/// eight are in progress at once: none waits for another programme, tranche or project.
///
/// @verify=PARPROG.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn work_runs_in_all_programmes_tranches_and_projects_at_once() {
    let (pg, seeded) = fixture().await;
    let mut programmes = BTreeSet::new();
    let mut tranches = BTreeSet::new();
    let mut projects = BTreeSet::new();
    let mut cards = Vec::new();
    for name in ["First programme", "Second programme"] {
        let programme = done(
            &pg,
            &seeded,
            "programmes.create",
            json!({"name": name}),
            201,
        )
        .await;
        let programme = text(&programme, "id");
        for (number, state) in [(1, "authorised"), (2, "planned")] {
            let tranche = done(
                &pg,
                &seeded,
                "tranches.create",
                json!({"programme_id": programme, "number": number}),
                201,
            )
            .await;
            let tranche = text(&tranche, "id");
            sqlx::query(
                "UPDATE programme_tranche SET state = $3 WHERE tenant_id = $1 AND id = $2::uuid",
            )
            .bind(seeded.tenant_id)
            .bind(&tranche)
            .bind(state)
            .execute(&pg.super_pool)
            .await
            .expect("set the tranche state");
            for _ in 0..2 {
                let project = active_project(&pg, &seeded, &programme, &tranche).await;
                cards.push(ready_work_package(&pg, &seeded, &project).await);
                projects.insert(project);
            }
            tranches.insert(tranche);
        }
        programmes.insert(programme);
    }

    for card in &cards {
        let run = done(&pg, &seeded, "runs.create", json!({"card_id": card}), 201).await;
        let run = text(&run, "id");
        done(&pg, &seeded, "runs.start", json!({"id": run}), 200).await;
    }

    // One read after the last start: everything that is in progress at that moment.
    let running: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT p.portfolio_id::text, p.programme_id::text, p.tranche_id::text, p.id::text
           FROM run r
           JOIN wbs_node n ON n.tenant_id = r.tenant_id AND n.card_id = r.card_id
           JOIN project p ON p.tenant_id = n.tenant_id AND p.id = n.project_id
          WHERE r.tenant_id = $1 AND r.status = 'running' AND n.kind = 'work_package'",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the work in progress");
    assert_eq!(running.len(), 8, "eight packages in progress: {running:?}");
    let portfolios: BTreeSet<String> = running.iter().map(|row| row.0.clone()).collect();
    assert_eq!(portfolios.len(), 1, "one portfolio: {running:?}");
    let in_programmes: BTreeSet<String> = running.iter().map(|row| row.1.clone()).collect();
    assert_eq!(in_programmes, programmes, "work in both programmes");
    let in_tranches: BTreeSet<String> = running.iter().map(|row| row.2.clone()).collect();
    assert_eq!(in_tranches, tranches, "work in all four tranches");
    let in_projects: BTreeSet<String> = running.iter().map(|row| row.3.clone()).collect();
    assert_eq!(in_projects, projects, "work in all eight projects");
}
