//! The operator's selection for the paid tiers: which vendor, model and API token serve `large`
//! and `extra-large`.
//!
//! The YAML catalog is deployment config and stays the default. A row here replaces the entry
//! that owns one tier, without a deployment: the token is sealed with the same envelope as a
//! tenant's own provider key ([`crate::tenant_provider::Sealer`]), and the plaintext never
//! reaches SQL, an API response or a log line.
//!
//! Every replica polls the rows, so a selection saved on one is served by all of them within
//! [`POLL_INTERVAL`]; the replica that took the write applies it at once.

use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog::{Catalog, PlatformOverlay, Protocol, ProviderEntry, ReasoningDialect};
use crate::routing::{ReloadOutcome, RouterService};
use crate::tenant_provider::{
    Actor, ApiKeyChange, ProviderError, Sealer, fingerprint, parse_api_key, validate_base_url,
    validate_model, validate_protocol, validate_provider,
};
use crate::tiers::PaidTier;

/// How often a replica looks for a selection saved on another one.
pub const POLL_INTERVAL: Duration = Duration::from_secs(10);

/// Dearer than any published model; a larger number is a price typed in the wrong unit.
const MAX_PRICE_PER_1M: f64 = 10_000.0;

/// One refresh at a time per process: a poll that read the old rows must not apply them after a
/// write has applied the new ones.
static REFRESH: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// One applied selection, with its opened key.
#[derive(Clone, PartialEq)]
pub struct PlatformModel {
    pub tier: PaidTier,
    pub provider: String,
    pub protocol: Protocol,
    pub base_url: String,
    pub model: String,
    /// `None` uses the credential the catalog already holds for the same host.
    pub api_key: Option<String>,
    pub cost_input_per_1m: f64,
    pub cost_cached_input_per_1m: Option<f64>,
    pub cost_output_per_1m: f64,
    /// `false` when the stored token cannot be opened. The tier is then closed, not handed back
    /// to the vendor the operator replaced.
    pub usable: bool,
}

impl std::fmt::Debug for PlatformModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlatformModel")
            .field("tier", &self.tier)
            .field("provider", &self.provider)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &"<redacted>")
            .field("usable", &self.usable)
            .finish_non_exhaustive()
    }
}

impl PlatformModel {
    /// The provider name in the catalog, the ledger and the cost events.
    pub fn provider_name(&self) -> String {
        format!("{}-{}", self.provider, self.tier.model())
    }
}

/// One stored row; never serialised with its ciphertext.
#[derive(Clone, sqlx::FromRow)]
pub struct PlatformModelRow {
    pub tier: String,
    pub provider: String,
    pub protocol: String,
    pub base_url: String,
    pub model: String,
    api_key_ciphertext: Option<Vec<u8>>,
    api_key_key_id: Option<String>,
    pub api_key_fingerprint: Option<String>,
    pub cost_input_per_1m: f64,
    pub cost_cached_input_per_1m: Option<f64>,
    pub cost_output_per_1m: f64,
    pub version: i32,
    pub updated_at: DateTime<Utc>,
}

impl PlatformModelRow {
    /// The API representation: metadata, `has_key` and the fingerprint only.
    pub fn metadata_json(&self) -> Value {
        json!({
            "tier": self.tier,
            "source": "operator",
            "provider": self.provider,
            "protocol": self.protocol,
            "base_url": self.base_url,
            "model": self.model,
            "cost_input_per_1m": self.cost_input_per_1m,
            "cost_cached_input_per_1m": self.cost_cached_input_per_1m,
            "cost_output_per_1m": self.cost_output_per_1m,
            "has_key": self.api_key_ciphertext.is_some(),
            "fingerprint": self.api_key_fingerprint,
            "version": self.version,
            "updated_at": self.updated_at.to_rfc3339_opts(SecondsFormat::AutoSi, true),
        })
    }

    fn opened(
        &self,
        tier: PaidTier,
        sealer: Option<&Sealer>,
    ) -> Result<PlatformModel, ProviderError> {
        let api_key = match (&self.api_key_ciphertext, &self.api_key_key_id) {
            (Some(ciphertext), Some(key_id)) => {
                let sealer = sealer.ok_or(ProviderError::KeyUnavailable)?;
                let plaintext = sealer.open(key_salt(tier), ciphertext, key_id)?;
                Some(String::from_utf8(plaintext).map_err(|_| ProviderError::Undecryptable)?)
            }
            _ => None,
        };
        Ok(PlatformModel {
            api_key,
            usable: true,
            ..self.closed(tier)
        })
    }

    /// The selection without its token: it holds the tier and serves nothing.
    fn closed(&self, tier: PaidTier) -> PlatformModel {
        PlatformModel {
            tier,
            provider: self.provider.clone(),
            protocol: protocol_of(&self.protocol),
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            api_key: None,
            cost_input_per_1m: self.cost_input_per_1m,
            cost_cached_input_per_1m: self.cost_cached_input_per_1m,
            cost_output_per_1m: self.cost_output_per_1m,
            usable: false,
        }
    }
}

fn protocol_of(raw: &str) -> Protocol {
    if raw == "anthropic" {
        Protocol::Anthropic
    } else {
        Protocol::Openai
    }
}

/// The key-derivation salt for one tier. The envelope derives a key per tenant id; a platform row
/// has no tenant, so each tier has a fixed id of its own and one tier's ciphertext cannot be
/// opened as the other's.
fn key_salt(tier: PaidTier) -> Uuid {
    match tier {
        PaidTier::Large => Uuid::from_u128(0x706c_6174_666f_8d00_8000_0000_0000_0001),
        PaidTier::ExtraLarge => Uuid::from_u128(0x706c_6174_666f_8d00_8000_0000_0000_0002),
    }
}

/// Lay the selections over the YAML catalog: each one takes over its tier, and the entry that
/// owned the tier keeps only what else it serves. A paid entry left without any paid tier is
/// disabled, because nothing would reserve it for entitled callers any more.
pub fn overlay(base: &Catalog, models: &[PlatformModel]) -> Catalog {
    let mut catalog = base.clone();
    for model in models {
        let tier = model.tier.model();
        let name = model.provider_name();
        let entry = overlay_entry(base, model);
        catalog.providers.retain(|provider| provider.name != name);
        for provider in &mut catalog.providers {
            if provider.model_aliases.remove(tier).is_none() {
                continue;
            }
            let reserved = PaidTier::ALL
                .into_iter()
                .any(|tier| provider.model_aliases.contains_key(tier.model()));
            if provider.model_aliases.is_empty() || (provider.is_paid() && !reserved) {
                provider.enabled = false;
            }
        }
        catalog.providers.push(entry);
    }
    catalog
}

fn overlay_entry(base: &Catalog, model: &PlatformModel) -> ProviderEntry {
    let known = same_host_entry(base, &model.base_url);
    let host = host_of(&model.base_url).unwrap_or_default();
    let is_host = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    let (dialect, format_mode) = if is_host("deepseek.com") {
        (ReasoningDialect::Deepseek, Some("json_object".to_owned()))
    } else if is_host("openai.com") {
        (ReasoningDialect::Openai, None)
    } else {
        (ReasoningDialect::None, None)
    };
    ProviderEntry {
        name: model.provider_name(),
        enabled: model.usable,
        customer_eligible: false,
        ground_truth: false,
        protocol: model.protocol,
        endpoint: Some(model.base_url.clone()),
        model: model.model.clone(),
        models: Vec::new(),
        api_key_env: if model.api_key.is_none() {
            known.and_then(|entry| entry.api_key_env.clone())
        } else {
            None
        },
        upstream_auth_env: None,
        timeout: known.map_or(600.0, |entry| entry.timeout),
        max_concurrent: known.and_then(|entry| entry.max_concurrent),
        cost_input_per_1m: model.cost_input_per_1m,
        cost_cached_input_per_1m: model.cost_cached_input_per_1m,
        cost_output_per_1m: model.cost_output_per_1m,
        response_format_mode: format_mode,
        failover_on_validation_failure: false,
        force_chat_template_kwargs: false,
        reasoning_dialect: dialect,
        min_completion_tokens: None,
        model_aliases: [(model.tier.model().to_owned(), model.model.clone())].into(),
        capabilities: None,
        overlay: Some(PlatformOverlay {
            api_key: model.api_key.clone(),
        }),
    }
}

/// The enabled catalog entry that already holds a credential for this URL's origin.
fn same_host_entry<'a>(base: &'a Catalog, base_url: &str) -> Option<&'a ProviderEntry> {
    let origin = origin_of(base_url)?;
    base.enabled().find(|entry| {
        entry.api_key_env.is_some()
            && entry.endpoint.as_deref().and_then(origin_of).as_ref() == Some(&origin)
    })
}

fn origin_of(url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url.trim()).ok()?;
    Some(url.origin().ascii_serialization())
}

fn host_of(url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url.trim()).ok()?;
    url.host_str().map(str::to_ascii_lowercase)
}

/// What one PUT asks for. It is the whole selection, so a new model can never keep the price of
/// the one it replaces; only the token may be left out.
#[derive(Clone)]
pub struct PlatformModelInput {
    provider: String,
    protocol: String,
    base_url: String,
    model: String,
    cost_input_per_1m: f64,
    cost_cached_input_per_1m: Option<f64>,
    cost_output_per_1m: f64,
    api_key: ApiKeyChange,
}

/// Parse and validate a PUT body. Messages name the field and never repeat the submitted value of
/// the token.
pub fn parse_input(body: &Value, url_allowlist: &[String]) -> Result<PlatformModelInput, String> {
    let object = body
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_owned())?;
    const FIELDS: [&str; 8] = [
        "provider",
        "protocol",
        "base_url",
        "model",
        "cost_input_per_1m",
        "cost_cached_input_per_1m",
        "cost_output_per_1m",
        "api_key",
    ];
    if object.keys().any(|key| !FIELDS.contains(&key.as_str())) {
        return Err(format!(
            "unknown field; the accepted fields are {}",
            FIELDS.join(", ")
        ));
    }
    let text = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{key} is required and must be a string"))
    };
    let price = |key: &str| match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_f64()
            .filter(|price| (0.0..=MAX_PRICE_PER_1M).contains(price))
            .map(Some)
            .ok_or_else(|| {
                format!("{key} must be a price in USD per million tokens, 0 to {MAX_PRICE_PER_1M}")
            }),
    };
    let required = |key: &str| price(key)?.ok_or_else(|| format!("{key} is required"));

    let provider = validate_provider(text("provider")?)?;
    if !provider
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err("provider may contain only letters, digits and '-'".to_owned());
    }
    let cost_input_per_1m = required("cost_input_per_1m")?;
    let cost_cached_input_per_1m = price("cost_cached_input_per_1m")?;
    if cost_cached_input_per_1m.is_some_and(|cached| cached > cost_input_per_1m) {
        return Err("cost_cached_input_per_1m must not exceed cost_input_per_1m".to_owned());
    }
    let api_key = match parse_api_key(body)? {
        ApiKeyChange::Set(key) => {
            let key = key.trim().to_owned();
            if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
                return Err("api_key must be printable text without spaces".to_owned());
            }
            ApiKeyChange::Set(key)
        }
        other => other,
    };
    Ok(PlatformModelInput {
        provider,
        protocol: validate_protocol(text("protocol")?)?,
        base_url: validate_base_url(text("base_url")?, url_allowlist)?,
        model: validate_model(text("model")?)?,
        cost_input_per_1m,
        cost_cached_input_per_1m,
        cost_output_per_1m: required("cost_output_per_1m")?,
        api_key,
    })
}

/// Every stored selection.
pub async fn list(pool: &PgPool) -> Result<Vec<PlatformModelRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT tier, provider, protocol, base_url, model, api_key_ciphertext, api_key_key_id, \
         api_key_fingerprint, cost_input_per_1m, cost_cached_input_per_1m, cost_output_per_1m, \
         version, updated_at FROM platform_model ORDER BY tier",
    )
    .fetch_all(pool)
    .await
}

/// Store the selection for one tier and record who did it.
pub async fn upsert(
    pool: &PgPool,
    sealer: Option<&Sealer>,
    base: &Catalog,
    tier: PaidTier,
    input: &PlatformModelInput,
    actor: &Actor,
) -> Result<PlatformModelRow, ProviderError> {
    let mut tx = pool.begin().await?;
    let existing: Option<PlatformModelRow> = sqlx::query_as(
        "SELECT tier, provider, protocol, base_url, model, api_key_ciphertext, api_key_key_id, \
         api_key_fingerprint, cost_input_per_1m, cost_cached_input_per_1m, cost_output_per_1m, \
         version, updated_at FROM platform_model WHERE tier = $1 FOR UPDATE",
    )
    .bind(tier.model())
    .fetch_optional(&mut *tx)
    .await?;

    // A stored token belongs to the host it was entered for. It is never carried to another one.
    let kept = existing.as_ref().filter(|row| {
        input.api_key == ApiKeyChange::Keep
            && row.api_key_ciphertext.is_some()
            && origin_of(&row.base_url) == origin_of(&input.base_url)
    });
    let (ciphertext, key_id, key_fingerprint) = match (&input.api_key, kept) {
        (ApiKeyChange::Set(key), _) => {
            let sealer = sealer.ok_or(ProviderError::KeyUnavailable)?;
            let (ciphertext, key_id) = sealer.seal(key_salt(tier), key.as_bytes())?;
            (Some(ciphertext), Some(key_id), Some(fingerprint(key)))
        }
        (_, Some(row)) => (
            row.api_key_ciphertext.clone(),
            row.api_key_key_id.clone(),
            row.api_key_fingerprint.clone(),
        ),
        (_, None) => {
            if same_host_entry(base, &input.base_url).is_none() {
                return Err(ProviderError::Invalid(
                    "api_key is required: no token is held for this base_url host".to_owned(),
                ));
            }
            (None, None, None)
        }
    };
    let candidate = PlatformModel {
        tier,
        provider: input.provider.clone(),
        protocol: protocol_of(&input.protocol),
        base_url: input.base_url.clone(),
        model: input.model.clone(),
        api_key: None,
        cost_input_per_1m: input.cost_input_per_1m,
        cost_cached_input_per_1m: input.cost_cached_input_per_1m,
        cost_output_per_1m: input.cost_output_per_1m,
        usable: true,
    };
    overlay(base, &[candidate])
        .validate()
        .map_err(|error| ProviderError::Invalid(error.to_string()))?;

    let row: PlatformModelRow = sqlx::query_as(
        "INSERT INTO platform_model \
         (tier, provider, protocol, base_url, model, api_key_ciphertext, api_key_key_id, \
          api_key_fingerprint, cost_input_per_1m, cost_cached_input_per_1m, cost_output_per_1m) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
         ON CONFLICT (tier) DO UPDATE SET provider = EXCLUDED.provider, \
          protocol = EXCLUDED.protocol, base_url = EXCLUDED.base_url, model = EXCLUDED.model, \
          api_key_ciphertext = EXCLUDED.api_key_ciphertext, \
          api_key_key_id = EXCLUDED.api_key_key_id, \
          api_key_fingerprint = EXCLUDED.api_key_fingerprint, \
          cost_input_per_1m = EXCLUDED.cost_input_per_1m, \
          cost_cached_input_per_1m = EXCLUDED.cost_cached_input_per_1m, \
          cost_output_per_1m = EXCLUDED.cost_output_per_1m, \
          version = platform_model.version + 1, updated_at = now() \
         RETURNING tier, provider, protocol, base_url, model, api_key_ciphertext, \
          api_key_key_id, api_key_fingerprint, cost_input_per_1m, cost_cached_input_per_1m, \
          cost_output_per_1m, version, updated_at",
    )
    .bind(tier.model())
    .bind(&input.provider)
    .bind(&input.protocol)
    .bind(&input.base_url)
    .bind(&input.model)
    .bind(&ciphertext)
    .bind(&key_id)
    .bind(&key_fingerprint)
    .bind(input.cost_input_per_1m)
    .bind(input.cost_cached_input_per_1m)
    .bind(input.cost_output_per_1m)
    .fetch_one(&mut *tx)
    .await?;
    let action = if existing.is_some() {
        "update"
    } else {
        "create"
    };
    audit(&mut *tx, tier, action, actor, row.metadata_json()).await?;
    tx.commit().await?;
    Ok(row)
}

/// Remove the selection for one tier, so the YAML catalog serves it again. `false` when there was
/// none.
pub async fn delete(pool: &PgPool, tier: PaidTier, actor: &Actor) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let deleted = sqlx::query("DELETE FROM platform_model WHERE tier = $1")
        .bind(tier.model())
        .execute(&mut *tx)
        .await?
        .rows_affected()
        > 0;
    if deleted {
        audit(&mut *tx, tier, "delete", actor, json!({})).await?;
    }
    tx.commit().await?;
    Ok(deleted)
}

/// Record one act on a selection. `detail` is metadata only, never the token.
pub async fn audit(
    executor: impl sqlx::PgExecutor<'_>,
    tier: PaidTier,
    action: &str,
    actor: &Actor,
    detail: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO platform_model_audit (tier, action, actor_kind, actor_ref_hash, detail) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(tier.model())
    .bind(action)
    .bind(&actor.kind)
    .bind(&actor.ref_hash)
    .bind(detail)
    .execute(executor)
    .await
    .map(|_| ())
}

/// Read the stored selections and apply them to the router.
///
/// A token that cannot be opened keeps the selection already serving that tier, and closes the
/// tier when none is (a fresh pod): silently falling back to the YAML entry would move traffic to
/// a vendor the operator had replaced.
pub async fn refresh(
    router: &RouterService,
    pool: &PgPool,
    sealer: Option<&Sealer>,
) -> Result<ReloadOutcome, sqlx::Error> {
    let _guard = REFRESH.lock().await;
    let rows = list(pool).await?;
    let serving = router.platform_models();
    let mut models = Vec::with_capacity(rows.len());
    for row in &rows {
        let Some(tier) = PaidTier::from_model(&row.tier) else {
            tracing::error!(tier = %row.tier, "platform model selection names an unknown tier");
            continue;
        };
        match row.opened(tier, sealer) {
            Ok(model) => models.push(model),
            Err(error) => {
                tracing::error!(%error, tier = %row.tier, "platform model selection not applied");
                models.push(
                    serving
                        .iter()
                        .find(|model| model.tier == tier)
                        .cloned()
                        .unwrap_or_else(|| row.closed(tier)),
                );
            }
        }
    }
    Ok(router.apply_platform_models(models))
}

/// Keep this replica's selections equal to the stored ones.
pub fn spawn_poller(router: RouterService, pool: PgPool, sealer: Option<Sealer>) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(POLL_INTERVAL).await;
            if let Err(error) = refresh(&router, &pool, sealer.as_ref()).await {
                tracing::warn!(%error, "platform model poll failed; keeping the active selections");
            }
        }
    });
}

/// What serves a tier when no selection is stored: the YAML catalog's own entry.
pub fn catalog_json(base: &Catalog, tier: PaidTier) -> Value {
    let entry = base
        .alias_owner(tier.model())
        .and_then(|owner| base.provider(owner));
    json!({
        "tier": tier.model(),
        "source": if entry.is_some() { "catalog" } else { "none" },
        "provider": entry.map(|entry| entry.name.as_str()),
        "protocol": entry.map(|entry| match entry.protocol {
            Protocol::Openai => "openai",
            Protocol::Anthropic => "anthropic",
        }),
        "base_url": entry.and_then(|entry| entry.endpoint.as_deref()),
        "model": entry.map(|entry| {
            entry.model_aliases.get(tier.model()).unwrap_or(&entry.model).as_str()
        }),
        "cost_input_per_1m": entry.map(|entry| entry.cost_input_per_1m),
        "cost_cached_input_per_1m": entry.and_then(|entry| entry.cost_cached_input_per_1m),
        "cost_output_per_1m": entry.map(|entry| entry.cost_output_per_1m),
        "has_key": entry
            .and_then(|entry| entry.api_key_env.as_deref())
            .is_some_and(|name| std::env::var(name).is_ok_and(|value| !value.is_empty())),
        "fingerprint": Value::Null,
        "version": 0,
        "updated_at": Value::Null,
    })
}
