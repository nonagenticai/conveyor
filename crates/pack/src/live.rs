#![forbid(unsafe_code)]
//! The live public view: the snapshot and the published outputs, built in memory.
//!
//! The unauthenticated `/design` routes call [`site_view`]. It reads **everything in one
//! read-only transaction** — the snapshot data, the published documents and the projects —
//! so the two projections cannot disagree about a row that changed between two reads.
//!
//! **Deterministic.** `generated_at` is the newest published document's `updated_at`, never the
//! request clock; an empty tenant gets [`EMPTY_GENERATED_AT`]. Two reads of an unchanged database
//! are byte-identical, which is what makes the HTTP `ETag` stable.
//!
//! **Redacted and safe.** Titles and bodies pass the snapshot's `redact` safety net before they
//! are rendered. The Markdown renderer (in [`crate::outputs`]) neutralises raw HTML and refuses
//! non-http(s)/mailto URLs. Only `published_at IS NOT NULL AND status='active'` rows with a body are visible —
//! the same filter the CLI writer uses.

use std::collections::HashMap;

use conveyor_domain::{Project, TenantId};
use conveyor_store as store;
use conveyor_store::document::DocumentRecord;
use conveyor_store::public_rows::PublicRows;
use conveyor_store::published_capability::Unlisted;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::outputs::{PublishOutputsError, render_output_index, render_output_page};
use crate::snapshot::{
    SnapshotError, SnapshotHeader, feedback_issues, issue_registry_hash, redact_text,
    rework_of_snapshot, section_json, snapshot_generated_at, snapshot_js,
};

/// The clock an empty tenant reports: a constant, so the bytes never depend on the request time.
pub const EMPTY_GENERATED_AT: &str = "1970-01-01T00:00:00Z";

/// How long the database may work on one view. After that it ends the transaction itself, so a
/// view that nobody waits for any more does not go on reading.
pub const READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(240);

/// How long the database may work on the one body of a page request.
const PAGE_READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(8);

/// Everything the public routes serve for one tenant.
#[derive(Debug, Clone)]
pub struct SiteView {
    /// `window.CONVEYOR_SNAPSHOT = {…};` — the programme, organisation, config, work, artefacts,
    /// architecture, ops and measure sections, plus the issue registry and feedback list.
    pub snapshot_js: String,
    /// `window.CONVEYOR_OUTPUTS = {…};` — the published-output index.
    pub outputs_js: String,
    /// `/design/data/programme.json` — the programme section as the standalone file the CLI
    /// writes, so a reader can download the same rows the page renders.
    pub programme_json: String,
    /// `/design/data/programme.csv` — the same projects, one line each.
    pub programme_csv: String,
    /// The rows this view shows, for the check that they are still public (#4600).
    pub shown: PublicRows,
    /// The newest published document's `updated_at`, or [`EMPTY_GENERATED_AT`].
    pub generated_at: String,
    /// The published outputs this view serves, body-free and redacted at build time; a page
    /// request reads its own body through [`site_view_page`] (conveyor#4715 P2).
    records: Vec<DocumentRecord>,
    /// The programme's projects, the lookup a page renders against.
    projects: Vec<Project>,
    /// The published attachments, titles redacted.
    attachments: Vec<DocumentRecord>,
    /// Author display names, by user id.
    names: HashMap<Uuid, String>,
    /// What the export's lists leave out; the outputs follow the same agreement.
    unlisted: Unlisted,
    /// The commit recorded on the rendered index and pages.
    commit: Option<String>,
    /// The public tenant whose rows this view serves.
    tenant: TenantId,
}

/// What the caller supplies beyond the database.
pub struct SiteArgs<'a> {
    /// The tenant whose published rows are public.
    pub tenant: TenantId,
    /// The tenant slug, as the snapshot carries it.
    pub tenant_slug: &'a str,
    /// The committed issue registry (`{"issues": [...]}` or a bare array).
    pub issues: Value,
    /// The committed rework register (`conveyor-rework/v1`), when this image carries one.
    /// Absent means the wrapper publishes no `rework` section.
    pub rework: Option<Value>,
    /// Linked from every page.
    pub feedback_url: &'a str,
    /// The commit the served image was built from.
    pub git_sha: &'a str,
    /// When the served image was built (RFC 3339), or `unknown` when the build carried no stamp.
    /// The page marks its data stale when `generated_at` predates it (#867 / #782 P3.2).
    pub build_time: &'a str,
}

/// Build the live view for one tenant in exactly one read-only transaction.
pub async fn site_view(pool: &PgPool, args: SiteArgs<'_>) -> Result<SiteView, SnapshotError> {
    let mut tx = store::begin_scoped_read_only_for(pool, args.tenant, READ_LIMIT).await?;
    let mut data = store::snapshot::snapshot_tx(&mut tx, args.tenant).await?;
    let records = store::document::list_published_outputs_tx(&mut tx, args.tenant)
        .await
        .map_err(PublishOutputsError::from)?;
    let projects = store::project::list_projects_tx(&mut tx, args.tenant, None, 1000).await?;
    let attachments = store::document::list_published_attachments_tx(&mut tx, args.tenant)
        .await
        .map_err(PublishOutputsError::from)?;
    let names = crate::outputs::author_names(&mut tx, &records).await?;
    let unlisted = Unlisted::read_tx(&mut tx, args.tenant).await?;
    let replaced = store::public_replaced::replaced_documents_tx(&mut tx, args.tenant).await?;
    tx.rollback().await?;
    tracing::info!(report = %data.report, "the live view was built");
    let (mut records, mut attachments) = (records, attachments);
    crate::outputs::withhold_replaced(&mut records, &mut attachments, &replaced);

    // ⛔ The live view is the PROGRAMME's view. A project outside a programme is a session
    // fixture (a proof, a scratch reproduction), so its page row and its published documents are
    // not public — the same rule `snapshot_tx` applies to the work sections (SPEC_V2 §5).
    let bound: std::collections::HashSet<Uuid> = projects
        .iter()
        .filter(|project| project.programme_id.is_some())
        .map(|project| project.id)
        .collect();
    let projects: Vec<_> = projects
        .into_iter()
        .filter(|project| project.programme_id.is_some())
        .collect();
    let records = in_programme(records, &bound, |record| record.project_id);
    let attachments = in_programme(attachments, &bound, |attachment| attachment.project_id);

    let generated_at = snapshot_generated_at(&data);
    let shown = shown_rows(&data, &records, &attachments, &projects)?;

    // The issue registry is a commit-time artefact, not a database row: inject it before the
    // wrapper is built, exactly as `snapshot::run_with_pool` does — including the provenance
    // content hash, so the live wrapper and the CLI's stay byte-identical. The registry is
    // moved into the build, never cloned (#4414).
    let issues = issue_registry_hash(args.issues)?;
    let feedback = feedback_issues(&issues);
    if let Some(object) = data.programme.as_object_mut() {
        object.insert("issue_registry".to_owned(), issues);
        object.insert("feedback".to_owned(), Value::Array(feedback));
    }
    // The declared-vs-evidenced register, built from the same rows this view renders. The
    // committed gap register is a checkout artefact; a pod without one reports the posture as
    // absent rather than inventing zero gaps.
    let register = crate::snapshot::with_header(
        crate::register::build(
            &data.programme,
            &crate::register::from_records(&records),
            crate::register::read_gaps(&std::env::current_dir()?).as_ref(),
        ),
        crate::snapshot::SCHEMA,
        &generated_at,
    );
    // The rework register is a commit-time artefact like the issue registry: it is carried into
    // the wrapper from `args`, and omitted from it when the image has none of this snapshot.
    let rework = rework_of_snapshot(args.rework, args.git_sha, &generated_at);
    let snapshot_js = snapshot_js(
        &data,
        rework.as_ref(),
        Some(&register),
        SnapshotHeader {
            tenant: args.tenant_slug,
            feedback_url: args.feedback_url,
            generated_at: &generated_at,
            git_sha: args.git_sha,
            deployed_at: args.build_time,
        },
    )?;
    // The downloadable pair, from the same section the page renders — one header, one redaction
    // pass, so the file and the page cannot disagree.
    let programme_json = section_json(&data.programme, &generated_at)?;
    let programme_csv = programme_csv(&data.programme);

    // Apply the snapshot's safety net to the one free text the public site renders from a
    // document row. The rows themselves come from a query that selects explicit columns.
    let mut redacted = records;
    for record in &mut redacted {
        record.title = redact_text(&record.title);
        if let Some(body) = record.body.as_deref() {
            record.body = Some(redact_text(body));
        }
    }
    // An attachment's title is the file name the public page shows; it is free text too.
    let mut redacted_attachments = attachments;
    for attachment in &mut redacted_attachments {
        attachment.title = redact_text(&attachment.title);
    }
    let commit = crate::outputs::recorded_commit_of(Some(args.git_sha)).map(str::to_owned);
    // The live view is body-free (conveyor#4715 P2): the index carries metadata only, and a page
    // request reads the one body it renders in `site_view_page`.
    let outputs_js = render_output_index(
        &redacted,
        &projects,
        &redacted_attachments,
        &names,
        &unlisted,
        &generated_at,
        commit.as_deref(),
    )?;

    Ok(SiteView {
        snapshot_js,
        outputs_js,
        programme_json,
        programme_csv,
        shown,
        generated_at,
        records: redacted,
        projects,
        attachments: redacted_attachments,
        names,
        unlisted,
        commit,
        tenant: args.tenant,
    })
}

/// The rows a built view shows, read from the data it was built from. A row that cannot be named
/// is an error, because the withdrawal check would not cover it.
fn shown_rows(
    data: &store::snapshot::SnapshotData,
    records: &[store::document::DocumentRecord],
    attachments: &[store::document::DocumentRecord],
    projects: &[conveyor_domain::Project],
) -> Result<PublicRows, SnapshotError> {
    fn rows<T>(
        section: &Value,
        key: &str,
        read: impl Fn(&Value) -> Option<T>,
    ) -> Result<Vec<T>, SnapshotError> {
        section
            .get(key)
            .and_then(Value::as_array)
            .and_then(|rows| rows.iter().map(read).collect())
            .ok_or_else(|| SnapshotError::UnreadableRow(key.to_owned()))
    }
    fn id(row: &Value) -> Option<Uuid> {
        row.get("id")?.as_str()?.parse().ok()
    }
    fn document(row: &Value) -> Option<(Uuid, chrono::DateTime<chrono::Utc>)> {
        let at = chrono::DateTime::parse_from_rfc3339(row.get("published_at")?.as_str()?).ok()?;
        Some((id(row)?, at.to_utc()))
    }
    // The snapshot lists documents of in-flight standalone projects too; the index lists
    // documents of test projects. The union is what the files show.
    let mut documents: HashMap<Uuid, chrono::DateTime<chrono::Utc>> = records
        .iter()
        .map(|record| Some((record.id, record.published_at?)))
        .collect::<Option<_>>()
        .ok_or_else(|| SnapshotError::UnreadableRow("outputs".to_owned()))?;
    documents.extend(rows(&data.artefacts, "documents", document)?);
    Ok(PublicRows {
        documents: documents.into_iter().collect(),
        attachments: attachments.iter().map(|row| row.id).collect(),
        projects: rows(&data.programme, "projects", id)?,
        programme_projects: projects.iter().map(|project| project.id).collect(),
        cards: rows(&data.work, "cards", id)?,
        capabilities: rows(&data.config, "capabilities", id)?,
    })
}

impl SiteView {
    /// Whether this view has a page for the published output `id`.
    pub fn shows_output(&self, id: Uuid) -> bool {
        self.records.iter().any(|record| record.id == id)
    }
}

/// Render ONE published output page for the live design route (conveyor#4715 P2).
///
/// [`site_view`] builds the view from the body-free published list; a page request reads only the
/// requested document's body ([`store::document::get_published_output_body_tx`], one unique-key
/// lookup) and renders that one page with the same renderer as the CLI pack, so the bytes are
/// identical. `Ok(None)` when `id` is not a published output this view serves (absent, private,
/// or outside the programme), or when its body was withdrawn after the view was checked.
pub async fn site_view_page(
    pool: &PgPool,
    view: &SiteView,
    id: Uuid,
) -> Result<Option<String>, SnapshotError> {
    let Some(record) = view.records.iter().find(|record| record.id == id) else {
        return Ok(None);
    };
    // The list is body-free; only the page of a replaced version has its body already.
    if record.body.is_some() {
        return Ok(render_output_page(
            record,
            &view.projects,
            &view.attachments,
            &view.names,
            &view.unlisted,
            &view.generated_at,
            view.commit.as_deref(),
        )?);
    }
    let mut tx = store::begin_scoped_read_only_for(pool, view.tenant, PAGE_READ_LIMIT).await?;
    let body = store::document::get_published_output_body_tx(&mut tx, view.tenant, id)
        .await
        .map_err(PublishOutputsError::from)?;
    tx.rollback().await?;
    // Only a byte-backed output has no body of its own.
    if body.is_none() && record.object_key.is_none() {
        return Ok(None);
    }
    let mut record = record.clone();
    record.body = body.map(|body| redact_text(&body));
    Ok(render_output_page(
        &record,
        &view.projects,
        &view.attachments,
        &view.names,
        &view.unlisted,
        &view.generated_at,
        view.commit.as_deref(),
    )?)
}

/// The programme's projects as CSV — the download for a reader who does not want the JSON.
///
/// Columns: `key,name,tranche,status,blocked_by,units_open,units_claimed,issues,plan`.
/// `blocked_by` names the declared dependencies that are not `closed`; unit counts come from the
/// committed issue registry the programme section carries; `plan` is the project's plan path.
/// Ordered by key, like the JSON.
pub(crate) fn programme_csv(programme: &Value) -> String {
    const HEADER: &str = "key,name,tranche,status,blocked_by,units_open,units_claimed,issues,plan";
    let empty = Vec::new();
    let projects = programme
        .get("projects")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let registry = programme
        .get("issue_registry")
        .and_then(|registry| registry.get("issues"))
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let by_number: HashMap<i64, &Value> = registry
        .iter()
        .filter_map(|issue| Some((issue.get("number")?.as_i64()?, issue)))
        .collect();
    let status_by_key: HashMap<&str, &str> = projects
        .iter()
        .filter_map(|project| {
            Some((
                project.get("key")?.as_str()?,
                project.get("status")?.as_str()?,
            ))
        })
        .collect();

    let mut out = String::from(HEADER);
    out.push('\n');
    for project in projects {
        let key = project
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let meta = project.get("meta").cloned().unwrap_or(Value::Null);
        let dependency_keys = |field: &str| -> Vec<String> {
            meta.get(field)
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|row| match row {
                            Value::String(key) => Some(key.trim().to_owned()),
                            Value::Object(map) => map
                                .get("to")
                                .or_else(|| map.get("project"))
                                .and_then(Value::as_str)
                                .map(|key| key.trim().to_owned()),
                            _ => None,
                        })
                        .filter(|key| !key.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        };
        let numbers: Vec<i64> = meta
            .get("issues")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(Value::as_i64).collect())
            .unwrap_or_default();

        let depends_on = dependency_keys("depends_on");
        let blocked_by: Vec<&str> = depends_on
            .iter()
            .map(String::as_str)
            .filter(|dependency| status_by_key.get(dependency).copied() != Some("closed"))
            .collect();
        let mut open = 0;
        let mut claimed = 0;
        for number in &numbers {
            let Some(issue) = by_number.get(number) else {
                continue;
            };
            if issue.get("state").and_then(Value::as_str) == Some("OPEN") {
                open += 1;
                let is_claimed = issue
                    .get("labels")
                    .and_then(Value::as_array)
                    .map(|labels| {
                        labels.iter().any(|label| {
                            label.get("name").and_then(Value::as_str) == Some("status:claimed")
                        })
                    })
                    .unwrap_or(false);
                if is_claimed {
                    claimed += 1;
                }
            }
        }
        let issues: Vec<String> = numbers.iter().map(|number| format!("#{number}")).collect();
        // The same safety net the JSON download applies: a project key, name, status or plan path
        // is free text and can carry a pasted credential or email.
        let fields = [
            redact_text(key),
            redact_text(
                project
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            ),
            redact_text(&meta.get("tranche").map(tranche_text).unwrap_or_default()),
            redact_text(
                project
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            ),
            redact_text(&blocked_by.join(";")),
            open.to_string(),
            claimed.to_string(),
            issues.join(";"),
            redact_text(meta.get("plan").and_then(Value::as_str).unwrap_or_default()),
        ];
        out.push_str(
            &fields
                .iter()
                .map(|field| csv_field(field))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

fn tranche_text(value: &Value) -> String {
    value
        .as_i64()
        .map(|number| number.to_string())
        .or_else(|| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// RFC 4180 quoting: a field with a comma, a quote or a newline is quoted and its quotes doubled.
fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

/// The newest published document's timestamp, or the empty-tenant constant.
#[cfg(test)]
fn generated_at(records: &[DocumentRecord]) -> String {
    records
        .iter()
        .map(|record| record.updated_at)
        .max()
        .map(|at| at.to_rfc3339())
        .unwrap_or_else(|| EMPTY_GENERATED_AT.to_owned())
}

/// Keep the rows whose project is part of the programme. A row with no project (a tenant-level
/// note the tenant chose to publish) stays: the filter removes fixtures, not orphans.
fn in_programme<T>(
    rows: Vec<T>,
    bound: &std::collections::HashSet<Uuid>,
    project_of: impl Fn(&T) -> Option<Uuid>,
) -> Vec<T> {
    rows.into_iter()
        .filter(|row| project_of(row).is_none_or(|id| bound.contains(&id)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=DFRESH.24 — a public row that the withdrawal check could not name fails the build.
    #[test]
    fn a_row_the_check_cannot_name_fails_the_build() {
        const ID: &str = "01890000-0000-7000-8000-000000000001";
        let none = || serde_json::json!({});
        let data = |documents: Value, cards: Value| store::snapshot::SnapshotData {
            programme: serde_json::json!({"projects": []}),
            organisation: none(),
            config: serde_json::json!({"capabilities": []}),
            work: serde_json::json!({"cards": cards}),
            msp: none(),
            artefacts: serde_json::json!({"documents": documents}),
            architecture: none(),
            compliance: none(),
            ops: none(),
            measure: none(),
            delivery: none(),
            proofs: none(),
            programme_health: none(),
            secrets: none(),
            report: store::public_report::PublicReport::default(),
        };
        let shown =
            |documents: Value, cards: Value| shown_rows(&data(documents, cards), &[], &[], &[]);
        let document = |at: Value| serde_json::json!([{"id": ID, "published_at": at}]);
        let good = document("2026-12-31T10:00:00.123456+00:00".into());
        let empty = || serde_json::json!([]);
        let rows = shown(good.clone(), serde_json::json!([{"id": ID}])).expect("readable rows");
        assert_eq!((rows.documents.len(), rows.cards.len()), (1, 1));

        for bad in [Value::Null, "yesterday".into(), 5.into()] {
            assert!(shown(document(bad.clone()), empty()).is_err(), "{bad}");
        }
        assert!(shown(serde_json::json!([{"id": ID}]), empty()).is_err());
        assert!(shown(Value::Null, empty()).is_err(), "no list of documents");
        assert!(shown(good, serde_json::json!([{"id": "a card"}])).is_err());
    }

    #[test]
    fn an_empty_tenant_has_a_constant_clock() {
        assert_eq!(generated_at(&[]), EMPTY_GENERATED_AT);
    }

    /// The download's shape: one header, one line per project, blockers and unit counts derived.
    #[test]
    fn the_programme_csv_names_the_blockers_and_counts_the_units() {
        let programme = serde_json::json!({
            "projects": [
                {"key": "A", "name": "Closed, with a comma", "status": "closed",
                 "meta": {"tranche": 1, "depends_on": [], "issues": [], "plan": "docs/a.md"}},
                {"key": "B", "name": "Draft", "status": "draft",
                 "meta": {"tranche": 2, "depends_on": ["A", {"to": "C", "kind": "needs"}],
                          "issues": [2, 3], "plan": "docs/b.md"}},
                {"key": "C", "name": "Also draft", "status": "draft",
                 "meta": {"tranche": 3, "depends_on": [], "issues": [], "plan": "docs/c.md"}},
            ],
            "issue_registry": {"issues": [
                {"number": 2, "state": "OPEN", "labels": [{"name": "status:claimed"}]},
                {"number": 3, "state": "CLOSED", "labels": []},
            ]},
        });
        let csv = programme_csv(&programme);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "key,name,tranche,status,blocked_by,units_open,units_claimed,issues,plan"
        );
        assert_eq!(lines.len(), 4, "header plus three projects");
        assert_eq!(
            lines[1], "A,\"Closed, with a comma\",1,closed,,0,0,,docs/a.md",
            "a comma is quoted; a closed dependency does not block"
        );
        assert_eq!(
            lines[2], "B,Draft,2,draft,C,1,1,#2;#3,docs/b.md",
            "only the unfinished dependency blocks; the open claimed unit counts"
        );
    }

    /// P2.1 of #382: an unbound project's page row and published documents are not public.
    #[test]
    fn an_unbound_project_is_not_public() {
        let t0 = Uuid::now_v7();
        let t1 = Uuid::now_v7();
        let bound: std::collections::HashSet<Uuid> = [t0, t1].into_iter().collect();
        let unbound = Uuid::now_v7();
        let rows = vec![
            (Some(t0), "the programme's own"),
            (Some(t1), "bound"),
            (Some(unbound), "a scratch fixture"),
            (None, "a tenant-level note"),
        ];
        let kept = in_programme(rows, &bound, |row| row.0);
        let names: Vec<&str> = kept.iter().map(|row| row.1).collect();
        assert_eq!(
            names,
            vec!["the programme's own", "bound", "a tenant-level note"],
            "an unbound project's row and its documents are filtered; orphan rows stay"
        );
    }
}
