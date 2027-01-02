//! A replaced row keeps its id, status, version and links in the public projection, and no text
//! (#4720).
//!
//! `crates/store/src/public_replaced.txt` names the tables and the fields. Every value here is
//! made up.

use std::collections::BTreeSet;

use crate::common;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const LIST: &str = include_str!("../src/public_replaced.txt");
/// The modules whose queries fill the projection.
const SOURCES: [&str; 5] = [
    include_str!("../src/snapshot.rs"),
    include_str!("../src/organisation.rs"),
    include_str!("../src/inference.rs"),
    include_str!("../src/work_package_spec.rs"),
    include_str!("../src/published_capability.rs"),
];
/// Stands in every text of an old row.
const OLD: &str = "a made-up old text";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    project: Uuid,
}

async fn fixture() -> Fixture {
    let db = common::TestDb::fresh().await;
    let tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('replaced', 'Replaced') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let mut f = Fixture {
        tenant: TenantId::from_uuid(tenant).expect("non-nil tenant"),
        project: Uuid::nil(),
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
    f.add(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state, retired_reason)
         VALUES ($1, $2, 7, 'retired', 'a made-up reason') RETURNING id",
        &[programme],
    )
    .await;
    f
}

/// An old row and the row that replaced it.
struct Versions {
    old: Uuid,
    new: Uuid,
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

    async fn run(&self, sql: &'static str, ids: &[Uuid]) {
        let mut query = sqlx::query(sql).bind(self.tenant.as_uuid());
        for id in ids {
            query = query.bind(*id);
        }
        query.execute(&self.db.super_pool).await.expect(sql);
    }

    async fn document(&self) -> Uuid {
        self.add(
            "INSERT INTO document (tenant_id, project_id, kind, title, body, publishable,
                                   published_at, status)
             VALUES ($1, $2, 'document', 'a made-up old text', 'a made-up old text', true, now(),
                     'active')
             RETURNING id",
            &[self.project],
        )
        .await
    }

    async fn contracts(&self) -> Versions {
        let sql = "INSERT INTO architecture_contract
                (tenant_id, project_id, kind, phase_code, title, body, status, approval_id,
                 approved_at, enacting_actions, terminal_reason, supersedes_id)
             SELECT $1, $2, 'delivery_contract', 'b', 'a made-up old text',
                    '{\"links\": {\"adr\": \"a made-up old text\"},
                      \"meta\": {\"note\": \"a made-up old text\"}}'::jsonb,
                    CASE WHEN $4 = $2 THEN 'superseded' ELSE 'live' END, $3, now(),
                    ARRAY['a made-up old text'], 'a made-up old text', NULLIF($4, $2)
             RETURNING id";
        let old = self
            .add(sql, &[self.project, self.approval().await, self.project])
            .await;
        let new = self
            .add(sql, &[self.project, self.approval().await, old])
            .await;
        self.run(
            "UPDATE architecture_contract SET superseded_by_id = $3
              WHERE tenant_id = $1 AND id = $2",
            &[old, new],
        )
        .await;
        Versions { old, new }
    }

    async fn approval(&self) -> Uuid {
        self.add(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'architecture_board', 'architecture_board', 'approved') RETURNING id",
            &[],
        )
        .await
    }

    /// Two versions of an artefact; each row has an entry and every field has a value.
    async fn artefacts(&self, document: Uuid, contract: Uuid) -> Versions {
        let kind = self
            .add(
                "INSERT INTO artifact_type (tenant_id, key, name, artifact_kind, phase_code, plateau)
                 VALUES ($1, 'example', 'Example', 'catalog', 'b', 'hld') RETURNING id",
                &[],
            )
            .await;
        let sql = "INSERT INTO architecture_artifact
                (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
                 status, artifact_version, change_initiative, purpose, stakeholders, scope,
                 document_id, contract_id, supersedes_id, meta)
             SELECT $1, $2, $3, 'b', 'hld', 'catalog', 'a made-up old text',
                    CASE WHEN $6 = $2 THEN 'superseded' ELSE 'approved' END,
                    CASE WHEN $6 = $2 THEN 1 ELSE 2 END, 'a made-up old text',
                    'a made-up old text', '[\"a made-up old text\"]'::jsonb, 'a made-up old text',
                    $4, $5, NULLIF($6, $2), '{\"note\": \"a made-up old text\"}'::jsonb
             RETURNING id";
        let old = self
            .add(sql, &[self.project, kind, document, contract, self.project])
            .await;
        let new = self
            .add(sql, &[self.project, kind, document, contract, old])
            .await;
        self.run(
            "UPDATE architecture_artifact SET superseded_by_id = $3
              WHERE tenant_id = $1 AND id = $2",
            &[old, new],
        )
        .await;
        for artefact in [old, new] {
            self.run(
                "INSERT INTO architecture_artifact_entry (tenant_id, artifact_id, axis_a, value)
                 VALUES ($1, $2, 'a made-up old text', '{\"note\": \"a made-up old text\"}')",
                &[artefact],
            )
            .await;
        }
        Versions { old, new }
    }

    async fn assets(&self) -> Versions {
        let sql = "INSERT INTO governed_asset
                (tenant_id, kind, key, title, body, status, project_id, phase_code, effort, reach,
                 impact, confidence, links, meta, supersedes_id)
             SELECT $1, 'adr', CASE WHEN $3 = $2 THEN 'ADR-OLD' ELSE 'ADR-NEW' END,
                    'a made-up old text', '', 'approved', $2, 'b', 1, 2, 3, 4,
                    '{\"note\": \"a made-up old text\"}'::jsonb,
                    '{\"note\": \"a made-up old text\"}'::jsonb, NULLIF($3, $2)
             RETURNING id";
        let old = self.add(sql, &[self.project, self.project]).await;
        let new = self.add(sql, &[self.project, old]).await;
        self.run(
            "UPDATE governed_asset SET status = 'superseded', superseded_by_id = $3
              WHERE tenant_id = $1 AND id = $2",
            &[old, new],
        )
        .await;
        Versions { old, new }
    }

    /// Two versions of one key with this statement; `$2` is a boolean-like marker: the nil id for
    /// the old version.
    async fn keyed(&self, sql: &'static str) -> Versions {
        Versions {
            old: self.add(sql, &[Uuid::nil()]).await,
            new: self.add(sql, &[Uuid::max()]).await,
        }
    }

    async fn procedures(&self) -> Versions {
        self.keyed(
            "INSERT INTO procedure (tenant_id, key, title, description, status, version,
                                    definition_of_ready, definition_of_done, acceptance_criteria,
                                    inspection, outputs)
             SELECT $1, 'example', 'a made-up old text', 'a made-up old text',
                    CASE WHEN old THEN 'retired' ELSE 'published' END,
                    CASE WHEN old THEN 1 ELSE 2 END, note, note, jsonb_build_array(note), note,
                    jsonb_build_array(note)
               FROM (SELECT $2 = '00000000-0000-0000-0000-000000000000'::uuid AS old,
                            '{\"note\": \"a made-up old text\"}'::jsonb AS note) v
             RETURNING id",
        )
        .await
    }

    /// Two versions of a process, each with a step that names `procedure`.
    async fn processes(&self, procedure: Uuid) -> Versions {
        let versions = self
            .keyed(
                "INSERT INTO process (tenant_id, key, title, description, status, version, outputs)
                 SELECT $1, 'example', 'a made-up old text', 'a made-up old text',
                        CASE WHEN old THEN 'retired' ELSE 'published' END,
                        CASE WHEN old THEN 1 ELSE 2 END, '[\"a made-up old text\"]'::jsonb
                   FROM (SELECT $2 = '00000000-0000-0000-0000-000000000000'::uuid AS old) v
                 RETURNING id",
            )
            .await;
        for process in [versions.old, versions.new] {
            self.run(
                "INSERT INTO process_step (tenant_id, process_id, position, action, input_template,
                                           procedure_id)
                 VALUES ($1, $2, 1, 'cards.get', '{\"note\": \"a made-up old text\"}', $3)",
                &[process, procedure],
            )
            .await;
        }
        versions
    }

    async fn prompts(&self) -> Versions {
        let versions = self
            .keyed(
                "INSERT INTO prompt (tenant_id, key, title, status, version)
                 SELECT $1, 'example', 'a made-up old text',
                        CASE WHEN old THEN 'retired' ELSE 'active' END,
                        CASE WHEN old THEN 1 ELSE 2 END
                   FROM (SELECT $2 = '00000000-0000-0000-0000-000000000000'::uuid AS old) v
                 RETURNING id",
            )
            .await;
        for prompt in [versions.old, versions.new] {
            self.run(
                "INSERT INTO prompt_section (tenant_id, prompt_id, position, source_kind, template)
                 VALUES ($1, $2, 1, 'system', 'a made-up old text')",
                &[prompt],
            )
            .await;
        }
        versions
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

    /// A stored row as the database writes it.
    async fn stored(&self, table: &str, id: Uuid) -> Value {
        let sql = format!("SELECT to_jsonb(t) FROM {table} t WHERE id = $1");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(&self.db.super_pool)
            .await
            .expect("the stored row")
    }
}

fn rows<'a>(data: &'a store::snapshot::SnapshotData, section: &str, list: &str) -> &'a [Value] {
    let section = match section {
        "architecture" => &data.architecture,
        "artefacts" => &data.artefacts,
        "config" => &data.config,
        other => panic!("no such section: {other}"),
    };
    section[list].as_array().expect("a list of rows")
}

fn row(rows: &[Value], id: Uuid) -> &Value {
    rows.iter()
        .find(|row| row["id"] == json!(id))
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// The words after `<kind> <table>` in the list of the rule.
fn listed(kind: &str, table: &str) -> Vec<&'static str> {
    LIST.lines()
        .filter_map(|line| line.strip_prefix(&format!("{kind} {table} ")))
        .flat_map(str::split_whitespace)
        .collect()
}

/// @verify=REPLACED.1
#[tokio::test]
async fn a_replaced_artefact_keeps_no_text() {
    let f = fixture().await;
    let contract = f.contracts().await.new;
    let (document, other) = (f.document().await, f.document().await);
    let artefact = f.artefacts(document, contract).await;
    f.run(
        "UPDATE architecture_artifact SET document_id = $3 WHERE tenant_id = $1 AND id = $2",
        &[artefact.new, other],
    )
    .await;
    let before = f.stored("architecture_artifact", artefact.old).await;

    let data = f.snapshot().await;
    let old = row(rows(&data, "architecture", "artifacts"), artefact.old);
    assert_eq!(
        *old,
        json!({
            "id": artefact.old, "status": "superseded", "version": before["version"],
            "artifact_version": 1, "project_id": f.project,
            "artifact_type_id": before["artifact_type_id"], "document_id": document,
            "contract_id": contract, "supersedes_id": null, "superseded_by_id": artefact.new,
        })
    );
    assert_eq!(
        f.stored("architecture_artifact", artefact.old).await,
        before
    );
    // The document that only the old version uses has no title and leads to the current one.
    let documents = rows(&data, "artefacts", "documents");
    let replaced = row(documents, document);
    assert_eq!(replaced["replaced"], true);
    assert_eq!(replaced["superseded_by_id"], json!(other));
    assert!(replaced.get("title").is_none(), "{replaced}");
    assert_eq!(row(documents, other)["title"], OLD);
    assert_eq!(data.report.without_text["architecture_artifact"], 1);
    assert_eq!(data.report.without_text["document"], 1);
}

/// @verify=REPLACED.2
#[tokio::test]
async fn a_replaced_contract_keeps_no_text() {
    let f = fixture().await;
    let contract = f.contracts().await;
    // The second one was replaced and names no successor.
    let alone = f
        .add(
            "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title, body,
                                                status, approval_id, terminal_reason)
             VALUES ($1, $2, 'statement_of_intent', 'b', 'a made-up old text',
                     '{\"note\": \"a made-up old text\"}', 'superseded', $3, 'a made-up old text')
             RETURNING id",
            &[f.project, f.approval().await],
        )
        .await;

    let data = f.snapshot().await;
    let contracts = rows(&data, "architecture", "contracts");
    for (id, successor) in [(contract.old, json!(contract.new)), (alone, Value::Null)] {
        let stored = f.stored("architecture_contract", id).await;
        assert_eq!(
            *row(contracts, id),
            json!({
                "id": id, "status": "superseded", "version": stored["version"],
                "project_id": f.project, "approval_id": stored["approval_id"],
                "supersedes_id": null, "superseded_by_id": successor,
            })
        );
        let approvals = data.work["approvals"].as_array().expect("approvals");
        assert!(
            approvals
                .iter()
                .any(|approval| approval["id"] == stored["approval_id"]),
            "the approval of a replaced contract stays in the pack"
        );
    }
    assert_eq!(data.report.without_text["architecture_contract"], 2);
}

/// @verify=REPLACED.3
#[tokio::test]
async fn a_replaced_governed_asset_keeps_no_text() {
    let f = fixture().await;
    let asset = f.assets().await;
    let stored = f.stored("governed_asset", asset.old).await;

    let data = f.snapshot().await;
    assert_eq!(
        *row(rows(&data, "artefacts", "governed_assets"), asset.old),
        json!({
            "id": asset.old, "status": "superseded", "version": stored["version"],
            "project_id": f.project, "supersedes_id": null, "superseded_by_id": asset.new,
        })
    );
}

/// @verify=REPLACED.4
#[tokio::test]
async fn a_retired_version_keeps_no_text() {
    let f = fixture().await;
    let procedure = f.procedures().await;
    let process = f.processes(procedure.old).await;
    let prompt = f.prompts().await;
    // A version that was retired without a new one leads nowhere.
    let alone = f
        .add(
            "INSERT INTO procedure (tenant_id, key, title, status)
             VALUES ($1, 'ended', 'a made-up old text', 'retired') RETURNING id",
            &[],
        )
        .await;

    let data = f.snapshot().await;
    for (list, versions) in [
        ("procedures", &procedure),
        ("processes", &process),
        ("prompts", &prompt),
    ] {
        assert_eq!(
            *row(rows(&data, "config", list), versions.old),
            json!({
                "id": versions.old, "status": "retired", "version": 1,
                "superseded_by_id": versions.new,
            }),
            "{list}"
        );
    }
    assert!(row(rows(&data, "config", "procedures"), alone)["superseded_by_id"].is_null());
    for (list, parent, versions) in [
        ("process_steps", "process_id", &process),
        ("prompt_sections", "prompt_id", &prompt),
    ] {
        let part = rows(&data, "config", list)
            .iter()
            .find(|part| part[parent] == json!(versions.old))
            .expect("the part of the old version");
        assert_eq!(
            *part,
            json!({"id": part["id"], parent: versions.old, "position": 1})
        );
    }
}

/// @verify=REPLACED.5
#[tokio::test]
async fn the_current_version_stays_complete() {
    let f = fixture().await;
    let contract = f.contracts().await;
    let artefact = f.artefacts(f.document().await, contract.new).await;
    let asset = f.assets().await;
    let procedure = f.procedures().await;
    let process = f.processes(procedure.old).await;
    let prompt = f.prompts().await;
    let archived = f
        .add(
            "INSERT INTO governed_asset (tenant_id, kind, key, title, status, project_id)
             VALUES ($1, 'adr', 'ADR-ENDED', 'Ended', 'archived', $2) RETURNING id",
            &[f.project],
        )
        .await;

    let data = f.snapshot().await;
    for (table, section, list, id) in [
        (
            "architecture_artifact",
            "architecture",
            "artifacts",
            artefact.new,
        ),
        (
            "architecture_contract",
            "architecture",
            "contracts",
            contract.new,
        ),
        ("governed_asset", "artefacts", "governed_assets", asset.new),
        ("governed_asset", "artefacts", "governed_assets", archived),
        ("procedure", "config", "procedures", procedure.new),
        ("process", "config", "processes", process.new),
        ("prompt", "config", "prompts", prompt.new),
    ] {
        let stored = f.stored(table, id).await;
        let public = row(rows(&data, section, list), id);
        for (field, value) in public.as_object().expect("a row") {
            if let Some(stored) = stored.get(field) {
                assert_eq!(value, stored, "{table}.{field}");
            }
        }
        assert!(public["title"].is_string(), "{public}");
    }
    let artefact = row(rows(&data, "architecture", "artifacts"), artefact.new);
    assert_eq!(artefact["entries"][0]["axis_a"], OLD);
    let contract = row(rows(&data, "architecture", "contracts"), contract.new);
    assert_eq!(contract["links"], json!({"adr": OLD}));
    for (list, parent, text) in [
        ("process_steps", process.new, "input_template"),
        ("prompt_sections", prompt.new, "template"),
    ] {
        let key = if list == "process_steps" {
            "process_id"
        } else {
            "prompt_id"
        };
        let part = rows(&data, "config", list)
            .iter()
            .find(|part| part[key] == json!(parent))
            .expect("the part of the current version");
        assert!(part[text].to_string().contains(OLD), "{part}");
    }
    let tranches = data.msp["tranches"].as_array().expect("tranches");
    assert!(
        tranches
            .iter()
            .any(|tranche| tranche["state"] == "retired" && tranche["name"].is_string()),
        "a retired tranche ended and was not replaced"
    );
}

/// @verify=REPLACED.8
#[tokio::test]
async fn withheld_text_changes_no_progress() {
    let f = fixture().await;
    let contract = f.contracts().await;
    f.artefacts(f.document().await, contract.new).await;
    f.run(
        "INSERT INTO adm_profile (tenant_id, key, name, phase_set, status, adopted_at,
                                  board_decision_id)
         VALUES ($1, 'example', 'Example', '[\"b\", \"c\"]', 'adopted', now(), $2)",
        &[f.approval().await],
    )
    .await;
    for sql in [
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, position, meta)
         VALUES ($1, $2, 'phase', 'Done', 'accepted', 1, '{\"phase_code\": \"b\"}')",
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, position, meta)
         VALUES ($1, $2, 'phase', 'Open', 'open', 2, '{\"phase_code\": \"c\"}')",
    ] {
        f.run(sql, &[f.project]).await;
    }
    f.run(
        "UPDATE project SET meta = '{\"adm_phase\": \"b\"}' WHERE tenant_id = $1 AND id = $2",
        &[f.project],
    )
    .await;
    let checks = |data: &store::snapshot::SnapshotData| {
        [
            "phase_progress",
            "board_problems",
            "principles_catalogs_missing_board_decision",
        ]
        .map(|key| data.architecture[key].clone())
    };

    let before = f.snapshot().await;
    assert!(
        before.architecture["phase_progress"]
            .as_array()
            .is_some_and(|projects| !projects.is_empty()),
        "the project has a phase progress"
    );
    // The same rows, now without any text in the database: the input of the progress and the
    // input that the projection leaves are the same to every reader.
    for sql in [
        "UPDATE architecture_artifact SET title = '-', purpose = '', scope = '', meta = '{}',
                stakeholders = '[]', change_initiative = ''
          WHERE tenant_id = $1 AND status = 'superseded'",
        "DELETE FROM architecture_artifact_entry e USING architecture_artifact a
          WHERE e.tenant_id = $1 AND a.id = e.artifact_id AND a.status = 'superseded'",
        "UPDATE architecture_contract SET title = '-', body = '{}', terminal_reason = NULL
          WHERE tenant_id = $1 AND status = 'superseded'",
    ] {
        f.run(sql, &[]).await;
    }
    let after = f.snapshot().await;
    assert_eq!(checks(&after), checks(&before));
    assert_eq!(after.work["progress"], before.work["progress"]);
}

/// The exported tables with a status for replaced rows or a pointer to a successor that the list
/// does not name.
async fn unclassified(f: &Fixture, sources: &[&str]) -> Vec<String> {
    let exported: BTreeSet<&str> = sources
        .iter()
        .flat_map(|source| {
            let words: Vec<&str> = source.split_whitespace().collect();
            words
                .windows(2)
                .filter(|pair| matches!(pair[0].trim_start_matches(['(', '"']), "FROM" | "JOIN"))
                .map(|pair| pair[1].trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
                .collect::<Vec<_>>()
        })
        .collect();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c
          WHERE c.relkind IN ('r', 'p') AND c.relnamespace = 'public'::regnamespace
            AND (EXISTS (SELECT 1 FROM pg_constraint k
                          WHERE k.conrelid = c.oid AND k.contype = 'c'
                            AND pg_get_constraintdef(k.oid)
                                ~ '''(superseded|replaced|retired|archived|withdrawn)''')
                 OR EXISTS (SELECT 1 FROM pg_attribute a
                             WHERE a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped
                               AND a.attname ~ '^(superseded|replaced)_by|^(retired|archived)_at$'))
          ORDER BY 1",
    )
    .fetch_all(&f.db.super_pool)
    .await
    .expect("read the schema");
    let is_listed = |table: &str| {
        LIST.lines().any(|line| {
            let mut words = line.split_whitespace();
            matches!(words.next(), Some("replaced" | "complete")) && words.next() == Some(table)
        })
    };
    tables
        .into_iter()
        .filter(|table| exported.contains(table.as_str()) && !is_listed(table))
        .collect()
}

/// @verify=REPLACED.9
#[tokio::test]
async fn every_table_with_replaced_rows_is_classified() {
    let f = fixture().await;
    assert_eq!(unclassified(&f, &SOURCES).await, Vec::<String>::new());
    // A new exported table with such a status, and one with a pointer only.
    for (sql, query) in [
        (
            "CREATE TABLE made_up_version (id uuid, status text CHECK (status IN ('live', 'superseded')))",
            "SELECT id FROM made_up_version WHERE",
        ),
        (
            "CREATE TABLE made_up_pointer (id uuid, superseded_by_id uuid)",
            "JOIN made_up_pointer ON",
        ),
    ] {
        sqlx::query(sql)
            .execute(&f.db.super_pool)
            .await
            .expect("create the table");
        assert!(unclassified(&f, &SOURCES).await.is_empty(), "not exported");
        assert_eq!(unclassified(&f, &[query]).await.len(), 1, "{query}");
    }

    // The list of text fields is what the exporter writes, minus what stays.
    let contract = f.contracts().await;
    f.artefacts(f.document().await, contract.new).await;
    f.assets().await;
    f.processes(f.procedures().await.new).await;
    f.prompts().await;
    let data = f.snapshot().await;
    let mut seen = 0;
    for line in LIST.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [
            kind @ ("replaced" | "follows" | "page"),
            table,
            section,
            list,
            ..,
        ] = words[..]
        else {
            continue;
        };
        // What the rule adds to a row and the exporter does not.
        let added: &[&str] = match (kind, section) {
            ("page", _) => &["replaced", "superseded_by_id"],
            ("replaced", "config") => &["superseded_by_id"],
            _ => &[],
        };
        let (keep, text) = (listed("keep", table), listed("text", table));
        let fields: BTreeSet<&str> = keep
            .iter()
            .chain(&text)
            .copied()
            .filter(|field| !added.contains(field))
            .collect();
        let widest = rows(&data, section, list)
            .iter()
            .max_by_key(|row| row.as_object().map_or(0, serde_json::Map::len))
            .unwrap_or_else(|| panic!("no row of {table}"));
        let public: BTreeSet<&str> = widest
            .as_object()
            .expect("a row")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(public, fields, "{table}");
        assert!(!text.iter().any(|field| keep.contains(field)), "{table}");
        seen += 1;
    }
    assert_eq!(seen, 9, "every table of the list is compared");
}
