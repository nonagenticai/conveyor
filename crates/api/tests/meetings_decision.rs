//! T19 (#606) D4 — the outcome arithmetic: per-seat decision rows, majority/unanimous/chair,
//! ties, observer exclusion, P4 and the approval's stricter policy.
//!
//! `cargo test -p conveyor-api --test meetings_decision`.

use crate::meetings;

use serde_json::{Value, json};
use uuid::Uuid;

type DecisionRow = (String, Option<Uuid>, Option<Uuid>, String, String);

fn policy_with(required: Value, quorum: i64, rule: &str) -> Value {
    json!({
        "name": "Board",
        "decision_rule": rule,
        "quorum": quorum,
        "agenda_sources": [],
        "required_participation": required,
        "evidence_minimum": 0
    })
}

async fn seat(
    f: &meetings::Fixture,
    meeting_id: &str,
    kind: &str,
    participant: Uuid,
    department: Option<Uuid>,
    stance: &str,
) {
    meetings::invite(f, meeting_id, kind, participant, "member", department).await;
    meetings::respond(f, meeting_id, kind, participant, "accepted").await;
    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let item_id = detail["agenda"][0]["id"].as_str().expect("agenda item");
    meetings::position(f, meeting_id, item_id, kind, participant, stance, "web").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn majority_records_each_seat_and_keeps_dissent() {
    let f = meetings::fixture().await;
    let departments = [
        meetings::department(&f.pg, f.seeded.tenant_id, "Architecture").await,
        meetings::department(&f.pg, f.seeded.tenant_id, "Engineering").await,
        meetings::department(&f.pg, f.seeded.tenant_id, "Operations").await,
    ];
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let owner = meetings::member(&f.pg, f.seeded.tenant_id, "dev:owner").await;
    let policy = policy_with(
        json!({"departments": departments.map(|id| json!({"id": id, "minimum": 1}))}),
        3,
        "majority",
    );
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;

    let approval = meetings::approval(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;
    meetings::agenda_add(
        &f,
        &meeting_id,
        "approval",
        approval,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;

    seat(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        Some(departments[0]),
        "approve",
    )
    .await;
    seat(
        &f,
        &meeting_id,
        "app_user",
        bob,
        Some(departments[1]),
        "approve",
    )
    .await;
    seat(
        &f,
        &meeting_id,
        "app_user",
        owner,
        Some(departments[2]),
        "reject",
    )
    .await;

    let result = meetings::ok(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": meetings::ok(
            &f.running, "meetings.get", json!({"meeting_id": meeting_id}), None
        ).await["agenda"][0]["id"]}),
        None,
    )
    .await;
    assert_eq!(result["item"]["outcome"], "decision", "{result}");
    assert_eq!(result["approval_status"], "approved", "{result}");
    assert_eq!(result["decisions_written"], 3, "{result}");

    let rows: Vec<DecisionRow> = sqlx::query_as(
        "SELECT decision, approver_id, job_binding_id, participant_kind,
                via->>'surface'
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
          ORDER BY decision",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("decision rows");
    assert_eq!(rows.len(), 3, "one row per qualifying seat");
    assert_eq!(
        rows.iter().filter(|row| row.0 == "reject").count(),
        1,
        "the dissent is kept"
    );
    assert!(
        rows.iter().all(|row| row.1.is_some() && row.2.is_none()),
        "human seats use approver_id"
    );
    assert!(
        rows.iter()
            .all(|row| row.3 == "human" && row.4 == "meeting"),
        "every row is a human seat on the meeting surface"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_meeting_never_lowers_dual_control() {
    let f = meetings::fixture().await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval_with(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "readme.md"}]),
        2,
        None,
        None,
    )
    .await;
    let item = meetings::agenda_add(
        &f,
        &meeting_id,
        "approval",
        approval,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;
    let item_id = meetings::id_of(&item);
    meetings::invite(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        "member",
        None,
    )
    .await;
    meetings::respond(&f, &meeting_id, "app_user", f.seeded.user_id, "accepted").await;
    meetings::position(
        &f,
        &meeting_id,
        &item_id,
        "app_user",
        f.seeded.user_id,
        "approve",
        "web",
    )
    .await;

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "meeting_approval_stricter", "{refused}");

    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count decisions");
    assert_eq!(decisions, 0, "a refused close writes no row");
    let (outcome,): (Option<String>,) =
        sqlx::query_as("SELECT outcome FROM meeting_agenda_item WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(item_id.parse::<Uuid>().expect("item uuid"))
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("item outcome");
    assert_eq!(outcome, None, "the item stays open for more positions");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tie_defers_and_observers_do_not_count() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let owner = meetings::member(&f.pg, f.seeded.tenant_id, "dev:owner").await;
    let dave = meetings::member(&f.pg, f.seeded.tenant_id, "dev:dave").await;
    let eve = meetings::member(&f.pg, f.seeded.tenant_id, "dev:eve").await;
    let policy = policy_with(json!([]), 4, "majority");
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;

    let approval = meetings::approval(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;
    meetings::agenda_add(
        &f,
        &meeting_id,
        "approval",
        approval,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;

    seat(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        None,
        "approve",
    )
    .await;
    seat(&f, &meeting_id, "app_user", bob, None, "approve").await;
    seat(&f, &meeting_id, "app_user", owner, None, "reject").await;
    seat(&f, &meeting_id, "app_user", dave, None, "reject").await;

    // The observer approves; if the observer counted the result would be 3-2, not a tie.
    meetings::invite(&f, &meeting_id, "app_user", eve, "observer", None).await;
    meetings::respond(&f, &meeting_id, "app_user", eve, "accepted").await;
    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let item_id = detail["agenda"][0]["id"].as_str().expect("agenda item");
    meetings::position(&f, &meeting_id, item_id, "app_user", eve, "approve", "web").await;

    let result = meetings::ok(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_id}),
        None,
    )
    .await;
    assert_eq!(result["item"]["outcome"], "deferred", "{result}");
    assert_eq!(result["item"]["defer_reason"], "tie", "{result}");
    assert_eq!(result["decisions_written"], 0, "{result}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_conflict_rule_excludes_the_judged_seat() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let card = meetings::judged_card(
        &f.pg,
        f.seeded.tenant_id,
        &f.project_id,
        f.list_id,
        f.seeded.user_id,
    )
    .await;
    let policy = policy_with(json!([]), 2, "majority");
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval_with(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "readme.md"}]),
        1,
        Some(card),
        None,
    )
    .await;
    meetings::agenda_add(
        &f,
        &meeting_id,
        "approval",
        approval,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;

    seat(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        None,
        "approve",
    )
    .await;
    seat(&f, &meeting_id, "app_user", bob, None, "approve").await;

    let result = meetings::ok(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": meetings::ok(
            &f.running, "meetings.get", json!({"meeting_id": meeting_id}), None
        ).await["agenda"][0]["id"]}),
        None,
    )
    .await;
    assert_eq!(result["item"]["outcome"], "decision", "{result}");
    assert_eq!(result["decisions_written"], 1, "{result}");

    let rows: Vec<(Option<Uuid>,)> = sqlx::query_as(
        "SELECT approver_id FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("decision rows");
    assert_eq!(rows.len(), 1, "the executor's seat is not a decision");
    assert_eq!(rows[0].0, Some(bob), "only the independent seat counts");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_unanimous_reject_resolves_rejected() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let policy = policy_with(json!([]), 2, "unanimous");
    let meeting = meetings::schedule(&f, "board", Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(
        &f.pg,
        f.seeded.tenant_id,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;
    meetings::agenda_add(
        &f,
        &meeting_id,
        "approval",
        approval,
        json!([{"kind": "document", "ref": "readme.md"}]),
    )
    .await;
    seat(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        None,
        "approve",
    )
    .await;
    seat(&f, &meeting_id, "app_user", bob, None, "reject").await;

    let result = meetings::ok(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": meetings::ok(
            &f.running, "meetings.get", json!({"meeting_id": meeting_id}), None
        ).await["agenda"][0]["id"]}),
        None,
    )
    .await;
    assert_eq!(result["item"]["outcome"], "decision", "{result}");
    assert_eq!(result["approval_status"], "rejected", "{result}");
    assert_eq!(result["decisions_written"], 2, "{result}");
}

/// A meeting may not resolve a work-package `card_done` gate: that gate is decided only
/// through its laya/reviewer/human close chain.
#[tokio::test(flavor = "multi_thread")]
async fn a_meeting_cannot_resolve_a_work_package_card_done_gate() {
    let f = meetings::fixture().await;
    let delivery_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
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
    .bind(f.seeded.tenant_id)
    .bind(f.list_id)
    .bind(delivery_type)
    .bind(f.project_id.parse::<Uuid>().expect("project uuid"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the work-package card");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, gate, kind, status, required_decisions, meta, card_id)
         VALUES ($1, 'card_done', 'card_dod', 'pending', 1, $2, $3)
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(json!({"evidence": [{"kind": "document", "id": "ev"}]}))
    .bind(card)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the pending card_done gate");

    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    // The agenda refuses the gate too: the meeting can never decide it.
    let (status, refused_add) = meetings::call(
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
    assert_eq!(status, 422, "{refused_add}");
    assert_eq!(
        refused_add["type"], "work_package_card_done_gate",
        "{refused_add}"
    );
    // Put the gate on the agenda directly so the close itself is proven to refuse.
    let item_id: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting_agenda_item
             (tenant_id, meeting_id, sequence, resolved_kind, resolved_id, evidence_refs)
         VALUES ($1, $2, 1, 'approval', $3, '[]'::jsonb)
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_id.parse::<Uuid>().expect("meeting uuid"))
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the agenda item directly");
    let item_id = item_id.to_string();
    seat(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        None,
        "approve",
    )
    .await;

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_id}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "work_package_card_done_gate", "{refused}");

    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count decisions");
    assert_eq!(decisions, 0, "a refused meeting writes no decision rows");
    let status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(approval)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("approval status");
    assert_eq!(status, "pending", "the work-package gate stays pending");
}

/// A gate named `gate` on the agenda of a live meeting; it needs `quorum` approving seats.
async fn meeting_on_gate(f: &meetings::Fixture, gate: &str, quorum: i64) -> (String, Uuid) {
    meeting_by_rule(f, gate, quorum, "majority").await
}

/// [`meeting_on_gate`] under this decision rule.
async fn meeting_by_rule(
    f: &meetings::Fixture,
    gate: &str,
    quorum: i64,
    rule: &str,
) -> (String, Uuid) {
    let policy = policy_with(json!([]), quorum, rule);
    // A policy defines a new meeting type, so every meeting gets its own.
    let key = format!("board_{}", Uuid::now_v7().simple());
    let meeting = meetings::schedule(f, &key, Some(policy), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(f, &meeting_id).await;
    let evidence = json!([{"kind": "document", "ref": "readme.md"}]);
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, evidence.clone()).await;
    sqlx::query("UPDATE approval SET gate = $2, required_decisions = $3::int WHERE id = $1")
        .bind(approval)
        .bind(gate)
        .bind(quorum)
        .execute(&f.pg.super_pool)
        .await
        .expect("name the gate");
    meetings::agenda_add(f, &meeting_id, "approval", approval, evidence).await;
    (meeting_id, approval)
}

/// Register `account` as `kind`.
async fn register(f: &meetings::Fixture, account: Uuid, kind: &str) {
    sqlx::query("UPDATE app_user SET kind = $2 WHERE id = $1")
        .bind(account)
        .bind(kind)
        .execute(&f.pg.super_pool)
        .await
        .expect("register the account");
}

/// Close the first agenda item, whatever the answer.
async fn close_first_item(f: &meetings::Fixture, meeting_id: &str) -> Value {
    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let (status, body) = meetings::call(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": detail["agenda"][0]["id"]}),
        None,
    )
    .await;
    assert!(status < 500, "{status}: {body}");
    meetings::output(&body).clone()
}

/// Close the first agenda item, whatever the answer, and read the gate and its decisions.
async fn close_and_read(
    f: &meetings::Fixture,
    meeting_id: &str,
    approval: Uuid,
) -> (String, Vec<String>) {
    close_first_item(f, meeting_id).await;
    read_gate(f, approval).await
}

/// The gate's status and the kinds its decisions are stored with.
async fn read_gate(f: &meetings::Fixture, approval: Uuid) -> (String, Vec<String>) {
    sqlx::query_as(
        "SELECT a.status,
                COALESCE(array_agg(d.decided_by_kind) FILTER (WHERE d.id IS NOT NULL), '{}')
           FROM approval a LEFT JOIN approval_decision d ON d.approval_id = a.id
          WHERE a.id = $1 GROUP BY a.status",
    )
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the gate")
}

/// conveyor#4616: a seat counts as a person's only when its account is registered as a person.
/// Also proves PERSON.1
#[tokio::test(flavor = "multi_thread")]
async fn an_agent_accounts_seat_is_not_a_persons_decision() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    for gate in ["meeting_test", "projects.close"] {
        for (kind, expected) in [
            ("agent", ("pending".to_owned(), Vec::new())),
            (
                "human",
                (
                    "approved".to_owned(),
                    vec!["human".to_owned(), "human".to_owned()],
                ),
            ),
        ] {
            register(&f, bob, "human").await;
            let (meeting_id, approval) = meeting_on_gate(&f, gate, 2).await;
            seat(
                &f,
                &meeting_id,
                "app_user",
                f.seeded.user_id,
                None,
                "approve",
            )
            .await;
            seat(&f, &meeting_id, "app_user", bob, None, "approve").await;
            register(&f, bob, kind).await;
            let read = close_and_read(&f, &meeting_id, approval).await;
            assert_eq!(read, expected, "{gate} with bob as {kind}");
        }
    }
}

/// On a gate that a meeting decides, a person's rejection stops the approval, and the rejection of
/// an account that is not a person is left out of the count.
#[tokio::test(flavor = "multi_thread")]
async fn a_persons_rejection_counts_and_an_agent_accounts_is_left_out() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let owner = meetings::member(&f.pg, f.seeded.tenant_id, "dev:owner").await;
    for gate in ["meeting_test", "projects.close"] {
        for (kind, status, decisions) in [("human", "rejected", 3), ("agent", "approved", 2)] {
            register(&f, bob, "human").await;
            let (meeting_id, approval) = meeting_by_rule(&f, gate, 2, "unanimous").await;
            for (account, stance) in [
                (f.seeded.user_id, "approve"),
                (owner, "approve"),
                (bob, "reject"),
            ] {
                seat(&f, &meeting_id, "app_user", account, None, stance).await;
            }
            register(&f, bob, kind).await;
            assert_eq!(
                close_and_read(&f, &meeting_id, approval).await,
                (status.to_owned(), vec!["human".to_owned(); decisions]),
                "{gate}, rejected by bob as {kind}"
            );
        }
    }
}

/// Where the chair decides a gate, the chair is a person: the item is deferred while the chair's
/// seat does not count, and decided when it does.
#[tokio::test(flavor = "multi_thread")]
async fn the_chair_that_decides_a_gate_is_a_person() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    for (kind, deferred, expected) in [
        (
            "agent",
            json!("chair_position_missing"),
            ("pending".to_owned(), Vec::new()),
        ),
        (
            "human",
            Value::Null,
            (
                "approved".to_owned(),
                vec!["human".to_owned(), "human".to_owned()],
            ),
        ),
    ] {
        register(&f, bob, "human").await;
        let (meeting_id, approval) = meeting_by_rule(&f, "meeting_test", 1, "chair").await;
        meetings::invite(&f, &meeting_id, "app_user", bob, "chair", None).await;
        meetings::respond(&f, &meeting_id, "app_user", bob, "accepted").await;
        seat(
            &f,
            &meeting_id,
            "app_user",
            f.seeded.user_id,
            None,
            "approve",
        )
        .await;
        let detail = meetings::ok(
            &f.running,
            "meetings.get",
            json!({"meeting_id": meeting_id}),
            None,
        )
        .await;
        let item = detail["agenda"][0]["id"].as_str().expect("agenda item");
        meetings::position(&f, &meeting_id, item, "app_user", bob, "approve", "web").await;
        register(&f, bob, kind).await;

        let closed = close_first_item(&f, &meeting_id).await;
        assert_eq!(closed["item"]["defer_reason"], deferred, "{kind}: {closed}");
        assert_eq!(
            read_gate(&f, approval).await,
            expected,
            "the chair as {kind}"
        );
    }
}

/// conveyor#4616: on a gate a person votes for themselves; a delegate does not, whatever kind of
/// account it is.
/// Also proves PERSON.1
#[tokio::test(flavor = "multi_thread")]
async fn nobody_votes_on_another_persons_seat_on_a_gate() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let (meeting_id, approval) = meeting_on_gate(&f, "meeting_test", 1).await;
    let owner =
        meetings::invite(&f, &meeting_id, "app_user", f.seeded.user_id, "chair", None).await;
    meetings::created(
        &f.running,
        "meetings.invite",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "seat": "delegate",
            "delegated_from": meetings::id_of(&owner),
        }),
        None,
    )
    .await;
    meetings::respond(&f, &meeting_id, "app_user", f.seeded.user_id, "accepted").await;
    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let vote = json!({
        "meeting_id": meeting_id,
        "agenda_item_id": detail["agenda"][0]["id"],
        "participant_kind": "app_user",
        "participant_id": f.seeded.user_id,
        "stance": "approve",
        "surface": "web",
    });
    for (kind, expected) in [
        ("agent", (403, "human_only_gate")),
        ("human", (409, "own_vote_only")),
    ] {
        register(&f, bob, kind).await;
        let (status, body) = meetings::call_as(
            &f.running,
            "dev:bob",
            "meetings.position",
            vote.clone(),
            None,
        )
        .await;
        assert_eq!(
            (status, body["type"].as_str().unwrap_or_default()),
            expected,
            "bob as {kind}: {body}"
        );
    }

    let (status, body) = meetings::call(&f.running, "meetings.position", vote, None).await;
    assert_eq!(status, 201, "the person's own vote: {body}");
    assert_eq!(
        close_and_read(&f, &meeting_id, approval).await,
        ("approved".to_owned(), vec!["human".to_owned()])
    );
}
