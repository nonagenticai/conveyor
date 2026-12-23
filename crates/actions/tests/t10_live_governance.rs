//! T10 (#3134) — SAFe 6.0 cadence and MSP tranche/benefit live-governance proofs.
//!
//! Each scenario (`T10P1.1`–`T10P2.5`) has one focused integration test over real HTTP and a
//! real Postgres: the same actions, gates and store paths the live-record session uses.
//! `scripts/ci/tests/t10_live_governance.sh <id>` binds each scenario to its test and its live
//! read-back; the Rust tests run in preflight / ci-public.

use crate::support;

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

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

async fn snapshot(pg: &support::Pg, tenant: TenantId) -> conveyor_store::snapshot::SnapshotData {
    let mut tx = conveyor_store::begin_scoped_read_only(&pg.runtime, tenant)
        .await
        .expect("scoped read-only tx");
    let data = conveyor_store::snapshot::snapshot_tx(&mut tx, tenant)
        .await
        .expect("the snapshot");
    tx.rollback().await.expect("roll back the read");
    data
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

async fn create_project(
    running: &support::Running,
    title: &str,
    programme: Option<&str>,
    key: Option<&str>,
) -> String {
    let mut input = json!({"title": title, "project_type_code": "delivery"});
    if let Some(programme) = programme {
        input["programme_id"] = json!(programme);
    }
    if let Some(key) = key {
        input["key"] = json!(key);
    }
    let (status, body) = running
        .invoke("projects.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_tranche(running: &support::Running, programme: &str, number: i32) -> String {
    let (status, body) = running
        .invoke(
            "tranches.create",
            TOKEN,
            json!({"programme_id": programme, "number": number}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn board_only(pg: &support::Pg, seeded: &support::Seeded, project: &str) -> Uuid {
    let project_id = Uuid::parse_str(project).expect("project id");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Cadence board', 0) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("board");
    for (name, position, kind, wip) in [
        ("Intake", 0, "intake", None),
        ("Active", 1, "active", Some(10)),
    ] {
        sqlx::query(
            "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(seeded.tenant_id)
        .bind(board)
        .bind(name)
        .bind(position)
        .bind(kind)
        .bind(wip)
        .execute(&pg.super_pool)
        .await
        .expect("list");
    }
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("card type");
    board
}

async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

fn complete_benefit(programme: &str, reference: &str, owner: Uuid) -> Value {
    json!({
        "programme_id": programme,
        "reference": reference,
        "description": format!("{reference} benefit"),
        "category": "delivery",
        "objectives": ["deliver the measured improvement"],
        "observable_outcome": "the measured outcome improves",
        "kpis": ["cycle time"],
        "baseline": {"value": 14, "measured_at": "2026-11-01"},
        "target": {"value": 8},
        "measurement_method": "card and run timestamps, weekly",
        "cost": {"realization": "the existing delivery loop"},
        "capabilities": ["delivery"],
        "preconditions": ["the delivery loop keeps running"],
        "risks": ["the measurement stops"],
        "owner_job_id": owner,
        "benefit_owner_job_id": owner,
        "operational_area": "delivery",
    })
}

/// @verify=T10P1.1 — a PI cadence carries its timebox, tranche and board/card-type metadata, passes
/// `cadences.approve_plan` and materialises through `cadences.plan`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p1_1_pi_cadences_are_approved_timeboxed_and_materialised() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI cadence programme").await;
    let tranche = create_tranche(&running, &programme, 0).await;
    let project = create_project(&running, "PI delivery", Some(&programme), Some("P0")).await;
    let board = board_only(&pg, &seeded, &project).await;

    let (status, created) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "pi",
                "period": "PI-2027.1",
                "tranche_id": tranche,
                "starts_on": "2027-01-04",
                "ends_on": "2027-02-12",
                "meta": {"board_id": board, "card_type_code": "feature"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let cadence = text(output(&created), "id");
    assert_eq!(output(&created)["starts_on"], "2027-01-04", "{created}");
    assert_eq!(output(&created)["ends_on"], "2027-02-12", "{created}");
    assert_eq!(output(&created)["tranche_id"], json!(tranche), "{created}");

    let (status, backlog) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "The first increment",
                "business_value": 8,
                "time_criticality": 3,
                "risk_reduction": 2,
                "job_size": 2,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{backlog}");

    let (status, approved) = running
        .invoke(
            "cadences.approve_plan",
            support::REVIEWER,
            json!({
                "cadence_id": cadence,
                "decision": "approve",
                "note": "the designated approver approves the plan",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{approved}");
    assert_eq!(output(&approved)["status"], "approved", "{approved}");

    let (status, planned) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{planned}");
    assert_eq!(output(&planned)["state"], "materialised", "{planned}");
    assert!(
        output(&planned)["card_ids"]
            .as_array()
            .is_some_and(|ids| ids.len() == 1),
        "the backlog drafted one card: {planned}"
    );

    let row: (Option<String>, Option<String>, Option<Uuid>, Value, String) = sqlx::query_as(
        "SELECT starts_on::text, ends_on::text, tranche_id, meta, state
           FROM programme_cadence WHERE id = $1::uuid",
    )
    .bind(&cadence)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the materialised PI cadence");
    assert_eq!(row.0.as_deref(), Some("2027-01-04"));
    assert_eq!(row.1.as_deref(), Some("2027-02-12"));
    let stored_tranche = row.2.map(|id| id.to_string());
    assert_eq!(stored_tranche.as_deref(), Some(tranche.as_str()));
    assert_eq!(row.4, "materialised");
    assert_eq!(row.3["board_id"], json!(board));
    assert_eq!(row.3["card_type_code"], "feature");

    let pi = {
        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let pi = conveyor_store::safe_cadence::ensure_pi_cadence_tx(
            &mut tx,
            seeded.tenant,
            Uuid::parse_str(&cadence).unwrap(),
        )
        .await
        .expect("the PI cadence resolves as a timeboxed ART");
        tx.commit().await.expect("commit");
        pi
    };
    assert_eq!(pi.tranche_id.to_string(), tranche);
    running.shutdown().await;
}

/// @verify=T10P1.2 — the ten SAFe concepts record as typed rows linked to their PI, tranche, portfolio
/// or enabler feature.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p1_2_safe_artefacts_are_typed_linked_rows() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "SAFe artefacts programme").await;
    let programme_id = Uuid::parse_str(&programme).unwrap();
    let tranche = create_tranche(&running, &programme, 0).await;
    let portfolio: Uuid = sqlx::query_scalar("SELECT portfolio_id FROM programme WHERE id = $1")
        .bind(programme_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the programme's portfolio");

    let (status, team) = running
        .invoke(
            "teams.create",
            TOKEN,
            json!({"key": "TEAM-A", "name": "Team A"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{team}");
    let team_id = text(output(&team), "id");
    let (status, membership) = running
        .invoke(
            "tranche_teams.add",
            TOKEN,
            json!({"tranche_id": tranche, "team_id": team_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{membership}");

    let (status, pi) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "pi",
                "period": "PI-2027.1",
                "tranche_id": tranche,
                "starts_on": "2027-01-04",
                "ends_on": "2027-02-12",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{pi}");
    let cadence = text(output(&pi), "id");

    let (status, objective) = running
        .invoke(
            "pi_objectives.create",
            TOKEN,
            json!({
                "cadence_id": cadence,
                "team_id": team_id,
                "key": "O1",
                "name": "Ship the increment",
                "planned_value": 8,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{objective}");
    let (status, risk) = running
        .invoke(
            "pi_risks.create",
            TOKEN,
            json!({
                "cadence_id": cadence,
                "team_id": team_id,
                "key": "R1",
                "description": "The dependency slips",
                "roam": "owned",
                "mitigation": "Weekly check",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{risk}");
    let (status, vote) = running
        .invoke(
            "pi_confidence_votes.cast",
            TOKEN,
            json!({"cadence_id": cadence, "team_id": team_id, "vote": 4}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{vote}");

    let (status, epic) = running
        .invoke(
            "epics.create",
            TOKEN,
            json!({"key": "EPIC-1", "name": "Epic one", "portfolio_id": portfolio}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{epic}");
    let epic_id = text(output(&epic), "id");
    let (status, feature) = running
        .invoke(
            "features.create",
            TOKEN,
            json!({
                "tranche_id": tranche,
                "epic_id": epic_id,
                "team_id": team_id,
                "key": "FEAT-1",
                "name": "Feature one",
                "enabler_kind": "architecture",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{feature}");
    let feature_id = text(output(&feature), "id");
    let (status, theme) = running
        .invoke(
            "strategic_themes.create",
            TOKEN,
            json!({
                "key": "THEME-1",
                "name": "Operational excellence",
                "portfolio_id": portfolio,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{theme}");
    let (status, stream) = running
        .invoke(
            "value_streams.create",
            TOKEN,
            json!({"key": "VS-1", "name": "Value stream one", "portfolio_id": portfolio}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{stream}");
    let stream_id = text(output(&stream), "id");
    let (status, budget) = running
        .invoke(
            "value_stream_budgets.create",
            TOKEN,
            json!({"value_stream_id": stream_id, "label": "FY27", "amount_cents": 1000}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{budget}");
    let (status, nfr) = running
        .invoke(
            "nonfunctional_requirements.create",
            TOKEN,
            json!({
                "key": "NFR-1",
                "name": "Review latency",
                "quality_attribute": "performance_efficiency",
                "target": "under one second",
                "measurement": "the review read's p95 latency",
                "feature_id": feature_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{nfr}");

    let data = snapshot(&pg, seeded.tenant).await;
    let msp = &data.msp;
    for concept in [
        "pi_objectives",
        "pi_risks",
        "pi_confidence_votes",
        "teams",
        "tranche_teams",
        "features",
        "epics",
        "strategic_themes",
        "value_streams",
        "value_stream_budgets",
    ] {
        assert!(
            msp[concept].as_array().is_some_and(|rows| !rows.is_empty()),
            "{concept} is populated: {}",
            msp[concept]
        );
    }
    assert!(
        data.architecture["nonfunctional_requirements"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "nonfunctional_requirements is populated"
    );
    assert_eq!(msp["pi_objectives"][0]["cadence_id"], json!(cadence));
    assert_eq!(msp["pi_risks"][0]["cadence_id"], json!(cadence));
    assert_eq!(msp["pi_confidence_votes"][0]["cadence_id"], json!(cadence));
    assert_eq!(msp["tranche_teams"][0]["tranche_id"], json!(tranche));
    assert_eq!(msp["features"][0]["tranche_id"], json!(tranche));
    assert_eq!(msp["epics"][0]["portfolio_id"], json!(portfolio));
    assert_eq!(msp["strategic_themes"][0]["portfolio_id"], json!(portfolio));
    // The tenant already carries the seeded default value stream, and the snapshot orders by
    // (portfolio_id, key, id): locate the created row by id rather than assuming index 0.
    assert!(
        msp["value_streams"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(stream_id))),
        "the created value stream {stream_id} is in the snapshot: {}",
        msp["value_streams"]
    );
    assert!(
        msp["value_stream_budgets"]
            .as_array()
            .is_some_and(|rows| rows
                .iter()
                .any(|row| row["value_stream_id"] == json!(stream_id))),
        "the created value-stream budget for {stream_id} is in the snapshot: {}",
        msp["value_stream_budgets"]
    );
    assert_eq!(
        data.architecture["nonfunctional_requirements"][0]["feature_id"],
        json!(feature_id)
    );
    running.shutdown().await;
}

/// @verify=T10P1.3 — the demo credit is the one `cadences.demo` approval row: the snapshot and
/// `cadences.credit_list` agree; an unaccepted or untyped deliverable is refused; the legacy
/// `programme_demo_credit` table receives no row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p1_3_demo_credits_share_the_approval_record() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Demo credit programme").await;
    let project = create_project(&running, "Demo delivery", Some(&programme), None).await;
    let (status, cadence) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({"programme_id": programme, "kind": "demo", "period": "Demo 1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{cadence}");
    let cadence_id = text(output(&cadence), "id");
    let project_id = Uuid::parse_str(&project).unwrap();
    let deliverable: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
         VALUES ($1, $2, 'deliverable', 'Increment', 'accepted',
                 '[\"docs/increment.md\", {\"kind\": \"document\", \"id\": \"d-1\"}]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("accepted deliverable");

    let (status, credited) = running
        .invoke(
            "cadences.credit_demo",
            TOKEN,
            json!({"cadence_id": cadence_id, "deliverable_id": deliverable}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{credited}");
    let credit_id = text(output(&credited), "id");

    let (approvals, legacy): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM approval
                  WHERE tenant_id = $1 AND gate = 'cadences.demo'),
                (SELECT count(*) FROM programme_demo_credit WHERE tenant_id = $1)",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count demo records");
    assert_eq!(approvals, 1, "one cadences.demo approval is the credit");
    assert_eq!(legacy, 0, "no legacy programme_demo_credit row is written");

    let (status, listed) = running
        .invoke(
            "cadences.credit_list",
            TOKEN,
            json!({"cadence_id": cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], json!(credit_id), "{listed}");

    let data = snapshot(&pg, seeded.tenant).await;
    let credits = data.msp["demo_credits"].as_array().expect("demo credits");
    assert_eq!(credits.len(), 1, "{credits:?}");
    assert_eq!(credits[0]["id"], json!(credit_id));
    assert_eq!(credits[0]["cadence_id"], json!(cadence_id));
    assert_eq!(credits[0]["deliverable_id"], json!(deliverable.to_string()));
    assert_eq!(credits[0]["evidence"], items[0]["evidence"]);

    // An open deliverable and an untyped accepted deliverable are both refused.
    let open: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
         VALUES ($1, $2, 'deliverable', 'Open', 'open', '[\"doc:1\"]'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("open deliverable");
    let untyped: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
         VALUES ($1, $2, 'deliverable', 'Untyped', 'accepted', '[{\"blank\": \"   \"}]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("untyped deliverable");
    for (deliverable_id, code) in [
        (open, "deliverable_not_accepted"),
        (untyped, "evidence_untyped"),
    ] {
        let (status, refused) = running
            .invoke(
                "cadences.credit_demo",
                TOKEN,
                json!({"cadence_id": cadence_id, "deliverable_id": deliverable_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(refused["errors"][0]["code"], code, "{refused}");
    }
    running.shutdown().await;
}

/// @verify=T10P1.4 — a retro records its findings, closes with its lessons attached, and an unlinked
/// lesson is attached through `programme_lessons.propose`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p1_4_retros_close_and_lessons_belong_to_closed_retros() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Retro programme").await;
    let project = create_project(&running, "Retro delivery", Some(&programme), None).await;
    let board = board_only(&pg, &seeded, &project).await;
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'retro', 'Retro')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("retro card type");
    let (status, cadence) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "retro",
                "period": "tranche-1",
                "meta": {"board_id": board, "card_type_code": "retro"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{cadence}");
    let cadence_id = text(output(&cadence), "id");

    let (status, findings) = running
        .invoke(
            "retros.record_findings",
            TOKEN,
            json!({
                "cadence_id": cadence_id,
                "findings": [{
                    "key": "K-1",
                    "statement": "Every deliverable carries its evidence",
                    "evidence": ["evidence:1", "evidence:2"],
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{findings}");
    let (status, closed) = running
        .invoke(
            "retros.close",
            TOKEN,
            json!({"cadence_id": cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(output(&closed)["state"], "closed", "{closed}");

    // An unlinked lesson with the same statement is attached, not duplicated.
    let statement = "A rollout must be observed before acceptance";
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, state, source)
         VALUES ($1, $2::uuid, NULL, '', $3, '[\"a\", \"b\"]'::jsonb, 2, 'proposed', 'retro')",
    )
    .bind(seeded.tenant_id)
    .bind(&programme)
    .bind(statement)
    .execute(&pg.super_pool)
    .await
    .expect("unlinked lesson");
    let (status, attached) = running
        .invoke(
            "programme_lessons.propose",
            TOKEN,
            json!({
                "programme_id": programme,
                "cadence_id": cadence_id,
                "finding_key": "ATTACH-1",
                "statement": statement,
                "evidence": ["retro:a", "retro:b"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{attached}");
    assert_eq!(
        output(&attached)["cadence_id"],
        json!(cadence_id),
        "{attached}"
    );

    let data = snapshot(&pg, seeded.tenant).await;
    let lessons = data.msp["lessons"].as_array().expect("lessons");
    assert_eq!(lessons.len(), 2, "{lessons:?}");
    assert!(
        lessons
            .iter()
            .all(|lesson| lesson["cadence_id"] == json!(cadence_id)),
        "every lesson belongs to the closed retro: {lessons:?}"
    );
    let open_lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson l
           JOIN programme_cadence c ON c.id = l.cadence_id
          WHERE l.tenant_id = $1 AND c.state <> 'closed'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open retro lessons");
    assert_eq!(open_lessons, 0);
    running.shutdown().await;
}

/// @verify=T10P1.5 — `cadences.refine` runs the one shared implementation: it re-scores the programme
/// backlog with WSJF history, flags stale rows and materialises the refinement cadence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p1_5_cadences_refine_shares_one_implementation() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Refinement programme").await;
    let project = create_project(&running, "Refinement delivery", Some(&programme), None).await;
    let project_id = Uuid::parse_str(&project).unwrap();
    let (status, cadence) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({"programme_id": programme, "kind": "refinement", "period": "R-1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{cadence}");
    let cadence_id = text(output(&cadence), "id");
    let scored: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                               business_value, time_criticality, risk_reduction, job_size)
         VALUES ($1, $2, 0, 'deliverable', 'Scored', 'open', 3, 2, 1, 2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("scored deliverable");
    let unflagged_bad: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                               business_value, time_criticality, risk_reduction, job_size)
         VALUES ($1, $2, 1, 'deliverable', 'Unscored', 'open', 0, 0, 0, 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("unscored deliverable");

    let (status, refined) = running
        .invoke(
            "cadences.refine",
            TOKEN,
            json!({"cadence_id": cadence_id, "item_ids": [scored]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{refined}");
    assert_eq!(
        output(&refined)["items"][0]["score"],
        json!(3.0),
        "{refined}"
    );

    let (state, meta): (String, Value) =
        sqlx::query_as("SELECT state, meta FROM programme_cadence WHERE id = $1::uuid")
            .bind(&cadence_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the refinement cadence");
    assert_eq!(state, "materialised", "the action materialises the cadence");
    assert_eq!(meta["revalidated"], json!(2), "{meta}");
    assert_eq!(meta["flagged"], json!(1), "{meta}");
    let stale: Option<String> =
        sqlx::query_scalar("SELECT meta->'refinement'->>'stale' FROM wbs_node WHERE id = $1")
            .bind(unflagged_bad)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the refinement flag");
    assert_eq!(stale.as_deref(), Some("true"));

    // A second call appends the WSJF history, so the audit keeps the prior score.
    let (status, again) = running
        .invoke(
            "cadences.refine",
            TOKEN,
            json!({"cadence_id": cadence_id, "item_ids": [scored]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(
        output(&again)["items"][0]["prior_score"],
        json!(3.0),
        "{again}"
    );
    let history: Value =
        sqlx::query_scalar("SELECT meta->'wsjf_history' FROM wbs_node WHERE id = $1")
            .bind(scored)
            .fetch_one(&pg.super_pool)
            .await
            .expect("history");
    assert_eq!(history.as_array().map(Vec::len), Some(2), "{history}");
    running.shutdown().await;
}

/// @verify=T10P2.1 — every tranche review requires four-class UUID evidence, its pinned snapshot and an
/// active published review document under an approved `tranches.review` gate; a legacy
/// incomplete review is repaired in place.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p2_1_tranche_reviews_carry_evidence_and_document() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranche review programme").await;
    let tranche = create_tranche(&running, &programme, 0).await;
    let _next = create_tranche(&running, &programme, 1).await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let document = support::tranche_review_document(&running, TOKEN, &programme).await;
    let mut evidence =
        support::tranche_review_evidence(&pg, &seeded, Uuid::parse_str(&tranche).unwrap()).await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let input = json!({
        "id": tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence,
    });
    let gate = support::review_gate(&running, TOKEN, &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", TOKEN, input, None, gate)
        .await;
    assert_eq!(status, 200, "{reviewed}");
    let (stored_document, stored_evidence, approver, requester, review_decision): (
        Option<Uuid>,
        Value,
        Uuid,
        Option<Uuid>,
        String,
    ) = sqlx::query_as(
        "SELECT r.document_id, r.evidence, r.reviewed_by, a.requested_by, r.decision
           FROM programme_tranche_review r
           CROSS JOIN approval a
          WHERE r.tenant_id = $1 AND r.tranche_id = $2::uuid AND a.id = $3::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&tranche)
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("stored review");
    assert_eq!(review_decision, "continue");
    assert!(stored_document.is_some(), "the review carries its document");
    assert!(conveyor_domain::spine::tranche_review_has_evidence(
        &stored_evidence
    ));
    assert_ne!(
        Some(approver),
        requester,
        "the approver is distinct from the requester"
    );

    // Negative paths: missing document_id and missing one evidence class are refused.
    let neg_tranche = create_tranche(&running, &programme, 2).await;
    let neg_doc = support::tranche_review_document(&running, TOKEN, &programme).await;
    let mut neg_evidence =
        support::tranche_review_evidence(&pg, &seeded, Uuid::parse_str(&neg_tranche).unwrap())
            .await;
    neg_evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let missing_doc = json!({
        "id": neg_tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "evidence": neg_evidence,
    });
    let gate = support::review_gate(&running, TOKEN, &missing_doc).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", TOKEN, missing_doc, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(refused.to_string().contains("document_id"), "{refused}");

    let mut partial = neg_evidence.clone();
    partial
        .as_object_mut()
        .unwrap()
        .remove("blueprint_alignment");
    let missing_evidence = json!({
        "id": neg_tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": neg_doc,
        "evidence": partial,
    });
    let gate = support::review_gate(&running, TOKEN, &missing_evidence).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", TOKEN, missing_evidence, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "tranche_evidence_missing",
        "{refused}"
    );

    // A legacy incomplete review is repaired in place by the same decision.
    let legacy_tranche = create_tranche(&running, &programme, 3).await;
    let mut legacy_evidence =
        support::tranche_review_evidence(&pg, &seeded, Uuid::parse_str(&legacy_tranche).unwrap())
            .await;
    legacy_evidence
        .as_object_mut()
        .unwrap()
        .remove("blueprint_alignment");
    sqlx::query(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, document_id, reviewed_by)
         VALUES ($1, $2::uuid, 'continue', $3, NULL, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(&legacy_tranche)
    .bind(&legacy_evidence)
    .bind(support::reviewer_id(&pg).await)
    .execute(&pg.super_pool)
    .await
    .expect("legacy review row");
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE id = $1::uuid")
        .bind(&legacy_tranche)
        .execute(&pg.super_pool)
        .await
        .expect("close legacy tranche");
    let legacy_doc = support::tranche_review_document(&running, TOKEN, &programme).await;
    let mut full =
        support::tranche_review_evidence(&pg, &seeded, Uuid::parse_str(&legacy_tranche).unwrap())
            .await;
    full["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let repair = json!({
        "id": legacy_tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": legacy_doc,
        "evidence": full,
    });
    let gate = support::review_gate(&running, TOKEN, &repair).await;
    let (status, repaired) = running
        .invoke_approved("tranches.review", TOKEN, repair, None, gate)
        .await;
    assert_eq!(status, 200, "{repaired}");
    let (count, repaired_doc, repaired_evidence): (i64, Option<Uuid>, Value) = sqlx::query_as(
        "SELECT
            (SELECT count(*) FROM programme_tranche_review
              WHERE tenant_id = $1 AND tranche_id = $2::uuid),
            (SELECT document_id FROM programme_tranche_review
              WHERE tenant_id = $1 AND tranche_id = $2::uuid
              ORDER BY reviewed_at, id LIMIT 1),
            (SELECT evidence FROM programme_tranche_review
              WHERE tenant_id = $1 AND tranche_id = $2::uuid
              ORDER BY reviewed_at, id LIMIT 1)",
    )
    .bind(seeded.tenant_id)
    .bind(&legacy_tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("repaired review");
    assert_eq!(
        count, 1,
        "the repair updates the row rather than adding a second review"
    );
    assert!(
        repaired_doc.is_some(),
        "the repaired review carries its document"
    );
    assert!(conveyor_domain::spine::tranche_review_has_evidence(
        &repaired_evidence
    ));
    running.shutdown().await;
}

/// @verify=T10P2.2 — the six field groups are mandatory, status `active` needs its approved gate, and a
/// profile links only to a `kind='benefit'` register row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p2_2_benefit_profiles_are_six_group_gated_and_register_linked() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefit gate programme").await;
    let owner = owner_job(&pg, &seeded).await;

    let mut incomplete = complete_benefit(&programme, "BEN-MISSING", owner);
    incomplete.as_object_mut().unwrap().remove("cost");
    let (status, refused) = running
        .invoke("benefits.create", TOKEN, incomplete, None, None, None)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benefit_profile_incomplete",
        "{refused}"
    );
    let detail = text(&refused["errors"][0], "detail");
    assert!(
        detail.contains("cost"),
        "the refusal names the missing group: {refused}"
    );
    assert!(
        detail.contains("identification_and_purpose") || detail.contains("cost"),
        "{refused}"
    );

    let mut active = complete_benefit(&programme, "BEN-ACTIVE", owner);
    active["status"] = json!("active");
    let (status, refused) = running
        .invoke("benefits.create", TOKEN, active, None, None, None)
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "benefit_profile_approval_required",
        "{refused}"
    );

    let (status, created) = running
        .invoke(
            "benefits.create",
            TOKEN,
            complete_benefit(&programme, "BEN-1", owner),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let benefit = text(output(&created), "id");
    let version = output(&created)["version"].as_i64().expect("version");
    let (status, refused) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "active"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "benefit_profile_approval_required",
        "{refused}"
    );

    support::approve_benefit_profile_gate(&running, &benefit).await;
    let (status, active) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "active"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{active}");
    let active_version = output(&active)["version"].as_i64().expect("version");

    let project = create_project(&running, "Benefit project", Some(&programme), None).await;
    let project_id = Uuid::parse_str(&project).unwrap();
    let benefit_row: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'benefit', 'Measured benefit', 'open') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("benefit register row");
    let risk_row: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'risk', 'Not a benefit', 'open') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("risk register row");
    let (status, refused) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "register_item_id": risk_row}),
            Some(&format!("\"{active_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    let (status, linked) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "register_item_id": benefit_row}),
            Some(&format!("\"{active_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{linked}");
    assert_eq!(
        output(&linked)["register_item_id"],
        json!(benefit_row.to_string()),
        "{linked}"
    );
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND gate = 'benefit_profile' AND status = 'approved'
            AND (meta->>'benefit_id' = $2 OR meta->>'target' = ('benefit/' || $2))",
    )
    .bind(seeded.tenant_id)
    .bind(&benefit)
    .fetch_one(&pg.super_pool)
    .await
    .expect("approved benefit_profile gate");
    assert_eq!(gates, 1, "the active profile has its approved gate");
    running.shutdown().await;
}

/// @verify=T10P2.3 — a missing transition baseline is measured and the realization plan names its
/// post-closure owner, so the programme close gate passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p2_3_transition_baselines_are_measured_and_plan_names_owner() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Realization programme").await;
    let programme_id = Uuid::parse_str(&programme).unwrap();
    let owner = owner_job(&pg, &seeded).await;
    let (status, created) = running
        .invoke(
            "benefits.create",
            TOKEN,
            complete_benefit(&programme, "BEN-R", owner),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let benefit = text(output(&created), "id");
    let benefit_id = Uuid::parse_str(&benefit).unwrap();

    let (status, transition) = running
        .invoke(
            "benefits.transition_upsert",
            TOKEN,
            json!({"benefit_id": benefit, "readiness": {"ready": true}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{transition}");
    assert!(
        output(&transition)["baseline_measured_at"].is_null(),
        "{transition}"
    );

    let (status, measured) = running
        .invoke(
            "benefits.baseline",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "actual_value": 14.0,
                "unit": "hours",
                "method": "weekly timestamps",
                "measured_at": "2026-11-01T00:00:00Z",
                "evidence": {"ref": "baseline-reading"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{measured}");
    let (baseline_at, baseline_value): (Option<chrono::DateTime<chrono::Utc>>, Option<f64>) =
        sqlx::query_as(
            "SELECT baseline_measured_at, baseline_value::float8
               FROM benefit_transition WHERE tenant_id = $1 AND benefit_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(benefit_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("transition after baseline");
    assert!(
        baseline_at.is_some(),
        "the baseline timestamp is recorded on the transition"
    );
    assert_eq!(baseline_value, Some(14.0));

    let project =
        create_project(&running, "Definition project", Some(&programme), Some("P0")).await;
    let project_id = Uuid::parse_str(&project).unwrap();
    let plan: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status, meta)
         VALUES ($1, 'benefits_realization_plan', $2, 'Realization plan', $3, 'approved', '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("plan-{}", Uuid::now_v7().simple()))
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("plan asset");
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status)
         VALUES ($1, 'closure', $2, 'Closure', $3, 'approved')",
    )
    .bind(seeded.tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("closure asset");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let refused =
        conveyor_store::spine::assert_programme_can_close_tx(&mut tx, seeded.tenant, programme_id)
            .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(conveyor_store::spine::PlanStoreError::Illegal(
                conveyor_domain::spine::PlanError::PostClosureOwnerMissing
            ))
        ),
        "the close gate refuses the plan with no owner: {refused:?}"
    );

    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key)
         VALUES ($1, 'closure', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("owner-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("post-closure job");
    let (status, plan_out) = running
        .invoke(
            "benefits.realization_plan",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "governed_asset_id": plan,
                "post_closure_owner": job,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{plan_out}");
    let meta: Value = sqlx::query_scalar("SELECT meta FROM governed_asset WHERE id = $1")
        .bind(plan)
        .fetch_one(&pg.super_pool)
        .await
        .expect("plan meta");
    assert_eq!(meta["post_closure_owner"], json!(job.to_string()), "{meta}");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let accepted =
        conveyor_store::spine::assert_programme_can_close_tx(&mut tx, seeded.tenant, programme_id)
            .await;
    tx.commit().await.expect("commit");
    assert!(
        accepted.is_ok(),
        "the close gate accepts the plan: {accepted:?}"
    );
    running.shutdown().await;
}

/// @verify=T10P2.4 — a profile's status agrees with its derived realisation row; the snapshot and
/// metrics report any disagreement and none once reconciled.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p2_4_benefit_status_agrees_with_realisation() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Status agreement programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (status, created) = running
        .invoke(
            "benefits.create",
            TOKEN,
            complete_benefit(&programme, "B-REAL", owner),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let benefit = text(output(&created), "id");
    support::approve_benefit_profile_gate(&running, &benefit).await;

    let enacted = "2026-11-20T00:00:00Z";
    let (status, _) = running
        .invoke(
            "benefits.transition_upsert",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": enacted}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    for (kind, at, value) in [
        ("baseline", "2026-11-01T00:00:00Z", 14.0),
        ("post", "2026-11-21T00:00:00Z", 9.0),
    ] {
        let (status, reading) = running
            .invoke(
                "benefits.measure",
                TOKEN,
                json!({
                    "benefit_id": benefit,
                    "kind": kind,
                    "target_value": 8.0,
                    "actual_value": value,
                    "unit": "hours",
                    "method": "weekly timestamps",
                    "measured_at": at,
                    "evidence": {"ref": format!("{kind}-reading")},
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{reading}");
    }
    let (status, profile) = running
        .invoke(
            "benefits.get",
            TOKEN,
            json!({"id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{profile}");
    let version = output(&profile)["version"].as_i64().expect("version");
    let (status, realized) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{realized}");
    assert_eq!(output(&realized)["status"], "realized", "{realized}");

    let data = snapshot(&pg, seeded.tenant).await;
    let row = data.msp["benefit_realisation"]
        .as_array()
        .expect("realisation rows")
        .iter()
        .find(|row| row["reference"] == "B-REAL")
        .expect("B-REAL row");
    assert_eq!(row["state"], "realised", "{row}");
    assert_eq!(row["status_disagreement"], false, "{row}");
    assert_eq!(
        data.programme_health["benefits"]["status_disagreements"],
        json!(0)
    );

    let (status, metrics) = running
        .invoke(
            "metrics.programme",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{metrics}");
    assert_eq!(
        output(&metrics)["benefit_status_disagreements"],
        json!([]),
        "{metrics}"
    );
    let metric_row = output(&metrics)["benefits"]
        .as_array()
        .expect("benefits")
        .iter()
        .find(|row| row["reference"] == "B-REAL")
        .expect("metric row");
    assert_eq!(metric_row["realisation_state"], "realised", "{metric_row}");
    assert_eq!(metric_row["status_disagreement"], false, "{metric_row}");

    // A draft status against the realised row is reported as a disagreement; reconciling clears it.
    sqlx::query(
        "UPDATE benefit_profile SET status = 'draft', version = version + 1 WHERE id = $1::uuid",
    )
    .bind(&benefit)
    .execute(&pg.super_pool)
    .await
    .expect("force disagreement");
    let bad = snapshot(&pg, seeded.tenant).await;
    let bad_row = bad.msp["benefit_realisation"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["reference"] == "B-REAL")
        .expect("row");
    assert_eq!(bad_row["status_disagreement"], true, "{bad_row}");
    assert_eq!(
        bad.programme_health["benefits"]["status_disagreements"],
        json!(1)
    );

    let (status, profile) = running
        .invoke(
            "benefits.get",
            TOKEN,
            json!({"id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{profile}");
    let version = output(&profile)["version"].as_i64().expect("version");
    let (status, fixed) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{fixed}");
    let good = snapshot(&pg, seeded.tenant).await;
    assert_eq!(
        good.programme_health["benefits"]["status_disagreements"],
        json!(0)
    );
    running.shutdown().await;
}

/// @verify=T10P2.5 — the programme health report consumes `never_refused`: gates with decided
/// approvals and no rejection/refusal are broken; a refusal or rejection clears the flag.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10p2_5_never_refused_gate_flag_has_a_governance_consumer() {
    let (pg, _running, seeded) = fixture().await;
    for gate in ["tranche_review", "benefit_review"] {
        for index in 0..2 {
            sqlx::query(
                "INSERT INTO approval (tenant_id, gate, kind, status, meta)
                 VALUES ($1, $2, 'gate', 'approved', jsonb_build_object('n', $3::int))",
            )
            .bind(seeded.tenant_id)
            .bind(gate)
            .bind(index)
            .execute(&pg.super_pool)
            .await
            .expect("approval");
        }
    }
    let first = snapshot(&pg, seeded.tenant).await;
    let broken = first.programme_health["governance"]["broken_gates"]
        .as_array()
        .expect("broken_gates");
    assert!(broken.contains(&json!("tranche_review")), "{broken:?}");
    assert!(broken.contains(&json!("benefit_review")), "{broken:?}");
    let tranche = first.programme_health["governance"]["gates"]
        .as_array()
        .expect("gates")
        .iter()
        .find(|row| row["gate"] == "tranche_review")
        .expect("tranche gate row");
    assert_eq!(tranche["status"], "broken", "{tranche}");

    // A recorded refusal clears the flag for the tranche gate.
    sqlx::query(
        "INSERT INTO gate_refusal (tenant_id, gate, action, reason)
         VALUES ($1, 'tranche_review', 'tranches.review', 'tranche_evidence_missing')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("gate refusal");
    // A rejection clears it for the benefit gate.
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'benefit_review', 'gate', 'rejected', '{}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("rejected approval");
    let second = snapshot(&pg, seeded.tenant).await;
    let broken = second.programme_health["governance"]["broken_gates"]
        .as_array()
        .expect("broken_gates");
    assert!(!broken.contains(&json!("tranche_review")), "{broken:?}");
    assert!(!broken.contains(&json!("benefit_review")), "{broken:?}");
    let tranche = second.programme_health["governance"]["gates"]
        .as_array()
        .expect("gates")
        .iter()
        .find(|row| row["gate"] == "tranche_review")
        .expect("tranche gate row");
    assert_eq!(tranche["refused"], json!(1), "{tranche}");
    assert_eq!(tranche["status"], "ok", "{tranche}");
    _running.shutdown().await;
}
