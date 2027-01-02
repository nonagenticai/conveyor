//! The ARCH-BIZ content as the live record gets it: the accountability letters with the seats of
//! today, the strategy artefacts, and the KPIs and heat-map inputs of the capabilities
//! (conveyor#3111, #3116, #3121).

use std::collections::BTreeMap;

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const RACI: &str =
    include_str!("../../../docs/architecture/programme/models/business_layer_raci.json");
const SEATS: &str =
    include_str!("../../../docs/architecture/programme/models/business_layer_raci_seats.json");
const MEASURES: &str =
    include_str!("../../../docs/architecture/programme/models/capability_measures.json");
const CAPABILITY_MODEL: &str = include_str!("../../../docs/plans/architecture/capability-model.md");

fn parse(document: &str) -> Value {
    serde_json::from_str(document).expect("a delivered JSON document")
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
}

fn rows<'a>(value: &'a Value, field: &str) -> &'a Vec<Value> {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} is not a list in {value}"))
}

/// A person with a seat in the tenant.
async fn member(pg: &support::Pg, tenant: Uuid, name: &str) -> Uuid {
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:' || $1::text, $1::text || '@dev.invalid', $1::text) RETURNING id",
    )
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a person");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant)
        .bind(user)
        .execute(&pg.super_pool)
        .await
        .expect("insert the membership");
    user
}

/// Assign one letter and return the status and the answer.
async fn assign(
    running: &support::Running,
    capability: &str,
    letter: &str,
    seat: &str,
) -> (u16, Value) {
    let input = json!({
        "subject_kind": "capability",
        "subject_id": capability,
        "letter": letter,
        "position_id": seat,
    });
    arch::call(running, "raci.assign", input, None).await
}

/// @verify=ARCHPK.110
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_recorded_seats_complete_four_capabilities_and_the_rest_needs_the_owner() {
    let delivered = parse(SEATS);
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let holders = BTreeMap::from([
        ("owner", member(&pg, seeded.tenant_id, "owner").await),
        (
            "approver account",
            member(&pg, seeded.tenant_id, "approver").await,
        ),
        (
            "delivery session account",
            member(&pg, seeded.tenant_id, "session").await,
        ),
    ]);
    let mut seats = BTreeMap::new();
    for seat in rows(&delivered, "seats") {
        let (role, title) = (text(seat, "role"), text(seat, "title"));
        let job = arch::seed_job(
            &pg,
            seeded.tenant_id,
            &role.to_lowercase().replace('-', "_"),
            title,
        )
        .await;
        let input = json!({
            "chain": "line",
            "scope_kind": "tenant",
            "job_id": job,
            "title": title,
            "holder_user_id": holders[text(seat, "holder")],
        });
        let created = arch::ok(&running, "positions.create", input, None).await;
        seats.insert(role, arch::id_of(&created));
    }

    let matrix = parse(RACI);
    let mut capabilities = BTreeMap::new();
    for row in rows(&matrix, "raci") {
        let code = text(row, "capability");
        let input = json!({ "code": code, "label": code });
        let created = arch::created(&running, "capabilities.create", input, None).await;
        capabilities.insert(code, arch::id_of(&created));
    }
    for entry in rows(&delivered, "assign") {
        let (code, letter) = (text(entry, "capability"), text(entry, "letter"));
        let seat = &seats[text(entry, "role")];
        let (status, answer) = assign(&running, &capabilities[code], letter, seat).await;
        assert_eq!(status, 200, "{entry}: {answer}");
    }

    let read = arch::ok(&running, "raci.matrix", json!({}), None).await;
    let complete: Vec<&str> = capabilities
        .iter()
        .filter(|(_, id)| {
            rows(&read, "rows")
                .iter()
                .any(|row| text(row, "subject_id") == id.as_str() && row["complete"] == true)
        })
        .map(|(code, _)| *code)
        .collect();
    assert_eq!(complete, ["C-01", "C-19", "C-20", "C-21"]);

    // Every other capability is open, for a reason the product or the seat list confirms.
    let open = rows(&delivered, "open");
    assert_eq!(open.len() + complete.len(), capabilities.len());
    let mut refused = 0;
    for entry in open {
        let code = text(entry, "capability");
        assert!(!complete.contains(&code), "{code} is open and complete");
        let vacant = rows(entry, "roles_without_a_seat");
        for role in vacant {
            let role = role.as_str().expect("a role");
            assert!(!seats.contains_key(role), "{role} has a seat");
        }
        let conflicts = rows(entry, "responsible_with_the_accountable_holder");
        assert!(
            !vacant.is_empty() || !conflicts.is_empty(),
            "{code} has no reason"
        );
        if conflicts.is_empty() {
            continue;
        }
        let row = rows(&matrix, "raci")
            .iter()
            .find(|row| text(row, "capability") == code)
            .expect("the row of the matrix");
        let accountable = &seats[text(row, "a")];
        let (status, answer) = assign(&running, &capabilities[code], "A", accountable).await;
        assert_eq!(status, 200, "{code}: {answer}");
        for role in conflicts {
            let seat = &seats[role.as_str().expect("a role")];
            let (status, answer) = assign(&running, &capabilities[code], "R", seat).await;
            assert_eq!(status, 422, "{code} {role}: {answer}");
            assert_eq!(answer["type"], "dual_control_same_holder", "{answer}");
            refused += 1;
        }
    }
    assert_eq!(refused, 10);
}

/// @verify=ARCHPK.111
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_strategy_artefacts_are_recorded_with_their_content() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = json!({ "subject": "conveyor", "title": "Conveyor strategy" });
    let set = arch::created(&running, "strategy.set_create", set, None).await;

    for (category, section, body) in [
        (
            "business-model-canvas",
            "Revenue streams",
            include_str!("../../../docs/architecture/programme/strategy/business-model-canvas.md"),
        ),
        (
            "three-horizon-planning",
            "Sequencing boundary",
            include_str!("../../../docs/architecture/programme/strategy/three-horizon-planning.md"),
        ),
        (
            "swot-balanced-scorecard",
            "Financial",
            include_str!(
                "../../../docs/architecture/programme/strategy/swot-balanced-scorecard.md"
            ),
        ),
    ] {
        let without = body.replacen(&format!("\n## {section}\n"), "\n", 1);
        // The first write creates the artefact, the second one updates it.
        for (written, want, missing) in
            [(without.as_str(), 201, vec![section]), (body, 200, vec![])]
        {
            let input = json!({
                "strategy_set_id": arch::id_of(&set),
                "category": category,
                "title": category,
                "body": written,
            });
            let (status, artefact) =
                arch::call(&running, "strategy.artefact_set", input, None).await;
            assert_eq!(status, want, "{category}: {artefact}");
            let document = json!({ "id": artefact["document_id"] });
            let preview = arch::ok(&running, "documents.preview", document, None).await;
            assert_eq!(preview["missing"], json!(missing), "{category}");
            let read = json!({ "artefact_id": artefact["id"] });
            let read = arch::ok(&running, "strategy.artefact_get", read, None).await;
            assert_eq!(text(&read, "body"), written, "{category}");
        }
    }
}

/// The maturity target of a capability in the capability model.
fn maturity_target(code: &str) -> f64 {
    let row = CAPABILITY_MODEL
        .lines()
        .find(|line| line.starts_with(&format!("| **{code}** |")))
        .unwrap_or_else(|| panic!("the capability model has no row {code}"));
    let cell = row
        .trim_end_matches('|')
        .rsplit('|')
        .next()
        .expect("a cell");
    let (level, _) = cell.trim().split_once(" — ").expect("a level and its name");
    level.parse().expect("a level")
}

/// Make the business capabilities active: the portfolio reads no draft, and the publication gate is
/// not under test here.
async fn activate(pg: &support::Pg) {
    sqlx::query("UPDATE capability SET status = 'active' WHERE meta->>'catalogue_id' = 'business'")
        .execute(&pg.super_pool)
        .await
        .expect("make the capabilities active");
}

async fn portfolio(running: &support::Running) -> BTreeMap<String, Value> {
    let read = arch::ok(running, "capabilities.portfolio", json!({}), None).await;
    rows(&read, "capabilities")
        .iter()
        .map(|row| (text(row, "code").to_owned(), row.clone()))
        .collect()
}

fn criterion<'a>(capability: &'a Value, name: &str) -> &'a Value {
    rows(capability, "heat_map")
        .iter()
        .find(|row| row["criterion"] == name)
        .unwrap_or_else(|| panic!("no criterion {name} in {capability}"))
}

/// @verify=ARCHPK.117
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_portfolio_reports_the_delivered_kpis_and_evaluates_the_heat_map() {
    let delivered = parse(MEASURES);
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let mut stored = BTreeMap::new();
    for entry in rows(&delivered, "capabilities") {
        let code = text(entry, "code");
        let mut meta = entry["meta"].clone();
        meta["catalogue_id"] = json!("business");
        meta["goals"] = json!(["GO-09"]);
        let input = json!({ "code": code, "label": code, "meta": meta });
        let created = arch::created(&running, "capabilities.create", input, None).await;
        stored.insert(code, (arch::id_of(&created), meta));
    }
    activate(&pg).await;

    let read = portfolio(&running).await;
    assert_eq!(read.len(), 24);
    let mut kpis = BTreeMap::new();
    for (code, capability) in &read {
        let meta = &stored[code.as_str()].1;
        assert_eq!(meta["maturity"]["to_be"], maturity_target(code), "{code}");
        let maturity = criterion(capability, "maturity");
        assert_eq!(maturity["missing"], json!(["maturity.as_is"]), "{code}");
        assert!(maturity.get("value").is_none(), "{code}: {maturity}");
        let importance = criterion(capability, "strategic_importance");
        assert_eq!(importance["missing"], json!(["goal_relevance.GO-09"]));
        for kpi in rows(capability, "kpis") {
            assert!(kpi.get("target").is_none(), "{kpi}");
            kpis.insert(text(kpi, "key").to_owned(), text(kpi, "status").to_owned());
        }
    }
    let status = |number: usize| {
        if number <= 7 {
            "not_measured"
        } else {
            "no_target"
        }
    };
    let expected: BTreeMap<String, String> = (1..=12)
        .map(|number| (format!("KPI-{number:02}"), status(number).to_owned()))
        .collect();
    assert_eq!(kpis, expected);

    let (id, meta) = &stored["C-19"];
    let update = async |fields: Value| {
        let read = json!({ "capability_id": id });
        let current = arch::ok(&running, "capabilities.get", read, None).await;
        let etag = format!("\"{}\"", current["version"]);
        let mut input = json!({ "capability_id": id });
        input
            .as_object_mut()
            .expect("an object")
            .extend(fields.as_object().expect("fields").clone());
        arch::call(&running, "capabilities.update", input, Some(&etag)).await
    };
    let mut meta = meta.clone();

    // A new reading needs no new approval; a target does.
    meta["kpis"][2]["reading"] =
        json!({ "value": 45, "measured_at": "2027-02-01", "source": "a reading" });
    let (code, answer) = update(json!({ "meta": meta })).await;
    assert_eq!(code, 200, "{answer}");
    meta["kpis"][2]["target"] = json!({ "value": 40, "direction": "at_least", "source": "owner" });
    let (code, answer) = update(json!({ "meta": meta })).await;
    assert_eq!(code, 422, "{answer}");
    assert_eq!(answer["errors"][0]["code"], "publication_required");

    // A target without a source is refused, also in a draft.
    let mut unsourced = meta.clone();
    unsourced["kpis"][2]["target"]["source"] = json!(" ");
    let (code, answer) = update(json!({ "status": "draft", "meta": unsourced })).await;
    assert_eq!(code, 422, "{answer}");
    assert_eq!(answer["errors"][0]["code"], "invalid_assessment");

    // With a target, a measured level and a relevance, the product judges and scales them.
    meta["maturity"]["as_is"] = json!(2);
    meta["goal_relevance"] =
        json!([{ "goal": "GO-09", "relevance": 4, "weight": 1, "source": "owner" }]);
    let (code, answer) = update(json!({ "status": "draft", "meta": meta })).await;
    assert_eq!(code, 200, "{answer}");
    activate(&pg).await;
    let capability = portfolio(&running).await.remove("C-19").expect("C-19");
    let kpi = &capability["kpis"][2];
    assert_eq!(
        (text(kpi, "key"), text(kpi, "status")),
        ("KPI-11", "met"),
        "{kpi}"
    );
    let maturity = criterion(&capability, "maturity");
    let target = maturity_target("C-19") - 2.0;
    assert_eq!(maturity["value"], target, "{maturity}");
    assert_eq!(maturity["share"], 1.0, "{maturity}");
    assert_eq!(criterion(&capability, "strategic_importance")["value"], 4.0);
}
