//! `produce.package` — derive, scan and export the demo package (#2748).
//!
//! The package's own artifacts are the source of truth: films and their scenes, the selector
//! corpus, the file map, gaps, owner actions, consumer order and the readiness/e2e/next-version
//! blocks. The action validates every cross-artifact fact before writing anything, scans every
//! included document and file-map entry for credentials and private infrastructure, builds the
//! manifest and index documents, exports the file map as one deterministic ZIP through
//! `conveyor_zipstore::archive`, and records a `conveyor.delivery/1` delivery manifest over the
//! package documents. A drift, a secret or an oversized archive is refused with nothing written.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::deliver as delivery;
use conveyor_produce::package as pure;
use conveyor_store as store;

use crate::documents::actions::{DocumentOut, NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

/// The action's registered name.
const ACTION: &str = "produce.package";

/// What the caller asks `produce.package` to assemble.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageIn {
    /// The package name.
    pub name: String,
    /// The package version.
    pub version: String,
    /// The package date (ISO `YYYY-MM-DD`).
    pub date: String,
    /// The target duration of the package's films, in seconds.
    pub target_duration_seconds: u32,
    /// The public URL the package points at.
    pub live_url: String,
    /// The deployed revision SHA the package describes.
    pub deployed_sha: String,
    /// The selector totals the caller claims; must equal the selector corpus counts.
    pub selector_totals: SelectorTotalsIn,
    /// The stored document holding the selector corpus JSON.
    pub selector_corpus_document: Uuid,
    /// The films, each with its scenes and optional declared status summary.
    pub films: Vec<FilmIn>,
    /// The file-map entries, relative to the package root.
    #[serde(default)]
    pub file_map: Vec<FileMapEntryIn>,
    /// Shared files (also archived and mapped into the package root).
    #[serde(default)]
    pub shared_files: Vec<FileMapEntryIn>,
    /// The known gaps.
    #[serde(default)]
    pub gaps: Vec<GapIn>,
    /// The actions the package owner still has to take.
    #[serde(default)]
    pub owner_actions: Vec<OwnerActionIn>,
    /// The order a consumer should read the package in.
    #[serde(default)]
    pub consumer_order: Vec<String>,
    /// The readiness block (reasons must not cite stale counts or the wrong SHA).
    pub readiness: ReadinessIn,
    /// The end-to-end status block.
    pub e2e: E2eIn,
    /// The next-version block.
    pub next_version: NextVersionIn,
}

/// The declared selector totals.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectorTotalsIn {
    pub total: u32,
    pub proven: u32,
    pub pending: u32,
}

/// One film in the package.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmIn {
    /// The film's stable key.
    pub key: String,
    /// The persona the film addresses.
    pub persona: String,
    /// The role the film follows.
    pub role: String,
    /// The film title.
    pub title: String,
    /// The film duration, in seconds.
    pub duration_seconds: u32,
    /// The scenes, each with its status.
    pub scenes: Vec<SceneIn>,
    /// The caller's declared status counts; refused when they disagree with the scenes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_summary: Option<BTreeMap<String, u32>>,
}

/// One scene in a film.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneIn {
    /// The scene's stable id.
    pub id: String,
    /// The scene title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The scene status (`proven`, `pending`, …).
    pub status: String,
    /// The scene duration, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// One file-map entry: a relative path and either a stored document or inline content.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileMapEntryIn {
    /// The path relative to the package root.
    pub path: String,
    /// The stored document holding the bytes (mutually exclusive with `content`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// Inline text content (mutually exclusive with `document_id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// The inline content's MIME type; defaults to `text/plain`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// One gap in the package.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GapIn {
    pub key: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// One action the package owner still has to take.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnerActionIn {
    pub key: String,
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The readiness block.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadinessIn {
    pub status: String,
    #[serde(default)]
    pub reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deployed_sha: Option<String>,
}

/// The end-to-end block.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct E2eIn {
    pub status: String,
    #[serde(default)]
    pub checks: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// The next-version block.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NextVersionIn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub items: Vec<String>,
}

/// What the caller gets back: the stored package documents and their hashes.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PackageOut {
    /// The stored manifest document.
    pub manifest_document_id: Uuid,
    /// The manifest body's content hash.
    pub manifest_content_hash: String,
    /// The stored index document.
    pub index_document_id: Uuid,
    /// The index body's content hash.
    pub index_content_hash: String,
    /// The downloadable ZIP export document.
    pub zip_document_id: Uuid,
    /// The ZIP bytes' sha256.
    pub zip_content_hash: String,
    /// The ZIP byte length.
    pub zip_size_bytes: i64,
    /// The stored `conveyor.delivery/1` delivery manifest document.
    pub delivery_manifest_document_id: Uuid,
    /// The delivery manifest's source hash.
    pub delivery_source_hash: String,
    /// Findings the scan recorded (always zero on success).
    pub scan_findings: u32,
}

#[crate::action(
    name = "produce.package",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = false,
    timeout_ms = 60_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_package(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PackageIn,
) -> Result<PackageOut, ActionError> {
    validate_identity(&input)?;
    let manifest_films = validate_films(&input.films)?;
    validate_blocks(&input)?;

    let lists: [(&str, &[FileMapEntryIn], bool); 2] = [
        ("file_map", input.file_map.as_slice(), false),
        ("shared_files", input.shared_files.as_slice(), true),
    ];
    validate_file_paths(&lists)?;

    // The selector corpus is a package document; read it and derive the counts from its entries.
    let (corpus_record, corpus_bytes, _corpus_type, _corpus_hash) = load_source_document(
        &mut *tx,
        &ctx,
        input.selector_corpus_document,
        "selector_corpus_document",
        "the selector corpus",
    )
    .await?;
    let corpus_text = String::from_utf8_lossy(&corpus_bytes).into_owned();
    let derived_totals = pure::parse_selector_corpus(&corpus_text).map_err(|error| {
        invalid(
            "selector_corpus_document",
            "invalid_corpus",
            format!("the selector corpus document is not a valid corpus: {error}"),
        )
    })?;
    let declared_totals = pure::SelectorTotals {
        total: input.selector_totals.total,
        proven: input.selector_totals.proven,
        pending: input.selector_totals.pending,
    };
    if declared_totals != derived_totals {
        return Err(invalid(
            "selector_totals",
            "selector_count_mismatch",
            format!(
                "declared total={} proven={} pending={} disagree with the selector corpus \
                 total={} proven={} pending={}",
                declared_totals.total,
                declared_totals.proven,
                declared_totals.pending,
                derived_totals.total,
                derived_totals.proven,
                derived_totals.pending
            ),
        ));
    }

    // Readiness drift: the prose may not cite a stale count or an older deployed SHA.
    if let Some(ready_sha) = input.readiness.deployed_sha.as_deref()
        && ready_sha.trim() != input.deployed_sha.trim()
    {
        return Err(invalid(
            "readiness.deployed_sha",
            "stale_deployed_sha",
            format!(
                "readiness cites `{}` but the package deploys `{}`",
                ready_sha.trim(),
                input.deployed_sha.trim()
            ),
        ));
    }
    if let Some(stale) = pure::readiness_stale_counts(&input.readiness.reasons, derived_totals)
        .into_iter()
        .next()
    {
        return Err(invalid(
            &format!("readiness.reasons[{}]", stale.index),
            "stale_count",
            format!(
                "readiness reason cites {} but the selector corpus gives {}",
                stale.claimed, stale.actual
            ),
        ));
    }
    if let Some((index, token)) =
        pure::readiness_stale_sha(&input.readiness.reasons, &input.deployed_sha)
    {
        return Err(invalid(
            &format!("readiness.reasons[{index}]"),
            "stale_deployed_sha",
            format!(
                "readiness reason cites deployed SHA `{token}` but the package deploys `{}`",
                input.deployed_sha.trim()
            ),
        ));
    }

    // Resolve every file-map entry to its bytes, hash and size, and scan it.
    let mut file_map: Vec<pure::FileEntry> = Vec::new();
    let mut file_bytes: Vec<Vec<u8>> = Vec::new();
    let mut file_records: Vec<Option<store::document::DocumentRecord>> = Vec::new();
    let mut findings: Vec<pure::Finding> = Vec::new();
    findings.extend(pure::scan("selector_corpus_document", &corpus_text));
    let mut total_file_bytes: usize = 0;
    for (list_name, entries, shared) in lists {
        for (index, entry) in entries.iter().enumerate() {
            let field = format!("{list_name}[{index}]");
            let (record, bytes, content_type, content_hash, document_id) =
                if let Some(document_id) = entry.document_id {
                    let (record, bytes, content_type, content_hash) = load_source_document(
                        &mut *tx,
                        &ctx,
                        document_id,
                        &format!("{field}.document_id"),
                        &format!("file-map entry `{}`", entry.path),
                    )
                    .await?;
                    (
                        Some(record),
                        bytes,
                        content_type,
                        content_hash,
                        Some(document_id.to_string()),
                    )
                } else if let Some(content) = entry.content.as_deref() {
                    let bytes = content.as_bytes().to_vec();
                    let content_type = entry
                        .content_type
                        .clone()
                        .unwrap_or_else(|| "text/plain".to_owned());
                    let content_hash = pure::sha256_hex(&bytes);
                    (None, bytes, content_type, content_hash, None)
                } else {
                    return Err(invalid(
                        &format!("{field}.document_id"),
                        "required",
                        "a file-map entry needs a document_id or inline content",
                    ));
                };
            let size_bytes = i64::try_from(bytes.len()).map_err(|_| {
                invalid(
                    &format!("{field}.content"),
                    "too_large",
                    format!("file-map entry `{}` is too large to record", entry.path),
                )
            })?;
            // Scan text entries only; binary media (an MP4 film) is not decoded as lossy UTF-8
            // and cannot false-positive on the secret/private-reference regexes.
            findings.extend(pure::scan_bytes(&entry.path, &content_type, &bytes));
            total_file_bytes = total_file_bytes.saturating_add(bytes.len());
            if pure::archive_too_large(total_file_bytes) {
                return Err(archive_too_large_refusal(total_file_bytes));
            }
            file_map.push(pure::FileEntry {
                path: entry.path.clone(),
                document_id,
                content_type,
                size_bytes,
                content_hash,
                shared,
            });
            file_bytes.push(bytes);
            file_records.push(record);
        }
    }
    let package_text = package_text(&input);
    findings.extend(pure::scan("package", &package_text));
    if !findings.is_empty() {
        return Err(scan_refusal(&findings));
    }

    // Build and size-check the archive before any row is written.
    let archive_pairs = pure::archive_spec(&file_map, &file_bytes);
    let archive = conveyor_zipstore::archive(&archive_pairs).map_err(|part| {
        invalid(
            "archive",
            "archive_part_too_large",
            format!("archive part `{part}` does not fit ZIP32"),
        )
    })?;
    let archive_hash = pure::sha256_hex(&archive);
    if pure::archive_too_large(archive.len()) {
        return Err(archive_too_large_refusal(archive.len()));
    }

    let scan_report = pure::ScanReport {
        findings: Vec::new(),
        scanned_entries: file_map.len() + 2,
    };
    let shared_files: Vec<String> = input
        .shared_files
        .iter()
        .map(|entry| entry.path.clone())
        .collect();
    let manifest = pure::Manifest::new(
        input.name.clone(),
        input.version.clone(),
        input.date.clone(),
        input.target_duration_seconds,
        input.live_url.clone(),
        input.deployed_sha.clone(),
        input.selector_corpus_document.to_string(),
        derived_totals,
        manifest_films,
        file_map,
        shared_files,
        input
            .gaps
            .iter()
            .map(|gap| pure::Gap {
                key: gap.key.clone(),
                summary: gap.summary.clone(),
                severity: gap.severity.clone(),
                owner: gap.owner.clone(),
                status: gap.status.clone(),
            })
            .collect(),
        input
            .owner_actions
            .iter()
            .map(|action| pure::OwnerAction {
                key: action.key.clone(),
                action: action.action.clone(),
                owner: action.owner.clone(),
                due: action.due.clone(),
                status: action.status.clone(),
            })
            .collect(),
        input.consumer_order.clone(),
        pure::Readiness {
            status: input.readiness.status.clone(),
            reasons: input.readiness.reasons.clone(),
            deployed_sha: input.readiness.deployed_sha.clone(),
        },
        pure::E2e {
            status: input.e2e.status.clone(),
            checks: input.e2e.checks.clone(),
            notes: input.e2e.notes.clone(),
        },
        pure::NextVersion {
            title: input.next_version.title.clone(),
            items: input.next_version.items.clone(),
        },
        scan_report,
    );
    let manifest_body = pure::body_json(&manifest);
    let manifest_hash = pure::sha256_hex(manifest_body.as_bytes());
    let manifest_size = i64::try_from(manifest_body.len()).unwrap_or(i64::MAX);
    let index_body = pure::index_markdown(&manifest);
    let index_hash = pure::sha256_hex(index_body.as_bytes());
    let index_size = i64::try_from(index_body.len()).unwrap_or(i64::MAX);

    // Persist: manifest, index, ZIP and the delivery manifest over the package documents.
    let manifest_record = create_body_document(
        &mut *tx,
        &ctx,
        format!("{} package manifest", input.name),
        manifest_body,
        manifest_hash.clone(),
        "package-manifest",
        serde_json::json!({
            "schema": pure::SCHEMA,
            "package": input.name.clone(),
            "version": input.version.clone(),
            "file_count": manifest.file_map.len(),
            "scan_findings": 0,
            "content_type": "application/json",
            "size_bytes": manifest_size,
        }),
    )
    .await?;
    let index_record = create_body_document(
        &mut *tx,
        &ctx,
        format!("{} package index", input.name),
        index_body,
        index_hash.clone(),
        "package-index",
        serde_json::json!({
            "schema": pure::SCHEMA,
            "package": input.name.clone(),
            "version": input.version.clone(),
            "content_type": "text/markdown",
            "size_bytes": index_size,
        }),
    )
    .await?;
    let archive_size = i64::try_from(archive.len()).unwrap_or(i64::MAX);
    let zip_title = format!("{} package archive", input.name);
    let (zip_document, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title: zip_title.as_str(),
            content_type: "application/zip",
            kind: "export",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: Some("package-archive".to_owned()),
            unit: None,
            meta: Some(serde_json::json!({
                "schema": pure::SCHEMA,
                "package": input.name.clone(),
                "version": input.version.clone(),
            })),
        },
        archive,
    )
    .await?;
    let zip_id = Uuid::parse_str(&zip_document.id).map_err(|error| {
        tracing::error!(%error, "produce.package: parse the stored zip document id");
        ActionError::internal()
    })?;
    let zip_hash = zip_document.content_hash.clone().unwrap_or(archive_hash);

    let mut delivery_entries = Vec::new();
    let mut seen_documents = BTreeSet::new();
    push_delivery_record(&mut delivery_entries, &mut seen_documents, &corpus_record);
    for record in file_records.iter().flatten() {
        push_delivery_record(&mut delivery_entries, &mut seen_documents, record);
    }
    push_delivery_record(&mut delivery_entries, &mut seen_documents, &manifest_record);
    push_delivery_record(&mut delivery_entries, &mut seen_documents, &index_record);
    if seen_documents.insert(zip_id) {
        delivery_entries.push(delivery_entry_out(&zip_document));
    }
    let delivery_manifest = delivery::build(
        Some(format!("{} delivery manifest", input.name)),
        Some(format!("Package {} version {}", input.name, input.version)),
        chrono::Utc::now().to_rfc3339(),
        delivery_entries,
    );
    let delivery_body = delivery::body_json(&delivery_manifest);
    let delivery_hash = pure::sha256_hex(delivery_body.as_bytes());
    let delivery_size = i64::try_from(delivery_body.len()).unwrap_or(i64::MAX);
    let delivery_record = create_body_document(
        &mut *tx,
        &ctx,
        format!("{} delivery manifest", input.name),
        delivery_body,
        delivery_hash,
        "delivery-manifest",
        serde_json::json!({
            "schema": delivery::SCHEMA,
            "source_hash": delivery_manifest.source_hash.clone(),
            "entry_count": delivery_manifest.entries.len(),
            "content_type": "application/json",
            "size_bytes": delivery_size,
        }),
    )
    .await?;

    Ok(PackageOut {
        manifest_document_id: manifest_record.id,
        manifest_content_hash: manifest_hash,
        index_document_id: index_record.id,
        index_content_hash: index_hash,
        zip_document_id: zip_id,
        zip_content_hash: zip_hash,
        zip_size_bytes: archive_size,
        delivery_manifest_document_id: delivery_record.id,
        delivery_source_hash: delivery_manifest.source_hash,
        scan_findings: 0,
    })
}

/// Validate the package identity's required scalar fields.
fn validate_identity(input: &PackageIn) -> Result<(), ActionError> {
    for (field, value) in [
        ("name", input.name.as_str()),
        ("version", input.version.as_str()),
        ("date", input.date.as_str()),
        ("live_url", input.live_url.as_str()),
        ("deployed_sha", input.deployed_sha.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(invalid(
                field,
                "required",
                format!("{field} must not be empty"),
            ));
        }
    }
    if input.target_duration_seconds == 0 {
        return Err(invalid(
            "target_duration_seconds",
            "invalid_value",
            "the target duration must be at least one second",
        ));
    }
    if !input.live_url.starts_with("http://") && !input.live_url.starts_with("https://") {
        return Err(invalid(
            "live_url",
            "invalid_url",
            "the live URL must be an http or https URL",
        ));
    }
    Ok(())
}

/// Validate the films and derive each film's status summary from its scenes.
fn validate_films(films: &[FilmIn]) -> Result<Vec<pure::Film>, ActionError> {
    if films.is_empty() {
        return Err(invalid(
            "films",
            "too_few",
            "a package carries at least one film",
        ));
    }
    let mut seen_keys = BTreeSet::new();
    let mut out = Vec::with_capacity(films.len());
    for (index, film) in films.iter().enumerate() {
        for (field, value) in [
            ("key", film.key.as_str()),
            ("persona", film.persona.as_str()),
            ("role", film.role.as_str()),
            ("title", film.title.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(
                    &format!("films[{index}].{field}"),
                    "required",
                    format!("film field `{field}` must not be empty"),
                ));
            }
        }
        if !seen_keys.insert(film.key.clone()) {
            return Err(invalid(
                &format!("films[{index}].key"),
                "duplicate_key",
                format!("film key `{}` appears more than once", film.key),
            ));
        }
        let mut scenes = Vec::with_capacity(film.scenes.len());
        let mut statuses = Vec::with_capacity(film.scenes.len());
        for (scene_index, scene) in film.scenes.iter().enumerate() {
            if scene.id.trim().is_empty() {
                return Err(invalid(
                    &format!("films[{index}].scenes[{scene_index}].id"),
                    "required",
                    "a scene needs an id",
                ));
            }
            let status = scene.status.trim();
            if status.is_empty() {
                return Err(invalid(
                    &format!("films[{index}].scenes[{scene_index}].status"),
                    "required",
                    "a scene needs a non-empty status",
                ));
            }
            statuses.push(status);
            scenes.push(pure::Scene {
                id: scene.id.clone(),
                title: scene.title.clone(),
                status: status.to_owned(),
                duration_seconds: scene.duration_seconds,
            });
        }
        let derived = pure::derive_status_summary(statuses.iter().copied());
        if let Some(declared) = &film.status_summary {
            let keys: BTreeSet<&String> = declared.keys().chain(derived.keys()).collect();
            for key in keys {
                let want = declared.get(key).copied().unwrap_or(0);
                let got = derived.get(key).copied().unwrap_or(0);
                if want != got {
                    return Err(invalid(
                        &format!("films[{index}].status_summary.{key}"),
                        "status_summary_mismatch",
                        format!(
                            "film `{}` declares status `{key}` as {want} but its scenes give {got}",
                            film.key
                        ),
                    ));
                }
            }
        }
        out.push(pure::Film {
            key: film.key.clone(),
            persona: film.persona.clone(),
            role: film.role.clone(),
            title: film.title.clone(),
            duration_seconds: film.duration_seconds,
            scenes,
            status_summary: derived,
        });
    }
    Ok(out)
}

/// Validate the non-document blocks' basic shapes.
fn validate_blocks(input: &PackageIn) -> Result<(), ActionError> {
    for (index, item) in input.consumer_order.iter().enumerate() {
        if item.trim().is_empty() {
            return Err(invalid(
                &format!("consumer_order[{index}]"),
                "required",
                "a consumer-order entry must not be empty",
            ));
        }
    }
    for (index, gap) in input.gaps.iter().enumerate() {
        if gap.key.trim().is_empty() {
            return Err(invalid(
                &format!("gaps[{index}].key"),
                "required",
                "a gap needs a key",
            ));
        }
        if gap.summary.trim().is_empty() {
            return Err(invalid(
                &format!("gaps[{index}].summary"),
                "required",
                "a gap needs a summary",
            ));
        }
    }
    for (index, owner_action) in input.owner_actions.iter().enumerate() {
        if owner_action.key.trim().is_empty() {
            return Err(invalid(
                &format!("owner_actions[{index}].key"),
                "required",
                "an owner action needs a key",
            ));
        }
        if owner_action.action.trim().is_empty() {
            return Err(invalid(
                &format!("owner_actions[{index}].action"),
                "required",
                "an owner action needs an action text",
            ));
        }
    }
    Ok(())
}

/// Pre-validate every file-map path and entry shape before any document is read.
fn validate_file_paths(lists: &[(&str, &[FileMapEntryIn], bool)]) -> Result<(), ActionError> {
    let mut seen_paths = BTreeSet::new();
    for (list_name, entries, _shared) in lists {
        for (index, entry) in entries.iter().enumerate() {
            let field = format!("{list_name}[{index}]");
            if let Err(error) = pure::validate_path(&entry.path) {
                return Err(invalid(
                    &format!("{field}.path"),
                    error.code(),
                    format!("file-map entry `{}` is refused: {error}", entry.path),
                ));
            }
            if !seen_paths.insert(entry.path.clone()) {
                return Err(invalid(
                    &format!("{field}.path"),
                    "duplicate_path",
                    format!("file-map path `{}` appears more than once", entry.path),
                ));
            }
            if entry.document_id.is_some() == entry.content.is_some() {
                let code = if entry.document_id.is_some() {
                    "invalid_value"
                } else {
                    "required"
                };
                return Err(invalid(
                    &format!("{field}.document_id"),
                    code,
                    "a file-map entry supplies exactly one of document_id and inline content",
                ));
            }
        }
    }
    Ok(())
}

/// The package-level text the scanner reads beside the stored documents.
fn package_text(input: &PackageIn) -> String {
    let mut text = String::new();
    for value in [
        input.name.as_str(),
        input.version.as_str(),
        input.date.as_str(),
        input.live_url.as_str(),
        input.deployed_sha.as_str(),
    ] {
        text.push_str(value);
        text.push('\n');
    }
    for film in &input.films {
        for value in [&film.key, &film.persona, &film.role, &film.title] {
            text.push_str(value);
            text.push('\n');
        }
        for scene in &film.scenes {
            text.push_str(&scene.id);
            text.push(' ');
            text.push_str(&scene.status);
            if let Some(title) = &scene.title {
                text.push(' ');
                text.push_str(title);
            }
            text.push('\n');
        }
    }
    for gap in &input.gaps {
        text.push_str(&gap.key);
        text.push(' ');
        text.push_str(&gap.summary);
        for value in [&gap.severity, &gap.owner, &gap.status]
            .into_iter()
            .flatten()
        {
            text.push(' ');
            text.push_str(value);
        }
        text.push('\n');
    }
    for action in &input.owner_actions {
        text.push_str(&action.key);
        text.push(' ');
        text.push_str(&action.action);
        for value in [&action.owner, &action.due, &action.status]
            .into_iter()
            .flatten()
        {
            text.push(' ');
            text.push_str(value);
        }
        text.push('\n');
    }
    for item in &input.consumer_order {
        text.push_str(item);
        text.push('\n');
    }
    text.push_str(&input.readiness.status);
    text.push('\n');
    text.push_str(&input.e2e.status);
    text.push('\n');
    if let Some(title) = &input.next_version.title {
        text.push_str(title);
        text.push('\n');
    }
    for reason in &input.readiness.reasons {
        text.push_str(reason);
        text.push('\n');
    }
    if let Some(notes) = &input.e2e.notes {
        text.push_str(notes);
        text.push('\n');
    }
    for check in &input.e2e.checks {
        text.push_str(check);
        text.push('\n');
    }
    for item in &input.next_version.items {
        text.push_str(item);
        text.push('\n');
    }
    text
}

/// Read one active tenant document's bytes, body and content hash.
async fn load_source_document(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    field: &str,
    label: &str,
) -> Result<(store::document::DocumentRecord, Vec<u8>, String, String), ActionError> {
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %id, "produce.package: read a document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            invalid(
                field,
                "missing_document",
                format!("{label} names document {id} that does not exist in this tenant"),
            )
        })?;
    if record.status != "active" {
        return Err(invalid(
            field,
            "not_active",
            format!("{label} names document {id} with status {}", record.status),
        ));
    }
    if record.object_key.is_some() {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, id, ACTION).await?;
        Ok((
            record,
            loaded.bytes,
            loaded.content_type,
            loaded.content_hash,
        ))
    } else if let Some(body) = record.body.clone() {
        let bytes = body.into_bytes();
        let actual = pure::sha256_hex(&bytes);
        let content_hash = match record.content_hash.as_deref() {
            Some(stored) if stored != actual => {
                return Err(ActionError::new(
                    500,
                    "internal",
                    "the stored document body does not match its content hash",
                ));
            }
            Some(stored) => stored.to_owned(),
            None => actual,
        };
        let content_type = record
            .meta
            .get("content_type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("text/markdown")
            .to_owned();
        Ok((record, bytes, content_type, content_hash))
    } else {
        Err(invalid(
            field,
            "no_content",
            format!("{label} names document {id} that has neither bytes nor a text body"),
        ))
    }
}

/// Store a body-backed package document with its `created` revision.
async fn create_body_document(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: String,
    body: String,
    content_hash: String,
    category: &str,
    meta: serde_json::Value,
) -> Result<store::document::DocumentRecord, ActionError> {
    let recorded_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let record = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title,
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: Some(category.to_owned()),
            unit: None,
            created_by: recorded_by,
            updated_by: recorded_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "produce.package: create the {category} document");
        ActionError::internal()
    })?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &record,
        "created",
        recorded_by,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "produce.package: append a document revision");
        ActionError::internal()
    })?;
    Ok(record)
}

/// One delivery-manifest entry from a stored document row.
fn delivery_entry(record: &store::document::DocumentRecord) -> delivery::Entry {
    delivery::Entry {
        document_id: record.id.to_string(),
        title: record.title.clone(),
        kind: record.kind.clone(),
        category: record.category.clone(),
        content_type: record
            .meta
            .get("content_type")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        size_bytes: record
            .meta
            .get("size_bytes")
            .and_then(serde_json::Value::as_i64),
        content_hash: record.content_hash.clone(),
        status: record.status.clone(),
    }
}

/// Append one record's entry unless this document id was already listed.
fn push_delivery_record(
    entries: &mut Vec<delivery::Entry>,
    seen: &mut BTreeSet<Uuid>,
    record: &store::document::DocumentRecord,
) {
    if seen.insert(record.id) {
        entries.push(delivery_entry(record));
    }
}

/// One delivery-manifest entry from the stored ZIP document's output row.
fn delivery_entry_out(document: &DocumentOut) -> delivery::Entry {
    delivery::Entry {
        document_id: document.id.clone(),
        title: document.title.clone(),
        kind: document.kind.clone(),
        category: document.category.clone(),
        content_type: document.content_type.clone(),
        size_bytes: document.size_bytes,
        content_hash: document.content_hash.clone(),
        status: document.status.clone(),
    }
}

/// The typed 413 for a package larger than the aligned archive ceiling.
fn archive_too_large_refusal(size_bytes: usize) -> ActionError {
    let detail = format!(
        "produce.package: the package is {size_bytes} bytes; the archive cap is {} bytes, so no \
         manifest, index or archive was written; split the package or export the oversized \
         member separately",
        pure::MAX_PACKAGE_BYTES
    );
    ActionError::new(413, "payload_too_large", detail.clone()).with_errors(vec![FieldError {
        field: "archive".to_owned(),
        code: "payload_too_large".to_owned(),
        detail,
    }])
}

/// A refusal over the scan's typed findings.
fn scan_refusal(findings: &[pure::Finding]) -> ActionError {
    let errors: Vec<FieldError> = findings
        .iter()
        .map(|finding| FieldError {
            field: finding.entry.clone(),
            code: finding.category.clone(),
            detail: format!(
                "produce.package: {} finding `{}` in entry `{}` line {}; nothing was written",
                finding.category, finding.rule, finding.entry, finding.line
            ),
        })
        .collect();
    ActionError::new(
        422,
        "package_scan_failed",
        format!(
            "produce.package: {} secret or private-reference finding(s); nothing was written",
            findings.len()
        ),
    )
    .with_errors(errors)
}

/// A 422 naming the offending field, entry and code in both the envelope and the field detail.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    let message = format!("produce.package: {field} ({code}): {}", detail.into());
    ActionError::new(422, "action-invalid-input", message.clone()).with_errors(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: message,
    }])
}
