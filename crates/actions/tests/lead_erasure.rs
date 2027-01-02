//! #4773 — erase a website prospect's personal data on request.
//!
//! Every test runs the real actions on a real Postgres. A prospect comes in through the website's
//! form; `fixtures/erasable_prospect.sql` then adds one row in every other store, with one marker
//! word in every text. Whatever still holds the marker afterwards was not erased.
//!
//! The later job is in `apps/server/tests/lead_erasure_finish.rs`; the schema check
//! (LEADERASE.18) in `crates/store/tests/lead_erasure_coverage.rs`.

use std::collections::{BTreeMap, BTreeSet};

use crate::support;

use axum::response::IntoResponse;
use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext};
use conveyor_actions::{invoke, registry};
use conveyor_auth::{ChannelAuthority, Role};
use conveyor_domain::development::ApproverKind;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// The administrator who asks for an erasure and runs it.
const OWNER: &str = "dev:alice";
/// The marker of the person who is erased; the address is `{MARK}@example.test`.
const MARK: &str = "zqperson";

/// One tenant with a served app.
struct World {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl World {
    async fn new() -> World {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        World {
            pg,
            seeded,
            running,
        }
    }

    async fn call(&self, action: &str, token: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, token, input, None, None, None)
            .await
    }

    async fn done(&self, action: &str, input: Value, status: u16) -> Value {
        let (answered, body) = self.call(action, OWNER, input).await;
        assert_eq!(answered, status, "{action}: {body}");
        body["output"].clone()
    }

    /// Run one statement as the superuser.
    async fn sql(&self, sql: impl Into<String>) {
        sqlx::raw_sql(AssertSqlSafe(sql.into()))
            .execute(&self.pg.super_pool)
            .await
            .expect("run a fixture statement");
    }

    async fn count(&self, sql: impl Into<String>) -> i64 {
        sqlx::query_scalar(AssertSqlSafe(sql.into()))
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count rows")
    }

    /// Submit the website's form; returns the card.
    async fn prospect(&self, address: &str, name: &str) -> Uuid {
        let form = json!({
            "address": address,
            "name": name,
            "source": "site-one",
            "message": format!("Please call {name}"),
            "consent_to_contact": true,
            "meta": {"phone": name},
        });
        let sent = self.done("lead.capture", form, 201).await;
        sqlx::query_scalar("SELECT id FROM card WHERE meta->>'lead_reference' = $1")
            .bind(sent["capture_id"].as_str().expect("a reference"))
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the enquiry has a card")
    }

    /// Run a fixture file for one card.
    async fn fill(&self, fixture: &str, card: Uuid, mark: &str) {
        let (board, list): (Uuid, Uuid) =
            sqlx::query_as("SELECT board_id, list_id FROM card WHERE id = $1")
                .bind(card)
                .fetch_one(&self.pg.super_pool)
                .await
                .expect("read the card");
        let mut sql = fixture.to_owned();
        for (name, value) in [
            ("{tenant}", self.seeded.tenant_id.to_string()),
            ("{board}", board.to_string()),
            ("{list}", list.to_string()),
            ("{user}", self.seeded.user_id.to_string()),
            ("{card}", card.to_string()),
            ("{mark}", mark.to_owned()),
        ] {
            sql = sql.replace(name, &value);
        }
        self.sql(sql).await;
    }

    /// A prospect with a row in every store.
    async fn full_prospect(&self, mark: &str) -> Uuid {
        let card = self.prospect(&address(mark), mark).await;
        self.fill(EVERY_STORE, card, mark).await;
        card
    }

    async fn preview(&self, id: Uuid) -> Value {
        self.done("lead.erasure_preview", json!({"id": id}), 200)
            .await
    }

    /// Ask for an approval of exactly this plan.
    async fn request(&self, token: &str, id: Uuid, plan: &str) -> Uuid {
        let input = json!({
            "gate": "lead.erase",
            "kind": "action",
            "action": "lead.erase",
            "input": {"id": id, "plan_code": plan},
            "evidence_waiver_reason": "the preview is the evidence",
        });
        let (status, body) = self.call("approvals.request", token, input).await;
        assert!(matches!(status, 200 | 201), "approvals.request: {body}");
        uuid(&body["output"]["id"])
    }

    async fn decide(&self, token: &str, approval: Uuid) -> (u16, Value) {
        let input = json!({"approval_id": approval, "decision": "approve"});
        self.call("approvals.decide", token, input).await
    }

    /// Preview, ask as the owner and approve as the reviewer: the plan code and the approval.
    async fn approved(&self, id: Uuid) -> (String, Uuid) {
        let plan = plan_of(&self.preview(id).await);
        let approval = self.request(OWNER, id, &plan).await;
        let (status, body) = self.decide(support::REVIEWER, approval).await;
        assert_eq!(status, 200, "a person approves: {body}");
        (plan, approval)
    }

    async fn erase(&self, id: Uuid, plan: &str, approval: Uuid) -> (u16, Value) {
        let input = json!({"id": id, "plan_code": plan});
        self.running
            .invoke_approved("lead.erase", OWNER, input, None, approval)
            .await
    }

    /// Preview, approve and erase; returns the receipt.
    async fn erased(&self, id: Uuid) -> Value {
        let (plan, approval) = self.approved(id).await;
        let (status, body) = self.erase(id, &plan, approval).await;
        assert_eq!(status, 200, "lead.erase: {body}");
        body["output"].clone()
    }

    /// Call the engine itself, changed by `as_who`: another role, account, channel or caller.
    async fn engine(
        &self,
        action: &str,
        input: Value,
        as_who: impl FnOnce(&mut InvokeRequest),
    ) -> Result<InvokeOutcome, ActionError> {
        let mut request = crate::lead_capture::request(&self.seeded, action, "user", input);
        as_who(&mut request);
        invoke(&self.pg.runtime, registry(), self.seeded.tenant, request).await
    }

    /// Every row of the database, as text, that holds `needle` in any column. The needle is also
    /// looked for inside binary columns and as its plain SHA-256 hash.
    async fn rows_with(&self, needle: &str) -> BTreeMap<String, Vec<String>> {
        let hex: String = needle.bytes().map(|byte| format!("{byte:02x}")).collect();
        let hash: String = Sha256::digest(needle.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let needles: Vec<String> = [needle.to_owned(), hex, hash]
            .iter()
            .map(|needle| format!("%{needle}%"))
            .collect();
        let mut found = BTreeMap::new();
        for table in self.tables().await {
            let rows: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT whole_row::text FROM public.\"{table}\" AS whole_row
                  WHERE lower(whole_row::text) LIKE ANY($1) ORDER BY 1"
            )))
            .bind(&needles)
            .fetch_all(&self.pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("search {table}: {error}"));
            if !rows.is_empty() {
                found.insert(table, rows);
            }
        }
        found
    }

    async fn tables(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT table_name::text FROM information_schema.tables
              WHERE table_schema = 'public' AND table_type = 'BASE TABLE' ORDER BY 1",
        )
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("list the tables")
    }

    /// A hash of every table, without the two that record each call.
    async fn snapshot(&self) -> BTreeMap<String, String> {
        let mut hashes = BTreeMap::new();
        for table in self.tables().await {
            if matches!(
                table.as_str(),
                "audit_event" | "action_invocation" | "gate_refusal"
            ) {
                continue;
            }
            let hash: String = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT md5(coalesce(string_agg(whole_row::text, '|' ORDER BY whole_row::text), ''))
                   FROM public.\"{table}\" AS whole_row"
            )))
            .fetch_one(&self.pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("hash {table}: {error}"));
            hashes.insert(table, hash);
        }
        hashes
    }

    /// Assert that nothing changed since `before`, and name the tables that did.
    async fn unchanged(&self, before: &BTreeMap<String, String>, what: &str) {
        let after = self.snapshot().await;
        let changed: Vec<&String> = before
            .iter()
            .filter(|(table, hash)| after.get(*table) != Some(hash))
            .map(|(table, _)| table)
            .collect();
        assert!(changed.is_empty(), "{what} changed {changed:?}");
    }

    /// An account of one kind that is an administrator of the tenant.
    async fn account(&self, kind: &str) -> Uuid {
        let id = Uuid::now_v7();
        self.sql(format!(
            "INSERT INTO app_user (id, oidc_subject, email, display_name, kind)
             VALUES ('{id}', 'dev:{kind}-{id}', '{id}@dev.invalid', 'An account', '{kind}');
             INSERT INTO membership (tenant_id, user_id, role)
             VALUES ('{}', '{id}', 'admin')",
            self.seeded.tenant_id
        ))
        .await;
        id
    }
}

/// One row in every store that is erased.
const EVERY_STORE: &str = include_str!("fixtures/erasable_prospect.sql");
/// The records an accepted offer leaves behind.
const COMMERCIAL: &str = include_str!("fixtures/commercial_records.sql");

fn address(mark: &str) -> String {
    format!("{mark}@example.test")
}

fn uuid(value: &Value) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("no id in {value}"))
}

fn plan_of(preview: &Value) -> String {
    preview["plan_code"]
        .as_str()
        .expect("a plan code")
        .to_owned()
}

/// The refusal code of an HTTP reply.
fn code(body: &Value) -> &str {
    body["type"].as_str().unwrap_or_default()
}

fn refusal(result: Result<InvokeOutcome, ActionError>, what: &str) -> (u16, String) {
    match result {
        Ok(outcome) => panic!("{what} was not refused: {}", outcome.body),
        Err(error) => (error.status, error.code.to_string()),
    }
}

/// A call that somebody else makes in a person's name.
fn usage(kind: CallerKind, run: Option<Uuid>) -> UsageContext {
    UsageContext {
        caller_kind: kind,
        run_id: run,
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        call_role: None,
        correlation_id: None,
        benchmark_case_id: None,
    }
}

fn names(counts: &Value) -> BTreeSet<String> {
    counts
        .as_object()
        .expect("counts per place")
        .keys()
        .cloned()
        .collect()
}

/// @verify=LEADERASE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn preview_finds_every_record_of_the_address() {
    let world = World::new().await;
    let first = world.prospect(&address(MARK), MARK).await;
    // The same address in another capital, but a different enquiry: an identical resend is
    // deduplicated to the first card and would only exercise the repeat path.
    let second = world
        .prospect("ZqPerson@Example.Test", "ZqPerson Second")
        .await;
    assert_ne!(first, second, "a different enquiry is its own card");
    world.fill(EVERY_STORE, first, MARK).await;
    world.fill(COMMERCIAL, first, MARK).await;
    let bystander = world.prospect("else@example.test", "Somebody").await;

    let plan = world.preview(first).await;
    let deal: Uuid = sqlx::query_scalar(
        "SELECT o.card_id FROM opportunity o JOIN lead l ON l.id = o.lead_id WHERE l.card_id = $1",
    )
    .bind(first)
    .fetch_one(&world.pg.super_pool)
    .await
    .expect("the opportunity's card");
    let cards: BTreeSet<Uuid> = plan["cards"]
        .as_array()
        .expect("cards")
        .iter()
        .map(uuid)
        .collect();
    assert_eq!(cards, BTreeSet::from([first, second, deal]), "{plan}");
    assert!(!cards.contains(&bystander));
    assert_eq!(plan["erased"]["card"], json!(3), "{plan}");
    assert_eq!(plan["erased"]["lead_capture"], json!(2), "{plan}");
    assert_eq!(plan["erased"]["lead_held_enquiry"], json!(1), "{plan}");

    // Every place finds something: no statement of the list is dead.
    let mut seen = names(&plan["erased"]);
    seen.extend(names(&plan["kept"]));
    let all: BTreeSet<String> = store::lead_erasure::PLACES
        .iter()
        .map(|place| place.name.to_owned())
        .collect();
    assert_eq!(seen, all, "{plan}");

    // Every card of the person and the held enquiry lead to the same plan.
    let held: Uuid = sqlx::query_scalar("SELECT id FROM lead_held_enquiry WHERE status = 'held'")
        .fetch_one(&world.pg.super_pool)
        .await
        .expect("the held enquiry");
    for start in [second, deal, held] {
        assert_eq!(plan_of(&world.preview(start).await), plan_of(&plan));
    }
}

/// @verify=LEADERASE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn preview_is_read_only_and_holds_no_personal_data() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    world.fill(COMMERCIAL, card, MARK).await;
    let before = world.snapshot().await;
    let first = world.preview(card).await;
    let second = world.preview(card).await;
    assert_eq!(first, second);
    world.unchanged(&before, "a preview").await;
    let text = first.to_string().to_lowercase();
    assert!(!text.contains(MARK) && !text.contains('@'), "{text}");
    let places: BTreeSet<&str> = first["unreachable"]
        .as_array()
        .expect("unreachable places")
        .iter()
        .filter_map(|entry| entry["place"].as_str())
        .collect();
    assert!(places.contains("database_backups"), "{first}");
    assert!(
        places.contains("book_downloads_coaching_signups"),
        "{first}"
    );
}

/// @verify=LEADERASE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_an_administrator_of_the_tenant_may_erase() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let (plan, approval) = world.approved(card).await;
    let other = support::seed(&world.pg, "dev-b", "bob", "Bob").await;
    let preview = json!({"id": card});
    let erase = json!({"id": card, "plan_code": plan});
    let before = world.snapshot().await;

    // A member and a viewer are refused by name, whichever entry point they try.
    for role in [Role::Member, Role::Viewer] {
        for (action, input) in [("lead.erasure_preview", &preview), ("lead.erase", &erase)] {
            let refused = world
                .engine(action, input.clone(), |request| {
                    request.role = role;
                    request.approval_id = Some(approval);
                })
                .await;
            // The preview needs cards:read, which they hold, so the administrator check names
            // them; the erasure needs cards:write, which only an administrator holds.
            let expected = if action == "lead.erasure_preview" {
                "administrator_required"
            } else {
                "action-forbidden"
            };
            assert_eq!(
                refusal(refused, action),
                (403, expected.to_owned()),
                "{role:?} {action}"
            );
        }
    }

    // A machine may not run it, whoever's rights it uses; a service account and an unattended
    // run are refused by name too.
    let machine = world
        .engine("lead.erase", erase.clone(), |request| {
            request.actor_kind = "agent".to_owned();
            request.approval_id = Some(approval);
            request.authority = Authority::Channel(ChannelAuthority::new(
                "mcp",
                None,
                BTreeMap::from([("lead.erase".to_owned(), true)]),
            ));
        })
        .await;
    assert_eq!(
        refusal(machine, "a machine channel"),
        (403, "action-forbidden".to_owned())
    );
    let agent = world
        .engine("lead.erase", erase.clone(), |request| {
            request.actor_kind = "agent".to_owned();
            request.approval_id = Some(approval);
        })
        .await;
    assert_eq!(
        refusal(agent, "an agent"),
        (403, "action-forbidden".to_owned())
    );
    let service = world
        .engine("lead.erase", erase.clone(), |request| {
            request.actor_kind = "service".to_owned();
            request.approval_id = Some(approval);
        })
        .await;
    assert_eq!(
        refusal(service, "a service account"),
        (403, "action-forbidden".to_owned())
    );
    let unattended = world
        .engine("lead.erase", erase.clone(), |request| {
            request.authority = Authority::Internal;
            request.approval_id = Some(approval);
        })
        .await;
    assert_eq!(
        refusal(unattended, "an unattended run"),
        (403, "person_required".to_owned())
    );

    // An agent that holds administrator rights and a channel grant may run the preview, which
    // changes nothing and names no personal data.
    for role in [Role::Admin, Role::KataExecutor] {
        let refused = world
            .engine("lead.erasure_preview", preview.clone(), |request| {
                request.actor_kind = "agent".to_owned();
                request.role = role;
                request.authority = Authority::Channel(ChannelAuthority::new(
                    "mcp",
                    None,
                    BTreeMap::from([("lead.erasure_preview".to_owned(), true)]),
                ));
            })
            .await;
        let outcome = refused
            .unwrap_or_else(|error| panic!("an agent administrator preview ({role:?}): {error:?}"));
        assert_eq!(outcome.status, 200, "{}", outcome.body);
        assert_eq!(outcome.body["output"]["plan_code"], json!(plan));
    }
    // An agent without administrator rights is refused by name on the preview.
    let agent_member = world
        .engine("lead.erasure_preview", preview.clone(), |request| {
            request.actor_kind = "agent".to_owned();
            request.role = Role::Member;
            request.authority = Authority::Channel(ChannelAuthority::new(
                "mcp",
                None,
                BTreeMap::from([("lead.erasure_preview".to_owned(), true)]),
            ));
        })
        .await;
    assert_eq!(
        refusal(agent_member, "an agent member"),
        (403, "administrator_required".to_owned())
    );

    // Another tenant's administrator finds neither the card nor the approval.
    for (action, input) in [("lead.erasure_preview", preview), ("lead.erase", erase)] {
        let mut request = crate::lead_capture::request(&other, action, "user", input);
        request.approval_id = Some(approval);
        let refused = invoke(&world.pg.runtime, registry(), other.tenant, request).await;
        let (_, code) = refusal(refused, action);
        assert!(code.ends_with("not_found"), "{action}: {code}");
    }
    world.unchanged(&before, "a refused call").await;
}

/// The stores that keep the person after an erasure, because the preview lists their rows.
const KEPT: [&str; 12] = [
    "approval",
    "audit_event",
    "document",
    "erp_contract",
    "erp_party",
    "sales_contract",
    "sales_contract_acceptance",
    "sales_proposal",
    "sales_proposal_acceptance",
    "sales_proposal_line",
    "sales_quote",
    "sales_quote_line",
];

/// @verify=LEADERASE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_erased_prospect_is_found_in_no_store() {
    let world = World::new().await;
    world
        .sql(format!(
            "INSERT INTO webhook_subscription (tenant_id, url, events)
             VALUES ('{}', 'https://example.com/hook', '{{card.updated}}')",
            world.seeded.tenant_id
        ))
        .await;
    let card = world.prospect(&address(MARK), MARK).await;
    let rule = json!({
        "card_id": card,
        "threshold": 60,
        "criteria": [{"key": "budget", "weight": 100, "passed": true, "evidence": MARK}],
    });
    world.done("lead.qualify", rule, 201).await;
    world.fill(EVERY_STORE, card, MARK).await;
    world.fill(COMMERCIAL, card, MARK).await;
    let before = world.rows_with(MARK).await;
    assert!(before.len() > 40, "the marker is everywhere: {before:?}");

    let receipt = world.erased(card).await;
    assert_eq!(receipt["status"], json!("erased"));
    let after = world.rows_with(MARK).await;
    let left: Vec<&str> = after.keys().map(String::as_str).collect();
    assert_eq!(left, KEPT, "{after:#?}");
    // A kept store keeps only the rows that the receipt lists.
    for table in KEPT {
        assert_eq!(
            json!(after[table].len()),
            receipt["kept"][table]["count"],
            "{table}: {receipt}"
        );
    }

    // The data of the other person in the shared records is still there.
    let other = world.rows_with("else@example.test").await;
    let tables: Vec<&str> = other.keys().map(String::as_str).collect();
    assert_eq!(tables, ["discovery_record", "document", "revision"]);
}

/// @verify=LEADERASE.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_person_is_untouched() {
    const OTHER: &str = "xvcolleague";
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let colleague = world.full_prospect(OTHER).await;
    // One newsletter issue and one discovery record name both.
    world
        .sql(format!(
            "INSERT INTO document (tenant_id, title, body, meta)
             VALUES ('{tenant}', 'Both', 'Hello', '{{\"recipients\": [\"{MARK}@example.test\", \"{OTHER}@example.test\"]}}');
             SET session_replication_role = replica;
             INSERT INTO discovery_record (tenant_id, campaign_id, icp_profile_id, board_id, list_id, owner_id, payload)
             SELECT tenant_id, campaign_id, icp_profile_id, board_id, list_id, owner_id,
                    jsonb_build_object('contacts', jsonb_build_array(
                        jsonb_build_object('card_id', '{card}', 'name', '{MARK}'),
                        jsonb_build_object('card_id', '{colleague}', 'name', '{OTHER}')))
               FROM discovery_record LIMIT 1;
             SET session_replication_role = DEFAULT",
            tenant = world.seeded.tenant_id
        ))
        .await;
    let only_theirs = |rows: BTreeMap<String, Vec<String>>| -> BTreeMap<String, Vec<String>> {
        rows.into_iter()
            .map(|(table, rows)| {
                let rows = rows.into_iter().filter(|row| !row.contains(MARK));
                (table, rows.collect())
            })
            .collect()
    };
    let before = only_theirs(world.rows_with(OTHER).await);

    world.erased(card).await;

    let mut after = world.rows_with(OTHER).await;
    let shared = |rows: &mut Vec<String>, had: &[String]| -> Vec<String> {
        let (same, changed) = rows.drain(..).partition(|row| had.contains(row));
        *rows = same;
        changed
    };
    for (table, had) in &before {
        let rows = after.get_mut(table).expect("their rows");
        let changed = shared(rows, had);
        assert_eq!(rows, had, "{table} keeps every row of the other person");
        let expected = usize::from(matches!(table.as_str(), "document" | "discovery_record"));
        assert_eq!(changed.len(), expected, "{table}: {changed:?}");
        assert!(changed.iter().all(|row| !row.contains(MARK)), "{changed:?}");
    }
    assert_eq!(after.len(), before.len());
}

/// @verify=LEADERASE.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_erasure_needs_its_own_approval() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    // Another card of the same address: distinct content so it is its own card, not a resend.
    let second_card = world.prospect(&address(MARK), "Second Card").await;
    assert_ne!(card, second_card, "the second card is its own card");
    let stranger = world.prospect("else@example.test", "Somebody").await;
    let (_, for_another) = world.approved(stranger).await;
    let plan = plan_of(&world.preview(card).await);
    let pending = world.request(OWNER, card, &plan).await;
    let own = world.request(support::REVIEWER, card, &plan).await;
    let (status, body) = world.decide(OWNER, own).await;
    assert_eq!(status, 200, "{body}");
    let input = json!({"id": card, "plan_code": plan});
    let before = world.snapshot().await;

    let (status, body) = world.call("lead.erase", OWNER, input.clone()).await;
    assert_eq!((status, code(&body)), (403, "approval_required"), "{body}");
    for (approval, expected) in [
        (for_another, "approval_wrong_target"),
        (pending, "approval_not_approved"),
        (own, "approver_cannot_execute"),
        (Uuid::now_v7(), "approval_not_found"),
    ] {
        let (status, body) = world.erase(card, &plan, approval).await;
        assert_eq!((status, code(&body)), (403, expected), "{body}");
    }
    world.unchanged(&before, "a refused erasure").await;

    // A tenant that waives approvals for this action still needs one.
    set_policy(&world, ApproverKind::Auto).await;
    let before = world.snapshot().await;
    let (status, body) = world.call("lead.erase", OWNER, input).await;
    assert_eq!((status, code(&body)), (403, "approval_required"), "{body}");
    world.unchanged(&before, "a waived approval").await;
    world.sql("DELETE FROM approval_policy").await;

    // Used once, the approval does not work for the other card of the same plan.
    let (status, body) = world.decide(support::REVIEWER, pending).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = world.erase(card, &plan, pending).await;
    assert_eq!(status, 200, "{body}");
    let before = world.snapshot().await;
    let (status, body) = world.erase(second_card, &plan, pending).await;
    assert_eq!(
        (status, code(&body)),
        (409, "approval_already_used"),
        "{body}"
    );
    world.unchanged(&before, "a used approval").await;
}

/// Let somebody other than a person approve erasures, as far as a tenant can: `Auto` waives the
/// approval altogether.
async fn set_policy(world: &World, approver_kind: ApproverKind) {
    use store::approval_policy::{ApprovalPolicy, ApprovalRequirement, SelfApproval};
    let waived = matches!(approver_kind, ApproverKind::Auto);
    let mut tx = store::begin_scoped(&world.pg.owner, world.seeded.tenant)
        .await
        .expect("scope the policy");
    store::approval_policy::set(
        &mut tx,
        world.seeded.tenant,
        &ApprovalPolicy {
            action: "lead.erase".to_owned(),
            approval: if waived {
                ApprovalRequirement::Waived
            } else {
                ApprovalRequirement::Required
            },
            self_approval: SelfApproval::Forbidden,
            approver_kind,
            conditions: if waived {
                json!({"max_reverts": 0})
            } else {
                json!({})
            },
            expires_at: waived.then(|| chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        Some(world.seeded.user_id),
    )
    .await
    .expect("set the policy");
    tx.commit().await.expect("commit the policy");
}

/// @verify=LEADERASE.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_changed_plan_is_refused() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let (plan, approval) = world.approved(card).await;
    world
        .sql(format!(
            "INSERT INTO comment (tenant_id, card_id, author_id, body)
             VALUES ('{}', '{card}', '{}', 'One more')",
            world.seeded.tenant_id, world.seeded.user_id
        ))
        .await;
    let before = world.snapshot().await;
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(
        (status, code(&body)),
        (409, "erasure_plan_changed"),
        "{body}"
    );
    world.unchanged(&before, "a changed plan").await;
    assert_ne!(plan_of(&world.preview(card).await), plan);
    world.erased(card).await;
}

/// @verify=LEADERASE.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_erasure_rolls_back() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let (plan, approval) = world.approved(card).await;
    // The message about the erasure is the last thing it writes.
    world
        .sql(
            "CREATE FUNCTION fail_late() RETURNS trigger LANGUAGE plpgsql AS
                 $$ BEGIN RAISE EXCEPTION 'the last statement fails'; END $$;
             CREATE TRIGGER fail_late BEFORE INSERT ON event
                 FOR EACH ROW WHEN (NEW.type = 'lead.erased') EXECUTE FUNCTION fail_late()",
        )
        .await;
    let before = world.snapshot().await;
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 500, "{body}");
    assert!(!body.to_string().contains(MARK), "{body}");
    world.unchanged(&before, "a failed erasure").await;
    assert_eq!(
        world.count("SELECT count(*) FROM lead_erasure").await,
        0,
        "no receipt"
    );

    world.sql("DROP TRIGGER fail_late ON event").await;
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 200, "the same approval still works: {body}");
}

/// @verify=LEADERASE.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeat_returns_the_first_receipt() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let (plan, approval) = world.approved(card).await;
    let (status, first) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 200, "{first}");
    let before = world.snapshot().await;
    let (status, again) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(again["output"], first["output"]);
    assert_eq!(world.preview(card).await, first["output"]);
    world.unchanged(&before, "a repeat").await;
    assert_eq!(world.count("SELECT count(*) FROM lead_erasure").await, 1);
}

/// @verify=LEADERASE.10
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_concurrent_enquiry_is_whole() {
    let world = World::new().await;
    for round in 0..4 {
        let address = format!("round{round}@example.test");
        let card = world.prospect(&address, "First").await;
        let (plan, approval) = world.approved(card).await;
        let ((status, body), later) = tokio::join!(
            world.erase(card, &plan, approval),
            world.prospect(&address, "Second"),
        );
        let (old, new): (String, String) = sqlx::query_as(
            "SELECT (SELECT name FROM card WHERE id = $1), (SELECT name FROM card WHERE id = $2)",
        )
        .bind(card)
        .bind(later)
        .fetch_one(&world.pg.super_pool)
        .await
        .expect("read both cards");
        assert_eq!(new, "Second", "the later enquiry is whole");
        let captures = world
            .count(format!(
                "SELECT count(*) FROM lead_capture WHERE address = '{address}'"
            ))
            .await;
        if status == 200 {
            assert_eq!((old.as_str(), captures), ("Erased", 1));
        } else {
            assert_eq!(
                (status, code(&body)),
                (409, "erasure_plan_changed"),
                "{body}"
            );
            assert_eq!((old.as_str(), captures), ("First", 2));
        }
    }
}

/// @verify=LEADERASE.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queued_work_stops() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let tenant = world.seeded.tenant_id;
    world
        .sql(format!(
            "UPDATE run SET status = 'waiting_approval' WHERE card_id = '{card}';
             UPDATE run_step SET status = 'queued' WHERE run_id = (SELECT id FROM run WHERE card_id = '{card}');
             INSERT INTO approval (tenant_id, gate, kind, run_id)
             SELECT '{tenant}', 'a step', 'process', id FROM run WHERE card_id = '{card}';
             UPDATE job SET status = 'pending' WHERE kind = 'webhook.deliver'"
        ))
        .await;
    let enrolment: Uuid =
        sqlx::query_scalar("SELECT id FROM demand_sequence_enrollment WHERE state = 'active'")
            .fetch_one(&world.pg.super_pool)
            .await
            .expect("an active sequence");

    world.erased(card).await;

    let states: (String, String, String, String) = sqlx::query_as(
        "SELECT (SELECT state FROM demand_sequence_enrollment WHERE id = $1),
                (SELECT status FROM run WHERE card_id = $2),
                (SELECT s.status FROM run_step s JOIN run r ON r.id = s.run_id WHERE r.card_id = $2),
                (SELECT status FROM approval WHERE gate = 'a step')",
    )
    .bind(enrolment)
    .bind(card)
    .fetch_one(&world.pg.super_pool)
    .await
    .expect("read the work");
    let expected = ["stopped", "cancelled", "skipped", "voided"].map(str::to_owned);
    assert_eq!([states.0, states.1, states.2, states.3], expected);

    // The worker finds one job: what the erasure itself still has to do.
    let jobs: Vec<String> =
        sqlx::query_scalar("SELECT DISTINCT kind FROM job WHERE tenant_id = $1 ORDER BY kind")
            .bind(tenant)
            .fetch_all(&world.pg.super_pool)
            .await
            .expect("read the queue");
    assert_eq!(jobs, [store::lead_erasure::FINISH_KIND]);
    let mails = world.count("SELECT count(*) FROM email_send").await;
    let (status, body) = world
        .call(
            "sequence.run_step",
            OWNER,
            json!({"enrollment_id": enrolment}),
        )
        .await;
    assert!((400..500).contains(&status), "{status}: {body}");
    assert_eq!(
        world.count("SELECT count(*) FROM email_send").await,
        mails,
        "nothing is sent"
    );
}

/// A Graph stub that holds `email.send` in its provider call until the test releases it.
struct SlowGraph {
    base: String,
    arrived: std::sync::Arc<tokio::sync::Notify>,
    release: std::sync::Arc<tokio::sync::Notify>,
}

async fn slow_graph_handler(
    axum::extract::State((arrived, release)): axum::extract::State<(
        std::sync::Arc<tokio::sync::Notify>,
        std::sync::Arc<tokio::sync::Notify>,
    )>,
    request: axum::extract::Request,
) -> axum::response::Response {
    let _ = axum::body::to_bytes(request.into_body(), usize::MAX).await;
    arrived.notify_one();
    release.notified().await;
    axum::http::StatusCode::ACCEPTED.into_response()
}

async fn slow_graph() -> SlowGraph {
    let arrived = std::sync::Arc::new(tokio::sync::Notify::new());
    let release = std::sync::Arc::new(tokio::sync::Notify::new());
    let app = axum::Router::new()
        .fallback(slow_graph_handler)
        .with_state((arrived.clone(), release.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Graph stub");
    let addr = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    SlowGraph {
        base: format!("http://{addr}"),
        arrived,
        release,
    }
}

async fn busy_refusal(world: &World, card: Uuid, plan: &str, approval: Uuid, what: &str) {
    let before = world.snapshot().await;
    let (status, body) = world.erase(card, plan, approval).await;
    assert_eq!(
        (status, code(&body)),
        (409, "erasure_busy"),
        "{what}: {body}"
    );
    world.unchanged(&before, what).await;
}

/// @verify=LEADERASE.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn work_in_progress_refuses_the_erasure() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    // The sweep fixture puts the address on the suppression list; lift it so the real send path
    // reaches the provider and holds its shared lock on the address.
    world
        .sql(format!(
            "DELETE FROM email_suppression WHERE tenant_id = '{}' AND address = '{}'",
            world.seeded.tenant_id,
            address(MARK)
        ))
        .await;
    let (mut plan, mut approval) = world.approved(card).await;

    // A real send path: email.send holds its shared lock on the address while the provider call
    // is under way.
    let graph = slow_graph().await;
    crate::email_send::seed_sender(
        &world.pg,
        &world.seeded,
        &graph.base,
        "sender@example.org",
        "example.org",
    )
    .await;
    let mail = json!({"to": address(MARK), "subject": "Hello", "body": "Again"});
    let base = world.running.base();
    let send = tokio::spawn(async move {
        let client = reqwest::Client::new();
        let response = client
            .post(format!("{base}/api/actions/email.send/invocations"))
            .header("authorization", format!("Bearer {OWNER}"))
            .json(&json!({"input": mail}))
            .send()
            .await
            .expect("post email.send");
        let status = response.status().as_u16();
        let body: Value = response.json().await.unwrap_or(Value::Null);
        (status, body)
    });
    let arrived =
        tokio::time::timeout(std::time::Duration::from_secs(30), graph.arrived.notified()).await;
    if arrived.is_err() {
        graph.release.notify_one();
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(15), send).await;
        panic!("email.send never reached the provider: {outcome:?}");
    }
    let refusal = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        busy_refusal(&world, card, &plan, approval, "a mail being sent"),
    )
    .await;
    graph.release.notify_one();
    refusal.expect("the erasure busy check answers while the mail is under way");
    let (status, body) = tokio::time::timeout(std::time::Duration::from_secs(30), send)
        .await
        .expect("email.send completes")
        .expect("the send task");
    assert_eq!(status, 201, "the mail was sent: {body}");
    // The send wrote an email_send row, so the plan is previewed and approved again.
    (plan, approval) = world.approved(card).await;

    for (what, start, stop) in [
        (
            "a webhook being delivered",
            "UPDATE job SET status = 'running', lease_until = now() + interval '1 minute',
                    lease_token = gen_random_uuid() WHERE kind = 'webhook.deliver'"
                .to_owned(),
            "UPDATE job SET status = 'failed', lease_until = NULL, lease_token = NULL
              WHERE kind = 'webhook.deliver'"
                .to_owned(),
        ),
        (
            // The run itself is not running: only its step is, so the run_step clause is proved.
            "a run step being executed",
            format!(
                "UPDATE run_step SET status = 'running'
                  WHERE run_id = (SELECT id FROM run WHERE card_id = '{card}')"
            ),
            format!(
                "UPDATE run_step SET status = 'failed'
                  WHERE run_id = (SELECT id FROM run WHERE card_id = '{card}')"
            ),
        ),
        (
            "an asynchronous call",
            "UPDATE async_invocation SET status = 'running', response_body = NULL,
                    response_status = NULL"
                .to_owned(),
            "DELETE FROM async_invocation".to_owned(),
        ),
    ] {
        world.sql(start).await;
        busy_refusal(&world, card, &plan, approval, what).await;
        world.sql(stop).await;
    }
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 200, "once the work has ended: {body}");
}

/// A newsletter, a proposal, a contract and a sequence step check the same function; their own
/// tests cover an erased person too.
///
/// @verify=LEADERASE.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_erased_address_stays_suppressed() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    world.erased(card).await;
    let fingerprints = world
        .count("SELECT count(*) FROM erased_address_fingerprint")
        .await;
    assert_eq!(fingerprints, 1);
    crate::email_send::seed_sender(
        &world.pg,
        &world.seeded,
        "http://127.0.0.1:9",
        "sender@example.org",
        "example.org",
    )
    .await;
    let before = world.rows_with(MARK).await;
    let mail = json!({"to": "ZQPerson@Example.TEST", "subject": "Hello", "body": "Again"});
    let (status, body) = world.call("email.send", OWNER, mail).await;
    assert_eq!(
        (status, code(&body)),
        (422, "recipient_suppressed"),
        "{body}"
    );
    assert_eq!(
        world.rows_with(MARK).await,
        before,
        "the refusal stores no address"
    );

    // The person writes again: the enquiry is stored, but it is neither qualified nor handed over.
    let again = world.prospect("ZQPerson@Example.TEST", MARK).await;
    let rule = json!({
        "card_id": again,
        "threshold": 60,
        "criteria": [{"key": "budget", "weight": 100, "passed": true, "evidence": "asked"}],
    });
    let (status, body) = world.call("lead.qualify", OWNER, rule).await;
    assert_eq!((status, code(&body)), (409, "lead_suppressed"), "{body}");
    let handover = json!({"card_id": again, "owner_id": world.seeded.user_id});
    let (status, body) = world.call("lead.handover", OWNER, handover).await;
    assert!((400..500).contains(&status), "{status}: {body}");

    // The same address cannot be enrolled into a sequence or messaged for the lead either.
    let created = world
        .done("sequence.create", json!({"name": "Nurture"}), 201)
        .await;
    let sequence = uuid(&created["id"]);
    world
        .done(
            "sequence.status",
            json!({"sequence_id": sequence, "status": "active"}),
            200,
        )
        .await;
    // The message path also requires a typed lead row; give the new card one with consent so
    // the suppression check itself is reached.
    world
        .sql(format!(
            "INSERT INTO lead (tenant_id, card_id, name, accountable_seat, consent_to_contact,
                               consent_recorded_at)
             VALUES ('{}', '{again}', 'Again', '{}', true, now())
             ON CONFLICT (tenant_id, card_id) DO UPDATE
                 SET consent_to_contact = true,
                     consent_recorded_at = coalesce(lead.consent_recorded_at, now())",
            world.seeded.tenant_id, world.seeded.user_id
        ))
        .await;
    let before = world.snapshot().await;
    let (status, body) = world
        .call(
            "sequence.enroll",
            OWNER,
            json!({"sequence_id": sequence, "card_id": again}),
        )
        .await;
    assert_eq!(
        (status, code(&body)),
        (422, "recipient_suppressed"),
        "{body}"
    );
    let message = json!({
        "recipients": [world.seeded.user_id],
        "channel_kind": "web",
        "body": "Call this lead",
        "lead_card_id": again,
    });
    let (status, body) = world.call("messages.send", OWNER, message).await;
    assert_eq!(
        (status, code(&body)),
        (422, "recipient_suppressed"),
        "{body}"
    );
    world
        .unchanged(&before, "a suppressed enroll or message")
        .await;
    assert_eq!(
        world
            .count(format!(
                "SELECT count(*) FROM demand_sequence_enrollment WHERE card_id = '{again}'"
            ))
            .await,
        0,
        "no enrollment row names the erased address"
    );
}

/// @verify=LEADERASE.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_enquiry_starts_fresh() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let first = world.erased(card).await;
    let later = world.prospect(&address(MARK), MARK).await;
    assert_ne!(later, card);
    let plan = world.preview(later).await;
    assert_eq!(plan["status"], json!("planned"));
    assert_eq!(plan["cards"], json!([later]), "only the new card: {plan}");
    let old = card.to_string();
    for (table, rows) in world.rows_with(&later.to_string()).await {
        assert!(
            rows.iter().all(|row| !row.contains(&old)),
            "{table} joins the two enquiries: {rows:?}"
        );
    }

    // It can be erased as well, with an approval of its own.
    let second = world.erased(later).await;
    assert_ne!(second["receipt_id"], first["receipt_id"]);
    assert_eq!(world.preview(card).await["receipt_id"], first["receipt_id"]);
}

/// @verify=LEADERASE.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commercial_records_stay_and_are_listed() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    world.fill(COMMERCIAL, card, MARK).await;
    let tables = [
        "sales_proposal",
        "sales_proposal_line",
        "sales_contract",
        "sales_quote",
        "sales_quote_line",
        "sales_proposal_acceptance",
        "sales_contract_acceptance",
        "erp_party",
        "erp_contract",
        "erp_invoice",
        "document",
    ];
    let expected_kept = |table: &str| -> usize {
        match table {
            "sales_proposal" | "sales_contract" | "document" => 2,
            _ => 1,
        }
    };
    let plan = world.preview(card).await;
    let stored = async || {
        let mut rows: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for table in tables {
            let ids: Vec<Uuid> = plan["kept"][table]["ids"]
                .as_array()
                .unwrap_or_else(|| panic!("{table} is listed: {plan}"))
                .iter()
                .map(uuid)
                .collect();
            assert_eq!(ids.len(), expected_kept(table), "{table}: {plan}");
            let found: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT kept::text FROM {table} AS kept WHERE id = ANY($1)"
            )))
            .bind(&ids)
            .fetch_all(&world.pg.super_pool)
            .await
            .expect("read the kept rows");
            assert_eq!(found.len(), expected_kept(table), "{table}");
            rows.insert(table.to_owned(), found);
        }
        rows
    };
    let before = stored().await;
    let receipt = world.erased(card).await;
    assert_eq!(
        stored().await,
        before,
        "every commercial record is as it was"
    );
    for table in tables {
        assert_eq!(receipt["kept"][table], plan["kept"][table], "{table}");
    }
    assert_eq!(receipt["erased"], plan["erased"], "the other stores");
    assert_eq!(
        world
            .count("SELECT count(*) FROM sales_quote_line WHERE description LIKE 'Offer for %'")
            .await,
        1
    );
}

/// @verify=LEADERASE.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_receipt_is_truthful_and_anonymous() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let receipt = world.erased(card).await;
    let follow_up = |receipt: &Value| -> BTreeMap<String, (i64, i64)> {
        receipt["follow_up"]
            .as_array()
            .expect("follow-up work")
            .iter()
            .map(|entry| {
                let count = |name: &str| entry[name].as_i64().expect("a count");
                let kind = entry["kind"].as_str().expect("a kind").to_owned();
                (kind, (count("open"), count("done")))
            })
            .collect()
    };
    let open = follow_up(&receipt);
    let kinds: Vec<&str> = open.keys().map(String::as_str).collect();
    assert_eq!(
        kinds,
        [
            "event_stream",
            "file",
            "knowledge",
            "knowledge_document",
            "receipt_copy"
        ]
    );
    assert!(open.values().all(|(open, done)| *open > 0 && *done == 0));

    // The later job closes what it has done (`apps/server/tests/lead_erasure_finish.rs`).
    let closed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM lead_erasure_followup WHERE kind IN ('file', 'knowledge')",
    )
    .fetch_all(&world.pg.super_pool)
    .await
    .expect("read the follow-up work");
    store::lead_erasure::close_followups(&world.pg.runtime, world.seeded.tenant, &closed)
        .await
        .expect("close two kinds");
    let later = world.preview(card).await;
    let after = follow_up(&later);
    for (kind, (was_open, _)) in &open {
        let expected = if matches!(kind.as_str(), "file" | "knowledge") {
            (0, *was_open)
        } else {
            (*was_open, 0)
        };
        assert_eq!(after[kind], expected, "{kind}");
    }

    let unreachable: Vec<&str> = later["unreachable"]
        .as_array()
        .expect("unreachable places")
        .iter()
        .filter_map(|entry| entry["place"].as_str())
        .collect();
    let all: Vec<&str> = store::lead_erasure::UNREACHABLE
        .iter()
        .map(|(place, _)| *place)
        .collect();
    assert_eq!(unreachable, all);
    for text in [receipt.to_string(), later.to_string()] {
        let text = text.to_lowercase();
        assert!(!text.contains(MARK) && !text.contains('@'), "{text}");
    }
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT e::text FROM lead_erasure e
         UNION ALL SELECT i::text FROM lead_erasure_item i
         UNION ALL SELECT f::text FROM lead_erasure_followup f
         UNION ALL SELECT p::text FROM erased_address_fingerprint p",
    )
    .fetch_all(&world.pg.super_pool)
    .await
    .expect("read what the erasure stored");
    assert!(stored.iter().all(|row| !row.contains(MARK)), "{stored:?}");
}

/// Store an erasure as the application's role would, and call the database function with it.
async fn apply_forged(
    world: &World,
    approval: Uuid,
    plan: &str,
    items: &[(&str, Uuid, &str)],
    executor: Uuid,
) -> Result<i32, String> {
    let tenant = world.seeded.tenant;
    let mut tx = store::begin_scoped(&world.pg.runtime, tenant)
        .await
        .expect("the application's role");
    let erasure = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO lead_erasure (id, tenant_id, subject_id, plan_code, approval_id, executed_by,
                                   erased, kept)
         VALUES ($1, $2, $1, $3, $4, $5, '{}', '{}')",
    )
    .bind(erasure)
    .bind(tenant.as_uuid())
    .bind(plan)
    .bind(approval)
    .bind(executor)
    .execute(&mut *tx)
    .await
    .expect("store an erasure");
    for (place, row, outcome) in items {
        sqlx::query(
            "INSERT INTO lead_erasure_item (tenant_id, erasure_id, place, row_id, outcome)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(tenant.as_uuid())
        .bind(erasure)
        .bind(place)
        .bind(row)
        .bind(outcome)
        .execute(&mut *tx)
        .await
        .expect("store an item");
    }
    let changed = store::lead_erasure::apply_locked_tx(&mut tx, erasure)
        .await
        .map_err(|error| error.to_string());
    tx.rollback().await.expect("roll back");
    changed
}

/// @verify=LEADERASE.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_erasure_function_is_narrow() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let other = world.full_prospect("xvcolleague").await;
    let before = world.snapshot().await;
    let capture: Uuid = sqlx::query_scalar("SELECT id FROM lead_capture WHERE card_id = $1")
        .bind(other)
        .fetch_one(&world.pg.super_pool)
        .await
        .expect("the other person's capture");

    // Only the application's role may call it, and it runs with a fixed search path.
    let rights: (bool, bool, bool, Vec<String>) = sqlx::query_as(
        "SELECT has_function_privilege('conveyor_runtime', p.oid, 'EXECUTE'),
                EXISTS (SELECT 1 FROM aclexplode(p.proacl) acl WHERE acl.grantee = 0),
                p.prosecdef, p.proconfig
           FROM pg_proc p WHERE p.proname = 'lead_erasure_apply_locked'",
    )
    .fetch_one(&world.pg.super_pool)
    .await
    .expect("read the function's rights");
    assert_eq!(
        rights,
        (
            true,
            false,
            true,
            vec!["search_path=pg_catalog, public, pg_temp".to_owned()]
        )
    );

    // The tables themselves stay closed to the application's role.
    for statement in [
        "UPDATE lead_capture SET address = 'x'",
        "UPDATE lead_qualification SET address = 'x'",
        "UPDATE lead_handover SET note = 'x'",
        "UPDATE sdr_qualification SET criteria = '[]'",
        "UPDATE sdr_handover SET note = 'x'",
        "UPDATE sdr_conversation_export SET payload = '{}'",
        "UPDATE demand_sequence_step_execution SET detail = 'x'",
        "UPDATE email_send SET to_address = 'x'",
        "UPDATE tool_call SET input = NULL",
        "UPDATE contact_company_link SET role_title = 'x'",
        "UPDATE discovery_record SET payload = '{}'",
        "DELETE FROM email_suppression",
    ] {
        let mut tx = store::begin_scoped(&world.pg.runtime, world.seeded.tenant)
            .await
            .expect("the application's role");
        let refused = sqlx::query(statement).execute(&mut *tx).await;
        assert!(refused.is_err(), "{statement} was allowed");
    }

    let plan = plan_of(&world.preview(card).await);
    let pending = world.request(OWNER, card, &plan).await;
    let approved = world.request(OWNER, card, &plan).await;
    let (status, body) = world.decide(support::REVIEWER, approved).await;
    assert_eq!(status, 200, "{body}");
    let alice = world.seeded.user_id;
    let reviewer = support::reviewer_id(&world.pg).await;
    let foreign = [("card", other, "erase"), ("lead_capture", capture, "erase")];
    let foreign_code = store::lead_erasure::plan_code(&foreign);

    // Rows that are not the approved plan, under its code and under their own.
    let refused = apply_forged(&world, approved, &plan, &foreign, alice).await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.contains("not its plan")),
        "{refused:?}"
    );
    for (approval, executor) in [(approved, alice), (pending, alice)] {
        let refused = apply_forged(&world, approval, &foreign_code, &foreign, executor).await;
        assert!(
            refused
                .as_ref()
                .is_err_and(|error| error.contains("no second person")),
            "{refused:?}"
        );
    }

    // The right plan, but the person who runs it is the one who approved it.
    let own: Vec<(&str, Uuid, &str)> = vec![("card", card, "erase")];
    let own_code = store::lead_erasure::plan_code(&own);
    let approval = world.request(OWNER, card, &own_code).await;
    let (status, body) = world.decide(support::REVIEWER, approval).await;
    assert_eq!(status, 200, "{body}");
    let refused = apply_forged(&world, approval, &own_code, &own, reviewer).await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.contains("no second person")),
        "{refused:?}"
    );
    // A row of another card does nothing, even in an approved plan: its card is not in it.
    let stray = [("card", card, "erase"), ("lead_capture", capture, "erase")];
    let stray_code = store::lead_erasure::plan_code(&stray);
    let approval = world.request(OWNER, card, &stray_code).await;
    let (status, body) = world.decide(support::REVIEWER, approval).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        apply_forged(&world, approval, &stray_code, &stray, alice).await,
        Ok(0)
    );

    // No erasure, an applied one, and one of another tenant.
    world.erased(card).await;
    let applied: Uuid = sqlx::query_scalar("SELECT id FROM lead_erasure")
        .fetch_one(&world.pg.super_pool)
        .await
        .expect("the erasure");
    let bob = support::seed(&world.pg, "dev-b", "bob", "Bob").await;
    world.sql("UPDATE lead_erasure SET applied_at = NULL").await;
    for (tenant, erasure) in [(world.seeded.tenant, Uuid::now_v7()), (bob.tenant, applied)] {
        let mut tx = store::begin_scoped(&world.pg.runtime, tenant)
            .await
            .expect("the application's role");
        let refused = store::lead_erasure::apply_locked_tx(&mut tx, erasure).await;
        assert!(refused.is_err(), "{refused:?}");
    }
    world
        .sql("UPDATE lead_erasure SET applied_at = now()")
        .await;
    let mut tx = store::begin_scoped(&world.pg.runtime, world.seeded.tenant)
        .await
        .expect("the application's role");
    let refused = store::lead_erasure::apply_locked_tx(&mut tx, applied).await;
    assert!(refused.is_err(), "a second use: {refused:?}");
    drop(tx);

    let after = world.snapshot().await;
    assert_eq!(
        before.contains_key("lead_handover"),
        after.contains_key("lead_handover")
    );
    let theirs = world.rows_with("xvcolleague").await;
    assert!(
        theirs.contains_key("lead_capture") && theirs.contains_key("email_send"),
        "the other person is untouched"
    );
}

/// @verify=LEADERASE.19
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_person_may_approve() {
    let world = World::new().await;
    let card = world.full_prospect(MARK).await;
    let plan = plan_of(&world.preview(card).await);
    let approval = world.request(OWNER, card, &plan).await;
    let erase = json!({"id": card, "plan_code": plan});
    let reviewer = support::reviewer_id(&world.pg).await;
    let agent = world.account("agent").await;
    let service = world.account("service").await;
    // The accounts #4616/#4717 registers as operated by agents or tests: kind `human`, admin
    // membership, never a person.
    let registered = [
        (
            Uuid::parse_str("01a1e8a7-8b23-76a9-9114-aafb95f7a545").expect("an id"),
            "conveyor-approver",
        ),
        (
            Uuid::parse_str("01a1e607-17d9-77d3-98d3-a43a87c4633d").expect("an id"),
            "conveyor-e2e",
        ),
        (
            Uuid::parse_str("01a1cf1e-09dd-7580-99cc-de395f3e86cc").expect("an id"),
            "FR Test",
        ),
    ];
    for (id, name) in registered {
        world
            .sql(format!(
                "INSERT INTO app_user (id, oidc_subject, email, display_name, kind)
                 VALUES ('{id}', 'agent:{id}', '{id}@dev.invalid', '{name}', 'human');
                 INSERT INTO membership (tenant_id, user_id, role)
                 VALUES ('{}', '{id}', 'admin')",
                world.seeded.tenant_id
            ))
            .await;
    }
    let inactive = world.account("human").await;
    world
        .sql(format!(
            "UPDATE app_user SET status = 'suspended' WHERE id = '{inactive}'"
        ))
        .await;
    let (delegation, project, run) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    // A published standing delegation, and a run in a project with the highest autonomy.
    world
        .sql(format!(
            "SET session_replication_role = replica;
             INSERT INTO document (id, tenant_id, title, body, status, published_at, category)
             VALUES ('{delegation}', '{tenant}', 'Standing delegation', 'May approve', 'active', now(), 'decision');
             INSERT INTO project (id, tenant_id, key, name, portfolio_id, autonomy_ceiling)
             VALUES ('{project}', '{tenant}', 'AUTO', 'Automatic', '{project}', 'automatic');
             INSERT INTO run (id, tenant_id, project_id, status)
             VALUES ('{run}', '{tenant}', '{project}', 'running');
             SET session_replication_role = DEFAULT",
            tenant = world.seeded.tenant_id
        ))
        .await;

    type Change = Box<dyn Fn(&mut InvokeRequest)>;
    let as_kind = |account: Uuid, kind: &'static str| -> Change {
        Box::new(move |request| {
            request.actor_id = account;
            request.actor_kind = kind.to_owned();
        })
    };
    let for_reviewer = |change: fn(&mut InvokeRequest, Uuid)| -> Change {
        Box::new(move |request| {
            request.actor_id = reviewer;
            change(request, run);
        })
    };
    let deciders: Vec<(&str, Change)> = vec![
        ("an agent", as_kind(agent, "agent")),
        ("a service", as_kind(service, "service")),
        ("a rule", as_kind(reviewer, "rule")),
        (
            "an agent account signed in as a user",
            as_kind(agent, "user"),
        ),
        (
            "a service account signed in as a user",
            as_kind(service, "user"),
        ),
        (
            "an administrator command in a person's name",
            for_reviewer(|request, _| request.authority = Authority::Internal),
        ),
        (
            "the chat assistant in a person's turn",
            for_reviewer(|request, _| request.usage = Some(usage(CallerKind::Copilot, None))),
        ),
        (
            "an automatic run in a person's name",
            for_reviewer(|request, run| {
                request.usage = Some(usage(CallerKind::AgentRun, Some(run)));
            }),
        ),
        (
            "a coding assistant that uses a person's account",
            for_reviewer(|request, _| {
                request.authority =
                    Authority::Surface(ChannelAuthority::new("mcp", None, BTreeMap::new()));
            }),
        ),
        (
            "a connector for a chat member",
            for_reviewer(|request, _| {
                request.authority = Authority::Channel(ChannelAuthority::new(
                    "telegram",
                    Some("member".to_owned()),
                    BTreeMap::from([("approvals.decide".to_owned(), true)]),
                ));
            }),
        ),
    ];
    // Without a policy, and with every policy a tenant could set to loosen it.
    for policy in [
        None,
        Some(ApproverKind::Agent),
        Some(ApproverKind::Service),
        Some(ApproverKind::Rule),
        Some(ApproverKind::TriageAgent),
        Some(ApproverKind::Auto),
    ] {
        if let Some(kind) = policy {
            set_policy(&world, kind).await;
        }
        for (who, change) in &deciders {
            let input = json!({"approval_id": approval, "decision": "approve"});
            let result = world
                .engine("approvals.decide", input, |request| change(request))
                .await;
            let (status, code) = refusal(result, who);
            assert_eq!(status, 403, "{who} under {policy:?}: {code}");
        }
        let delegated = json!({
            "approval_id": approval, "decision": "delegate", "delegation_ref": delegation,
        });
        let (status, body) = world
            .call("approvals.decide", support::REVIEWER, delegated)
            .await;
        assert_eq!(
            (status, code(&body)),
            (403, "human_only_gate"),
            "a standing delegation under {policy:?}: {body}"
        );
        let (status, body) = world.decide(OWNER, approval).await;
        assert_eq!(status, 409, "the requester under {policy:?}: {body}");
        let (status, body) = world.erase(card, &plan, approval).await;
        assert_eq!(
            (status, code(&body)),
            (403, "approval_not_approved"),
            "{body}"
        );
        let (status, body) = world.call("lead.erase", OWNER, erase.clone()).await;
        assert_eq!((status, code(&body)), (403, "approval_required"), "{body}");
    }
    world.sql("DELETE FROM approval_policy").await;

    // A registered account is never a person, whatever app_user.kind says; nor is a suspended
    // account or one that does not exist. Deciding in the application is refused by name.
    let not_people = registered.iter().map(|(id, name)| (*name, *id)).chain([
        ("a suspended account", inactive),
        ("an account that does not exist", Uuid::now_v7()),
    ]);
    for (what, account) in not_people {
        let input = json!({"approval_id": approval, "decision": "approve"});
        let result = world
            .engine("approvals.decide", input, |request| {
                request.actor_id = account;
                request.actor_kind = "user".to_owned();
            })
            .await;
        assert_eq!(
            refusal(result, what),
            (403, "human_only_gate".to_owned()),
            "{what}"
        );
    }

    // The highest autonomy replaces no approval either.
    let automatic = world
        .engine("lead.erase", erase.clone(), |request| {
            request.usage = Some(usage(CallerKind::AgentRun, Some(run)));
        })
        .await;
    assert_eq!(refusal(automatic, "automatic autonomy").0, 403);

    // A meeting decides for its seats.
    let mut tx = store::begin_scoped(&world.pg.runtime, world.seeded.tenant)
        .await
        .expect("a meeting");
    let meeting = store::approval::record_meeting_decisions_tx(
        &mut tx,
        world.seeded.tenant,
        approval,
        &[],
        true,
    )
    .await;
    assert!(
        matches!(
            meeting,
            Err(store::ApprovalStoreError::HumanOnlyGate { .. })
        ),
        "{meeting:?}"
    );
    drop(tx);
    let decisions =
        format!("SELECT count(*) FROM approval_decision WHERE approval_id = '{approval}'");
    assert_eq!(world.count(decisions).await, 0, "no decision was recorded");

    // A decision that reached the table another way does not count, here or in the database.
    let web = json!({"channel": "web"});
    let with = |key: &str| {
        let mut via = web.clone();
        via[key] = json!(true);
        Some(via)
    };
    let forged: Vec<(&str, Uuid, &str, Option<Value>)> = vec![
        ("no origin", reviewer, "human", None),
        ("made by a run", reviewer, "human", with("automated")),
        ("a delegation", reviewer, "human", with("delegation_ref")),
        ("a waiver", reviewer, "human", with("sole_holder_waiver")),
        (
            "a connector",
            reviewer,
            "human",
            Some(json!({"channel": "telegram"})),
        ),
        ("an agent", reviewer, "agent", Some(web.clone())),
        ("a service", reviewer, "service", Some(web.clone())),
        ("a rule", reviewer, "rule", Some(web.clone())),
        (
            "a triage agent",
            reviewer,
            "triage_agent",
            Some(web.clone()),
        ),
        ("an agent account", agent, "human", Some(web.clone())),
        ("a service account", service, "human", Some(web.clone())),
        (
            "conveyor-approver (registered agent-operated)",
            registered[0].0,
            "human",
            Some(web.clone()),
        ),
        (
            "conveyor-e2e (registered agent-operated)",
            registered[1].0,
            "human",
            Some(web.clone()),
        ),
        (
            "FR Test (registered agent-operated)",
            registered[2].0,
            "human",
            Some(web.clone()),
        ),
        ("a suspended account", inactive, "human", Some(web.clone())),
    ];
    let items = [("card", card, "erase")];
    let items_code = store::lead_erasure::plan_code(&items);
    for (what, approver, kind, via) in forged {
        for code_for in [&plan, &items_code] {
            let forged = world.request(OWNER, card, code_for).await;
            forge_decision(&world, forged, approver, kind, via.as_ref()).await;
            if code_for == &plan {
                let (status, body) = world.erase(card, &plan, forged).await;
                assert_eq!(
                    (status, code(&body)),
                    (403, "second_person_required"),
                    "{what}: {body}"
                );
            } else {
                let refused =
                    apply_forged(&world, forged, &items_code, &items, world.seeded.user_id).await;
                assert!(refused.is_err(), "{what} in the database: {refused:?}");
            }
        }
    }
    // The database function refuses a registered account as executor, also when a person
    // approved the exact plan.
    let executor_gate = world.request(OWNER, card, &items_code).await;
    let (status, body) = world.decide(support::REVIEWER, executor_gate).await;
    assert_eq!(status, 200, "{body}");
    let refused = apply_forged(&world, executor_gate, &items_code, &items, registered[0].0).await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.contains("executor is an agent-operated")),
        "{refused:?}"
    );

    // The requester's own approval, run by somebody else.
    let forged = world.request(OWNER, card, &plan).await;
    forge_decision(&world, forged, world.seeded.user_id, "human", Some(&web)).await;
    let (status, body) = world
        .running
        .invoke_approved("lead.erase", support::REVIEWER, erase.clone(), None, forged)
        .await;
    assert_eq!(
        (status, code(&body)),
        (403, "second_person_required"),
        "{body}"
    );

    // A registered account cannot run the erasure either, even with an approved plan and
    // administrator rights; it is refused by name and nothing changes.
    let run_gate = world.request(OWNER, card, &plan).await;
    let (status, body) = world.decide(support::REVIEWER, run_gate).await;
    assert_eq!(status, 200, "{body}");
    let before_run = world.snapshot().await;
    let refused = world
        .engine("lead.erase", erase.clone(), |request| {
            request.actor_id = registered[0].0;
            request.actor_kind = "user".to_owned();
            request.approval_id = Some(run_gate);
        })
        .await;
    assert_eq!(
        refusal(refused, "a registered account executing"),
        (403, "person_required".to_owned())
    );
    world.unchanged(&before_run, "a registered executor").await;

    // A second person, in the application: now it works.
    let (status, body) = world.decide(support::REVIEWER, approval).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(status, 200, "{body}");
}

/// Write an approving decision straight into the table.
async fn forge_decision(
    world: &World,
    approval: Uuid,
    approver: Uuid,
    kind: &str,
    via: Option<&Value>,
) {
    sqlx::query(
        "WITH decided AS (
             INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', $4, $5) RETURNING approval_id)
         UPDATE approval SET status = 'approved' WHERE id = (SELECT approval_id FROM decided)",
    )
    .bind(world.seeded.tenant_id)
    .bind(approval)
    .bind(approver)
    .bind(kind)
    .bind(via)
    .execute(&world.pg.super_pool)
    .await
    .expect("write a decision");
}

/// Without the fingerprint key nobody is erased, and no mail passes the check. The key is read once
/// per process; nextest runs every test in its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_the_key_nothing_is_erased_or_sent() {
    let world = World::new().await;
    support::unset_env(store::suppression::FINGERPRINT_KEY_ENV);
    store::suppression::reset_keyring_for_tests();
    let card = world.full_prospect(MARK).await;
    assert_eq!(
        world.preview(card).await["fingerprint_key_ready"],
        json!(false)
    );
    let (plan, approval) = world.approved(card).await;
    let before = world.snapshot().await;
    let (status, body) = world.erase(card, &plan, approval).await;
    assert_eq!(
        (status, code(&body)),
        (503, "erasure_key_unavailable"),
        "{body}"
    );
    world.unchanged(&before, "an erasure without the key").await;

    world
        .sql(format!(
            "SET session_replication_role = replica;
             INSERT INTO erased_address_fingerprint (tenant_id, fingerprint, key_id, erasure_id)
             VALUES ('{}', '{}', '{}', gen_random_uuid());
             SET session_replication_role = DEFAULT",
            world.seeded.tenant_id,
            "ab".repeat(32),
            "cd".repeat(8)
        ))
        .await;
    let mut tx = store::begin_scoped(&world.pg.runtime, world.seeded.tenant)
        .await
        .expect("a sender");
    let refused =
        store::suppression::reason_tx(&mut tx, world.seeded.tenant, "anyone@example.test").await;
    assert!(
        refused
            .as_ref()
            .is_err_and(store::suppression::KeyUnavailable::is_in),
        "{refused:?}"
    );
    // Restore the key so the later tests in this process see it again.
    support::set_env(
        store::suppression::FINGERPRINT_KEY_ENV,
        support::TEST_FINGERPRINT_KEY,
    );
    store::suppression::reset_keyring_for_tests();
}
