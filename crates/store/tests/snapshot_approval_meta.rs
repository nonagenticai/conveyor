//! Approval evidence follows the origin of its card (#4720).
//!
//! `crates/store/src/public_approval_meta.txt` lists the known fields and the form of each value.
//! Every value in these fixtures is made up.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const LIST: &str = include_str!("../src/public_approval_meta.txt");
const SENTENCE: &str = "a made-up sentence nobody reviewed";
const SENDER: &str = "made-up-sender";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const FEATURE: &str = "Feature: a reviewed list

  @verify=FIXTURE.1
  Scenario: the list decides
    Given a list
    When it is read
    Then it decides
";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    /// A project of the programme.
    project: Uuid,
    /// A card the projection describes, and one whose origin is unknown.
    shown: Uuid,
    hidden: Uuid,
    approver: Uuid,
}

async fn fixture() -> Fixture {
    let db = common::TestDb::fresh().await;
    let tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('evidence', 'Evidence') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let approver: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ('Approver') RETURNING id")
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the approver");
    let mut f = Fixture {
        tenant: TenantId::from_uuid(tenant).expect("non-nil tenant"),
        project: Uuid::nil(),
        shown: Uuid::nil(),
        hidden: Uuid::nil(),
        approver,
        db,
    };
    let programme = f
        .add(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Example programme') RETURNING id",
            &[],
        )
        .await;
    f.project = f
        .add(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, 'EXAMPLE', 'Example', $2) RETURNING id",
            &[programme],
        )
        .await;
    let board = f
        .add(
            "INSERT INTO board (tenant_id, project_id, name, position)
             VALUES ($1, $2, 'Board', 0) RETURNING id",
            &[f.project],
        )
        .await;
    f.add(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Ready', 0, 'active') RETURNING id",
        &[board],
    )
    .await;
    f.shown = f
        .card("development_chore", json!({"unit_key": "U-1"}))
        .await;
    f.hidden = f.card("development_chore", json!({})).await;
    f
}

/// Who an approval belongs to.
#[derive(Default, Clone, Copy)]
struct Parents {
    project: Option<Uuid>,
    card: Option<Uuid>,
    run: Option<Uuid>,
}

impl Fixture {
    /// Insert one row; `$1` is the tenant and the ids follow.
    async fn add(&self, sql: &'static str, ids: &[Uuid]) -> Uuid {
        let mut query = sqlx::query_scalar(sql).bind(self.tenant.as_uuid());
        for id in ids {
            query = query.bind(*id);
        }
        query.fetch_one(&self.db.super_pool).await.expect(sql)
    }

    async fn card(&self, code: &str, meta: Value) -> Uuid {
        sqlx::query(
            "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(self.tenant.as_uuid())
        .bind(code)
        .execute(&self.db.super_pool)
        .await
        .expect("insert the card type");
        sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                               position, meta)
             SELECT $1, l.board_id, l.id, t.id, 'Example', '', 1, $3
               FROM list l, card_type t
              WHERE l.tenant_id = $1 AND t.tenant_id = $1 AND t.code = $2
             RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(code)
        .bind(meta)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("insert the card")
    }

    async fn run_of(&self, card: Uuid) -> Uuid {
        self.add(
            "INSERT INTO run (tenant_id, project_id, card_id, status, scenario_keys,
                              work_package_spec_version)
             VALUES ($1, $2, $3, 'succeeded', ARRAY['the-list-decides']::text[],
                     (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $3))
             RETURNING id",
            &[self.project, card],
        )
        .await
    }

    /// The parents of an approval with a shown origin.
    fn of_project(&self) -> Parents {
        Parents {
            project: Some(self.project),
            ..Parents::default()
        }
    }

    async fn approval(&self, gate: &str, parents: Parents, meta: &Value) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, project_id, card_id, run_id, gate, kind, status, meta)
             VALUES ($1, $2, $3, $4, $5, 'gate', 'approved', $6) RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(parents.project)
        .bind(parents.card)
        .bind(parents.run)
        .bind(gate)
        .bind(meta)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("insert the approval")
    }

    async fn decision(&self, approval: Uuid, via: &Value) {
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note, via)
             VALUES ($1, $2, $3, 'approve', $4, $5)",
        )
        .bind(self.tenant.as_uuid())
        .bind(approval)
        .bind(self.approver)
        .bind(SENTENCE)
        .bind(via)
        .execute(&self.db.super_pool)
        .await
        .expect("insert the decision");
    }

    async fn board(&self) -> Uuid {
        self.add(
            "INSERT INTO governance_body (tenant_id, kind, key, name, status)
             VALUES ($1, 'architecture_board', 'example', 'Example board', 'active') RETURNING id",
            &[],
        )
        .await
    }

    async fn specify(&self, card: Uuid) {
        let mut tx = store::begin_scoped(&self.db.owner, self.tenant)
            .await
            .expect("scoped tx");
        let met = json!({"met": true, "evidence": "a made-up reason"});
        store::work_package_spec::upsert_tx(
            &mut tx,
            self.tenant,
            card,
            &store::work_package_spec::NewWorkPackageSpec {
                story_persona: "a reader".to_owned(),
                story_action: "read the list".to_owned(),
                story_benefit: "the list is known".to_owned(),
                feature: FEATURE.to_owned(),
                dor: json!({
                    "independent": met, "negotiable": met, "valuable": met,
                    "estimable": met, "small": met, "testable": met,
                }),
            },
        )
        .await
        .expect("insert the specification");
        tx.commit().await.expect("commit the specification");
    }

    async fn snapshot(&self) -> store::snapshot::SnapshotData {
        let mut tx = store::begin_scoped_read_only(&self.db.runtime, self.tenant)
            .await
            .expect("scoped read-only tx");
        let data = store::snapshot::snapshot_tx(&mut tx, self.tenant)
            .await
            .expect("the snapshot");
        tx.rollback().await.expect("rollback");
        data
    }

    /// Every approval and decision as it is stored.
    async fn stored(&self) -> Value {
        sqlx::query_scalar(
            "SELECT jsonb_build_array(
                        (SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM approval a),
                        (SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decision d))",
        )
        .fetch_one(&self.db.super_pool)
        .await
        .expect("the stored approvals")
    }
}

/// The published row of `rows` whose `field` is `id`.
fn row<'a>(rows: &'a Value, field: &str, id: Uuid) -> &'a Value {
    rows.as_array()
        .into_iter()
        .flatten()
        .find(|row| row[field] == id.to_string())
        .unwrap_or_else(|| panic!("the row of {id} is published"))
}

/// A value of the form that a line of the list gives.
fn value_of(form: &[&str], project: Uuid) -> Value {
    match form {
        ["count"] => json!(3),
        ["date"] => json!("2026-12-01"),
        ["kind", word, ..] => json!(word),
        ["target"] => json!(format!("project/{project}/close")),
        ["text"] => json!(SENTENCE),
        other => panic!("no such form: {other:?}"),
    }
}

/// The metadata whose only value is `leaf`, at a place of the list.
fn with_value_at(place: &str, leaf: Value) -> Value {
    let parts = place.replace("[]", ".[]");
    parts
        .split('.')
        .filter(|part| !part.is_empty())
        .rev()
        .fold(leaf, |inner, part| match part {
            "[]" => json!([inner]),
            "<key>" => json!({ "FIXTURE.1": inner }),
            field => json!({ field: inner }),
        })
}

/// @verify=APPMETA.11
#[tokio::test]
async fn evidence_of_a_shown_origin_is_published_in_full() {
    let f = fixture().await;
    let mut stored = Vec::new();
    for line in LIST.lines().filter(|line| line.starts_with("meta ")) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [_, place, form @ ..] = words.as_slice() else {
            panic!("a line without a place: {line}");
        };
        let meta = with_value_at(place, value_of(form, f.project));
        stored.push((f.approval("closure", f.of_project(), &meta).await, meta));
    }
    assert!(stored.len() > 100, "every known field is stored");
    let nested = json!([
        {"kind": "test", "ref": SENTENCE, "path": "docs/example/file.md"},
        {"evidence": [SENTENCE], "scenarios": {"the list decides": {"result": SENTENCE, "sha": SHA}}},
    ]);
    // A decision of a governance body, a demo credit, and an approval that cites a contract of
    // the programme: none of them has a project of its own.
    let body = json!({"body_id": f.board().await, "reason": SENTENCE, "evidence": nested});
    let board = f
        .approval("architecture_board", Parents::default(), &body)
        .await;
    f.decision(board, &json!({})).await;
    let demo = f
        .approval(
            "cadences.demo",
            f.of_project(),
            &json!({"evidence": nested}),
        )
        .await;
    let contract = f
        .add(
            "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title)
             VALUES ($1, $2, 'delivery_contract', 'b', 'Example') RETURNING id",
            &[f.project],
        )
        .await;
    let cites = json!({"subject_id": contract, "reason": SENTENCE});
    let cited = f
        .approval("architecture_board", Parents::default(), &cites)
        .await;
    // The same, but the contract names the approval.
    let named = f
        .approval(
            "architecture_board",
            Parents::default(),
            &json!({"reason": SENTENCE}),
        )
        .await;
    f.add(
        "UPDATE architecture_contract SET approval_id = $3 WHERE tenant_id = $1 AND id = $2
         RETURNING id",
        &[contract, named],
    )
    .await;

    let data = f.snapshot().await;
    for (id, meta) in &stored {
        assert_eq!(row(&data.work["approvals"], "id", *id)["meta"], *meta);
    }
    let decisions = &data.architecture["board_decisions"];
    assert_eq!(row(decisions, "id", board)["meta"], body);
    assert_eq!(
        row(decisions, "id", board)["decisions"][0]["note"],
        SENTENCE
    );
    assert_eq!(row(decisions, "id", cited)["meta"], cites);
    assert_eq!(row(decisions, "id", named)["meta"]["reason"], SENTENCE);
    assert_eq!(
        row(&data.msp["demo_credits"], "id", demo)["evidence"],
        nested
    );
    assert!(data.report.unknown_fields().is_empty());
}

/// @verify=APPMETA.12
#[tokio::test]
async fn an_unknown_field_is_withheld_and_reported() {
    let f = fixture().await;
    let meta = json!({
        "target": format!("project/{}/close", f.project),
        "reason": SENTENCE,
        "field_of_tomorrow": SENDER,
        "evidence": [{"kind": "test", "ref": SENTENCE, "field_of_tomorrow": {"deep": SENDER}}],
    });
    let known = f.approval("closure", f.of_project(), &meta).await;
    let unknown = f
        .approval(
            "closure",
            Parents {
                card: Some(f.hidden),
                ..Parents::default()
            },
            &meta,
        )
        .await;

    let data = f.snapshot().await;
    for (id, text) in [(known, SENTENCE), (unknown, "withheld")] {
        assert_eq!(
            row(&data.work["approvals"], "id", id)["meta"],
            json!({
                "target": meta["target"],
                "reason": text,
                "evidence": [{"kind": "test", "ref": text}],
            })
        );
    }
    assert_eq!(
        data.report.unknown_fields(),
        [
            ("approval.meta", ".evidence[].field_of_tomorrow", 2),
            ("approval.meta", ".field_of_tomorrow", 2),
        ]
    );
    let report = data.report.to_string();
    assert!(!report.contains(SENTENCE) && !report.contains(SENDER));
}

/// @verify=APPMETA.13
#[tokio::test]
async fn a_withheld_card_takes_precedence() {
    let f = fixture().await;
    let mut approvals = Vec::new();
    for card in [f.shown, f.hidden] {
        let coach = f.card("coach", json!({"interrupted_card_id": card})).await;
        let run = f.run_of(card).await;
        let interruption = f
            .add(
                "INSERT INTO coach_interruption
                     (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
                      window_ends_at)
                 VALUES ($1, $2, $3, $4, 'sig-' || $3::text, now() + interval '1 day') RETURNING id",
                &[coach, card, run],
            )
            .await;
        let project = f.of_project();
        for (parents, mut meta) in [
            (
                Parents {
                    card: Some(card),
                    ..project
                },
                json!({}),
            ),
            (
                Parents {
                    run: Some(run),
                    ..project
                },
                json!({}),
            ),
            (project, json!({"target": format!("card/{card}/archive")})),
            (project, json!({"proposed_input": {"id": card}})),
            (project, json!({"interruption_id": interruption})),
            (
                project,
                json!({"description": format!("about {card}, in a sentence")}),
            ),
        ] {
            meta["reason"] = json!(SENTENCE);
            meta["evidence"] = json!([{"ref": SENTENCE, "run_id": Uuid::now_v7()}]);
            let id = f.approval("closure", parents, &meta).await;
            f.decision(id, &json!({"channel": "web", "surface": SENTENCE}))
                .await;
            approvals.push((card, id, meta));
        }
    }

    let data = f.snapshot().await;
    for (card, id, meta) in &approvals {
        let public = &row(&data.work["approvals"], "id", *id)["meta"];
        let via = &row(&data.work["approval_decisions"], "approval_id", *id)["via"];
        if *card == f.shown {
            assert_eq!(public, meta);
            assert_eq!(via["surface"], SENTENCE);
        } else {
            assert!(!public.to_string().contains(SENTENCE), "{public}");
            assert!(!public.to_string().contains("in a sentence"), "{public}");
            assert_eq!(
                public["evidence"][0]["run_id"],
                meta["evidence"][0]["run_id"]
            );
            assert_eq!(*via, json!({"channel": "web", "surface": "withheld"}));
        }
    }
}

/// @verify=APPMETA.14
#[tokio::test]
async fn an_unknown_origin_keeps_its_structure() {
    let f = fixture().await;
    let id = Uuid::now_v7();
    let meta = |body: Value| {
        json!({
            "body_id": body,
            "subject_kind": "contract",
            "subject_id": SENTENCE,
            "delegation_ref": id,
            "attempt": 2,
            "resume": {"resumed_at": "2026-12-01T10:00:00Z", "note": "TBD"},
            "evidence": [
                {"kind": "baseline", "id": id, "ref": SENTENCE, "pr_number": 12},
                {"path": "docs/example/file.md", "scenario": "the-list-decides", "merge_sha": SHA},
                {"evidence": [SENTENCE, id]},
                {"scenarios": {"the list decides": {"result": "passed", "sha": SHA}}},
            ],
        })
    };
    let public = |body: Value| {
        json!({
            "body_id": body,
            "subject_kind": "contract",
            "subject_id": "withheld",
            "delegation_ref": id,
            "attempt": 2,
            "resume": {"resumed_at": "2026-12-01T10:00:00Z", "note": "placeholder"},
            "evidence": [
                {"kind": "baseline", "id": id, "ref": "withheld", "pr_number": 12},
                {"path": "withheld", "scenario": "withheld", "merge_sha": SHA},
                {"evidence": ["withheld", id]},
                {"scenarios": {"withheld-1": {"result": "withheld", "sha": SHA}}},
            ],
        })
    };
    // A body that does not exist, and a reference that cannot be read.
    let none = f
        .approval("architecture_board", Parents::default(), &meta(json!(id)))
        .await;
    let unreadable = f
        .approval(
            "architecture_board",
            Parents::default(),
            &meta(json!(SENTENCE)),
        )
        .await;
    f.decision(none, &json!({})).await;
    let demo = f
        .approval("cadences.demo", Parents::default(), &meta(json!(id)))
        .await;

    let data = f.snapshot().await;
    let decisions = &data.architecture["board_decisions"];
    assert_eq!(row(decisions, "id", none)["meta"], public(json!(id)));
    assert_eq!(
        row(decisions, "id", unreadable)["meta"],
        public(json!("withheld"))
    );
    assert_eq!(
        row(decisions, "id", none)["decisions"][0]["note"],
        "withheld"
    );
    assert_eq!(
        row(&data.msp["demo_credits"], "id", demo)["evidence"],
        public(json!(id))["evidence"]
    );
}

/// @verify=APPMETA.15
#[tokio::test]
async fn the_sender_is_never_published() {
    let f = fixture().await;
    let (delegation, meeting) = (Uuid::now_v7(), Uuid::now_v7());
    let channels = ["web", "telegram", "mcp", "webhook", "meeting"];
    let mut decided = Vec::new();
    for channel in channels {
        let approval = f.approval("closure", f.of_project(), &json!({})).await;
        f.decision(
            approval,
            &json!({
                "channel": channel, "delegation_ref": delegation, "meeting_id": meeting,
                "sender_ref": SENDER, "from_address": SENDER,
            }),
        )
        .await;
        decided.push((channel, approval));
    }

    let data = f.snapshot().await;
    for (channel, approval) in decided {
        assert_eq!(
            row(&data.work["approval_decisions"], "approval_id", approval)["via"],
            json!({"channel": channel, "delegation_ref": delegation, "meeting_id": meeting})
        );
    }
    assert!(!data.work.to_string().contains(SENDER));
    // The sender is left out on purpose; the other field is one that nobody listed.
    assert_eq!(
        data.report.unknown_fields(),
        [("approval_decision.via", ".from_address", channels.len())]
    );
}

/// @verify=APPMETA.3
#[tokio::test]
async fn the_stored_approval_is_unchanged() {
    let f = fixture().await;
    let meta = json!({"reason": SENTENCE, "field_of_tomorrow": SENTENCE});
    let of_card = |card| Parents {
        card: Some(card),
        ..Parents::default()
    };
    let shown = f.approval("closure", of_card(f.shown), &meta).await;
    let hidden = f.approval("closure", of_card(f.hidden), &meta).await;
    for approval in [shown, hidden] {
        f.decision(approval, &json!({"sender_ref": SENDER})).await;
    }
    let before = f.stored().await;

    let data = f.snapshot().await;
    assert_eq!(f.stored().await, before);
    assert_eq!(
        row(&data.work["approvals"], "id", shown)["meta"],
        json!({"reason": SENTENCE})
    );
    assert_eq!(
        row(&data.work["approvals"], "id", hidden)["meta"],
        json!({"reason": "withheld"})
    );
}

/// @verify=APPMETA.5
#[tokio::test]
async fn a_verified_row_stays_verified() {
    let f = fixture().await;
    // A type nobody reviewed, so the card stays withheld with a specification too.
    let hidden = f.card("meeting", json!({})).await;
    let mut runs = Vec::new();
    for card in [f.shown, hidden] {
        f.specify(card).await;
        let run = f.run_of(card).await;
        f.approval(
            "card_done",
            Parents {
                card: Some(card),
                project: Some(f.project),
                ..Parents::default()
            },
            &json!({
                "evidence": [
                    {"scenario": "the-list-decides", "run_id": run, "ref": SENTENCE},
                    {"scenario": "FIXTURE.1", "run_id": run},
                ],
                "evidence_source": "executed",
            }),
        )
        .await;
        runs.push(run);
    }

    let data = f.snapshot().await;
    assert_eq!(
        row(&data.work["cards"], "id", f.shown)["spec"]["dod"],
        json!([{
            "scenario": "the-list-decides",
            "verified": true,
            "source": "executed",
            "evidence": [
                {"scenario": "the-list-decides", "run_id": runs[0], "ref": SENTENCE},
                {"scenario": "FIXTURE.1", "run_id": runs[0]},
            ],
        }])
    );
    let card = row(&data.work["cards"], "id", hidden);
    assert!(card.get("spec").is_none(), "{card}");
    assert_eq!(card["scenarios_withheld"], 1, "{card}");
    let evidence = &data.work["approvals"]
        .as_array()
        .expect("approvals")
        .iter()
        .find(|approval| approval["card_id"] == json!(hidden))
        .expect("the approval of the withheld card")["meta"]["evidence"];
    assert_eq!(
        *evidence,
        json!([
            {"scenario": "withheld", "run_id": runs[1], "ref": "withheld"},
            {"scenario": "withheld", "run_id": runs[1]},
        ])
    );
}

/// Whether `scripts/verify-project.py` refuses this evidence of a demo credit.
fn credit_is_refused(evidence: &Value) -> bool {
    const PLACEHOLDERS: [&str; 9] = [
        "not measured",
        "no instrument",
        "unknown",
        "tbd",
        "to be determined",
        "n/a",
        "na",
        "placeholder",
        "none",
    ];
    fn text(value: &Value) -> String {
        match value {
            Value::Null => "None".to_owned(),
            Value::String(text) => text.clone(),
            Value::Array(items) => items.iter().map(text).collect::<Vec<_>>().join(" "),
            Value::Object(fields) => fields.values().map(text).collect::<Vec<_>>().join(" "),
            other => other.to_string(),
        }
    }
    let text = text(evidence).to_ascii_lowercase();
    let is_word = |at: Option<char>| at.is_some_and(|c| c.is_ascii_alphanumeric());
    let empty = match evidence {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        _ => false,
    };
    empty
        || PLACEHOLDERS.iter().any(|word| {
            text.match_indices(word).any(|(at, _)| {
                !is_word(text[..at].chars().next_back())
                    && !is_word(text[at + word.len()..].chars().next())
            })
        })
}

/// @verify=APPMETA.17
#[tokio::test]
async fn withheld_evidence_never_passes() {
    let f = fixture().await;
    let id = Uuid::now_v7().to_string();
    let values = [
        json!("TBD"),
        json!("n/a"),
        json!("not measured yet"),
        json!(null),
        json!(""),
        json!("unknown"),
        json!(id),
        json!(SENTENCE),
        json!(5),
        json!([]),
        json!({}),
    ];
    let mut generated = Vec::new();
    for value in &values {
        // Alone, in a known field, in an unknown one, nested, and beside a valid reference.
        for evidence in [
            value.clone(),
            json!([value]),
            json!([{ "ref": value }]),
            json!([{ "field_of_tomorrow": value }]),
            json!([{ "id": id }, { "field_of_tomorrow": value }]),
            json!([{ "id": id, "ref": value }]),
            json!([{ "evidence": [value] }]),
            json!({ "reason": value }),
        ] {
            let credit = f
                .approval(
                    "cadences.demo",
                    Parents::default(),
                    &json!({"evidence": evidence}),
                )
                .await;
            generated.push((credit, evidence));
        }
    }
    // A closure target is refused unless it is the close of this project.
    let mut targets = Vec::new();
    for target in [
        json!(format!("project/{}/close", Uuid::now_v7())),
        json!(format!("project/{}", f.project)),
        json!(SENTENCE),
        json!("TBD"),
        json!(["a", "list"]),
        json!({"note": SENTENCE}),
        json!(5),
    ] {
        let parents = Parents {
            project: Some(f.project),
            card: Some(f.hidden),
            ..Parents::default()
        };
        targets.push(
            f.approval("closure", parents, &json!({"target": target}))
                .await,
        );
    }

    let data = f.snapshot().await;
    let mut refused = 0;
    for (credit, evidence) in &generated {
        // The stored value of an absent or null list is read as an empty one.
        if credit_is_refused(evidence) {
            refused += 1;
            let public = &row(&data.msp["demo_credits"], "id", *credit)["evidence"];
            assert!(credit_is_refused(public), "{evidence} became {public}");
        }
    }
    assert!(
        refused > 40,
        "most of the generated rows are refused: {refused}"
    );
    for target in targets {
        let public = &row(&data.work["approvals"], "id", target)["meta"]["target"];
        assert!(
            public.as_str().is_some_and(
                |target| !target.is_empty() && target != format!("project/{}/close", f.project)
            ),
            "{public}"
        );
    }
}
