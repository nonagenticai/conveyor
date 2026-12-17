#![forbid(unsafe_code)]
//! Sources, their extracted passages and the derived seven-state transformation chain
//! (conveyor#2671; `docs/design/STUDIO-SPEC.md` § Sources and retrieval).
//!
//! The chain is **derived** from what is recorded — the source row, its passages, the published
//! pack membership, the capability pin and the run context manifest — so an imported source that
//! no person reviewed or no pack published can never appear as reviewed, published or included.
//! Nothing here stores a mutable state flag.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

/// The seven achievements the transformation chain names, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceChain {
    /// The source job succeeded / the source row was imported.
    pub imported: bool,
    /// Parsing preserved the content and passages exist.
    pub extracted: bool,
    /// A person checked the extracted passages.
    pub reviewed: bool,
    /// A published pack release names the source.
    pub published: bool,
    /// A capability pins that published pack for this job.
    pub eligible: bool,
    /// A retrieval returned the source for a query.
    pub retrieved: bool,
    /// The source was included in a compiled call's context manifest.
    pub included: bool,
}

/// One source row as stored.
#[derive(Clone, Debug, FromRow)]
pub struct SourceRow {
    /// Row id.
    pub id: Uuid,
    /// Tenant-unique source key.
    pub key: String,
    /// Human title.
    pub title: String,
    /// `document | url | text | lesson | pack`.
    pub kind: String,
    /// Media type, when known.
    pub media_type: Option<String>,
    /// Provenance object (file, URL, upstream job, …).
    pub origin: Value,
    /// Licence, when known.
    pub licence: Option<String>,
    /// Named verifier, when assigned.
    pub verifier: Option<String>,
    /// Next review date, when scheduled.
    pub next_review_at: Option<DateTime<Utc>>,
    /// When the source was imported.
    pub imported_at: Option<DateTime<Utc>>,
    /// The importing principal, when known.
    pub imported_by: Option<Uuid>,
    /// When extraction finished.
    pub extracted_at: Option<DateTime<Utc>>,
    /// `pending | extracted | failed`.
    pub extraction_state: String,
    /// The extraction failure, when failed.
    pub extraction_error: Option<String>,
    /// When the source review completed.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// The reviewing person, when known.
    pub reviewed_by: Option<Uuid>,
    /// Free-form structured detail.
    pub meta: Value,
    /// Row version.
    pub version: i64,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed.
    pub updated_at: DateTime<Utc>,
}

/// One extracted passage.
#[derive(Clone, Debug, FromRow)]
pub struct SourcePassageRow {
    /// Row id.
    pub id: Uuid,
    /// The source it came from.
    pub source_id: Uuid,
    /// 0-based order within the source.
    pub ordinal: i32,
    /// Page/section locator.
    pub locator: String,
    /// The preserved content.
    pub content: String,
    /// `extracted | failed | duplicate`.
    pub extract_state: String,
    /// `unreviewed | reviewed | rejected`.
    pub review_state: String,
    /// The reviewing person, when reviewed.
    pub reviewed_by: Option<Uuid>,
    /// When reviewed.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// Whether the passage is enabled for retrieval.
    pub enabled: bool,
    /// Free-form structured detail.
    pub meta: Value,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed.
    pub updated_at: DateTime<Utc>,
}

/// One source with its passages and derived chain.
#[derive(Clone, Debug)]
pub struct SourceView {
    /// The source.
    pub source: SourceRow,
    /// Its extracted passages, in ordinal order.
    pub passages: Vec<SourcePassageRow>,
    /// The seven-state chain.
    pub chain: SourceChain,
}

/// The outcome of checking a retrieval hit against the local source/passage state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HitAdmission {
    /// `included` or `excluded`.
    pub decision: String,
    /// Why the entry was included or excluded.
    pub reason: String,
    /// Whether a retained local passage holds the content for reconstruction.
    pub retained: bool,
    /// The local source the hit resolved to, when any.
    pub source_id: Option<Uuid>,
    /// The local passage the hit resolved to, when any.
    pub passage_id: Option<Uuid>,
}

/// The lesson statement projected into the source read model on promotion.
#[derive(Clone, Debug)]
pub struct LessonSourceDraft {
    /// Tenant-unique source key (`lesson/{lesson_id}`).
    pub key: String,
    /// Human title for the source.
    pub title: String,
    /// The lesson statement, kept verbatim as the passage content.
    pub statement: String,
    /// Provenance naming the lesson and the governed-asset draft.
    pub origin: Value,
    /// Structured detail carried on the source row.
    pub meta: Value,
    /// The reviewing person, when known.
    pub reviewer: Option<Uuid>,
}

/// Upsert the `source(kind = 'lesson')` row and its one ordinal-0 enabled reviewed passage.
///
/// Runs in the caller's transaction so the source, passage, governed asset and lesson state
/// commit together. Re-promoting the same lesson updates the existing source and passage in
/// place; no pack or capability pin is written here — publication stays a separate gate.
pub async fn upsert_lesson_source_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    draft: &LessonSourceDraft,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO source AS s
             (tenant_id, key, title, kind, origin, imported_at, imported_by,
              extracted_at, extraction_state, reviewed_at, reviewed_by, meta)
         VALUES ($1, $2, $3, 'lesson', $4, now(), $5, now(), 'extracted', now(), $5, $6)
         ON CONFLICT (tenant_id, key) DO UPDATE SET
             title = EXCLUDED.title,
             kind = 'lesson',
             origin = EXCLUDED.origin,
             imported_at = COALESCE(s.imported_at, EXCLUDED.imported_at),
             imported_by = COALESCE(s.imported_by, EXCLUDED.imported_by),
             extracted_at = COALESCE(s.extracted_at, EXCLUDED.extracted_at),
             extraction_state = 'extracted',
             extraction_error = NULL,
             reviewed_at = COALESCE(s.reviewed_at, EXCLUDED.reviewed_at),
             reviewed_by = COALESCE(s.reviewed_by, EXCLUDED.reviewed_by),
             meta = EXCLUDED.meta,
             version = s.version + 1,
             updated_at = now()
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(&draft.key)
    .bind(&draft.title)
    .bind(&draft.origin)
    .bind(draft.reviewer)
    .bind(&draft.meta)
    .fetch_one(&mut *conn)
    .await?;
    let passage_id: Uuid = sqlx::query_scalar(
        "INSERT INTO source_passage AS p
             (tenant_id, source_id, ordinal, locator, content, extract_state, review_state,
              reviewed_by, reviewed_at, enabled, meta)
         VALUES ($1, $2, 0, 'statement', $3, 'extracted', 'reviewed', $4, now(), true, $5)
         ON CONFLICT (source_id, ordinal) DO UPDATE SET
             locator = EXCLUDED.locator,
             content = EXCLUDED.content,
             extract_state = 'extracted',
             review_state = 'reviewed',
             reviewed_by = COALESCE(EXCLUDED.reviewed_by, p.reviewed_by),
             reviewed_at = COALESCE(p.reviewed_at, EXCLUDED.reviewed_at),
             enabled = true,
             meta = EXCLUDED.meta,
             updated_at = now()
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .bind(&draft.statement)
    .bind(draft.reviewer)
    .bind(&draft.meta)
    .fetch_one(&mut *conn)
    .await?;
    Ok((source_id, passage_id))
}

const SOURCE_COLUMNS: &str = "id, key, title, kind, media_type, origin, licence, verifier, \
     next_review_at, imported_at, imported_by, extracted_at, extraction_state, extraction_error, \
     reviewed_at, reviewed_by, meta, version, created_at, updated_at";

const PASSAGE_COLUMNS: &str = "id, source_id, ordinal, locator, content, extract_state, \
     review_state, reviewed_by, reviewed_at, enabled, meta, created_at, updated_at";

/// One source by id, with its passages and derived chain.
pub async fn get_source_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    capability_id: Option<Uuid>,
    run_id: Option<Uuid>,
) -> Result<Option<SourceView>, sqlx::Error> {
    let source: Option<SourceRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {SOURCE_COLUMNS} FROM source WHERE tenant_id = $1 AND id = $2"
    )))
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(source) = source else {
        return Ok(None);
    };
    build_view(conn, tenant, source, capability_id, run_id)
        .await
        .map(Some)
}

/// One page of sources, newest first.
pub async fn list_sources_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
    capability_id: Option<Uuid>,
    run_id: Option<Uuid>,
) -> Result<Vec<SourceView>, sqlx::Error> {
    let rows: Vec<SourceRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {SOURCE_COLUMNS}
           FROM source
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR kind = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    )))
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(cursor.map(|c| c.0))
    .bind(cursor.map(|c| c.1))
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    let mut views = Vec::with_capacity(rows.len());
    for source in rows {
        views.push(build_view(conn, tenant, source, capability_id, run_id).await?);
    }
    Ok(views)
}

async fn build_view(
    conn: &mut PgConnection,
    tenant: TenantId,
    source: SourceRow,
    capability_id: Option<Uuid>,
    run_id: Option<Uuid>,
) -> Result<SourceView, sqlx::Error> {
    let passages: Vec<SourcePassageRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {PASSAGE_COLUMNS}
           FROM source_passage
          WHERE tenant_id = $1 AND source_id = $2
          ORDER BY ordinal, id"
    )))
    .bind(tenant.as_uuid())
    .bind(source.id)
    .fetch_all(&mut *conn)
    .await?;
    let chain = derive_chain(conn, tenant, &source, &passages, capability_id, run_id).await?;
    Ok(SourceView {
        source,
        passages,
        chain,
    })
}

/// Derive the seven states from the recorded rows.
pub async fn derive_chain(
    conn: &mut PgConnection,
    tenant: TenantId,
    source: &SourceRow,
    passages: &[SourcePassageRow],
    capability_id: Option<Uuid>,
    run_id: Option<Uuid>,
) -> Result<SourceChain, sqlx::Error> {
    let imported = source.imported_at.is_some();
    let extracted = source.extracted_at.is_some()
        || source.extraction_state == "extracted"
        || passages
            .iter()
            .any(|passage| passage.extract_state == "extracted");
    let enabled: Vec<&SourcePassageRow> =
        passages.iter().filter(|passage| passage.enabled).collect();
    let reviewed = source.reviewed_at.is_some()
        || (!enabled.is_empty()
            && enabled
                .iter()
                .all(|passage| passage.review_state == "reviewed"));

    let published: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM source_pack_member member
               JOIN source_pack pack
                 ON pack.id = member.pack_id AND pack.tenant_id = member.tenant_id
              WHERE member.tenant_id = $1
                AND member.source_id = $2
                AND pack.status = 'published'
                AND pack.published_at IS NOT NULL
         )",
    )
    .bind(tenant.as_uuid())
    .bind(source.id)
    .fetch_one(&mut *conn)
    .await?;

    let eligible: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM source_pack_member member
               JOIN source_pack pack
                 ON pack.id = member.pack_id AND pack.tenant_id = member.tenant_id
               JOIN capability_knowledge pin
                 ON pin.tenant_id = pack.tenant_id
                AND pin.pack_key = pack.pack_key
                AND pin.pack_version = pack.pack_version
              WHERE member.tenant_id = $1
                AND member.source_id = $2
                AND pack.status = 'published'
                AND pack.published_at IS NOT NULL
                AND ($3::uuid IS NULL OR pin.capability_id = $3)
         )",
    )
    .bind(tenant.as_uuid())
    .bind(source.id)
    .bind(capability_id)
    .fetch_one(&mut *conn)
    .await?;

    let retrieved: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM run_context_call call
               JOIN run_context_manifest manifest
                 ON manifest.id = call.manifest_id AND manifest.tenant_id = call.tenant_id
               CROSS JOIN LATERAL jsonb_array_elements(call.entries) AS entry(value)
              WHERE call.tenant_id = $1
                AND ($3::uuid IS NULL OR manifest.run_id = $3)
                AND entry.value->>'source_id' = $2
                AND entry.value->>'decision' IN ('included', 'excluded', 'truncated')
         )",
    )
    .bind(tenant.as_uuid())
    .bind(source.id.to_string())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;

    let included: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM run_context_call call
               JOIN run_context_manifest manifest
                 ON manifest.id = call.manifest_id AND manifest.tenant_id = call.tenant_id
               CROSS JOIN LATERAL jsonb_array_elements(call.entries) AS entry(value)
              WHERE call.tenant_id = $1
                AND ($3::uuid IS NULL OR manifest.run_id = $3)
                AND entry.value->>'source_id' = $2
                AND entry.value->>'decision' = 'included'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(source.id.to_string())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;

    Ok(SourceChain {
        imported,
        extracted,
        reviewed,
        published,
        eligible,
        retrieved,
        included,
    })
}

/// Check one retrieval hit against the local source/passage state when the hit names one.
///
/// A hit with no local reference is admitted as retrieved but not retained for exact
/// reconstruction; a hit naming a disabled, rejected or unreviewed passage is excluded with that
/// reason, and a hit naming an unknown local id is excluded rather than silently trusted.
pub async fn admit_hit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: Option<Uuid>,
    passage_id: Option<Uuid>,
) -> Result<HitAdmission, sqlx::Error> {
    if let Some(passage_id) = passage_id {
        let row: Option<(Uuid, bool, String)> = sqlx::query_as(
            "SELECT source_id, enabled, review_state
               FROM source_passage
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(passage_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((resolved_source, enabled, review_state)) = row else {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "passage_not_found_in_tenant".to_owned(),
                retained: false,
                source_id,
                passage_id: Some(passage_id),
            });
        };
        let source_id = Some(resolved_source);
        if !enabled {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "passage_disabled".to_owned(),
                retained: true,
                source_id,
                passage_id: Some(passage_id),
            });
        }
        if review_state == "rejected" {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "passage_rejected".to_owned(),
                retained: true,
                source_id,
                passage_id: Some(passage_id),
            });
        }
        if review_state != "reviewed" {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "passage_not_reviewed".to_owned(),
                retained: true,
                source_id,
                passage_id: Some(passage_id),
            });
        }
        return Ok(HitAdmission {
            decision: "included".to_owned(),
            reason: "passage_reviewed".to_owned(),
            retained: true,
            source_id,
            passage_id: Some(passage_id),
        });
    }

    if let Some(source_id) = source_id {
        let reviewed: Option<Option<DateTime<Utc>>> =
            sqlx::query_scalar("SELECT reviewed_at FROM source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(source_id)
                .fetch_optional(&mut *conn)
                .await?;
        let Some(reviewed_at) = reviewed else {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "source_not_found_in_tenant".to_owned(),
                retained: false,
                source_id: Some(source_id),
                passage_id: None,
            });
        };
        if reviewed_at.is_none() {
            return Ok(HitAdmission {
                decision: "excluded".to_owned(),
                reason: "source_not_reviewed".to_owned(),
                retained: false,
                source_id: Some(source_id),
                passage_id: None,
            });
        }
        return Ok(HitAdmission {
            decision: "included".to_owned(),
            reason: "source_reviewed".to_owned(),
            retained: false,
            source_id: Some(source_id),
            passage_id: None,
        });
    }

    Ok(HitAdmission {
        decision: "included".to_owned(),
        reason: "retrieved".to_owned(),
        retained: false,
        source_id: None,
        passage_id: None,
    })
}
