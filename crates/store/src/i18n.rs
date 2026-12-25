#![forbid(unsafe_code)]
//! Wave E.5 — the i18n locale catalogue store (migration `0257_locale_catalog.sql`).
//!
//! Three tenant-scoped tables and the typed reads/writes the `i18n.*` actions use:
//!
//! * `i18n_locale` — one row per supported locale a tenant declares: the eight merqi.nl
//!   locales `ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`; `rtl` is pinned true for
//!   `ar`/`he` by CHECK;
//! * `i18n_catalogue` — one locale's catalogue header for a catalogue key and optional page
//!   route: its required key set, key-complete flag, `draft | published` status and version;
//! * `i18n_catalogue_entry` — the key/value entries under a catalogue, bound by the
//!   tenant-composite FK `(tenant_id, catalogue_id)`.
//!
//! Every table carries RLS ENABLE + FORCE on `app_current_tenant()` and every query here also
//! binds `tenant_id` explicitly (CONTRACT §2).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The closed supported locale set (the eight merqi.nl locales).
pub const SUPPORTED_LOCALES: [&str; 8] = ["ar", "de", "en", "es", "fr", "he", "nl", "pl"];

/// The right-to-left locales; `ar` and `he`.
pub const RTL_LOCALES: [&str; 2] = ["ar", "he"];

/// Whether `code` is one of the supported locales.
pub fn supported_locale(code: &str) -> bool {
    SUPPORTED_LOCALES.contains(&code)
}

/// Whether `code` is right-to-left (`ar` or `he`).
pub fn rtl_locale(code: &str) -> bool {
    RTL_LOCALES.contains(&code)
}

// ── locale ──────────────────────────────────────────────────────────────────────────────

/// One `i18n_locale` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct I18nLocaleRecord {
    /// Row id.
    pub id: Uuid,
    /// The lower-case locale code (`ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`).
    pub code: String,
    /// Display name.
    pub name: String,
    /// `ltr` or `rtl`.
    pub direction: String,
    /// True for `ar` and `he`.
    pub rtl: bool,
    /// Whether the locale is enabled for the tenant.
    pub enabled: bool,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A locale declaration to upsert by `(tenant_id, code)`.
#[derive(Clone, Debug)]
pub struct NewI18nLocale<'a> {
    /// The locale code.
    pub code: &'a str,
    /// Display name.
    pub name: &'a str,
    /// `ltr` or `rtl`.
    pub direction: &'a str,
    /// Whether the locale is right-to-left.
    pub rtl: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const LOCALE_COLUMNS: &str =
    "id, code, name, direction, rtl, enabled, version, created_at, updated_at";

/// Insert or refresh one declared locale; the unique key is `(tenant_id, code)`.
pub async fn upsert_locale_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewI18nLocale<'_>,
) -> Result<I18nLocaleRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO i18n_locale
             (tenant_id, code, name, direction, rtl, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $6)
         ON CONFLICT (tenant_id, code) DO UPDATE
             SET name = excluded.name,
                 direction = excluded.direction,
                 rtl = excluded.rtl,
                 updated_by = excluded.updated_by,
                 version = i18n_locale.version + 1,
                 updated_at = now()
         RETURNING {LOCALE_COLUMNS}"
    );
    sqlx::query_as::<_, I18nLocaleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.code)
        .bind(new.name)
        .bind(new.direction)
        .bind(new.rtl)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one declared locale in the caller's tenant.
pub async fn get_locale_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    code: &str,
) -> Result<Option<I18nLocaleRecord>, sqlx::Error> {
    let sql =
        format!("SELECT {LOCALE_COLUMNS} FROM i18n_locale WHERE tenant_id = $1 AND code = $2");
    sqlx::query_as::<_, I18nLocaleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(code)
        .fetch_optional(&mut *conn)
        .await
}

/// Every declared locale of the caller's tenant, code-ordered.
pub async fn list_locales_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<I18nLocaleRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LOCALE_COLUMNS} FROM i18n_locale
          WHERE tenant_id = $1
          ORDER BY code"
    );
    sqlx::query_as::<_, I18nLocaleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}

// ── catalogue ───────────────────────────────────────────────────────────────────────────

/// One `i18n_catalogue` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct I18nCatalogueRecord {
    /// Row id.
    pub id: Uuid,
    /// The locale code the catalogue translates.
    pub locale_code: String,
    /// The optional page route the catalogue belongs to.
    pub page_route: Option<String>,
    /// The caller-owned catalogue key within the locale.
    pub catalogue_key: String,
    /// An optional title.
    pub title: Option<String>,
    /// The required key set as a JSON array of strings.
    pub required_keys: Value,
    /// `draft | published`.
    pub status: String,
    /// Whether every required key has an entry.
    pub complete: bool,
    /// Number of entries.
    pub entry_count: i32,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// One key/value entry to write under a catalogue.
#[derive(Clone, Debug)]
pub struct I18nCatalogueEntryInput<'a> {
    /// The catalogue key.
    pub key: &'a str,
    /// The translated value.
    pub value: &'a str,
}

/// One catalogue upsert with its complete entry set.
#[derive(Clone, Debug)]
pub struct NewI18nCatalogue<'a> {
    /// The locale code.
    pub locale_code: &'a str,
    /// The catalogue key within the locale.
    pub catalogue_key: &'a str,
    /// The optional page route.
    pub page_route: Option<&'a str>,
    /// An optional title.
    pub title: Option<&'a str>,
    /// The required key set as a JSON array of strings.
    pub required_keys: &'a Value,
    /// `draft | published`.
    pub status: &'a str,
    /// Whether every required key has an entry.
    pub complete: bool,
    /// The complete entry set; an empty slice is refused by the action layer.
    pub entries: &'a [I18nCatalogueEntryInput<'a>],
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// One `i18n_catalogue_entry` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct I18nCatalogueEntryRecord {
    /// The catalogue key.
    pub key: String,
    /// The translated value.
    pub value: String,
}

const CATALOGUE_COLUMNS: &str = "id, locale_code, page_route, catalogue_key, title, \
                                 required_keys, status, complete, entry_count, version, \
                                 created_at, updated_at";

/// Insert or replace one catalogue header and its complete entry set.
///
/// The header is keyed by `(tenant_id, catalogue_key, locale_code)`; a replay bumps `version`.
/// The old entries are replaced in the same caller transaction, so a failed insert rolls the
/// whole catalogue back. The database CHECK refuses a `published` catalogue that is not
/// key-complete (`status <> 'published' OR (complete AND entry_count > 0)`).
pub async fn upsert_catalogue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewI18nCatalogue<'_>,
) -> Result<I18nCatalogueRecord, sqlx::Error> {
    let entry_count = i32::try_from(new.entries.len()).unwrap_or(i32::MAX);
    let sql = format!(
        "INSERT INTO i18n_catalogue
             (tenant_id, locale_code, page_route, catalogue_key, title, required_keys, status,
              complete, entry_count, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
         ON CONFLICT (tenant_id, catalogue_key, locale_code) DO UPDATE
             SET locale_code = excluded.locale_code,
                 page_route = excluded.page_route,
                 title = excluded.title,
                 required_keys = excluded.required_keys,
                 status = excluded.status,
                 complete = excluded.complete,
                 entry_count = excluded.entry_count,
                 updated_by = excluded.updated_by,
                 version = i18n_catalogue.version + 1,
                 updated_at = now()
         RETURNING {CATALOGUE_COLUMNS}"
    );
    let record = sqlx::query_as::<_, I18nCatalogueRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.locale_code)
        .bind(new.page_route)
        .bind(new.catalogue_key)
        .bind(new.title)
        .bind(new.required_keys)
        .bind(new.status)
        .bind(new.complete)
        .bind(entry_count)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await?;

    sqlx::query("DELETE FROM i18n_catalogue_entry WHERE tenant_id = $1 AND catalogue_id = $2")
        .bind(tenant.as_uuid())
        .bind(record.id)
        .execute(&mut *conn)
        .await?;

    for entry in new.entries {
        sqlx::query(
            "INSERT INTO i18n_catalogue_entry (tenant_id, catalogue_id, key, value)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(tenant.as_uuid())
        .bind(record.id)
        .bind(entry.key)
        .bind(entry.value)
        .execute(&mut *conn)
        .await?;
    }

    Ok(record)
}

/// Read one catalogue by its locale and catalogue key in the caller's tenant.
pub async fn get_catalogue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    locale_code: &str,
    catalogue_key: &str,
) -> Result<Option<I18nCatalogueRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {CATALOGUE_COLUMNS} FROM i18n_catalogue
          WHERE tenant_id = $1 AND locale_code = $2 AND catalogue_key = $3"
    );
    sqlx::query_as::<_, I18nCatalogueRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(locale_code)
        .bind(catalogue_key)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of catalogues, newest first, optionally filtered by locale and page route.
pub async fn list_catalogues_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    locale_code: Option<&str>,
    page_route: Option<&str>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<I18nCatalogueRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {CATALOGUE_COLUMNS} FROM i18n_catalogue
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR locale_code = $2)
            AND ($3::text IS NULL OR page_route = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let (created_at, id) = match after {
        Some((created_at, id)) => (Some(created_at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as::<_, I18nCatalogueRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(locale_code)
        .bind(page_route)
        .bind(created_at)
        .bind(id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Every entry of one catalogue, key-ordered.
pub async fn list_entries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    catalogue_id: Uuid,
) -> Result<Vec<I18nCatalogueEntryRecord>, sqlx::Error> {
    sqlx::query_as::<_, I18nCatalogueEntryRecord>(
        "SELECT key, value FROM i18n_catalogue_entry
          WHERE tenant_id = $1 AND catalogue_id = $2
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(catalogue_id)
    .fetch_all(&mut *conn)
    .await
}
