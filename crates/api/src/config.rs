//! Server configuration from an injectable lookup, so tests do not mutate the process
//! environment.
//!
//! ⚠️ The `DATABASE_*` defaults point at the compose stack (CONTRACT §10) and carry the
//! LOCAL DEVELOPMENT passwords from `scripts/db-roles.sql`. The default exists so
//! `cargo run -p conveyor-server -- migrate` works on a fresh checkout without a shell full of
//! exports. Outside development [`Config::database_url_for`] refuses it: a deployed process that
//! lost a variable stops instead of dialling a database it was never given.

use std::collections::BTreeMap;
use std::net::SocketAddr;

use conveyor_auth::{AuthConfig, AuthConfigError};

/// The app binds this unless `BIND_ADDR` says otherwise (CONTRACT §10).
pub const DEFAULT_BIND_ADDR: &str = "0.0.0.0:8930";

/// The runtime role through pgbouncer (transaction pooling).
pub const DEFAULT_RUNTIME_URL: &str =
    "postgres://conveyor_runtime:conveyor_runtime_dev@127.0.0.1:6439/conveyor_dev";

/// The migration role, direct to Postgres. The migrator takes a SESSION advisory lock,
/// which cannot exclude a second replica through a transaction pooler.
pub const DEFAULT_MIGRATE_URL: &str =
    "postgres://conveyor_migrate:conveyor_migrate_dev@127.0.0.1:5439/conveyor_dev";

/// The runtime role, direct: `LISTEN` is session-scoped (S02b uses this for the SSE
/// doorbell), and pgbouncer returns the connection between statements.
pub const DEFAULT_LISTEN_URL: &str =
    "postgres://conveyor_runtime:conveyor_runtime_dev@127.0.0.1:5439/conveyor_dev";

/// Why the configuration is unusable.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    /// A cross-field auth rule failed.
    #[error("{0}")]
    Auth(#[from] AuthConfigError),
    /// A variable is present but malformed.
    #[error("{name} is invalid: {reason}")]
    Invalid { name: &'static str, reason: String },
    /// A deployed process was not given this variable.
    #[error("{name} is not set: outside development there is no default database")]
    Missing { name: &'static str },
}

/// The connections one conveyor process opens. All of them reach the service's ONE database;
/// they differ in the role and in whether the pooler sits between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatabaseConnection {
    /// `DATABASE_URL` — the runtime role through pgbouncer.
    Runtime,
    /// `DATABASE_MIGRATE_URL` — the owner, direct.
    Migrate,
    /// `DATABASE_LISTEN_URL` — the runtime role, direct.
    Listen,
}

impl DatabaseConnection {
    const ALL: [Self; 3] = [Self::Runtime, Self::Migrate, Self::Listen];

    fn variable(self) -> &'static str {
        match self {
            Self::Runtime => "DATABASE_URL",
            Self::Migrate => "DATABASE_MIGRATE_URL",
            Self::Listen => "DATABASE_LISTEN_URL",
        }
    }

    fn development_default(self) -> &'static str {
        match self {
            Self::Runtime => DEFAULT_RUNTIME_URL,
            Self::Migrate => DEFAULT_MIGRATE_URL,
            Self::Listen => DEFAULT_LISTEN_URL,
        }
    }
}

/// The database and role a URL names. The URL itself carries a password, so a parse failure
/// reports the variable and never the value.
fn database_and_role(
    connection: DatabaseConnection,
    url: &str,
) -> Result<(String, String), ConfigError> {
    let invalid = |reason: &str| ConfigError::Invalid {
        name: connection.variable(),
        reason: reason.to_owned(),
    };
    let options: sqlx::postgres::PgConnectOptions = url
        .trim()
        .parse()
        .map_err(|_| invalid("it is not a Postgres URL"))?;
    let database = options
        .get_database()
        .filter(|name| !name.is_empty())
        .ok_or_else(|| invalid("it names no database"))?;
    Ok((database.to_owned(), options.get_username().to_owned()))
}

/// A configuration value that must never reach a log line.
///
/// `Config` derives `Debug` and is printed by startup diagnostics; a client secret stored as
/// a bare `String` would be one `{config:?}` away from a log. The inner value is reachable
/// only through [`Secret::expose`], which is called exactly where a client is built.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// The value.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// True when the value is empty after trimming.
    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// The resolved Telegram sender settings for signup notifications (conveyor#2441 P3).
///
/// `Debug` redacts the bot token: the token is a path segment of the Bot API URL, so any
/// log line carrying it would leak a credential.
#[derive(Clone)]
pub struct SignupTelegramConfig {
    /// `CONVEYOR_SIGNUP_TELEGRAM_BOT_TOKEN` — @nonagenticaibot's token.
    pub bot_token: String,
    /// `CONVEYOR_SIGNUP_TELEGRAM_CHAT_ID`.
    pub chat_id: String,
    /// `CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID`, parsed.
    pub thread_id: i64,
    /// `CONVEYOR_SIGNUP_TELEGRAM_API_URL`.
    pub api_base: String,
}

impl std::fmt::Debug for SignupTelegramConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignupTelegramConfig")
            .field("chat_id", &self.chat_id)
            .field("thread_id", &self.thread_id)
            .field("api_base", &self.api_base)
            .field("bot_token", &"<redacted>")
            .finish()
    }
}

/// Everything a process needs.
#[derive(Clone, Debug)]
pub struct Config {
    /// `APP_ENV`, normalised (trimmed + ASCII lowercase). Anything that is not an explicit
    /// development/test value is treated as production.
    pub app_env: String,
    /// `BIND_ADDR`.
    pub bind_addr: SocketAddr,
    /// `DATABASE_URL` — runtime through pgbouncer.
    pub database_url: String,
    /// `DATABASE_MIGRATE_URL` — owner, direct.
    pub database_migrate_url: String,
    /// `DATABASE_LISTEN_URL` — runtime, direct.
    pub database_listen_url: String,
    /// `CONVEYOR_*`.
    pub auth: AuthConfig,
    /// `CONVEYOR_GAME_HOSTS` — the normalised game host(s). A request on one of these is
    /// served the Bevy game tree only; empty means the game host is not configured.
    pub game_hosts: Vec<String>,
    /// `CONVEYOR_GAME_PUBLIC_URL` — the canonical game origin the operator `/walk/*` 308
    /// points at. Derived as `https://<first game host>` when unset; never read from the
    /// request `Host`, so the redirect cannot be pointed at another origin.
    pub game_public_url: Option<String>,
    /// `CONVEYOR_WALK_HOSTS` — the normalised cluster-reachable walk origin host(s). A request
    /// on one of these serves the baked walk SPA (`<root>/walk`) at the root and answers
    /// `/config.json` with the walk client (`CONVEYOR_GAME_OIDC_CLIENT_ID`), so a job pod can
    /// drive the walk against the deployed app without the public game host. Empty means the
    /// walk origin is off (fail-closed); a host may not be both a game host and a walk host.
    pub walk_hosts: Vec<String>,
    /// `LICENCES_BASE_URL` (S02b's licence.sync).
    pub licences_base_url: Option<String>,
    /// `CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL` — the operator-configured in-cluster
    /// inference-router base URL (`*.svc.cluster.local`, plain http), validated at boot
    /// (conveyor#3769 P5). Invalid fails boot naming the variable.
    pub internal_inference_router_url: Option<String>,
    /// `APP_KEY`; the licence is looked up for this application.
    pub app_key: String,
    /// `SERVICE_TOKEN_URL` — the secure-apps token endpoint the S2S credential mints from.
    pub service_token_url: Option<String>,
    /// `SERVICE_CLIENT_ID` — `conveyor-backend`.
    pub service_client_id: Option<String>,
    /// `SERVICE_CLIENT_SECRET` — the secure-apps client secret.
    pub service_client_secret: Option<Secret>,
    /// `BUNDLE_MINTER_CLIENT_ID` — the platform-owned `conveyor-bundle-minter`, the only client
    /// the licences mint route accepts a request from.
    pub bundle_minter_client_id: Option<String>,
    /// `BUNDLE_MINTER_CLIENT_SECRET` — that client's secret.
    pub bundle_minter_client_secret: Option<Secret>,
    /// `CONVEYOR_SESSION_CLIENT_ID` — the session channel's client (`conveyor-channel`), which
    /// holds `license-manager` and mints on a standalone app licence (`POST /licenses/{id}/tokens`).
    pub session_client_id: Option<String>,
    /// `CONVEYOR_SESSION_CLIENT_SECRET` — that client's secret.
    pub session_client_secret: Option<Secret>,
    /// `PROVISIONING_BASE_URL` — the Platform wizard's provision call.
    pub provisioning_base_url: Option<String>,
    /// `BILLING_BASE_URL` — the cost/usage reads.
    pub billing_base_url: Option<String>,
    /// `KEYCLOAK_ADMIN_URL` — the public Keycloak host (realm `conveyor` lives there).
    pub keycloak_admin_url: Option<String>,
    /// `KEYCLOAK_ADMIN_REALM` — normally `conveyor`.
    pub keycloak_admin_realm: Option<String>,
    /// `KEYCLOAK_ADMIN_CLIENT_ID` — normally the realm's `conveyor-backend`.
    pub keycloak_admin_client_id: Option<String>,
    /// `KEYCLOAK_ADMIN_CLIENT_SECRET` — that client's secret.
    pub keycloak_admin_client_secret: Option<Secret>,
    /// `JOB_LEASE_SECS`.
    pub job_lease_secs: u64,
    /// `CONVEYOR_PUBLIC_TENANT` — the slug whose published rows the unauthenticated design
    /// site serves. Unset means the live window is closed: every live route answers 404.
    pub public_tenant: Option<String>,
    /// `CONVEYOR_PUBLIC_REPOSITORY` — the `owner/name` repository slug the public design site's
    /// live issue registry binds when the public tenant has more than one registered repository.
    pub public_repository: Option<String>,
    /// `CONVEYOR_DESIGN_PACK_ROOT` — the git-synced design-pack root the committed issue-registry
    /// fallback reads before the image site root when GitHub is not configured or unreachable.
    pub design_pack_root: Option<String>,
    /// `CONVEYOR_WEB_ROOT` — the site root the committed pack is read from. The live issue route
    /// serves live GitHub only; an unconfigured public binding names itself unconfigured.
    pub web_root: Option<String>,
    /// `CONVEYOR_GIT_SHA` — the commit the image was built from, carried by the live snapshot.
    pub git_sha: Option<String>,
    /// `CONVEYOR_BUILD_TIME` — when the image was built (RFC 3339), carried by the live snapshot
    /// so the page can mark its data stale against the deployed build (#867 / #782 P3.2).
    pub build_time: Option<String>,
    /// `CONVEYOR_DEPLOYED_DIGEST` — the serving image digest the deployment injected (#2310
    /// Design A). `GET /health` reports it publicly; unset is `None`: the route omits `digest`
    /// and a closure observation refuses, never a guessed digest.
    pub deployed_digest: Option<String>,
    /// `CONVEYOR_JOB_TOKEN_KEY` — the runner's HMAC key (32 bytes). Unset is fail-closed: no token
    /// can be minted or verified, so every job byte route answers 503 and a dispatch is a
    /// permanent failure rather than a guess at a default key (#144, ADR 0007 §Decision 4).
    pub job_token_key: Option<conveyor_auth::job_token::JobTokenKey>,
    /// `CONVEYOR_RUNNER_IMAGES` — `kind=image[,kind=image]`. The dispatch resolves a job's kind
    /// through this map; a key exists at most once, so one instruction kind selects exactly one
    /// image. A kind that is absent has no image and is refused, never defaulted.
    pub runner_images: BTreeMap<String, String>,
    /// `CONVEYOR_RUNNER_BASE_URL` — the in-cluster address a dispatched pod calls back on. Unset is
    /// fail-closed: an instruction without a callable base URL is never dispatched.
    pub runner_base_url: Option<String>,
    /// `GITHUB_READ_TOKEN` — the read-only GitHub token the standards record route reads
    /// (`crates/api/src/record.rs`); the live issue route uses the tenant's sealed repository
    /// credential instead, not this field. It is separate from the `publish.design` write token
    /// by design; unset is fail-soft: the standards record route serves its committed record
    /// marked stale rather than an invented answer.
    pub github_read_token: Option<Secret>,
    /// `CONVEYOR_GITHUB_API_BASE` — the GitHub API base; the tests point it at a stub.
    pub github_api_base: String,
    /// `CONVEYOR_SIGNUP_ENABLED` — master switch for the early-access signup routes (off by
    /// default, conveyor#2441 P3).
    pub signup_enabled: bool,
    /// `CONVEYOR_SIGNUP_TELEGRAM_BOT_TOKEN` — @nonagenticaibot's token (never logged).
    pub signup_telegram_bot_token: Option<Secret>,
    /// `CONVEYOR_SIGNUP_TELEGRAM_CHAT_ID`.
    pub signup_telegram_chat_id: Option<String>,
    /// `CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID` — the forum topic (validated at use).
    pub signup_telegram_thread_id: Option<String>,
    /// `CONVEYOR_SIGNUP_TELEGRAM_API_URL` — the Bot API base.
    pub signup_telegram_api_base: String,
    /// `CONVEYOR_SIGNUP_APPROVER_IDS` (or `TELEGRAM_GEORGE_USER_ID`) — the Telegram user ids
    /// allowed to decide through the Telegram door. Empty means the caller (chat-bridge) owns
    /// the sender check alone.
    pub signup_approver_ids: Vec<i64>,
    /// `CONVEYOR_SIGNUP_INTAKE_ISSUER` — issuer pin(s) accepted at the intake door.
    pub signup_intake_issuers: Vec<String>,
    /// `CONVEYOR_SIGNUP_INTAKE_AZP` — client id(s) accepted at the intake door.
    pub signup_intake_azp: Vec<String>,
    /// `CONVEYOR_SIGNUP_INTAKE_ROLE` — realm role required at the intake door.
    pub signup_intake_role: String,
    /// `CONVEYOR_SIGNUP_DECIDER_ISSUER` — issuer pin(s) accepted at the Telegram decision door.
    pub signup_decider_issuers: Vec<String>,
    /// `CONVEYOR_SIGNUP_DECIDER_AZP` — client id(s) accepted at the Telegram decision door.
    pub signup_decider_azp: Vec<String>,
    /// `CONVEYOR_SIGNUP_DECIDER_ROLE` — realm role required at the Telegram decision door.
    pub signup_decider_role: String,
    /// `CONVEYOR_SIGNUP_PUBLIC_URL` — the origin of the "Open in conveyor" deep link.
    pub signup_public_url: Option<String>,
    /// `CONVEYOR_SIGNUP_QUEUE_MAX_PENDING` — pending rows past which intake refuses.
    pub signup_queue_max_pending: i64,
    /// `CONVEYOR_ADMIN_DOOR_ISSUER` — issuer pin(s) for the portal-admin service token.
    pub admin_door_issuers: Vec<String>,
    /// `CONVEYOR_ADMIN_DOOR_AZP` — client id(s) accepted at the portal-admin service door.
    pub admin_door_azp: Vec<String>,
    /// `CONVEYOR_ADMIN_DOOR_ROLE` — realm role the service token must hold.
    pub admin_door_role: String,
    /// `CONVEYOR_ADMIN_USER_ISSUER` — issuer pin(s) for the forwarded portal administrator JWT.
    pub admin_user_issuers: Vec<String>,
    /// `CONVEYOR_ADMIN_USER_ROLES` — portal realm roles accepted for the forwarded human.
    pub admin_user_roles: Vec<String>,
}

impl Config {
    /// Read the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// The build identity the HTTP door hands to an action that reports it (#1317).
    ///
    /// The same two facts `from_lookup` parsed from the image environment, in the action
    /// surface's type. Unset variables stay `None` here as they do there — never a default.
    pub fn build_identity(&self) -> conveyor_actions::build::BuildIdentity {
        conveyor_actions::build::BuildIdentity {
            git_sha: self.git_sha.clone(),
            build_time: self.build_time.clone(),
        }
    }

    /// The integration credentials the HTTP door hands to an action (#1480).
    ///
    /// The same `GITHUB_READ_TOKEN` the standards record route reads (`crates/api/src/record.rs`),
    /// in the action surface's type; the live issue route does not read it — tenant repository
    /// reads use the sealed repository credential. The token is exposed here, at the client
    /// boundary, and never logged: the action's `IntegrationSources` redacts it in `Debug`.
    pub fn integration_sources(&self) -> conveyor_actions::sources::IntegrationSources {
        conveyor_actions::sources::IntegrationSources {
            github_read_token: self
                .github_read_token
                .as_ref()
                .map(|secret| secret.expose().to_owned()),
            github_api_base: self.github_api_base.clone(),
        }
    }

    /// Testable core. Empty values count as unset.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        // Normalise once, here: trim + ASCII lowercase. Every check below is a fail-closed
        // allowlist (`is_development_env`), so `Production`, ` production `, `staging` and an
        // empty value are all production.
        let app_env = get("APP_ENV").unwrap_or_else(|| "development".into());
        let app_env = app_env.trim().to_ascii_lowercase();
        let bind_raw = get("BIND_ADDR").unwrap_or_else(|| DEFAULT_BIND_ADDR.into());
        let bind_addr = bind_raw
            .trim()
            .parse()
            .map_err(|e: std::net::AddrParseError| ConfigError::Invalid {
                name: "BIND_ADDR",
                reason: format!("{e} (expected host:port, e.g. 0.0.0.0:8930)"),
            })?;
        let job_lease_secs = match get("JOB_LEASE_SECS") {
            None => 60,
            Some(raw) => raw
                .trim()
                .parse::<u64>()
                .map_err(|e: std::num::ParseIntError| ConfigError::Invalid {
                    name: "JOB_LEASE_SECS",
                    reason: e.to_string(),
                })?
                .max(1),
        };
        let keycloak_admin_url = get("KEYCLOAK_ADMIN_URL");
        let signup_enabled = match get("CONVEYOR_SIGNUP_ENABLED") {
            None => false,
            Some(raw) => parse_signup_bool(&raw)?,
        };
        let approver_env = if get("CONVEYOR_SIGNUP_APPROVER_IDS").is_some() {
            "CONVEYOR_SIGNUP_APPROVER_IDS"
        } else {
            "TELEGRAM_GEORGE_USER_ID"
        };
        let signup_approver_ids = parse_approver_ids(
            approver_env,
            get("CONVEYOR_SIGNUP_APPROVER_IDS").or_else(|| get("TELEGRAM_GEORGE_USER_ID")),
        )?;
        let secure_apps_issuer = keycloak_admin_url
            .as_deref()
            .map(|base| format!("{}/realms/secure-apps", base.trim().trim_end_matches('/')));
        let signup_intake_issuers = parse_issuers(
            get("CONVEYOR_SIGNUP_INTAKE_ISSUER"),
            secure_apps_issuer.clone(),
        );
        let signup_decider_issuers =
            parse_issuers(get("CONVEYOR_SIGNUP_DECIDER_ISSUER"), secure_apps_issuer);
        let signup_intake_azp = parse_azp(get("CONVEYOR_SIGNUP_INTAKE_AZP"), "fr-signup-intake");
        let signup_decider_azp = parse_azp(
            get("CONVEYOR_SIGNUP_DECIDER_AZP"),
            "chat-bridge-signup-decider-fr",
        );
        let signup_intake_role = get("CONVEYOR_SIGNUP_INTAKE_ROLE")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "fr-signup-intake".to_owned());
        let signup_decider_role = get("CONVEYOR_SIGNUP_DECIDER_ROLE")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "fr-signup-decide".to_owned());
        let signup_public_url = get("CONVEYOR_SIGNUP_PUBLIC_URL")
            .map(|value| value.trim().trim_end_matches('/').to_owned())
            .filter(|value| !value.is_empty());
        let signup_queue_max_pending = get("CONVEYOR_SIGNUP_QUEUE_MAX_PENDING")
            .and_then(|value| value.trim().parse::<i64>().ok())
            .filter(|value| *value >= 1)
            .unwrap_or(500);
        let signup_telegram_api_base = get("CONVEYOR_SIGNUP_TELEGRAM_API_URL")
            .unwrap_or_else(|| "https://api.telegram.org".to_owned())
            .trim()
            .trim_end_matches('/')
            .to_owned();
        let admin_door_issuers = parse_issuers(get("CONVEYOR_ADMIN_DOOR_ISSUER"), None);
        let admin_door_azp = parse_values(get("CONVEYOR_ADMIN_DOOR_AZP"));
        let admin_door_role = get("CONVEYOR_ADMIN_DOOR_ROLE")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_default();
        let admin_user_issuers = parse_issuers(get("CONVEYOR_ADMIN_USER_ISSUER"), None);
        let admin_user_roles = {
            let configured = parse_values(get("CONVEYOR_ADMIN_USER_ROLES"));
            if configured.is_empty() {
                vec!["platform-admin".to_owned(), "super_admin".to_owned()]
            } else {
                configured
            }
        };
        Ok(Self {
            app_env,
            bind_addr,
            database_url: get("DATABASE_URL").unwrap_or_else(|| DEFAULT_RUNTIME_URL.into()),
            database_migrate_url: get("DATABASE_MIGRATE_URL")
                .unwrap_or_else(|| DEFAULT_MIGRATE_URL.into()),
            database_listen_url: get("DATABASE_LISTEN_URL")
                .unwrap_or_else(|| DEFAULT_LISTEN_URL.into()),
            auth: AuthConfig::from_lookup(get)?,
            game_hosts: parse_hosts(get("CONVEYOR_GAME_HOSTS")),
            walk_hosts: parse_hosts(get("CONVEYOR_WALK_HOSTS")),
            game_public_url: game_public_url(
                get("CONVEYOR_GAME_PUBLIC_URL"),
                get("CONVEYOR_GAME_HOSTS"),
            ),
            licences_base_url: get("LICENCES_BASE_URL"),
            internal_inference_router_url: match get("CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL") {
                None => None,
                Some(raw) => Some(
                    conveyor_actions::service_endpoint::attribution::validate_internal_router_url(
                        &raw,
                    )
                    .map_err(|reason| ConfigError::Invalid {
                        name: "CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL",
                        reason,
                    })?,
                ),
            },
            app_key: get("APP_KEY").unwrap_or_else(|| "conveyor".into()),
            service_token_url: get("SERVICE_TOKEN_URL"),
            service_client_id: get("SERVICE_CLIENT_ID"),
            service_client_secret: get("SERVICE_CLIENT_SECRET").map(Secret),
            bundle_minter_client_id: get("BUNDLE_MINTER_CLIENT_ID"),
            bundle_minter_client_secret: get("BUNDLE_MINTER_CLIENT_SECRET").map(Secret),
            session_client_id: get("CONVEYOR_SESSION_CLIENT_ID"),
            session_client_secret: get("CONVEYOR_SESSION_CLIENT_SECRET").map(Secret),
            provisioning_base_url: get("PROVISIONING_BASE_URL"),
            billing_base_url: get("BILLING_BASE_URL"),
            keycloak_admin_url,
            keycloak_admin_realm: get("KEYCLOAK_ADMIN_REALM"),
            keycloak_admin_client_id: get("KEYCLOAK_ADMIN_CLIENT_ID"),
            keycloak_admin_client_secret: get("KEYCLOAK_ADMIN_CLIENT_SECRET").map(Secret),
            job_lease_secs,
            public_tenant: get("CONVEYOR_PUBLIC_TENANT"),
            public_repository: get("CONVEYOR_PUBLIC_REPOSITORY"),
            design_pack_root: get("CONVEYOR_DESIGN_PACK_ROOT")
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            web_root: get("CONVEYOR_WEB_ROOT"),
            git_sha: get("CONVEYOR_GIT_SHA"),
            build_time: get("CONVEYOR_BUILD_TIME"),
            deployed_digest: get("CONVEYOR_DEPLOYED_DIGEST")
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            job_token_key: match get("CONVEYOR_JOB_TOKEN_KEY") {
                None => None,
                Some(raw) => Some(conveyor_auth::job_token::JobTokenKey::parse(&raw).map_err(
                    |error| ConfigError::Invalid {
                        name: "CONVEYOR_JOB_TOKEN_KEY",
                        reason: error.to_string(),
                    },
                )?),
            },
            runner_images: parse_runner_images(get("CONVEYOR_RUNNER_IMAGES"))?,
            runner_base_url: get("CONVEYOR_RUNNER_BASE_URL"),
            github_read_token: get("GITHUB_READ_TOKEN").map(Secret),
            github_api_base: get("CONVEYOR_GITHUB_API_BASE")
                .unwrap_or_else(|| "https://api.github.com".into()),
            signup_enabled,
            signup_telegram_bot_token: get("CONVEYOR_SIGNUP_TELEGRAM_BOT_TOKEN").map(Secret),
            signup_telegram_chat_id: get("CONVEYOR_SIGNUP_TELEGRAM_CHAT_ID")
                .map(|value| value.trim().to_owned()),
            signup_telegram_thread_id: get("CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID")
                .map(|value| value.trim().to_owned()),
            signup_telegram_api_base,
            signup_approver_ids,
            signup_intake_issuers,
            signup_intake_azp,
            signup_intake_role,
            signup_decider_issuers,
            signup_decider_azp,
            signup_decider_role,
            signup_public_url,
            signup_queue_max_pending,
            admin_door_issuers,
            admin_door_azp,
            admin_door_role,
            admin_user_issuers,
            admin_user_roles,
        })
    }

    /// The resolved Telegram sender settings, or `None` when any required setting is absent or
    /// the thread id is not an integer.
    pub fn signup_telegram_config(&self) -> Option<SignupTelegramConfig> {
        let bot_token = self
            .signup_telegram_bot_token
            .as_ref()?
            .expose()
            .trim()
            .to_owned();
        if bot_token.is_empty() {
            return None;
        }
        let chat_id = self.signup_telegram_chat_id.as_deref()?.trim().to_owned();
        if chat_id.is_empty() {
            return None;
        }
        let thread_id = self
            .signup_telegram_thread_id
            .as_deref()?
            .trim()
            .parse::<i64>()
            .ok()?;
        Some(SignupTelegramConfig {
            bot_token,
            chat_id,
            thread_id,
            api_base: self.signup_telegram_api_base.clone(),
        })
    }

    /// The image a job of `kind` runs in, when the deployment configured one.
    pub fn runner_image(&self, kind: &str) -> Option<&str> {
        self.runner_images.get(kind).map(String::as_str)
    }

    /// The secure-apps credential (`conveyor-backend`). `Err` names the missing setting —
    /// the Platform route turns it into a `503` that says which variable is absent.
    pub fn service_credentials(
        &self,
    ) -> Result<conveyor_auth::ClientCredentials, conveyor_auth::TokenError> {
        conveyor_auth::ClientCredentials::new(
            self.service_token_url.as_deref().unwrap_or_default(),
            self.service_client_id.as_deref().unwrap_or_default(),
            self.service_client_secret
                .as_ref()
                .map(Secret::expose)
                .unwrap_or_default(),
        )
    }

    /// The mint's own credential (`conveyor-bundle-minter`), or the name of the setting it is
    /// missing.
    ///
    /// The mint must **not** authenticate as the backend: the licences mint route is owner-scoped
    /// and `conveyor-backend`'s `api_client` row belongs to `fr`, so a role grant alone would still
    /// be refused. A missing setting is the error — never a fallback to
    /// [`Self::service_credentials`], which would seal a token nobody asked for.
    pub fn bundle_minter_credentials(&self) -> Result<conveyor_auth::ClientCredentials, String> {
        let missing = |name: &str| format!("bundle minter credential not configured: {name}");
        let client_id = self
            .bundle_minter_client_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing("BUNDLE_MINTER_CLIENT_ID"))?;
        let secret = self
            .bundle_minter_client_secret
            .as_ref()
            .map(Secret::expose)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing("BUNDLE_MINTER_CLIENT_SECRET"))?;
        conveyor_auth::ClientCredentials::new(
            self.service_token_url.as_deref().unwrap_or_default(),
            client_id,
            secret,
        )
        .map_err(|error| format!("bundle minter credential: {error}"))
    }

    /// The session channel's credential (`conveyor-channel`), or the name of the setting it is
    /// missing.
    ///
    /// Used to mint a standalone app licence's token (`POST /licenses/{id}/tokens`): the client
    /// holds `license-manager` and its owner issues the `conveyor` app. A missing setting is the
    /// error — never a fallback to [`Self::service_credentials`], which does not hold the mint
    /// role.
    pub fn session_client_credentials(&self) -> Result<conveyor_auth::ClientCredentials, String> {
        let missing = |name: &str| format!("session client credential not configured: {name}");
        let client_id = self
            .session_client_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing("CONVEYOR_SESSION_CLIENT_ID"))?;
        let secret = self
            .session_client_secret
            .as_ref()
            .map(Secret::expose)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing("CONVEYOR_SESSION_CLIENT_SECRET"))?;
        conveyor_auth::ClientCredentials::new(
            self.service_token_url.as_deref().unwrap_or_default(),
            client_id,
            secret,
        )
        .map_err(|error| format!("session client credential: {error}"))
    }

    /// The realm-`conveyor` admin credential. Its token endpoint is derived from the realm
    /// name, so one setting (`KEYCLOAK_ADMIN_REALM`) cannot drift from the other.
    pub fn keycloak_admin_credentials(
        &self,
    ) -> Result<conveyor_auth::ClientCredentials, conveyor_auth::TokenError> {
        use conveyor_auth::TokenError;
        let base = self
            .keycloak_admin_url
            .as_deref()
            .unwrap_or_default()
            .trim()
            .trim_end_matches('/');
        if base.is_empty() {
            return Err(TokenError::Unconfigured("KEYCLOAK_ADMIN_URL"));
        }
        let realm = self
            .keycloak_admin_realm
            .as_deref()
            .unwrap_or("conveyor")
            .trim();
        if realm.is_empty() {
            return Err(TokenError::Unconfigured("KEYCLOAK_ADMIN_REALM"));
        }
        let client_id = self
            .keycloak_admin_client_id
            .as_deref()
            .unwrap_or_default()
            .trim();
        if client_id.is_empty() {
            return Err(TokenError::Unconfigured("KEYCLOAK_ADMIN_CLIENT_ID"));
        }
        let token_url = format!("{base}/realms/{realm}/protocol/openid-connect/token");
        conveyor_auth::ClientCredentials::new(
            &token_url,
            client_id,
            self.keycloak_admin_client_secret
                .as_ref()
                .map(Secret::expose)
                .unwrap_or_default(),
        )
    }

    /// The rules a SERVING process must satisfy. `migrate` and `worker` do not authenticate
    /// a request, so they must not be blocked by an auth setting (a migration on a box with
    /// no OIDC issuer is legitimate).
    pub fn validate_auth(&self) -> Result<(), ConfigError> {
        self.auth
            .validate(&self.app_env)
            .map_err(ConfigError::from)?;
        // The game and walk host surfaces and their client are one feature: a host without a
        // client id would serve a walk whose /config.json cannot start a sign-in, and a client
        // id without a host would silently widen the azp allowlist for no deployed surface.
        // Fail closed.
        let any_walk_host = !self.game_hosts.is_empty() || !self.walk_hosts.is_empty();
        match (any_walk_host, self.auth.oidc_game_client_id.is_some()) {
            (true, false) => {
                return Err(ConfigError::Invalid {
                    name: "CONVEYOR_GAME_OIDC_CLIENT_ID",
                    reason: "CONVEYOR_GAME_HOSTS/CONVEYOR_WALK_HOSTS is set but no game client \
                             id is configured"
                        .into(),
                });
            }
            (false, true) => {
                return Err(ConfigError::Invalid {
                    name: "CONVEYOR_GAME_HOSTS",
                    reason: "CONVEYOR_GAME_OIDC_CLIENT_ID is set but no game or walk host is \
                             configured"
                        .into(),
                });
            }
            _ => {}
        }
        // One host cannot be two applications: the game tree and the walk SPA are distinct, so
        // the dispatch would be ambiguous. Fail closed rather than pick one silently.
        if let Some(host) = self
            .walk_hosts
            .iter()
            .find(|host| self.game_hosts.contains(host))
        {
            return Err(ConfigError::Invalid {
                name: "CONVEYOR_WALK_HOSTS",
                reason: format!("{host} is both a game host and a walk host"),
            });
        }
        Ok(())
    }

    /// True when `host` (a `Host` header or a configured value) is one of the game hosts.
    pub fn is_game_host(&self, host: &str) -> bool {
        let host = normalize_host(host);
        !host.is_empty() && self.game_hosts.iter().any(|configured| configured == &host)
    }

    /// True when `host` (a `Host` header or a configured value) is one of the walk hosts.
    pub fn is_walk_host(&self, host: &str) -> bool {
        let host = normalize_host(host);
        !host.is_empty() && self.walk_hosts.iter().any(|configured| configured == &host)
    }

    /// The game/walk client id `/config.json` answers on the game and walk hosts.
    pub fn game_client_id(&self) -> Option<&str> {
        self.auth.oidc_game_client_id.as_deref()
    }

    /// The URL for one connection, refused unless it is this service's own (CON-07: one service =
    /// one database = one database user).
    ///
    /// Outside development: the variable must be set (the compose default is a refusal, whether
    /// it was inherited or typed), every connection this process was given must name the same
    /// database, and the runtime must not run as the migration owner, whose rights bypass the
    /// grants that keep the ledgers append-only. A variable the process was not given is judged
    /// only when it is asked for: the migrate container carries one URL, not three.
    pub fn database_url_for(&self, connection: DatabaseConnection) -> Result<&str, ConfigError> {
        let url = self.raw_database_url(connection);
        if !self.is_production() {
            return Ok(url);
        }
        if url == connection.development_default() {
            return Err(ConfigError::Missing {
                name: connection.variable(),
            });
        }
        let (database, role) = database_and_role(connection, url)?;
        for other in DatabaseConnection::ALL {
            let other_url = self.raw_database_url(other);
            if other == connection || other_url == other.development_default() {
                continue;
            }
            let (other_database, other_role) = database_and_role(other, other_url)?;
            if other_database != database {
                return Err(ConfigError::Invalid {
                    name: connection.variable(),
                    reason: format!(
                        "it names database {database:?} and {} names {other_database:?}; one \
                         service has one database",
                        other.variable()
                    ),
                });
            }
            let owner_and_runtime = matches!(
                (connection, other),
                (DatabaseConnection::Runtime, DatabaseConnection::Migrate)
                    | (DatabaseConnection::Migrate, DatabaseConnection::Runtime)
            );
            if owner_and_runtime && other_role == role {
                return Err(ConfigError::Invalid {
                    name: connection.variable(),
                    reason: format!(
                        "it connects as {role:?}, the role {} uses; the runtime never runs as \
                         the migration owner",
                        other.variable()
                    ),
                });
            }
        }
        Ok(url)
    }

    fn raw_database_url(&self, connection: DatabaseConnection) -> &str {
        match connection {
            DatabaseConnection::Runtime => &self.database_url,
            DatabaseConnection::Migrate => &self.database_migrate_url,
            DatabaseConnection::Listen => &self.database_listen_url,
        }
    }

    /// True unless `APP_ENV` is an explicit development/test value
    /// (`development`, `dev`, `test`, `local`).
    ///
    /// Fail-closed on purpose: `APP_ENV=Production` is production too, so a capitalisation or
    /// spelling difference cannot enable development authentication.
    pub fn is_production(&self) -> bool {
        !conveyor_auth::is_development_env(&self.app_env)
    }
}

/// Canonicalise a `Host` header or configured host: trim, ASCII-lowercase, strip a numeric
/// port, strip a trailing dot. Handles `[v6]:port`; a bare IPv6 literal keeps its colons.
pub(crate) fn normalize_host(raw: &str) -> String {
    let host = raw.trim().to_ascii_lowercase();
    if let Some(rest) = host.strip_prefix('[')
        && let Some(end) = rest.find(']')
    {
        return rest[..end].trim_end_matches('.').to_owned();
    }
    let host = if host.matches(':').count() == 1 {
        match host.rsplit_once(':') {
            Some((name, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => {
                name.to_owned()
            }
            _ => host,
        }
    } else {
        host
    };
    host.trim_end_matches('.').to_owned()
}

/// A comma-separated host list (`CONVEYOR_GAME_HOSTS`, `CONVEYOR_WALK_HOSTS`), normalised,
/// de-duplicated, order preserved.
fn parse_hosts(raw: Option<String>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    let mut hosts: Vec<String> = Vec::new();
    for entry in raw.split(',') {
        let host = normalize_host(entry);
        if !host.is_empty() && !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    hosts
}

/// The canonical game origin for the `/walk` 308. Configuration only, never the request
/// `Host`; when unset it is `https://<first configured game host>`.
fn game_public_url(raw: Option<String>, hosts: Option<String>) -> Option<String> {
    if let Some(raw) = raw {
        let url = raw.trim().trim_end_matches('/');
        if !url.is_empty() {
            return Some(url.to_owned());
        }
    }
    parse_hosts(hosts)
        .first()
        .map(|host| format!("https://{host}"))
}

fn parse_signup_bool(raw: &str) -> Result<bool, ConfigError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(ConfigError::Invalid {
            name: "CONVEYOR_SIGNUP_ENABLED",
            reason: format!("{raw:?} must be 1, 0, true or false"),
        }),
    }
}

fn parse_approver_ids(name: &'static str, raw: Option<String>) -> Result<Vec<i64>, ConfigError> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut ids = Vec::new();
    for token in raw
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let id = token.parse::<i64>().map_err(|error| ConfigError::Invalid {
            name,
            reason: format!("{token:?}: {error}"),
        })?;
        if id <= 0 {
            return Err(ConfigError::Invalid {
                name,
                reason: format!("{token:?} must be a positive Telegram user id"),
            });
        }
        ids.push(id);
    }
    if ids.is_empty() {
        return Err(ConfigError::Invalid {
            name,
            reason: "must name at least one Telegram user id".into(),
        });
    }
    Ok(ids)
}

fn parse_issuers(raw: Option<String>, fallback: Option<String>) -> Vec<String> {
    let mut issuers: Vec<String> = Vec::new();
    if let Some(raw) = raw {
        for issuer in raw.split(',').map(str::trim) {
            let issuer = issuer.trim_end_matches('/');
            let owned = issuer.to_owned();
            if !issuer.is_empty() && !issuers.contains(&owned) {
                issuers.push(owned);
            }
        }
    }
    if issuers.is_empty()
        && let Some(issuer) = fallback
    {
        list_push_unique(&mut issuers, issuer);
    }
    issuers
}

/// A comma-separated vocabulary with no default: an empty value stays empty (the caller keeps
/// the door closed).
fn parse_values(raw: Option<String>) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    if let Some(raw) = raw {
        for value in raw.split(',').map(str::trim) {
            let owned = value.to_owned();
            if !value.is_empty() && !values.contains(&owned) {
                values.push(owned);
            }
        }
    }
    values
}

fn parse_azp(raw: Option<String>, default: &str) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    if let Some(raw) = raw {
        for value in raw.split(',').map(str::trim) {
            let owned = value.to_owned();
            if !value.is_empty() && !values.contains(&owned) {
                values.push(owned);
            }
        }
    }
    if values.is_empty() {
        values.push(default.to_owned());
    }
    values
}

fn list_push_unique(values: &mut Vec<String>, value: String) {
    if !values.contains(&value) {
        values.push(value);
    }
}

/// `kind=image[,kind=image]`. An empty value is "no runner configured", not an error; a malformed
/// entry or a repeated kind is, because either would leave a dispatch selecting the wrong image —
/// or silently dropping one — much later.
fn parse_runner_images(raw: Option<String>) -> Result<BTreeMap<String, String>, ConfigError> {
    let Some(raw) = raw else {
        return Ok(BTreeMap::new());
    };
    let mut images = BTreeMap::new();
    for entry in raw.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((kind, image)) = entry.split_once('=') else {
            return Err(ConfigError::Invalid {
                name: "CONVEYOR_RUNNER_IMAGES",
                reason: format!("{entry:?} is not kind=image"),
            });
        };
        let (kind, image) = (kind.trim(), image.trim());
        if kind.is_empty() || image.is_empty() {
            return Err(ConfigError::Invalid {
                name: "CONVEYOR_RUNNER_IMAGES",
                reason: format!("{entry:?} has an empty kind or image"),
            });
        }
        if images.insert(kind.to_owned(), image.to_owned()).is_some() {
            return Err(ConfigError::Invalid {
                name: "CONVEYOR_RUNNER_IMAGES",
                reason: format!("{kind:?} is configured twice"),
            });
        }
    }
    Ok(images)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn runner_images_select_one_image_per_kind() {
        let c = cfg(&[(
            "CONVEYOR_RUNNER_IMAGES",
            "media.render_html=registry.invalid/browser:test, \
             media.probe_video=registry.invalid/ffmpeg:test",
        )])
        .unwrap();
        assert_eq!(
            c.runner_image("media.render_html"),
            Some("registry.invalid/browser:test")
        );
        assert_eq!(
            c.runner_image("media.probe_video"),
            Some("registry.invalid/ffmpeg:test")
        );
        assert_eq!(
            c.runner_image("media.unknown"),
            None,
            "an unconfigured kind is absent, never defaulted"
        );
        assert!(
            cfg(&[(
                "CONVEYOR_RUNNER_IMAGES",
                "media.render_html=one,media.render_html=two"
            )])
            .is_err(),
            "a repeated kind would make the selected image ambiguous"
        );
    }

    #[test]
    fn defaults_match_the_compose_stack_and_never_port_8000() {
        let c = cfg(&[]).unwrap();
        assert_eq!(c.bind_addr.port(), 8930);
        assert_eq!(c.bind_addr.to_string(), "0.0.0.0:8930");
        assert_eq!(c.app_env, "development");
        assert_eq!(c.app_key, "conveyor");
        assert_eq!(c.job_lease_secs, 60);
        assert!(c.database_url.contains(":6439/"));
        assert!(c.database_migrate_url.contains(":5439/"));
        assert!(c.database_listen_url.contains(":5439/"));
    }

    const RUNTIME: &str = "postgres://conveyor_runtime:s3cret@pooler:6432/conveyor";
    const MIGRATE: &str = "postgres://conveyor_owner:s3cret@primary:5432/conveyor";
    const LISTEN: &str = "postgres://conveyor_runtime:s3cret@primary:5432/conveyor";

    // @verify=T13.CON07.1
    #[test]
    fn a_deployed_process_without_its_own_database_url_is_refused() {
        for app_env in ["production", "staging", "Production"] {
            for (connection, name) in [
                (DatabaseConnection::Runtime, "DATABASE_URL"),
                (DatabaseConnection::Migrate, "DATABASE_MIGRATE_URL"),
                (DatabaseConnection::Listen, "DATABASE_LISTEN_URL"),
            ] {
                let unset = cfg(&[("APP_ENV", app_env)]).unwrap();
                assert_eq!(
                    unset.database_url_for(connection).unwrap_err(),
                    ConfigError::Missing { name },
                    "{app_env}: no deployed process dials the development database"
                );
                let typed = cfg(&[
                    ("APP_ENV", app_env),
                    (name, connection.development_default()),
                ])
                .unwrap();
                assert_eq!(
                    typed.database_url_for(connection).unwrap_err(),
                    ConfigError::Missing { name },
                    "{app_env}: the development credential is refused when typed too"
                );
            }
        }
        // A fresh checkout still works: development keeps the compose defaults.
        let development = cfg(&[]).unwrap();
        assert_eq!(
            development.database_url_for(DatabaseConnection::Runtime),
            Ok(DEFAULT_RUNTIME_URL)
        );
    }

    // @verify=T13.CON07.2
    #[test]
    fn a_connection_to_another_services_database_is_refused_without_leaking_the_url() {
        let borrowed = "postgres://conveyor_runtime:s3cret@primary:5432/billing";
        let c = cfg(&[
            ("APP_ENV", "production"),
            ("DATABASE_URL", RUNTIME),
            ("DATABASE_MIGRATE_URL", MIGRATE),
            ("DATABASE_LISTEN_URL", borrowed),
        ])
        .unwrap();
        for connection in DatabaseConnection::ALL {
            let refused = c.database_url_for(connection).unwrap_err().to_string();
            assert!(
                refused.contains("\"billing\"") && refused.contains("\"conveyor\""),
                "the refusal names both databases: {refused}"
            );
            assert!(!refused.contains("s3cret"), "no password: {refused}");
        }
        let malformed = cfg(&[("APP_ENV", "production"), ("DATABASE_URL", "s3cret")]).unwrap();
        let refused = malformed
            .database_url_for(DatabaseConnection::Runtime)
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("DATABASE_URL") && !refused.contains("s3cret"),
            "{refused}"
        );
    }

    // @verify=T13.CON07.3
    #[test]
    fn the_runtime_never_connects_as_the_migration_owner() {
        let c = cfg(&[
            ("APP_ENV", "production"),
            (
                "DATABASE_URL",
                "postgres://conveyor_owner:s3cret@pooler:6432/conveyor",
            ),
            ("DATABASE_MIGRATE_URL", MIGRATE),
        ])
        .unwrap();
        for connection in [DatabaseConnection::Runtime, DatabaseConnection::Migrate] {
            let refused = c.database_url_for(connection).unwrap_err().to_string();
            assert!(refused.contains("\"conveyor_owner\""), "{refused}");
            assert!(!refused.contains("s3cret"), "no password: {refused}");
        }
    }

    // @verify=T13.CON07.4
    #[test]
    fn the_deployed_shapes_are_accepted() {
        // serve and worker: all three, one database, two roles.
        let full = cfg(&[
            ("APP_ENV", "production"),
            ("DATABASE_URL", RUNTIME),
            ("DATABASE_MIGRATE_URL", MIGRATE),
            ("DATABASE_LISTEN_URL", LISTEN),
        ])
        .unwrap();
        for (connection, url) in [
            (DatabaseConnection::Runtime, RUNTIME),
            (DatabaseConnection::Migrate, MIGRATE),
            (DatabaseConnection::Listen, LISTEN),
        ] {
            assert_eq!(full.database_url_for(connection), Ok(url));
        }
        // The migrate init container and the record worker carry one URL each.
        let migrate = cfg(&[("APP_ENV", "production"), ("DATABASE_MIGRATE_URL", MIGRATE)]).unwrap();
        assert_eq!(
            migrate.database_url_for(DatabaseConnection::Migrate),
            Ok(MIGRATE)
        );
        let record = cfg(&[("APP_ENV", "production"), ("DATABASE_URL", RUNTIME)]).unwrap();
        assert_eq!(
            record.database_url_for(DatabaseConnection::Runtime),
            Ok(RUNTIME)
        );
    }

    #[test]
    fn bind_addr_is_explicit_and_malformed_values_are_refused() {
        assert_eq!(
            cfg(&[("BIND_ADDR", "127.0.0.1:9999")])
                .unwrap()
                .bind_addr
                .port(),
            9999
        );
        assert!(matches!(
            cfg(&[("BIND_ADDR", "8930")]).unwrap_err(),
            ConfigError::Invalid {
                name: "BIND_ADDR",
                ..
            }
        ));
        assert!(matches!(
            cfg(&[("JOB_LEASE_SECS", "soon")]).unwrap_err(),
            ConfigError::Invalid {
                name: "JOB_LEASE_SECS",
                ..
            }
        ));
        assert_eq!(cfg(&[("JOB_LEASE_SECS", "0")]).unwrap().job_lease_secs, 1);
    }

    #[test]
    fn production_refuses_dev_auth_through_the_serving_validation() {
        let c = cfg(&[("APP_ENV", "production"), ("CONVEYOR_DEV_AUTH", "1")]).unwrap();
        assert!(matches!(
            c.validate_auth().unwrap_err(),
            ConfigError::Auth(AuthConfigError::DevAuthInProduction)
        ));
        // The same config parses: only serving refuses it, so `migrate` in production is
        // not blocked by an authentication setting it does not use.
        assert!(c.is_production());
    }

    /// The game host and its client are one feature: either both or neither. A host-only
    /// deployment would serve a walk whose `/config.json` cannot start a sign-in; a
    /// client-only one widens the verifier's azp allowlist for a surface nobody serves.
    #[test]
    fn the_game_host_and_its_client_are_a_fail_closed_pair() {
        let hosts_only = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            ("CONVEYOR_GAME_HOSTS", "game.nonagentic.ai"),
        ])
        .unwrap();
        assert!(
            matches!(
                hosts_only.validate_auth().unwrap_err(),
                ConfigError::Invalid {
                    name: "CONVEYOR_GAME_OIDC_CLIENT_ID",
                    ..
                }
            ),
            "a host without a game client must fail closed"
        );

        let client_only = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
        ])
        .unwrap();
        assert!(
            matches!(
                client_only.validate_auth().unwrap_err(),
                ConfigError::Invalid {
                    name: "CONVEYOR_GAME_HOSTS",
                    ..
                }
            ),
            "a game client without a host must fail closed"
        );

        // The pair is valid, and the host is normalised (case and port stripped).
        let pair = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            ("CONVEYOR_GAME_HOSTS", " Game.NonAgentic.AI:443 "),
            ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
        ])
        .unwrap();
        pair.validate_auth().expect("the pair is valid");
        assert_eq!(pair.game_hosts, vec!["game.nonagentic.ai".to_owned()]);
        assert_eq!(pair.game_client_id(), Some("conveyor-game"));
        assert!(pair.is_game_host("game.nonagentic.ai:443"));
        assert!(!pair.is_game_host("conveyor.nonagentic.ai"));

        let neither = cfg(&[("CONVEYOR_DEV_AUTH", "1")]).unwrap();
        neither
            .validate_auth()
            .expect("no game host is the operator-only shape");
    }

    /// The walk origin is its own configured host surface: off by default, normalised, paired
    /// with the walk (game) client id, and refused when it overlaps the game host.
    #[test]
    fn the_walk_host_is_fail_closed_and_shares_the_walk_client() {
        let off = cfg(&[("CONVEYOR_DEV_AUTH", "1")]).unwrap();
        assert!(
            off.walk_hosts.is_empty(),
            "the walk origin is off by default"
        );
        assert!(!off.is_walk_host("conveyor.conveyor.svc.cluster.local"));

        let hosts_only = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            ("CONVEYOR_WALK_HOSTS", "conveyor.conveyor.svc.cluster.local"),
        ])
        .unwrap();
        assert!(
            matches!(
                hosts_only.validate_auth().unwrap_err(),
                ConfigError::Invalid {
                    name: "CONVEYOR_GAME_OIDC_CLIENT_ID",
                    ..
                }
            ),
            "a walk host without the walk client must fail closed"
        );

        let walk = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            (
                "CONVEYOR_WALK_HOSTS",
                " Conveyor.Conveyor.Svc.Cluster.Local:8930 , walk.example.test ",
            ),
            ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
        ])
        .unwrap();
        walk.validate_auth()
            .expect("a walk host and the walk client are valid without a game host");
        assert_eq!(
            walk.walk_hosts,
            vec![
                "conveyor.conveyor.svc.cluster.local".to_owned(),
                "walk.example.test".to_owned(),
            ]
        );
        assert!(walk.is_walk_host("conveyor.conveyor.svc.cluster.local:8930"));
        assert!(!walk.is_walk_host("game.nonagentic.ai"));
        assert_eq!(walk.game_client_id(), Some("conveyor-game"));

        let overlap = cfg(&[
            ("CONVEYOR_DEV_AUTH", "1"),
            ("CONVEYOR_GAME_HOSTS", "walk.nonagentic.ai"),
            ("CONVEYOR_WALK_HOSTS", "walk.nonagentic.ai"),
            ("CONVEYOR_GAME_OIDC_CLIENT_ID", "conveyor-game"),
        ])
        .unwrap();
        assert!(
            matches!(
                overlap.validate_auth().unwrap_err(),
                ConfigError::Invalid {
                    name: "CONVEYOR_WALK_HOSTS",
                    ..
                }
            ),
            "one host cannot serve both the game tree and the walk SPA"
        );
    }

    #[test]
    fn app_env_is_normalized_and_an_unknown_value_is_production() {
        let capitalised = cfg(&[("APP_ENV", " Production "), ("CONVEYOR_DEV_AUTH", "1")]).unwrap();
        assert_eq!(capitalised.app_env, "production", "trimmed and lowercased");
        assert!(capitalised.is_production());
        assert!(
            matches!(
                capitalised.validate_auth().unwrap_err(),
                ConfigError::Auth(AuthConfigError::DevAuthInProduction)
            ),
            "APP_ENV=Production must refuse dev auth"
        );

        let test = cfg(&[("APP_ENV", " TEST ")]).unwrap();
        assert_eq!(test.app_env, "test");
        assert!(!test.is_production());
        assert!(
            test.validate_auth()
                .unwrap_err()
                .to_string()
                .contains("OIDC")
        );

        // Not a development value the allowlist knows: production, not a third mode.
        assert!(cfg(&[("APP_ENV", "staging")]).unwrap().is_production());
        assert!(cfg(&[("APP_ENV", "production")]).unwrap().is_production());
    }

    #[test]
    fn the_deployed_digest_is_the_injected_value_or_none() {
        let stamped = cfg(&[("CONVEYOR_DEPLOYED_DIGEST", " sha256:serving ")]).unwrap();
        assert_eq!(stamped.deployed_digest.as_deref(), Some("sha256:serving"));
        let blank = cfg(&[("CONVEYOR_DEPLOYED_DIGEST", "   ")]).unwrap();
        assert_eq!(
            blank.deployed_digest, None,
            "blank is unset, never a digest"
        );
        assert_eq!(cfg(&[]).unwrap().deployed_digest, None);
    }

    /// #776: the mint authenticates as its own client, and a deployment that forgot it is told
    /// which variable is absent instead of silently minting as the backend.
    #[test]
    fn the_minter_uses_its_own_credential_and_refuses_without_one() {
        const TOKEN_URL: &str =
            "https://auth.example/realms/secure-apps/protocol/openid-connect/token";

        let c = cfg(&[
            ("SERVICE_TOKEN_URL", TOKEN_URL),
            ("BUNDLE_MINTER_CLIENT_ID", "conveyor-bundle-minter"),
            ("BUNDLE_MINTER_CLIENT_SECRET", "minter-secret"),
        ])
        .unwrap();
        assert_eq!(
            c.bundle_minter_credentials().unwrap().client_id(),
            "conveyor-bundle-minter"
        );

        // The backend credential is configured and must NOT be used as a fallback.
        let c = cfg(&[
            ("SERVICE_TOKEN_URL", TOKEN_URL),
            ("SERVICE_CLIENT_ID", "conveyor-backend"),
            ("SERVICE_CLIENT_SECRET", "backend-secret"),
            ("BUNDLE_MINTER_CLIENT_ID", "conveyor-bundle-minter"),
        ])
        .unwrap();
        assert_eq!(
            c.bundle_minter_credentials().unwrap_err(),
            "bundle minter credential not configured: BUNDLE_MINTER_CLIENT_SECRET"
        );

        let c = cfg(&[("SERVICE_TOKEN_URL", TOKEN_URL)]).unwrap();
        assert_eq!(
            c.bundle_minter_credentials().unwrap_err(),
            "bundle minter credential not configured: BUNDLE_MINTER_CLIENT_ID"
        );
    }

    #[test]
    fn signup_defaults_are_off_with_fr_service_doors() {
        let c = cfg(&[]).unwrap();
        assert!(!c.signup_enabled, "signup is disabled by default");
        assert_eq!(c.signup_intake_azp, vec!["fr-signup-intake".to_owned()]);
        assert_eq!(c.signup_intake_role, "fr-signup-intake");
        assert_eq!(
            c.signup_decider_azp,
            vec!["chat-bridge-signup-decider-fr".to_owned()]
        );
        assert_eq!(c.signup_decider_role, "fr-signup-decide");
        assert!(c.signup_approver_ids.is_empty());
        assert!(c.signup_telegram_config().is_none());
        assert_eq!(c.signup_queue_max_pending, 500);
        assert!(c.signup_intake_issuers.is_empty());
        assert!(c.signup_decider_issuers.is_empty());
    }

    #[test]
    fn signup_settings_parse_issuers_approvers_and_telegram() {
        let c = cfg(&[
            ("CONVEYOR_SIGNUP_ENABLED", "true"),
            ("KEYCLOAK_ADMIN_URL", "https://auth.example/"),
            ("CONVEYOR_SIGNUP_TELEGRAM_BOT_TOKEN", "bot-token"),
            ("CONVEYOR_SIGNUP_TELEGRAM_CHAT_ID", "-1003934173351"),
            ("CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID", "2205"),
            ("CONVEYOR_SIGNUP_APPROVER_IDS", "42, 43"),
            ("CONVEYOR_SIGNUP_PUBLIC_URL", "https://conveyor.example/"),
            ("CONVEYOR_SIGNUP_QUEUE_MAX_PENDING", "12"),
        ])
        .unwrap();
        assert!(c.signup_enabled);
        assert_eq!(
            c.signup_intake_issuers,
            vec!["https://auth.example/realms/secure-apps".to_owned()]
        );
        assert_eq!(c.signup_decider_issuers, c.signup_intake_issuers);
        assert_eq!(c.signup_approver_ids, vec![42, 43]);
        assert_eq!(
            c.signup_public_url.as_deref(),
            Some("https://conveyor.example")
        );
        assert_eq!(c.signup_queue_max_pending, 12);
        let telegram = c.signup_telegram_config().expect("telegram configured");
        assert_eq!(telegram.chat_id, "-1003934173351");
        assert_eq!(telegram.thread_id, 2205);
        assert_eq!(telegram.api_base, "https://api.telegram.org");
        assert!(
            !format!("{telegram:?}").contains("bot-token"),
            "Debug must redact the bot token: {telegram:?}"
        );
    }

    #[test]
    fn signup_approver_ids_fall_back_to_telegram_george_and_malformed_refuses() {
        let c = cfg(&[("TELEGRAM_GEORGE_USER_ID", "12345")]).unwrap();
        assert_eq!(c.signup_approver_ids, vec![12345]);
        assert!(matches!(
            cfg(&[("CONVEYOR_SIGNUP_APPROVER_IDS", "not-a-number")]).unwrap_err(),
            ConfigError::Invalid {
                name: "CONVEYOR_SIGNUP_APPROVER_IDS",
                ..
            }
        ));
        assert!(matches!(
            cfg(&[("CONVEYOR_SIGNUP_APPROVER_IDS", "0")]).unwrap_err(),
            ConfigError::Invalid {
                name: "CONVEYOR_SIGNUP_APPROVER_IDS",
                ..
            }
        ));
    }

    /// The session client (conveyor-channel) is its own credential and never falls back to the
    /// backend: a missing setting names the variable.
    #[test]
    fn the_session_client_uses_its_own_credential_and_refuses_without_one() {
        const TOKEN_URL: &str =
            "https://auth.example/realms/secure-apps/protocol/openid-connect/token";

        let c = cfg(&[
            ("SERVICE_TOKEN_URL", TOKEN_URL),
            ("CONVEYOR_SESSION_CLIENT_ID", "conveyor-channel"),
            ("CONVEYOR_SESSION_CLIENT_SECRET", "channel-secret"),
        ])
        .unwrap();
        assert_eq!(
            c.session_client_credentials().unwrap().client_id(),
            "conveyor-channel"
        );

        let c = cfg(&[
            ("SERVICE_TOKEN_URL", TOKEN_URL),
            ("SERVICE_CLIENT_ID", "conveyor-backend"),
            ("SERVICE_CLIENT_SECRET", "backend-secret"),
            ("CONVEYOR_SESSION_CLIENT_ID", "conveyor-channel"),
        ])
        .unwrap();
        assert_eq!(
            c.session_client_credentials().unwrap_err(),
            "session client credential not configured: CONVEYOR_SESSION_CLIENT_SECRET"
        );

        let c = cfg(&[("SERVICE_TOKEN_URL", TOKEN_URL)]).unwrap();
        assert_eq!(
            c.session_client_credentials().unwrap_err(),
            "session client credential not configured: CONVEYOR_SESSION_CLIENT_ID"
        );
    }
}
