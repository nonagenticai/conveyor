#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-05 state per tranche/project acceptance tests.
//!
//! The coverage read and the declared/computed diff are served at HEAD by `coverage.read` and
//! `coverage.diff`; PR-ARCH-05 steps 3–4 name those served actions since the session-23
//! procedure refresh (46deefc30d).
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-05-1 declared_set_and_exit
//! @verify=proc-PR-ARCH-05-2 measured_and_tranche_diff
//! @verify=proc-PR-ARCH-05-3 state_table_artefact
//! @verify=proc-PR-ARCH-05-4 review_and_record

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    text(value, field).parse().expect("a uuid field")
}

struct TrancheFixture {
    f: arch::Fixture,
    programme: Uuid,
    tranche: Uuid,
    next_tranche: Uuid,
    project: String,
    card: Value,
    list_id: Uuid,
}

async fn fixture() -> TrancheFixture {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);

    let programme = arch::created(
        &f.running,
        "programmes.create",
        json!({ "name": "Tranche-state programme" }),
        None,
    )
    .await;
    let programme_id = uuid_of(&programme, "id");
    let tranche = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 0,
            "name": "Tranche 0",
            "entry_criteria": [{ "criterion": "entry reviewed" }],
            "exit_criteria": [{ "criterion": "tranche exit text" }],
        }),
        None,
    )
    .await;
    let tranche_id = uuid_of(&tranche, "id");
    let next = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 1,
            "name": "Tranche 1",
            "entry_criteria": [],
            "exit_criteria": [],
        }),
        None,
    )
    .await;
    let next_tranche = uuid_of(&next, "id");

    let project = arch::created(
        &f.running,
        "projects.create",
        json!({
            "title": "Tranche-state delivery",
            "project_type_code": "delivery",
            "programme_id": programme_id,
            "tranche_id": tranche_id,
        }),
        None,
    )
    .await;
    let project_id = text(&project, "id");
    let view = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": project_id }),
        None,
    )
    .await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let list_id = uuid_of(&lane["list"], "id");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": "PR-ARCH-05 state review card",
            "card_type_code": "feature",
        }),
        None,
    )
    .await;

    TrancheFixture {
        f,
        programme: programme_id,
        tranche: tranche_id,
        next_tranche,
        project: project_id,
        card,
        list_id,
    }
}

/// proc-PR-ARCH-05-1 — the declared set and exit text are read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn declared_set_and_exit() {
    let fx = fixture().await;
    let f = &fx.f;

    let tranches = arch::ok(
        &f.running,
        "tranches.list",
        json!({ "programme_id": fx.programme, "include_retired": false }),
        None,
    )
    .await;
    let rows = tranches["items"].as_array().expect("tranches.list items");
    assert_eq!(rows.len(), 2, "{tranches}");
    let first = rows
        .iter()
        .find(|row| row["id"] == fx.tranche.to_string())
        .expect("the reviewed tranche");
    assert_eq!(
        first["exit_criteria"],
        json!([{ "criterion": "tranche exit text" }]),
        "the exit text is recorded without change: {first}"
    );
    assert_eq!(first["number"].as_i64(), Some(0), "{first}");

    let project = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": fx.project }),
        None,
    )
    .await;
    assert_eq!(text(&project["project"], "id"), fx.project);
    let programme = arch::ok(
        &f.running,
        "programmes.get",
        json!({ "id": fx.programme }),
        None,
    )
    .await;
    assert_eq!(text(&programme, "id"), fx.programme.to_string());
    assert_eq!(text(&programme, "name"), "Tranche-state programme");
    assert_eq!(text(&fx.card, "card_type_code"), "feature");
}

/// proc-PR-ARCH-05-2 — measured status and declared/computed tranche are computed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn measured_and_tranche_diff() {
    let fx = fixture().await;
    let f = &fx.f;

    let read = arch::ok(
        &f.running,
        "coverage.read",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    assert_eq!(text(&read, "mode"), "read_time");
    assert_eq!(text(&read["declared"], "id"), fx.project, "{read}");
    assert_eq!(
        text(&read["declared"], "tranche_id"),
        fx.tranche.to_string(),
        "the declared tranche is quoted: {read}"
    );
    assert_eq!(
        text(&read["snapshots"], "coverage_record_sha256").len(),
        64,
        "the measured source carries its snapshot hash: {read}"
    );
    assert!(read["unmeasured"].is_array(), "{read}");
    assert!(read["notes"].is_array(), "{read}");

    let diff = arch::ok(
        &f.running,
        "coverage.diff",
        json!({ "programme_id": fx.programme, "tranche_id": fx.tranche }),
        None,
    )
    .await;
    assert_eq!(text(&diff, "programme_id"), fx.programme.to_string());
    assert_eq!(text(&diff, "programme_name"), "Tranche-state programme");
    assert!(
        diff["declared_count"].as_i64().unwrap_or(0) >= 1,
        "both tranche numbers are shown: {diff}"
    );
    assert!(diff["recorded_count"].as_i64().is_some(), "{diff}");
    let tranches = diff["tranches"].as_array().expect("diff tranches");
    assert_eq!(tranches.len(), 1, "{diff}");
    assert_eq!(tranches[0]["number"].as_i64(), Some(0), "{diff}");
    assert_eq!(
        tranches[0]["criteria_evaluation"],
        json!("unmeasured"),
        "{diff}"
    );
}

/// proc-PR-ARCH-05-3 — the state table is written as a typed artefact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn state_table_artefact() {
    let fx = fixture().await;
    let f = &fx.f;
    let measured = arch::ok(
        &f.running,
        "coverage.read",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    let declared_status = text(&measured["declared"], "status");

    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let mut extra =
        arch::artifact_extra(f, &fx.project, "gap_analysis", "matrix", artifact_type_id).await;
    extra["entries"] = json!([{
        "axis_a": fx.project,
        "axis_b": "tranche-0",
        "value": {
            "project": fx.project,
            "declared_status": declared_status,
            "measured_status": "to_measure",
            "status_quoted": "to_measure",
            "tranche": 0,
        },
        "position": 0
    }]);
    let artifact =
        arch::artifact(&f.running, "e", "hld", "matrix", "state-by-tranche", extra).await;
    let artifact_id = arch::id_of(&artifact);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": artifact_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("state table entries");
    assert_eq!(rows.len(), 1, "one entry per project: {entries}");
    assert_eq!(
        text(&rows[0]["value"], "status_quoted"),
        "to_measure",
        "no status is upgraded above the measured status: {entries}"
    );
    assert_eq!(
        text(&rows[0]["value"], "declared_status"),
        declared_status,
        "{entries}"
    );
}

/// proc-PR-ARCH-05-4 — the review decides and its record is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_and_record() {
    let fx = fixture().await;
    let f = &fx.f;
    let policy = json!({
        "name": "Tranche review",
        "decision_rule": "majority",
        "quorum": 1,
        "agenda_sources": [],
        "required_participation": [],
        "evidence_minimum": 0
    });
    let meeting = arch::created(
        &f.running,
        "meetings.schedule",
        json!({
            "title": "Tranche 0 review",
            "description": "Review the tranche state",
            "list_id": fx.list_id,
            "meeting_type_key": "tranche_review",
            "policy": policy,
            "convener_kind": "app_user",
            "convener_id": f.seeded.user_id,
        }),
        None,
    )
    .await;
    let meeting_id = text(&meeting, "id");
    let opened = arch::ok(
        &f.running,
        "meetings.open",
        json!({ "meeting_id": meeting_id }),
        None,
    )
    .await;
    assert_eq!(text(&opened, "status"), "live", "{opened}");

    let item_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'risk', 'Tranche review item', 'open') RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&fx.project).expect("project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the agenda item subject");
    let agenda = arch::created(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "register_item",
            "resolved_id": item_id,
            "participating_departments": [],
            "evidence_refs": [],
        }),
        None,
    )
    .await;
    let agenda_item_id = text(&agenda, "id");

    arch::created(
        &f.running,
        "meetings.invite",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": f.seeded.user_id,
            "seat": "chair",
        }),
        None,
    )
    .await;
    arch::ok(
        &f.running,
        "meetings.respond",
        json!({ "meeting_id": meeting_id, "response": "accepted" }),
        None,
    )
    .await;
    let closed = arch::ok(
        &f.running,
        "meetings.close_item",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": agenda_item_id,
            "outcome": "information",
        }),
        None,
    )
    .await;
    assert_eq!(
        text(&closed["item"], "outcome"),
        "information",
        "the item closes with one outcome: {closed}"
    );

    // The chair's approval row and decision record for the minutes.
    let meeting_uuid: Uuid = meeting_id.parse().expect("meeting id");
    let card_id: Uuid =
        sqlx::query_scalar("SELECT card_id FROM meeting WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(meeting_uuid)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the meeting card");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, card_id, meta)
         VALUES ($1, 'minutes', 'meeting', 'approved', 1, $2, $3) RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(card_id)
    .bind(json!({ "meeting_id": meeting_id }))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the chair approval");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, participant_kind,
             decision, note, decided_by_kind, via)
         VALUES ($1, $2, $3, 'human', 'approve', '', 'human', '{\"surface\":\"web\"}'::jsonb)",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .bind(f.seeded.user_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("the chair decision");
    let minutes = arch::created(
        &f.running,
        "meetings.minutes_publish",
        json!({
            "meeting_id": meeting_id,
            "approval_id": approval,
            "title": "Tranche 0 minutes",
            "lines": [{
                "agenda_item_id": agenda_item_id,
                "text": "Reviewed the declared tranche state; the chair decided the minutes",
            }],
        }),
        None,
    )
    .await;
    assert_eq!(text(&minutes, "status"), "approved", "{minutes}");

    let document =
        support::tranche_review_document(&f.running, "dev:alice", &fx.programme.to_string()).await;
    // The tranche ends only when its member project is closed on a decided gate (#4597).
    support::close::approve_closure_gate(&f.pg, &f.seeded, &fx.project).await;
    sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(Uuid::parse_str(&fx.project).expect("project id"))
        .execute(&f.pg.super_pool)
        .await
        .expect("close the member project");
    let mut evidence = support::tranche_review_evidence(&f.pg, &f.seeded, fx.tranche).await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let input = json!({
        "id": fx.tranche,
        "decision": "continue",
        "delegation_ref": f.delegation,
        "document_id": document,
        "evidence": evidence,
    });
    let gate = support::review_gate(&f.running, "dev:alice", &input).await;
    let (status, reviewed) = f
        .running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "the tranche review records: {reviewed}");
    assert_eq!(
        reviewed["output"]["state"],
        json!("closed"),
        "the review closes the tranche: {reviewed}"
    );

    let contract = arch::live_contract(f, &fx.project, "delivery_contract", "f").await;
    let review = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": fx.project,
            "contract_id": contract,
            "level": "consistent",
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "the tranche review record was published" }],
            "evidence": { "ref": "tranche review", "delegation_ref": f.delegation },
        }),
        None,
    )
    .await;
    assert_eq!(text(&review, "level"), "consistent", "{review}");
    assert!(fx.next_tranche != fx.tranche);
}
