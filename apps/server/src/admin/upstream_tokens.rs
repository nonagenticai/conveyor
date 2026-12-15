#![forbid(unsafe_code)]
//! `conveyor admin upstream-token` — the per-tenant upstream bearer, sealed in the database.
//!
//! The conveyor calls several services with a **tenant's own** credential: `laya.judge` (the SOP
//! judge), `inference.chat`/`completions.create` (the router), `produce.speech`, `retrieval.query`,
//! `lean4.*` and `media.generate_image`. There is **no platform token**: each tenant's token is a
//! sealed `secret` row (`laya.token`, `inference.token`, …), which the tenant may replace at any
//! time with its own BYO value through `secrets.create`/`secrets.rotate`.
//!
//! This command fills that row. Two sources:
//!
//! * [`TokenSource::Mint`] — the licences API mints a short-lived token on the tenant's per-app
//!   licence (`POST /internal/tenants/{id}/bundle-token?app=…`). The row stores the minted
//!   envelope `{token, expires_at, source, licence_id}` so the engine can send `.token` and an
//!   operator can see when it expires.
//! * [`TokenSource::Byo`] — the tenant's own token, stored **raw**. The engine accepts both
//!   shapes; a mint never overwrites a raw row (only this command rewrites a row, explicitly).
//!
//! The value is never printed and never logged; the report names the secret, its source and (for
//! a mint) its expiry.

use conveyor_auth::LicenceSyncClient;
use conveyor_domain::{TenantId, Version};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The sealed secret the speech toolkit's binding names when it overrides the shared licence.
pub const SPEECH_TOKEN_SECRET: &str = "speech.token";
/// The sealed secret the retrieval toolkit's binding names.
pub const STRATA_TOKEN_SECRET: &str = "strata.token";
/// The sealed secret the image host's public `/image-gen/` route expects (`media.generate_image`).
pub const IMAGE_GEN_TOKEN_SECRET: &str = "image_gen.token";

/// The upstream services whose tenant credential the conveyor sends as the bearer.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum UpstreamService {
    /// The SOP judge (`laya.judge`).
    Laya,
    /// The inference router (`inference.chat`, `completions.create`).
    Inference,
    /// The speech host (`produce.speech`); its licence gate accepts only the `speech` app.
    Speech,
    /// The strata retriever (`retrieval.query`); its licence gate accepts only `strata-rag`.
    Strata,
    /// The Lean prover (`lean4.check`, `lean4.elaborate`, `lean4.prove`).
    ///
    /// Its own app key and its own secret: the prover is a separate service with a separate
    /// licence, so rotating one tenant's prover credential cannot touch its inference one.
    #[value(name = "lean4")]
    Lean4,
    /// The image host (`media.generate_image`).
    ///
    /// Its public `/image-gen/` gate admits only the `conveyor` app, so the mint presents the
    /// tenant's conveyor licence; the sealed `image_gen.token` is the bearer the engine sends as
    /// the `<service>.token` candidate for the tenant's image_gen row.
    #[value(name = "image_gen")]
    ImageGen,
}

impl UpstreamService {
    /// Every upstream the refresh walks. One list, so a new service cannot be forgotten by the
    /// scheduled refresh (#1768).
    pub const ALL: [UpstreamService; 6] = [
        UpstreamService::Laya,
        UpstreamService::Inference,
        UpstreamService::Speech,
        UpstreamService::Strata,
        UpstreamService::Lean4,
        UpstreamService::ImageGen,
    ];

    /// The sealed secret's name — the key the engine's `auth` (or a binding alias) names.
    pub fn secret(self) -> &'static str {
        match self {
            Self::Laya => conveyor_actions::process::judge::LAYA_TOKEN_SECRET,
            Self::Inference => conveyor_actions::integrations::inference::INFERENCE_TOKEN_SECRET,
            Self::Speech => SPEECH_TOKEN_SECRET,
            Self::Strata => STRATA_TOKEN_SECRET,
            Self::Lean4 => conveyor_actions::integrations::lean4::LEAN4_TOKEN_SECRET,
            Self::ImageGen => IMAGE_GEN_TOKEN_SECRET,
        }
    }

    /// The licences `app` key the mint is metered against.
    pub fn licences_app(self) -> &'static str {
        match self {
            Self::Laya => "laya",
            Self::Inference => "inference-router",
            Self::Speech => "speech",
            Self::Strata => "strata-rag",
            Self::Lean4 => "lean4-prover",
            Self::ImageGen => "conveyor",
        }
    }
}

/// Where the token comes from.
pub enum TokenSource {
    /// Mint it through the licences API on the tenant's per-app licence.
    Mint,
    /// The tenant's own token (BYO), already read from stdin by the CLI.
    Byo(Vec<u8>),
}

/// What was written — never the token.
#[derive(Debug)]
pub struct Filled {
    /// The secret's name.
    pub secret: &'static str,
    /// `byo` (raw) or `licences` (minted).
    pub source: &'static str,
    /// The minted token's expiry, when the licences service named one.
    pub expires_at: Option<String>,
}

/// The refusal a mint gets when the deployment carries no minter credential.
///
/// It names the variable, because the operator's fix is a setting, not a code change, and a
/// silent fall back to the backend's credential would seal a token the licences service
/// refuses at the next introspection.
pub const MINTER_NOT_CONFIGURED: &str =
    "bundle minter credential not configured: BUNDLE_MINTER_CLIENT_SECRET";

/// Seal the tenant's token for `service`.
///
/// `minter` is the client the mint authenticates with — `conveyor-bundle-minter`, never the
/// backend's credential. A [`TokenSource::Byo`] fill needs no client and passes `None`; a mint
/// without one is [`MINTER_NOT_CONFIGURED`], refused before any HTTP call and before any row is
/// written.
///
/// A row that already exists is rotated — the old value does not survive, by design.
pub async fn fill(
    pool: &PgPool,
    minter: Option<&LicenceSyncClient>,
    tenant_slug: &str,
    service: UpstreamService,
    source: TokenSource,
) -> Result<Filled, String> {
    let tenant_id = store::tenants::id_by_slug(pool, tenant_slug)
        .await
        .map_err(|error| format!("read tenant {tenant_slug:?}: {error}"))?
        .ok_or_else(|| format!("no tenant {tenant_slug:?}"))?;

    let (value, source_name, expires_at) = match source {
        TokenSource::Mint => {
            let client = minter.ok_or_else(|| MINTER_NOT_CONFIGURED.to_owned())?;
            let minted = client
                .mint_bundle_token(tenant_id, service.licences_app(), 60)
                .await
                .map_err(|error| format!("licences mint: {error}"))?;
            let expires_at = minted.expires_at.clone();
            let envelope = json!({
                "token": minted.token,
                "expires_at": expires_at,
                "source": "licences",
                "licence_id": minted.license_id,
            });
            let bytes = serde_json::to_vec(&envelope)
                .map_err(|error| format!("encode the minted envelope: {error}"))?;
            (bytes, "licences", Some(expires_at))
        }
        TokenSource::Byo(raw) => {
            if raw.is_empty() {
                return Err("the token read from stdin is empty".to_owned());
            }
            (raw, "byo", None)
        }
    };

    let name = service.secret();
    let mut tx = store::begin_scoped(pool, tenant_id)
        .await
        .map_err(|error| format!("begin the tenant transaction: {error}"))?;
    let existing: Option<(Uuid, i64)> =
        sqlx::query_as("SELECT id, version FROM secret WHERE tenant_id = $1 AND name = $2")
            .bind(tenant_id.as_uuid())
            .bind(name)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| format!("read the {name} secret: {error}"))?;
    match existing {
        Some((id, version)) => {
            let version = u64::try_from(version)
                .ok()
                .and_then(|value| Version::new(value).ok())
                .ok_or_else(|| format!("the {name} secret carries an unusable version"))?;
            store::secret::rotate_secret_tx(&mut tx, tenant_id, id, version, &value)
                .await
                .map_err(|error| format!("rotate {name}: {error}"))?;
        }
        None => {
            store::secret::create_secret_tx(&mut tx, tenant_id, name, &value, "tenant")
                .await
                .map_err(|error| format!("create {name}: {error}"))?;
        }
    }
    tx.commit()
        .await
        .map_err(|error| format!("commit {name}: {error}"))?;
    Ok(Filled {
        secret: name,
        source: source_name,
        expires_at,
    })
}

/// What one refresh pass did — never the tokens.
#[derive(Debug, Default)]
pub struct RefreshReport {
    /// The secrets rotated, with their new expiry.
    pub refreshed: Vec<Filled>,
    /// The existing rows left alone because they are BYO/raw, not a licences envelope.
    pub skipped: Vec<&'static str>,
    /// The rows that could not be refreshed, with the reason (never the token).
    pub failed: Vec<(&'static str, String)>,
}

/// Refresh every minted upstream secret the tenant already has (#1768).
///
/// A row is refreshed only when it exists **and** its value is a `source: "licences"` envelope;
/// a BYO/raw row is never rewritten and an absent row is never created. The mint goes through
/// the service's own licences app, so rotating lean4 cannot touch inference.
///
/// The mint has a hard 60-minute cap (`apps/licenses`' route accepts `ttl_minutes` 1..=60), so
/// the worker runs this every 15 minutes. A refusal or transport failure is reported, not
/// swallowed and not retried here: the next schedule tick is the retry.
pub async fn refresh_minted_tokens(
    pool: &PgPool,
    minter: &LicenceSyncClient,
    tenant: TenantId,
) -> RefreshReport {
    let mut report = RefreshReport::default();
    let slug = match store::tenants::slug_by_id(pool, tenant.as_uuid()).await {
        Ok(Some(slug)) => slug,
        Ok(None) => {
            report
                .failed
                .push(("tenant", "the tenant has no slug".to_owned()));
            return report;
        }
        Err(error) => {
            report
                .failed
                .push(("tenant", format!("read the tenant slug: {error}")));
            return report;
        }
    };
    for service in UpstreamService::ALL {
        let name = service.secret();
        let value = match read_secret(pool, tenant, name).await {
            Ok(Some(value)) => value,
            // Absent is the tenant never using the service: never create a row for it.
            Ok(None) => continue,
            Err(error) => {
                report.failed.push((name, error));
                continue;
            }
        };
        if !is_minted_envelope(&value) {
            report.skipped.push(name);
            continue;
        }
        match fill(pool, Some(minter), &slug, service, TokenSource::Mint).await {
            Ok(filled) => report.refreshed.push(filled),
            Err(error) => report.failed.push((name, error)),
        }
    }
    report
}

/// Read one sealed secret, distinguishing absent from unreadable. The read is tenant-scoped and
/// rolled back; the value is dropped here and never logged.
async fn read_secret(
    pool: &PgPool,
    tenant: TenantId,
    name: &str,
) -> Result<Option<Vec<u8>>, String> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| format!("begin the {name} read: {error}"))?;
    let opened = store::secret::open_named_tx(&mut tx, tenant, name).await;
    let _ = tx.rollback().await;
    match opened {
        Ok(value) => Ok(Some(value)),
        Err(store::secret::SecretError::NotFound) => Ok(None),
        Err(error) => Err(format!("open {name}: {error}")),
    }
}

/// A minted row is the JSON envelope `fill` writes; a BYO row is the raw token. Anything that is
/// not that envelope is left alone.
fn is_minted_envelope(value: &[u8]) -> bool {
    serde_json::from_slice::<Value>(value)
        .ok()
        .and_then(|document| {
            document
                .get("source")
                .and_then(Value::as_str)
                .map(|source| source == "licences")
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each upstream names the sealed row its binding will read and the licences app the mint
    /// presents. The two licence-gated estates (speech, strata_rag) are here because the shared
    /// `licence.token` is the wrong app for them.
    #[test]
    fn each_upstream_names_its_secret_and_app() {
        for (service, secret, app) in [
            (UpstreamService::Laya, "laya.token", "laya"),
            (
                UpstreamService::Inference,
                "inference.token",
                "inference-router",
            ),
            (UpstreamService::Speech, "speech.token", "speech"),
            (UpstreamService::Strata, "strata.token", "strata-rag"),
            (UpstreamService::Lean4, "lean4.token", "lean4-prover"),
            (UpstreamService::ImageGen, "image_gen.token", "conveyor"),
        ] {
            assert_eq!(service.secret(), secret);
            assert_eq!(service.licences_app(), app);
        }
        // Every variant the refresh walks is in the table above: a new service cannot be added
        // to ALL and skipped by this check.
        assert_eq!(UpstreamService::ALL.len(), 6);
    }
}
