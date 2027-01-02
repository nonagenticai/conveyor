#![forbid(unsafe_code)]
//! Platform outputs on the public design site: one standalone HTML page per published output,
//! plus the `outputs.js` index the Documents destination reads.
//!
//! **Static, not runtime.** The pack makes no request; a published body is rendered here, at
//! publish time, into `docs/output-<id>.html` by `conveyor_render::markdown`, the same renderer
//! the operator's preview calls. `outputs.js` is the
//! index (`window.CONVEYOR_OUTPUTS = {…}`).
//!
//! **The filter is the publication decision.** Only `published_at IS NOT NULL AND status='active'` rows with a
//! body are rendered. A row that exists but was never published is absent from both the page set
//! and the index — there is no "all documents" fallback.
//!
//! **Author input is untrusted.** Raw HTML in a body is turned into text, and a link or image
//! whose URL names a non-http(s)/mailto scheme is made inert. The public-page test carries
//! `<script>`, an `onerror` attribute and a `javascript:` link.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use conveyor_domain::Project;
use conveyor_domain::TenantId;
pub use conveyor_render::markdown::render_markdown;
use conveyor_store as store;
use conveyor_store::document::DocumentRecord;
use conveyor_store::public_replaced::Replacement;
use conveyor_store::published_capability::Unlisted;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::snapshot::redact_text;

/// The schema name of the generated index.
pub const OUTPUTS_SCHEMA: &str = "design-outputs/v1";

/// The template every output page uses: the pack's CSS and asset paths around the rendered body.
const TEMPLATE: &str = r##"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width,initial-scale=1" />
    <meta name="generator" content="conveyor publish (apps/server/src/publish_outputs.rs)" />
    <meta name="description" content="A conveyor platform output, rendered at publish time." />
    <title>$title$ · conveyor documents</title>
    <link rel="icon" href="$root$assets/conveyor.svg" type="image/svg+xml" />
    <link rel="stylesheet" href="$root$assets/plex-sans.css" />
    <link rel="stylesheet" href="$root$assets/plex-mono.css" />
    <link rel="stylesheet" href="$root$docs.css" />
  </head>
  <body>
    <header class="doc-topbar">
      <a class="doc-brand" href="https://conveyor.nonagentic.ai/documents"
        ><span class="doc-mark">C</span> conveyor</a
      >
      <span class="doc-sep">/</span>
      <a href="https://conveyor.nonagentic.ai/documents">Documents</a>
      <span class="doc-grow"></span>
      <a class="doc-source" href="$source_url$" target="_blank" rel="noopener"
        >source ↗</a
      >
    </header>
    <main class="doc-body">$body$</main>
    <footer class="doc-footer">
      <span>Rendered from <code>$source$</code> at publish time.</span>
      <a href="https://conveyor.nonagentic.ai/documents">All documents</a>
    </footer>
  </body>
</html>
"##;

/// The console, where an operator edits the output. The page's "source" link points here.
const CONSOLE_URL: &str = "https://conveyor.nonagentic.ai/design/";

/// Why the outputs could not be written.
#[derive(Debug, thiserror::Error)]
pub enum PublishOutputsError {
    /// The database refused a read.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// A document read failed.
    #[error("document: {0}")]
    Document(#[from] store::document::DocumentStoreError),
    /// A file could not be written.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// The index could not be serialised.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

/// One published attachment on an output page and in `outputs.js`.
#[derive(Clone, Debug, Serialize)]
pub struct AttachmentEntry {
    /// The attachment document id.
    pub id: String,
    /// The display file name (the attachment's title).
    pub filename: String,
    /// The validated MIME type.
    pub content_type: String,
    /// The byte length.
    pub size_bytes: i64,
    /// The live route path, relative to the pack root.
    pub path: String,
}

/// The provenance one published output carries: what the row itself records.
///
/// Every field except `status` and `version` is optional because the rows written before the
/// write path carried no provenance; the page says `unrecorded` rather than inventing a value.
/// `commit` is the commit the pack was rendered from (the snapshot's resolved `--git-sha`, or
/// `CONVEYOR_GIT_SHA` when a publish sets it), not the author's commit, which the engine never
/// sees.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Provenance {
    /// The output-standard kind the row was published under (`document.category`).
    pub kind: Option<String>,
    /// The row's optimistic-concurrency version at render time.
    pub version: u64,
    /// The sha256 of the body or the stored bytes.
    pub hash: Option<String>,
    /// The row's status (`active`, `rejected`, `failed`).
    pub status: String,
    /// The author's display name, when one is recorded.
    pub owner: Option<String>,
    /// The gate the output was published under, when the row names one.
    pub gate: Option<String>,
    /// The commit the pack was rendered from.
    pub commit: Option<String>,
}

impl Provenance {
    /// Build from a record; `owner` is the author's resolved display name.
    pub fn of(record: &DocumentRecord, owner: Option<&str>, commit: Option<&str>) -> Self {
        Self {
            kind: record.category.clone(),
            version: record.version.get(),
            hash: record.content_hash.clone(),
            status: record.status.clone(),
            owner: owner.map(str::to_owned),
            gate: record
                .meta
                .get("gate")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            commit: commit.map(str::to_owned),
        }
    }

    /// Whether the row carried any provenance at all.
    #[must_use]
    pub fn recorded(&self) -> bool {
        self.kind.is_some() || self.hash.is_some() || self.gate.is_some()
    }
}

/// One entry of `outputs.js`.
#[derive(Clone, Debug, Serialize)]
pub struct OutputEntry {
    /// The document id.
    pub id: String,
    /// The display title.
    pub title: String,
    /// The owning project.
    pub project_id: Option<String>,
    /// The project key, for grouping and display.
    pub project_key: Option<String>,
    /// The project name, for display.
    pub project_name: Option<String>,
    /// The output-standard slot, when recorded.
    pub category: Option<String>,
    /// The programme unit, when recorded.
    pub unit: Option<String>,
    /// The author's display name, when recorded; never an email.
    pub author: Option<String>,
    /// The published attachments, in upload order.
    pub attachments: Vec<AttachmentEntry>,
    /// The page path, relative to the pack root (`docs/output-<id>.html`).
    pub path: String,
    /// When the row last became public; `None` on a legacy published row.
    pub published_at: Option<String>,
    /// When the output last changed.
    pub updated_at: String,
    /// What the row itself records about its own provenance.
    pub provenance: Provenance,
}

/// Render one output and write `output-<id>.html` files and `outputs.js` into `out`.
///
/// Returns the number of published outputs. An empty set still writes an `outputs.js` with an
/// empty array, so a removed publication removes the stale index rather than leaving the old one.
pub async fn write_outputs(
    pool: &PgPool,
    tenant: TenantId,
    generated_at: &str,
    out: &Path,
) -> Result<usize, PublishOutputsError> {
    let inputs = read_outputs_inputs(pool, tenant).await?;
    let (index, pages) = render_outputs(
        &inputs.records,
        &inputs.projects,
        &inputs.attachments,
        &inputs.names,
        &inputs.unlisted,
        generated_at,
        rendered_commit().as_deref(),
    )?;
    write_rendered(out, &index, &pages)
}

/// The rows one outputs render needs, read inside one read-only transaction.
///
/// The register (`crate::register`) is built from these same rows, so the index and the register
/// cannot describe different published sets when they are built from one read.
pub struct OutputsInputs {
    /// The published output rows.
    pub records: Vec<store::document::DocumentRecord>,
    /// Every project the rows can belong to.
    pub projects: Vec<Project>,
    /// The published attachments, in upload order.
    pub attachments: Vec<store::document::DocumentRecord>,
    /// Author display names, by user id.
    pub names: HashMap<Uuid, String>,
    /// What the export's lists leave out; the outputs follow the same agreement.
    pub unlisted: Unlisted,
}

/// Read the published-output rows and their lookups in one read-only transaction.
pub async fn read_outputs_inputs(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<OutputsInputs, PublishOutputsError> {
    let mut tx = store::begin_scoped_read_only(pool, tenant).await?;
    let mut records = store::document::list_published_outputs_tx(&mut tx, tenant).await?;
    // The list is body-free (conveyor#4715 P2); a builder that renders every page reads the
    // bodies back in ONE batched query, never one query per document.
    store::document::hydrate_published_output_bodies_tx(&mut tx, tenant, &mut records).await?;
    let projects = store::project::list_projects_tx(&mut tx, tenant, None, 1000).await?;
    let attachments = store::document::list_published_attachments_tx(&mut tx, tenant).await?;
    let names = author_names(&mut tx, &records).await?;
    let unlisted = Unlisted::read_tx(&mut tx, tenant).await?;
    let replaced = store::public_replaced::replaced_documents_tx(&mut tx, tenant).await?;
    tx.rollback().await?;
    let mut attachments = attachments;
    withhold_replaced(&mut records, &mut attachments, &replaced);
    Ok(OutputsInputs {
        records,
        projects,
        attachments,
        names,
        unlisted,
    })
}

/// The title of a page whose document only replaced artefacts use.
const REPLACED_TITLE: &str = "Replaced version";

/// Take the title, the text and the attachments from a document that only replaced artefacts use
/// (#4720). Its page keeps its address and refers to the current version.
pub(crate) fn withhold_replaced(
    records: &mut [DocumentRecord],
    attachments: &mut Vec<DocumentRecord>,
    replaced: &HashMap<Uuid, Replacement>,
) {
    let pages: HashSet<Uuid> = records.iter().map(|record| record.id).collect();
    for record in records {
        let Some(to) = replaced.get(&record.id) else {
            continue;
        };
        let current = match (to.document.filter(|id| pages.contains(id)), to.artefact) {
            (Some(page), _) => format!("[Open the current version](output-{page}.html)."),
            (None, Some(artefact)) => {
                format!("The current version is architecture artefact `{artefact}`.")
            }
            (None, None) => "There is no current version.".to_owned(),
        };
        record.title = REPLACED_TITLE.to_owned();
        record.body = Some(format!(
            "# {REPLACED_TITLE}\n\nThis version was replaced, so its text is not shown. {current}\n"
        ));
        record.object_key = None;
        // The page shows the gate that decided on the document, by its id.
        let gate = record.meta.get("gate").filter(|gate| {
            gate.as_str()
                .is_some_and(|gate| Uuid::try_parse(gate).is_ok())
        });
        record.meta = gate.map_or_else(
            || serde_json::json!({}),
            |gate| serde_json::json!({ "gate": gate }),
        );
    }
    attachments.retain(|attachment| {
        attachment
            .parent_document_id
            .is_none_or(|parent| !replaced.contains_key(&parent))
    });
}

/// One file [`write_rendered`] wrote: its name inside the outputs directory and the exact bytes.
pub(crate) struct WrittenOutput {
    /// File name (`output-<id>.html` or `outputs.js`).
    pub name: String,
    /// The bytes written; hashed into the snapshot manifest.
    pub bytes: Vec<u8>,
}

/// Write the rendered index and pages. No database: the caller already read the rows.
pub fn write_rendered(
    out: &Path,
    index: &str,
    pages: &HashMap<Uuid, String>,
) -> Result<usize, PublishOutputsError> {
    Ok(write_rendered_with_files(out, index, pages)?.0)
}

/// [`write_rendered`], plus the exact files it wrote and their bytes.
///
/// The snapshot's manifest hashes every published file (SPEC §10.3); the caller needs the
/// written bytes, not a directory scan — `out` may also hold the tracked document pages.
pub(crate) fn write_rendered_with_files(
    out: &Path,
    index: &str,
    pages: &HashMap<Uuid, String>,
) -> Result<(usize, Vec<WrittenOutput>), PublishOutputsError> {
    std::fs::create_dir_all(out)?;
    let mut written = Vec::with_capacity(pages.len() + 1);
    for (id, page) in pages {
        let name = format!("output-{id}.html");
        std::fs::write(out.join(&name), page)?;
        written.push(WrittenOutput {
            name,
            bytes: page.as_bytes().to_vec(),
        });
    }
    std::fs::write(out.join("outputs.js"), index)?;
    written.push(WrittenOutput {
        name: "outputs.js".to_owned(),
        bytes: index.as_bytes().to_vec(),
    });
    Ok((pages.len(), written))
}

/// Render the published set from rows the caller already read.
///
/// The caller owns the transaction: [`write_outputs`] opens one for the CLI, and the CLI snapshot
/// builder reads the same rows in its own read. One renderer keeps the two byte-identical.
pub fn render_outputs(
    records: &[DocumentRecord],
    projects: &[Project],
    attachments: &[DocumentRecord],
    names: &HashMap<Uuid, String>,
    unlisted: &Unlisted,
    generated_at: &str,
    commit: Option<&str>,
) -> Result<(String, HashMap<Uuid, String>), PublishOutputsError> {
    let context = RenderContext::new(projects, attachments, names, unlisted);
    let mut entries = Vec::with_capacity(records.len());
    let mut pages = HashMap::with_capacity(records.len());
    for record in records {
        let Some(entry) = entry_of(record, &context, commit) else {
            continue;
        };
        let page = page_of(record, &entry, generated_at);
        pages.insert(record.id, page);
        entries.push(entry);
    }
    Ok((outputs_js(&entries, generated_at)?, pages))
}

/// The `outputs.js` index alone, from a body-free published list (conveyor#4715 P2).
///
/// [`crate::live::site_view`] builds the live design view from the body-free published list: the
/// index carries metadata and provenance only, so serialising it reads no body. A page is rendered
/// by [`render_output_page`] with the body read for that one document.
pub fn render_output_index(
    records: &[DocumentRecord],
    projects: &[Project],
    attachments: &[DocumentRecord],
    names: &HashMap<Uuid, String>,
    unlisted: &Unlisted,
    generated_at: &str,
    commit: Option<&str>,
) -> Result<String, PublishOutputsError> {
    let context = RenderContext::new(projects, attachments, names, unlisted);
    let mut entries = Vec::with_capacity(records.len());
    for record in records {
        if let Some(entry) = entry_of(record, &context, commit) {
            entries.push(entry);
        }
    }
    Ok(outputs_js(&entries, generated_at)?)
}

/// Render ONE published output page (conveyor#4715 P2).
///
/// `record` carries the body read for that document
/// ([`store::document::get_published_output_body_tx`]); the page is rendered by the same code
/// [`render_outputs`] uses, so the bytes are identical. `None` when the row is outside the
/// programme and therefore not public.
pub fn render_output_page(
    record: &DocumentRecord,
    projects: &[Project],
    attachments: &[DocumentRecord],
    names: &HashMap<Uuid, String>,
    unlisted: &Unlisted,
    generated_at: &str,
    commit: Option<&str>,
) -> Result<Option<String>, PublishOutputsError> {
    let context = RenderContext::new(projects, attachments, names, unlisted);
    let Some(entry) = entry_of(record, &context, commit) else {
        return Ok(None);
    };
    Ok(Some(page_of(record, &entry, generated_at)))
}

/// The programme boundary and lookup tables one render needs.
struct RenderContext<'a> {
    bound: HashSet<Uuid>,
    projects: HashMap<Uuid, (String, String)>,
    by_parent: HashMap<Uuid, Vec<&'a DocumentRecord>>,
    names: &'a HashMap<Uuid, String>,
    unlisted: &'a Unlisted,
}

impl<'a> RenderContext<'a> {
    fn new(
        projects: &[Project],
        attachments: &'a [DocumentRecord],
        names: &'a HashMap<Uuid, String>,
        unlisted: &'a Unlisted,
    ) -> Self {
        // The programme boundary, by the same predicate `live::site_view` publishes: a record or
        // attachment whose project is outside the programme is a session fixture and is not public
        // (no page, no index row). A row with no project is a tenant-level note and stays.
        let bound: HashSet<Uuid> = projects
            .iter()
            .filter(|project| project.programme_id.is_some())
            .map(|project| project.id)
            .collect();
        let projects: HashMap<Uuid, (String, String)> = projects
            .iter()
            .filter(|project| bound.contains(&project.id))
            .map(|project| {
                (
                    project.id,
                    (redact_text(&project.key), redact_text(&project.name)),
                )
            })
            .collect();
        let mut by_parent: HashMap<Uuid, Vec<&DocumentRecord>> = HashMap::new();
        for attachment in attachments {
            if attachment.project_id.is_some_and(|id| !bound.contains(&id)) {
                continue;
            }
            if let Some(parent) = attachment.parent_document_id {
                by_parent.entry(parent).or_default().push(attachment);
            }
        }
        Self {
            bound,
            projects,
            by_parent,
            names,
            unlisted,
        }
    }
}

/// The index entry one published row produces, or `None` when it is outside the programme.
fn entry_of(
    record: &DocumentRecord,
    context: &RenderContext<'_>,
    commit: Option<&str>,
) -> Option<OutputEntry> {
    // ⛔ A published row outside the programme is not public: no page, no index row.
    if record
        .project_id
        .is_some_and(|id| !context.bound.contains(&id))
    {
        return None;
    }
    let (project_key, project_name) = record
        .project_id
        .and_then(|id| context.projects.get(&id).cloned())
        .map_or((None, None), |(key, name)| (Some(key), Some(name)));
    // The author display name is free text (an email is a common choice) and leaves the tenant
    // with the page, so it is redacted exactly like the title and the body. A name an unlisted
    // agent acts under is emptied, by the same whole-value rule the export uses.
    let author = record
        .created_by
        .and_then(|id| context.names.get(&id))
        .filter(|name| !context.unlisted.has_name(name))
        .map(|name| redact_text(name));
    let attachment_entries: Vec<AttachmentEntry> = {
        let mut rows: Vec<AttachmentEntry> = context
            .by_parent
            .get(&record.id)
            .map(|rows| {
                rows.iter()
                    .map(|row| AttachmentEntry {
                        id: row.id.to_string(),
                        filename: redact_text(&row.title),
                        content_type: row
                            .meta
                            .get("content_type")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("application/octet-stream")
                            .to_owned(),
                        size_bytes: row
                            .meta
                            .get("size_bytes")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0),
                        path: format!("docs/attachment-{}", row.id),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // A published byte-backed output is its own attachment: the page presents the render
        // the record stores, and `attachments_html` embeds image types / links the rest.
        // The schema forbids a body beside an object key (migration 0039), so a body-free list
        // row with an object key is the same byte-backed output a full row named.
        if record.body.is_none() && record.object_key.is_some() {
            rows.push(AttachmentEntry {
                id: record.id.to_string(),
                filename: redact_text(&record.title),
                content_type: record
                    .meta
                    .get("content_type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("application/octet-stream")
                    .to_owned(),
                size_bytes: record
                    .meta
                    .get("size_bytes")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0),
                path: format!("docs/attachment-{}", record.id),
            });
        }
        rows
    };
    let mut provenance = Provenance::of(record, author.as_deref(), commit);
    // A gate naming an approval the export leaves out is emptied, as the export empties a
    // reference to any id its lists do not carry.
    if provenance
        .gate
        .as_deref()
        .is_some_and(|gate| context.unlisted.has_id_text(gate))
    {
        provenance.gate = None;
    }
    let title = redact_text(&record.title);
    Some(OutputEntry {
        id: record.id.to_string(),
        title,
        project_id: record.project_id.map(|id| id.to_string()),
        project_key,
        project_name,
        category: record.category.as_deref().map(redact_text),
        unit: record.unit.as_deref().map(redact_text),
        author,
        attachments: attachment_entries,
        path: format!("docs/output-{}.html", record.id),
        published_at: record.published_at.map(|at| at.to_rfc3339()),
        updated_at: record.updated_at.to_rfc3339(),
        provenance,
    })
}

/// One rendered page for an entry [`entry_of`] produced.
fn page_of(record: &DocumentRecord, entry: &OutputEntry, generated_at: &str) -> String {
    let body = redact_text(record.body.as_deref().unwrap_or_default());
    let project_label = entry
        .project_name
        .as_deref()
        .or(entry.project_key.as_deref());
    output_page(
        &entry.title,
        &render_markdown(&body),
        generated_at,
        project_label,
        entry.author.as_deref(),
        &entry.attachments,
        &entry.provenance,
    )
}

/// The author display names for the records' `created_by` ids, in one read.
pub(crate) async fn author_names(
    conn: &mut sqlx::PgConnection,
    records: &[DocumentRecord],
) -> Result<HashMap<Uuid, String>, sqlx::Error> {
    let mut ids: Vec<Uuid> = records
        .iter()
        .filter_map(|record| record.created_by)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    store::document::author_names_tx(conn, &ids).await
}

/// The `outputs.js` assignment the Documents page reads synchronously.
pub fn outputs_js(
    entries: &[OutputEntry],
    generated_at: &str,
) -> Result<String, serde_json::Error> {
    let value = serde_json::json!({
        "schema": OUTPUTS_SCHEMA,
        "generated_at": generated_at,
        "outputs": entries,
    });
    Ok(format!(
        "window.CONVEYOR_OUTPUTS = {};\n",
        serde_json::to_string(&value)?
    ))
}

/// Fill the docs template for one output page.
pub fn output_page(
    title: &str,
    body_html: &str,
    generated_at: &str,
    project: Option<&str>,
    author: Option<&str>,
    attachments: &[AttachmentEntry],
    provenance: &Provenance,
) -> String {
    let mut source = match project {
        Some(project) => format!("{project} · conveyor output · published {generated_at}"),
        None => format!("conveyor output · published {generated_at}"),
    };
    if let Some(author) = author.filter(|author| !author.is_empty()) {
        source.push_str(&format!(" · {author}"));
    }
    let body_html = format!(
        "{}{body_html}{}{}",
        provenance_html(provenance),
        attachments_html(attachments),
        feedback_html()
    );
    // Body last: a body that happens to contain a placeholder string must not be rewritten.
    TEMPLATE
        .replace("$root$", "../")
        .replace("$title$", &escape_html(title))
        .replace("$source_url$", CONSOLE_URL)
        .replace("$source$", &escape_html(&source))
        .replace("$body$", &body_html)
}

/// A commit value to record on rendered outputs, when it names a real commit.
///
/// `unknown` is the unstamped default a snapshot writes when no checkout or build stamp exists;
/// recording it would claim a commit the pack cannot name.
#[must_use]
pub fn recorded_commit_of(sha: Option<&str>) -> Option<&str> {
    sha.map(str::trim)
        .filter(|sha| !sha.is_empty() && *sha != "unknown")
}

/// The commit the pack is rendered from. A publish sets `CONVEYOR_GIT_SHA`; a local run has none,
/// and the page says `unrecorded` rather than naming a commit it cannot know.
#[must_use]
pub fn rendered_commit() -> Option<String> {
    std::env::var("CONVEYOR_GIT_SHA")
        .ok()
        .and_then(|sha| recorded_commit_of(Some(&sha)).map(str::to_owned))
}

/// The provenance block every output page carries, before the body.
///
/// It is machine-readable: the `<dl>` carries one `data-provenance-<field>` attribute per field, so
/// a reader (or a test) can assert a value without parsing prose. A field the row never recorded
/// renders `unrecorded` — the block is never omitted and never guessed.
fn provenance_html(provenance: &Provenance) -> String {
    let shown = |value: Option<&str>| -> String {
        value
            .filter(|text| !text.trim().is_empty())
            .unwrap_or("unrecorded")
            .to_owned()
    };
    let status = if provenance.recorded() {
        shown(Some(provenance.status.as_str()))
    } else {
        "unrecorded".to_owned()
    };
    let kind = shown(provenance.kind.as_deref());
    let hash = shown(provenance.hash.as_deref());
    let owner = shown(provenance.owner.as_deref());
    let gate = shown(provenance.gate.as_deref());
    let commit = shown(provenance.commit.as_deref());
    let version = provenance.version.to_string();
    format!(
        "<dl class=\"output-provenance\" \
         data-provenance-kind=\"{kind_attr}\" data-provenance-version=\"{version_attr}\" \
         data-provenance-hash=\"{hash_attr}\" data-provenance-status=\"{status_attr}\" \
         data-provenance-owner=\"{owner_attr}\" data-provenance-gate=\"{gate_attr}\" \
         data-provenance-commit=\"{commit_attr}\">\
         <div><dt>Kind</dt><dd>{kind}</dd></div>\
         <div><dt>Version</dt><dd>{version}</dd></div>\
         <div><dt>SHA-256</dt><dd>{hash}</dd></div>\
         <div><dt>Status</dt><dd>{status}</dd></div>\
         <div><dt>Owner</dt><dd>{owner}</dd></div>\
         <div><dt>Gate</dt><dd>{gate}</dd></div>\
         <div><dt>Rendered from</dt><dd>{commit}</dd></div>\
         </dl>",
        kind_attr = escape_html(&kind),
        version_attr = escape_html(&version),
        hash_attr = escape_html(&hash),
        status_attr = escape_html(&status),
        owner_attr = escape_html(&owner),
        gate_attr = escape_html(&gate),
        commit_attr = escape_html(&commit),
    )
}

/// The attachments block appended to a rendered body. Names are escaped and every link is a
/// same-origin live route; the bytes are served by `/design/docs/attachment-<id>` with a
/// non-inline disposition for anything but a PNG or JPEG.
fn attachments_html(attachments: &[AttachmentEntry]) -> String {
    if attachments.is_empty() {
        return String::new();
    }
    let mut out = String::from("<h2>Attachments</h2><ul class=\"attachments\">");
    for attachment in attachments {
        // The page lives at /design/docs/output-<id>.html, so a sibling attachment is
        // `attachment-<id>`; the `path` in `outputs.js` is relative to /design/ instead.
        //
        // PNG, JPEG and SVG are the image types the byte route serves inline, so the page
        // displays them; a model-backed artefact's SVG render is the page's figure (#1235).
        // Every other type stays a download link.
        if matches!(
            attachment.content_type.as_str(),
            "image/png" | "image/jpeg" | "image/svg+xml"
        ) {
            out.push_str(&format!(
                "<li><figure class=\"render\"><a href=\"attachment-{id}\" rel=\"noopener\"><img src=\"attachment-{id}\" alt=\"{name}\"></a><figcaption>{name} <span class=\"muted\">{kind}</span></figcaption></figure></li>",
                id = escape_html(&attachment.id),
                name = escape_html(&attachment.filename),
                kind = escape_html(&attachment.content_type),
            ));
        } else {
            out.push_str(&format!(
                "<li><a href=\"attachment-{}\" rel=\"noopener\">{}</a> <span class=\"muted\">{}</span></li>",
                escape_html(&attachment.id),
                escape_html(&attachment.filename),
                escape_html(&attachment.content_type),
            ));
        }
    }
    out.push_str("</ul>");
    out
}

/// The public feedback affordance appended to every output page: one Discussions anchor. It is
/// a constant link, never user content and never a script, so the page stays readable without
/// JavaScript and the sanitised body contract is unchanged.
fn feedback_html() -> &'static str {
    "<p class=\"output-feedback\"><a href=\"https://github.com/nonagenticai/conveyor/discussions\">Discuss this output ↗</a></p>"
}

/// Escape a value for HTML text or an attribute.
fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=REPLACED.7
    #[test]
    fn a_replaced_page_refers_to_the_current_one() {
        let text = "a made-up old text";
        let [old, chained, lost, current, parent] = [1, 2, 3, 4, 5].map(Uuid::from_u128);
        let document = |id: Uuid, parent: Option<Uuid>| -> DocumentRecord {
            let at = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
            DocumentRecord {
                id,
                project_id: None,
                card_id: None,
                parent_document_id: parent,
                kind: "document".to_owned(),
                title: text.to_owned(),
                status: "active".to_owned(),
                object_key: None,
                content_hash: None,
                body: Some(text.to_owned()),
                external_ref: None,
                meta: serde_json::json!({}),
                publishable: true,
                category: Some("evidence".to_owned()),
                unit: None,
                created_by: None,
                updated_by: None,
                published_at: Some(at),
                published_by: None,
                publish_requested_at: None,
                version: conveyor_domain::Version::new(1).expect("version"),
                created_at: at,
                updated_at: at,
            }
        };
        let to = |artefact: u128, document: Option<Uuid>| Replacement {
            artefact: Some(Uuid::from_u128(artefact)),
            document,
        };
        let replaced = HashMap::from([
            (old, to(40, Some(current))),
            (chained, to(41, None)),
            (lost, Replacement::default()),
        ]);
        let mut records: Vec<_> = [old, chained, lost, current]
            .map(|id| document(id, None))
            .into();
        let mut attachments = vec![
            document(parent, Some(old)),
            document(Uuid::from_u128(6), Some(current)),
        ];
        let gate = Uuid::from_u128(7).to_string();
        records[0].meta = serde_json::json!({"gate": gate, "note": text});
        records[1].meta = serde_json::json!({"gate": text});
        withhold_replaced(&mut records, &mut attachments, &replaced);
        assert_eq!(records[0].meta, serde_json::json!({"gate": gate}));
        assert_eq!(records[1].meta, serde_json::json!({}));
        assert_eq!(attachments.len(), 1, "the old attachment is not listed");

        let page = |id: Uuid| {
            let record = records
                .iter()
                .find(|record| record.id == id)
                .expect("a page");
            render_output_page(
                record,
                &[],
                &attachments,
                &HashMap::new(),
                &Unlisted::default(),
                "2026-12-01",
                None,
            )
            .expect("the page")
            .expect("a public page")
        };
        for (id, leads_to) in [
            (old, format!("href=\"output-{current}.html\"")),
            (chained, Uuid::from_u128(41).to_string()),
            (lost, "There is no current version.".to_owned()),
        ] {
            let html = page(id);
            assert!(html.contains(&leads_to), "{html}");
            assert!(html.contains(REPLACED_TITLE), "{html}");
            assert!(!html.contains(text), "{html}");
        }
        assert!(
            page(current).contains(text),
            "the current page is published in full"
        );
        let index = render_output_index(
            &records,
            &[],
            &attachments,
            &HashMap::new(),
            &Unlisted::default(),
            "2026-12-01",
            None,
        )
        .expect("the index");
        for id in [old, chained, lost, current] {
            assert!(
                index.contains(&format!("output-{id}")),
                "the address stays: {index}"
            );
        }
        // The title of the current page and its attachment.
        assert_eq!(index.matches(text).count(), 2, "{index}");
    }

    #[test]
    fn image_attachments_are_embedded_and_other_types_are_links() {
        let entries = vec![
            AttachmentEntry {
                id: "png".to_owned(),
                filename: "diagram.png".to_owned(),
                content_type: "image/png".to_owned(),
                size_bytes: 4,
                path: "docs/attachment-png".to_owned(),
            },
            AttachmentEntry {
                id: "svg".to_owned(),
                filename: "diagram.svg".to_owned(),
                content_type: "image/svg+xml".to_owned(),
                size_bytes: 4,
                path: "docs/attachment-svg".to_owned(),
            },
            AttachmentEntry {
                id: "pdf".to_owned(),
                filename: "diagram.pdf".to_owned(),
                content_type: "application/pdf".to_owned(),
                size_bytes: 4,
                path: "docs/attachment-pdf".to_owned(),
            },
        ];
        let html = output_page(
            "A render",
            "",
            "2026-12-03",
            Some("S00"),
            None,
            &entries,
            &Provenance::default(),
        );
        assert!(
            html.contains("<img src=\"attachment-png\""),
            "a png is embedded: {html}"
        );
        assert!(
            html.contains("<figure class=\"render\"><a href=\"attachment-svg\"")
                && html.contains("<img src=\"attachment-svg\""),
            "an svg render is the page's figure: {html}"
        );
        assert!(
            html.contains("href=\"attachment-pdf\""),
            "a pdf stays a link: {html}"
        );
    }

    #[test]
    fn raw_html_is_text_not_markup() {
        let html =
            render_markdown("before <script>alert(1)</script> <img src=x onerror=alert(1)> after");
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("<img"), "{html}");
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(html.contains("&lt;img"), "{html}");
        assert!(html.contains("alert(1)"), "{html}");
    }

    #[test]
    fn every_output_page_carries_the_discussion_link_and_no_dead_data_link() {
        let html = output_page(
            "A title",
            "<p>body</p>",
            "2026-11-16",
            Some("T1"),
            Some("Alice"),
            &[],
            &Provenance::default(),
        );
        assert!(
            html.contains("https://github.com/nonagenticai/conveyor/discussions"),
            "{html}"
        );
        assert!(html.contains("Discuss this output"), "{html}");
        assert!(!html.contains("data/programme.json"), "{html}");
        assert!(!html.contains("data/manifest.json"), "{html}");
    }

    #[test]
    fn output_page_renders_provenance() {
        let provenance = Provenance {
            kind: Some("project-brief".to_owned()),
            version: 3,
            hash: Some("abc123".to_owned()),
            status: "active".to_owned(),
            owner: Some("Alice".to_owned()),
            gate: Some("pm.charter".to_owned()),
            commit: Some("ba56759a".to_owned()),
        };
        let html = output_page(
            "T",
            "<p>b</p>",
            "2026-11-26",
            Some("P0"),
            Some("Alice"),
            &[],
            &provenance,
        );
        assert!(
            html.contains("data-provenance-kind=\"project-brief\""),
            "{html}"
        );
        assert!(html.contains("data-provenance-version=\"3\""), "{html}");
        assert!(html.contains("data-provenance-hash=\"abc123\""), "{html}");
        assert!(html.contains("data-provenance-status=\"active\""), "{html}");
        assert!(html.contains("data-provenance-owner=\"Alice\""), "{html}");
        assert!(
            html.contains("data-provenance-gate=\"pm.charter\""),
            "{html}"
        );
        assert!(
            html.contains("data-provenance-commit=\"ba56759a\""),
            "{html}"
        );
    }

    #[test]
    fn output_page_marks_unrecorded_provenance() {
        let provenance = Provenance {
            status: "active".to_owned(),
            version: 1,
            ..Provenance::default()
        };
        let html = output_page("T", "<p>b</p>", "2026-11-26", None, None, &[], &provenance);
        assert!(
            html.contains("data-provenance-kind=\"unrecorded\""),
            "a legacy row must not invent a kind: {html}"
        );
        assert!(
            html.contains("data-provenance-status=\"unrecorded\""),
            "a row with no kind, hash or gate has no recorded status: {html}"
        );
        assert!(
            html.contains("data-provenance-gate=\"unrecorded\""),
            "{html}"
        );
        assert!(
            html.contains("data-provenance-commit=\"unrecorded\""),
            "{html}"
        );
    }

    #[test]
    fn unsafe_link_schemes_are_inert() {
        let html = render_markdown("[x](javascript:alert(1)) [y](JaVaScRiPt:alert(1))");
        assert!(!html.to_ascii_lowercase().contains("javascript:"), "{html}");
        assert!(html.contains("href=\"#\""), "{html}");
        assert!(html.contains(">x</a>"), "{html}");
    }

    #[test]
    fn safe_links_survive() {
        let html =
            render_markdown("[docs](https://example.com/a) [mail](mailto:a@b.c) [rel](./a.md)");
        assert!(html.contains("href=\"https://example.com/a\""), "{html}");
        assert!(html.contains("href=\"mailto:a@b.c\""), "{html}");
        assert!(html.contains("href=\"./a.md\""), "{html}");
    }

    #[test]
    fn the_page_uses_the_pack_assets_and_escapes_the_title() {
        let attachments = [AttachmentEntry {
            id: "a-1".to_owned(),
            filename: "evidence.png".to_owned(),
            content_type: "image/png".to_owned(),
            size_bytes: 8,
            path: "docs/attachment-a-1".to_owned(),
        }];
        let page = output_page(
            "<T>",
            "<p>x</p>",
            "2026-11-13T00:00:00Z",
            Some("S02"),
            Some("A Person"),
            &attachments,
            &Provenance::default(),
        );
        assert!(
            page.contains("href=\"attachment-a-1\""),
            "an attachment is a sibling of the output page"
        );
        assert!(
            !page.contains("href=\"docs/attachment-a-1\""),
            "the outputs.js path is not the page link"
        );
        assert!(page.contains("A Person"), "the author is credited");
        assert!(
            page.contains("../docs.css"),
            "the page must share the pack CSS"
        );
        assert!(page.contains("&lt;T&gt;"), "the title is escaped");
        assert!(page.contains("<p>x</p>"), "the rendered body is inserted");
        assert!(
            page.contains("S02 · conveyor output"),
            "the project is shown"
        );
    }

    #[test]
    fn the_index_is_a_js_assignment_with_the_schema() {
        let entries = vec![OutputEntry {
            id: "id-1".to_owned(),
            title: "A note".to_owned(),
            project_id: Some("p-1".to_owned()),
            project_key: Some("S02".to_owned()),
            project_name: Some("Skeleton".to_owned()),
            category: Some("evidence".to_owned()),
            unit: Some("S02".to_owned()),
            author: Some("A Person".to_owned()),
            attachments: Vec::new(),
            path: "docs/output-id-1.html".to_owned(),
            published_at: Some("2026-11-13T00:00:00Z".to_owned()),
            updated_at: "2026-11-13T00:00:00Z".to_owned(),
            provenance: Provenance::default(),
        }];
        let js = outputs_js(&entries, "2026-11-13T00:00:00Z").expect("index");
        assert!(js.starts_with("window.CONVEYOR_OUTPUTS = {"), "{js}");
        assert!(js.contains("\"schema\":\"design-outputs/v1\""), "{js}");
        assert!(
            js.contains("\"published_at\":\"2026-11-13T00:00:00Z\""),
            "{js}"
        );
        assert!(js.contains("A note"), "{js}");
    }

    /// conveyor#4715 P2: the body-free live index and the single-document page render are
    /// byte-identical to the eager `render_outputs` over the same rows with their bodies.
    #[test]
    fn the_body_free_index_and_single_page_match_the_eager_render() {
        use chrono::{TimeZone, Utc};

        let now = Utc.timestamp_opt(1_700_000_100, 0).unwrap();
        let programme = Uuid::now_v7();
        let project_id = Uuid::now_v7();
        let fixture_project = Uuid::now_v7();
        let projects = vec![
            Project {
                id: project_id,
                key: "S02".to_owned(),
                name: "Skeleton".to_owned(),
                description: String::new(),
                status: "active".to_owned(),
                programme_id: Some(programme),
                portfolio_id: Uuid::now_v7(),
                project_type_code: None,
                phase_code: None,
                owner_user_id: None,
                repo_url: None,
                meta: serde_json::json!({"tranche": 2}),
                parent_project_id: None,
                version: conveyor_domain::Version::new(1).expect("version"),
            },
            Project {
                id: fixture_project,
                key: "FIX".to_owned(),
                name: "Fixture".to_owned(),
                description: String::new(),
                status: "active".to_owned(),
                programme_id: None,
                portfolio_id: Uuid::now_v7(),
                project_type_code: None,
                phase_code: None,
                owner_user_id: None,
                repo_url: None,
                meta: serde_json::json!({}),
                parent_project_id: None,
                version: conveyor_domain::Version::new(1).expect("version"),
            },
        ];
        let author = Uuid::now_v7();
        let mut names = HashMap::new();
        names.insert(author, "Alice <alice@example.com>".to_owned());

        let record = |id: Uuid,
                      project_id: Option<Uuid>,
                      title: &str,
                      body: Option<&str>,
                      object_key: Option<&str>| DocumentRecord {
            id,
            project_id,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: object_key.map(str::to_owned),
            content_hash: object_key.map(|_| "a".repeat(64)),
            body: body.map(str::to_owned),
            external_ref: None,
            meta: serde_json::json!({
                "gate": "pm.charter",
                "content_type": "image/png",
                "size_bytes": 8
            }),
            publishable: true,
            category: Some("evidence".to_owned()),
            unit: Some("S02".to_owned()),
            created_by: Some(author),
            updated_by: None,
            published_at: Some(now),
            published_by: None,
            publish_requested_at: None,
            version: conveyor_domain::Version::new(3).expect("version"),
            created_at: now,
            updated_at: now,
        };

        let text_id = Uuid::now_v7();
        let fixture_id = Uuid::now_v7();
        let bytes_id = Uuid::now_v7();
        let unbound_note_id = Uuid::now_v7();
        let attachment_id = Uuid::now_v7();
        let token = format!("ghp_{}", "A".repeat(30));
        let body = format!("# Note\n\nA body with {token} and alice@example.com.\n");
        let eager = vec![
            record(
                text_id,
                Some(project_id),
                &format!("Design {token}"),
                Some(body.as_str()),
                None,
            ),
            record(
                fixture_id,
                Some(fixture_project),
                "Fixture output",
                Some("# Hidden\n"),
                None,
            ),
            record(
                bytes_id,
                Some(project_id),
                "Rendered diagram",
                None,
                Some("documents/diagram"),
            ),
            record(unbound_note_id, None, "Tenant note", Some("# Note\n"), None),
        ];
        let attachments = vec![DocumentRecord {
            parent_document_id: Some(text_id),
            title: "diagram.png".to_owned(),
            kind: "attachment".to_owned(),
            body: None,
            ..record(
                attachment_id,
                Some(project_id),
                "diagram.png",
                None,
                Some("documents/attachment"),
            )
        }];
        let generated_at = "2026-12-31T00:00:00Z";
        let commit = Some("0123456789abcdef");
        let (eager_index, eager_pages) = render_outputs(
            &eager,
            &projects,
            &attachments,
            &names,
            &Unlisted::default(),
            generated_at,
            commit,
        )
        .expect("the eager render");
        let body_free: Vec<DocumentRecord> = eager
            .iter()
            .map(|record| {
                let mut row = record.clone();
                row.body = None;
                row
            })
            .collect();
        let index = render_output_index(
            &body_free,
            &projects,
            &attachments,
            &names,
            &Unlisted::default(),
            generated_at,
            commit,
        )
        .expect("the live index");
        assert_eq!(
            index, eager_index,
            "the body-free index is byte-identical to the eager index"
        );
        assert!(
            !index.contains(&fixture_id.to_string()),
            "a fixture's output is not public: {index}"
        );
        assert_eq!(eager_pages.len(), 3, "three public outputs");
        for (full, page_record) in eager.iter().zip(&body_free) {
            // The live route reads the one body for the requested document before rendering.
            let mut hydrated = page_record.clone();
            hydrated.body = full.body.clone();
            let page = render_output_page(
                &hydrated,
                &projects,
                &attachments,
                &names,
                &Unlisted::default(),
                generated_at,
                commit,
            )
            .expect("one page render");
            if full.id == fixture_id {
                assert!(page.is_none(), "a row outside the programme has no page");
            } else {
                assert_eq!(
                    page.as_deref(),
                    Some(eager_pages[&full.id].as_str()),
                    "the single body-free page render is byte-identical to the eager page"
                );
            }
        }
    }
}
