//! T19 (#606) D2 — the agenda is an L0 query, not a model's choice; a deciding item names
//! exactly one pre-opened approval with its evidence.
//!
//! `cargo test -p conveyor-api --test meetings_agenda`.

use crate::meetings;

use serde_json::{Value, json};
use uuid::Uuid;

fn policy_with(sources: Value, evidence_minimum: i64) -> Value {
    json!({
        "name": "Board",
        "decision_rule": "majority",
        "quorum": 1,
        "agenda_sources": sources,
        "required_participation": [],
        "evidence_minimum": evidence_minimum
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn the_item_set_is_l0_over_the_sources() {
    let f = meetings::fixture().await;
    let approval = meetings::approval(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "docs/plans/T19-decision-forums.md"}]),
    )
    .await;
    let risk = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "risk").await;
    let issue = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "issue").await;

    let policy = policy_with(
        json!([
            {"kind": "approval"},
            {"kind": "register_item", "kinds": ["risk", "dependency"]}
        ]),
        1,
    );
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;

    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let items = detail["agenda"].as_array().expect("agenda rows");
    assert_eq!(items.len(), 2, "{detail}");
    let mut resolved: Vec<(String, Uuid)> = items
        .iter()
        .map(|item| {
            (
                item["resolved_kind"].as_str().expect("kind").to_owned(),
                item["resolved_id"]
                    .as_str()
                    .expect("id")
                    .parse()
                    .expect("uuid"),
            )
        })
        .collect();
    resolved.sort();
    assert_eq!(
        resolved,
        vec![
            ("approval".to_owned(), approval),
            ("register_item".to_owned(), risk),
        ],
        "the item set is the query's rows, and the excluded kind is absent"
    );
    let issue_text = issue.to_string();
    assert!(
        !items
            .iter()
            .any(|item| item["resolved_id"].as_str() == Some(issue_text.as_str())),
        "an unlisted register kind is not on the agenda"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_item_without_evidence_is_refused() {
    let f = meetings::fixture().await;
    let policy = policy_with(json!([]), 1);
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, json!([])).await;

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": approval,
            "evidence_refs": [],
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "item_evidence_missing", "{refused}");

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM meeting_agenda_item WHERE tenant_id = $1 AND resolved_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count items");
    assert_eq!(rows, 0, "the refused item wrote no row");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_item_names_exactly_one_approval() {
    let f = meetings::fixture().await;
    let policy = policy_with(json!([]), 0);
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, json!([])).await;

    let item = meetings::created(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": approval,
            "evidence_refs": [{"kind": "document", "ref": "readme.md"}],
        }),
        None,
    )
    .await;
    assert_eq!(item["resolved_kind"], "approval", "{item}");
    assert_eq!(item["resolved_id"], approval.to_string(), "{item}");

    // The resolved object is a single id; a second item over the same approval is a conflict,
    // never a second row. There is no shape in which one item names two approvals.
    let (status, refused) = meetings::call(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": approval,
            "evidence_refs": [{"kind": "document", "ref": "readme.md"}],
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");
}

/// @verify=MEETSEAT.6 — an approval-source meeting agenda does not list a delivery gate the
/// meeting cannot decide, and `meetings.agenda_add` refuses one.
#[tokio::test(flavor = "multi_thread")]
async fn a_delivery_gate_is_not_listed_on_an_approval_agenda() {
    let f = meetings::fixture().await;
    let tenant = f.seeded.tenant_id;
    let plain = meetings::approval(
        &f.pg,
        tenant,
        json!([{"kind": "document", "ref": "docs/plans/T19-decision-forums.md"}]),
    )
    .await;

    // A project-scoped development gate (no run).
    let project_gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'development_projects.review', 'development', 'pending', 1,
                 '{\"evidence\": []}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the project-scoped development gate");

    // A run-scoped development gate.
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant)
    .bind(f.project_id.parse::<Uuid>().expect("project uuid"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the run");
    let run_gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'development_projects.merge_gate', 'development', 'pending', 1,
                 '{\"evidence\": []}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(run)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the run-scoped development gate");

    // A work-package `card_done` gate.
    let delivery_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the delivery card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         SELECT $1, b.id, $2, $3, 'Work package', 900
           FROM board b
          WHERE b.tenant_id = $1 AND b.project_id = $4
          LIMIT 1
         RETURNING id",
    )
    .bind(tenant)
    .bind(f.list_id)
    .bind(delivery_type)
    .bind(f.project_id.parse::<Uuid>().expect("project uuid"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the work-package card");
    let card_done: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta, card_id)
         VALUES ($1, 'card_done', 'card_dod', 'pending', 1, '{\"evidence\": []}'::jsonb, $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(card)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the work-package card_done gate");

    let policy = policy_with(json!([{"kind": "approval"}]), 0);
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;

    // The agenda lists only the approval the meeting can decide.
    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let items = detail["agenda"].as_array().expect("agenda rows");
    let listed: Vec<Uuid> = items
        .iter()
        .filter(|item| item["resolved_kind"] == "approval")
        .map(|item| {
            item["resolved_id"]
                .as_str()
                .expect("resolved id")
                .parse()
                .expect("uuid")
        })
        .collect();
    assert_eq!(
        listed,
        vec![plain],
        "a delivery gate the meeting cannot decide is not on its agenda: {detail}"
    );
    for gate in [project_gate, run_gate, card_done] {
        assert!(
            !listed.contains(&gate),
            "gate {gate} must not be listed: {listed:?}"
        );
    }

    // `agenda_add` refuses the same gates.
    let (status, refused) = meetings::call(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": project_gate,
            "evidence_refs": [],
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"], "development_gate_meeting_unsupported",
        "{refused}"
    );

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": run_gate,
            "evidence_refs": [],
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"], "development_gate_meeting_unsupported",
        "{refused}"
    );

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": card_done,
            "evidence_refs": [],
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "work_package_card_done_gate", "{refused}");
}
