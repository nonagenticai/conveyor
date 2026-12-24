#![forbid(unsafe_code)]
//! `conveyor admin upstream-token` — the per-tenant upstream bearer, sealed in the database.
//!
//! The conveyor calls several services with a **tenant's own** credential: `laya.judge` (the SOP
//! judge), `inference.chat`/`completions.create` (the router), `produce.speech`, `media.transcribe`,
//! `retrieval.query`, `lean4.*`, `media.generate_image`, `analyse.vision` and `analyse.ocr`.
//! There is **no platform token**: each tenant's token is a sealed `secret` row
//! (`llm_medium.token`, `decision_model.token`, `tts.token`, `asr.token`, `vlm.token`,
//! `ocr.token`, …), which the tenant may replace at any time with its own BYO value through
//! `secrets.create`/`secrets.rotate`.
//!
//! This command fills that row. Two sources:
//!
//! * [`TokenSource::Mint`] — the licences API mints a token on the tenant's per-app licence.
//!   Two routes exist, chosen by the service's app:
//!   * a bundle-held app mints through `POST /internal/tenants/{id}/bundle-token?app=…` as
//!     `conveyor-bundle-minter` (a 60-minute token);
//!   * the standalone `conveyor` app licence, issued by tenant provisioning and not a member
//!     of any bundle, mints through `POST /licenses/{id}/tokens` as `conveyor-channel` (the
//!     session client, one day).
//!   The row stores the minted envelope `{token, expires_at, source, licence_id}` so the
//!   engine can send `.token` and an operator can see when it expires.
//! * [`TokenSource::Byo`] — the tenant's own token, stored **raw**. The engine accepts both
//!   shapes; a mint never overwrites a raw row (only this command rewrites a row, explicitly).
//!
//! # Canonical rows
//!
//! conveyor#3209's v2 service registry resolves the engine's canonical `<service>.token` rows
//! (`llm_medium.token`, `decision_model.token`, …). The legacy alias secret names
//! (`inference.token`, `llm.token`, `laya.token`) were dropped by migration 0267, so this
//! command writes and refreshes only the canonical rows; it never creates or refreshes a legacy
//! alias. A raw BYO row is left byte-identical by the refresh. `conveyor admin upstream-token
//! --service inference --mint` reconciles one tenant immediately.
//!
//! The value is never printed and never logged; the report names the secrets, their source and
//! (for a mint) the expiry.

use chrono::{DateTime, Utc};
use conveyor_auth::LicenceSyncClient;
use conveyor_auth::licence::MintedToken;
use conveyor_domain::{TenantId, Version};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The sealed secret the speech toolkit's binding names when it overrides the shared licence.
pub const SPEECH_TOKEN_SECRET: &str = "speech.token";
/// The canonical sealed secret the tenant-services `strata_rag` row carries (`strata_rag.token`).
pub const STRATA_TOKEN_SECRET: &str = "strata_rag.token";
/// The sealed secret the image host's public `/image-gen/` route expects (`media.generate_image`).
pub const IMAGE_GEN_TOKEN_SECRET: &str = "image_gen.token";
/// The sealed secret the service_endpoint `tts` row carries (`produce.speech`).
pub const TTS_TOKEN_SECRET: &str = "tts.token";
/// The sealed secret the service_endpoint `asr` row carries (`media.transcribe`).
pub const ASR_TOKEN_SECRET: &str = "asr.token";
/// The canonical sealed secret the `strata_ingest` row carries (`strata_ingest.token`).
pub const STRATA_INGEST_TOKEN_SECRET: &str = "strata_ingest.token";
/// The sealed secret the service_endpoint `vlm` row carries (`analyse.vision`).
pub const VLM_TOKEN_SECRET: &str = "vlm.token";
/// The sealed secret the service_endpoint `ocr` row carries (`analyse.ocr`).
pub const OCR_TOKEN_SECRET: &str = "ocr.token";
/// The canonical sealed secret the v2 registry names for the `llm_medium` tier.
pub const LLM_MEDIUM_TOKEN_SECRET: &str = "llm_medium.token";
/// The canonical sealed secret the v2 registry names for the `decision_model` service.
pub const DECISION_MODEL_TOKEN_SECRET: &str = "decision_model.token";

/// The upstream services whose tenant credential the conveyor sends as the bearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum UpstreamService {
    /// The SOP judge (`laya.judge`).
    Laya,
    /// The inference router (`inference.chat`, `completions.create`).
    Inference,
    /// The speech host (`produce.speech`); its licence gate accepts only the `speech` app.
    Speech,
    /// The strata retriever (`retrieval.query`); its licence gate accepts only `strata-rag`.
    ///
    /// This variant is retrieval-only, so it manages the canonical `strata_rag.token` row read
    /// by `resolve_strata_dependency(..., StrataService::Rag, ...)`. The ingest
    /// `strata_ingest.token` row is managed by [`UpstreamService::StrataIngest`].
    Strata,
    /// The strata ingest service (`documents.ingest`, `strata_ingest` actions); bundle app
    /// `strata-ingest`, sealed as the canonical `strata_ingest.token` row.
    #[value(name = "strata_ingest")]
    StrataIngest,
    /// The Lean prover (`lean4.check`, `lean4.elaborate`, `lean4.prove`).
    ///
    /// Its own app key and its own secret: the prover is a separate service with a separate
    /// licence, so rotating one tenant's prover credential cannot touch its inference one.
    #[value(name = "lean4")]
    Lean4,
    /// The image host (`media.generate_image`).
    ///
    /// Its public `/image-gen/` gate admits only the `conveyor` app; the sealed
    /// `image_gen.token` is the bearer the engine sends as the `<service>.token` candidate for
    /// the tenant's image_gen row. The `conveyor` app licence is provisioned standalone, not
    /// sold in a bundle, so its token mints on the tenant's active licence
    /// (`POST /licenses/{id}/tokens`) rather than through the bundle-token route.
    #[value(name = "image_gen")]
    ImageGen,
    /// The speech synthesis service (`produce.speech`) under its service_endpoint secret name.
    ///
    /// The M5T conveyor-tenant mint chain seals the token on the tenant's active `conveyor`
    /// licence as `tts.token`, the `<service>.token` the engine sends for the tenant's `tts`
    /// row. The legacy [`UpstreamService::Speech`] (`speech.token`, app `speech`) stays for
    /// bindings that still name it.
    #[value(name = "tts")]
    Tts,
    /// The transcription service (`media.transcribe`), sealed as `asr.token` on the tenant's
    /// active `conveyor` licence.
    #[value(name = "asr")]
    Asr,
    /// The vision service (`analyse.vision`), sealed as `vlm.token` on the tenant's active
    /// `conveyor` licence.
    #[value(name = "vlm")]
    Vlm,
    /// The OCR service (`analyse.ocr`), sealed as `ocr.token` on the tenant's active `conveyor`
    /// licence.
    #[value(name = "ocr")]
    Ocr,
}

impl UpstreamService {
    /// Every upstream the refresh walks. One list, so a new service cannot be forgotten by the
    /// scheduled refresh (#1768).
    ///
    /// The last four are the service_endpoint vocabulary's `tts`, `asr`, `vlm` and `ocr` keys:
    /// their sealed rows carry 365-day licence envelopes minted on the active `conveyor` licence,
    /// so the refresh must visit them before they expire silently.
    pub const ALL: [UpstreamService; 11] = [
        UpstreamService::Laya,
        UpstreamService::Inference,
        UpstreamService::Speech,
        UpstreamService::Strata,
        UpstreamService::StrataIngest,
        UpstreamService::Lean4,
        UpstreamService::ImageGen,
        UpstreamService::Tts,
        UpstreamService::Asr,
        UpstreamService::Vlm,
        UpstreamService::Ocr,
    ];

    /// The sealed secret's canonical declared name — the key the engine's `auth` (or a binding
    /// alias) names. Use [`Self::managed_secrets`] for the full set of rows a service owns.
    pub fn secret(self) -> &'static str {
        match self {
            Self::Laya => DECISION_MODEL_TOKEN_SECRET,
            Self::Inference => LLM_MEDIUM_TOKEN_SECRET,
            Self::Speech => SPEECH_TOKEN_SECRET,
            Self::Strata => STRATA_TOKEN_SECRET,
            Self::StrataIngest => STRATA_INGEST_TOKEN_SECRET,
            Self::Lean4 => conveyor_actions::integrations::lean4::LEAN4_TOKEN_SECRET,
            Self::ImageGen => IMAGE_GEN_TOKEN_SECRET,
            Self::Tts => TTS_TOKEN_SECRET,
            Self::Asr => ASR_TOKEN_SECRET,
            Self::Vlm => VLM_TOKEN_SECRET,
            Self::Ocr => OCR_TOKEN_SECRET,
        }
    }

    /// Every sealed row this service's credential lives in: its single canonical
    /// `<service>.token` row (`llm_medium.token`, `decision_model.token`, or the service's own
    /// declared row). The legacy alias rows (`inference.token`, `llm.token`, `laya.token`) are
    /// dropped by migration 0267 and are never written or refreshed.
    pub fn managed_secrets(self) -> &'static [&'static str] {
        match self {
            Self::Laya => &[DECISION_MODEL_TOKEN_SECRET],
            Self::Inference => &[LLM_MEDIUM_TOKEN_SECRET],
            Self::Speech => &[SPEECH_TOKEN_SECRET],
            Self::Strata => &[STRATA_TOKEN_SECRET],
            Self::StrataIngest => &[STRATA_INGEST_TOKEN_SECRET],
            Self::Lean4 => &[conveyor_actions::integrations::lean4::LEAN4_TOKEN_SECRET],
            Self::ImageGen => &[IMAGE_GEN_TOKEN_SECRET],
            Self::Tts => &[TTS_TOKEN_SECRET],
            Self::Asr => &[ASR_TOKEN_SECRET],
            Self::Vlm => &[VLM_TOKEN_SECRET],
            Self::Ocr => &[OCR_TOKEN_SECRET],
        }
    }

    /// The licences `app` key the mint is metered against.
    pub fn licences_app(self) -> &'static str {
        match self {
            Self::Laya => "laya",
            Self::Inference => "inference-router",
            Self::Speech => "speech",
            Self::Strata => "strata-rag",
            Self::StrataIngest => "strata-ingest",
            Self::Lean4 => "lean4-prover",
            Self::ImageGen | Self::Tts | Self::Asr | Self::Vlm | Self::Ocr => "conveyor",
        }
    }

    /// True when the app licence is standalone (not a bundle member), so its token mints on
    /// the tenant's active licence through `POST /licenses/{id}/tokens` with the session
    /// client. The `conveyor` app is issued by tenant provisioning and belongs to no bundle;
    /// `image_gen`, `tts`, `asr`, `vlm` and `ocr` all seal their tokens on that licence.
    pub fn uses_active_licence(self) -> bool {
        matches!(
            self,
            Self::ImageGen | Self::Tts | Self::Asr | Self::Vlm | Self::Ocr
        )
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
    /// The service's canonical declared secret name.
    pub secret: &'static str,
    /// Every sealed row written by this fill: the service's canonical row.
    pub secrets: Vec<&'static str>,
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

/// The refusal an active-licence mint gets when the session client is not configured.
///
/// `conveyor-channel` is the only client that holds `license-manager` and issues the
/// `conveyor` app; the backend credential is never a fallback.
pub const SESSION_CLIENT_NOT_CONFIGURED: &str =
    "session client credential not configured: CONVEYOR_SESSION_CLIENT_SECRET";

/// The lifetime of a licence token minted on the standalone `conveyor` app licence
/// (`image_gen`, `tts`, `asr`, `vlm`, `ocr`). The licences route takes `expires_days >= 1`;
/// the refresh re-mints near expiry.
pub const LICENCE_TOKEN_EXPIRES_DAYS: u32 = 1;

/// A minted licence token is re-minted only when less than this remains. The refresh runs
/// every 15 minutes, so without this gate a one-day token would be re-minted ~96 times a day.
pub const LICENCE_TOKEN_REFRESH_WINDOW_SECS: i64 = 6 * 60 * 60;

/// The licences clients a mint can use. A caller passes the ones the deployment configured; a
/// mint that needs an absent one is refused in type before any HTTP call or row write.
#[derive(Clone, Copy, Default)]
pub struct MintClients<'a> {
    /// `conveyor-bundle-minter` — the bundle-token mint for bundle-held apps.
    pub bundle_minter: Option<&'a LicenceSyncClient>,
    /// `conveyor-channel` — the licence-token mint for the standalone `conveyor` app licence.
    pub session_client: Option<&'a LicenceSyncClient>,
    /// Why `bundle_minter` is absent when a caller passed a Config error (names the setting).
    pub bundle_minter_error: Option<&'a str>,
    /// Why `session_client` is absent when a caller passed a Config error (names the setting).
    pub session_client_error: Option<&'a str>,
}

/// Mint a token for `service` on the route its app requires.
///
/// - the standalone `conveyor` app (`uses_active_licence()`): read the tenant's active licence
///   with the session client and mint a one-day token on it (`POST /licenses/{id}/tokens`);
/// - every bundle-held app: the 60-minute `bundle-token` mint with `conveyor-bundle-minter`.
async fn mint_token(
    clients: MintClients<'_>,
    tenant_id: TenantId,
    tenant_slug: &str,
    service: UpstreamService,
) -> Result<MintedToken, String> {
    if service.uses_active_licence() {
        let client = clients.session_client.ok_or_else(|| {
            clients
                .session_client_error
                .map(str::to_owned)
                .unwrap_or_else(|| SESSION_CLIENT_NOT_CONFIGURED.to_owned())
        })?;
        let app = service.licences_app();
        let licence_id = client
            .active_license_id(tenant_id, app)
            .await
            .map_err(|error| format!("licences active read: {error}"))?
            .ok_or_else(|| {
                format!("tenant {tenant_slug:?} has no active {app:?} licence to mint on")
            })?;
        return client
            .create_license_token(tenant_id, &licence_id, LICENCE_TOKEN_EXPIRES_DAYS)
            .await
            .map_err(|error| format!("licences mint: {error}"));
    }
    let client = clients.bundle_minter.ok_or_else(|| {
        clients
            .bundle_minter_error
            .map(str::to_owned)
            .unwrap_or_else(|| MINTER_NOT_CONFIGURED.to_owned())
    })?;
    client
        .mint_bundle_token(tenant_id, service.licences_app(), 60)
        .await
        .map_err(|error| format!("licences mint: {error}"))
}

/// Produce the sealed value for `service` from `source` — a minted licences envelope or the raw
/// BYO token — without writing any row yet. The value never leaves this process and is never
/// logged.
async fn seal_value(
    clients: MintClients<'_>,
    tenant_id: TenantId,
    tenant_slug: &str,
    service: UpstreamService,
    source: TokenSource,
) -> Result<(Vec<u8>, &'static str, Option<String>), String> {
    match source {
        TokenSource::Mint => {
            let minted = mint_token(clients, tenant_id, tenant_slug, service).await?;
            let expires_at = minted.expires_at.clone();
            let envelope = json!({
                "token": minted.token,
                "expires_at": expires_at,
                "source": "licences",
                "licence_id": minted.license_id,
            });
            let bytes = serde_json::to_vec(&envelope)
                .map_err(|error| format!("encode the minted envelope: {error}"))?;
            Ok((bytes, "licences", Some(expires_at)))
        }
        TokenSource::Byo(raw) => {
            if raw.is_empty() {
                return Err("the token read from stdin is empty".to_owned());
            }
            Ok((raw, "byo", None))
        }
    }
}

/// How [`write_managed_rows`] treats an existing sealed row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WritePolicy {
    /// Explicit admin fill: rotate or create every managed row.
    All,
    /// Refresh: rotate an existing minted envelope and create an absent row; leave a raw BYO
    /// row byte-identical and report it skipped.
    MintedOrAbsent,
}

/// Write `value` to every managed secret row of a service in one tenant transaction.
///
/// Returns `(written, skipped)`: the rows rotated or created, and the existing raw rows left
/// alone under [`WritePolicy::MintedOrAbsent`]. The transaction commits only after every eligible
/// row is written, so a failure never leaves a half-synchronised credential behind.
async fn write_managed_rows(
    pool: &PgPool,
    tenant_id: TenantId,
    names: &'static [&'static str],
    value: &[u8],
    policy: WritePolicy,
) -> Result<(Vec<&'static str>, Vec<&'static str>), String> {
    let mut tx = store::begin_scoped(pool, tenant_id)
        .await
        .map_err(|error| format!("begin the tenant transaction: {error}"))?;
    let mut written = Vec::new();
    let mut skipped = Vec::new();
    for &name in names {
        let existing: Option<(Uuid, i64)> =
            sqlx::query_as("SELECT id, version FROM secret WHERE tenant_id = $1 AND name = $2")
                .bind(tenant_id.as_uuid())
                .bind(name)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| format!("read the {name} secret: {error}"))?;
        match existing {
            Some((id, version)) => {
                if policy == WritePolicy::MintedOrAbsent {
                    let current = store::secret::open_named_tx(&mut tx, tenant_id, name)
                        .await
                        .map_err(|error| format!("open {name}: {error}"))?;
                    if !is_minted_envelope(&current) {
                        skipped.push(name);
                        continue;
                    }
                }
                let version = u64::try_from(version)
                    .ok()
                    .and_then(|value| Version::new(value).ok())
                    .ok_or_else(|| format!("the {name} secret carries an unusable version"))?;
                store::secret::rotate_secret_tx(&mut tx, tenant_id, id, version, value)
                    .await
                    .map_err(|error| format!("rotate {name}: {error}"))?;
                written.push(name);
            }
            None => {
                store::secret::create_secret_tx(&mut tx, tenant_id, name, value, "tenant")
                    .await
                    .map_err(|error| format!("create {name}: {error}"))?;
                written.push(name);
            }
        }
    }
    tx.commit()
        .await
        .map_err(|error| format!("commit the tenant secrets: {error}"))?;
    Ok((written, skipped))
}

/// Seal the tenant's token for `service`.
///
/// `clients` are the licences clients the deployment configured — `conveyor-bundle-minter`
/// for the bundle-held apps and `conveyor-channel` for the standalone `conveyor` app, never
/// the backend's credential. A [`TokenSource::Byo`] fill needs no client; a mint without the
/// one the service needs is refused before any HTTP call and before any row is written.
///
/// Every managed row for `service` — its canonical `<service>.token` row — is written or
/// rotated in one transaction. A row that already exists is rotated: the old value does not
/// survive, by design. The legacy alias rows are never written.
pub async fn fill(
    pool: &PgPool,
    clients: MintClients<'_>,
    tenant_slug: &str,
    service: UpstreamService,
    source: TokenSource,
) -> Result<Filled, String> {
    let tenant_id = store::tenants::id_by_slug(pool, tenant_slug)
        .await
        .map_err(|error| format!("read tenant {tenant_slug:?}: {error}"))?
        .ok_or_else(|| format!("no tenant {tenant_slug:?}"))?;

    let (value, source_name, expires_at) =
        seal_value(clients, tenant_id, tenant_slug, service, source).await?;
    let (written, _skipped) = write_managed_rows(
        pool,
        tenant_id,
        service.managed_secrets(),
        &value,
        WritePolicy::All,
    )
    .await?;
    Ok(Filled {
        secret: service.secret(),
        secrets: written,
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
    /// The minted licence-token rows left alone because their token is still fresh.
    pub kept: Vec<&'static str>,
    /// The rows that could not be refreshed, with the reason (never the token).
    pub failed: Vec<(&'static str, String)>,
}

/// Refresh every minted upstream secret the tenant already has (#1768).
///
/// Each service's managed row is refreshed only when it exists **and** its value is a
/// `source: "licences"` envelope; a BYO/raw row is never rewritten and a service with no minted
/// row is never minted. Only the canonical `<service>.token` row is managed: the legacy alias
/// rows (`inference.token`, `llm.token`, `laya.token`) were dropped by migration 0267 and are
/// never created or refreshed. The mint goes through the service's own licences app, so rotating
/// lean4 cannot touch inference.
///
/// The bundle-token mint has a hard 60-minute cap (`apps/licenses`' route accepts `ttl_minutes`
/// 1..=60), so the worker runs this every 15 minutes and re-mints those rows each tick. The
/// standalone `conveyor` licence token lives a day and is re-minted only when less than
/// [`LICENCE_TOKEN_REFRESH_WINDOW_SECS`] remains, so a fresh row is left byte-identical. A
/// refusal or transport failure is reported, not swallowed and not retried here: the next
/// schedule tick is the retry.
pub async fn refresh_minted_tokens(
    pool: &PgPool,
    clients: MintClients<'_>,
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
    let now = Utc::now();
    for service in UpstreamService::ALL {
        let names = service.managed_secrets();
        let mut minted: Vec<&'static str> = Vec::new();
        let mut raw: Vec<&'static str> = Vec::new();
        let mut minted_value: Option<Vec<u8>> = None;
        let mut read_failed = false;
        for &name in names {
            match read_secret(pool, tenant, name).await {
                Ok(Some(value)) => {
                    if is_minted_envelope(&value) {
                        minted.push(name);
                        if minted_value.is_none() {
                            minted_value = Some(value);
                        }
                    } else {
                        raw.push(name);
                    }
                }
                // Absent: a service with no canonical row at all is never used or minted.
                Ok(None) => {}
                Err(error) => {
                    report.failed.push((name, error));
                    read_failed = true;
                }
            }
        }
        if read_failed {
            continue;
        }
        report.skipped.extend(raw);
        if minted.is_empty() {
            continue;
        }
        if service.uses_active_licence()
            && minted_value
                .as_deref()
                .and_then(envelope_expires_at)
                .is_some_and(|expires_at| {
                    (expires_at - now).num_seconds() > LICENCE_TOKEN_REFRESH_WINDOW_SECS
                })
        {
            report.kept.extend(minted);
            continue;
        }
        let (value, source_name, expires_at) =
            match seal_value(clients, tenant, &slug, service, TokenSource::Mint).await {
                Ok(sealed) => sealed,
                Err(error) => {
                    report.failed.push((service.secret(), error));
                    continue;
                }
            };
        match write_managed_rows(pool, tenant, names, &value, WritePolicy::MintedOrAbsent).await {
            Ok((written, skipped_now)) => {
                for name in skipped_now {
                    if !report.skipped.contains(&name) {
                        report.skipped.push(name);
                    }
                }
                if !written.is_empty() {
                    report.refreshed.push(Filled {
                        secret: service.secret(),
                        secrets: written,
                        source: source_name,
                        expires_at,
                    });
                }
            }
            Err(error) => report.failed.push((service.secret(), error)),
        }
    }
    report
}

/// The `expires_at` a minted envelope carries, when it parses as RFC 3339. An unreadable
/// expiry is `None`, so the caller re-mints rather than trusting it.
fn envelope_expires_at(value: &[u8]) -> Option<DateTime<Utc>> {
    let document: Value = serde_json::from_slice(value).ok()?;
    let raw = document.get("expires_at")?.as_str()?;
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|at| at.with_timezone(&Utc))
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

    /// Each upstream names the sealed row its binding will read, the licences app the mint
    /// presents and its mint route. The two licence-gated estates (speech, strata_rag) are here
    /// because the shared `licence.token` is the wrong app for them. The service_endpoint
    /// secrets (`tts`, `asr`, `vlm`, `ocr`) all mint on the active `conveyor` licence alongside
    /// `image_gen`, while the legacy `speech` row keeps its `speech` app and bundle-token route.
    #[test]
    fn each_upstream_names_its_secret_and_app() {
        for (service, secret, app, active) in [
            (UpstreamService::Laya, "decision_model.token", "laya", false),
            (
                UpstreamService::Inference,
                "llm_medium.token",
                "inference-router",
                false,
            ),
            (UpstreamService::Speech, "speech.token", "speech", false),
            (
                UpstreamService::Strata,
                "strata_rag.token",
                "strata-rag",
                false,
            ),
            (
                UpstreamService::StrataIngest,
                "strata_ingest.token",
                "strata-ingest",
                false,
            ),
            (UpstreamService::Lean4, "lean4.token", "lean4-prover", false),
            (
                UpstreamService::ImageGen,
                "image_gen.token",
                "conveyor",
                true,
            ),
            (UpstreamService::Tts, "tts.token", "conveyor", true),
            (UpstreamService::Asr, "asr.token", "conveyor", true),
            (UpstreamService::Vlm, "vlm.token", "conveyor", true),
            (UpstreamService::Ocr, "ocr.token", "conveyor", true),
        ] {
            assert_eq!(service.secret(), secret);
            assert_eq!(service.managed_secrets(), &[secret][..]);
            assert_eq!(service.licences_app(), app);
            assert_eq!(service.uses_active_licence(), active, "{service:?}");
        }
        // Every variant the refresh walks is in the table above: a new service cannot be added
        // to ALL and skipped by this check.
        assert_eq!(UpstreamService::ALL.len(), 11);
        assert_eq!(
            UpstreamService::ALL,
            [
                UpstreamService::Laya,
                UpstreamService::Inference,
                UpstreamService::Speech,
                UpstreamService::Strata,
                UpstreamService::StrataIngest,
                UpstreamService::Lean4,
                UpstreamService::ImageGen,
                UpstreamService::Tts,
                UpstreamService::Asr,
                UpstreamService::Vlm,
                UpstreamService::Ocr,
            ]
        );
    }

    /// @verify=TSF2.5.1 — the refresh manages `strata_ingest.token` for app `strata-ingest`.
    #[test]
    fn strata_ingest_is_managed_by_the_refresh() {
        assert_eq!(
            UpstreamService::StrataIngest.secret(),
            "strata_ingest.token"
        );
        assert_eq!(
            UpstreamService::StrataIngest.managed_secrets(),
            &["strata_ingest.token"][..]
        );
        assert_eq!(
            UpstreamService::StrataIngest.licences_app(),
            "strata-ingest"
        );
        assert!(
            !UpstreamService::StrataIngest.uses_active_licence(),
            "strata-ingest is a bundle-held app, not the standalone conveyor licence"
        );
        assert!(
            UpstreamService::ALL.contains(&UpstreamService::StrataIngest),
            "the refresh loop walks ALL"
        );
    }

    /// The admin CLI accepts the four new service names and keeps the legacy `speech` name.
    #[test]
    fn cli_value_names_include_the_new_services() {
        use clap::ValueEnum;
        for (raw, expected) in [
            ("tts", UpstreamService::Tts),
            ("asr", UpstreamService::Asr),
            ("vlm", UpstreamService::Vlm),
            ("ocr", UpstreamService::Ocr),
            ("speech", UpstreamService::Speech),
        ] {
            assert_eq!(
                UpstreamService::from_str(raw, false).expect("a known service name"),
                expected,
                "{raw}"
            );
        }
        assert!(UpstreamService::from_str("not-a-service", false).is_err());
    }
}
