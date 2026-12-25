#![forbid(unsafe_code)]
//! Wave E.5 — the i18n locale catalogue action family (merqi, local Wave E build-out).
//!
//! Local build-out of the remaining seven locales (owner lifted ruling 26 on 2026-12-22 for
//! local Wave E definitions only; published pages and the external `websites` repository stay
//! live-pending):
//!
//! * `i18n.catalog_set` — write or replace one locale's key/value catalogue for a catalogue
//!   key (and optional page route). The catalogue is key-complete gated: every key in the
//!   required set (the caller's `required_keys`, or the stored requirement on update, or the
//!   entry keys for a new catalogue) must have a non-empty entry, and a missing required key
//!   fails named as `catalogue_incomplete` before any row is written. `publish = true` marks
//!   the catalogue `published` only when it is complete;
//! * `i18n.catalog_get` — read one locale catalogue back with its entries;
//! * `i18n.catalog_list` — one cursor page of catalogues, optionally filtered by locale and
//!   page route;
//! * `i18n.locale_list` — the closed supported locale set (`ar`, `de`, `en`, `es`, `fr`, `he`,
//!   `nl`, `pl`) with each locale's `rtl` flag (`ar`/`he`) and the tenant's declaration state.
//!
//! The closed locale set lives in `crate::site::locale` so `site.plan`, `site.publish` and
//! `i18n.*` agree on the eight locales, the deterministic `<locale>/<route>/index.html`
//! targets and the right-to-left pair.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::site::locale::{direction, is_rtl, locale_name, valid_locale_tag};
use crate::spec::HandlerOutput;
use crate::views::{EmptyIn, Page, PageIn};

/// The closed set of supported locale codes (the eight merqi.nl locales).
pub const SUPPORTED_LOCALES: [&str; 8] = crate::site::locale::SUPPORTED_LOCALES;

/// The right-to-left locales; `ar` and `he` carry `rtl = true`.
pub const RTL_LOCALES: [&str; 2] = crate::site::locale::RTL_LOCALES;

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn normalise_locale(raw: &str, field: &str) -> Result<String, ActionError> {
    let locale = raw.trim();
    if !valid_locale_tag(locale) {
        return Err(invalid(
            field,
            "invalid_locale",
            format!(
                "the locale is a lower-case language tag from the supported set: {}",
                SUPPORTED_LOCALES.join(", ")
            ),
        ));
    }
    if !SUPPORTED_LOCALES.contains(&locale) {
        return Err(invalid(
            field,
            "unknown_locale",
            format!(
                "unknown locale {locale:?}: the supported locales are {}",
                SUPPORTED_LOCALES.join(", ")
            ),
        ));
    }
    Ok(locale.to_owned())
}

fn normalise_catalogue_key(raw: &str) -> Result<String, ActionError> {
    let key = raw.trim();
    if key.is_empty() {
        return Err(invalid(
            "catalogue_key",
            "required",
            "the catalogue key must not be empty",
        ));
    }
    if key.len() > 200 || key.chars().any(char::is_control) {
        return Err(invalid(
            "catalogue_key",
            "invalid_key",
            "the catalogue key must be at most 200 characters without control characters",
        ));
    }
    Ok(key.to_owned())
}

fn normalise_route(raw: Option<&str>) -> Result<Option<String>, ActionError> {
    let Some(route) = raw.map(str::trim).filter(|route| !route.is_empty()) else {
        return Ok(None);
    };
    let valid = route == "/"
        || (route.starts_with('/')
            && !route.ends_with('/')
            && route[1..].split('/').all(|segment| {
                !segment.is_empty()
                    && segment != "."
                    && segment != ".."
                    && segment
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
            }));
    if !valid {
        return Err(invalid(
            "page_route",
            "invalid_route",
            "the page route starts with '/', has no empty, '.' or '..' segment and no trailing \
             '/' except the root",
        ));
    }
    Ok(Some(route.to_owned()))
}

fn page_cursor(cursor: Option<&str>) -> Result<Option<(DateTime<Utc>, Uuid)>, ActionError> {
    match cursor {
        None => Ok(None),
        Some(raw) => store::actions::decode_time_cursor(raw)
            .map(Some)
            .ok_or_else(|| {
                invalid(
                    "cursor",
                    "invalid_cursor",
                    "not a cursor this service issued",
                )
            }),
    }
}

// ── views ───────────────────────────────────────────────────────────────────────────────

/// One locale catalogue as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct I18nCatalogOut {
    /// The catalogue row id.
    pub id: Uuid,
    /// The locale code.
    pub locale: String,
    /// Whether the locale is right-to-left (`ar`/`he`).
    pub rtl: bool,
    /// `ltr` or `rtl`.
    pub direction: String,
    /// The catalogue key within the locale.
    pub catalogue_key: String,
    /// The optional page route the catalogue belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_route: Option<String>,
    /// An optional title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The key/value entries, key-sorted.
    pub entries: BTreeMap<String, String>,
    /// The required key set the catalogue is gated against, key-sorted.
    pub required_keys: Vec<String>,
    /// Whether every required key has an entry.
    pub complete: bool,
    /// `draft` or `published`.
    pub status: String,
    /// Number of entries.
    pub entry_count: i32,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

fn catalogue_out(
    record: store::i18n::I18nCatalogueRecord,
    entries: BTreeMap<String, String>,
) -> I18nCatalogOut {
    let locale = record.locale_code.clone();
    let rtl = is_rtl(&locale);
    let dir = direction(&locale);
    let required_keys = record
        .required_keys
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    I18nCatalogOut {
        id: record.id,
        locale,
        rtl,
        direction: dir.to_owned(),
        catalogue_key: record.catalogue_key,
        page_route: record.page_route,
        title: record.title,
        entries,
        required_keys,
        complete: record.complete,
        status: record.status,
        entry_count: record.entry_count,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// One supported locale and its tenant declaration state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct I18nLocaleOut {
    /// The locale code.
    pub code: String,
    /// The display name.
    pub name: String,
    /// Whether the locale is right-to-left (`ar`/`he`).
    pub rtl: bool,
    /// `ltr` or `rtl`.
    pub direction: String,
    /// Whether the tenant has declared this locale in `i18n_locale`.
    pub declared: bool,
    /// Whether a declared locale row is enabled (`false` when undeclared).
    pub enabled: bool,
}

/// `i18n.locale_list` output: the closed supported locale set.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct I18nLocaleListOut {
    /// The eight supported locales with their rtl flag and declaration state.
    pub locales: Vec<I18nLocaleOut>,
}

// ── inputs ──────────────────────────────────────────────────────────────────────────────

/// `i18n.catalog_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct I18nCatalogSetIn {
    /// The locale code: one of `ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`.
    pub locale: String,
    /// The catalogue key within the locale (e.g. `merqi/home` or `page:/`).
    pub catalogue_key: String,
    /// The optional page route the catalogue belongs to (`/` or `/about`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_route: Option<String>,
    /// An optional title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The key/value translation entries.
    pub entries: BTreeMap<String, String>,
    /// The required key set every key must be present for (key-complete gating).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_keys: Vec<String>,
    /// Publish the catalogue when true; a published catalogue must be key-complete.
    #[serde(default)]
    pub publish: bool,
}

/// `i18n.catalog_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct I18nCatalogGetIn {
    /// The locale code.
    pub locale: String,
    /// The catalogue key within the locale.
    pub catalogue_key: String,
}

/// `i18n.catalog_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct I18nCatalogListIn {
    /// Optional locale filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Optional page route filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_route: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

// ── actions ─────────────────────────────────────────────────────────────────────────────

/// Write or replace one locale's key/value catalogue, gated on key completeness.
///
/// Every key in the required set must have a non-empty entry; a missing key fails 422
/// `catalogue_incomplete` naming the missing keys before any row is written. The required set
/// is the caller's `required_keys`, or the stored requirement on an update when omitted, or
/// the entry keys for a new catalogue. `publish = true` requires a complete catalogue.
#[crate::action(
    name = "i18n.catalog_set",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn i18n_catalog_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: I18nCatalogSetIn,
) -> Result<HandlerOutput<I18nCatalogOut>, ActionError> {
    let action = "i18n.catalog_set";
    let locale = normalise_locale(&input.locale, "locale")?;
    let catalogue_key = normalise_catalogue_key(&input.catalogue_key)?;
    let page_route = normalise_route(input.page_route.as_deref())?;
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned);

    if input.entries.is_empty() {
        return Err(invalid(
            "entries",
            "required",
            "a locale catalogue needs at least one entry",
        ));
    }
    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    for (raw_key, raw_value) in &input.entries {
        let key = raw_key.trim();
        let value = raw_value.trim();
        if key.is_empty() {
            return Err(invalid(
                "entries",
                "required",
                "a catalogue entry key must not be empty",
            ));
        }
        if key.len() > 200 || key.chars().any(char::is_control) {
            return Err(invalid(
                "entries",
                "invalid_key",
                format!(
                    "catalogue entry key {key:?} must be at most 200 characters without control \
                     characters"
                ),
            ));
        }
        if value.is_empty() {
            return Err(invalid(
                "entries",
                "required",
                format!("catalogue entry {key:?} needs a non-empty value"),
            ));
        }
        entries.insert(key.to_owned(), value.to_owned());
    }

    let mut required_keys: Vec<String> = Vec::new();
    for (index, raw) in input.required_keys.iter().enumerate() {
        let key = raw.trim();
        if key.is_empty() {
            return Err(invalid(
                &format!("required_keys[{index}]"),
                "required",
                "a required key must not be empty",
            ));
        }
        if !required_keys.iter().any(|known| known == key) {
            required_keys.push(key.to_owned());
        }
    }
    required_keys.sort();

    let existing = store::i18n::get_catalogue_tx(&mut *tx, ctx.tenant, &locale, &catalogue_key)
        .await
        .map_err(|error| store_error(error, action))?;
    if required_keys.is_empty()
        && let Some(row) = existing.as_ref()
        && let Some(items) = row.required_keys.as_array()
    {
        for item in items {
            if let Some(key) = item.as_str() {
                let key = key.trim();
                if !key.is_empty() && !required_keys.iter().any(|known| known == key) {
                    required_keys.push(key.to_owned());
                }
            }
        }
        required_keys.sort();
    }
    if required_keys.is_empty() {
        required_keys = entries.keys().cloned().collect();
    }

    let missing: Vec<String> = required_keys
        .iter()
        .filter(|key| !entries.contains_key(key.as_str()))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Err(ActionError::new(
            422,
            "catalogue_incomplete",
            format!(
                "locale catalogue {catalogue_key:?} for {locale} is missing required keys: {}",
                missing.join(", ")
            ),
        ));
    }
    let complete = required_keys
        .iter()
        .all(|key| entries.contains_key(key.as_str()));
    if input.publish && !complete {
        return Err(ActionError::new(
            422,
            "catalogue_incomplete",
            format!(
                "locale catalogue {catalogue_key:?} for {locale} cannot be published while \
                 incomplete"
            ),
        ));
    }
    let status = if input.publish { "published" } else { "draft" };

    let rtl = is_rtl(&locale);
    let locale_direction = direction(&locale);
    store::i18n::upsert_locale_tx(
        &mut *tx,
        ctx.tenant,
        &store::i18n::NewI18nLocale {
            code: &locale,
            name: locale_name(&locale),
            direction: locale_direction,
            rtl,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;

    let entry_inputs: Vec<store::i18n::I18nCatalogueEntryInput<'_>> = entries
        .iter()
        .map(|(key, value)| store::i18n::I18nCatalogueEntryInput {
            key: key.as_str(),
            value: value.as_str(),
        })
        .collect();
    let required_value = serde_json::Value::Array(
        required_keys
            .iter()
            .cloned()
            .map(serde_json::Value::String)
            .collect(),
    );
    let record = store::i18n::upsert_catalogue_tx(
        &mut *tx,
        ctx.tenant,
        &store::i18n::NewI18nCatalogue {
            locale_code: &locale,
            catalogue_key: &catalogue_key,
            page_route: page_route.as_deref(),
            title: title.as_deref(),
            required_keys: &required_value,
            status,
            complete,
            entries: &entry_inputs,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(catalogue_out(record, entries)))
}

/// Read one locale catalogue back with its entries.
#[crate::action(
    name = "i18n.catalog_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn i18n_catalog_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: I18nCatalogGetIn,
) -> Result<HandlerOutput<I18nCatalogOut>, ActionError> {
    let action = "i18n.catalog_get";
    let locale = normalise_locale(&input.locale, "locale")?;
    let catalogue_key = normalise_catalogue_key(&input.catalogue_key)?;
    let record = store::i18n::get_catalogue_tx(&mut *tx, ctx.tenant, &locale, &catalogue_key)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such locale catalogue"))?;
    let rows = store::i18n::list_entries_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let entries = rows
        .into_iter()
        .map(|entry| (entry.key, entry.value))
        .collect();
    Ok(HandlerOutput::ok(catalogue_out(record, entries)))
}

/// One cursor page of locale catalogues, newest first.
#[crate::action(
    name = "i18n.catalog_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn i18n_catalog_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: I18nCatalogListIn,
) -> Result<Page<I18nCatalogOut>, ActionError> {
    let action = "i18n.catalog_list";
    let locale = match input.locale.as_deref() {
        Some(raw) => Some(normalise_locale(raw, "locale")?),
        None => None,
    };
    let page_route = normalise_route(input.page_route.as_deref())?;
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = page_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::i18n::list_catalogues_tx(
        &mut *tx,
        ctx.tenant,
        locale.as_deref(),
        page_route.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let entry_rows = store::i18n::list_entries_tx(&mut *tx, ctx.tenant, row.id)
            .await
            .map_err(|error| store_error(error, action))?;
        let entries = entry_rows
            .into_iter()
            .map(|entry| (entry.key, entry.value))
            .collect();
        items.push(catalogue_out(row, entries));
    }
    Ok(Page { items, next_cursor })
}

/// List the closed supported locale set with each locale's `rtl` flag and declaration state.
#[crate::action(
    name = "i18n.locale_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn i18n_locale_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<HandlerOutput<I18nLocaleListOut>, ActionError> {
    let action = "i18n.locale_list";
    let rows = store::i18n::list_locales_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    let by_code: BTreeMap<&str, &store::i18n::I18nLocaleRecord> =
        rows.iter().map(|row| (row.code.as_str(), row)).collect();
    let locales = SUPPORTED_LOCALES
        .iter()
        .map(|code| {
            let code = *code;
            let declared = by_code.get(code);
            I18nLocaleOut {
                code: code.to_owned(),
                name: declared
                    .map(|row| row.name.clone())
                    .unwrap_or_else(|| locale_name(code).to_owned()),
                rtl: is_rtl(code),
                direction: direction(code).to_owned(),
                declared: declared.is_some(),
                enabled: declared.map(|row| row.enabled).unwrap_or(false),
            }
        })
        .collect();
    Ok(HandlerOutput::ok(I18nLocaleListOut { locales }))
}
