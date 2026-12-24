#![forbid(unsafe_code)]
//! `book.*` — the book campaign's conveyor primitives (D12 ruling 24; #2377 U2).
//!
//! The Common Practice book funnel is one tenant's instance of product fulfilment: eight
//! language editions per product, one-time download tokens with a signed short-lived delivery
//! handle, a non-consuming audiobook mint, a `card.start_at`-driven 40-day follow-up step, a
//! waitlist backfill, an idempotent interview-event ledger, and coaching over the existing
//! `conversation`/`conversation_turn` chat channel.
//!
//! **No presigned object-store URL is ever minted.** The delivery handle is an HMAC-signed,
//! ten-minute capability token whose payload names the conveyor `document`; the bytes still
//! leave through the conveyor's own document path after the tenant check. The handle's signing
//! key comes from `CONVEYOR_BOOK_HANDLE_SECRET` (falling back to the always-provisioned
//! `CONVEYOR_SECRET_KEK`), and the same construction signs the 30-day coaching transcript link.

use base64::Engine as _;
use chrono::{DateTime, Duration, Utc};
use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use conveyor_store::card::NewCard;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::cards::card_store_error;
use crate::control::store_error;
use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};

// ── shared vocabulary ────────────────────────────────────────────────────────────────────

/// One language edition's display metadata, identical to `book-fulfillment`'s
/// `src/i18n/languages.ts`.
struct LangMeta {
    code: &'static str,
    label: &'static str,
    native: &'static str,
    flag: &'static str,
    dir: &'static str,
    cta: &'static str,
}

const LANGUAGES: [LangMeta; 8] = [
    LangMeta {
        code: "en",
        label: "English",
        native: "English",
        flag: "🇺🇸",
        dir: "ltr",
        cta: "Request →",
    },
    LangMeta {
        code: "nl",
        label: "Dutch",
        native: "Nederlands",
        flag: "🇳🇱",
        dir: "ltr",
        cta: "Aanvragen →",
    },
    LangMeta {
        code: "pl",
        label: "Polish",
        native: "Polski",
        flag: "🇵🇱",
        dir: "ltr",
        cta: "Zamów →",
    },
    LangMeta {
        code: "fr",
        label: "French",
        native: "Français",
        flag: "🇫🇷",
        dir: "ltr",
        cta: "Demander →",
    },
    LangMeta {
        code: "es",
        label: "Spanish",
        native: "Español",
        flag: "🇪🇸",
        dir: "ltr",
        cta: "Solicitar →",
    },
    LangMeta {
        code: "de",
        label: "German",
        native: "Deutsch",
        flag: "🇩🇪",
        dir: "ltr",
        cta: "Anfragen →",
    },
    LangMeta {
        code: "ar",
        label: "Arabic",
        native: "العربية",
        flag: "🇸🇦",
        dir: "rtl",
        cta: "اطلب ←",
    },
    LangMeta {
        code: "he",
        label: "Hebrew",
        native: "עברית",
        flag: "🇮🇱",
        dir: "rtl",
        cta: "בקש ←",
    },
];

fn lang_meta(code: &str) -> Option<&'static LangMeta> {
    LANGUAGES.iter().find(|language| language.code == code)
}

fn require_lang(raw: &str, field: &str) -> Result<&'static LangMeta, ActionError> {
    let code = raw.trim();
    lang_meta(code).ok_or_else(|| {
        bad(
            field,
            "invalid_value",
            "must be one of en, nl, pl, fr, es, de, ar, he",
        )
    })
}

fn bad(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    crate::control::invalid(field, code, detail)
}

fn product_key(input: Option<&str>) -> Result<String, ActionError> {
    let raw = input
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("common-practice");
    let valid = raw.len() <= 64
        && raw.chars().next().is_some_and(|ch| ch.is_ascii_lowercase())
        && raw
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-');
    if !valid {
        return Err(bad(
            "product_key",
            "invalid_value",
            "must be lower snake/kebab case, at most 64 characters",
        ));
    }
    Ok(raw.to_owned())
}

fn validate_email(raw: &str) -> Result<String, ActionError> {
    let email = raw.trim();
    if email.is_empty()
        || email.len() > 254
        || email
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err(bad(
            "email",
            "invalid_value",
            "must be a valid email address",
        ));
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad(
            "email",
            "invalid_value",
            "must be a valid email address",
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
    {
        return Err(bad(
            "email",
            "invalid_value",
            "must be a valid email address",
        ));
    }
    Ok(email.to_owned())
}

fn normalize_sha256(raw: &str) -> Result<String, ActionError> {
    let sha = raw.trim().to_ascii_lowercase();
    if sha.len() != 64 || !sha.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(bad(
            "content_sha256",
            "invalid_value",
            "must be a 64-character sha256 hex digest",
        ));
    }
    Ok(sha)
}

fn normalize_country(input: Option<&str>) -> Option<String> {
    let raw = input?.trim();
    if raw.len() == 2 && raw.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        Some(raw.to_ascii_uppercase())
    } else {
        None
    }
}

fn validate_event_key(raw: &str) -> Result<String, ActionError> {
    let key = raw.trim();
    if key.is_empty() || key.len() > 200 || key.chars().any(|ch| ch.is_control()) {
        return Err(bad(
            "event_key",
            "invalid_value",
            "must be 1..200 characters with no control characters",
        ));
    }
    Ok(key.to_owned())
}

// ── HMAC signed capability handles (delivery and transcript) ─────────────────────────────

/// HMAC-SHA256 (RFC 2104) over `message` with `key`, implemented over `sha2::Sha256`.
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut material = [0u8; BLOCK];
    if key.len() > BLOCK {
        let digest = Sha256::digest(key);
        material[..32].copy_from_slice(&digest);
    } else {
        material[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36u8; BLOCK];
    let mut outer_pad = [0x5cu8; BLOCK];
    for index in 0..BLOCK {
        inner_pad[index] ^= material[index];
        outer_pad[index] ^= material[index];
    }
    let mut inner = Sha256::new();
    inner.update(inner_pad);
    inner.update(message);
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(outer_pad);
    outer.update(inner_digest);
    let digest = outer.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn handle_key() -> Result<Vec<u8>, ActionError> {
    for name in ["CONVEYOR_BOOK_HANDLE_SECRET", "CONVEYOR_SECRET_KEK"] {
        if let Ok(value) = std::env::var(name) {
            let value = value.trim();
            if !value.is_empty() {
                return Ok(format!("book-handle-v1:{value}").into_bytes());
            }
        }
    }
    Err(ActionError::new(
        503,
        "book_handle_unconfigured",
        "CONVEYOR_BOOK_HANDLE_SECRET (or CONVEYOR_SECRET_KEK) is not set",
    ))
}

fn sign_handle(prefix: &str, payload: &[u8]) -> Result<String, ActionError> {
    let key = handle_key()?;
    let body = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload);
    let mut mac_input = Vec::with_capacity(prefix.len() + body.len());
    mac_input.extend_from_slice(prefix.as_bytes());
    mac_input.extend_from_slice(body.as_bytes());
    let mac = hmac_sha256(&key, &mac_input);
    let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac);
    Ok(format!("{body}.{signature}"))
}

fn verify_handle(prefix: &str, handle: &str, code: &'static str) -> Result<Vec<u8>, ActionError> {
    let invalid = || ActionError::new(410, code, "the signed handle is invalid or expired");
    let (body, signature) = handle.split_once('.').ok_or_else(invalid)?;
    let key = handle_key()?;
    let mut mac_input = Vec::with_capacity(prefix.len() + body.len());
    mac_input.extend_from_slice(prefix.as_bytes());
    mac_input.extend_from_slice(body.as_bytes());
    let expected = hmac_sha256(&key, &mac_input);
    let provided = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(signature)
        .map_err(|_| invalid())?;
    if !constant_time_eq(&provided, &expected) {
        return Err(invalid());
    }
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(body)
        .map_err(|_| invalid())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DeliveryHandle {
    rid: Uuid,
    lang: String,
    product: String,
    kind: String,
    exp: i64,
    did: Uuid,
    /// The tenant the handle was minted for; the public file route reads it before any query.
    tid: Uuid,
}

/// Inspect a signed delivery handle without opening a transaction: returns the tenant id and
/// the `exp` unix timestamp. The public `GET /api/downloads/file?h=` route uses this to resolve
/// the tenant before invoking `book.delivery_read`; an invalid or expired handle is 410.
pub fn inspect_delivery_handle(handle: &str) -> Result<(Uuid, i64), ActionError> {
    let payload_bytes = verify_handle("delivery:", handle.trim(), "delivery_handle_invalid")?;
    let payload: DeliveryHandle = serde_json::from_slice(&payload_bytes).map_err(|_| {
        ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle payload is unreadable",
        )
    })?;
    if payload.exp < Utc::now().timestamp() {
        return Err(ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle has expired",
        ));
    }
    Ok((payload.tid, payload.exp))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TranscriptHandle {
    sid: Uuid,
    exp: i64,
}

fn unix_ts(seconds_from_now: i64) -> i64 {
    Utc::now().timestamp() + seconds_from_now
}

fn ts_to_datetime(value: i64) -> Option<DateTime<Utc>> {
    DateTime::<Utc>::from_timestamp(value, 0)
}

// ── outbox helper ───────────────────────────────────────────────────────────────────────

async fn emit_event(
    conn: &mut PgConnection,
    tenant: TenantId,
    topic: &str,
    event_type: &str,
    aggregate_type: &str,
    aggregate_id: Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    let event = store::outbox::NewEvent {
        topic: topic.to_owned(),
        event_type: event_type.to_owned(),
        aggregate_type: aggregate_type.to_owned(),
        aggregate_id,
        payload,
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *conn, tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, event_type, "append book outbox event");
            ActionError::internal()
        })?;
    Ok(())
}

// ── token helper ────────────────────────────────────────────────────────────────────────

async fn new_token_tx(conn: &mut PgConnection, action: &str) -> Result<String, ActionError> {
    let token: String = sqlx::query_scalar(
        "SELECT replace(gen_random_uuid()::text, '-', '') || replace(gen_random_uuid()::text, '-', '')",
    )
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(token)
}

// ── editions ────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EditionOut {
    /// ISO 639-1 language code.
    pub language: String,
    /// English label.
    pub label: String,
    /// In-script name.
    pub native: String,
    /// Flag emoji.
    pub flag: String,
    /// `ltr | rtl`.
    pub dir: String,
    /// Localized request CTA.
    pub cta: String,
    /// Whether the EPUB exists in conveyor documents/storage.
    pub epub_present: bool,
    /// Whether the audiobook MP3 exists in conveyor documents/storage.
    pub audio_present: bool,
    /// The EPUB document id, when attached.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epub_document_id: Option<String>,
    /// The audio document id, when attached.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_document_id: Option<String>,
    /// The imported source key, when one was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket_key: Option<String>,
    /// Row version.
    pub version: i64,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct EditionRow {
    language: String,
    label: String,
    native: String,
    flag: String,
    dir: String,
    cta: String,
    epub_document_id: Option<Uuid>,
    audio_document_id: Option<Uuid>,
    epub_ready: bool,
    audio_ready: bool,
    bucket_key: Option<String>,
    version: i64,
}

fn edition_out(row: &EditionRow) -> EditionOut {
    EditionOut {
        language: row.language.clone(),
        label: row.label.clone(),
        native: row.native.clone(),
        flag: row.flag.clone(),
        dir: row.dir.clone(),
        cta: row.cta.clone(),
        epub_present: row.epub_ready,
        audio_present: row.audio_ready,
        epub_document_id: row.epub_document_id.map(|id| id.to_string()),
        audio_document_id: row.audio_document_id.map(|id| id.to_string()),
        bucket_key: row.bucket_key.clone(),
        version: row.version,
    }
}

fn default_edition(language: &LangMeta) -> EditionOut {
    EditionOut {
        language: language.code.to_owned(),
        label: language.label.to_owned(),
        native: language.native.to_owned(),
        flag: language.flag.to_owned(),
        dir: language.dir.to_owned(),
        cta: language.cta.to_owned(),
        epub_present: false,
        audio_present: false,
        epub_document_id: None,
        audio_document_id: None,
        bucket_key: None,
        version: 0,
    }
}

async fn ensure_editions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    product: &str,
    action: &str,
) -> Result<(), ActionError> {
    for language in &LANGUAGES {
        sqlx::query(
            "INSERT INTO book_edition
                 (tenant_id, product_key, language, label, native, flag, dir, cta)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (tenant_id, product_key, language) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(product)
        .bind(language.code)
        .bind(language.label)
        .bind(language.native)
        .bind(language.flag)
        .bind(language.dir)
        .bind(language.cta)
        .execute(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))?;
    }
    Ok(())
}

async fn list_edition_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    product: &str,
    action: &str,
) -> Result<Vec<EditionRow>, ActionError> {
    sqlx::query_as(
        "SELECT e.language, e.label, e.native, e.flag, e.dir, e.cta,
                e.epub_document_id, e.audio_document_id,
                (e.epub_present AND de.id IS NOT NULL AND de.object_key IS NOT NULL) AS epub_ready,
                (e.audio_present AND da.id IS NOT NULL AND da.object_key IS NOT NULL) AS audio_ready,
                e.bucket_key, e.version
           FROM book_edition e
           LEFT JOIN document de
             ON de.tenant_id = e.tenant_id AND de.id = e.epub_document_id AND de.status = 'active'
           LEFT JOIN document da
             ON da.tenant_id = e.tenant_id AND da.id = e.audio_document_id AND da.status = 'active'
          WHERE e.tenant_id = $1 AND e.product_key = $2
          ORDER BY array_position(ARRAY['en','nl','pl','fr','es','de','ar','he'], e.language)",
    )
    .bind(tenant.as_uuid())
    .bind(product)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))
}

async fn edition_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    product: &str,
    language: &str,
    kind: &str,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    let sql = if kind == "audio" {
        "SELECT e.audio_document_id
           FROM book_edition e
           JOIN document d
             ON d.tenant_id = e.tenant_id AND d.id = e.audio_document_id
            AND d.status = 'active' AND d.object_key IS NOT NULL
          WHERE e.tenant_id = $1 AND e.product_key = $2 AND e.language = $3
            AND e.audio_present"
    } else {
        "SELECT e.epub_document_id
           FROM book_edition e
           JOIN document d
             ON d.tenant_id = e.tenant_id AND d.id = e.epub_document_id
            AND d.status = 'active' AND d.object_key IS NOT NULL
          WHERE e.tenant_id = $1 AND e.product_key = $2 AND e.language = $3
            AND e.epub_present"
    };
    let id: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(product)
        .bind(language)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(id)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookProductIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EditionsOut {
    /// The product these editions belong to.
    pub product_key: String,
    /// The eight language editions in canonical order.
    pub editions: Vec<EditionOut>,
}

/// Ensure the eight language edition rows exist for a product.
#[crate::action(
    name = "book.editions_ensure",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_editions_ensure(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookProductIn,
) -> Result<EditionsOut, ActionError> {
    let action = "book.editions_ensure";
    let product = product_key(input.product_key.as_deref())?;
    ensure_editions_tx(&mut *tx, ctx.tenant, &product, action).await?;
    let rows = list_edition_rows_tx(&mut *tx, ctx.tenant, &product, action).await?;
    Ok(EditionsOut {
        product_key: product,
        editions: rows.iter().map(edition_out).collect(),
    })
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct EditionsListIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// Restrict to one language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// Read the eight language editions of a product, with asset presence.
#[crate::action(
    name = "book.editions_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_editions_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EditionsListIn,
) -> Result<EditionsOut, ActionError> {
    let action = "book.editions_list";
    let product = product_key(input.product_key.as_deref())?;
    if let Some(language) = input.language.as_deref() {
        require_lang(language, "language")?;
    }
    let rows = list_edition_rows_tx(&mut *tx, ctx.tenant, &product, action).await?;
    let mut editions = Vec::with_capacity(8);
    for language in &LANGUAGES {
        if let Some(filter) = input.language.as_deref()
            && filter.trim() != language.code
        {
            continue;
        }
        match rows.iter().find(|row| row.language == language.code) {
            Some(row) => editions.push(edition_out(row)),
            None => editions.push(default_edition(language)),
        }
    }
    Ok(EditionsOut {
        product_key: product,
        editions,
    })
}

// ── asset import ────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookAssetImportIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// One of the eight language codes.
    pub language: String,
    /// `epub | audio`.
    pub asset_kind: String,
    /// The source bucket name recorded in the manifest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_bucket: Option<String>,
    /// The source object key recorded in the manifest.
    pub source_key: String,
    /// The sha256 of the asset bytes (lowercase hex).
    pub content_sha256: String,
    /// The bytes, base64. One of this or `document_id` is required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
    /// An existing conveyor document to attach instead of uploading bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// Optional document title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The expected byte length, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_len: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookAssetImportOut {
    /// The conveyor document holding the bytes.
    pub document_id: String,
    /// The verified sha256.
    pub content_hash: String,
    /// The byte length.
    pub byte_len: i64,
    /// `false` when this checksum was already imported (idempotent replay).
    pub imported: bool,
    /// The product key.
    pub product_key: String,
    /// The language code.
    pub language: String,
    /// `epub | audio`.
    pub asset_kind: String,
}

#[allow(clippy::too_many_arguments)]
async fn attach_edition_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    product: &str,
    language: &str,
    kind: &str,
    document_id: Uuid,
    source_key: &str,
    action: &str,
) -> Result<(), ActionError> {
    ensure_editions_tx(&mut *conn, tenant, product, action).await?;
    let sql = if kind == "audio" {
        "UPDATE book_edition
            SET audio_document_id = $4, audio_present = true,
                bucket_key = coalesce($5, bucket_key), version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND product_key = $2 AND language = $3"
    } else {
        "UPDATE book_edition
            SET epub_document_id = $4, epub_present = true,
                bucket_key = coalesce($5, bucket_key), version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND product_key = $2 AND language = $3"
    };
    sqlx::query(sql)
        .bind(tenant.as_uuid())
        .bind(product)
        .bind(language)
        .bind(document_id)
        .bind(Some(source_key))
        .execute(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(())
}

/// Import one book asset into conveyor documents/storage, idempotently by checksum manifest.
#[crate::action(
    name = "book.asset_import",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_asset_import(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookAssetImportIn,
) -> Result<BookAssetImportOut, ActionError> {
    let action = "book.asset_import";
    let product = product_key(input.product_key.as_deref())?;
    let language = require_lang(&input.language, "language")?.code.to_owned();
    let kind = input.asset_kind.trim().to_ascii_lowercase();
    if !matches!(kind.as_str(), "epub" | "audio") {
        return Err(bad("asset_kind", "invalid_value", "must be epub or audio"));
    }
    let sha = normalize_sha256(&input.content_sha256)?;
    let source_key = input.source_key.trim();
    if source_key.is_empty() {
        return Err(bad("source_key", "required", "must not be empty"));
    }
    let source_bucket = input
        .source_bucket
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("book-common-practice")
        .to_owned();

    // Serialize concurrent imports of the same asset so the manifest claim is one row and no
    // orphan document is created by the loser.
    let lock_key = format!(
        "book_asset_import:{}:{}:{}:{}:{}",
        ctx.tenant.as_uuid(),
        product,
        language,
        kind,
        sha
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;

    let existing: Option<(Uuid, i64)> = sqlx::query_as(
        "SELECT document_id, byte_len
           FROM book_asset_import
          WHERE tenant_id = $1 AND product_key = $2 AND language = $3
            AND asset_kind = $4 AND content_sha256 = $5",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(&language)
    .bind(&kind)
    .bind(&sha)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;

    if let Some((document_id, byte_len)) = existing {
        if let Some(encoded) = input.content_base64.as_deref() {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(encoded.trim())
                .map_err(|_| bad("content_base64", "invalid_value", "not base64"))?;
            if crate::spec::sha256_hex(&bytes) != sha {
                return Err(bad(
                    "content_sha256",
                    "checksum_mismatch",
                    "the supplied bytes do not match the declared sha256",
                ));
            }
            if bytes.len() as i64 != byte_len {
                return Err(bad(
                    "byte_len",
                    "invalid_value",
                    "the supplied bytes do not match the recorded byte length",
                ));
            }
        }
        attach_edition_document_tx(
            &mut *tx,
            ctx.tenant,
            &product,
            &language,
            &kind,
            document_id,
            source_key,
            action,
        )
        .await?;
        return Ok(BookAssetImportOut {
            document_id: document_id.to_string(),
            content_hash: sha,
            byte_len,
            imported: false,
            product_key: product,
            language,
            asset_kind: kind,
        });
    }

    let (document_id, byte_len) = if let Some(encoded) = input.content_base64.as_deref() {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .map_err(|_| bad("content_base64", "invalid_value", "not base64"))?;
        let actual = crate::spec::sha256_hex(&bytes);
        if actual != sha {
            return Err(bad(
                "content_sha256",
                "checksum_mismatch",
                "the bytes do not match the declared sha256",
            ));
        }
        let length = bytes.len() as i64;
        if let Some(expected) = input.byte_len
            && expected != length
        {
            return Err(bad(
                "byte_len",
                "invalid_value",
                "does not match the decoded byte length",
            ));
        }
        let title = input
            .title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{product} {language} {kind}"));
        let content_type = if kind == "audio" {
            "audio/mpeg"
        } else {
            "application/epub+zip"
        };
        let meta = json!({
            "book_product": product,
            "book_language": language,
            "book_asset_kind": kind,
            "source_bucket": source_bucket,
            "source_key": source_key,
        });
        let call = ctx.call();
        let (created, _version) = create_from_bytes(
            &mut *tx,
            &call,
            NewBytesDocument {
                action,
                title: &title,
                content_type,
                kind: "document",
                project_id: None,
                card_id: None,
                parent_document_id: None,
                category: None,
                unit: None,
                meta: Some(meta),
            },
            bytes,
        )
        .await?;
        let id = Uuid::parse_str(&created.id).map_err(|_| ActionError::internal())?;
        (id, length)
    } else if let Some(document_id) = input.document_id {
        let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such document"))?;
        if record.status != "active" || record.object_key.is_none() {
            return Err(ActionError::resource_not_found("such document bytes"));
        }
        if record.content_hash.as_deref() != Some(sha.as_str()) {
            return Err(bad(
                "content_sha256",
                "checksum_mismatch",
                "the document's content hash does not match the manifest",
            ));
        }
        let length = record
            .meta
            .get("size_bytes")
            .and_then(Value::as_i64)
            .or(input.byte_len)
            .unwrap_or(0);
        if let Some(expected) = input.byte_len
            && expected != length
        {
            return Err(bad(
                "byte_len",
                "invalid_value",
                "does not match the document's recorded byte length",
            ));
        }
        (document_id, length)
    } else {
        return Err(bad(
            "content_base64",
            "required",
            "supply content_base64 or document_id",
        ));
    };

    attach_edition_document_tx(
        &mut *tx,
        ctx.tenant,
        &product,
        &language,
        &kind,
        document_id,
        source_key,
        action,
    )
    .await?;

    let manifest_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO book_asset_import
             (tenant_id, product_key, language, asset_kind, source_bucket, source_key,
              content_sha256, byte_len, document_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (tenant_id, product_key, language, asset_kind, content_sha256) DO NOTHING
         RETURNING id",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(&language)
    .bind(&kind)
    .bind(&source_bucket)
    .bind(source_key)
    .bind(&sha)
    .bind(byte_len)
    .bind(document_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;

    let imported = manifest_id.is_some();
    if let Some(manifest_id) = manifest_id {
        emit_event(
            &mut *tx,
            ctx.tenant,
            "book",
            "book.asset_imported",
            "book_asset_import",
            manifest_id,
            json!({
                "product_key": product,
                "language": language,
                "asset_kind": kind,
                "content_sha256": sha,
                "document_id": document_id,
            }),
        )
        .await?;
    }

    Ok(BookAssetImportOut {
        document_id: document_id.to_string(),
        content_hash: sha,
        byte_len,
        imported,
        product_key: product,
        language,
        asset_kind: kind,
    })
}

// ── requests and download tokens ────────────────────────────────────────────────────────

#[derive(Clone, Debug, sqlx::FromRow)]
struct TokenRow {
    request_id: Uuid,
    product_key: String,
    language: String,
    state: String,
    expires_at: DateTime<Utc>,
}

async fn load_token_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    token: &str,
    action: &str,
) -> Result<Option<TokenRow>, ActionError> {
    sqlx::query_as(
        "SELECT request_id, product_key, language, state, expires_at
           FROM book_download_token
          WHERE tenant_id = $1 AND token = $2",
    )
    .bind(tenant.as_uuid())
    .bind(token)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))
}

async fn insert_download_token_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
    product: &str,
    language: &str,
    ttl_seconds: i64,
    action: &str,
) -> Result<(String, DateTime<Utc>), ActionError> {
    let token = new_token_tx(&mut *conn, action).await?;
    let expires_at = Utc::now() + Duration::seconds(ttl_seconds);
    sqlx::query(
        "INSERT INTO book_download_token
             (token, tenant_id, request_id, product_key, language, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&token)
    .bind(tenant.as_uuid())
    .bind(request_id)
    .bind(product)
    .bind(language)
    .bind(expires_at)
    .execute(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok((token, expires_at))
}

#[allow(clippy::too_many_arguments)]
async fn create_lead_card_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    list_id: Uuid,
    board_id: Option<Uuid>,
    card_type_code: &str,
    request_id: Uuid,
    email: &str,
    language: &str,
    product: &str,
    action: &str,
) -> Result<Uuid, ActionError> {
    let lane = store::list::get_list_record_tx(&mut *conn, ctx.tenant, list_id)
        .await
        .map_err(|error| crate::board::list_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    if let Some(expected) = board_id
        && lane.list.board_id != expected
    {
        return Err(bad(
            "lead_list_id",
            "invalid_value",
            "the lane is not on the given board",
        ));
    }
    if lane.list.kind == ListKind::Archive {
        return Err(bad(
            "lead_list_id",
            "invalid_value",
            "a lead card is not born in the archive lane",
        ));
    }
    let card_type = store::board::get_card_type_by_code_tx(&mut *conn, ctx.tenant, card_type_code)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read lead card type");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            bad(
                "lead_card_type_code",
                "invalid_value",
                "no card type with this code exists in this tenant",
            )
        })?;
    store::position::lock_board_tx(&mut *conn, ctx.tenant, lane.list.board_id)
        .await
        .map_err(|error| store_error(error, action))?;
    let position =
        store::position::next_card_position_tx(&mut *conn, ctx.tenant, lane.list.board_id, list_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let created = store::card::insert_card_tx(
        &mut *conn,
        ctx.tenant,
        &NewCard {
            list_id,
            card_type_id: card_type.id,
            name: format!("Book lead: {email}"),
            description: format!("{product} book request in {language}"),
            position,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            job_binding_id: None,
            feature_id: None,
            meta: json!({
                "lead_source": "book",
                "book_product": product,
                "book_language": language,
                "book_request_id": request_id,
                "email": email,
            }),
        },
    )
    .await
    .map_err(|error| card_store_error(error, action))?;
    emit_event(
        &mut *conn,
        ctx.tenant,
        &format!("board:{}", lane.list.board_id),
        "card.created",
        "card",
        created.id,
        json!({"card_id": created.id, "list_id": list_id}),
    )
    .await?;
    Ok(created.id)
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookRequestCreateIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// The reader's email address.
    pub email: String,
    /// The requested language code.
    pub language: String,
    /// `public | internal`; defaults to `public`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// HMAC of the client IP for the per-source daily cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_hash: Option<String>,
    /// The internal caller that minted the request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minted_by: Option<String>,
    /// Optional lane for the one lead card this request creates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_list_id: Option<Uuid>,
    /// Optional board id to validate against the lane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_board_id: Option<Uuid>,
    /// The lead card type code; defaults to `crm_lead`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_card_type_code: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookRequestCreateOut {
    /// Whether the request was accepted.
    pub ok: bool,
    /// `issued | waitlist | duplicate`.
    pub state: String,
    /// True when the request matched an existing row inside the 10-minute window.
    pub duplicate: bool,
    /// The request id.
    pub request_id: String,
    /// The requested language.
    pub language: String,
    /// The download token, when issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The lead card created for this request, when a lane was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_card_id: Option<String>,
    /// The token expiry, when issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct RecentRequestRow {
    id: Uuid,
    waitlisted: bool,
    lead_card_id: Option<Uuid>,
}

/// Create one book request, with the 10-minute same-address dedupe and the per-email/source caps.
#[crate::action(
    name = "book.request_create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_request_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookRequestCreateIn,
) -> Result<BookRequestCreateOut, ActionError> {
    let action = "book.request_create";
    let product = product_key(input.product_key.as_deref())?;
    let email = validate_email(&input.email)?;
    let language = require_lang(&input.language, "language")?.code.to_owned();
    let source = input
        .source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("public")
        .to_owned();
    if !matches!(source.as_str(), "public" | "internal") {
        return Err(bad("source", "invalid_value", "must be public or internal"));
    }

    if source == "public" {
        let recent: Option<RecentRequestRow> = sqlx::query_as(
            "SELECT r.id,
                    EXISTS (
                        SELECT 1 FROM book_email_log el
                         WHERE el.request_id = r.id AND el.kind = 'download'
                           AND el.error_text = 'language_not_ready'
                    ) AS waitlisted,
                    r.lead_card_id
               FROM book_request r
              WHERE r.tenant_id = $1
                AND lower(r.email) = lower($2)
                AND r.language = $3
                AND r.product_key = $4
                AND r.source = 'public'
                AND r.created_at > now() - interval '10 minutes'
              ORDER BY r.created_at DESC
              LIMIT 1",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&email)
        .bind(&language)
        .bind(&product)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some(recent) = recent {
            return Ok(BookRequestCreateOut {
                ok: true,
                state: if recent.waitlisted {
                    "waitlist".to_owned()
                } else {
                    "duplicate".to_owned()
                },
                duplicate: true,
                request_id: recent.id.to_string(),
                language,
                token: None,
                lead_card_id: recent.lead_card_id.map(|id| id.to_string()),
                expires_at: None,
            });
        }

        let (by_email, by_ip): (i64, i64) = sqlx::query_as(
            "SELECT count(*) FILTER (WHERE lower(email) = lower($2))::bigint,
                    count(*) FILTER (WHERE $3::text IS NOT NULL AND ip_hash = $3)::bigint
               FROM book_request
              WHERE tenant_id = $1
                AND product_key = $4
                AND source = 'public'
                AND created_at > now() - interval '24 hours'",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&email)
        .bind(input.ip_hash.as_deref())
        .bind(&product)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if by_email >= 3 || by_ip >= 20 {
            return Err(ActionError::new(
                429,
                "rate_limited",
                "the per-address (3/day) or per-source (20/day) request cap is reached",
            ));
        }
    }

    let ready_doc =
        edition_document_tx(&mut *tx, ctx.tenant, &product, &language, "epub", action).await?;

    let request_id: Uuid = sqlx::query_scalar(
        "INSERT INTO book_request
             (tenant_id, product_key, email, language, source, ip_hash, minted_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(&email)
    .bind(&language)
    .bind(&source)
    .bind(input.ip_hash.as_deref())
    .bind(input.minted_by.as_deref())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;

    if ready_doc.is_none() {
        sqlx::query(
            "INSERT INTO book_email_log (tenant_id, request_id, kind, error_text)
             VALUES ($1, $2, 'download', 'language_not_ready')",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(request_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        let lead_card_id = if let Some(list_id) = input.lead_list_id {
            let card_type = input
                .lead_card_type_code
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("crm_lead");
            let card_id = create_lead_card_tx(
                &mut *tx,
                &ctx,
                list_id,
                input.lead_board_id,
                card_type,
                request_id,
                &email,
                &language,
                &product,
                action,
            )
            .await?;
            sqlx::query(
                "UPDATE book_request SET lead_card_id = $3, version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(request_id)
            .bind(card_id)
            .execute(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            Some(card_id)
        } else {
            None
        };
        emit_event(
            &mut *tx,
            ctx.tenant,
            &format!("book:{request_id}"),
            "book.requested",
            "book_request",
            request_id,
            json!({"request_id": request_id, "state": "waitlist", "language": language}),
        )
        .await?;
        return Ok(BookRequestCreateOut {
            ok: true,
            state: "waitlist".to_owned(),
            duplicate: false,
            request_id: request_id.to_string(),
            language,
            token: None,
            lead_card_id: lead_card_id.map(|id| id.to_string()),
            expires_at: None,
        });
    }

    let (token, expires_at) = insert_download_token_tx(
        &mut *tx,
        ctx.tenant,
        request_id,
        &product,
        &language,
        14 * 24 * 60 * 60,
        action,
    )
    .await?;
    sqlx::query(
        "INSERT INTO book_email_log (tenant_id, request_id, kind)
         VALUES ($1, $2, 'download')",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(request_id)
    .execute(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let lead_card_id = if let Some(list_id) = input.lead_list_id {
        let card_type = input
            .lead_card_type_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("crm_lead");
        let card_id = create_lead_card_tx(
            &mut *tx,
            &ctx,
            list_id,
            input.lead_board_id,
            card_type,
            request_id,
            &email,
            &language,
            &product,
            action,
        )
        .await?;
        sqlx::query(
            "UPDATE book_request SET lead_card_id = $3, version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(request_id)
        .bind(card_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        Some(card_id)
    } else {
        None
    };
    emit_event(
        &mut *tx,
        ctx.tenant,
        &format!("book:{request_id}"),
        "book.requested",
        "book_request",
        request_id,
        json!({"request_id": request_id, "state": "issued", "language": language}),
    )
    .await?;
    Ok(BookRequestCreateOut {
        ok: true,
        state: "issued".to_owned(),
        duplicate: false,
        request_id: request_id.to_string(),
        language,
        token: Some(token),
        lead_card_id: lead_card_id.map(|id| id.to_string()),
        expires_at: Some(expires_at),
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadIssueIn {
    /// An existing request to issue a token for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// Used with `language` when no `request_id` is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Used with `email` when no `request_id` is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `public | internal`; defaults to `internal`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The token lifetime in seconds; defaults to 14 days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadIssueOut {
    /// The issued token string.
    pub token: String,
    /// The owning request.
    pub request_id: String,
    /// The language the token unlocks.
    pub language: String,
    /// The product key.
    pub product_key: String,
    /// Always `issued`.
    pub state: String,
    /// When the token expires unless consumed.
    pub expires_at: DateTime<Utc>,
}

/// Issue a one-time download token for a request (or create the request from email+language).
#[crate::action(
    name = "book.downloads_issue",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_downloads_issue(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookDownloadIssueIn,
) -> Result<BookDownloadIssueOut, ActionError> {
    let action = "book.downloads_issue";
    let ttl = input.ttl_seconds.unwrap_or(14 * 24 * 60 * 60);
    if !(60..=90 * 24 * 60 * 60).contains(&ttl) {
        return Err(bad(
            "ttl_seconds",
            "invalid_value",
            "must be between 60 seconds and 90 days",
        ));
    }
    let (request_id, product, language) =
        if let Some(request_id) = input.request_id {
            let found: Option<(String, String)> = sqlx::query_as(
                "SELECT product_key, language FROM book_request
              WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(request_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            let (product, language) =
                found.ok_or_else(|| ActionError::resource_not_found("book request"))?;
            (request_id, product, language)
        } else {
            let email =
                validate_email(input.email.as_deref().ok_or_else(|| {
                    bad("email", "required", "required when request_id is absent")
                })?)?;
            let language = require_lang(
                input.language.as_deref().ok_or_else(|| {
                    bad("language", "required", "required when request_id is absent")
                })?,
                "language",
            )?
            .code
            .to_owned();
            let product = product_key(input.product_key.as_deref())?;
            let source = input
                .source
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("internal")
                .to_owned();
            if !matches!(source.as_str(), "public" | "internal") {
                return Err(bad("source", "invalid_value", "must be public or internal"));
            }
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO book_request (tenant_id, product_key, email, language, source)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(&product)
            .bind(&email)
            .bind(&language)
            .bind(&source)
            .fetch_one(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            (id, product, language)
        };
    let (token, expires_at) = insert_download_token_tx(
        &mut *tx, ctx.tenant, request_id, &product, &language, ttl, action,
    )
    .await?;
    Ok(BookDownloadIssueOut {
        token,
        request_id: request_id.to_string(),
        language,
        product_key: product,
        state: "issued".to_owned(),
        expires_at,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadTokenIn {
    /// The token string.
    pub token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadReadOut {
    /// Always `issued` on success; consumed/expired/unknown are 410 refusals.
    pub state: String,
    /// The language the token unlocks.
    pub language: String,
    /// The product key.
    pub product_key: String,
    /// When the token expires.
    pub expires_at: DateTime<Utc>,
    /// Whether the EPUB is ready.
    pub epub_ready: bool,
    /// Whether the audiobook MP3 is ready.
    pub audio_ready: bool,
}

/// Non-mutating read of a download token's state and asset readiness.
#[crate::action(
    name = "book.downloads_read",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_downloads_read(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookDownloadTokenIn,
) -> Result<BookDownloadReadOut, ActionError> {
    let action = "book.downloads_read";
    let row = load_token_tx(&mut *tx, ctx.tenant, input.token.trim(), action)
        .await?
        .ok_or_else(|| ActionError::new(410, "download_not_found", "no such download token"))?;
    if row.state == "consumed" {
        return Err(ActionError::new(
            410,
            "download_consumed",
            "the download token was already consumed",
        ));
    }
    if row.state == "expired" || row.expires_at <= Utc::now() {
        return Err(ActionError::new(
            410,
            "download_expired",
            "the download token has expired",
        ));
    }
    let epub_ready = edition_document_tx(
        &mut *tx,
        ctx.tenant,
        &row.product_key,
        &row.language,
        "epub",
        action,
    )
    .await?
    .is_some();
    let audio_ready = edition_document_tx(
        &mut *tx,
        ctx.tenant,
        &row.product_key,
        &row.language,
        "audio",
        action,
    )
    .await?
    .is_some();
    Ok(BookDownloadReadOut {
        state: "issued".to_owned(),
        language: row.language,
        product_key: row.product_key,
        expires_at: row.expires_at,
        epub_ready,
        audio_ready,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadConsumeIn {
    /// The token string.
    pub token: String,
    /// Cloudflare country code, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadConsumeOut {
    /// `consumed | not_ready`.
    pub state: String,
    /// The language.
    pub language: String,
    /// The short-lived signed handle URL, when consumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// The suggested filename.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// The signed capability handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// The owning request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// When the token was consumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumed_at: Option<DateTime<Utc>>,
    /// When the signed handle expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

/// Atomically consume a download token and mint a short-lived signed delivery handle.
#[crate::action(
    name = "book.downloads_consume",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_downloads_consume(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookDownloadConsumeIn,
) -> Result<BookDownloadConsumeOut, ActionError> {
    let action = "book.downloads_consume";
    let token = input.token.trim();
    let row = load_token_tx(&mut *tx, ctx.tenant, token, action)
        .await?
        .ok_or_else(|| ActionError::new(410, "download_not_found", "no such download token"))?;
    if row.state == "consumed" {
        return Err(ActionError::new(
            410,
            "download_consumed",
            "the download token was already consumed",
        ));
    }
    if row.state == "expired" || row.expires_at <= Utc::now() {
        return Err(ActionError::new(
            410,
            "download_expired",
            "the download token has expired",
        ));
    }
    let Some(document_id) = edition_document_tx(
        &mut *tx,
        ctx.tenant,
        &row.product_key,
        &row.language,
        "epub",
        action,
    )
    .await?
    else {
        sqlx::query(
            "INSERT INTO book_email_log (tenant_id, request_id, kind, error_text)
             VALUES ($1, $2, 'download', 'epub_not_ready')",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(row.request_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        return Ok(BookDownloadConsumeOut {
            state: "not_ready".to_owned(),
            language: row.language,
            download_url: None,
            filename: None,
            handle: None,
            request_id: Some(row.request_id.to_string()),
            consumed_at: None,
            expires_at: None,
        });
    };
    let country = normalize_country(input.country.as_deref());
    let consumed: Option<(DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        "UPDATE book_download_token
            SET state = 'consumed', consumed_at = now(), country = $3,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND token = $2 AND state = 'issued' AND expires_at > now()
          RETURNING consumed_at, expires_at",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(token)
    .bind(country.as_deref())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let Some((consumed_at, _token_expires)) = consumed else {
        return Err(ActionError::new(
            410,
            "download_consumed",
            "the download token is no longer issued (already consumed or expired)",
        ));
    };
    let handle_exp = unix_ts(600);
    let payload = DeliveryHandle {
        rid: row.request_id,
        lang: row.language.clone(),
        product: row.product_key.clone(),
        kind: "epub".to_owned(),
        exp: handle_exp,
        did: document_id,
        tid: ctx.tenant.as_uuid(),
    };
    let payload_bytes = serde_json::to_vec(&payload).map_err(|_| ActionError::internal())?;
    let handle = sign_handle("delivery:", &payload_bytes)?;
    let download_url = format!("/api/downloads/file?h={handle}");
    let filename = format!("{}-{}.epub", row.product_key, row.language);
    emit_event(
        &mut *tx,
        ctx.tenant,
        &format!("book:{}", row.request_id),
        "book.token_consumed",
        "book_request",
        row.request_id,
        json!({
            "request_id": row.request_id,
            "language": row.language,
            "document_id": document_id,
        }),
    )
    .await?;
    Ok(BookDownloadConsumeOut {
        state: "consumed".to_owned(),
        language: row.language,
        download_url: Some(download_url),
        filename: Some(filename),
        handle: Some(handle),
        request_id: Some(row.request_id.to_string()),
        consumed_at: Some(consumed_at),
        expires_at: ts_to_datetime(handle_exp),
    })
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadsExpireIn {
    /// Restrict to one product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// Restrict to one request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDownloadsExpireOut {
    /// How many tokens were marked expired.
    pub expired: i64,
    /// The tokens marked expired.
    pub tokens: Vec<String>,
}

/// Mark every issued token past its expiry as `expired`.
#[crate::action(
    name = "book.downloads_expire",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_downloads_expire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookDownloadsExpireIn,
) -> Result<BookDownloadsExpireOut, ActionError> {
    let action = "book.downloads_expire";
    let tokens: Vec<String> = sqlx::query_scalar(
        "UPDATE book_download_token
            SET state = 'expired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1
            AND state = 'issued'
            AND expires_at <= now()
            AND ($2::text IS NULL OR product_key = $2)
            AND ($3::uuid IS NULL OR request_id = $3)
          RETURNING token",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.product_key.as_deref())
    .bind(input.request_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(BookDownloadsExpireOut {
        expired: tokens.len() as i64,
        tokens,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookAudioMintIn {
    /// The (unexpired) download token string.
    pub token: String,
    /// Cloudflare country code, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookAudioMintOut {
    /// `ready | not_ready`.
    pub state: String,
    /// The language.
    pub language: String,
    /// The signed audio URL, when ready.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_download_url: Option<String>,
    /// The suggested filename.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_filename: Option<String>,
    /// The signed capability handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// When the handle expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

/// Mint a signed handle for the audiobook MP3 without consuming the token.
#[crate::action(
    name = "book.downloads_audio_mint",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_downloads_audio_mint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookAudioMintIn,
) -> Result<BookAudioMintOut, ActionError> {
    let action = "book.downloads_audio_mint";
    let token = input.token.trim();
    let row = load_token_tx(&mut *tx, ctx.tenant, token, action)
        .await?
        .ok_or_else(|| ActionError::new(410, "download_expired", "no such download token"))?;
    if row.state == "expired" || row.expires_at <= Utc::now() {
        return Err(ActionError::new(
            410,
            "download_expired",
            "the download token has expired",
        ));
    }
    let Some(document_id) = edition_document_tx(
        &mut *tx,
        ctx.tenant,
        &row.product_key,
        &row.language,
        "audio",
        action,
    )
    .await?
    else {
        return Ok(BookAudioMintOut {
            state: "not_ready".to_owned(),
            language: row.language,
            audio_download_url: None,
            audio_filename: None,
            handle: None,
            expires_at: None,
        });
    };
    let country = normalize_country(input.country.as_deref());
    sqlx::query(
        "INSERT INTO book_audio_download (tenant_id, request_id, product_key, language, country)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(row.request_id)
    .bind(&row.product_key)
    .bind(&row.language)
    .bind(country.as_deref())
    .execute(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let handle_exp = unix_ts(600);
    let payload = DeliveryHandle {
        rid: row.request_id,
        lang: row.language.clone(),
        product: row.product_key.clone(),
        kind: "audio".to_owned(),
        exp: handle_exp,
        did: document_id,
        tid: ctx.tenant.as_uuid(),
    };
    let payload_bytes = serde_json::to_vec(&payload).map_err(|_| ActionError::internal())?;
    let handle = sign_handle("delivery:", &payload_bytes)?;
    let audio_download_url = format!("/api/downloads/file?h={handle}");
    let audio_filename = format!(
        "{}_audiobook_{}.mp3",
        row.product_key.replace('-', "_"),
        row.language.to_ascii_uppercase()
    );
    Ok(BookAudioMintOut {
        state: "ready".to_owned(),
        language: row.language,
        audio_download_url: Some(audio_download_url),
        audio_filename: Some(audio_filename),
        handle: Some(handle),
        expires_at: ts_to_datetime(handle_exp),
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDeliveryReadIn {
    /// The signed delivery handle from the consume or audio-mint URL.
    pub h: String,
    /// Include the document bytes (base64) in the output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_bytes: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookDeliveryReadOut {
    /// The conveyor document that holds the bytes.
    pub document_id: String,
    /// The verified MIME type.
    pub content_type: String,
    /// The suggested filename.
    pub filename: String,
    /// The sha256 the bytes verify against.
    pub content_hash: String,
    /// The language.
    pub language: String,
    /// `epub | audio`.
    pub kind: String,
    /// The product key.
    pub product_key: String,
    /// When the handle expires.
    pub expires_at: DateTime<Utc>,
    /// The byte length, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_len: Option<i64>,
    /// The bytes, base64, when `include_bytes` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
}

/// Read a signed short-lived delivery handle and the document it names.
#[crate::action(
    name = "book.delivery_read",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_delivery_read(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookDeliveryReadIn,
) -> Result<BookDeliveryReadOut, ActionError> {
    let action = "book.delivery_read";
    let payload_bytes = verify_handle("delivery:", input.h.trim(), "delivery_handle_invalid")?;
    let payload: DeliveryHandle = serde_json::from_slice(&payload_bytes).map_err(|_| {
        ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle payload is unreadable",
        )
    })?;
    let now = Utc::now().timestamp();
    if payload.exp < now {
        return Err(ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle has expired",
        ));
    }
    if payload.tid != ctx.tenant.as_uuid() {
        return Err(ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle names another tenant",
        ));
    }
    let language = require_lang(&payload.lang, "language")?.code.to_owned();
    let kind = payload.kind.to_ascii_lowercase();
    if !matches!(kind.as_str(), "epub" | "audio") {
        return Err(ActionError::new(
            410,
            "delivery_handle_invalid",
            "the signed handle names an unknown asset kind",
        ));
    }
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, payload.did)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?;
    if record.status != "active" || record.object_key.is_none() {
        return Err(ActionError::resource_not_found("such document bytes"));
    }
    let default_type = if kind == "audio" {
        "audio/mpeg"
    } else {
        "application/epub+zip"
    };
    let mut content_type = record
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or(default_type)
        .to_owned();
    let mut content_hash = record.content_hash.clone().unwrap_or_default();
    let mut byte_len = record.meta.get("size_bytes").and_then(Value::as_i64);
    let mut content_base64 = None;
    if input.include_bytes == Some(true) {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, payload.did, action).await?;
        byte_len = Some(loaded.bytes.len() as i64);
        content_hash = loaded.content_hash;
        content_type = loaded.content_type;
        content_base64 = Some(base64::engine::general_purpose::STANDARD.encode(&loaded.bytes));
    }
    let filename = if kind == "audio" {
        format!(
            "{}_audiobook_{}.mp3",
            payload.product.replace('-', "_"),
            language.to_ascii_uppercase()
        )
    } else {
        format!("{}-{language}.epub", payload.product)
    };
    Ok(BookDeliveryReadOut {
        document_id: payload.did.to_string(),
        content_type,
        filename,
        content_hash,
        language,
        kind,
        product_key: payload.product,
        expires_at: ts_to_datetime(payload.exp).unwrap_or_else(Utc::now),
        byte_len,
        content_base64,
    })
}

// ── 40-day follow-up, driven by card.start_at ───────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookFollowupScheduleIn {
    /// The request the follow-up is for.
    pub request_id: Uuid,
    /// The board the follow-up card is born on.
    pub board_id: Uuid,
    /// The lane the follow-up card is born in.
    pub list_id: Uuid,
    /// The card type code; defaults to `feature`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_type_code: Option<String>,
    /// Days after the request when the follow-up starts; defaults to 40.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// An explicit start instant overriding `days`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_at: Option<DateTime<Utc>>,
    /// Optional card name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookFollowupScheduleOut {
    /// The follow-up card.
    pub card_id: String,
    /// The request it follows up.
    pub request_id: String,
    /// The instant before which the card cannot move or fire.
    pub start_at: DateTime<Utc>,
    /// True when this call created the card; false when one already existed.
    pub created: bool,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct FollowupRequestRow {
    email: String,
    language: String,
    product_key: String,
    created_at: DateTime<Utc>,
}

/// Create the 40-day follow-up card whose `start_at` drives the interview step.
#[crate::action(
    name = "book.followup_schedule",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_followup_schedule(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookFollowupScheduleIn,
) -> Result<BookFollowupScheduleOut, ActionError> {
    let action = "book.followup_schedule";
    let days = input.days.unwrap_or(40);
    if !(1..=365).contains(&days) {
        return Err(bad("days", "invalid_value", "must be between 1 and 365"));
    }
    let request: Option<FollowupRequestRow> = sqlx::query_as(
        "SELECT email, language, product_key, created_at
           FROM book_request
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.request_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let request = request.ok_or_else(|| ActionError::resource_not_found("book request"))?;

    let existing: Option<(Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT id, start_at
           FROM card
          WHERE tenant_id = $1
            AND archived_at IS NULL
            AND meta->>'book_followup_request_id' = $2
          ORDER BY created_at ASC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.request_id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some((card_id, start_at)) = existing {
        return Ok(BookFollowupScheduleOut {
            card_id: card_id.to_string(),
            request_id: input.request_id.to_string(),
            start_at: start_at.unwrap_or_else(Utc::now),
            created: false,
        });
    }

    let start_at = input
        .start_at
        .unwrap_or_else(|| request.created_at + Duration::days(days));
    let lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, input.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    if lane.list.board_id != input.board_id {
        return Err(bad(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ));
    }
    if lane.list.kind == ListKind::Archive {
        return Err(bad(
            "list_id",
            "invalid_value",
            "a follow-up card is not born in the archive lane",
        ));
    }
    let card_type_code = input
        .card_type_code
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("feature");
    let card_type = store::board::get_card_type_by_code_tx(&mut *tx, ctx.tenant, card_type_code)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read follow-up card type");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            bad(
                "card_type_code",
                "invalid_value",
                "no card type with this code exists in this tenant",
            )
        })?;
    store::position::lock_board_tx(&mut *tx, ctx.tenant, input.board_id)
        .await
        .map_err(|error| store_error(error, action))?;
    let position =
        store::position::next_card_position_tx(&mut *tx, ctx.tenant, input.board_id, input.list_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Interview follow-up: {}", request.email));
    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &NewCard {
            list_id: input.list_id,
            card_type_id: card_type.id,
            name: title,
            description: "40-day book interview follow-up".to_owned(),
            position,
            parent_card_id: None,
            due_at: None,
            start_at: Some(start_at),
            assignee_id: None,
            created_by: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            job_binding_id: None,
            feature_id: None,
            meta: json!({
                "book_followup": true,
                "book_followup_request_id": input.request_id,
                "request_id": input.request_id,
                "product_key": request.product_key,
                "language": request.language,
                "followup_state": "scheduled",
            }),
        },
    )
    .await
    .map_err(|error| card_store_error(error, action))?;
    emit_event(
        &mut *tx,
        ctx.tenant,
        &format!("board:{}", input.board_id),
        "card.created",
        "card",
        created.id,
        json!({
            "card_id": created.id,
            "list_id": input.list_id,
            "start_at": start_at,
        }),
    )
    .await?;
    Ok(BookFollowupScheduleOut {
        card_id: created.id.to_string(),
        request_id: input.request_id.to_string(),
        start_at,
        created: true,
    })
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookFollowupRunIn {
    /// Maximum due cards to fire in one call; defaults to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookFollowupFiredOut {
    /// The card that fired.
    pub card_id: String,
    /// The request it followed up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// The reader's email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The interview token created for the reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interview_token: Option<String>,
    /// The language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookFollowupRunOut {
    /// How many due cards fired.
    pub fired: i64,
    /// The fired cards.
    pub items: Vec<BookFollowupFiredOut>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct DueFollowupRow {
    id: Uuid,
    meta: Value,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct FollowupRequestIdentity {
    email: String,
    language: String,
}

/// Fire every due follow-up card whose `card.start_at <= now()`, once.
#[crate::action(
    name = "book.followup_run",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_followup_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookFollowupRunIn,
) -> Result<BookFollowupRunOut, ActionError> {
    let action = "book.followup_run";
    let limit = input.limit.unwrap_or(100).clamp(1, 500);
    let due: Vec<DueFollowupRow> = sqlx::query_as(
        "SELECT id, meta
           FROM card
          WHERE tenant_id = $1
            AND archived_at IS NULL
            AND start_at IS NOT NULL
            AND start_at <= now()
            AND (meta->>'book_followup') = 'true'
            AND coalesce(meta->>'followup_state', 'scheduled') = 'scheduled'
          ORDER BY start_at ASC, id ASC
          LIMIT $2",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(limit)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;

    let mut items = Vec::new();
    for card in due {
        let claimed: Option<Uuid> = sqlx::query_scalar(
            "UPDATE card
                SET meta = meta || jsonb_build_object(
                        'followup_state', 'fired',
                        'followup_fired_at', to_jsonb(now())),
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2
                AND start_at IS NOT NULL AND start_at <= now()
                AND coalesce(meta->>'followup_state', 'scheduled') = 'scheduled'
              RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(card.id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if claimed.is_none() {
            continue;
        }
        let request_id = card
            .meta
            .get("request_id")
            .or_else(|| card.meta.get("book_followup_request_id"))
            .and_then(Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok());
        let mut email = None;
        let mut language = None;
        let mut interview_token = None;
        if let Some(request_id) = request_id {
            let identity: Option<FollowupRequestIdentity> = sqlx::query_as(
                "SELECT email, language FROM book_request
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(request_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            if let Some(identity) = identity {
                let token = new_token_tx(&mut *tx, action).await?;
                let expires_at = Utc::now() + Duration::days(30);
                let inserted: Option<String> = sqlx::query_scalar(
                    "INSERT INTO book_interview_token
                         (token, tenant_id, request_id, expires_at)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (tenant_id, request_id) DO NOTHING
                     RETURNING token",
                )
                .bind(&token)
                .bind(ctx.tenant.as_uuid())
                .bind(request_id)
                .bind(expires_at)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error(error, action))?;
                let token = if let Some(token) = inserted {
                    token
                } else {
                    sqlx::query_scalar(
                        "SELECT token FROM book_interview_token
                          WHERE tenant_id = $1 AND request_id = $2",
                    )
                    .bind(ctx.tenant.as_uuid())
                    .bind(request_id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|error| store_error(error, action))?
                };
                sqlx::query(
                    "INSERT INTO book_email_log (tenant_id, request_id, kind, dedupe_key)
                     VALUES ($1, $2, 'interview', $3)
                     ON CONFLICT (tenant_id, dedupe_key)
                       WHERE dedupe_key IS NOT NULL AND error_text IS NULL
                       DO NOTHING",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(request_id)
                .bind(format!("interview:{request_id}"))
                .execute(&mut *tx)
                .await
                .map_err(|error| store_error(error, action))?;
                email = Some(identity.email);
                language = Some(identity.language);
                interview_token = Some(token);
            }
        }
        items.push(BookFollowupFiredOut {
            card_id: card.id.to_string(),
            request_id: request_id.map(|id| id.to_string()),
            email,
            interview_token,
            language,
        });
    }
    Ok(BookFollowupRunOut {
        fired: items.len() as i64,
        items,
    })
}

// ── waitlist backfill ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookWaitlistBackfillIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// Restrict to one language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookWaitlistBackfillOut {
    /// Waitlisted requests examined.
    pub candidates: i64,
    /// Requests that now have a token and a queued download email.
    pub queued: i64,
    /// Requests whose edition is still not ready.
    pub skipped: i64,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct WaitlistRow {
    id: Uuid,
    language: String,
    product_key: String,
}

/// Backfill download tokens + email-log rows for waitlisted requests whose edition landed.
#[crate::action(
    name = "book.waitlist_backfill",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_waitlist_backfill(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookWaitlistBackfillIn,
) -> Result<BookWaitlistBackfillOut, ActionError> {
    let action = "book.waitlist_backfill";
    let product = product_key(input.product_key.as_deref())?;
    if let Some(language) = input.language.as_deref() {
        require_lang(language, "language")?;
    }
    let language_filter = input
        .language
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let rows: Vec<WaitlistRow> = sqlx::query_as(
        "SELECT r.id, r.language, r.product_key
           FROM book_request r
          WHERE r.tenant_id = $1
            AND r.product_key = $2
            AND ($3::text IS NULL OR r.language = $3)
            AND EXISTS (
                SELECT 1 FROM book_email_log el
                 WHERE el.request_id = r.id AND el.kind = 'download'
                   AND el.error_text = 'language_not_ready'
            )
            AND NOT EXISTS (
                SELECT 1 FROM book_download_token dt WHERE dt.request_id = r.id
            )
            AND NOT EXISTS (
                SELECT 1 FROM book_email_log ok
                 WHERE ok.request_id = r.id AND ok.kind = 'download'
                   AND ok.error_text IS NULL
            )
          ORDER BY r.created_at ASC, r.id ASC",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(language_filter)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let candidates = rows.len() as i64;
    let mut queued = 0i64;
    let mut skipped = 0i64;
    for row in rows {
        let ready = edition_document_tx(
            &mut *tx,
            ctx.tenant,
            &row.product_key,
            &row.language,
            "epub",
            action,
        )
        .await?;
        if ready.is_none() {
            skipped += 1;
            continue;
        }
        insert_download_token_tx(
            &mut *tx,
            ctx.tenant,
            row.id,
            &row.product_key,
            &row.language,
            14 * 24 * 60 * 60,
            action,
        )
        .await?;
        sqlx::query(
            "INSERT INTO book_email_log (tenant_id, request_id, kind)
             VALUES ($1, $2, 'download')",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        queued += 1;
    }
    Ok(BookWaitlistBackfillOut {
        candidates,
        queued,
        skipped,
    })
}

// ── internal interview event ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookInterviewEventIn {
    /// The reader's request.
    pub request_id: Uuid,
    /// The coaching session id, for the owner digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// `complete | abandoned`.
    pub status: String,
    /// The generated summary, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// A signed transcript link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_url: Option<String>,
    /// Idempotency key for one ending of one session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_key: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BookInterviewEventOut {
    /// Always true on success.
    pub ok: bool,
    /// True when the event key was already claimed.
    pub deduped: bool,
    /// The email-log row, when this call recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_log_id: Option<String>,
    /// The logged kind.
    pub kind: String,
}

/// Record one interview ending for the owner, idempotently per `event_key`.
#[crate::action(
    name = "book.interview_event",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_interview_event(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BookInterviewEventIn,
) -> Result<BookInterviewEventOut, ActionError> {
    let action = "book.interview_event";
    let status = input.status.trim();
    let kind = match status {
        "complete" => "interview_complete",
        "abandoned" => "interview_abandoned",
        _ => {
            return Err(bad(
                "status",
                "invalid_value",
                "must be complete or abandoned",
            ));
        }
    };
    let event_key = input
        .event_key
        .as_deref()
        .map(validate_event_key)
        .transpose()?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM book_request WHERE tenant_id = $1 AND id = $2")
            .bind(ctx.tenant.as_uuid())
            .bind(input.request_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
    if exists.is_none() {
        return Err(ActionError::resource_not_found("book request"));
    }
    if let Some(key) = event_key.as_deref() {
        let done: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM book_email_log
              WHERE tenant_id = $1 AND dedupe_key = $2 AND error_text IS NULL
              LIMIT 1",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some(id) = done {
            return Ok(BookInterviewEventOut {
                ok: true,
                deduped: true,
                email_log_id: Some(id.to_string()),
                kind: kind.to_owned(),
            });
        }
    }
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO book_email_log (tenant_id, request_id, kind, dedupe_key)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, dedupe_key)
           WHERE dedupe_key IS NOT NULL AND error_text IS NULL
           DO NOTHING
         RETURNING id",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.request_id)
    .bind(kind)
    .bind(event_key.as_deref())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let (email_log_id, deduped) = match (inserted, event_key.as_deref()) {
        (Some(id), _) => (Some(id), false),
        (None, Some(key)) => {
            let existing: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM book_email_log
                  WHERE tenant_id = $1 AND dedupe_key = $2 AND error_text IS NULL
                  LIMIT 1",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(key)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            (existing, true)
        }
        (None, None) => return Err(ActionError::internal()),
    };
    Ok(BookInterviewEventOut {
        ok: true,
        deduped,
        email_log_id: email_log_id.map(|id| id.to_string()),
        kind: kind.to_owned(),
    })
}

// ── coaching on the existing conversation/chat channel ─────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingMessageOut {
    /// The conversation-turn id.
    pub id: String,
    /// The session id, when the message was read through a session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// `user | assistant | system`.
    pub role: String,
    /// The message body.
    pub content: String,
    /// Whether this is a salvaged partial assistant turn.
    pub partial: bool,
    /// Whether the provider stopped at the token budget.
    pub truncated: bool,
    /// The client's idempotency id, when one was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_msg_id: Option<String>,
    /// Sequence within the conversation.
    pub seq: i32,
    /// When the turn was created.
    pub created_at: DateTime<Utc>,
    /// True when an idempotent replay returned this row without inserting another.
    pub deduped: bool,
    /// True when this call detected the closing move and completed the session.
    pub completion_detected: bool,
    /// The session status after this call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_status: Option<String>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct TurnRow {
    id: Uuid,
    seq: i32,
    role: String,
    body: String,
    partial: bool,
    truncated: bool,
    client_msg_id: Option<String>,
    created_at: DateTime<Utc>,
}

fn message_out(
    row: TurnRow,
    session_id: Option<String>,
    deduped: bool,
    completion_detected: bool,
    session_status: Option<String>,
) -> CoachingMessageOut {
    CoachingMessageOut {
        id: row.id.to_string(),
        session_id,
        role: row.role,
        content: row.body,
        partial: row.partial,
        truncated: row.truncated,
        client_msg_id: row.client_msg_id,
        seq: row.seq,
        created_at: row.created_at,
        deduped,
        completion_detected,
        session_status,
    }
}

async fn ensure_coaching_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    product: &str,
    reader_ref: &str,
    action: &str,
) -> Result<Uuid, ActionError> {
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT conversation_id FROM book_coaching_conversation
          WHERE tenant_id = $1 AND product_key = $2 AND reader_ref = $3",
    )
    .bind(tenant.as_uuid())
    .bind(product)
    .bind(reader_ref)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(id) = existing {
        return Ok(id);
    }
    let conversation = store::copilot::insert_conversation_tx(
        &mut *conn,
        tenant,
        &store::copilot::NewConversation {
            user_id: None,
            project_id: None,
            subject_kind: None,
            subject_id: None,
            position_id: None,
            title: format!("Book coaching {reader_ref}"),
        },
    )
    .await
    .map_err(|error| match error {
        store::copilot::CopilotStoreError::Database(error) => store_error(error, action),
        _ => ActionError::internal(),
    })?;
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO book_coaching_conversation
             (tenant_id, product_key, reader_ref, conversation_id)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, product_key, reader_ref) DO NOTHING
         RETURNING conversation_id",
    )
    .bind(tenant.as_uuid())
    .bind(product)
    .bind(reader_ref)
    .bind(conversation.id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(id) = inserted {
        return Ok(id);
    }
    sqlx::query_scalar(
        "SELECT conversation_id FROM book_coaching_conversation
          WHERE tenant_id = $1 AND product_key = $2 AND reader_ref = $3",
    )
    .bind(tenant.as_uuid())
    .bind(product)
    .bind(reader_ref)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(ActionError::internal)
}

async fn lock_coaching_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM conversation
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    found
        .map(|_| ())
        .ok_or_else(|| ActionError::resource_not_found("conversation"))
}

#[allow(clippy::too_many_arguments)]
async fn insert_coaching_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    role: &str,
    body: &str,
    partial: bool,
    truncated: bool,
    client_msg_id: Option<&str>,
    action: &str,
) -> Result<TurnRow, ActionError> {
    lock_coaching_conversation_tx(&mut *conn, tenant, conversation_id, action).await?;
    let seq: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) + 1
           FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    let meta = json!({"status": "completed", "coaching": true});
    let row: TurnRow = sqlx::query_as(
        "INSERT INTO conversation_turn
             (tenant_id, conversation_id, seq, role, body, meta, partial, truncated, client_msg_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id, seq, role, body, partial, truncated, client_msg_id, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .bind(seq)
    .bind(role)
    .bind(body)
    .bind(&meta)
    .bind(partial)
    .bind(truncated)
    .bind(client_msg_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    sqlx::query(
        "UPDATE conversation SET updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .execute(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(row)
}

async fn fetch_coaching_turns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    action: &str,
) -> Result<Vec<TurnRow>, ActionError> {
    sqlx::query_as(
        "SELECT id, seq, role, body, partial, truncated, client_msg_id, created_at
           FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
          ORDER BY created_at ASC, id ASC",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct CoachingSessionHead {
    id: Uuid,
    conversation_id: Uuid,
    language: String,
    status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingStartIn {
    /// The product key; defaults to `common-practice`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_key: Option<String>,
    /// The reader's stable reference (request id, email or capability key).
    pub reader_ref: String,
    /// The reader's book request, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
    /// The card this coaching case belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The reader's language; defaults to `en`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// An opening assistant message to persist on a new session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening_message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingStartOut {
    /// The coaching session.
    pub session_id: String,
    /// The reader's single conversation on the chat channel.
    pub conversation_id: String,
    /// The product key.
    pub product_key: String,
    /// The reader reference.
    pub reader_ref: String,
    /// The session language.
    pub language: String,
    /// `in_progress`.
    pub status: String,
    /// True when an existing live session was resumed.
    pub resumed: bool,
    /// True when this call created the session.
    pub created: bool,
    /// The conversation history.
    pub messages: Vec<CoachingMessageOut>,
}

/// Start or resume the reader's one live coaching session on their one conversation.
#[crate::action(
    name = "book.coaching_start",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingStartIn,
) -> Result<CoachingStartOut, ActionError> {
    let action = "book.coaching_start";
    let product = product_key(input.product_key.as_deref())?;
    let reader_ref = input.reader_ref.trim();
    if reader_ref.is_empty()
        || reader_ref.len() > 200
        || reader_ref.chars().any(|ch| ch.is_control())
    {
        return Err(bad(
            "reader_ref",
            "invalid_value",
            "must be 1..200 characters with no control characters",
        ));
    }
    let language = match input.language.as_deref() {
        Some(raw) if !raw.trim().is_empty() => require_lang(raw, "language")?.code.to_owned(),
        _ => "en".to_owned(),
    };
    if let Some(request_id) = input.request_id {
        let found: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM book_request WHERE tenant_id = $1 AND id = $2")
                .bind(ctx.tenant.as_uuid())
                .bind(request_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error(error, action))?;
        if found.is_none() {
            return Err(ActionError::resource_not_found("book request"));
        }
    }
    if let Some(card_id) = input.card_id {
        let found: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM card WHERE tenant_id = $1 AND id = $2")
                .bind(ctx.tenant.as_uuid())
                .bind(card_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error(error, action))?;
        if found.is_none() {
            return Err(ActionError::resource_not_found("card"));
        }
    }
    let conversation_id =
        ensure_coaching_conversation_tx(&mut *tx, ctx.tenant, &product, reader_ref, action).await?;
    let live: Option<CoachingSessionHead> = sqlx::query_as(
        "SELECT id, conversation_id, language, status
           FROM book_coaching_session
          WHERE tenant_id = $1 AND product_key = $2 AND reader_ref = $3
            AND status = 'in_progress'
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(reader_ref)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(live) = live {
        let turns =
            fetch_coaching_turns_tx(&mut *tx, ctx.tenant, live.conversation_id, action).await?;
        let messages = turns
            .into_iter()
            .map(|turn| {
                message_out(
                    turn,
                    Some(live.id.to_string()),
                    false,
                    false,
                    Some(live.status.clone()),
                )
            })
            .collect();
        return Ok(CoachingStartOut {
            session_id: live.id.to_string(),
            conversation_id: live.conversation_id.to_string(),
            product_key: product,
            reader_ref: reader_ref.to_owned(),
            language: live.language,
            status: live.status,
            resumed: true,
            created: false,
            messages,
        });
    }
    let id = Uuid::now_v7();
    let created: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO book_coaching_session
             (id, tenant_id, product_key, reader_ref, conversation_id, request_id, card_id, language)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, product_key, reader_ref) WHERE status = 'in_progress'
         DO NOTHING
         RETURNING id",
    )
    .bind(id)
    .bind(ctx.tenant.as_uuid())
    .bind(&product)
    .bind(reader_ref)
    .bind(conversation_id)
    .bind(input.request_id)
    .bind(input.card_id)
    .bind(&language)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if created.is_none() {
        let winner: Option<CoachingSessionHead> = sqlx::query_as(
            "SELECT id, conversation_id, language, status
               FROM book_coaching_session
              WHERE tenant_id = $1 AND product_key = $2 AND reader_ref = $3
                AND status = 'in_progress'
              LIMIT 1",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&product)
        .bind(reader_ref)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        let Some(winner) = winner else {
            return Err(ActionError::new(
                503,
                "session_unavailable",
                "could not create or resume the coaching session",
            ));
        };
        let turns =
            fetch_coaching_turns_tx(&mut *tx, ctx.tenant, winner.conversation_id, action).await?;
        let messages = turns
            .into_iter()
            .map(|turn| {
                message_out(
                    turn,
                    Some(winner.id.to_string()),
                    false,
                    false,
                    Some(winner.status.clone()),
                )
            })
            .collect();
        return Ok(CoachingStartOut {
            session_id: winner.id.to_string(),
            conversation_id: winner.conversation_id.to_string(),
            product_key: product,
            reader_ref: reader_ref.to_owned(),
            language: winner.language,
            status: winner.status,
            resumed: true,
            created: false,
            messages,
        });
    }
    if let Some(opening) = input.opening_message.as_deref() {
        let opening = opening.trim();
        if !opening.is_empty() {
            insert_coaching_turn_tx(
                &mut *tx,
                ctx.tenant,
                conversation_id,
                "assistant",
                opening,
                false,
                false,
                None,
                action,
            )
            .await?;
        }
    }
    let turns = fetch_coaching_turns_tx(&mut *tx, ctx.tenant, conversation_id, action).await?;
    let messages = turns
        .into_iter()
        .map(|turn| {
            message_out(
                turn,
                Some(id.to_string()),
                false,
                false,
                Some("in_progress".to_owned()),
            )
        })
        .collect();
    Ok(CoachingStartOut {
        session_id: id.to_string(),
        conversation_id: conversation_id.to_string(),
        product_key: product,
        reader_ref: reader_ref.to_owned(),
        language,
        status: "in_progress".to_owned(),
        resumed: false,
        created: true,
        messages,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingMessageIn {
    /// The session to append to.
    pub session_id: Uuid,
    /// `user | assistant`.
    pub role: String,
    /// The message text.
    pub content: String,
    /// The client's idempotency id; a retried id returns the existing turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_msg_id: Option<String>,
    /// True for a salvaged partial assistant turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    /// True when the provider stopped at the token budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

/// Append one idempotent coaching message; detect the closing move once.
#[crate::action(
    name = "book.coaching_message",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_message(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingMessageIn,
) -> Result<CoachingMessageOut, ActionError> {
    let action = "book.coaching_message";
    let role = input.role.trim().to_ascii_lowercase();
    if !matches!(role.as_str(), "user" | "assistant") {
        return Err(bad("role", "invalid_value", "must be user or assistant"));
    }
    let cleaned: String = input
        .content
        .chars()
        .filter(|ch| {
            !matches!(
                *ch,
                '\u{0000}'..='\u{0008}'
                    | '\u{000b}'
                    | '\u{000c}'
                    | '\u{000e}'..='\u{001f}'
                    | '\u{007f}'
            )
        })
        .collect();
    let content = cleaned.trim().to_owned();
    if content.is_empty() {
        return Err(bad("content", "required", "must not be empty"));
    }
    if content.chars().count() > 8_000 {
        return Err(bad(
            "content",
            "invalid_value",
            "must be at most 8000 characters",
        ));
    }
    let client_msg_id = input
        .client_msg_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(id) = client_msg_id.as_deref()
        && id.len() > 64
    {
        return Err(bad(
            "client_msg_id",
            "invalid_value",
            "must be at most 64 characters",
        ));
    }
    let partial = input.partial.unwrap_or(false);
    let truncated = input.truncated.unwrap_or(false);

    let session: Option<(Uuid, String, String, String, chrono::DateTime<Utc>)> = sqlx::query_as(
        "SELECT conversation_id, status, product_key, reader_ref,
                coalesce(revived_at, created_at)
           FROM book_coaching_session
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.session_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let Some((conversation_id, status, product_key, reader_ref, mut session_created_at)) = session
    else {
        return Err(ActionError::resource_not_found("coaching session"));
    };
    if status == "complete" {
        return Err(ActionError::new(
            409,
            "session_complete",
            "the coaching session is already complete",
        ));
    }
    let mut current_status = status;
    if current_status == "abandoned" {
        // One live interview per reader is a partial unique index; a revive must not collide
        // with another live session for the same reader.
        let other_live: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM book_coaching_session
              WHERE tenant_id = $1 AND product_key = $2 AND reader_ref = $3
                AND status = 'in_progress' AND id <> $4",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&product_key)
        .bind(&reader_ref)
        .bind(input.session_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if other_live.is_some() {
            return Err(ActionError::new(
                409,
                "coaching_session_live",
                "another coaching session is live for this reader",
            ));
        }
        sqlx::query(
            "UPDATE book_coaching_session
                SET status = 'in_progress', revive_count = revive_count + 1,
                    revived_at = now(),
                    ended_at = NULL, analysis_attempts = 0, analysis_attempted_at = NULL,
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND status = 'abandoned'",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(input.session_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        current_status = "in_progress".to_owned();
        session_created_at = Utc::now();
    }
    if let Some(id) = client_msg_id.as_deref() {
        let existing: Option<TurnRow> = sqlx::query_as(
            "SELECT id, seq, role, body, partial, truncated, client_msg_id, created_at
               FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2 AND client_msg_id = $3",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(conversation_id)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some(existing) = existing {
            return Ok(message_out(
                existing,
                Some(input.session_id.to_string()),
                true,
                false,
                Some(current_status),
            ));
        }
    }
    let turn = insert_coaching_turn_tx(
        &mut *tx,
        ctx.tenant,
        conversation_id,
        &role,
        &content,
        partial,
        truncated,
        client_msg_id.as_deref(),
        action,
    )
    .await?;
    let mut completion_detected = false;
    if role == "assistant" && !partial {
        // The closing move is the tenant's configured marker; the default keeps the original
        // reader-channel CTA. Count only assistant turns since this session began, so a revived
        // session starts its own count instead of inheriting the reader's earlier conversation.
        let marker: Option<String> = sqlx::query_scalar(
            "SELECT settings->>'coaching_closing_marker' FROM tenant WHERE id = $1",
        )
        .bind(ctx.tenant.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?
        .flatten();
        let marker = marker
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("george@nonagentic.ai")
            .to_ascii_lowercase();
        if content.to_ascii_lowercase().contains(&marker) {
            let assistant_turns: i64 = sqlx::query_scalar(
                "SELECT count(*)::bigint FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2
                AND role = 'assistant' AND partial = false
                AND created_at >= $3",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(conversation_id)
            .bind(session_created_at)
            .fetch_one(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
            if assistant_turns >= 4 {
                let completed: Option<Uuid> = sqlx::query_scalar(
                    "UPDATE book_coaching_session
                    SET status = 'complete', ended_at = now(),
                        completion_detected_at = coalesce(completion_detected_at, now()),
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2 AND status = 'in_progress'
                  RETURNING id",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(input.session_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error(error, action))?;
                if completed.is_some() {
                    completion_detected = true;
                    current_status = "complete".to_owned();
                }
            }
        }
    }
    Ok(message_out(
        turn,
        Some(input.session_id.to_string()),
        false,
        completion_detected,
        Some(current_status),
    ))
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingFinalizeIn {
    /// The session to finalise.
    pub session_id: Uuid,
    /// `complete | abandoned`; defaults to `complete` when the session is live.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The generated summary; written once per ending and once to the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The structured analysis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analysis: Option<Value>,
    /// The idempotency key for the owner notification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_key: Option<String>,
    /// An optional external transcript URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingFinalizeOut {
    /// The session.
    pub session_id: String,
    /// The terminal status.
    pub status: String,
    /// True when this call moved the session from in_progress to terminal.
    pub completed: bool,
    /// True when the session was already terminal.
    pub already_terminal: bool,
    /// True when this call wrote the summary to the session.
    pub summary_written: bool,
    /// The card the summary belongs to, when linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    /// True when this call wrote the summary to the card.
    pub card_summary_written: bool,
    /// True when this call recorded the owner notification event.
    pub event_recorded: bool,
    /// True when the event key was already claimed.
    pub event_deduped: bool,
    /// The signed capability handle for the transcript.
    pub transcript_handle: String,
    /// When the transcript handle expires.
    pub transcript_expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct SessionFinalizeRow {
    request_id: Option<Uuid>,
    card_id: Option<Uuid>,
    status: String,
    summary: Option<String>,
}

/// Finalise a coaching session; complete transition and summary are each written once.
#[crate::action(
    name = "book.coaching_finalize",
    version = 1,
    kind = "internal",
    scopes = ["messages:write", "cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_finalize(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingFinalizeIn,
) -> Result<CoachingFinalizeOut, ActionError> {
    let action = "book.coaching_finalize";
    let requested_status = match input.status.as_deref() {
        Some(raw) => {
            let status = raw.trim();
            if !matches!(status, "complete" | "abandoned") {
                return Err(bad(
                    "status",
                    "invalid_value",
                    "must be complete or abandoned",
                ));
            }
            Some(status.to_owned())
        }
        None => None,
    };
    let event_key = input
        .event_key
        .as_deref()
        .map(validate_event_key)
        .transpose()?;
    let session: Option<SessionFinalizeRow> = sqlx::query_as(
        "SELECT request_id, card_id, status, summary
           FROM book_coaching_session
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.session_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let session = session.ok_or_else(|| ActionError::resource_not_found("coaching session"))?;
    let current_status = session.status.clone();
    let target = match (current_status.as_str(), requested_status.as_deref()) {
        ("in_progress", Some(status)) => status.to_owned(),
        ("in_progress", None) => "complete".to_owned(),
        (current, Some(status)) if current == status => current.to_owned(),
        (current, Some(_)) => {
            return Err(ActionError::new(
                409,
                "coaching_invalid_transition",
                format!("the coaching session is already {current}"),
            ));
        }
        (current, None) => current.to_owned(),
    };
    let transitioned = current_status == "in_progress";
    let completed = if transitioned {
        sqlx::query(
            "UPDATE book_coaching_session
                SET status = $3, ended_at = now(),
                    completion_detected_at = CASE
                        WHEN $3 = 'complete' THEN coalesce(completion_detected_at, now())
                        ELSE completion_detected_at
                    END,
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND status = 'in_progress'",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(input.session_id)
        .bind(&target)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        true
    } else {
        false
    };
    let already_terminal = !transitioned;

    let summary_written = if let Some(summary) = input.summary.as_deref() {
        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE book_coaching_session
                SET summary = $3, analysis = coalesce($4::jsonb, analysis),
                    summary_epoch = revive_count,
                    analysis_attempts = analysis_attempts + 1,
                    analysis_attempted_at = now(),
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2
                AND summary_epoch IS DISTINCT FROM revive_count
              RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(input.session_id)
        .bind(summary)
        .bind(input.analysis.as_ref())
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        updated.is_some()
    } else {
        false
    };

    let summary_for_card = input.summary.as_deref().or(session.summary.as_deref());
    let mut card_summary_written = false;
    if let (Some(card_id), Some(summary)) = (session.card_id, summary_for_card) {
        let summary_meta = json!({
            "session_id": input.session_id,
            "status": target,
            "summary": summary,
            "finalized_at": Utc::now(),
        });
        let updated: Option<(Uuid, Uuid)> = sqlx::query_as(
            "UPDATE card
                SET meta = meta || jsonb_build_object('coaching_summary', $3::jsonb),
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2
                AND (meta->'coaching_summary' IS NULL
                     OR meta->'coaching_summary'->>'session_id' IS DISTINCT FROM $4)
              RETURNING id, board_id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(card_id)
        .bind(&summary_meta)
        .bind(input.session_id.to_string())
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some((card, board_id)) = updated {
            card_summary_written = true;
            emit_event(
                &mut *tx,
                ctx.tenant,
                &format!("board:{board_id}"),
                "card.updated",
                "card",
                card,
                json!({"card_id": card, "changed": ["meta"]}),
            )
            .await?;
        }
    }

    let mut event_recorded = false;
    let mut event_deduped = false;
    if let (Some(key), Some(request_id)) = (event_key.as_deref(), session.request_id) {
        let kind = if target == "complete" {
            "interview_complete"
        } else {
            "interview_abandoned"
        };
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO book_email_log (tenant_id, request_id, kind, dedupe_key)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (tenant_id, dedupe_key)
               WHERE dedupe_key IS NOT NULL AND error_text IS NULL
               DO NOTHING
             RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(request_id)
        .bind(kind)
        .bind(key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if inserted.is_some() {
            event_recorded = true;
        } else {
            event_deduped = true;
        }
        sqlx::query(
            "UPDATE book_coaching_session
                SET notified_at = coalesce(notified_at, now()),
                    notified_epoch = revive_count, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(input.session_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    }

    let transcript_exp = unix_ts(30 * 24 * 60 * 60);
    let payload = TranscriptHandle {
        sid: input.session_id,
        exp: transcript_exp,
    };
    let payload_bytes = serde_json::to_vec(&payload).map_err(|_| ActionError::internal())?;
    let transcript_handle = sign_handle("transcript:", &payload_bytes)?;
    Ok(CoachingFinalizeOut {
        session_id: input.session_id.to_string(),
        status: target,
        completed,
        already_terminal,
        summary_written,
        card_id: session.card_id.map(|id| id.to_string()),
        card_summary_written,
        event_recorded,
        event_deduped,
        transcript_handle,
        transcript_expires_at: ts_to_datetime(transcript_exp).unwrap_or_else(Utc::now),
    })
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct SessionViewRow {
    id: Uuid,
    product_key: String,
    reader_ref: String,
    conversation_id: Uuid,
    request_id: Option<Uuid>,
    card_id: Option<Uuid>,
    language: String,
    status: String,
    summary: Option<String>,
    analysis: Option<Value>,
    completion_detected_at: Option<DateTime<Utc>>,
    ended_at: Option<DateTime<Utc>>,
    revive_count: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingSessionOut {
    /// The session id.
    pub id: String,
    /// The product key.
    pub product_key: String,
    /// The reader reference.
    pub reader_ref: String,
    /// The one conversation on the chat channel.
    pub conversation_id: String,
    /// The linked book request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// The linked card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    /// The session language.
    pub language: String,
    /// `in_progress | complete | abandoned`.
    pub status: String,
    /// The summary, when generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The structured analysis, when generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analysis: Option<Value>,
    /// When the closing move was detected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_detected_at: Option<DateTime<Utc>>,
    /// When the session ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<DateTime<Utc>>,
    /// Monotonic revive epoch.
    pub revive_count: i32,
    /// When the session started.
    pub created_at: DateTime<Utc>,
    /// When the session last changed.
    pub updated_at: DateTime<Utc>,
    /// The conversation transcript.
    pub messages: Vec<CoachingMessageOut>,
}

async fn coaching_session_out_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    session_id: Uuid,
    action: &str,
) -> Result<Option<CoachingSessionOut>, ActionError> {
    let row: Option<SessionViewRow> = sqlx::query_as(
        "SELECT id, product_key, reader_ref, conversation_id, request_id, card_id,
                language, status, summary, analysis, completion_detected_at, ended_at,
                revive_count, created_at, updated_at
           FROM book_coaching_session
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(session_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    let Some(row) = row else {
        return Ok(None);
    };
    let turns = fetch_coaching_turns_tx(&mut *conn, tenant, row.conversation_id, action).await?;
    let status = row.status.clone();
    let id = row.id.to_string();
    let messages = turns
        .into_iter()
        .map(|turn| message_out(turn, Some(id.clone()), false, false, Some(status.clone())))
        .collect();
    Ok(Some(CoachingSessionOut {
        id: row.id.to_string(),
        product_key: row.product_key,
        reader_ref: row.reader_ref,
        conversation_id: row.conversation_id.to_string(),
        request_id: row.request_id.map(|id| id.to_string()),
        card_id: row.card_id.map(|id| id.to_string()),
        language: row.language,
        status: row.status,
        summary: row.summary,
        analysis: row.analysis,
        completion_detected_at: row.completion_detected_at,
        ended_at: row.ended_at,
        revive_count: row.revive_count,
        created_at: row.created_at,
        updated_at: row.updated_at,
        messages,
    }))
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingGetIn {
    /// The session id.
    pub session_id: Uuid,
}

/// Read one coaching session with its full transcript and analysis.
#[crate::action(
    name = "book.coaching_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingGetIn,
) -> Result<CoachingSessionOut, ActionError> {
    coaching_session_out_tx(&mut *tx, ctx.tenant, input.session_id, "book.coaching_get")
        .await?
        .ok_or_else(|| ActionError::resource_not_found("coaching session"))
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct CoachingStatsIn {}

#[derive(Clone, Debug, sqlx::FromRow)]
struct CoachingTotals {
    sessions: i64,
    messages: i64,
    partial_messages: i64,
    truncated_messages: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingCountOut {
    /// The group key.
    pub key: String,
    /// The session count.
    pub sessions: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingStatsOut {
    /// Total sessions.
    pub sessions: i64,
    /// Total chat-channel messages.
    pub messages: i64,
    /// Partial assistant turns.
    pub partial_messages: i64,
    /// Truncated assistant turns.
    pub truncated_messages: i64,
    /// Sessions by status.
    pub by_status: Vec<CoachingCountOut>,
    /// Sessions by product.
    pub by_product: Vec<CoachingCountOut>,
}

/// Public, aggregate-only coaching counters, no PII.
#[crate::action(
    name = "book.coaching_stats",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_stats(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: CoachingStatsIn,
) -> Result<CoachingStatsOut, ActionError> {
    let action = "book.coaching_stats";
    let totals: CoachingTotals = sqlx::query_as(
        "SELECT
            (SELECT count(*)::bigint FROM book_coaching_session WHERE tenant_id = $1) AS sessions,
            (SELECT count(*)::bigint
               FROM conversation_turn t
               JOIN book_coaching_conversation c
                 ON c.tenant_id = t.tenant_id AND c.conversation_id = t.conversation_id
              WHERE t.tenant_id = $1) AS messages,
            (SELECT count(*)::bigint
               FROM conversation_turn t
               JOIN book_coaching_conversation c
                 ON c.tenant_id = t.tenant_id AND c.conversation_id = t.conversation_id
              WHERE t.tenant_id = $1 AND t.partial) AS partial_messages,
            (SELECT count(*)::bigint
               FROM conversation_turn t
               JOIN book_coaching_conversation c
                 ON c.tenant_id = t.tenant_id AND c.conversation_id = t.conversation_id
              WHERE t.tenant_id = $1 AND t.truncated) AS truncated_messages",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let statuses: Vec<(String, i64)> = sqlx::query_as(
        "SELECT status, count(*)::bigint
           FROM book_coaching_session
          WHERE tenant_id = $1
          GROUP BY status
          ORDER BY status",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let products: Vec<(String, i64)> = sqlx::query_as(
        "SELECT product_key, count(*)::bigint
           FROM book_coaching_session
          WHERE tenant_id = $1
          GROUP BY product_key
          ORDER BY product_key",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(CoachingStatsOut {
        sessions: totals.sessions,
        messages: totals.messages,
        partial_messages: totals.partial_messages,
        truncated_messages: totals.truncated_messages,
        by_status: statuses
            .into_iter()
            .map(|(key, sessions)| CoachingCountOut { key, sessions })
            .collect(),
        by_product: products
            .into_iter()
            .map(|(key, sessions)| CoachingCountOut { key, sessions })
            .collect(),
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingTranscriptIn {
    /// The signed transcript handle.
    pub h: String,
}

/// Open the transcript through the signed capability link minted by finalize.
#[crate::action(
    name = "book.coaching_transcript_read",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_transcript_read(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingTranscriptIn,
) -> Result<CoachingSessionOut, ActionError> {
    let payload_bytes = verify_handle("transcript:", input.h.trim(), "transcript_handle_invalid")?;
    let payload: TranscriptHandle = serde_json::from_slice(&payload_bytes).map_err(|_| {
        ActionError::new(
            410,
            "transcript_handle_invalid",
            "the signed transcript payload is unreadable",
        )
    })?;
    if payload.exp < Utc::now().timestamp() {
        return Err(ActionError::new(
            410,
            "transcript_handle_invalid",
            "the signed transcript link has expired",
        ));
    }
    coaching_session_out_tx(
        &mut *tx,
        ctx.tenant,
        payload.sid,
        "book.coaching_transcript_read",
    )
    .await?
    .ok_or_else(|| ActionError::resource_not_found("coaching session"))
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingReapIn {
    /// Idle minutes before an in-progress session is abandoned; defaults to 15.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_minutes: Option<i64>,
    /// Maximum stale sessions to reap in one call; defaults to 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoachingReapOut {
    /// Sessions scanned as idle.
    pub scanned: i64,
    /// Sessions transitioned to `abandoned`.
    pub reaped: i64,
    /// The abandoned session ids.
    pub session_ids: Vec<String>,
}

/// Abandon in-progress coaching sessions idle past `idle_minutes` (default 15).
#[crate::action(
    name = "book.coaching_reap",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn book_coaching_reap(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachingReapIn,
) -> Result<CoachingReapOut, ActionError> {
    let action = "book.coaching_reap";
    let idle_minutes = input.idle_minutes.unwrap_or(15);
    if !(1..=7 * 24 * 60).contains(&idle_minutes) {
        return Err(bad(
            "idle_minutes",
            "invalid_value",
            "must be between 1 and 10080",
        ));
    }
    let idle_minutes = i32::try_from(idle_minutes).map_err(|_| {
        bad(
            "idle_minutes",
            "invalid_value",
            "must be between 1 and 10080",
        )
    })?;
    let batch = input.batch.unwrap_or(200).clamp(1, 1000);
    let stale: Vec<Uuid> = sqlx::query_scalar(
        "SELECT s.id
           FROM book_coaching_session s
          WHERE s.tenant_id = $1
            AND s.status = 'in_progress'
            AND COALESCE(
                  (SELECT max(t.created_at)
                     FROM conversation_turn t
                    WHERE t.tenant_id = s.tenant_id
                      AND t.conversation_id = s.conversation_id
                      AND t.created_at >= s.created_at),
                  s.created_at)
                < now() - make_interval(mins => $2)
          ORDER BY s.created_at ASC, s.id ASC
          LIMIT $3",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(idle_minutes)
    .bind(batch)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let scanned = stale.len() as i64;
    let mut reaped_ids = Vec::new();
    for id in stale {
        let reaped: Option<Uuid> = sqlx::query_scalar(
            "UPDATE book_coaching_session
                SET status = 'abandoned', ended_at = now(),
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND status = 'in_progress'
              RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some(id) = reaped {
            reaped_ids.push(id.to_string());
        }
    }
    Ok(CoachingReapOut {
        scanned,
        reaped: reaped_ids.len() as i64,
        session_ids: reaped_ids,
    })
}
