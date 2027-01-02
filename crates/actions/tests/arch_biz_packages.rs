//! What the accepted ARCH-BIZ packages delivered, driven through the product: the accountability
//! matrix, the business catalogue, the artefact types, the strategy artefacts and the edge pass
//! (conveyor#3111, #3116, #3119).
//!
//! `arch_delivered_models` and `arch_package_content` cover the other ARCH-BIZ content. Each test
//! also breaks its stored rows once, so the check it relies on is seen to fail.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::arch;
use crate::support;

use conveyor_domain::model::{ModelSnapshot, SnapshotElement};
use serde_json::{Value, json};
use uuid::Uuid;

const RACI: &str =
    include_str!("../../../docs/architecture/programme/models/business_layer_raci.json");
const BUSINESS: &str =
    include_str!("../../../docs/architecture/conveyor-strategy/models/business_hld.archimate.json");
const BUSINESS_PAGE: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md"
);
const STRATEGY_PAGE: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md"
);
const TARGET: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
);
const CAPABILITY_MODEL: &str = include_str!("../../../docs/plans/architecture/capability-model.md");
const TYPES_MIGRATION: &str =
    include_str!("../../../migrations/0282_phase_b_business_artifact_types.sql");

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

fn strings(value: &Value, field: &str) -> Vec<String> {
    rows(value, field)
        .iter()
        .map(|item| item.as_str().expect("a list of strings").to_owned())
        .collect()
}

/// The cells of every table row in `section`, without the surrounding bars.
fn table(section: &str) -> Vec<Vec<&str>> {
    section
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect()
}

/// The text below the heading that starts with `heading`, up to the next heading of any level.
fn section<'a>(document: &'a str, heading: &str) -> &'a str {
    let (_, rest) = document
        .split_once(&format!("\n{heading}"))
        .unwrap_or_else(|| panic!("the document has no heading {heading:?}"));
    let end = rest.find("\n#").unwrap_or(rest.len());
    &rest[..end]
}

/// A delivered model, stored one action call per element and relationship.
struct Stored {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    model_id: String,
    /// Delivered element key to stored id.
    elements: BTreeMap<String, String>,
}

impl Stored {
    async fn load(document: &str) -> Self {
        let document = parse(document);
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        let model = arch::created(
            &running,
            "models.create",
            json!({
                "title": document["title"],
                "description": document["description"],
                "language": document["language"],
                "language_version": document["language_version"],
            }),
            None,
        )
        .await;
        let model_id = arch::id_of(&model);
        let mut elements = BTreeMap::new();
        for element in rows(&document, "elements") {
            let created = arch::created(
                &running,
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
                &running,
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
        Self {
            pg,
            running,
            seeded,
            model_id,
            elements,
        }
    }

    async fn snapshot(&self) -> ModelSnapshot {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scope the read");
        let model_id = Uuid::parse_str(&self.model_id).expect("a model id");
        conveyor_store::model::load_snapshot_tx(&mut tx, self.seeded.tenant, model_id)
            .await
            .expect("read the stored model")
    }

    async fn remove_element(&self, key: &str) {
        let removed = sqlx::query("DELETE FROM model_element WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(Uuid::parse_str(&self.elements[key]).expect("an element id"))
            .execute(&self.pg.super_pool)
            .await
            .expect("remove an element")
            .rows_affected();
        assert_eq!(removed, 1, "{key}");
    }

    /// The delivered keys of the elements that the product reports as related to nothing.
    async fn isolated(&self) -> BTreeSet<String> {
        let report = arch::ok(
            &self.running,
            "models.gaps",
            json!({ "model_id": self.model_id }),
            None,
        )
        .await;
        rows(&report, "gaps")
            .iter()
            .filter(|gap| gap["code"] == "isolated_element")
            .map(|gap| {
                let id = text(gap, "element_id");
                self.elements
                    .iter()
                    .find(|(_, stored)| stored.as_str() == id)
                    .map(|(key, _)| key.clone())
                    .unwrap_or_else(|| panic!("an unknown element: {gap}"))
            })
            .collect()
    }
}

// ── #3111: roles, accountability, catalogue and artefact types ──────────────────────────────

/// The letters that one capability gives to the roles: `(letter, role)`.
fn delivered_letters(row: &Value) -> Vec<(&'static str, String)> {
    let mut letters = vec![("A", text(row, "a").to_owned())];
    for (letter, field) in [("R", "r"), ("C", "c"), ("I", "i")] {
        letters.extend(strings(row, field).into_iter().map(|role| (letter, role)));
    }
    letters
}

/// The capabilities whose row the product reports as incomplete.
async fn incomplete(
    running: &support::Running,
    capabilities: &BTreeMap<String, String>,
) -> Vec<String> {
    let matrix = arch::ok(running, "raci.matrix", json!({}), None).await;
    assert_eq!(rows(&matrix, "rows").len(), capabilities.len());
    capabilities
        .iter()
        .filter(|(_, id)| {
            let row = rows(&matrix, "rows")
                .iter()
                .find(|row| text(row, "subject_id") == id.as_str())
                .unwrap_or_else(|| panic!("no matrix row for capability {id}"));
            row["complete"] != true
        })
        .map(|(code, _)| code.clone())
        .collect()
}

/// The seats are vacant: who holds them is not part of the delivered matrix.
///
/// @verify=ARCHPK.30
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_accountability_matrix_is_assignable_and_complete() {
    let delivered = parse(RACI);
    let business = parse(BUSINESS);
    let names: BTreeMap<&str, &str> = rows(&business, "elements")
        .iter()
        .map(|element| (text(&element["meta"], "id"), text(element, "name")))
        .collect();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let matrix = rows(&delivered, "raci");
    let assigned: BTreeSet<String> = matrix
        .iter()
        .flat_map(|row| delivered_letters(row).into_iter().map(|(_, role)| role))
        .collect();
    for role in rows(&delivered, "new_roles") {
        let id = text(role, "id");
        assert!(assigned.contains(id), "the new role {id} has no letter");
    }

    let mut seats = BTreeMap::new();
    for role in &assigned {
        let title = names
            .get(role.as_str())
            .unwrap_or_else(|| panic!("{role} is no role of the business model"));
        let job_key = role.to_lowercase().replace('-', "_");
        let job = arch::seed_job(&pg, seeded.tenant_id, &job_key, title).await;
        let seat = arch::ok(
            &running,
            "positions.create",
            json!({ "chain": "line", "scope_kind": "tenant", "job_id": job, "title": title }),
            None,
        )
        .await;
        seats.insert(role.clone(), arch::id_of(&seat));
    }

    let mut capabilities = BTreeMap::new();
    let mut expected = BTreeSet::new();
    for row in matrix {
        let code = text(row, "capability");
        let capability = arch::created(
            &running,
            "capabilities.create",
            json!({ "code": code, "label": names[code] }),
            None,
        )
        .await;
        let subject = arch::id_of(&capability);
        for (letter, role) in delivered_letters(row) {
            arch::ok(
                &running,
                "raci.assign",
                json!({
                    "subject_kind": "capability",
                    "subject_id": subject,
                    "letter": letter,
                    "position_id": seats[&role],
                }),
                None,
            )
            .await;
            expected.insert((subject.clone(), letter.to_owned(), seats[&role].clone()));
        }
        assert!(
            capabilities.insert(code.to_owned(), subject).is_none(),
            "{code} has two rows"
        );
    }
    let codes: Vec<String> = (1..=24).map(|number| format!("C-{number:02}")).collect();
    assert!(capabilities.keys().eq(codes.iter()), "{capabilities:?}");

    let listed = arch::ok(
        &running,
        "raci.list",
        json!({ "subject_kind": "capability" }),
        None,
    )
    .await;
    let listed = listed.as_array().expect("the assignments");
    let stored: BTreeSet<(String, String, String)> = listed
        .iter()
        .map(|row| {
            (
                text(row, "subject_id").to_owned(),
                text(row, "letter").to_owned(),
                text(row, "position_id").to_owned(),
            )
        })
        .collect();
    assert_eq!(stored, expected);
    assert_eq!(
        incomplete(&running, &capabilities).await,
        Vec::<String>::new()
    );

    // A second accountable seat is refused.
    let (status, refused) = arch::call(
        &running,
        "raci.assign",
        json!({
            "subject_kind": "capability",
            "subject_id": capabilities["C-08"],
            "letter": "A",
            "position_id": seats["BR-01"],
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "accountable_exists", "{refused}");

    // Break it: C-08 has one responsible seat; without it the product reports that row.
    let responsible = listed
        .iter()
        .find(|row| row["subject_id"] == json!(capabilities["C-08"]) && row["letter"] == "R")
        .expect("the responsible seat of C-08");
    let (status, _) = arch::call(
        &running,
        "raci.revoke",
        json!({ "id": responsible["id"], "version": responsible["version"] }),
        None,
    )
    .await;
    assert_eq!(status, 204);
    assert_eq!(incomplete(&running, &capabilities).await, ["C-08"]);
}

/// The catalogue ids on the business architecture page: the rows ``| **BA-01** name | … |``.
fn page_catalogue() -> BTreeSet<String> {
    table(BUSINESS_PAGE)
        .iter()
        .filter_map(|cells| cells[0].strip_prefix("**")?.split_once("**"))
        .map(|(id, _)| id.to_owned())
        .filter(|id| catalogue_kind(id).is_some())
        .collect()
}

/// The element kind of a catalogue id.
fn catalogue_kind(id: &str) -> Option<&'static str> {
    match id.split_once('-')?.0 {
        "BA" => Some("business_actor"),
        "BR" => Some("business_role"),
        "BF" => Some("business_function"),
        "BP" => Some("business_process"),
        "BO" => Some("business_object"),
        "BS" => Some("business_service"),
        _ => None,
    }
}

/// The catalogue ids in the stored model, each on an element of its own kind.
fn stored_catalogue(snapshot: &ModelSnapshot) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for element in &snapshot.elements {
        let id = text(&element.meta, "id");
        if let Some(kind) = catalogue_kind(id) {
            assert_eq!(element.kind, kind, "{id} is stored as another kind");
            assert!(ids.insert(id.to_owned()), "{id} is stored twice");
        }
    }
    ids
}

/// @verify=ARCHPK.31
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_stored_model_holds_the_business_catalogue_and_the_stage_matrix() {
    let delivered = page_catalogue();
    let mut sizes: BTreeMap<&str, usize> = BTreeMap::new();
    for id in &delivered {
        *sizes.entry(&id[..2]).or_default() += 1;
    }
    let expected = [
        ("BA", 11),
        ("BF", 14),
        ("BO", 21),
        ("BP", 19),
        ("BR", 43),
        ("BS", 24),
    ];
    assert_eq!(sizes, BTreeMap::from(expected));

    let model = Stored::load(BUSINESS).await;
    let snapshot = model.snapshot().await;
    assert_eq!(stored_catalogue(&snapshot), delivered);

    // Stage to value stream, from the stored composition.
    let element = |id: Uuid| snapshot.element(id).expect("a stored element");
    let key = |element: &SnapshotElement| text(&element.meta, "key").to_owned();
    let stream_of: BTreeMap<String, String> = snapshot
        .relationships
        .iter()
        .filter(|relationship| relationship.kind == "composition")
        .map(|relationship| {
            (
                key(element(relationship.target_id)),
                key(element(relationship.source_id)),
            )
        })
        .collect();
    let raci = parse(RACI);
    let matrix: BTreeMap<&str, BTreeSet<String>> = rows(&raci["capability_stage_matrix"], "rows")
        .iter()
        .map(|row| {
            let stages = strings(row, "stages");
            (
                text(row, "capability"),
                stages.iter().map(|stage| stage.to_lowercase()).collect(),
            )
        })
        .collect();
    let mut stored = BTreeMap::new();
    for capability in snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "capability")
    {
        let id = text(&capability.meta, "id");
        let streams = strings(&capability.meta, "value_streams");
        let stages: BTreeSet<String> = strings(&capability.meta, "stages").into_iter().collect();
        for stage in &stages {
            let stream = stream_of
                .get(stage)
                .unwrap_or_else(|| panic!("{stage} of {id} is no stage of a value stream"));
            assert!(
                streams.contains(stream),
                "{id} has {stage} but not {stream}"
            );
        }
        stored.insert(id, stages);
    }
    assert_eq!(stored.len(), 24);
    assert_eq!(stored, matrix);

    // Break it: a service that leaves the model leaves the catalogue.
    model.remove_element("bs-20").await;
    let broken = stored_catalogue(&model.snapshot().await);
    let missing: Vec<&String> = delivered.difference(&broken).collect();
    assert_eq!(missing, ["BS-20"]);
}

/// The three business artefact types of one tenant: `(key, kind, phase, plateau, mandatory)`.
async fn business_types(
    pg: &support::Pg,
    tenant: Uuid,
) -> Vec<(String, String, String, String, bool)> {
    sqlx::query_as(
        "SELECT key, artifact_kind, phase_code, plateau, mandatory FROM artifact_type
          WHERE tenant_id = $1
            AND key IN ('business_footprint', 'functional_decomposition', 'value_stream_stages')
          ORDER BY key",
    )
    .bind(tenant)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the business artefact types")
}

/// A tenant that exists when the migration runs gets the types from the migration, not from the
/// standard that the product seeds for a new tenant.
///
/// @verify=ARCHPK.35
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_migration_gives_an_existing_tenant_the_three_business_types() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    sqlx::query("DELETE FROM artifact_type WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("start without the standard");
    assert!(business_types(&pg, seeded.tenant_id).await.is_empty());

    let expected: Vec<_> = [
        "business_footprint",
        "functional_decomposition",
        "value_stream_stages",
    ]
    .iter()
    .map(|key| {
        let [kind, phase, plateau] = ["diagram", "b", "hld"].map(str::to_owned);
        ((*key).to_owned(), kind, phase, plateau, false)
    })
    .collect();
    // The second run must add nothing.
    for run in ["first", "second"] {
        sqlx::raw_sql(TYPES_MIGRATION)
            .execute(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("the {run} run of the migration: {error}"));
        assert_eq!(
            business_types(&pg, seeded.tenant_id).await,
            expected,
            "{run}"
        );
    }
}

// ── #3116: the adopted strategy artefacts ───────────────────────────────────────────────────

/// The strategy artefacts of one strategy set, recorded from the templates the product serves.
struct Strategy {
    /// Held so that the database outlives the server.
    _pg: support::Pg,
    running: support::Running,
    set_id: String,
}

impl Strategy {
    async fn new() -> Self {
        let pg = support::Pg::fresh().await;
        support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        let set = arch::created(
            &running,
            "strategy.set_create",
            json!({ "subject": "conveyor", "title": "Conveyor strategy" }),
            None,
        )
        .await;
        Self {
            _pg: pg,
            running,
            set_id: arch::id_of(&set),
        }
    }

    async fn write(&self, category: &str, body: &str, want: u16) -> Value {
        let (status, artefact) = arch::call(
            &self.running,
            "strategy.artefact_set",
            json!({
                "strategy_set_id": self.set_id,
                "category": category,
                "title": category,
                "body": body,
            }),
            None,
        )
        .await;
        assert_eq!(status, want, "{category}: {artefact}");
        artefact
    }

    /// The required sections that the product misses in the stored artefact.
    async fn missing(&self, artefact: &Value) -> Vec<String> {
        let preview = arch::ok(
            &self.running,
            "documents.preview",
            json!({ "id": artefact["document_id"] }),
            None,
        )
        .await;
        strings(&preview, "missing")
    }

    /// Record the delivered artefact of a category and return its stored body. Without its first
    /// required section the product must name that section.
    async fn record(&self, category: &str) -> String {
        let template = conveyor_domain::output_standard::template(category)
            .unwrap_or_else(|| panic!("the product has no {category} template"));
        let first = &template.required[0];
        let broken = template
            .skeleton
            .replacen(&format!("\n## {first}\n"), "\n", 1);
        let artefact = self.write(category, &broken, 201).await;
        assert_eq!(
            self.missing(&artefact).await,
            std::slice::from_ref(first),
            "{category}"
        );

        let artefact = self.write(category, &template.skeleton, 200).await;
        assert_eq!(
            self.missing(&artefact).await,
            Vec::<String>::new(),
            "{category}"
        );
        let read = arch::ok(
            &self.running,
            "strategy.artefact_get",
            json!({ "artefact_id": artefact["id"] }),
            None,
        )
        .await;
        assert_eq!(read["category"], category, "{read}");
        let body = text(&read, "body");
        assert_eq!(body, template.skeleton, "{category} reads back changed");
        body.to_owned()
    }
}

/// The cells of one column in the rows of a page section whose first cell starts with `prefix`.
fn column(heading: &str, prefix: &str, index: usize) -> Vec<&'static str> {
    let found: Vec<&str> = table(section(STRATEGY_PAGE, heading))
        .iter()
        .filter(|cells| cells[0].starts_with(prefix))
        .map(|cells| cells[index])
        .collect();
    assert!(!found.is_empty(), "no {prefix:?} row below {heading:?}");
    found
}

/// The numbered rows of a page section.
fn numbered(heading: &str, index: usize) -> Vec<&'static str> {
    table(section(STRATEGY_PAGE, heading))
        .iter()
        .filter(|cells| cells[0].parse::<u8>().is_ok())
        .map(|cells| cells[index])
        .collect()
}

/// A new artefact starts from the template of the product, in which every canvas block, SWOT field
/// and scorecard perspective is marked as not yet filled. `arch_business_content` records the
/// content that fills them.
///
/// @verify=ARCHPK.32
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_planning_artefacts_are_recorded_with_their_delivered_structure() {
    let strategy = Strategy::new().await;
    let horizons = column("### 2.1 Three-horizon planning", "`H", 1);
    assert_eq!(horizons.len(), 3, "{horizons:?}");

    let canvas = strategy.record("business-model-canvas").await;
    let planning = section(&canvas, "## Planning horizons");
    for horizon in &horizons {
        let (_, label) = horizon.split_once(" — ").expect("a horizon label");
        assert!(planning.contains(label), "the canvas has no {label:?}");
    }
    let blocks = numbered("### 1.2 The nine Canvas building blocks", 2);
    assert_eq!(blocks.len(), 9, "{blocks:?}");
    for block in blocks {
        let content = section(&canvas, &format!("## {block}\n"));
        assert!(
            content.trim_start().starts_with("GAP"),
            "{block}: {content}"
        );
    }

    let plan = strategy.record("three-horizon-planning").await;
    for horizon in horizons {
        let content = section(&plan, &format!("## {horizon}\n"));
        for cell in ["Shared strategy: GAP", "Department strategy: GAP"] {
            assert!(content.contains(cell), "{horizon}: {content}");
        }
    }

    let assessment = strategy.record("swot-balanced-scorecard").await;
    let mut slots = numbered("### 2.2 SWOT analysis artefact", 1);
    slots.extend(numbered("### 2.3 Balanced Scorecard artefact", 1));
    assert_eq!(slots.len(), 8, "{slots:?}");
    for slot in slots {
        let content = section(&assessment, &format!("## {slot}\n"));
        assert!(content.trim_start().starts_with("GAP"), "{slot}: {content}");
    }
}

/// @verify=ARCHPK.33
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_workshop_sequence_and_the_reference_artefact_are_recorded() {
    let strategy = Strategy::new().await;

    let sequence = strategy.record("strategic-workshop-sequence").await;
    for (stage, count) in [
        ("Inputs", 4),
        ("Workshop 1", 3),
        ("Workshop 2", 3),
        ("Workshop 3", 3),
    ] {
        let items = column("### 3.1 Workshop sequence", stage, 1)[0];
        let content = section(&sequence, &format!("## {stage}\n"));
        assert_eq!(items.split("; ").count(), count, "{stage}: {items}");
        for item in items.split("; ") {
            assert!(content.contains(item), "{stage} has no {item:?}: {content}");
        }
    }

    let continuum = strategy.record("enterprise-continuum").await;
    for level in [
        column("### 4.1 Enterprise Continuum", "Architecture Building", 0)[0],
        column("### 4.1 Enterprise Continuum", "Solution Building", 0)[0],
        column("### 4.1 Enterprise Continuum", "Deployed", 0)[0],
    ] {
        let content = section(&continuum, &format!("## {level}\n"));
        assert!(!content.trim().is_empty(), "{level} is empty");
    }
    let approaches = numbered("### 4.2 Three ArchiMate approaches", 1);
    assert_eq!(approaches.len(), 3, "{approaches:?}");
    let content = section(&continuum, "## ArchiMate approaches\n");
    for approach in approaches {
        assert!(content.contains(approach), "no {approach:?}: {content}");
    }
    let content = section(&continuum, "## Industry capability templates\n");
    for library in ["BIAN", "Business Architecture Guild"] {
        assert_eq!(
            column("### 4.3 Industry capability templates", library, 0),
            [library]
        );
        assert!(content.contains(library), "no {library}: {content}");
    }
}

// ── #3119: the edge pass ────────────────────────────────────────────────────────────────────

/// The resource codes of the capability model behind each resource of the strategy model
/// (`01-prior/02-strategy-motivation-analysis.md` §3.8).
const RESOURCE_CODES: [(&str, &[&str]); 11] = [
    ("res-01", &["R-A01", "R-A05"]),
    ("res-02", &["R-A02", "R-A03"]),
    ("res-03", &["R-T01"]),
    ("res-04", &["R-T02", "R-D10"]),
    ("res-05", &["R-T04", "R-T05", "R-T06"]),
    ("res-06", &["R-D11"]),
    ("res-07", &["R-E03", "R-T08"]),
    ("res-08", &["R-D01", "R-D02", "R-D07"]),
    ("res-09", &["R-D03", "R-D04", "R-D05", "R-D06"]),
    // The human seats R-H01 to R-H12.
    ("res-10", &["R-H"]),
    ("res-14", &["R-E01", "R-E02", "R-E05"]),
];

/// The resource and capability pairs that the capability model states, for capabilities that the
/// strategy model holds.
fn stated_pairs(stored: &BTreeMap<String, String>) -> BTreeSet<(String, String)> {
    let (_, matrix) = CAPABILITY_MODEL
        .split_once("## 4. Capability → resource realization matrix")
        .expect("the resource matrix");
    let matrix = matrix.split("\n## 5.").next().expect("the matrix section");
    let mut pairs = BTreeSet::new();
    for cells in table(matrix) {
        let capability = cells[0].trim_matches('*').to_lowercase();
        if !stored.contains_key(&capability) {
            continue;
        }
        for (resource, codes) in RESOURCE_CODES {
            if codes.iter().any(|code| cells[1].contains(code)) {
                pairs.insert((resource.to_owned(), capability.clone()));
            }
        }
    }
    pairs
}

fn assigned_pairs(snapshot: &ModelSnapshot) -> BTreeSet<(String, String)> {
    let key = |id: Uuid| {
        let element = snapshot.element(id).expect("a stored element");
        text(&element.meta, "key").to_owned()
    };
    snapshot
        .relationships
        .iter()
        .filter(|relationship| relationship.kind == "assignment")
        .map(|relationship| (key(relationship.source_id), key(relationship.target_id)))
        .collect()
}

/// The files a source text cites.
fn cited_files(source: &str) -> Vec<&str> {
    source
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | '(' | ')' | '`'))
        .filter(|word| word.ends_with(".md") || word.ends_with(".json"))
        .collect()
}

/// Every edge cites an existing file. Only the resource edges are compared with the pairs their
/// source states; for the other kinds the test does not read the cited passage.
///
/// @verify=ARCHPK.34
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_edge_pass_connects_stated_pairs_and_leaves_the_rest_disconnected() {
    let model = Stored::load(TARGET).await;
    let snapshot = model.snapshot().await;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let package = root.join("docs/conveyor-strategy-architecture-2026-12-19");
    for relationship in &snapshot.relationships {
        let source = text(&relationship.meta, "source");
        let files = cited_files(source);
        assert!(!files.is_empty(), "an edge without a source: {source:?}");
        for file in files {
            assert!(
                package.join(file).exists() || root.join(file).exists(),
                "an edge cites a file that does not exist: {source:?}"
            );
        }
    }

    let stated = stated_pairs(&model.elements);
    assert_eq!(stated.len(), 78, "{stated:?}");
    assert_eq!(assigned_pairs(&snapshot), stated);

    // No source states a pair for these, so the pass left them disconnected.
    let without_source: BTreeSet<String> = [
        "as-01", "as-02", "as-05", "as-06", "as-07", "dr-01", "dr-03", "dr-06", "dr-09", "dr-10",
        "res-11", "res-12", "res-13",
    ]
    .map(str::to_owned)
    .into();
    assert_eq!(model.isolated().await, without_source);

    // Break it: an invented pair is no longer what the source states, and the product no longer
    // reports the resource as disconnected.
    arch::created(
        &model.running,
        "model_relationships.create",
        json!({
            "model_id": model.model_id,
            "kind": "assignment",
            "source_id": model.elements["res-11"],
            "target_id": model.elements["c-01"],
        }),
        None,
    )
    .await;
    assert_ne!(assigned_pairs(&model.snapshot().await), stated);
    assert!(!model.isolated().await.contains("res-11"));
}
