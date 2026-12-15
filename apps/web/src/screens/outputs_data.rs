//! The output register's data layer.
//!
//! One [`OutputRow`] per programme output, composed from the reads the action registry already
//! exposes: `documents.list`, `models.list`, `architecture.artifacts_list` and `wbs.list`. The
//! UI adds no action (§10.5.2) and renders no fixture row (§10.5.3). The three document/model/
//! artefact reads accept an absent `project_id` and return the tenant, so the register is three
//! tenant-wide streams joined client-side to the programme through `project.programme_id`; only
//! the BDD work packages need one `wbs.list` per project, bounded by [`MAX_WBS_PROJECTS`].

use std::collections::HashMap;

use futures_util::future::join_all;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions};
use crate::models::{ProgrammeOut, ProjectOut};
use crate::screens::v2::load_projects;

/// The most pages one stream follows before it reports a truncation.
pub const MAX_PAGES: usize = 5;
/// The most rows one stream keeps before it reports a truncation.
pub const MAX_ROWS: usize = 1000;
/// The most projects whose WBS the register reads in one pass.
pub const MAX_WBS_PROJECTS: usize = 30;

// ── kinds and states ─────────────────────────────────────────────────────────────────────────

/// The six output families the register lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OutputKind {
    Document,
    Archimate,
    Uml,
    Bpmn,
    Bdd,
    Adm,
}

impl OutputKind {
    /// Every family, in the register's column order.
    pub const ALL: [OutputKind; 6] = [
        Self::Document,
        Self::Archimate,
        Self::Uml,
        Self::Bpmn,
        Self::Bdd,
        Self::Adm,
    ];

    /// The stable query-string key (`?type=uml`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Archimate => "archimate",
            Self::Uml => "uml",
            Self::Bpmn => "bpmn",
            Self::Bdd => "bdd",
            Self::Adm => "adm",
        }
    }

    /// The column/header label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Document => "Documents",
            Self::Archimate => "ArchiMate",
            Self::Uml => "UML",
            Self::Bpmn => "BPMN",
            Self::Bdd => "Work packages (BDD)",
            Self::Adm => "ADM artefacts",
        }
    }

    /// The singular noun a row's type badge carries.
    pub fn short(self) -> &'static str {
        match self {
            Self::Document => "Document",
            Self::Archimate => "ArchiMate",
            Self::Uml => "UML",
            Self::Bpmn => "BPMN",
            Self::Bdd => "BDD spec",
            Self::Adm => "ADM",
        }
    }

    /// The badge tone class (`.badge.<tone>` under `[data-ds="studio"]`).
    pub fn tone(self) -> &'static str {
        match self {
            Self::Document => "",
            Self::Archimate => "purple",
            Self::Uml => "orange",
            Self::Bpmn => "green",
            Self::Bdd => "amber",
            Self::Adm => "",
        }
    }

    /// Parse a query-string key; an unknown value is `None`, never a silent default.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

// ── scope ───────────────────────────────────────────────────────────────────────────────────

/// A named row in a picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdName {
    pub id: String,
    pub name: String,
}

/// The scope the register is narrowed to. An absent member is the wider scope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub programme: Option<IdName>,
    pub project: Option<IdName>,
    pub work_package: Option<IdName>,
}

impl Scope {}

// ── rows ────────────────────────────────────────────────────────────────────────────────────

/// One row of the register.
#[derive(Clone, Debug)]
pub struct OutputRow {
    pub id: String,
    pub kind: OutputKind,
    pub title: String,
    /// The family-specific second line: category, language/version, phase·plateau.
    pub detail: String,
    /// The document-output category, when the row is a document.
    pub category: Option<String>,
    /// The server's own state word for the row.
    pub state: String,
    /// Whether the row is open work (unpublished, unapproved or an open node).
    pub open: bool,
    pub version: Option<i64>,
    pub owner: Option<String>,
    pub updated_at: Option<String>,
    pub project_id: Option<String>,
    pub card_id: Option<String>,
    /// Lowercased title + detail, for the client-side search.
    pub search: String,
}

impl OutputRow {
    /// The state the register filters on: `open` or `published` for the coarse facet, while the
    /// row keeps the server's own word in [`Self::state`].
    pub fn bucket(&self) -> &'static str {
        if self.open { "open" } else { "published" }
    }
}

/// Where one source's read stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceState {
    Loaded,
    Absent,
    Failed,
}

/// One read's outcome, rendered above the register so a partial page is honest.
#[derive(Clone, Debug)]
pub struct SourceStatus {
    pub label: &'static str,
    pub action: &'static str,
    pub state: SourceState,
    pub detail: String,
    pub rows: usize,
}

impl SourceStatus {
    fn absent(label: &'static str, action: &'static str) -> Self {
        Self {
            label,
            action,
            state: SourceState::Absent,
            detail: format!("{action} is not in this role's manifest"),
            rows: 0,
        }
    }

    fn failed(label: &'static str, action: &'static str, error: &ApiError) -> Self {
        Self {
            label,
            action,
            state: SourceState::Failed,
            detail: error.to_string(),
            rows: 0,
        }
    }

    fn loaded(label: &'static str, action: &'static str, rows: usize) -> Self {
        Self {
            label,
            action,
            state: SourceState::Loaded,
            detail: format!("{rows} row(s)"),
            rows,
        }
    }
}

/// Which reads the caller's manifest carries.
#[derive(Clone, Copy, Debug, Default)]
pub struct Caps {
    pub programmes: bool,
    pub documents: bool,
    pub models: bool,
    pub artifacts: bool,
    pub profile: bool,
    pub wbs: bool,
}

/// The loaded register.
#[derive(Clone, Debug, Default)]
pub struct Register {
    pub rows: Vec<OutputRow>,
    /// Every row this load produced before the scope filter. The hierarchy's counts are
    /// tenant-true even when the table is scoped to one programme or project, so the two views
    /// read one load rather than issuing a second.
    pub all_rows: Vec<OutputRow>,
    pub projects: Vec<ProjectOut>,
    pub programmes: Vec<ProgrammeOut>,
    pub sources: Vec<SourceStatus>,
    /// The sources that hit [`MAX_PAGES`]/[`MAX_ROWS`]; the table says so.
    pub truncated: Vec<&'static str>,
    /// The projects whose WBS was read (the BDD family's source).
    pub wbs_loaded: Vec<String>,
    /// Projects in scope whose WBS was not read because of [`MAX_WBS_PROJECTS`].
    pub wbs_skipped: usize,
}

// ── loading ─────────────────────────────────────────────────────────────────────────────────

/// Raw pages from one list action, following `next_cursor` to the cap.
async fn pages(
    client: &Client,
    action: &str,
    input: Value,
) -> Result<(Vec<Value>, bool), ApiError> {
    let mut rows = Vec::new();
    let mut cursor: Option<String> = None;
    let mut truncated = false;
    let mut body = input;
    for page in 0..MAX_PAGES {
        match cursor.as_deref() {
            Some(cursor) if !cursor.is_empty() => {
                body["cursor"] = json!(cursor);
            }
            _ => {
                if let Some(object) = body.as_object_mut() {
                    object.remove("cursor");
                }
            }
        }
        let invocation = client
            .invoke(action, body.clone(), InvokeOptions::default())
            .await?;
        let value = invocation.output;
        let items = value
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        rows.extend(items);
        cursor = value
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if cursor.as_deref().map(str::is_empty).unwrap_or(true) {
            break;
        }
        if page + 1 == MAX_PAGES || rows.len() >= MAX_ROWS {
            truncated = true;
            break;
        }
    }
    Ok((rows, truncated))
}

fn text(row: &Value, key: &str) -> Option<String> {
    row.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn flag(row: &Value, key: &str) -> bool {
    row.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn integer(row: &Value, key: &str) -> Option<i64> {
    row.get(key).and_then(Value::as_i64)
}

fn search_of(title: &str, detail: &str, category: Option<&str>) -> String {
    let mut text = format!("{title} {detail}");
    if let Some(category) = category {
        text.push(' ');
        text.push_str(category);
    }
    text.to_lowercase()
}

fn document_rows(rows: &[Value]) -> Vec<OutputRow> {
    rows.iter()
        .filter(|row| text(row, "kind").as_deref() != Some("attachment"))
        .filter_map(|row| {
            let id = text(row, "id")?;
            let title = text(row, "title").unwrap_or_else(|| id.clone());
            let category = text(row, "category");
            let publishable = flag(row, "publishable");
            let requested = text(row, "publish_requested_at").is_some();
            let status = text(row, "status").unwrap_or_default();
            let state = if publishable {
                "published".to_owned()
            } else if requested {
                "review requested".to_owned()
            } else if status == "rejected" || status == "failed" {
                status.clone()
            } else {
                "draft".to_owned()
            };
            let detail = category
                .clone()
                .unwrap_or_else(|| text(row, "kind").unwrap_or_else(|| "document".to_owned()));
            Some(OutputRow {
                id,
                kind: OutputKind::Document,
                title: title.clone(),
                detail: detail.clone(),
                category: category.clone(),
                state,
                open: !publishable,
                version: integer(row, "version"),
                owner: text(row, "updated_by_name").or_else(|| text(row, "created_by_name")),
                updated_at: text(row, "updated_at"),
                project_id: text(row, "project_id"),
                card_id: text(row, "card_id"),
                search: search_of(&title, &detail, category.as_deref()),
            })
        })
        .collect()
}

fn model_rows(rows: &[Value]) -> Vec<OutputRow> {
    rows.iter()
        .filter_map(|row| {
            let id = text(row, "id")?;
            let language = text(row, "language")?;
            let kind = match language.as_str() {
                "archimate" => OutputKind::Archimate,
                "uml" => OutputKind::Uml,
                "bpmn" => OutputKind::Bpmn,
                _ => return None,
            };
            let title = text(row, "title").unwrap_or_else(|| id.clone());
            let version = text(row, "language_version").unwrap_or_default();
            let published = text(row, "published_revision_id").is_some();
            let detail = format!("{language} {version}");
            Some(OutputRow {
                id,
                kind,
                title: title.clone(),
                detail: detail.clone(),
                category: None,
                state: if published { "published" } else { "draft" }.to_owned(),
                open: !published,
                version: integer(row, "version"),
                owner: None,
                updated_at: text(row, "updated_at"),
                project_id: text(row, "project_id"),
                card_id: None,
                search: search_of(&title, &detail, None),
            })
        })
        .collect()
}

fn artifact_rows(rows: &[Value], types: &HashMap<String, String>) -> Vec<OutputRow> {
    rows.iter()
        .filter_map(|row| {
            let id = text(row, "id")?;
            let title = text(row, "title").unwrap_or_else(|| id.clone());
            let kind = text(row, "artifact_kind").unwrap_or_default();
            let type_name = text(row, "artifact_type_id")
                .and_then(|type_id| types.get(&type_id).cloned())
                .unwrap_or_else(|| kind.clone());
            let phase = text(row, "phase_code").unwrap_or_default();
            let plateau = text(row, "plateau").unwrap_or_default();
            let detail = if phase.is_empty() {
                type_name.clone()
            } else {
                format!("{type_name} · {phase}/{plateau}")
            };
            let status = text(row, "status").unwrap_or_default();
            let open = matches!(status.as_str(), "draft" | "in_review");
            Some(OutputRow {
                id,
                kind: OutputKind::Adm,
                title: title.clone(),
                detail: detail.clone(),
                category: None,
                state: status.replace('_', " "),
                open,
                version: integer(row, "artifact_version"),
                owner: None,
                updated_at: text(row, "reviewed_at"),
                project_id: text(row, "project_id"),
                card_id: None,
                search: search_of(&title, &detail, None),
            })
        })
        .collect()
}

#[derive(Clone, Debug, Default, Deserialize)]
struct WbsRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    card_id: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

fn bdd_rows(project_id: &str, rows: &[Value]) -> Vec<OutputRow> {
    rows.iter()
        .filter(|row| row.get("kind").and_then(Value::as_str) == Some("work_package"))
        .filter_map(|row| {
            let node: WbsRow = serde_json::from_value(row.clone()).ok()?;
            if node.id.is_empty() {
                return None;
            }
            let card = node.card_id.clone()?;
            let title = if node.title.is_empty() {
                node.id.clone()
            } else {
                node.title.clone()
            };
            let status = if node.status.is_empty() {
                "open".to_owned()
            } else {
                node.status.clone()
            };
            Some(OutputRow {
                id: node.id,
                kind: OutputKind::Bdd,
                title: title.clone(),
                detail: format!("work package · card {}", short(&card)),
                category: Some("work-package-spec".to_owned()),
                state: status.clone(),
                open: status == "open",
                version: None,
                owner: None,
                updated_at: node.updated_at,
                project_id: Some(project_id.to_owned()),
                card_id: Some(card),
                search: search_of(&title, "work package bdd", Some("work-package-spec")),
            })
        })
        .collect()
}

fn short(value: &str) -> String {
    value.chars().take(8).collect()
}

/// The ADM artefact type catalogue, `id → name`, from `architecture.profile_get`.
fn type_catalogue(profile: &Value) -> HashMap<String, String> {
    profile
        .get("standard")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        row.get("id").and_then(Value::as_str)?.to_owned(),
                        row.get("name").and_then(Value::as_str)?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Load every source the caller may read, scoped by `scope`.
///
/// `include_wbs` reads each in-scope project's WBS (bounded by [`MAX_WBS_PROJECTS`]) so the BDD
/// family and the matrix's BDD column are real. A read the manifest denies is recorded as
/// [`SourceState::Absent`]; a read that fails is recorded with its error and the other sources
/// still render.
pub async fn load_register(
    client: &Client,
    caps: &Caps,
    scope: &Scope,
    include_wbs: bool,
) -> Result<Register, ApiError> {
    let projects = load_projects(client).await?;
    let mut register = Register {
        projects,
        ..Register::default()
    };

    if caps.programmes {
        let programmes = client.invoke(
            "programmes.list",
            json!({ "limit": 200 }),
            InvokeOptions::default(),
        );
        if let Ok(invocation) = programmes.await
            && let Ok(page) =
                serde_json::from_value::<crate::api::Page<ProgrammeOut>>(invocation.output)
        {
            register.programmes = page.items;
        }
    }

    // The three tenant-wide streams, concurrent.
    let mut jobs: Vec<(&'static str, &'static str, Option<Value>)> = Vec::new();
    jobs.push((
        "Documents",
        "documents.list",
        caps.documents.then(|| json!({ "limit": 200 })),
    ));
    jobs.push((
        "Models",
        "models.list",
        caps.models.then(|| json!({ "limit": 200 })),
    ));
    jobs.push((
        "ADM artefacts",
        "architecture.artifacts_list",
        caps.artifacts.then(|| json!({})),
    ));

    let reads = jobs.iter().map(|(label, action, input)| {
        let client = client.clone();
        let label = *label;
        let action = *action;
        let input = input.clone();
        async move {
            match input {
                None => (label, action, None, None),
                Some(input) => match pages(&client, action, input).await {
                    Ok((rows, truncated)) => (label, action, Some((rows, truncated)), None),
                    Err(error) => (label, action, None, Some(error)),
                },
            }
        }
    });
    let outcomes = join_all(reads).await;

    let mut documents = Vec::new();
    let mut models = Vec::new();
    let mut artifacts = Vec::new();
    for (label, action, data, error) in outcomes {
        match data {
            Some((rows, truncated)) => {
                if truncated {
                    register.truncated.push(label);
                }
                let count = rows.len();
                match action {
                    "documents.list" => documents = rows,
                    "models.list" => models = rows,
                    "architecture.artifacts_list" => artifacts = rows,
                    _ => {}
                }
                register
                    .sources
                    .push(SourceStatus::loaded(label, action, count));
            }
            None => match error {
                Some(error) => register
                    .sources
                    .push(SourceStatus::failed(label, action, &error)),
                None => register.sources.push(SourceStatus::absent(label, action)),
            },
        }
    }

    let mut types = HashMap::new();
    if caps.profile
        && let Ok(invocation) = client
            .invoke(
                "architecture.profile_get",
                json!({}),
                InvokeOptions::default(),
            )
            .await
    {
        types = type_catalogue(&invocation.output);
    }

    let mut rows = Vec::new();
    rows.extend(document_rows(&documents));
    rows.extend(model_rows(&models));
    rows.extend(artifact_rows(&artifacts, &types));

    // The scope's project ids, before the WBS read, so only in-scope projects are asked.
    let in_scope: Vec<String> = register
        .projects
        .iter()
        .filter(|project| in_scope(project, scope))
        .map(|project| project.id.clone())
        .collect();

    if include_wbs && caps.wbs {
        let selected = in_scope.len().min(MAX_WBS_PROJECTS);
        register.wbs_skipped = in_scope.len().saturating_sub(selected);
        let reads = in_scope[..selected].iter().map(|project_id| {
            let client = client.clone();
            let project_id = project_id.clone();
            async move {
                let result = client
                    .invoke(
                        "wbs.list",
                        json!({ "project_id": project_id }),
                        InvokeOptions::default(),
                    )
                    .await;
                (project_id, result)
            }
        });
        let outcomes = join_all(reads).await;
        let mut failed = 0;
        for (project_id, result) in outcomes {
            match result {
                Ok(invocation) => {
                    let nodes = invocation
                        .output
                        .get("items")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    register.wbs_loaded.push(project_id.clone());
                    rows.extend(bdd_rows(&project_id, &nodes));
                }
                Err(_) => failed += 1,
            }
        }
        let detail = if register.wbs_skipped > 0 {
            format!(
                "{} project(s) read; {} beyond the {MAX_WBS_PROJECTS}-project bound",
                register.wbs_loaded.len(),
                register.wbs_skipped
            )
        } else if failed > 0 {
            format!(
                "{} project(s) read; {failed} refused",
                register.wbs_loaded.len()
            )
        } else {
            format!("{} project(s) read", register.wbs_loaded.len())
        };
        register.sources.push(SourceStatus {
            label: "Work packages",
            action: "wbs.list",
            state: if register.wbs_loaded.is_empty() && failed > 0 {
                SourceState::Failed
            } else {
                SourceState::Loaded
            },
            detail,
            rows: register.wbs_loaded.len(),
        });
    } else if !caps.wbs {
        register
            .sources
            .push(SourceStatus::absent("Work packages", "wbs.list"));
    }

    // Every row the load produced, before the scope filter: the hierarchy counts from this, so a
    // scoped table never zeroes the rest of the tenant.
    register.all_rows = rows.clone();
    // Rows are scoped after the join so a programme read needs no per-project fetch.
    rows.retain(|row| row_in_scope(row, &register.projects, scope));
    rows.sort_by(|a, b| {
        b.updated_at
            .as_deref()
            .unwrap_or("")
            .cmp(a.updated_at.as_deref().unwrap_or(""))
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.title.cmp(&b.title))
    });
    register.rows = rows;
    Ok(register)
}

fn in_scope(project: &ProjectOut, scope: &Scope) -> bool {
    if let Some(programme) = &scope.programme
        && project.programme_id.as_deref() != Some(programme.id.as_str())
    {
        return false;
    }
    if let Some(project_scope) = &scope.project
        && project.id != project_scope.id
    {
        return false;
    }
    true
}

fn row_in_scope(row: &OutputRow, projects: &[ProjectOut], scope: &Scope) -> bool {
    if let Some(wp) = &scope.work_package {
        // A work package's own outputs are the documents attached to its card and its spec;
        // models and ADM artefacts are project-level and stay in the project view.
        return row.card_id.as_deref() == Some(wp.id.as_str());
    }
    let Some(project_id) = row.project_id.as_deref() else {
        // A tenant-level row belongs to the widest scope only.
        return scope.programme.is_none() && scope.project.is_none();
    };
    let Some(project) = projects.iter().find(|project| project.id == project_id) else {
        return scope.programme.is_none() && scope.project.is_none();
    };
    in_scope(project, scope)
}

// ── derived views ───────────────────────────────────────────────────────────────────────────

/// One matrix cell: the loaded total and how many are open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub total: usize,
    pub open: usize,
}

/// The project × kind matrix the Matrix tab renders.
pub fn matrix(rows: &[OutputRow]) -> HashMap<(String, OutputKind), Cell> {
    let mut cells: HashMap<(String, OutputKind), Cell> = HashMap::new();
    for row in rows {
        let Some(project_id) = row.project_id.as_deref() else {
            continue;
        };
        let cell = cells.entry((project_id.to_owned(), row.kind)).or_default();
        cell.total += 1;
        if row.open {
            cell.open += 1;
        }
    }
    cells
}

/// How an expected output stands in one project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverageState {
    Published,
    Private,
    Missing,
}

impl CoverageState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Published => "published",
            Self::Private => "present, private",
            Self::Missing => "missing",
        }
    }

    pub fn tone(self) -> &'static str {
        match self {
            Self::Published => "green",
            Self::Private => "amber",
            Self::Missing => "red",
        }
    }
}

/// One expected category's standing.
#[derive(Clone, Debug)]
pub struct CoverageRow {
    pub category: String,
    pub state: CoverageState,
    pub titles: Vec<String>,
}

/// The categories a project's own meta records as due now and at closure.
pub fn expected_categories(project: &ProjectOut) -> Vec<String> {
    let mut categories: Vec<String> = Vec::new();
    for key in ["expected_outputs", "closure_outputs"] {
        if let Some(values) = project.meta.get(key).and_then(Value::as_array) {
            for value in values {
                if let Some(category) = value.as_str()
                    && !category.is_empty()
                    && !categories.iter().any(|seen| seen.as_str() == category)
                {
                    categories.push(category.to_owned());
                }
            }
        }
    }
    categories
}

/// Expected vs present for one project, from the project's own documents.
pub fn coverage(project: &ProjectOut, rows: &[OutputRow]) -> Vec<CoverageRow> {
    expected_categories(project)
        .into_iter()
        .map(|category| {
            let documents: Vec<&OutputRow> = rows
                .iter()
                .filter(|row| {
                    row.kind == OutputKind::Document
                        && row.project_id.as_deref() == Some(project.id.as_str())
                        && row.category.as_deref() == Some(category.as_str())
                })
                .collect();
            let published = documents.iter().any(|row| row.state == "published");
            let state = if published {
                CoverageState::Published
            } else if documents.is_empty() {
                CoverageState::Missing
            } else {
                CoverageState::Private
            };
            CoverageRow {
                category,
                state,
                titles: documents.iter().map(|row| row.title.clone()).collect(),
            }
        })
        .collect()
}

/// One project's expected/present/published/missing counts, for the programme coverage view.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoverageCount {
    pub expected: usize,
    pub present: usize,
    pub published: usize,
    pub missing: usize,
}

// ── the scope hierarchy ──────────────────────────────────────────────────────────────────────

/// The counts one scope node carries: every output under it, how many are open, and how many
/// expected categories the projects under it have not produced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScopeCounts {
    pub total: usize,
    pub open: usize,
    pub missing: usize,
}

impl ScopeCounts {
    fn sum(children: &[TreeNode]) -> Self {
        let mut counts = Self::default();
        for child in children {
            counts.total += child.counts.total;
            counts.open += child.counts.open;
            counts.missing += child.counts.missing;
        }
        counts
    }
}

/// What one node in the hierarchy is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeNodeKind {
    Tenant,
    Programme,
    Project,
    WorkPackage,
    /// Projects with no programme, or with one this view does not know.
    Unassigned,
}

impl TreeNodeKind {
    /// The stable attribute value the tree renders (`data-kind`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::Programme => "programme",
            Self::Project => "project",
            Self::WorkPackage => "work-package",
            Self::Unassigned => "unassigned",
        }
    }
}

/// One node in the output hierarchy. The root is the tenant; its children are the programmes,
/// their projects and each project's loaded work packages.
#[derive(Clone, Debug)]
pub struct TreeNode {
    /// The stable key the tree expands on (`programme:<id>`, `project:<id>`, `wp:<card>`).
    pub key: String,
    pub kind: TreeNodeKind,
    pub label: String,
    /// A second line: the project key/status, or the short card id on a work package.
    pub sub: String,
    pub counts: ScopeCounts,
    /// Whether this project's WBS was read in this view. A project read without its WBS renders
    /// no work-package child and says so; it never renders an invented zero.
    pub wbs_loaded: bool,
    /// The facets selecting this node sets. A work package carries its ancestors so one click
    /// writes the complete path.
    pub programme_id: Option<String>,
    pub project_id: Option<String>,
    pub wp_id: Option<String>,
    pub children: Vec<TreeNode>,
}

/// Build the hierarchy from one register load. `rows` is the tenant-true set (the view passes
/// its union of loaded rows, so a work package read earlier keeps its children). Nothing here
/// issues a read: every count is a roll-up of rows the register already holds.
pub fn tree(register: &Register, rows: &[OutputRow]) -> TreeNode {
    let known = |id: &str| {
        register
            .programmes
            .iter()
            .any(|programme| programme.id == id)
    };
    let mut programmes: Vec<&ProgrammeOut> = register.programmes.iter().collect();
    programmes.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut children: Vec<TreeNode> = programmes
        .into_iter()
        .map(|programme| {
            let projects: Vec<TreeNode> = register
                .projects
                .iter()
                .filter(|project| project.programme_id.as_deref() == Some(programme.id.as_str()))
                .map(|project| project_node(register, rows, project))
                .collect();
            TreeNode {
                key: format!("programme:{}", programme.id),
                kind: TreeNodeKind::Programme,
                label: programme.name.clone(),
                sub: programme.status.clone(),
                counts: ScopeCounts::sum(&projects),
                wbs_loaded: true,
                programme_id: Some(programme.id.clone()),
                project_id: None,
                wp_id: None,
                children: projects,
            }
        })
        .collect();

    // Projects with no programme — or one this view cannot see — stay reachable under their own
    // node rather than disappearing from the hierarchy.
    let mut orphans: Vec<TreeNode> = register
        .projects
        .iter()
        .filter(|project| match project.programme_id.as_deref() {
            None => true,
            Some(id) => !known(id),
        })
        .map(|project| project_node(register, rows, project))
        .collect();
    if !orphans.is_empty() {
        orphans.sort_by(|left, right| left.label.cmp(&right.label));
        children.push(TreeNode {
            key: "unassigned".to_owned(),
            kind: TreeNodeKind::Unassigned,
            label: "Unassigned projects".to_owned(),
            sub: String::new(),
            counts: ScopeCounts::sum(&orphans),
            wbs_loaded: true,
            programme_id: None,
            project_id: None,
            wp_id: None,
            children: orphans,
        });
    }

    let missing = coverage_counts(&register.projects, rows)
        .into_iter()
        .map(|(_, count)| count.missing)
        .sum();
    TreeNode {
        key: "tenant".to_owned(),
        kind: TreeNodeKind::Tenant,
        label: "All outputs".to_owned(),
        sub: format!("{} project(s)", register.projects.len()),
        counts: ScopeCounts {
            total: rows.len(),
            open: rows.iter().filter(|row| row.open).count(),
            missing,
        },
        wbs_loaded: true,
        programme_id: None,
        project_id: None,
        wp_id: None,
        children,
    }
}

fn project_node(register: &Register, rows: &[OutputRow], project: &ProjectOut) -> TreeNode {
    let own: Vec<&OutputRow> = rows
        .iter()
        .filter(|row| row.project_id.as_deref() == Some(project.id.as_str()))
        .collect();
    let missing = coverage(project, rows)
        .iter()
        .filter(|row| row.state == CoverageState::Missing)
        .count();
    let wbs_loaded = register
        .wbs_loaded
        .iter()
        .any(|project_id| project_id == &project.id);
    let children = if wbs_loaded {
        work_package_nodes(project, rows)
    } else {
        Vec::new()
    };
    TreeNode {
        key: format!("project:{}", project.id),
        kind: TreeNodeKind::Project,
        label: format!("{} · {}", project.key, project.name),
        sub: project.status.clone(),
        counts: ScopeCounts {
            total: own.len(),
            open: own.iter().filter(|row| row.open).count(),
            missing,
        },
        wbs_loaded,
        programme_id: project.programme_id.clone(),
        project_id: Some(project.id.clone()),
        wp_id: None,
        children,
    }
}

/// One node per work package whose spec row the register holds; its own documents are the rows
/// carrying the same card id.
fn work_package_nodes(project: &ProjectOut, rows: &[OutputRow]) -> Vec<TreeNode> {
    let mut nodes: Vec<TreeNode> = Vec::new();
    for row in rows.iter().filter(|row| {
        row.kind == OutputKind::Bdd && row.project_id.as_deref() == Some(project.id.as_str())
    }) {
        let Some(card) = row.card_id.as_deref() else {
            continue;
        };
        let key = format!("wp:{card}");
        if nodes.iter().any(|node| node.key == key) {
            continue;
        }
        let own: Vec<&OutputRow> = rows
            .iter()
            .filter(|row| row.card_id.as_deref() == Some(card))
            .collect();
        nodes.push(TreeNode {
            key,
            kind: TreeNodeKind::WorkPackage,
            label: row.title.clone(),
            sub: format!("card {}", short(card)),
            counts: ScopeCounts {
                total: own.len(),
                open: own.iter().filter(|row| row.open).count(),
                missing: 0,
            },
            wbs_loaded: true,
            programme_id: project.programme_id.clone(),
            project_id: Some(project.id.clone()),
            wp_id: Some(card.to_owned()),
            children: Vec::new(),
        });
    }
    nodes.sort_by(|left, right| left.label.cmp(&right.label));
    nodes
}

/// The coverage counts for every project with a recorded expected set.
pub fn coverage_counts(
    projects: &[ProjectOut],
    rows: &[OutputRow],
) -> Vec<(String, CoverageCount)> {
    projects
        .iter()
        .filter_map(|project| {
            let expected = expected_categories(project);
            if expected.is_empty() {
                return None;
            }
            let mut count = CoverageCount {
                expected: expected.len(),
                ..CoverageCount::default()
            };
            for row in coverage(project, rows) {
                match row.state {
                    CoverageState::Published => {
                        count.present += 1;
                        count.published += 1;
                    }
                    CoverageState::Private => count.present += 1,
                    CoverageState::Missing => count.missing += 1,
                }
            }
            Some((project.id.clone(), count))
        })
        .collect()
}
