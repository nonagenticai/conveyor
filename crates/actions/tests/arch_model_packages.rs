//! What the ARCH-MODEL packages delivered, run through the product: the strategy model core and
//! its strict campaign gate (conveyor#3151), the strategy viewpoints (#3162), model-backed
//! artefacts (#3149), the trace ends (#3148) and the bindings of the programme model (#3164).
//!
//! Each test also shows the refusal or the gap the product must report.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::arch;
use crate::support;

use conveyor_domain::model::ModelSnapshot;
use conveyor_domain::profile::for_language;
use conveyor_domain::validate::{FindingCode, Severity, check};
use serde_json::{Value, json};
use uuid::Uuid;

const STRATEGY: &str =
    include_str!("../../../docs/architecture/programme/models/programme_strategy.archimate.json");
const DEFINITION: &str = include_str!("../../../seed/programme-definition.json");
const MODELLER: &str = include_str!("../../../.claude/skills/archimate-modeller/SKILL.md");
const BOB: &str = "dev:bob";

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

fn if_match(version: &Value) -> String {
    format!("\"{version}\"")
}

// ── the delivered programme model ───────────────────────────────────────────────────────

struct Delivered {
    document: Value,
    model_id: String,
    version: Value,
    /// Delivered element key to stored id.
    elements: BTreeMap<String, String>,
}

/// Load the delivered strategy model, anchored to a programme, one action call per row.
async fn load_strategy(f: &arch::Fixture, programme: Uuid) -> Delivered {
    let document: Value = serde_json::from_str(STRATEGY).expect("the delivered model");
    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": document["title"],
            "description": document["description"],
            "language": document["language"],
            "language_version": document["language_version"],
            "programme_id": programme,
        }),
        None,
    )
    .await;
    let model_id = arch::id_of(&model);
    let mut elements = BTreeMap::new();
    for element in rows(&document, "elements") {
        let created = arch::created(
            &f.running,
            "model_elements.create",
            json!({
                "model_id": model_id,
                "kind": element["kind"],
                "name": element["name"],
                "documentation": element["documentation"],
                "meta": element["meta"],
            }),
            None,
        )
        .await;
        elements.insert(text(element, "key").to_owned(), arch::id_of(&created));
    }
    for relationship in rows(&document, "relationships") {
        arch::created(
            &f.running,
            "model_relationships.create",
            json!({
                "model_id": model_id,
                "kind": relationship["kind"],
                "source_id": elements[text(relationship, "source")],
                "target_id": elements[text(relationship, "target")],
                "meta": relationship["meta"],
            }),
            None,
        )
        .await;
    }
    Delivered {
        document,
        model_id,
        version: model["version"].clone(),
        elements,
    }
}

async fn publish(f: &arch::Fixture, model_id: &str, version: &Value) -> Value {
    arch::created(
        &f.running,
        "models.publish",
        json!({ "id": model_id }),
        Some(&if_match(version)),
    )
    .await
}

async fn bindings(f: &arch::Fixture, model_id: &str) -> Value {
    arch::ok(
        &f.running,
        "models.traceability",
        json!({ "model_id": model_id }),
        None,
    )
    .await["bindings"]
        .clone()
}

/// What a strict campaign needs besides its course of action.
struct Campaigns {
    programme: Uuid,
    project: Uuid,
    strategy_set: String,
    board: String,
    lane: String,
}

async fn programme(pg: &support::Pg, seeded: &support::Seeded, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(name)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme")
}

async fn campaigns(f: &arch::Fixture) -> Campaigns {
    let (pg, seeded) = (&f.pg, &f.seeded);
    let programme = programme(pg, seeded, "Programme model packages").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'MODELPACKAGES', 'Programme model packages', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    sqlx::query(
        "INSERT INTO document
             (tenant_id, title, kind, status, meta, publishable, published_at, published_by)
         VALUES ($1, 'Campaign contract', 'document', 'active',
                 '{\"kind\": \"campaign_contract\", \"version\": \"1\"}'::jsonb,
                 true, now(), $2)",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("publish the campaign contract");
    let strategy_set = arch::created(
        &f.running,
        "strategy.set_create",
        json!({
            "subject": "conveyor",
            "title": "Programme strategy set",
            "programme_id": programme,
        }),
        None,
    )
    .await;

    let pipeline = arch::project(&f.running, "crm").await;
    let view = arch::ok(&f.running, "projects.get", json!({ "id": pipeline }), None).await;
    let board = text(&view["boards"][0], "id").to_owned();
    let lanes = arch::ok(&f.running, "boards.get", json!({ "id": board }), None).await;
    let lane = rows(&lanes, "lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .expect("an intake lane");
    Campaigns {
        programme,
        project,
        strategy_set: arch::id_of(&strategy_set),
        lane: text(&lane["list"], "id").to_owned(),
        board,
    }
}

async fn create_campaign(
    f: &arch::Fixture,
    anchors: &Campaigns,
    name: &str,
    element: &str,
) -> (u16, Value) {
    arch::call(
        &f.running,
        "campaign.create",
        json!({
            "name": name,
            "brief": { "reviewed": true, "objective": "package acceptance" },
            "accountable_seat": f.seeded.user_id,
            "strategy_set_id": anchors.strategy_set,
            "course_of_action_element_id": element,
            "programme_id": anchors.programme,
            "project_id": anchors.project,
            "board_id": anchors.board,
            "list_id": anchors.lane,
            "lead_name": format!("{name} lead"),
            "lead_email": format!("{name}@example.test"),
            "lead_consent": true,
        }),
        None,
    )
    .await
}

/// The published model core opens strict campaign creation, and only once it is published.
///
/// @verify=ARCHPK.70
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivered_course_of_action_opens_a_strict_campaign_once_published() {
    let f = arch::fixture().await;
    let anchors = campaigns(&f).await;
    let model = load_strategy(&f, anchors.programme).await;

    let refusal = |(status, body): (u16, Value)| {
        assert_eq!(status, 422, "{body}");
        (
            text(&body["errors"][0], "field").to_owned(),
            text(&body["errors"][0], "code").to_owned(),
        )
    };
    let field = "course_of_action_element_id".to_owned();
    let early = create_campaign(&f, &anchors, "early", &model.elements["coa-01"]).await;
    assert_eq!(refusal(early), (field.clone(), "unpublished".to_owned()));

    let published = publish(&f, &model.model_id, &model.version).await;
    assert_eq!(text(&published, "content_hash").len(), 64, "{published}");

    // The published revision itself, not the working rows, holds the promised core.
    let content: Value = sqlx::query_scalar(
        "SELECT r.content FROM model m
           JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id
          WHERE m.tenant_id = $1 AND m.id = $2 AND r.content_hash = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&model.model_id).expect("the model id"))
    .bind(text(&published, "content_hash"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the published revision");
    let held: BTreeSet<(&str, &str)> = rows(&content, "elements")
        .iter()
        .map(|element| (text(element, "kind"), text(&element["meta"], "key")))
        .collect();
    let mut missing = Vec::new();
    for (kind, prefix, numbers) in [
        ("course_of_action", "coa", (1..=7).collect::<Vec<u8>>()),
        ("value_stream", "vs", (1..=3).collect()),
        ("value_stream", "st", (1..=14).collect()),
        ("capability", "c", (1..=24).collect()),
        ("principle", "ap", (1..=33).collect()),
        ("driver", "dr", (1..=10).collect()),
        ("assessment", "as", (1..=8).collect()),
        ("goal", "go", (1..=12).collect()),
        ("outcome", "out", vec![4, 5, 7, 10]),
        ("outcome", "o", vec![1, 2, 4, 6, 7, 9, 10, 12]),
        ("stakeholder", "sh", (1..=8).collect()),
        ("requirement", "rq", (1..=14).collect()),
    ] {
        for number in numbers {
            let key = format!("{prefix}-{number:02}");
            if !held.contains(&(kind, key.as_str())) {
                missing.push(key);
            }
        }
    }
    assert_eq!(missing, Vec::<String>::new());

    for number in 1..=7 {
        let key = format!("coa-{number:02}");
        let (status, body) = create_campaign(&f, &anchors, &key, &model.elements[&key]).await;
        assert_eq!(status, 201, "{key}: {body}");
    }
    let wrong = create_campaign(&f, &anchors, "wrong", &model.elements["c-01"]).await;
    assert_eq!(refusal(wrong), (field, "not_course_of_action".to_owned()));

    // Only the seven accepted campaigns exist, each realising one course of action.
    let report = bindings(&f, &model.model_id).await;
    assert_eq!(report["counts"]["campaigns_total"], 7, "{report}");
    assert_eq!(report["counts"]["campaigns_bound"], 7, "{report}");
}

// ── the strategy viewpoints ─────────────────────────────────────────────────────────────

/// The second cell of each table row of the modeller skill whose first cell is `key`: the
/// viewpoint name and the edge set.
fn viewpoint(key: &str) -> (String, Vec<(String, String, String)>) {
    let needle = format!("`{key}`");
    let cells: Vec<String> = MODELLER
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| line.replace("\\|", "/"))
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells[1] == needle).then(|| cells[2].to_owned())
        })
        .collect();
    let (edges, names): (Vec<String>, Vec<String>) =
        cells.into_iter().partition(|cell| cell.contains("-["));
    assert_eq!((names.len(), edges.len()), (1, 1), "the rows of {key}");

    // The skill tells a session to write the name before any dash or semicolon.
    let name = names[0]
        .split(['—', ';'])
        .next()
        .expect("a viewpoint name")
        .trim()
        .to_owned();
    let mut triples = Vec::new();
    for edge in edges[0].split(';') {
        let edge = edge.trim().trim_matches('`');
        let (sources, rest) = edge.split_once(" -[").expect("an edge source");
        let (kind, targets) = rest.split_once("]-> ").expect("an edge target");
        for source in sources.split('/') {
            for target in targets.split('/') {
                triples.push((source.to_owned(), kind.to_owned(), target.to_owned()));
            }
        }
    }
    (name, triples)
}

async fn snapshot(f: &arch::Fixture, model_id: &str) -> ModelSnapshot {
    let mut tx = conveyor_store::begin_scoped(&f.pg.runtime, f.seeded.tenant)
        .await
        .expect("scope the read");
    let model_id = Uuid::parse_str(model_id).expect("a model id");
    conveyor_store::model::load_snapshot_tx(&mut tx, f.seeded.tenant, model_id)
        .await
        .expect("read the stored model")
}

/// The error findings of the product's validation, as the validation worker computes them.
fn errors(snapshot: &ModelSnapshot) -> Vec<FindingCode> {
    let profile = for_language(&snapshot.model.language, &snapshot.model.language_version)
        .expect("the model's profile");
    check(snapshot, profile, &HashMap::new())
        .into_iter()
        .filter(|finding| finding.severity == Severity::Error)
        .map(|finding| finding.code)
        .collect()
}

async fn element(f: &arch::Fixture, model_id: &str, kind: &str) -> String {
    let created = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": kind, "name": kind }),
        None,
    )
    .await;
    arch::id_of(&created)
}

async fn relate(f: &arch::Fixture, model_id: &str, kind: &str, source: &str, target: &str) {
    arch::created(
        &f.running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": kind,
            "source_id": source,
            "target_id": target,
        }),
        None,
    )
    .await;
}

async fn view(f: &arch::Fixture, model_id: &str, viewpoint: &str) -> Value {
    arch::created(
        &f.running,
        "model_views.create",
        json!({
            "model_id": model_id,
            "kind": "archimate_view",
            "name": viewpoint,
            "meta": { "viewpoint": viewpoint, "metamodel": "ArchiMate 3.2" },
        }),
        None,
    )
    .await
}

/// Every edge and viewpoint name of the pack is written as the skill states it and accepted.
///
/// @verify=ARCHPK.71
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_strategy_viewpoint_pack_is_drawn_and_validated_by_the_product() {
    let f = arch::fixture().await;
    for key in [
        "stakeholder_map",
        "driver_goal_objective",
        "business_capability_map",
        "value_stream_map",
        "benefits_diagram",
    ] {
        let (name, edges) = viewpoint(key);
        assert!(!edges.is_empty(), "{key} names no edge");
        let model = arch::created(
            &f.running,
            "models.create",
            json!({ "title": key, "language": "archimate", "language_version": "3.2" }),
            None,
        )
        .await;
        let model_id = arch::id_of(&model);
        for (source, kind, target) in &edges {
            let from = element(&f, &model_id, source).await;
            let to = element(&f, &model_id, target).await;
            relate(&f, &model_id, kind, &from, &to).await;
        }
        let drawn = view(&f, &model_id, &name).await;
        let generated = arch::ok(
            &f.running,
            "model_views.generate",
            json!({ "view_id": drawn["id"] }),
            Some(&if_match(&drawn["version"])),
        )
        .await;
        assert_eq!(generated["objects"], json!(edges.len() * 2), "{key}");
        let graph = snapshot(&f, &model_id).await;
        assert_eq!(graph.relationships.len(), edges.len(), "{key}");
        assert_eq!(errors(&graph), vec![], "{key} as {name:?}: {edges:?}");

        // The control: the pinned direction reversed and an unknown viewpoint are both errors.
        let course = element(&f, &model_id, "course_of_action").await;
        let capability = element(&f, &model_id, "capability").await;
        relate(&f, &model_id, "realization", &course, &capability).await;
        view(&f, &model_id, "No such viewpoint").await;
        let found = errors(&snapshot(&f, &model_id).await);
        assert_eq!(found.len(), 2, "{key}: {found:?}");
        assert!(
            found.contains(&FindingCode::IllegalRelationshipEndpoints)
                && found.contains(&FindingCode::UnknownViewpoint),
            "{key}: {found:?}"
        );
    }
}

// ── model-backed artefacts ──────────────────────────────────────────────────────────────

struct Published {
    model_id: String,
    view_id: String,
    revision_id: Value,
    content_hash: Value,
}

impl Published {
    fn binding(&self) -> Value {
        json!({
            "model_id": self.model_id,
            "view_id": self.view_id,
            "graph_hash": self.content_hash,
        })
    }
}

/// A published one-element model with a view, authored by `token` in that person's tenant.
async fn published_model(f: &arch::Fixture, token: &str) -> Published {
    let run = &f.running;
    let model = arch::created_as(
        run,
        token,
        "models.create",
        json!({ "title": "Bound model", "language": "archimate", "language_version": "3.2" }),
        None,
    )
    .await;
    let model_id = arch::id_of(&model);
    let input = json!({ "model_id": model_id, "kind": "goal", "name": "Stay bound" });
    arch::created_as(run, token, "model_elements.create", input, None).await;
    let input = json!({
        "model_id": model_id,
        "kind": "archimate_view",
        "name": "Overview",
        "meta": { "viewpoint": "Motivation", "metamodel": "ArchiMate 3.2" },
    });
    let view = arch::created_as(run, token, "model_views.create", input, None).await;
    let published = arch::created_as(
        run,
        token,
        "models.publish",
        json!({ "id": model_id }),
        Some(&if_match(&model["version"])),
    )
    .await;
    Published {
        model_id,
        view_id: arch::id_of(&view),
        revision_id: published["revision_id"].clone(),
        content_hash: published["content_hash"].clone(),
    }
}

/// Write an approved artefact's metadata directly: no action can bind it to such a model.
async fn rebind(f: &arch::Fixture, artefact: &str, meta: &Value) {
    let changed =
        sqlx::query("UPDATE architecture_artifact SET meta = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(Uuid::parse_str(artefact).expect("the artefact id"))
            .bind(meta)
            .execute(&f.pg.super_pool)
            .await
            .expect("rebind the artefact")
            .rows_affected();
    assert_eq!(changed, 1);
}

async fn preliminary_status(f: &arch::Fixture, project: &str) -> String {
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'preliminary'",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(project).expect("the project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase row")
}

/// An approved artefact names its published revision; another tenant's model is refused at
/// create, and a draft or foreign model is refused at the phase gate.
///
/// @verify=ARCHPK.72
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_artefact_names_its_revision_and_a_foreign_or_draft_model_stops_it() {
    let f = arch::fixture().await;
    support::seed(&f.pg, "dev-b", "bob", "Bob").await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let own = published_model(&f, arch::TOKEN).await;
    let foreign = published_model(&f, BOB).await;
    let draft = arch::created(
        &f.running,
        "models.create",
        json!({ "title": "Draft", "language": "archimate", "language_version": "3.2" }),
        None,
    )
    .await;

    let kind = "principles_catalog";
    let type_id = arch::type_id(&f.running, kind).await;
    let mut input = arch::artifact_extra(&f, &project, kind, kind, type_id).await;
    input["phase_code"] = json!("preliminary");
    input["plateau"] = json!("psa");
    input["artifact_kind"] = json!(kind);
    input["title"] = json!("Principles");
    let snapshot_sha256 = json!(arch::principles_snapshot_sha256());
    let meta = |binding: Value| {
        let mut meta = binding;
        meta["snapshot_sha256"] = snapshot_sha256.clone();
        meta
    };

    // Published in the other tenant, and refused in this one as if it did not exist.
    input["meta"] = meta(foreign.binding());
    let create = "architecture.artifacts_create";
    let (status, refused) = arch::call(&f.running, create, input.clone(), None).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "artifact_model_unpublished", "{refused}");
    let written: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_artifact WHERE tenant_id = $1 AND title = 'Principles'",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the artefacts");
    assert_eq!(written, 0, "the refused artefact was written");

    input["meta"] = meta(own.binding());
    let bound = arch::created(&f.running, create, input, None).await;
    let bound_id = arch::id_of(&bound);
    arch::approve_artifact(&f, &bound_id).await;
    let read = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": bound_id }),
        None,
    )
    .await;
    assert_eq!(read["status"], "approved", "{read}");
    let named = &read["model_binding"];
    assert_eq!(named["state"], "published", "{read}");
    assert_eq!(named["model_id"], json!(own.model_id), "{read}");
    assert_eq!(named["revision_id"], own.revision_id, "{read}");
    assert_eq!(named["content_hash"], own.content_hash, "{read}");

    for key in ["principle_derivation", "principle_realization"] {
        let type_id = arch::type_id(&f.running, key).await;
        let extra = arch::artifact_extra(&f, &project, key, "diagram", type_id).await;
        let run = &f.running;
        let created = arch::artifact(run, "preliminary", "psa", "diagram", key, extra).await;
        arch::approve_artifact(&f, &arch::id_of(&created)).await;
    }
    let draft_binding = json!({
        "model_id": draft["id"],
        "view_id": own.view_id,
        "graph_hash": own.content_hash,
    });
    for binding in [draft_binding, foreign.binding()] {
        rebind(&f, &bound_id, &meta(binding)).await;
        let (status, refused) = arch::advance(&f, &project, "preliminary").await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(
            refused["type"], "architecture_artifact_model_stale",
            "{refused}"
        );
        let detail = text(&refused, "detail");
        assert!(
            detail.contains(&bound_id) && detail.contains("no published revision"),
            "{detail}"
        );
        assert_eq!(preliminary_status(&f, &project).await, "open");
    }

    // The control: with its own binding back, the same phase advances.
    rebind(&f, &bound_id, &meta(own.binding())).await;
    let (status, advanced) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "{advanced}");
    assert_eq!(preliminary_status(&f, &project).await, "accepted");
}

// ── trace ends ──────────────────────────────────────────────────────────────────────────

/// One row of every model and strategy end type, in the tenant of `seeded`.
async fn trace_ends(
    f: &arch::Fixture,
    seeded: &support::Seeded,
    token: &str,
) -> Vec<(&'static str, Uuid)> {
    let pool = &f.pg.super_pool;
    let tenant = seeded.tenant_id;
    let uuid = |value: &Value| Uuid::parse_str(text(value, "id")).expect("a row id");
    let model = arch::created_as(
        &f.running,
        token,
        "models.create",
        json!({ "title": "Ends", "language": "archimate", "language_version": "3.2" }),
        None,
    )
    .await;
    let element = arch::created_as(
        &f.running,
        token,
        "model_elements.create",
        json!({ "model_id": model["id"], "kind": "outcome", "name": "An outcome" }),
        None,
    )
    .await;
    let strategy_set = arch::created_as(
        &f.running,
        token,
        "strategy.set_create",
        json!({ "subject": "conveyor", "title": "An end" }),
        None,
    )
    .await;
    let programme = programme(&f.pg, seeded, "An end").await;
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B-END') RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("benefit_profile");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'END-1', 'An end', 'active') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(pool)
    .await
    .expect("capability");
    let value_stream: Uuid = sqlx::query_scalar(
        "INSERT INTO value_stream (tenant_id, portfolio_id, key, name)
         SELECT tenant_id, portfolio_id, 'vs-end', 'An end' FROM programme
          WHERE tenant_id = $1 AND id = $2 RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("value_stream");
    let requirement: Uuid = sqlx::query_scalar(
        "INSERT INTO nonfunctional_requirement
             (tenant_id, programme_id, key, name, quality_attribute, target, measurement)
         VALUES ($1, $2, 'NFR-END', 'An end', 'security', 'no leak', 'scan') RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("nonfunctional_requirement");
    let campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'An end', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(seeded.user_id)
    .fetch_one(pool)
    .await
    .expect("campaign");
    vec![
        ("model_element", uuid(&element)),
        ("benefit_profile", benefit),
        ("programme", programme),
        ("capability", capability),
        ("value_stream", value_stream),
        ("nonfunctional_requirement", requirement),
        ("strategy_set", uuid(&strategy_set)),
        ("campaign", campaign),
    ]
}

/// Each of the eight end types is refused when its row belongs to another tenant, at both ends,
/// and the owner of that row can link it.
///
/// @verify=ARCHPK.73
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_model_and_strategy_trace_end_refuses_another_tenants_row() {
    let f = arch::fixture().await;
    let bob = support::seed(&f.pg, "dev-b", "bob", "Bob").await;
    let alices_programme = programme(&f.pg, &f.seeded, "Alice's side").await;
    let bobs_programme = programme(&f.pg, &bob, "Bob's side").await;

    for (end_type, id) in trace_ends(&f, &bob, BOB).await {
        let links = |partner: Uuid| {
            [
                (
                    "from",
                    json!({
                        "from_type": end_type, "from_id": id,
                        "to_type": "programme", "to_id": partner,
                    }),
                ),
                (
                    "to",
                    json!({
                        "from_type": "programme", "from_id": partner,
                        "to_type": end_type, "to_id": id,
                    }),
                ),
            ]
        };
        for (side, input) in links(alices_programme) {
            let (status, refused) = arch::call(&f.running, "trace_links.create", input, None).await;
            assert_eq!(status, 404, "{end_type} as {side}: {refused}");
            assert!(
                text(&refused, "detail").contains(&format!("{side} end {id}")),
                "{end_type}: {refused}"
            );
        }
        for (_, input) in links(bobs_programme) {
            arch::created_as(&f.running, BOB, "trace_links.create", input, None).await;
        }
    }
    let written: i64 = sqlx::query_scalar("SELECT count(*) FROM trace_link WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the trace links");
    assert_eq!(written, 0, "a refused link was written");
}

// ── the bindings of the programme model ─────────────────────────────────────────────────

/// One published business-catalogue capability, through its own approval gate.
async fn business_capability(f: &arch::Fixture, code: &str, label: &str) -> String {
    let draft = arch::created(
        &f.running,
        "capabilities.create",
        json!({ "code": code, "label": label, "meta": { "catalogue_id": "business" } }),
        None,
    )
    .await;
    let id = arch::id_of(&draft);
    let gate = arch::ok(
        &f.running,
        "approvals.request",
        json!({
            "gate": "capabilities.publish",
            "kind": "human_approval",
            "target": id,
            "description": format!("publish {code}"),
        }),
        None,
    )
    .await;
    let approval = Uuid::parse_str(text(&gate, "id")).expect("the approval id");
    let (status, decided) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "approvals.decide",
        json!({ "approval_id": approval, "decision": "approve" }),
        None,
    )
    .await;
    assert_eq!(status, 200, "{code}: {decided}");
    let (status, published) = f
        .running
        .invoke_approved(
            "capabilities.publish",
            arch::TOKEN,
            json!({ "capability_id": id }),
            Some(&if_match(&draft["version"])),
            approval,
        )
        .await;
    assert_eq!(status, 200, "{code}: {published}");
    id
}

async fn benefit(f: &arch::Fixture, programme: Uuid, reference: &str, owner: Uuid) -> String {
    let created = arch::created(
        &f.running,
        "benefits.create",
        json!({
            "programme_id": programme,
            "reference": reference,
            "description": format!("Benefit {reference}"),
            "category": "delivery",
            "objectives": ["deliver the measured improvement"],
            "observable_outcome": "the measured outcome improves",
            "kpis": ["cycle time"],
            "baseline": { "value": 14, "measured_at": "2026-11-01" },
            "target": { "value": 8 },
            "measurement_method": "card and run timestamps, weekly",
            "cost": { "realization": "the existing delivery loop" },
            "capabilities": ["C-21"],
            "preconditions": ["the delivery loop keeps running"],
            "risks": ["the measurement stops"],
            "owner_job_id": owner,
            "benefit_owner_job_id": owner,
            "operational_area": "delivery",
            "status": "draft",
        }),
        None,
    )
    .await;
    arch::id_of(&created)
}

async fn link(f: &arch::Fixture, from: (&str, &str), to: (&str, &str), kind: &str) {
    arch::created(
        &f.running,
        "trace_links.create",
        json!({
            "from_type": from.0, "from_id": from.1,
            "to_type": to.0, "to_id": to.1,
            "kind": kind,
        }),
        None,
    )
    .await;
}

/// Benefit reference to outcome element. The programme definition links each benefit to an
/// operational outcome by its label, as the live benefit links do, and an outcome element of the
/// delivered model states the same label.
fn delivered_benefits(document: &Value) -> BTreeMap<String, String> {
    let stated: BTreeMap<&str, &str> = rows(document, "elements")
        .iter()
        .filter(|element| text(element, "kind") == "outcome")
        .map(|element| {
            (
                text(&element["meta"], "operational_outcome"),
                text(element, "key"),
            )
        })
        .collect();
    let definition: Value = serde_json::from_str(DEFINITION).expect("the programme definition");
    rows(&definition, "links")
        .iter()
        .filter_map(|link| {
            let outcome = stated.get(text(link, "operational_outcome"))?;
            Some((text(link, "benefit").to_owned(), (*outcome).to_owned()))
        })
        .collect()
}

/// The goals the delivered model says an outcome realizes, and the drivers that influence them.
fn motivation(document: &Value, outcome: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let ends = |kind: &str, from: &str| -> Vec<(String, String)> {
        rows(document, "relationships")
            .iter()
            .filter(|edge| text(edge, "kind") == kind && text(edge, "source").starts_with(from))
            .map(|edge| {
                (
                    text(edge, "source").to_owned(),
                    text(edge, "target").to_owned(),
                )
            })
            .collect()
    };
    let goals: BTreeSet<String> = ends("realization", outcome)
        .into_iter()
        .filter(|(source, target)| source == outcome && target.starts_with("go-"))
        .map(|(_, goal)| goal)
        .collect();
    let drivers = ends("influence", "dr-")
        .into_iter()
        .filter(|(_, goal)| goals.contains(goal))
        .map(|(driver, _)| driver)
        .collect();
    (goals, drivers)
}

fn keys(nodes: &Value) -> BTreeSet<&str> {
    nodes
        .as_array()
        .expect("path nodes")
        .iter()
        .map(|node| text(node, "key"))
        .collect()
}

/// The delivered model is bound through the actions to a full catalogue: it states an outcome for
/// each of the twelve programme benefits. A benefit it states none for is reported, not guessed.
///
/// @verify=ARCHPK.74
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_model_binds_its_catalogue_and_reports_the_benefits_it_cannot_reach() {
    let f = arch::fixture().await;
    let anchors = campaigns(&f).await;
    let model = load_strategy(&f, anchors.programme).await;
    publish(&f, &model.model_id, &model.version).await;
    let names: BTreeMap<&str, &str> = rows(&model.document, "elements")
        .iter()
        .map(|element| (text(element, "key"), text(element, "name")))
        .collect();

    let mut catalogue = Vec::new();
    for number in 1..=24 {
        let key = format!("c-{number:02}");
        let id = business_capability(&f, &key.to_uppercase(), names[key.as_str()]).await;
        catalogue.push(("capability", key, id));
    }
    for number in 1..=3 {
        let key = format!("vs-{number:02}");
        let input = json!({ "key": key, "name": names[key.as_str()] });
        let stream = arch::created(&f.running, "value_streams.create", input, None).await;
        catalogue.push(("value_stream", key, arch::id_of(&stream)));
    }
    let (status, campaign) =
        create_campaign(&f, &anchors, "bound", &model.elements["coa-01"]).await;
    assert_eq!(status, 201, "{campaign}");
    let owner = arch::seed_job(&f.pg, f.seeded.tenant_id, "bcm", "Benefit owner").await;
    let mut benefits = BTreeMap::new();
    for number in 1..=12 {
        let reference = format!("B{number}");
        let id = benefit(&f, anchors.programme, &reference, owner).await;
        benefits.insert(reference, id);
    }
    let unstated = benefit(&f, anchors.programme, "B-UNSTATED", owner).await;

    // Nothing is bound yet but the campaign, whose link its own action wrote.
    let before = bindings(&f, &model.model_id).await;
    assert_eq!(before["complete"], false, "{before}");
    assert_eq!(rows(&before, "unbound").len(), 24 + 3 + 13 + 1, "{before}");

    for (kind, key, id) in &catalogue {
        let to = ("model_element", model.elements[key].as_str());
        link(&f, (*kind, id.as_str()), to, "traces").await;
    }
    let set = ("strategy_set", anchors.strategy_set.as_str());
    let goal = ("model_element", model.elements["go-08"].as_str());
    link(&f, set, goal, "derives").await;
    let mut reached = delivered_benefits(&model.document);
    reached.retain(|reference, _| benefits.contains_key(reference));
    let expected = [
        ("B1", "out-04"),
        ("B10", "o-10"),
        ("B11", "out-10"),
        ("B12", "o-12"),
        ("B2", "o-04"),
        ("B3", "out-05"),
        ("B4", "o-06"),
        ("B5", "o-01"),
        ("B6", "o-02"),
        ("B7", "o-07"),
        ("B8", "out-07"),
        ("B9", "o-09"),
    ];
    assert!(
        reached
            .iter()
            .map(|(benefit, outcome)| (benefit.as_str(), outcome.as_str()))
            .eq(expected),
        "{reached:?}"
    );
    for (reference, outcome) in &reached {
        let from = ("model_element", model.elements[outcome].as_str());
        let to = ("benefit_profile", benefits[reference].as_str());
        link(&f, from, to, "realises").await;
    }

    let after = bindings(&f, &model.model_id).await;
    assert_eq!(after["element_counts"]["complete"], true, "{after}");
    assert_eq!(after["duplicates"], json!([]), "{after}");
    assert_eq!(
        after["counts"],
        json!({
            "capabilities_active": 24, "capabilities_bound": 24,
            "value_streams_active": 3, "value_streams_bound": 3,
            "campaigns_total": 1, "campaigns_bound": 1,
            "benefits_total": 13, "benefits_bound": 12,
            "strategy_sets_total": 1, "strategy_sets_bound": 1,
        })
    );
    let unbound: Vec<(&str, &str)> = rows(&after, "unbound")
        .iter()
        .map(|gap| (text(gap, "kind"), text(gap, "key")))
        .collect();
    assert_eq!(unbound, [("benefit", "B-UNSTATED")]);
    assert_eq!(after["complete"], false, "{after}");
    let input = json!({ "benefit_profile_id": unstated });
    let trace = arch::ok(&f.running, "benefits.trace", input, None).await;
    assert_eq!(trace["status"], "unlinked", "{trace}");
    assert_eq!(trace["paths"], json!([]), "{trace}");

    for (reference, outcome) in &reached {
        let input = json!({ "benefit_profile_id": benefits[reference] });
        let trace = arch::ok(&f.running, "benefits.trace", input, None).await;
        assert_eq!(trace["status"], "linked", "{reference}: {trace}");
        let path = &trace["paths"][0];
        assert_eq!(path["outcome"]["id"], json!(model.elements[outcome]));
        let (goals, drivers) = motivation(&model.document, outcome);
        assert!(!goals.is_empty(), "{outcome} realizes no goal");
        let found = |field: &str| -> BTreeSet<String> {
            keys(&path[field]).into_iter().map(str::to_owned).collect()
        };
        assert_eq!(found("goals"), goals, "{reference}: {trace}");
        assert_eq!(found("drivers"), drivers, "{reference}: {trace}");
        if reference == "B1" {
            assert_eq!(keys(&path["goals"]), BTreeSet::from(["go-01", "go-04"]));
            assert_eq!(keys(&path["drivers"]), BTreeSet::from(["dr-02", "dr-07"]));
        }
    }

    // A second link between one row and its element is named.
    let (_, key, id) = &catalogue[0];
    let from = ("model_element", model.elements[key].as_str());
    link(&f, from, ("capability", id.as_str()), "traces").await;
    let doubled = bindings(&f, &model.model_id).await;
    let named = rows(&doubled, "duplicates");
    assert_eq!(named.len(), 1, "{doubled}");
    assert_eq!(named[0]["kind"], "trace_link.traces", "{doubled}");
    assert_eq!(named[0]["key"], "C-01", "{doubled}");
}
