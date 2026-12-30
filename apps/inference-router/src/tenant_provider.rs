//! Tenant BYO LLM providers: sealed credentials, strict validation, and the runtime store.
//!
//! The envelope is the conveyor secret-store shape, tenant-bound:
//!
//! ```text
//! KEK   = base64(INFERENCE_ROUTER_SECRET_KEK)                 32 bytes, pod env only
//! kek_t = HKDF-SHA256(ikm = KEK_N, salt = tenant_id,
//!                     info = "inference-router-provider-secret-v<N>")
//! ct    = XChaCha20-Poly1305(kek_t, nonce, plaintext)         nonce(24) || ciphertext || tag(16)
//! ```
//!
//! A key generation is a `kek:v<N>` key id plus its 32-byte KEK. Generation 1 uses the original
//! HKDF `info` (`inference-router-provider-secret-v1`), so existing `kek:v1` rows stay readable;
//! every generation has its own `info` (`inference-router-provider-secret-v<N>`). A [`Sealer`]
//! holds the current generation (used for sealing) and an optional previous generation (accepted
//! for opening while rows are lazily re-wrapped). A malformed key id is
//! [`ProviderError::MalformedKeyId`]; a well-formed generation this sealer does not hold is
//! [`ProviderError::UnknownKeyId`].
//!
//! The plaintext key never reaches SQL or an API response: responses expose metadata, `has_key`
//! and `fingerprint` only. A row's ciphertext opened under another tenant's key fails the AEAD
//! tag, so a cross-tenant read cannot decrypt it even if a query were wrong.
//!
//! `params` carries non-secret knobs; secret-shaped keys are refused there so a tenant cannot
//! accidentally store a credential outside the sealed columns.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use chacha20poly1305::aead::{Aead, KeyInit, OsRng};
use chacha20poly1305::{AeadCore, XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Utc};
use hkdf::Hkdf;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::provider::{self, Provider};

/// The original key generation id, also the default for `INFERENCE_ROUTER_SECRET_KEK_ID`.
pub const KEY_ID: &str = "kek:v1";
/// XChaCha20 nonce length.
pub const NONCE_LEN: usize = 24;
/// Poly1305 tag length.
pub const TAG_LEN: usize = 16;
/// Default per-request timeout for a BYO provider.
const DEFAULT_BYO_TIMEOUT: Duration = Duration::from_secs(600);

/// Parse a `kek:v<N>` key id into its generation number (`N >= 1`). Leading zeroes and any
/// other spelling are malformed.
pub fn key_generation(key_id: &str) -> Result<u32, ProviderError> {
    let malformed = || ProviderError::MalformedKeyId(key_id.to_owned());
    let Some(rest) = key_id.strip_prefix("kek:v") else {
        return Err(malformed());
    };
    if rest.is_empty() || !rest.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(malformed());
    }
    let generation = rest.parse::<u32>().map_err(|_| malformed())?;
    if generation < 1 {
        return Err(malformed());
    }
    let canonical = format!("kek:v{generation}");
    if key_id != canonical.as_str() {
        return Err(malformed());
    }
    Ok(generation)
}

/// The HKDF `info` for a key generation. Generation 1 keeps the original string so existing
/// `kek:v1` ciphertext stays readable; every generation gets its own domain separation.
fn hkdf_info(generation: u32) -> Vec<u8> {
    format!("inference-router-provider-secret-v{generation}").into_bytes()
}

/// Why a seal, an open or a provider row failed.
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("the provider secret key is not configured (INFERENCE_ROUTER_SECRET_KEK)")]
    KeyUnavailable,
    #[error("the stored provider key cannot be opened")]
    Undecryptable,
    #[error("provider key id {0:?} is malformed (expected kek:v<N>)")]
    MalformedKeyId(String),
    #[error("provider key generation {0:?} is not available")]
    UnknownKeyId(String),
    #[error("invalid provider definition: {0}")]
    Invalid(String),
    #[error("provider {0:?} does not exist in this tenant")]
    NotFound(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone)]
struct KeyGeneration {
    key_id: String,
    generation: u32,
    kek: [u8; 32],
}

/// The current KEK generation plus an optional previous generation for rotation. Sealing always
/// uses the current generation; opening accepts either by key id.
#[derive(Clone)]
pub struct Sealer {
    current: KeyGeneration,
    previous: Option<KeyGeneration>,
}

impl std::fmt::Debug for Sealer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sealer { kek: <redacted> }")
    }
}

fn decode_kek(encoded: &str) -> Result<[u8; 32], ProviderError> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|_| ProviderError::KeyUnavailable)?;
    bytes.try_into().map_err(|_| ProviderError::KeyUnavailable)
}

impl Sealer {
    /// A single-generation `kek:v1` sealer (the pre-rotation behaviour).
    pub fn from_base64(encoded: &str) -> Result<Self, ProviderError> {
        Self::from_base64_generations(KEY_ID, encoded, None)
    }

    /// Build a sealer from base64 current/previous KEKs, validating both key ids.
    pub fn from_base64_generations(
        current_id: &str,
        current_encoded: &str,
        previous: Option<(&str, &str)>,
    ) -> Result<Self, ProviderError> {
        let current = decode_kek(current_encoded)?;
        let previous = match previous {
            Some((key_id, encoded)) => Some((key_id.to_owned(), decode_kek(encoded)?)),
            None => None,
        };
        Self::from_key_material(
            current_id,
            current,
            previous
                .as_ref()
                .map(|(key_id, kek)| (key_id.as_str(), *kek)),
        )
    }

    /// A single-generation `kek:v1` sealer from raw bytes.
    pub fn from_bytes(kek: [u8; 32]) -> Self {
        Self::from_key_material(KEY_ID, kek, None).expect("kek:v1 is a valid key id")
    }

    /// Build a sealer from raw KEK bytes for the current and optional previous generation.
    pub fn from_key_material(
        current_id: &str,
        current: [u8; 32],
        previous: Option<(&str, [u8; 32])>,
    ) -> Result<Self, ProviderError> {
        let generation = key_generation(current_id)?;
        let current = KeyGeneration {
            key_id: current_id.to_owned(),
            generation,
            kek: current,
        };
        let previous = match previous {
            Some((key_id, kek)) => {
                let generation = key_generation(key_id)?;
                if key_id == current.key_id {
                    return Err(ProviderError::Invalid(format!(
                        "duplicate provider key id {key_id:?}"
                    )));
                }
                Some(KeyGeneration {
                    key_id: key_id.to_owned(),
                    generation,
                    kek,
                })
            }
            None => None,
        };
        Ok(Self { current, previous })
    }

    /// Build the sealer from the configured current/previous KEK generations, or `None` when no
    /// KEK is configured. Key ids were already validated by the config parser.
    pub fn from_config(config: &crate::config::Config) -> Result<Option<Self>, ProviderError> {
        let Some(current) = config.secret_kek.as_ref() else {
            return Ok(None);
        };
        let previous = config
            .secret_kek_previous
            .as_ref()
            .zip(config.secret_kek_previous_id.as_deref());
        Ok(Some(Self::from_base64_generations(
            &config.secret_kek_id,
            current.expose(),
            previous.map(|(kek, key_id)| (key_id, kek.expose())),
        )?))
    }

    /// The key id new ciphertext is sealed under.
    pub fn current_key_id(&self) -> &str {
        &self.current.key_id
    }

    /// Whether a key id names the previous generation held for rotation.
    pub fn is_previous_key_id(&self, key_id: &str) -> bool {
        self.previous
            .as_ref()
            .is_some_and(|generation| generation.key_id == key_id)
    }

    fn key_for_id(&self, key_id: &str) -> Result<&KeyGeneration, ProviderError> {
        key_generation(key_id)?;
        if self.current.key_id == key_id {
            return Ok(&self.current);
        }
        if let Some(previous) = &self.previous
            && previous.key_id == key_id
        {
            return Ok(previous);
        }
        Err(ProviderError::UnknownKeyId(key_id.to_owned()))
    }

    fn tenant_key(&self, generation: &KeyGeneration, tenant: Uuid) -> [u8; 32] {
        let hkdf = Hkdf::<sha2::Sha256>::new(Some(tenant.as_bytes()), &generation.kek);
        let mut okm = [0u8; 32];
        hkdf.expand(&hkdf_info(generation.generation), &mut okm)
            .expect("32 bytes is a valid HKDF-SHA256 output length");
        okm
    }

    pub fn seal(&self, tenant: Uuid, plaintext: &[u8]) -> Result<(Vec<u8>, String), ProviderError> {
        let cipher = XChaCha20Poly1305::new((&self.tenant_key(&self.current, tenant)).into());
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let sealed = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|_| ProviderError::Undecryptable)?;
        let mut out = Vec::with_capacity(NONCE_LEN + sealed.len());
        out.extend_from_slice(&nonce[..]);
        out.extend_from_slice(&sealed);
        Ok((out, self.current.key_id.clone()))
    }

    pub fn open(
        &self,
        tenant: Uuid,
        ciphertext: &[u8],
        key_id: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        let generation = self.key_for_id(key_id)?;
        if ciphertext.len() < NONCE_LEN + TAG_LEN {
            return Err(ProviderError::Undecryptable);
        }
        let (nonce, body) = ciphertext.split_at(NONCE_LEN);
        let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| ProviderError::Undecryptable)?;
        let cipher = XChaCha20Poly1305::new((&self.tenant_key(generation, tenant)).into());
        cipher
            .decrypt(&XNonce::from(nonce), body)
            .map_err(|_| ProviderError::Undecryptable)
    }
}

pub fn fingerprint(key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// One tenant provider row (internal shape; never serialised with the ciphertext).
#[derive(Debug, Clone)]
pub struct TenantProviderRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub service_kind: String,
    pub name: String,
    pub provider: String,
    pub protocol: String,
    pub base_url: String,
    pub default_model: String,
    pub models: Vec<String>,
    pub params: Value,
    pub api_key_ciphertext: Option<Vec<u8>>,
    pub api_key_key_id: Option<String>,
    pub api_key_fingerprint: Option<String>,
    pub enabled: bool,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TenantProviderRow {
    pub fn has_key(&self) -> bool {
        self.api_key_ciphertext.is_some()
    }

    /// Every model this credential may serve: the explicit list when present, else the default.
    pub fn allowed_models(&self) -> Vec<String> {
        if self.models.is_empty() {
            vec![self.default_model.clone()]
        } else {
            let mut out = self.models.clone();
            if !out.contains(&self.default_model) {
                out.push(self.default_model.clone());
            }
            out
        }
    }

    /// The API representation: metadata + `has_key` + fingerprint only.
    pub fn metadata_json(&self) -> Value {
        json!({
            "id": self.id,
            "tenant_id": self.tenant_id,
            "service_kind": self.service_kind,
            "name": self.name,
            "provider": self.provider,
            "protocol": self.protocol,
            "base_url": self.base_url,
            "default_model": self.default_model,
            "models": self.models,
            "params": self.params,
            "enabled": self.enabled,
            "version": self.version,
            "has_key": self.has_key(),
            "fingerprint": self.api_key_fingerprint,
            "created_at": self.created_at.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true),
            "updated_at": self.updated_at.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true),
        })
    }
}

const COLUMNS: &str = "id, tenant_id, service_kind, name, provider, protocol, base_url, \
    default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
    enabled, version, created_at, updated_at";

#[derive(sqlx::FromRow)]
struct RowDb {
    id: Uuid,
    tenant_id: Uuid,
    service_kind: String,
    name: String,
    provider: String,
    protocol: String,
    base_url: String,
    default_model: String,
    models: Value,
    params: Value,
    api_key_ciphertext: Option<Vec<u8>>,
    api_key_key_id: Option<String>,
    api_key_fingerprint: Option<String>,
    enabled: bool,
    version: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

fn row_from_tuple(row: RowDb) -> TenantProviderRow {
    let models = row
        .models
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    TenantProviderRow {
        id: row.id,
        tenant_id: row.tenant_id,
        service_kind: row.service_kind,
        name: row.name,
        provider: row.provider,
        protocol: row.protocol,
        base_url: row.base_url,
        default_model: row.default_model,
        models,
        params: row.params,
        api_key_ciphertext: row.api_key_ciphertext,
        api_key_key_id: row.api_key_key_id,
        api_key_fingerprint: row.api_key_fingerprint,
        enabled: row.enabled,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn select_sql(where_clause: &str) -> String {
    format!("SELECT {COLUMNS} FROM tenant_provider WHERE {where_clause}")
}

/// Load one row owned by `tenant`. A row of another tenant is simply absent.
pub async fn load_row(
    pool: &PgPool,
    tenant: Uuid,
    id: Uuid,
) -> Result<Option<TenantProviderRow>, sqlx::Error> {
    let row: Option<RowDb> = sqlx::query_as(
        "SELECT id, tenant_id, service_kind, name, provider, protocol, base_url, \
         default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
         enabled, version, created_at, updated_at FROM tenant_provider \
         WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant)
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(row_from_tuple))
}

pub async fn load_by_name(
    pool: &PgPool,
    tenant: Uuid,
    name: &str,
) -> Result<Option<TenantProviderRow>, sqlx::Error> {
    let row: Option<RowDb> = sqlx::query_as(
        "SELECT id, tenant_id, service_kind, name, provider, protocol, base_url, \
         default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
         enabled, version, created_at, updated_at FROM tenant_provider \
         WHERE tenant_id = $1 AND name = $2",
    )
    .bind(tenant)
    .bind(name)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(row_from_tuple))
}

pub async fn list_rows(pool: &PgPool, tenant: Uuid) -> Result<Vec<TenantProviderRow>, sqlx::Error> {
    let rows: Vec<RowDb> = sqlx::query_as(
        "SELECT id, tenant_id, service_kind, name, provider, protocol, base_url, \
         default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
         enabled, version, created_at, updated_at FROM tenant_provider \
         WHERE tenant_id = $1 ORDER BY name",
    )
    .bind(tenant)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(row_from_tuple).collect())
}

/// Distinct enabled providers/models registered in the database (for `/api/admin/catalog`).
pub async fn catalog_summary(pool: &PgPool) -> Result<Vec<(String, Vec<String>)>, sqlx::Error> {
    catalog_summary_for(pool, None).await
}

/// The catalog summary, narrowed to one tenant when `tenant` is `Some` (a `tenant_admin` may
/// only see its own registrations).
pub async fn catalog_summary_for(
    pool: &PgPool,
    tenant: Option<Uuid>,
) -> Result<Vec<(String, Vec<String>)>, sqlx::Error> {
    let rows: Vec<(String, String, Value)> = match tenant {
        Some(tenant) => {
            sqlx::query_as(
                "SELECT provider, default_model, models FROM tenant_provider \
                 WHERE enabled = true AND service_kind = 'llm' AND tenant_id = $1 \
                 ORDER BY provider, default_model",
            )
            .bind(tenant)
            .fetch_all(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                "SELECT provider, default_model, models FROM tenant_provider \
                 WHERE enabled = true AND service_kind = 'llm' ORDER BY provider, default_model",
            )
            .fetch_all(pool)
            .await?
        }
    };
    let mut by_provider: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for (provider, default_model, models) in rows {
        let entry = by_provider.entry(provider).or_default();
        entry.insert(default_model);
        if let Some(items) = models.as_array() {
            for item in items {
                if let Some(model) = item.as_str() {
                    entry.insert(model.to_owned());
                }
            }
        }
    }
    Ok(by_provider
        .into_iter()
        .map(|(provider, models)| (provider, models.into_iter().collect()))
        .collect())
}

/// What a PUT does to the stored API key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiKeyChange {
    Keep,
    Clear,
    Set(String),
}

/// The fields a PUT may set. `None` keeps the existing value on update and is required on create.
#[derive(Debug, Clone, Default)]
pub struct ProviderInput {
    pub provider: Option<String>,
    pub protocol: Option<String>,
    pub base_url: Option<String>,
    pub default_model: Option<String>,
    pub models: Option<Vec<String>>,
    pub params: Option<Value>,
    pub enabled: Option<bool>,
    pub api_key: Option<ApiKeyChange>,
}

/// Parse `api_key` with the tri-state rule: absent = keep, `""`/null = clear, non-empty = replace.
pub fn parse_api_key(body: &Value) -> Result<ApiKeyChange, String> {
    let object = body
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_owned())?;
    match object.get("api_key") {
        None => Ok(ApiKeyChange::Keep),
        Some(Value::Null) => Ok(ApiKeyChange::Clear),
        Some(Value::String(value)) if value.is_empty() => Ok(ApiKeyChange::Clear),
        Some(Value::String(value)) => {
            if value.chars().count() > 4096 {
                Err("api_key is too long".to_owned())
            } else {
                Ok(ApiKeyChange::Set(value.clone()))
            }
        }
        Some(_) => Err("api_key must be a string or null".to_owned()),
    }
}

fn parse_string_field(
    object: &serde_json::Map<String, Value>,
    key: &str,
) -> Result<Option<String>, String> {
    match object.get(key) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(Value::Null) => Ok(None),
        Some(_) => Err(format!("{key} must be a string")),
    }
}

pub fn parse_body(body: &Value) -> Result<ProviderInput, String> {
    let object = body
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_owned())?;
    let models = match object.get("models") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let Some(model) = item.as_str() else {
                    return Err("models must be an array of strings".to_owned());
                };
                out.push(model.to_owned());
            }
            Some(out)
        }
        Some(_) => return Err("models must be an array of strings".to_owned()),
    };
    let params = match object.get("params") {
        None | Some(Value::Null) => None,
        Some(value @ Value::Object(_)) => Some(value.clone()),
        Some(_) => return Err("params must be a JSON object".to_owned()),
    };
    let enabled = match object.get("enabled") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(value)) => Some(*value),
        Some(_) => return Err("enabled must be a boolean".to_owned()),
    };
    Ok(ProviderInput {
        provider: parse_string_field(object, "provider")?,
        protocol: parse_string_field(object, "protocol")?,
        base_url: parse_string_field(object, "base_url")?,
        default_model: parse_string_field(object, "default_model")?,
        models,
        params,
        enabled,
        api_key: Some(parse_api_key(body)?),
    })
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.chars().count() > 64 {
        return Err("provider name must be 1..=64 characters".to_owned());
    }
    let mut chars = name.chars();
    let first = chars.next().expect("non-empty");
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err("provider name must start with a lowercase letter or digit".to_owned());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
    {
        return Err(
            "provider name may contain only lowercase letters, digits, '-', '_' and '.'".to_owned(),
        );
    }
    Ok(())
}

pub(crate) fn validate_provider(provider: &str) -> Result<String, String> {
    let trimmed = provider.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.chars().count() > 64 {
        return Err("provider must be 1..=64 characters".to_owned());
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("provider may contain only letters, digits, '-', '_' and '.'".to_owned());
    }
    Ok(trimmed)
}

pub(crate) fn validate_protocol(protocol: &str) -> Result<String, String> {
    match protocol.trim().to_ascii_lowercase().as_str() {
        "openai" => Ok("openai".to_owned()),
        "anthropic" => Ok("anthropic".to_owned()),
        other => Err(format!(
            "protocol must be 'openai' or 'anthropic', got {other:?}"
        )),
    }
}

pub(crate) fn validate_model(model: &str) -> Result<String, String> {
    let trimmed = model.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 200 {
        return Err("model must be 1..=200 characters".to_owned());
    }
    Ok(trimmed.to_owned())
}

fn params_carry_secret(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, value)| {
            // Normalise hyphens and underscore/case variants so header names like
            // `X-Api-Key`, `Apikey`, `Bearer`, `Credential` and `Auth` match too.
            let lower = key.trim().to_ascii_lowercase().replace('-', "_");
            lower == "key"
                || lower.ends_with("_key")
                || lower.contains("api_key")
                || lower.contains("apikey")
                || lower.contains("bearer")
                || lower.contains("credential")
                || lower == "auth"
                || lower.ends_with("_auth")
                || lower.starts_with("auth_")
                || lower.contains("secret")
                || lower.ends_with("_token")
                || lower == "token"
                || lower.contains("password")
                || lower.contains("authorization")
                || params_carry_secret(value)
        }),
        Value::Array(items) => items.iter().any(params_carry_secret),
        _ => false,
    }
}

fn host_allowlisted(host: &str, port: Option<u16>, origin: &str, allowlist: &[String]) -> bool {
    allowlist.iter().any(|entry| {
        let entry = entry.trim().trim_end_matches('/');
        if entry.is_empty() {
            return false;
        }
        let host_port = match port {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        };
        entry.eq_ignore_ascii_case(origin)
            || entry.eq_ignore_ascii_case(host)
            || entry.eq_ignore_ascii_case(&host_port)
    })
}

/// Validate a BYO base URL. https is required; loopback/private/link-local/metadata hosts are
/// always refused. An explicit allowlist entry may relax https for that host, never the host
/// blocks.
pub fn validate_base_url(raw: &str, allowlist: &[String]) -> Result<String, String> {
    let url =
        reqwest::Url::parse(raw.trim()).map_err(|_| "base_url is not a valid URL".to_owned())?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("base_url must not carry credentials".to_owned());
    }
    if url.fragment().is_some() {
        return Err("base_url must not carry a fragment".to_owned());
    }
    let Some(host) = url.host_str() else {
        return Err("base_url must have a host".to_owned());
    };
    let host_lower = host
        .trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host_lower.is_empty() {
        return Err("base_url must have a host".to_owned());
    }
    let internal_suffix = concat!(".", "internal");
    if let Ok(ip) = host_lower.parse::<std::net::IpAddr>() {
        if provider::is_blocked_ip(ip) {
            return Err(
                "base_url host is a loopback, private, link-local or metadata address".to_owned(),
            );
        }
    } else if !host_lower.contains('.') {
        return Err("base_url host must be a fully qualified domain name".to_owned());
    } else if host_lower == "localhost"
        || host_lower.ends_with(".localhost")
        || host_lower == "metadata"
        || host_lower == "metadata.google\x2einternal"
        || host_lower == "instance-data"
        || host_lower.ends_with(".local")
        || host_lower.ends_with(internal_suffix)
    {
        return Err(
            "base_url host is a loopback, private, link-local or metadata address".to_owned(),
        );
    }
    let origin = format!(
        "{}://{}{}",
        url.scheme(),
        host_lower,
        url.port().map(|p| format!(":{p}")).unwrap_or_default()
    );
    let allowlisted = host_allowlisted(&host_lower, url.port(), &origin, allowlist);
    match url.scheme() {
        "https" => {}
        "http" if allowlisted => {}
        "http" => return Err("base_url must use https".to_owned()),
        _ => return Err("base_url must use https".to_owned()),
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn validate_definition(
    provider: &str,
    protocol: &str,
    base_url: &str,
    default_model: &str,
    models: &[String],
    params: &Value,
    url_allowlist: &[String],
) -> Result<(String, String, String, String, Vec<String>), String> {
    let provider = validate_provider(provider)?;
    let protocol = validate_protocol(protocol)?;
    let base_url = validate_base_url(base_url, url_allowlist)?;
    let default_model = validate_model(default_model)?;
    let mut normalized_models = Vec::with_capacity(models.len());
    for model in models {
        normalized_models.push(validate_model(model)?);
    }
    if !params.is_object() {
        return Err("params must be a JSON object".to_owned());
    }
    if params_carry_secret(params) {
        return Err("params must not contain secret-shaped keys".to_owned());
    }
    if let Some(timeout) = params.get("timeout")
        && !timeout.is_null()
        && !timeout
            .as_f64()
            .is_some_and(|seconds| seconds.is_finite() && seconds > 0.0)
    {
        return Err("params.timeout must be a positive number of seconds".to_owned());
    }
    if let Some(concurrency) = params.get("max_concurrent")
        && !concurrency.is_null()
        && !concurrency.as_u64().is_some_and(|count| count >= 1)
    {
        return Err("params.max_concurrent must be a positive integer".to_owned());
    }
    Ok((
        provider,
        protocol,
        base_url,
        default_model,
        normalized_models,
    ))
}

/// Who wrote, in the audit trail's shape.
#[derive(Debug, Clone)]
pub struct Actor {
    pub kind: String,
    pub ref_hash: String,
}

async fn audit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant: Uuid,
    provider_id: Option<Uuid>,
    provider_name: Option<&str>,
    action: &str,
    actor: &Actor,
    detail: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO tenant_provider_audit \
         (tenant_id, provider_id, provider_name, action, actor_kind, actor_ref_hash, detail) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(tenant)
    .bind(provider_id)
    .bind(provider_name)
    .bind(action)
    .bind(&actor.kind)
    .bind(&actor.ref_hash)
    .bind(detail)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Bump the shared policy epoch so provider caches clear within the poll interval.
pub async fn bump_epoch(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE policy_epoch SET epoch = epoch + 1 WHERE id = 1")
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Create or update one provider. `api_key` follows the tri-state rule.
pub async fn upsert(
    pool: &PgPool,
    sealer: Option<&Sealer>,
    tenant: Uuid,
    name: &str,
    input: &ProviderInput,
    actor: &Actor,
    url_allowlist: &[String],
) -> Result<TenantProviderRow, ProviderError> {
    validate_name(name).map_err(ProviderError::Invalid)?;
    let name = name.trim();
    let mut tx = pool.begin().await?;
    let existing: Option<TenantProviderRow> = {
        let row: Option<RowDb> = sqlx::query_as(
            "SELECT id, tenant_id, service_kind, name, provider, protocol, base_url, \
             default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
             enabled, version, created_at, updated_at FROM tenant_provider \
             WHERE tenant_id = $1 AND name = $2 FOR UPDATE",
        )
        .bind(tenant)
        .bind(name)
        .fetch_optional(&mut *tx)
        .await?;
        row.map(row_from_tuple)
    };
    let change = input.api_key.clone().unwrap_or(ApiKeyChange::Keep);
    // An update that keeps the key can also lazily move a previous-generation ciphertext to the
    // current key after it commits. Capture the stored generation before `existing` is consumed.
    let keep_rewrap = if matches!(&change, ApiKeyChange::Keep) {
        existing.as_ref().and_then(|row| {
            row.api_key_ciphertext
                .clone()
                .zip(row.api_key_key_id.clone())
                .map(|(ciphertext, key_id)| (row.id, ciphertext, key_id))
        })
    } else {
        None
    };
    let (provider_id, action, mut result) = if let Some(existing) = existing {
        let provider = input
            .provider
            .clone()
            .unwrap_or_else(|| existing.provider.clone());
        let protocol = input
            .protocol
            .clone()
            .unwrap_or_else(|| existing.protocol.clone());
        let base_url = input
            .base_url
            .clone()
            .unwrap_or_else(|| existing.base_url.clone());
        let default_model = input
            .default_model
            .clone()
            .unwrap_or_else(|| existing.default_model.clone());
        let models = input
            .models
            .clone()
            .unwrap_or_else(|| existing.models.clone());
        let params = input
            .params
            .clone()
            .unwrap_or_else(|| existing.params.clone());
        let enabled = input.enabled.unwrap_or(existing.enabled);
        let (provider, protocol, base_url, default_model, models) = validate_definition(
            &provider,
            &protocol,
            &base_url,
            &default_model,
            &models,
            &params,
            url_allowlist,
        )
        .map_err(ProviderError::Invalid)?;
        let (ciphertext, key_id, fingerprint_value) = match &change {
            ApiKeyChange::Keep => (
                existing.api_key_ciphertext.clone(),
                existing.api_key_key_id.clone(),
                existing.api_key_fingerprint.clone(),
            ),
            ApiKeyChange::Clear => (None, None, None),
            ApiKeyChange::Set(value) => {
                let sealer = sealer.ok_or(ProviderError::KeyUnavailable)?;
                let (ciphertext, key_id) = sealer.seal(tenant, value.as_bytes())?;
                (Some(ciphertext), Some(key_id), Some(fingerprint(value)))
            }
        };
        let next_version = existing.version + 1;
        let row: RowDb = sqlx::query_as(
            "UPDATE tenant_provider SET provider = $3, protocol = $4, base_url = $5, \
             default_model = $6, models = $7, params = $8, api_key_ciphertext = $9, \
             api_key_key_id = $10, api_key_fingerprint = $11, enabled = $12, \
             version = $13, updated_at = now() \
             WHERE tenant_id = $1 AND id = $2 \
             RETURNING id, tenant_id, service_kind, name, provider, protocol, base_url, \
             default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
             enabled, version, created_at, updated_at",
        )
        .bind(tenant)
        .bind(existing.id)
        .bind(&provider)
        .bind(&protocol)
        .bind(&base_url)
        .bind(&default_model)
        .bind(json!(models))
        .bind(&params)
        .bind(&ciphertext)
        .bind(&key_id)
        .bind(&fingerprint_value)
        .bind(enabled)
        .bind(next_version)
        .fetch_one(&mut *tx)
        .await?;
        (existing.id, "provider_update", row_from_tuple(row))
    } else {
        let provider = input
            .provider
            .clone()
            .ok_or_else(|| ProviderError::Invalid("provider is required".to_owned()))?;
        let protocol = input
            .protocol
            .clone()
            .ok_or_else(|| ProviderError::Invalid("protocol is required".to_owned()))?;
        let base_url = input
            .base_url
            .clone()
            .ok_or_else(|| ProviderError::Invalid("base_url is required".to_owned()))?;
        let default_model = input
            .default_model
            .clone()
            .ok_or_else(|| ProviderError::Invalid("default_model is required".to_owned()))?;
        let models = input.models.clone().unwrap_or_default();
        let params = input.params.clone().unwrap_or_else(|| json!({}));
        let enabled = input.enabled.unwrap_or(true);
        let (provider, protocol, base_url, default_model, models) = validate_definition(
            &provider,
            &protocol,
            &base_url,
            &default_model,
            &models,
            &params,
            url_allowlist,
        )
        .map_err(ProviderError::Invalid)?;
        let (ciphertext, key_id, fingerprint_value) = match &change {
            ApiKeyChange::Keep => (None, None, None),
            ApiKeyChange::Clear => (None, None, None),
            ApiKeyChange::Set(value) => {
                let sealer = sealer.ok_or(ProviderError::KeyUnavailable)?;
                let (ciphertext, key_id) = sealer.seal(tenant, value.as_bytes())?;
                (Some(ciphertext), Some(key_id), Some(fingerprint(value)))
            }
        };
        let id = Uuid::now_v7();
        let row: RowDb = sqlx::query_as(
            "INSERT INTO tenant_provider \
             (id, tenant_id, service_kind, name, provider, protocol, base_url, default_model, \
              models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, enabled) \
             VALUES ($1, $2, 'llm', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
             RETURNING id, tenant_id, service_kind, name, provider, protocol, base_url, \
             default_model, models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, \
             enabled, version, created_at, updated_at",
        )
        .bind(id)
        .bind(tenant)
        .bind(name)
        .bind(&provider)
        .bind(&protocol)
        .bind(&base_url)
        .bind(&default_model)
        .bind(json!(models))
        .bind(&params)
        .bind(&ciphertext)
        .bind(&key_id)
        .bind(&fingerprint_value)
        .bind(enabled)
        .fetch_one(&mut *tx)
        .await?;
        (id, "provider_create", row_from_tuple(row))
    };
    audit(
        &mut tx,
        tenant,
        Some(provider_id),
        Some(name),
        action,
        actor,
        json!({
            "provider": result.provider,
            "protocol": result.protocol,
            "has_key": result.has_key(),
            "fingerprint": result.api_key_fingerprint,
            "enabled": result.enabled,
            "version": result.version,
        }),
    )
    .await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    // Best-effort lazy re-wrap: the CAS update is separate from the audited upsert, leaves the
    // fingerprint unchanged and does not bump the version or write an audit row.
    if let (Some(sealer), Some((row_id, old_ciphertext, old_key_id))) = (sealer, keep_rewrap)
        && sealer.is_previous_key_id(&old_key_id)
    {
        match sealer.open(tenant, &old_ciphertext, &old_key_id) {
            Ok(plaintext) => {
                if let Some((new_ciphertext, new_key_id)) =
                    cas_rewrap(pool, sealer, tenant, row_id, &old_ciphertext, &plaintext).await
                {
                    result.api_key_ciphertext = Some(new_ciphertext);
                    result.api_key_key_id = Some(new_key_id);
                }
            }
            Err(error) => {
                tracing::warn!(
                    %error,
                    %row_id,
                    "provider key re-wrap skipped: stored key could not be opened under the previous generation"
                );
            }
        }
    }
    Ok(result)
}

/// Seal `plaintext` under the current generation and CAS-update the row only if its ciphertext is
/// still the old generation. Returns the new material when the update landed. Never fails the
/// caller: errors are logged and `None` is returned.
async fn cas_rewrap(
    pool: &PgPool,
    sealer: &Sealer,
    tenant: Uuid,
    row_id: Uuid,
    old_ciphertext: &[u8],
    plaintext: &[u8],
) -> Option<(Vec<u8>, String)> {
    let (new_ciphertext, new_key_id) = match sealer.seal(tenant, plaintext) {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(
                %error,
                %row_id,
                "provider key re-wrap failed: could not seal under the current key"
            );
            return None;
        }
    };
    match sqlx::query(
        "UPDATE tenant_provider SET api_key_ciphertext = $2, api_key_key_id = $3 \
         WHERE id = $1 AND api_key_ciphertext = $4",
    )
    .bind(row_id)
    .bind(&new_ciphertext)
    .bind(&new_key_id)
    .bind(old_ciphertext)
    .execute(pool)
    .await
    {
        Ok(done) if done.rows_affected() > 0 => Some((new_ciphertext, new_key_id)),
        Ok(_) => None,
        Err(error) => {
            tracing::warn!(%error, %row_id, "provider key re-wrap failed: CAS update errored");
            None
        }
    }
}

/// Delete one provider owned by `tenant`. Returns the deleted name, or `None` when absent.
pub async fn delete(
    pool: &PgPool,
    tenant: Uuid,
    name: &str,
    actor: &Actor,
) -> Result<Option<String>, ProviderError> {
    let mut tx = pool.begin().await?;
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "DELETE FROM tenant_provider WHERE tenant_id = $1 AND name = $2 RETURNING id, provider",
    )
    .bind(tenant)
    .bind(name)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((id, provider)) = row else {
        tx.rollback().await?;
        return Ok(None);
    };
    audit(
        &mut tx,
        tenant,
        Some(id),
        Some(name),
        "provider_delete",
        actor,
        json!({"provider": provider}),
    )
    .await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    Ok(Some(name.to_owned()))
}

/// Append one provider-test audit row.
pub async fn audit_test(
    pool: &PgPool,
    tenant: Uuid,
    provider_id: Uuid,
    name: &str,
    actor: &Actor,
    detail: Value,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    audit(
        &mut tx,
        tenant,
        Some(provider_id),
        Some(name),
        "provider_test",
        actor,
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

// ── runtime store ────────────────────────────────────────────────────────────────────────────

/// Why a runtime BYO hop could not be resolved to a provider.
#[derive(Debug, thiserror::Error)]
pub enum ResolveError {
    #[error("BYO hop has no tenant context")]
    NoTenant,
    #[error("BYO hop is missing credential_id")]
    MissingCredentialId,
    #[error("BYO credential {0} was not found for this tenant")]
    NotFound(Uuid),
    #[error("BYO credential {0} is disabled")]
    Disabled(Uuid),
    #[error("BYO credential {0} is not an llm provider")]
    WrongService(Uuid),
    #[error("BYO credential {0} has no API key configured")]
    MissingKey(Uuid),
    #[error("BYO credential {0} could not be opened: {1}")]
    Undecryptable(Uuid, String),
    #[error("BYO credential {0} could not be built: {1}")]
    Build(Uuid, String),
    #[error("database error resolving BYO credential: {0}")]
    Database(String),
}

type CachedProvider = (Instant, Option<Arc<dyn Provider>>);

/// The tenant provider runtime store: resolves one credential to a built provider with a TTL
/// cache cleared by the shared `policy_epoch` poller.
pub struct TenantProviderStore {
    pool: Option<PgPool>,
    sealer: Option<Sealer>,
    ttl: Duration,
    slot_wait: Duration,
    cache: Mutex<std::collections::BTreeMap<(Uuid, Uuid), CachedProvider>>,
    epoch: AtomicI64,
}

impl TenantProviderStore {
    pub fn new(
        pool: Option<PgPool>,
        sealer: Option<Sealer>,
        ttl: Duration,
        slot_wait: Duration,
    ) -> Self {
        Self {
            pool,
            sealer,
            ttl,
            slot_wait,
            cache: Mutex::new(std::collections::BTreeMap::new()),
            epoch: AtomicI64::new(0),
        }
    }

    pub fn sealer(&self) -> Option<&Sealer> {
        self.sealer.as_ref()
    }

    pub fn invalidate(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    pub async fn resolve(
        &self,
        tenant_id: &str,
        credential_id: Uuid,
    ) -> Result<Arc<dyn Provider>, ResolveError> {
        let Some(pool) = self.pool.as_ref() else {
            return Err(ResolveError::Database("no database pool".to_owned()));
        };
        let tenant = Uuid::parse_str(tenant_id.trim()).map_err(|_| ResolveError::NoTenant)?;
        if let Ok(cache) = self.cache.lock()
            && let Some((at, Some(provider))) = cache.get(&(tenant, credential_id))
            && at.elapsed() < self.ttl
        {
            return Ok(Arc::clone(provider));
        }
        let row = load_row(pool, tenant, credential_id)
            .await
            .map_err(|error| ResolveError::Database(error.to_string()))?
            .ok_or(ResolveError::NotFound(credential_id))?;
        if row.service_kind != "llm" {
            return Err(ResolveError::WrongService(credential_id));
        }
        if !row.enabled {
            return Err(ResolveError::Disabled(credential_id));
        }
        let Some(ciphertext) = row.api_key_ciphertext.as_ref() else {
            return Err(ResolveError::MissingKey(credential_id));
        };
        let key_id = row.api_key_key_id.as_deref().unwrap_or("");
        let sealer = self.sealer.as_ref().ok_or(ResolveError::Undecryptable(
            credential_id,
            "INFERENCE_ROUTER_SECRET_KEK is not configured".to_owned(),
        ))?;
        let plaintext = sealer
            .open(tenant, ciphertext, key_id)
            .map_err(|error| ResolveError::Undecryptable(credential_id, error.to_string()))?;
        // Lazy re-wrap: when the row was opened under the previous generation, move it to the
        // current generation with a CAS update. Best effort: errors are logged, never returned.
        if sealer.is_previous_key_id(key_id) {
            let _ = cas_rewrap(pool, sealer, tenant, row.id, ciphertext, &plaintext).await;
        }
        let api_key = String::from_utf8(plaintext)
            .map_err(|_| ResolveError::Undecryptable(credential_id, "not UTF-8".to_owned()))?;
        let identity = format!("byo:{credential_id}");
        let provider = provider::build_byo(
            &identity,
            &row.protocol,
            &row.base_url,
            Some(api_key),
            &row.default_model,
            &row.params,
            self.slot_wait,
        )
        .map_err(|error| ResolveError::Build(credential_id, error.to_string()))?;
        let provider: Arc<dyn Provider> = Arc::from(provider);
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(
                (tenant, credential_id),
                (Instant::now(), Some(Arc::clone(&provider))),
            );
        }
        Ok(provider)
    }

    /// Poll `policy_epoch` and clear the cache when it moves.
    pub async fn run_epoch_poller(self: Arc<Self>, every: Duration) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        loop {
            tokio::time::sleep(every).await;
            match sqlx::query_scalar::<_, i64>("SELECT epoch FROM policy_epoch WHERE id = 1")
                .fetch_one(&pool)
                .await
            {
                Ok(epoch) => {
                    let previous = self.epoch.swap(epoch, Ordering::Relaxed);
                    if previous != epoch {
                        self.invalidate();
                        tracing::info!(epoch, "policy epoch moved; tenant provider cache cleared");
                    }
                }
                Err(error) => tracing::warn!(%error, "policy epoch poll failed"),
            }
        }
    }
}

/// Build the provider for one row with a decrypted key (used by the admin test route).
pub fn build_for_row(
    row: &TenantProviderRow,
    api_key: Option<String>,
    slot_wait: Duration,
) -> Result<Box<dyn Provider>, ProviderError> {
    let identity = format!("byo:{}", row.id);
    provider::build_byo(
        &identity,
        &row.protocol,
        &row.base_url,
        api_key,
        &row.default_model,
        &row.params,
        slot_wait,
    )
    .map_err(|error| ProviderError::Invalid(error.to_string()))
}

/// Open one row's key for an admin test call.
pub fn open_row_key(
    row: &TenantProviderRow,
    sealer: Option<&Sealer>,
) -> Result<Option<String>, ProviderError> {
    let Some(ciphertext) = row.api_key_ciphertext.as_ref() else {
        return Ok(None);
    };
    let sealer = sealer.ok_or(ProviderError::KeyUnavailable)?;
    let key_id = row.api_key_key_id.as_deref().unwrap_or("");
    let plaintext = sealer.open(row.tenant_id, ciphertext, key_id)?;
    String::from_utf8(plaintext)
        .map(Some)
        .map_err(|_| ProviderError::Undecryptable)
}

/// The default timeout used when BYO params do not set one.
pub fn default_timeout() -> Duration {
    DEFAULT_BYO_TIMEOUT
}

// Keep the unused helper from drifting silently: it documents the exact query shape used above.
#[allow(dead_code)]
fn _sql_shape() -> String {
    select_sql("tenant_id = $1 AND name = $2")
}
