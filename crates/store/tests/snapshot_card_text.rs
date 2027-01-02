//! The text of a card is public by a reviewed list and a known origin (the card part of #4599).
//!
//! Every name here is invented.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const PERSON: &str = "Quillon Vastergard";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    project: Uuid,
    board: Uuid,
    member: Uuid,
}

async fn fixture() -> Fixture {
    let db = common::TestDb::fresh().await;
    let one = async |sql: &'static str, ids: &[Uuid]| -> Uuid {
        let mut query = sqlx::query_scalar(sql);
        for id in ids {
            query = query.bind(*id);
        }
        query.fetch_one(&db.super_pool).await.expect(sql)
    };
    let tenant = one(
        "INSERT INTO tenant (slug, name) VALUES ('card-text', 'Card text') RETURNING id",
        &[],
    )
    .await;
    let programme = one(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Card programme') RETURNING id",
        &[tenant],
    )
    .await;
    let project = one(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'CARDS', 'Cards', $2) RETURNING id",
        &[tenant, programme],
    )
    .await;
    let board = one(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
        &[tenant, project],
    )
    .await;
    one(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Ready', 0, 'active') RETURNING id",
        &[tenant, board],
    )
    .await;
    let mut f = Fixture {
        tenant: TenantId::from_uuid(tenant).expect("non-nil tenant"),
        project,
        board,
        member: Uuid::nil(),
        db,
    };
    f.member = f.account("human", true).await;
    f
}

impl Fixture {
    async fn account(&self, kind: &str, member: bool) -> Uuid {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (display_name, kind) VALUES ('Account ' || $1, $1) RETURNING id",
        )
        .bind(kind)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("insert an account");
        if member {
            sqlx::query(
                "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')",
            )
            .bind(self.tenant.as_uuid())
            .bind(id)
            .execute(&self.db.super_pool)
            .await
            .expect("insert a membership");
        }
        id
    }

    async fn card(
        &self,
        code: &str,
        name: &str,
        creator: Option<Uuid>,
        parent: Option<Uuid>,
        meta: Value,
    ) -> Uuid {
        let card_type: Uuid = sqlx::query_scalar(
            "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
             ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(code)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("upsert the card type");
        sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                               position, created_by, parent_card_id, meta)
             VALUES ($1, $2, (SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 LIMIT 1),
                     $3, $4, '', 1, $5, $6, $7)
             RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.board)
        .bind(card_type)
        .bind(name)
        .bind(creator)
        .bind(parent)
        .bind(meta)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("insert the card")
    }

    /// Run a statement whose parameters are the tenant and a card.
    async fn about(&self, sql: &'static str, card: Uuid) {
        sqlx::query(sql)
            .bind(self.tenant.as_uuid())
            .bind(card)
            .execute(&self.db.super_pool)
            .await
            .expect(sql);
    }

    async fn plan(&self, card: Uuid) {
        sqlx::query(
            "INSERT INTO wbs_node (tenant_id, kind, title, project_id, card_id)
             VALUES ($1, 'work_package', 'Planned', $2, $3)",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.project)
        .bind(card)
        .execute(&self.db.super_pool)
        .await
        .expect("insert the plan node");
    }

    async fn snapshot(&self) -> store::snapshot::SnapshotData {
        let mut tx = store::begin_scoped_read_only(&self.db.runtime, self.tenant)
            .await
            .expect("scoped read-only tx");
        let data = store::snapshot::snapshot_tx(&mut tx, self.tenant)
            .await
            .expect("the snapshot");
        tx.rollback().await.expect("roll back the read");
        data
    }
}

fn row(section: &Value, id: Uuid) -> &Value {
    section
        .as_array()
        .expect("a section array")
        .iter()
        .find(|row| row["id"] == json!(id.to_string()))
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// A withheld row is exactly this set of keys: ids, the archive state and the marker.
fn assert_withheld(row: &Value) {
    let mut keys: Vec<&str> = row
        .as_object()
        .expect("a card row")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "archived_at",
            "board_id",
            "card_type_id",
            "id",
            "list_id",
            "name",
            "parent_card_id",
            "task_lists",
            "withheld"
        ],
        "a withheld row carries structure only"
    );
    assert!(row["name"].is_null(), "{row}");
    assert_eq!(row["withheld"], true, "{row}");
    assert_eq!(row["task_lists"], json!([]), "{row}");
}

/// @verify=CARDTEXT.1 — a card of a type nobody reviewed keeps no text and does not name its type,
/// also when a member wrote it. The rule covers a type this repository has never heard of.
#[tokio::test]
async fn a_type_nobody_reviewed_is_withheld() {
    let f = fixture().await;
    let mut hidden = Vec::new();
    for code in ["crm_lead", "lead", "meeting", "a_type_added_next_year"] {
        hidden.push(f.card(code, PERSON, Some(f.member), None, json!({})).await);
    }
    let shown = f
        .card(
            "development_chore",
            "Sweep",
            Some(f.member),
            None,
            json!({}),
        )
        .await;

    let data = f.snapshot().await;
    let cards = &data.work["cards"];
    for id in hidden {
        assert_withheld(row(cards, id));
        assert!(row(cards, id)["card_type_id"].is_null());
    }
    assert_eq!(row(cards, shown)["name"], "Sweep");
    assert!(row(cards, shown).get("withheld").is_none());
    assert!(!data.work.to_string().contains(PERSON));
    assert_eq!(data.work["card_text_rule"], "card-text/v1");
}

/// @verify=CARDTEXT.2 — a card that came from an enquiry is withheld, whatever its type, its
/// creator and its place in the plan. An enquiry is known by the record that names the card, and
/// by the keys an enquiry writes on it.
#[tokio::test]
async fn an_enquiry_is_withheld_under_a_reviewed_type() {
    let f = fixture().await;
    let listed = "development_chore";
    let mut hidden = Vec::new();
    for sql in [
        "INSERT INTO lead_capture (tenant_id, card_id, address, source)
         VALUES ($1, $2, 'quillon@example.invalid', 'website')",
        "INSERT INTO book_request (tenant_id, lead_card_id, email, language)
         VALUES ($1, $2, 'quillon@example.invalid', 'en')",
    ] {
        let card = f
            .card(listed, PERSON, Some(f.member), None, json!({}))
            .await;
        f.about(sql, card).await;
        f.plan(card).await;
        hidden.push(card);
    }
    for key in [
        "lead_source",
        "book_request_id",
        "book_followup",
        "book_followup_request_id",
        "email",
        "address",
        "consent_to_contact",
    ] {
        let meta = json!({ key: "x", "unit_key": "U-1" });
        hidden.push(f.card(listed, PERSON, Some(f.member), None, meta).await);
    }

    let data = f.snapshot().await;
    for id in hidden {
        assert_withheld(row(&data.work["cards"], id));
    }
    assert!(!data.work.to_string().contains(PERSON));
}

/// @verify=CARDTEXT.3 — a card is described only when its origin is known: a member wrote it, the
/// plan names it, or it carries a programme key. No creator, an agent, a service and a person who
/// is not a member are not an origin.
#[tokio::test]
async fn an_unknown_origin_is_withheld() {
    let f = fixture().await;
    let listed = "development_chore";
    let agent = f.account("agent", true).await;
    let service = f.account("service", true).await;
    let stranger = f.account("human", false).await;
    let mut hidden = Vec::new();
    for creator in [None, Some(agent), Some(service), Some(stranger)] {
        hidden.push(f.card(listed, PERSON, creator, None, json!({})).await);
    }
    // An empty key is no key.
    let blank = json!({ "unit_key": " ", "rework_key": "" });
    hidden.push(f.card(listed, PERSON, None, None, blank).await);

    let planned = f.card(listed, "Sweep", None, None, json!({})).await;
    f.plan(planned).await;
    // An agent is no origin by itself, but the plan and a programme key are, whoever wrote it.
    let by_agent = f.card(listed, "Sweep", Some(agent), None, json!({})).await;
    f.plan(by_agent).await;
    let keyed = json!({ "unit_key": "U-2" });
    let shown = [
        planned,
        by_agent,
        f.card(listed, "Sweep", Some(agent), None, keyed).await,
        f.card(listed, "Sweep", Some(f.member), None, json!({}))
            .await,
        f.card(listed, "Sweep", None, None, json!({ "unit_key": "U-1" }))
            .await,
        f.card(listed, "Sweep", None, None, json!({ "rework_key": "R-1" }))
            .await,
    ];

    let data = f.snapshot().await;
    for id in hidden {
        assert_withheld(row(&data.work["cards"], id));
    }
    for id in shown {
        assert_eq!(row(&data.work["cards"], id)["name"], "Sweep");
    }
}

/// @verify=CARDTEXT.4 — the text does not come back by a card that repeats it: the coach card
/// named after a withheld card, a coach card on that coach card, one that names no source, a
/// child card, and the incident section.
#[tokio::test]
async fn a_repeated_title_is_withheld_too() {
    let f = fixture().await;
    let writer = Some(f.member);
    let none = || json!({});
    let source = |id: Uuid| json!({ "interrupted_card_id": id });
    let private = f.card("crm_lead", PERSON, writer, None, none()).await;
    let title = format!("Coach: {PERSON}");
    let coach = f.card("coach", &title, writer, None, source(private)).await;
    let hidden = [
        coach,
        f.card("coach", &title, None, None, source(coach)).await,
        f.card("coach", &title, writer, None, none()).await,
        f.card("development_chore", &title, writer, Some(private), none())
            .await,
    ];
    let public = f
        .card("development_chore", "Sweep", writer, None, none())
        .await;
    let public_coach = f
        .card("coach", "Coach: Sweep", None, None, source(public))
        .await;
    let detail = json!({ "service": PERSON, "severity": "sev2",
                         "resolved_at": "2026-12-01T00:00:00Z" });
    let unknown = f.card("incident", PERSON, None, None, detail.clone()).await;
    let known = f.card("incident", "Outage", writer, None, detail).await;

    let data = f.snapshot().await;
    for id in hidden {
        assert_withheld(row(&data.work["cards"], id));
    }
    assert_eq!(
        row(&data.work["cards"], public_coach)["name"],
        "Coach: Sweep"
    );
    let incidents = &data.ops["incidents"];
    let withheld = row(incidents, unknown);
    assert_eq!(withheld["withheld"], true, "{withheld}");
    for key in ["name", "service", "severity", "resolved_at"] {
        assert!(withheld[key].is_null(), "{key}: {withheld}");
    }
    assert_eq!(row(incidents, known)["name"], "Outage");
    assert!(!data.work.to_string().contains(PERSON));
}

/// @verify=CARDTEXT.5 — the rule withholds text, not rows: the sections keep their counts, the
/// derived progress is the same, and the stored card is unchanged.
#[tokio::test]
async fn a_withheld_card_is_still_counted() {
    let f = fixture().await;
    let card = f
        .card("development_chore", PERSON, Some(f.member), None, json!({}))
        .await;
    let before = f.snapshot().await;
    assert_eq!(row(&before.work["cards"], card)["name"], PERSON);

    // Without its creator the origin of the same card is unknown.
    f.about(
        "UPDATE card SET created_by = NULL WHERE tenant_id = $1 AND id = $2",
        card,
    )
    .await;
    let after = f.snapshot().await;
    assert_withheld(row(&after.work["cards"], card));
    let count =
        |data: &store::snapshot::SnapshotData| data.work["cards"].as_array().expect("cards").len();
    assert_eq!(count(&after), count(&before));
    assert_eq!(after.work["progress"], before.work["progress"]);
    let stored: String = sqlx::query_scalar("SELECT name FROM card WHERE id = $1")
        .bind(card)
        .fetch_one(&f.db.super_pool)
        .await
        .expect("the stored card");
    assert_eq!(stored, PERSON, "the rule changes what is published only");
}

/// @verify=CARDTEXT.9 — an assignee is named only when they are a member. The id stays, so the
/// card still shows that it is assigned.
#[tokio::test]
async fn an_assignee_outside_the_tenant_is_not_named() {
    let f = fixture().await;
    let stranger = f.account("agent", false).await;
    let mut cards = Vec::new();
    for _ in 0..2 {
        cards.push(
            f.card(
                "development_chore",
                "Sweep",
                Some(f.member),
                None,
                json!({}),
            )
            .await,
        );
    }
    for (card, assignee) in [(cards[0], stranger), (cards[1], f.member)] {
        sqlx::query("UPDATE card SET assignee_id = $2 WHERE id = $1")
            .bind(card)
            .bind(assignee)
            .execute(&f.db.super_pool)
            .await
            .expect("assign the card");
    }

    let data = f.snapshot().await;
    let outside = row(&data.work["cards"], cards[0]);
    assert_eq!(outside["name"], "Sweep");
    assert_eq!(outside["assignee_id"], json!(stranger.to_string()));
    assert!(outside["assignee_name"].is_null(), "{outside}");
    assert_eq!(
        row(&data.work["cards"], cards[1])["assignee_name"],
        "Account human"
    );
    let people = data.work["people"].as_array().expect("people");
    assert!(
        people
            .iter()
            .all(|person| person["id"] != json!(stranger.to_string()))
    );
}

/// @verify=CARDTEXT.10 — a card without a known origin or of an unlisted type is described when the
/// reviewed list names it with the text it has now. A later change withholds it again, and a
/// review never outweighs an enquiry.
#[tokio::test]
async fn a_reviewed_card_is_described_until_it_changes() {
    let f = fixture().await;
    let none = || json!({});
    let chore = f
        .card("development_chore", "Sweep", None, None, none())
        .await;
    let coach = f.card("coach", "Sweep", None, None, none()).await;
    let detail = json!({ "service": "api", "severity": "sev2" });
    let incident = f.card("incident", "Drill", None, None, detail).await;
    let unlisted = f.card("meeting", "Sweep", None, None, none()).await;
    let enquiry = f
        .card(
            "development_chore",
            "Sweep",
            None,
            None,
            json!({ "email": "x" }),
        )
        .await;
    let plain = json!(["Sweep", null, null, null, null, null, 0, null]);
    let drill = json!([
        "Drill",
        null,
        "sev2",
        null,
        null,
        null,
        0,
        ["api", null, null, null, null, null, null]
    ]);
    let list: String = [
        (chore, &plain),
        (coach, &plain),
        (incident, &drill),
        (unlisted, &plain),
        (enquiry, &plain),
    ]
    .iter()
    .map(|(card, text)| {
        let sum = store::public_card_text::card_text_checksum(text);
        format!("{card} {sum} 2026-12-31 reader\n")
    })
    .collect();
    let described = async |list: &str| {
        let mut tx = store::begin_scoped_read_only(&f.db.runtime, f.tenant)
            .await
            .expect("scoped read-only tx");
        store::public_card_text::described_cards_by_tx(&mut tx, f.tenant, list)
            .await
            .expect("the described cards")
    };

    assert!(described("").await.is_empty());
    assert_eq!(
        described(&list).await,
        [chore, coach, incident, unlisted].into()
    );
    f.about(
        "UPDATE card SET name = 'Swept' WHERE tenant_id = $1 AND id = $2",
        chore,
    )
    .await;
    f.about(
        "INSERT INTO task_list (tenant_id, card_id, name, position) VALUES ($1, $2, 'Steps', 0)",
        coach,
    )
    .await;
    f.about(
        "UPDATE card SET meta = meta || '{\"service\": \"web\"}' WHERE tenant_id = $1 AND id = $2",
        incident,
    )
    .await;
    assert_eq!(described(&list).await, [unlisted].into());
}

/// @verify=CARDTEXT.12 — every column that refers to a card is classified as an enquiry or not, and
/// a new one is found in the schema.
#[tokio::test]
async fn every_table_that_refers_to_a_card_is_classified() {
    use store::public_card_text::{CARD_TABLES, card_columns_tx, unclassified};
    let f = fixture().await;
    let mut conn = f.db.super_pool.acquire().await.expect("a connection");
    let columns = card_columns_tx(&mut conn).await.expect("read the schema");
    for (table, column, _) in CARD_TABLES {
        assert!(
            columns.contains(&((*table).to_owned(), (*column).to_owned())),
            "{table}.{column} is classified and does not exist"
        );
    }
    assert_eq!(unclassified(columns), Vec::<(String, String)>::new());

    for sql in [
        "CREATE TABLE made_up_note (id uuid, tenant_id uuid, card_id uuid)",
        "CREATE TABLE made_up_link (id uuid, subject uuid REFERENCES card (id))",
    ] {
        sqlx::query(sql)
            .execute(&mut *conn)
            .await
            .expect("create a table");
    }
    let columns = card_columns_tx(&mut conn).await.expect("read the schema");
    let found = [("made_up_link", "subject"), ("made_up_note", "card_id")];
    assert_eq!(
        unclassified(columns),
        found.map(|(table, column)| (table.to_owned(), column.to_owned()))
    );
}

/// @verify=CARDTEXT.13 — a table nobody classified is counted in the report of the build. Its rows
/// are not published and the card they name keeps its text.
#[tokio::test]
async fn an_unclassified_table_does_not_blank_a_card() {
    let f = fixture().await;
    let card = f
        .card(
            "development_chore",
            "Sweep",
            Some(f.member),
            None,
            json!({}),
        )
        .await;
    for sql in [
        "CREATE TABLE made_up_note (tenant_id uuid, card_id uuid, body text)",
        "GRANT SELECT ON made_up_note TO PUBLIC",
        "CREATE TABLE made_up_secret (tenant_id uuid, card_id uuid)",
        "REVOKE ALL ON made_up_secret FROM PUBLIC, conveyor_runtime",
    ] {
        sqlx::query(sql)
            .execute(&f.db.super_pool)
            .await
            .expect("make a table");
    }
    for _ in 0..2 {
        f.about(
            "INSERT INTO made_up_note VALUES ($1, $2, 'Quillon Vastergard')",
            card,
        )
        .await;
    }

    let data = f.snapshot().await;
    assert_eq!(row(&data.work["cards"], card)["name"], "Sweep");
    assert_eq!(
        data.report.unclassified_tables,
        [
            ("made_up_note".to_owned(), Some(2)),
            ("made_up_secret".to_owned(), None),
        ]
        .into()
    );
    let report = data.report.to_string();
    assert!(report.contains("made_up_note: 2 row(s)"), "{report}");
    assert!(!report.contains(PERSON) && !report.contains(&card.to_string()));
    for section in [&data.work, &data.ops, &data.msp, &data.architecture] {
        assert!(!section.to_string().contains(PERSON));
    }
}
