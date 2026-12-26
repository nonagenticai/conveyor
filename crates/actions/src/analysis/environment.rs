#![forbid(unsafe_code)]
//! `analyse.environment` — observe a live demo target's health, login chain, identity, Mailpit
//! confirmation mail and booking/queue windows, and emit the sanitised environment package
//! documents (#2747).
//!
//! The action is read-only against the target: every target and Mailpit call is a bounded
//! `GET`, no booking, dispatch or setting is written, and the sealed tenant credentials are used
//! only as an `Authorization` header and never echoed in a result, an error or a document.
//!
//! The pure arithmetic, scan and rendering live in `conveyor_analysis::environment`. The
//! sanitizer for the captured confirmation email is F3's `conveyor_produce::static_insert`, so
//! the Mailpit path and `media.capture_static_insert` share one stripping/redaction contract.
//!
//! Local fixtures and Mailpit tunnels are loopback/private endpoints: the caller must pass
//! `allow_private_network: true` explicitly, otherwise the endpoint is refused by name before any
//! socket is opened.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use chrono::Utc;
use conveyor_analysis::environment::{
    self as pure, AccountLine, CheckState, DocumentCheck, DocumentDigest, DocumentInput,
    OwnerAction, PackageFields, ScanReport, WindowConfig, WindowEvaluation,
};
use conveyor_produce::static_insert as insert;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{ActionError, HandlerCtx, bearer_from_secret};
use crate::{FieldError, control::invalid};

/// The action name, used in error bodies and stored document metadata.
const ACTION: &str = "analyse.environment";
/// The bounded timeout for every target and Mailpit request.
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

// ── input ───────────────────────────────────────────────────────────────────────────────────

/// What the caller asks the environment probe to observe.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalyseEnvironmentIn {
    /// The target's base URL; required when `expected_paths` or `identity` are set.
    #[serde(default)]
    pub base_url: String,
    /// Paths observed with a bounded GET (health, admin redirect, login page, ...).
    #[serde(default)]
    pub expected_paths: Vec<ExpectedPathIn>,
    /// The identity expectations (realm, client, claims, roles, users, MFA).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<IdentityIn>,
    /// The Mailpit API and recipient pattern for confirmation-mail capture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailpit: Option<MailpitIn>,
    /// The group window configuration and candidate slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<WindowsIn>,
    /// Emit `environment.json`, `accounts.md`, `prerequisites.md` and a setup-log entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documents: Option<DocumentsIn>,
    /// Explicit opt-in for loopback, private or tunnel endpoints (local fixtures, Mailpit tunnels).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_private_network: Option<bool>,
    /// The current instant, RFC3339; defaults to the action's clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<String>,
}

/// One path the probe observes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpectedPathIn {
    /// The path on the target base URL, e.g. `/health`.
    pub path: String,
    /// `health`, `login_chain` or `path`; defaults to `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The expected HTTP status, when one is fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_status: Option<u16>,
    /// A substring the `Location` header of a redirect must contain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_redirect_contains: Option<String>,
}

/// The identity expectations for the target realm.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentityIn {
    /// The sealed tenant secret holding the admin API token (never an input value).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_secret: Option<String>,
    /// The realm name.
    pub realm: String,
    /// The client id.
    pub client: String,
    /// Claim names the realm/client is expected to carry.
    #[serde(default)]
    pub claim_names: Vec<String>,
    /// Role values the realm/users are expected to carry.
    #[serde(default)]
    pub role_values: Vec<String>,
    /// Expected users with their roles, groups and attributes.
    #[serde(default)]
    pub users: Vec<ExpectedUserIn>,
    /// Whether to check the MFA requirement at `acr_values=mfa`; defaults to true.
    #[serde(default = "default_true")]
    pub check_mfa: bool,
}

fn default_true() -> bool {
    true
}

/// One expected realm user.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpectedUserIn {
    /// The username.
    pub username: String,
    /// Expected role values.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Expected group values.
    #[serde(default)]
    pub groups: Vec<String>,
    /// Expected attributes.
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
}

/// The Mailpit API and capture provenance.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MailpitIn {
    /// The Mailpit API base URL.
    pub base_url: String,
    /// The recipient pattern (exact address, substring or `*` wildcard).
    pub recipient: String,
    /// The run address recorded in the capture provenance.
    pub run_address: String,
    /// The deployed revision SHA recorded in the capture provenance.
    pub deployed_sha: String,
    /// The capture time, RFC3339; defaults to `now`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<String>,
    /// The app origin whose absolute images count as same-origin brand imagery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// A sealed tenant secret for a protected Mailpit API, when one is configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_secret: Option<String>,
    /// How many recent messages to list; defaults to 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// The group window configuration and the candidate slot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WindowsIn {
    /// Slot length in minutes.
    pub slot_minutes: u32,
    /// Minimum booking notice in minutes.
    pub booking_notice_minutes: u32,
    /// Booking horizon in days.
    pub horizon_days: u32,
    /// When the queue becomes visible, RFC3339.
    pub queue_visible_from: String,
    /// Hourly request cap, when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_hour: Option<u32>,
    /// Per-email booking cap, when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_email_cap: Option<u32>,
    /// Whether a booking must be confirmed through the confirmation email.
    #[serde(default)]
    pub requires_confirmation: bool,
    /// The candidate slot to evaluate, RFC3339.
    pub candidate_slot: String,
}

/// The package fields the emitted environment documents carry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentsIn {
    /// The demo package name.
    pub package: String,
    /// The package version.
    pub version: String,
    /// The package's public target URL (a private host fails the scan).
    pub target_url: String,
    /// The deployed revision SHA.
    pub deployed_sha: String,
    /// The environment label, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// The document timestamp, RFC3339; defaults to `now`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    /// An existing setup log body the new entry is appended to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_setup_log: Option<String>,
    /// Extra descriptor metadata; scanned for secrets and private references.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

// ── output ──────────────────────────────────────────────────────────────────────────────────

/// One check in the report.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CheckOut {
    /// Deterministic check id.
    pub id: String,
    /// The check name.
    pub name: String,
    /// `ok | missing | mismatch | blocked | unconfigured | pending`.
    pub state: CheckState,
    /// The observed evidence, redacted of credentials.
    pub evidence: String,
    /// The owner action the check asks for, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_action: Option<String>,
}

/// One expected user's observed identity facts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct UserOut {
    /// The username.
    pub username: String,
    /// `ok | missing | mismatch | blocked | unconfigured | pending`.
    pub state: CheckState,
    /// Observed roles.
    pub roles: Vec<String>,
    /// Observed groups.
    pub groups: Vec<String>,
    /// Observed attributes.
    pub attributes: BTreeMap<String, String>,
    /// The observed evidence.
    pub evidence: String,
    /// The owner action, when the user is missing or mismatched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_action: Option<String>,
}

/// The MFA requirement observed at `acr_values=mfa`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MfaOut {
    /// `ok | mismatch | blocked | unconfigured | pending`.
    pub state: CheckState,
    /// The observed requirement, when the endpoint reported one.
    pub required: Option<bool>,
    /// The requested authentication context (`mfa`).
    pub acr_values: String,
    /// The observed evidence.
    pub evidence: String,
    /// The owner action, when the requirement is not met.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_action: Option<String>,
}

/// The identity probe section.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IdentityOut {
    /// The realm checked.
    pub realm: String,
    /// The client checked.
    pub client: String,
    /// The sealed-credential check (`ok` or `unconfigured`).
    pub credential: CheckOut,
    /// The realm existence check.
    pub realm_check: CheckOut,
    /// The client existence check.
    pub client_check: CheckOut,
    /// The claim-name check, when expected claims were named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims_check: Option<CheckOut>,
    /// The role-value check, when expected role values were named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles_check: Option<CheckOut>,
    /// Expected claim names.
    pub claim_names: Vec<String>,
    /// Expected role values.
    pub role_values: Vec<String>,
    /// Observed claim names (realm claims plus user attribute keys).
    pub observed_claims: Vec<String>,
    /// Observed role values.
    pub observed_roles: Vec<String>,
    /// The expected users, one check each.
    pub users: Vec<UserOut>,
    /// The MFA check, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mfa: Option<MfaOut>,
}

/// The capture record attached to a sanitised confirmation email insert.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaptureRecordOut {
    /// The Mailpit message id.
    pub message_id: String,
    /// The capture time, UTC.
    pub captured_at: String,
    /// The run address the capture belongs to.
    pub run_address: String,
    /// The deployed revision SHA the capture came from.
    pub deployed_sha: String,
    /// The stored sanitised byte length.
    pub byte_size: usize,
    /// `<script>` blocks stripped.
    pub stripped_scripts: u32,
    /// Remote tracking pixels stripped.
    pub stripped_pixels: u32,
    /// Inline `on*` handlers stripped.
    pub stripped_handlers: u32,
    /// `/b/{token}` and `/b/m/{ref}` links redacted.
    pub redacted_links: u32,
    /// Total stripped/redacted items.
    pub stripped_count: u32,
}

/// One emitted or stored document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EmittedDocumentOut {
    /// The logical file name (`environment.json`, `accounts.md`, ...).
    pub name: String,
    /// The deterministic content id.
    pub id: String,
    /// The stored document row id.
    pub document_id: String,
    /// The stored document title.
    pub title: String,
    /// The stored content type.
    pub content_type: String,
    /// The sha256 hex of the stored bytes.
    pub content_hash: String,
    /// The stored byte length.
    pub byte_size: usize,
    /// The timestamp the document carries.
    pub generated_at: String,
}

/// The Mailpit retrieval/capture section.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MailpitOut {
    /// `captured | pending`.
    pub state: String,
    /// A typed reason when the state is pending (`no_message`, `no_html`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The recipient pattern that was searched.
    pub recipient: String,
    /// Whether a `/b/{token}` confirmation link was found.
    pub confirmation_link_found: bool,
    /// The confirmation link with its token redacted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmation_link: Option<String>,
    /// The matched Mailpit message id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    /// The capture provenance and stripped counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_record: Option<CaptureRecordOut>,
    /// The stored sanitised static-insert document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<EmittedDocumentOut>,
}

/// The emitted environment documents and their scan result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DocumentsOut {
    /// The package name.
    pub package: String,
    /// The package version.
    pub version: String,
    /// The public target URL.
    pub target_url: String,
    /// The deployed revision SHA.
    pub deployed_sha: String,
    /// The environment label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// The document timestamp.
    pub generated_at: String,
    /// The deterministic environment id.
    pub id: String,
    /// The combined sha256 hex of the four documents.
    pub content_hash: String,
    /// `environment.json`.
    pub descriptor: EmittedDocumentOut,
    /// `accounts.md`.
    pub accounts: EmittedDocumentOut,
    /// `prerequisites.md`.
    pub prerequisites: EmittedDocumentOut,
    /// The appended setup-log document.
    pub setup_log: EmittedDocumentOut,
    /// The owner-gated actions the documents carry.
    pub owner_actions: Vec<OwnerAction>,
    /// The passing secret/private-reference scan.
    pub scan: ScanReport,
}

/// The `analyse.environment` result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EnvironmentOut {
    /// The probe timestamp, canonical UTC.
    pub generated_at: String,
    /// `ready | not_ready | pending`.
    pub overall: String,
    /// The health check, when a health path was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<CheckOut>,
    /// The login-chain checks, in path order.
    pub login_chain: Vec<CheckOut>,
    /// Any other expected path checks.
    pub expected_paths: Vec<CheckOut>,
    /// The identity probe section, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<IdentityOut>,
    /// The Mailpit section, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailpit: Option<MailpitOut>,
    /// The windows section, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<WindowEvaluation>,
    /// The emitted documents, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documents: Option<DocumentsOut>,
    /// Every check flattened, in report order.
    pub checks: Vec<CheckOut>,
    /// Every owner-gated action listed; none was performed by the probe.
    pub owner_actions: Vec<OwnerAction>,
}

// ── handler ─────────────────────────────────────────────────────────────────────────────────

/// Probe a live demo target and emit its sanitised environment documents.
#[crate::action(
    name = "analyse.environment",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "secrets:read"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_environment(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseEnvironmentIn,
) -> Result<EnvironmentOut, ActionError> {
    run(tx, &ctx, input).await
}

async fn run(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    input: AnalyseEnvironmentIn,
) -> Result<EnvironmentOut, ActionError> {
    let allow_private = input.allow_private_network == Some(true);
    let now = match input
        .now
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
    {
        Some(raw) => pure::canonical_rfc3339(raw).ok_or_else(|| {
            invalid(
                "now",
                "invalid_timestamp",
                "now must be an RFC3339 timestamp",
            )
        })?,
        None => pure::canonical_rfc3339(&Utc::now().to_rfc3339()).unwrap_or_default(),
    };

    // Validate every target path before any socket or secret read.
    let mut paths: Vec<PathPlan<'_>> = Vec::new();
    for (index, expected) in input.expected_paths.iter().enumerate() {
        let path = expected.path.trim();
        if path.is_empty() || !path.starts_with('/') || path.contains("://") {
            return Err(invalid(
                &format!("expected_paths.{index}.path"),
                "invalid_path",
                "a path must be non-empty and start with '/' on the target base URL",
            ));
        }
        let kind = expected.kind.as_deref().unwrap_or("path");
        if !matches!(kind, "health" | "login_chain" | "path") {
            return Err(invalid(
                &format!("expected_paths.{index}.kind"),
                "invalid_kind",
                "kind must be health, login_chain or path",
            ));
        }
        paths.push(PathPlan {
            path: path.to_owned(),
            kind,
            expect_status: expected.expect_status,
            expect_redirect_contains: expected.expect_redirect_contains.clone(),
        });
    }

    let needs_target = !paths.is_empty() || input.identity.is_some();
    let target_base = if needs_target || !input.base_url.trim().is_empty() {
        Some(check_endpoint("base_url", &input.base_url, allow_private)?)
    } else {
        None
    };

    if let Some(identity) = &input.identity {
        if identity.realm.trim().is_empty() {
            return Err(invalid(
                "identity.realm",
                "required",
                "realm must not be empty",
            ));
        }
        if identity.client.trim().is_empty() {
            return Err(invalid(
                "identity.client",
                "required",
                "client must not be empty",
            ));
        }
        for (index, user) in identity.users.iter().enumerate() {
            if user.username.trim().is_empty() {
                return Err(invalid(
                    &format!("identity.users.{index}.username"),
                    "required",
                    "username must not be empty",
                ));
            }
        }
    }

    let mailpit_base = if let Some(mailpit) = &input.mailpit {
        for (field, value) in [
            ("mailpit.recipient", mailpit.recipient.trim()),
            ("mailpit.run_address", mailpit.run_address.trim()),
            ("mailpit.deployed_sha", mailpit.deployed_sha.trim()),
        ] {
            if value.is_empty() {
                return Err(invalid(
                    field,
                    "required",
                    format!("{field} must not be empty"),
                ));
            }
        }
        // RFC 2606 reserved-domain guard: an email-sending probe must never be aimed at a real
        // mailbox. Checked here, before any network call or credential read, and the refusal
        // never logs or echoes the raw address.
        let reserved_hint = pure::RESERVED_PROBE_DOMAINS_HINT;
        let run_reserved = pure::exact_address_domain(&mailpit.run_address)
            .as_deref()
            .is_some_and(pure::is_reserved_probe_domain);
        if !run_reserved {
            tracing::warn!(
                action = ACTION,
                field = "mailpit.run_address",
                code = "probe_email_not_reserved",
                "analyse.environment: refused a probe address outside an RFC 2606 reserved domain"
            );
            return Err(invalid(
                "mailpit.run_address",
                "probe_email_not_reserved",
                format!(
                    "mailpit.run_address must be an email address on an RFC 2606 reserved test domain ({reserved_hint})"
                ),
            ));
        }
        match pure::classify_probe_recipient(&mailpit.recipient) {
            pure::ProbeRecipient::Exact(domain) if pure::is_reserved_probe_domain(&domain) => {}
            pure::ProbeRecipient::Pattern => {}
            pure::ProbeRecipient::Exact(_) | pure::ProbeRecipient::Invalid => {
                tracing::warn!(
                    action = ACTION,
                    field = "mailpit.recipient",
                    code = "probe_email_not_reserved",
                    "analyse.environment: refused a concrete probe recipient outside an RFC 2606 reserved domain"
                );
                return Err(invalid(
                    "mailpit.recipient",
                    "probe_email_not_reserved",
                    format!(
                        "mailpit.recipient must be a concrete address on an RFC 2606 reserved test domain ({reserved_hint}) or a wildcard pattern with a reserved mailpit.run_address"
                    ),
                ));
            }
        }
        Some(check_endpoint(
            "mailpit.base_url",
            &mailpit.base_url,
            allow_private,
        )?)
    } else {
        None
    };

    let mut documents_generated_at = if let Some(documents) = &input.documents {
        for (field, value) in [
            ("documents.package", documents.package.trim()),
            ("documents.version", documents.version.trim()),
            ("documents.target_url", documents.target_url.trim()),
            ("documents.deployed_sha", documents.deployed_sha.trim()),
        ] {
            if value.is_empty() {
                return Err(invalid(
                    field,
                    "required",
                    format!("{field} must not be empty"),
                ));
            }
        }
        let parsed = url::Url::parse(documents.target_url.trim()).map_err(|_| {
            invalid(
                "documents.target_url",
                "not_a_url",
                "target_url must be an absolute http(s) URL",
            )
        })?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(invalid(
                "documents.target_url",
                "not_a_url",
                "target_url must be an absolute http(s) URL",
            ));
        }
        let generated_at = match documents
            .generated_at
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => pure::canonical_rfc3339(raw).ok_or_else(|| {
                invalid(
                    "documents.generated_at",
                    "invalid_timestamp",
                    "generated_at must be an RFC3339 timestamp",
                )
            })?,
            None => now.clone(),
        };
        Some(generated_at)
    } else {
        None
    };

    // Read the sealed credentials once; only the token goes into a request header and every
    // value in the secret becomes a scan/redaction literal.
    let mut secret_literals: Vec<String> = Vec::new();
    let identity_credential = if let Some(identity) = &input.identity {
        let read =
            read_credential(conn, ctx, identity.credential_secret.as_deref(), "identity").await?;
        secret_literals.extend(read.literals.clone());
        Some(read)
    } else {
        None
    };
    let mailpit_credential = if let Some(mailpit) = &input.mailpit {
        if let Some(name) = mailpit
            .credential_secret
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            let read = read_credential(conn, ctx, Some(name), "mailpit").await?;
            if !read.found || read.token.is_none() {
                return Err(invalid(
                    "mailpit.credential_secret",
                    "unconfigured",
                    "the named mailpit credential secret is missing or has no usable token",
                ));
            }
            secret_literals.extend(read.literals.clone());
            Some(read)
        } else {
            None
        }
    } else {
        None
    };

    let client = reqwest::Client::builder()
        .timeout(HTTP_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "analyse.environment: build the HTTP client");
            ActionError::internal()
        })?;
    let probe_ctx = ProbeCtx {
        client,
        secrets: secret_literals,
    };

    let mut checks: Vec<CheckOut> = Vec::new();
    let path_result = if let Some(base) = target_base.as_deref() {
        probe_paths(&probe_ctx, base, &paths).await
    } else {
        PathProbeResult::default()
    };
    checks.extend(path_result.checks.iter().cloned());

    let identity_result = if let (Some(base), Some(identity), Some(credential)) = (
        target_base.as_deref(),
        input.identity.as_ref(),
        identity_credential.as_ref(),
    ) {
        Some(probe_identity(&probe_ctx, base, identity, credential).await?)
    } else {
        None
    };
    if let Some(identity) = &identity_result {
        checks.extend(identity.checks.iter().cloned());
    }

    let mailpit_probe =
        if let (Some(base), Some(mailpit)) = (mailpit_base.as_deref(), input.mailpit.as_ref()) {
            let captured_at = match mailpit
                .captured_at
                .as_deref()
                .map(str::trim)
                .filter(|raw| !raw.is_empty())
            {
                Some(raw) => pure::canonical_rfc3339(raw).ok_or_else(|| {
                    invalid(
                        "mailpit.captured_at",
                        "invalid_timestamp",
                        "captured_at must be an RFC3339 timestamp",
                    )
                })?,
                None => now.clone(),
            };
            let mailpit_bearer = mailpit_credential
                .as_ref()
                .and_then(|read| read.token.as_deref());
            Some(probe_mailpit(&probe_ctx, base, mailpit, &captured_at, mailpit_bearer).await?)
        } else {
            None
        };
    let mut mailpit_out: Option<MailpitOut> = mailpit_probe.as_ref().map(|probe| probe.out.clone());
    let mut staged_insert: Option<StagedInsert> = mailpit_probe
        .as_ref()
        .and_then(|probe| probe.staged.clone());
    if let Some(probe) = &mailpit_probe {
        checks.push(probe.check.clone());
    }

    let windows = if let Some(windows) = &input.windows {
        let config = WindowConfig {
            slot_minutes: windows.slot_minutes,
            booking_notice_minutes: windows.booking_notice_minutes,
            horizon_days: windows.horizon_days,
            queue_visible_from: windows.queue_visible_from.clone(),
            rate_limit_per_hour: windows.rate_limit_per_hour,
            per_email_cap: windows.per_email_cap,
            requires_confirmation: windows.requires_confirmation,
        };
        let evaluation =
            pure::evaluate_windows(&config, &windows.candidate_slot, &now).map_err(|error| {
                let field = match error.field() {
                    "now" => "now".to_owned(),
                    other => format!("windows.{other}"),
                };
                invalid(
                    &field,
                    "invalid_timestamp",
                    format!("{field} must be an RFC3339 timestamp"),
                )
            })?;
        let state = if evaluation.readiness == "ready" {
            CheckState::Ok
        } else {
            CheckState::Pending
        };
        checks.push(check_out(
            "windows",
            state,
            format!(
                "readiness={} slot_verdict={} queue_verdict={} earliest_bookable={}",
                evaluation.readiness,
                evaluation.slot_verdict,
                evaluation.queue_verdict,
                evaluation.earliest_bookable
            ),
            None,
        ));
        Some(evaluation)
    } else {
        None
    };

    let mut owner_actions: Vec<OwnerAction> = Vec::new();
    let mut owner_keys: BTreeSet<String> = BTreeSet::new();
    if let Some(windows) = &windows {
        for action in &windows.owner_actions {
            if owner_keys.insert(action.key.clone()) {
                owner_actions.push(action.clone());
            }
        }
    }
    for check in &checks {
        if let Some(description) = &check.owner_action {
            let key = owner_action_key(&check.name);
            if owner_keys.insert(key.clone()) {
                owner_actions.push(OwnerAction::new(&key, description.clone()));
            }
        }
    }

    let has_failure = checks.iter().any(|check| check.state.is_failure());
    let windows_not_ready = windows
        .as_ref()
        .is_some_and(|evaluation| evaluation.readiness != "ready");
    let mailpit_pending = mailpit_out
        .as_ref()
        .is_some_and(|mailpit| mailpit.state == "pending");
    let overall = if has_failure || windows_not_ready {
        "not_ready"
    } else if mailpit_pending {
        "pending"
    } else {
        "ready"
    };

    // Render and scan the environment documents in memory; nothing is stored until the scan
    // passes, so a fixture with an injected credential or private hostname writes no row.
    let prepared_documents = if let Some(documents) = &input.documents {
        let generated_at = documents_generated_at.take().unwrap_or_else(|| now.clone());
        let package = PackageFields {
            package: documents.package.trim().to_owned(),
            version: documents.version.trim().to_owned(),
            target_url: documents.target_url.trim().to_owned(),
            deployed_sha: documents.deployed_sha.trim().to_owned(),
            environment: documents
                .environment
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            metadata: documents.metadata.clone(),
        };
        let document_input = DocumentInput {
            package: package.clone(),
            generated_at: generated_at.clone(),
            checks: checks
                .iter()
                .map(|check| DocumentCheck {
                    name: check.name.clone(),
                    state: check.state.as_str().to_owned(),
                    evidence: check.evidence.clone(),
                    owner_action: check.owner_action.clone(),
                })
                .collect(),
            accounts: identity_result
                .as_ref()
                .map(|identity| {
                    identity
                        .out
                        .users
                        .iter()
                        .map(|user| AccountLine {
                            username: user.username.clone(),
                            state: user.state.as_str().to_owned(),
                            roles: user.roles.clone(),
                            groups: user.groups.clone(),
                            attributes: user.attributes.clone(),
                            owner_action: user.owner_action.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            owner_actions: owner_actions.clone(),
            summary: document_summary(
                overall,
                identity_result.as_ref().map(|identity| &identity.out),
                mailpit_out.as_ref(),
                windows.as_ref(),
            ),
        };
        let accounts_body = pure::render_accounts(&document_input);
        let prerequisites_body = pure::render_prerequisites(&document_input);
        let accounts = render_meta(
            "accounts",
            "accounts.md",
            "Accounts checklist",
            "text/markdown",
            &accounts_body,
        );
        let prerequisites = render_meta(
            "prerequisites",
            "prerequisites.md",
            "Environment prerequisites",
            "text/markdown",
            &prerequisites_body,
        );
        let setup_log_body = pure::render_setup_log(
            &document_input,
            &accounts.hash,
            &prerequisites.hash,
            documents.existing_setup_log.as_deref(),
        );
        let setup_log = render_meta(
            "setup-log",
            "setup-log.md",
            "Setup log",
            "text/markdown",
            &setup_log_body,
        );
        let digests = vec![
            DocumentDigest {
                name: accounts.file_name.to_owned(),
                id: accounts.id.clone(),
                content_hash: accounts.hash.clone(),
                byte_size: accounts.byte_size,
            },
            DocumentDigest {
                name: prerequisites.file_name.to_owned(),
                id: prerequisites.id.clone(),
                content_hash: prerequisites.hash.clone(),
                byte_size: prerequisites.byte_size,
            },
            DocumentDigest {
                name: setup_log.file_name.to_owned(),
                id: setup_log.id.clone(),
                content_hash: setup_log.hash.clone(),
                byte_size: setup_log.byte_size,
            },
        ];
        let descriptor_body = pure::render_descriptor(&document_input, &digests).map_err(|error| {
            tracing::error!(%error, action = ACTION, "analyse.environment: render the descriptor");
            ActionError::internal()
        })?;
        let descriptor = render_meta(
            "environment",
            "environment.json",
            "Environment descriptor",
            "application/json",
            &descriptor_body,
        );

        let report = pure::scan_documents(
            &[
                ("environment.json", descriptor.body.as_str()),
                ("accounts.md", accounts.body.as_str()),
                ("prerequisites.md", prerequisites.body.as_str()),
                ("setup-log.md", setup_log.body.as_str()),
            ],
            &probe_ctx.secrets,
        );
        if !report.passed {
            let mut errors: Vec<FieldError> = Vec::new();
            let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
            for finding in &report.findings {
                let code = if finding.kind == "secret" {
                    "secret_scan_failed"
                } else {
                    "private_reference"
                };
                if seen.insert((finding.document.clone(), code.to_owned())) {
                    errors.push(FieldError {
                        field: "documents".to_owned(),
                        code: code.to_owned(),
                        detail: format!(
                            "{} failed the secret/private-reference scan ({})",
                            finding.document, finding.kind
                        ),
                    });
                }
                if errors.len() >= 8 {
                    break;
                }
            }
            return Err(ActionError::invalid_input(errors));
        }

        Some(PreparedDocuments {
            package,
            generated_at,
            accounts,
            prerequisites,
            setup_log,
            descriptor,
            owner_actions: owner_actions.clone(),
            scan: report,
        })
    } else {
        None
    };

    // Scan passed (or no documents were requested): now the staged Mailpit static insert and the
    // four environment documents are stored.
    if let Some(staged) = staged_insert.take() {
        let summary = store_mailpit_insert(conn, ctx, &staged).await?;
        if let Some(mailpit) = mailpit_out.as_mut() {
            mailpit.document = Some(summary);
        }
    }

    let documents_out = if let Some(prepared) = prepared_documents {
        let accounts = store_environment_document(
            conn,
            ctx,
            &prepared.accounts,
            &prepared.package,
            &prepared.generated_at,
        )
        .await?;
        let prerequisites = store_environment_document(
            conn,
            ctx,
            &prepared.prerequisites,
            &prepared.package,
            &prepared.generated_at,
        )
        .await?;
        let setup_log = store_environment_document(
            conn,
            ctx,
            &prepared.setup_log,
            &prepared.package,
            &prepared.generated_at,
        )
        .await?;
        let descriptor = store_environment_document(
            conn,
            ctx,
            &prepared.descriptor,
            &prepared.package,
            &prepared.generated_at,
        )
        .await?;
        let combined = hex_sha256(
            format!(
                "{}:{}:{}:{}",
                descriptor.content_hash,
                accounts.content_hash,
                prerequisites.content_hash,
                setup_log.content_hash
            )
            .as_bytes(),
        );
        let id = stable_id("environment", &combined);
        Some(DocumentsOut {
            package: prepared.package.package,
            version: prepared.package.version,
            target_url: prepared.package.target_url,
            deployed_sha: prepared.package.deployed_sha,
            environment: prepared.package.environment,
            generated_at: prepared.generated_at,
            id,
            content_hash: combined,
            descriptor,
            accounts,
            prerequisites,
            setup_log,
            owner_actions: prepared.owner_actions,
            scan: prepared.scan,
        })
    } else {
        None
    };

    let identity_out = identity_result.map(|identity| identity.out);
    Ok(EnvironmentOut {
        generated_at: now,
        overall: overall.to_owned(),
        health: path_result.health,
        login_chain: path_result.login_chain,
        expected_paths: path_result.expected_paths,
        identity: identity_out,
        mailpit: mailpit_out,
        windows,
        documents: documents_out,
        checks,
        owner_actions,
    })
}

// ── helpers: paths, identity, mailpit ───────────────────────────────────────────────────────

struct PathPlan<'a> {
    path: String,
    kind: &'a str,
    expect_status: Option<u16>,
    expect_redirect_contains: Option<String>,
}

#[derive(Default)]
struct PathProbeResult {
    health: Option<CheckOut>,
    login_chain: Vec<CheckOut>,
    expected_paths: Vec<CheckOut>,
    checks: Vec<CheckOut>,
}

struct ProbeCtx {
    client: reqwest::Client,
    secrets: Vec<String>,
}

impl ProbeCtx {
    fn redact(&self, text: impl AsRef<str>) -> String {
        pure::redact(text.as_ref(), &self.secrets)
    }
}

struct HttpResponse {
    status: u16,
    location: Option<String>,
    body: Vec<u8>,
}

async fn http_get(
    ctx: &ProbeCtx,
    url: &str,
    bearer: Option<&str>,
) -> Result<HttpResponse, &'static str> {
    let mut request = ctx.client.get(url);
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = request.send().await.map_err(|error| {
        if error.is_timeout() {
            "timeout"
        } else {
            "unreachable"
        }
    })?;
    let status = response.status().as_u16();
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = response
        .bytes()
        .await
        .map_err(|_| "body_unreadable")?
        .to_vec();
    Ok(HttpResponse {
        status,
        location,
        body,
    })
}

fn check_out(
    name: &str,
    state: CheckState,
    evidence: impl Into<String>,
    owner_action: Option<String>,
) -> CheckOut {
    CheckOut {
        id: stable_id("check", name),
        name: name.to_owned(),
        state,
        evidence: evidence.into(),
        owner_action,
    }
}

fn safe_location(location: &str) -> String {
    let location = location.trim();
    if location.is_empty() {
        return String::new();
    }
    let path = if location.starts_with("http://") || location.starts_with("https://") {
        url::Url::parse(location)
            .map(|parsed| parsed.path().to_owned())
            .unwrap_or_else(|_| "/{redacted}".to_owned())
    } else {
        location
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    if location.contains('?') {
        format!("{path}?{{redacted}}")
    } else {
        path
    }
}

async fn probe_paths(ctx: &ProbeCtx, base: &str, paths: &[PathPlan<'_>]) -> PathProbeResult {
    let mut result = PathProbeResult::default();
    for plan in paths {
        let url = format!("{base}{}", plan.path);
        let name = match plan.kind {
            "health" => "health".to_owned(),
            "login_chain" => format!("login_chain:{}", plan.path),
            _ => format!("path:{}", plan.path),
        };
        let check = match http_get(ctx, &url, None).await {
            Ok(response) => {
                let location_text = response
                    .location
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .map(|value| format!(" Location: {}", safe_location(value)))
                    .unwrap_or_default();
                let mut notes: Vec<String> = Vec::new();
                if let Some(expected) = plan.expect_status
                    && response.status != expected
                {
                    notes.push(format!("expected status {expected}"));
                }
                if let Some(needle) = &plan.expect_redirect_contains {
                    let matches_location = response.location.as_deref().is_some_and(|location| {
                        location
                            .to_ascii_lowercase()
                            .contains(&needle.to_ascii_lowercase())
                    });
                    if !matches_location {
                        notes.push(format!("expected redirect containing {needle:?}"));
                    }
                }
                if plan.expect_status.is_none()
                    && plan.expect_redirect_contains.is_none()
                    && response.status >= 400
                {
                    notes.push("expected a success or redirect status".to_owned());
                }
                let state = if notes.is_empty() {
                    CheckState::Ok
                } else {
                    CheckState::Mismatch
                };
                let notes_suffix = if notes.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", notes.join("; "))
                };
                let evidence = ctx.redact(format!(
                    "GET {} -> {}{}{}",
                    plan.path, response.status, location_text, notes_suffix
                ));
                let owner_action = (state != CheckState::Ok).then(|| {
                    format!(
                        "Fix {} on the target so it matches the expected status/redirect (owner-gated)",
                        plan.path
                    )
                });
                check_out(&name, state, evidence, owner_action)
            }
            Err(reason) => check_out(
                &name,
                CheckState::Blocked,
                ctx.redact(format!("GET {} failed: {reason}", plan.path)),
                Some(format!(
                    "Make {} reachable on the target (owner-gated)",
                    plan.path
                )),
            ),
        };
        result.checks.push(check.clone());
        match plan.kind {
            "health" => {
                if result.health.is_none() {
                    result.health = Some(check);
                }
            }
            "login_chain" => result.login_chain.push(check),
            _ => result.expected_paths.push(check),
        }
    }
    result
}

struct CredentialRead {
    name: Option<String>,
    token: Option<String>,
    found: bool,
    literals: Vec<String>,
}

async fn read_credential(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    name: Option<&str>,
    purpose: &str,
) -> Result<CredentialRead, ActionError> {
    let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
        return Ok(CredentialRead {
            name: None,
            token: None,
            found: false,
            literals: Vec::new(),
        });
    };
    match conveyor_store::secret::open_named_tx(&mut *conn, ctx.tenant, name).await {
        Ok(bytes) => {
            let token = bearer_from_secret(bytes.clone());
            let literals = pure::secret_literals(&bytes);
            Ok(CredentialRead {
                name: Some(name.to_owned()),
                token,
                found: true,
                literals,
            })
        }
        Err(conveyor_store::secret::SecretError::NotFound) => Ok(CredentialRead {
            name: Some(name.to_owned()),
            token: None,
            found: false,
            literals: Vec::new(),
        }),
        Err(error) => {
            tracing::error!(%error, secret = name, purpose, action = ACTION, "analyse.environment: open the sealed credential");
            Err(ActionError::internal())
        }
    }
}

struct IdentityProbe {
    out: IdentityOut,
    checks: Vec<CheckOut>,
}

async fn probe_identity(
    ctx: &ProbeCtx,
    base: &str,
    identity: &IdentityIn,
    credential: &CredentialRead,
) -> Result<IdentityProbe, ActionError> {
    let realm = identity.realm.trim();
    let client = identity.client.trim();
    let bearer = credential.token.as_deref();
    let mut checks: Vec<CheckOut> = Vec::new();

    let (credential_state, credential_evidence, credential_action) = match &credential.name {
        None => (
            CheckState::Unconfigured,
            "no identity credential secret is configured; values are never taken from the request"
                .to_owned(),
            Some(
                "Name a sealed tenant secret in identity.credential_secret (owner-gated)"
                    .to_owned(),
            ),
        ),
        Some(name) if !credential.found => (
            CheckState::Unconfigured,
            format!("sealed secret {name:?} is not configured"),
            Some(format!(
                "Create the sealed tenant secret {name:?} so the probe can read the identity admin API (owner-gated)"
            )),
        ),
        Some(name) if credential.token.is_none() => (
            CheckState::Unconfigured,
            format!("sealed secret {name:?} has no usable bearer token"),
            Some(format!(
                "Store a bearer token or {{\"token\": ...}} in the sealed secret {name:?} (owner-gated)"
            )),
        ),
        Some(name) => (
            CheckState::Ok,
            format!("sealed secret {name:?} resolved (value not echoed)"),
            None,
        ),
    };
    let credential_check = check_out(
        "identity_credential",
        credential_state,
        ctx.redact(credential_evidence),
        credential_action,
    );
    checks.push(credential_check.clone());

    // Realm observation.
    let realm_path = format!("/realms/{realm}");
    let realm_response = http_get(ctx, &format!("{base}{realm_path}"), bearer).await;
    let mut observed_claims: Vec<String> = Vec::new();
    let mut observed_roles: Vec<String> = Vec::new();
    let realm_check = match realm_response {
        Ok(response) if (200..300).contains(&response.status) => {
            let value: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
            let body_realm = value.get("realm").and_then(Value::as_str);
            observed_claims = string_array(value.get("claims"));
            observed_roles = string_array(value.get("roles"));
            let mismatch = body_realm.is_some_and(|observed| observed != realm);
            let state = if mismatch {
                CheckState::Mismatch
            } else {
                CheckState::Ok
            };
            let mut evidence = format!("GET {realm_path} -> {}", response.status);
            if let Some(observed) = body_realm {
                evidence.push_str(&format!(" realm={observed}"));
            }
            if !observed_claims.is_empty() {
                evidence.push_str(&format!(" claims=[{}]", observed_claims.join(", ")));
            }
            let owner_action = mismatch.then(|| {
                format!(
                    "Align realm {realm} on the target with the expected realm name (owner-gated)"
                )
            });
            check_out("identity_realm", state, ctx.redact(evidence), owner_action)
        }
        Ok(response) if response.status == 404 => check_out(
            "identity_realm",
            CheckState::Missing,
            ctx.redact(format!("GET {realm_path} -> 404")),
            Some(format!("Create realm {realm} on the target (owner-gated)")),
        ),
        Ok(response) if matches!(response.status, 401 | 403) => check_out(
            "identity_realm",
            CheckState::Blocked,
            ctx.redact(format!("GET {realm_path} -> {}", response.status)),
            Some(format!(
                "Grant the sealed credential read access to realm {realm} (owner-gated)"
            )),
        ),
        Ok(response) => check_out(
            "identity_realm",
            CheckState::Blocked,
            ctx.redact(format!("GET {realm_path} -> {}", response.status)),
            Some(format!("Fix the realm endpoint for {realm} (owner-gated)")),
        ),
        Err(reason) => check_out(
            "identity_realm",
            CheckState::Blocked,
            ctx.redact(format!("GET {realm_path} failed: {reason}")),
            Some(format!(
                "Make realm {realm} reachable on the target (owner-gated)"
            )),
        ),
    };
    checks.push(realm_check.clone());

    // Client observation.
    let client_path = format!("/realms/{realm}/clients/{client}");
    let client_response = http_get(ctx, &format!("{base}{client_path}"), bearer).await;
    let client_check = match client_response {
        Ok(response) if (200..300).contains(&response.status) => {
            let value: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
            let observed = value
                .get("clientId")
                .and_then(Value::as_str)
                .or_else(|| value.get("client_id").and_then(Value::as_str));
            let mismatch = observed.is_some_and(|observed| observed != client);
            let state = if mismatch {
                CheckState::Mismatch
            } else {
                CheckState::Ok
            };
            let mut evidence = format!("GET {client_path} -> {}", response.status);
            if let Some(observed) = observed {
                evidence.push_str(&format!(" clientId={observed}"));
            }
            let owner_action = mismatch.then(|| {
                format!("Align client {client} in realm {realm} with the expected client id (owner-gated)")
            });
            check_out("identity_client", state, ctx.redact(evidence), owner_action)
        }
        Ok(response) if response.status == 404 => check_out(
            "identity_client",
            CheckState::Missing,
            ctx.redact(format!("GET {client_path} -> 404")),
            Some(format!(
                "Create client {client} in realm {realm} (owner-gated)"
            )),
        ),
        Ok(response) if matches!(response.status, 401 | 403) => check_out(
            "identity_client",
            CheckState::Blocked,
            ctx.redact(format!("GET {client_path} -> {}", response.status)),
            Some(format!(
                "Grant the sealed credential read access to client {client} (owner-gated)"
            )),
        ),
        Ok(response) => check_out(
            "identity_client",
            CheckState::Blocked,
            ctx.redact(format!("GET {client_path} -> {}", response.status)),
            Some(format!(
                "Fix the client endpoint for {client} (owner-gated)"
            )),
        ),
        Err(reason) => check_out(
            "identity_client",
            CheckState::Blocked,
            ctx.redact(format!("GET {client_path} failed: {reason}")),
            Some(format!(
                "Make client {client} reachable on the target (owner-gated)"
            )),
        ),
    };
    checks.push(client_check.clone());

    // Users.
    let mut users: Vec<UserOut> = Vec::new();
    for expected in &identity.users {
        let username = expected.username.trim();
        let user_path = format!("/realms/{realm}/users/{username}");
        let response = http_get(ctx, &format!("{base}{user_path}"), bearer).await;
        let (state, roles, groups, attributes, evidence, owner_action) = match response {
            Ok(response) if (200..300).contains(&response.status) => {
                let value: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
                let roles = string_array(value.get("roles"));
                let groups = string_array(value.get("groups"));
                let attributes = string_map(value.get("attributes"));
                let mut mismatches: Vec<String> = Vec::new();
                let mut missing_roles: Vec<&str> = Vec::new();
                for role in &expected.roles {
                    if !roles.contains(role) {
                        missing_roles.push(role.as_str());
                    }
                }
                if !missing_roles.is_empty() {
                    mismatches.push(format!("missing roles [{}]", missing_roles.join(", ")));
                }
                let missing_groups: Vec<&str> = expected
                    .groups
                    .iter()
                    .filter(|group| !groups.iter().any(|observed| observed == group.as_str()))
                    .map(String::as_str)
                    .collect();
                if !missing_groups.is_empty() {
                    mismatches.push(format!("missing groups [{}]", missing_groups.join(", ")));
                }
                for (key, expected_value) in &expected.attributes {
                    match attributes.get(key) {
                        Some(actual) if actual == expected_value => {}
                        Some(actual) => mismatches.push(format!(
                            "attribute {key} expected {expected_value} observed {actual}"
                        )),
                        None => mismatches.push(format!("attribute {key} absent")),
                    }
                }
                let state = if mismatches.is_empty() {
                    CheckState::Ok
                } else {
                    CheckState::Mismatch
                };
                let evidence = format!(
                    "GET {user_path} -> {} roles=[{}] groups=[{}] attributes=[{}]",
                    response.status,
                    roles.join(", "),
                    groups.join(", "),
                    format_attributes(&attributes)
                );
                let owner_action = (!mismatches.is_empty()).then(|| {
                    format!(
                        "Update user {username} in realm {realm}: {} (owner-gated)",
                        mismatches.join("; ")
                    )
                });
                (state, roles, groups, attributes, evidence, owner_action)
            }
            Ok(response) if response.status == 404 => (
                CheckState::Missing,
                Vec::new(),
                Vec::new(),
                BTreeMap::new(),
                format!("GET {user_path} -> 404"),
                Some(format!(
                    "Create the demo user {username} in realm {realm} with the expected roles, groups and attributes (owner-gated)"
                )),
            ),
            Ok(response) if matches!(response.status, 401 | 403) => (
                CheckState::Blocked,
                Vec::new(),
                Vec::new(),
                BTreeMap::new(),
                format!("GET {user_path} -> {}", response.status),
                Some(format!(
                    "Grant the sealed credential read access to user {username} (owner-gated)"
                )),
            ),
            Ok(response) => (
                CheckState::Blocked,
                Vec::new(),
                Vec::new(),
                BTreeMap::new(),
                format!("GET {user_path} -> {}", response.status),
                Some(format!(
                    "Fix the user endpoint for {username} in realm {realm} (owner-gated)"
                )),
            ),
            Err(reason) => (
                CheckState::Blocked,
                Vec::new(),
                Vec::new(),
                BTreeMap::new(),
                format!("GET {user_path} failed: {reason}"),
                Some(format!(
                    "Make user {username} reachable on the target (owner-gated)"
                )),
            ),
        };
        let evidence = ctx.redact(evidence);
        checks.push(check_out(
            &format!("identity_user:{username}"),
            state,
            evidence.clone(),
            owner_action.clone(),
        ));
        for role in &roles {
            if !observed_roles.contains(role) {
                observed_roles.push(role.clone());
            }
        }
        for key in attributes.keys() {
            if !observed_claims.contains(key) {
                observed_claims.push(key.clone());
            }
        }
        users.push(UserOut {
            username: username.to_owned(),
            state,
            roles,
            groups,
            attributes,
            evidence,
            owner_action,
        });
    }
    observed_claims.sort();
    observed_claims.dedup();
    observed_roles.sort();
    observed_roles.dedup();

    // Claim names check.
    let claims_check = if identity.claim_names.is_empty() {
        None
    } else {
        let missing: Vec<&str> = identity
            .claim_names
            .iter()
            .filter(|claim| {
                !observed_claims
                    .iter()
                    .any(|observed| observed == claim.as_str())
            })
            .map(String::as_str)
            .collect();
        let state = if missing.is_empty() {
            CheckState::Ok
        } else {
            CheckState::Mismatch
        };
        let evidence = format!(
            "observed claims=[{}] missing=[{}]",
            observed_claims.join(", "),
            missing.join(", ")
        );
        let owner_action = (!missing.is_empty()).then(|| {
            format!(
                "Add the expected claim names [{}] to realm {realm}/client {client} (owner-gated)",
                missing.join(", ")
            )
        });
        let check = check_out("identity_claims", state, ctx.redact(evidence), owner_action);
        checks.push(check.clone());
        Some(check)
    };

    // Role values check.
    let roles_check = if identity.role_values.is_empty() {
        None
    } else {
        let missing: Vec<&str> = identity
            .role_values
            .iter()
            .filter(|role| {
                !observed_roles
                    .iter()
                    .any(|observed| observed == role.as_str())
            })
            .map(String::as_str)
            .collect();
        let state = if missing.is_empty() {
            CheckState::Ok
        } else {
            CheckState::Mismatch
        };
        let evidence = format!(
            "observed roles=[{}] missing=[{}]",
            observed_roles.join(", "),
            missing.join(", ")
        );
        let owner_action = (!missing.is_empty()).then(|| {
            format!(
                "Create or assign the expected role values [{}] in realm {realm} (owner-gated)",
                missing.join(", ")
            )
        });
        let check = check_out("identity_roles", state, ctx.redact(evidence), owner_action);
        checks.push(check.clone());
        Some(check)
    };

    // MFA requirement at acr_values=mfa.
    let mfa = if identity.check_mfa {
        let mfa_path = format!(
            "/realms/{realm}/protocol/openid-connect/auth?client_id={client}&acr_values=mfa"
        );
        let response = http_get(ctx, &format!("{base}{mfa_path}"), bearer).await;
        let (state, required, evidence, owner_action) = match response {
            Ok(response) if (200..300).contains(&response.status) => {
                let value: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
                let reported = value
                    .get("mfa_required")
                    .and_then(Value::as_bool)
                    .or_else(|| {
                        value
                            .get("acr_values")
                            .and_then(Value::as_str)
                            .map(|acr| acr.to_ascii_lowercase().contains("mfa"))
                    });
                match reported {
                    Some(true) => (
                        CheckState::Ok,
                        Some(true),
                        format!("GET {mfa_path} -> {} mfa_required=true", response.status),
                        None,
                    ),
                    Some(false) => (
                        CheckState::Mismatch,
                        Some(false),
                        format!("GET {mfa_path} -> {} mfa_required=false", response.status),
                        Some(format!(
                            "Enrol MFA for realm {realm} at acr_values=mfa (owner-gated)"
                        )),
                    ),
                    None => (
                        CheckState::Mismatch,
                        None,
                        format!(
                            "GET {mfa_path} -> {} without an mfa_required field",
                            response.status
                        ),
                        Some(format!(
                            "Confirm the MFA requirement of client {client} at acr_values=mfa (owner-gated)"
                        )),
                    ),
                }
            }
            Ok(response) if (300..400).contains(&response.status) => {
                let location = response.location.as_deref().unwrap_or_default();
                let location_redacted = safe_location(location);
                let required = location.to_ascii_lowercase().contains("mfa")
                    || location.to_ascii_lowercase().contains("otp")
                    || location.to_ascii_lowercase().contains("totp");
                if required {
                    (
                        CheckState::Ok,
                        Some(true),
                        format!(
                            "GET {mfa_path} -> {} Location: {location_redacted} acr_values=mfa",
                            response.status
                        ),
                        None,
                    )
                } else {
                    (
                        CheckState::Mismatch,
                        Some(false),
                        format!(
                            "GET {mfa_path} -> {} Location: {location_redacted} without an MFA challenge",
                            response.status
                        ),
                        Some(format!(
                            "Enrol MFA for realm {realm} at acr_values=mfa (owner-gated)"
                        )),
                    )
                }
            }
            Ok(response) if response.status == 404 => (
                CheckState::Unconfigured,
                None,
                format!("GET {mfa_path} -> 404"),
                Some(format!(
                    "Configure the login/MFA endpoint for client {client} in realm {realm} (owner-gated)"
                )),
            ),
            Ok(response) if matches!(response.status, 401 | 403) => (
                CheckState::Blocked,
                None,
                format!("GET {mfa_path} -> {}", response.status),
                Some(format!(
                    "Grant the sealed credential access to the MFA check for client {client} (owner-gated)"
                )),
            ),
            Ok(response) => (
                CheckState::Blocked,
                None,
                format!("GET {mfa_path} -> {}", response.status),
                Some(format!(
                    "Fix the MFA endpoint for realm {realm} (owner-gated)"
                )),
            ),
            Err(reason) => (
                CheckState::Blocked,
                None,
                format!("GET {mfa_path} failed: {reason}"),
                Some(format!(
                    "Make the MFA endpoint for realm {realm} reachable (owner-gated)"
                )),
            ),
        };
        let evidence = ctx.redact(evidence);
        let check = check_out(
            "identity_mfa",
            state,
            evidence.clone(),
            owner_action.clone(),
        );
        checks.push(check);
        Some(MfaOut {
            state,
            required,
            acr_values: "mfa".to_owned(),
            evidence,
            owner_action,
        })
    } else {
        None
    };

    Ok(IdentityProbe {
        out: IdentityOut {
            realm: realm.to_owned(),
            client: client.to_owned(),
            credential: credential_check,
            realm_check,
            client_check,
            claims_check,
            roles_check,
            claim_names: identity.claim_names.clone(),
            role_values: identity.role_values.clone(),
            observed_claims,
            observed_roles,
            users,
            mfa,
        },
        checks,
    })
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn string_map(value: Option<&Value>) -> BTreeMap<String, String> {
    value
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| {
                    value.as_str().map(|text| (key.clone(), text.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn format_attributes(attributes: &BTreeMap<String, String>) -> String {
    if attributes.is_empty() {
        String::new()
    } else {
        attributes
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

struct MailpitProbe {
    out: MailpitOut,
    check: CheckOut,
    staged: Option<StagedInsert>,
}

#[derive(Clone)]
struct StagedInsert {
    title: String,
    provenance: insert::Provenance,
    sanitized: insert::Sanitized,
    captured_at: String,
}

async fn probe_mailpit(
    ctx: &ProbeCtx,
    base: &str,
    mailpit: &MailpitIn,
    captured_at: &str,
    bearer: Option<&str>,
) -> Result<MailpitProbe, ActionError> {
    let list_path = format!(
        "/api/v1/messages?limit={}",
        mailpit.limit.unwrap_or(50).clamp(1, 200)
    );
    let response = http_get(ctx, &format!("{base}{list_path}"), bearer)
        .await
        .map_err(|reason| {
            ActionError::new(
                502,
                "mailpit_unreachable",
                format!("{ACTION}: the Mailpit API failed: {reason}"),
            )
        })?;
    if !(200..300).contains(&response.status) {
        return Err(ActionError::new(
            502,
            "mailpit_refused",
            format!(
                "{ACTION}: the Mailpit API answered HTTP {}",
                response.status
            ),
        ));
    }
    let listing: Value = serde_json::from_slice(&response.body).map_err(|_| {
        ActionError::new(
            502,
            "mailpit_invalid_response",
            format!("{ACTION}: the Mailpit message list is not JSON"),
        )
    })?;
    let messages = listing
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut selected: Option<String> = None;
    for message in &messages {
        let id = message
            .get("ID")
            .or_else(|| message.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if id.is_empty() {
            continue;
        }
        let addresses = mailpit_addresses(message);
        if addresses
            .iter()
            .any(|address| pure::recipient_matches(&mailpit.recipient, address))
        {
            selected = Some(id);
            break;
        }
    }

    let Some(message_id) = selected else {
        let evidence = ctx.redact(format!(
            "no Mailpit message matched recipient pattern {}",
            mailpit.recipient
        ));
        let check = check_out(
            "mailpit",
            CheckState::Pending,
            evidence,
            Some(
                "Send the confirmation email to the run address and re-run the probe (owner-gated)"
                    .to_string(),
            ),
        );
        return Ok(MailpitProbe {
            out: MailpitOut {
                state: "pending".to_owned(),
                reason: Some("no_message".to_owned()),
                recipient: mailpit.recipient.clone(),
                confirmation_link_found: false,
                confirmation_link: None,
                message_id: None,
                capture_record: None,
                document: None,
            },
            check,
            staged: None,
        });
    };

    let detail_path = format!("/api/v1/message/{message_id}");
    let detail_response = http_get(ctx, &format!("{base}{detail_path}"), bearer)
        .await
        .map_err(|reason| {
            ActionError::new(
                502,
                "mailpit_unreachable",
                format!("{ACTION}: the Mailpit message read failed: {reason}"),
            )
        })?;
    if !(200..300).contains(&detail_response.status) {
        return Err(ActionError::new(
            502,
            "mailpit_refused",
            format!(
                "{ACTION}: the Mailpit API answered HTTP {} for message {message_id}",
                detail_response.status
            ),
        ));
    }
    let detail: Value = serde_json::from_slice(&detail_response.body).map_err(|_| {
        ActionError::new(
            502,
            "mailpit_invalid_response",
            format!("{ACTION}: the Mailpit message is not JSON"),
        )
    })?;
    let html = detail
        .get("HTML")
        .or_else(|| detail.get("html"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if html.trim().is_empty() {
        let check = check_out(
            "mailpit",
            CheckState::Pending,
            ctx.redact(format!("message {message_id} carries no HTML body")),
            Some(
                "Wait for a confirmation message with an HTML body and re-run the probe (owner-gated)"
                    .to_string(),
            ),
        );
        return Ok(MailpitProbe {
            out: MailpitOut {
                state: "pending".to_owned(),
                reason: Some("no_html".to_owned()),
                recipient: mailpit.recipient.clone(),
                confirmation_link_found: false,
                confirmation_link: None,
                message_id: Some(message_id),
                capture_record: None,
                document: None,
            },
            check,
            staged: None,
        });
    }

    let raw_link = pure::extract_confirmation_link(&html);
    let confirmation_link = raw_link.as_deref().map(pure::redact_confirmation_link);
    let sanitized =
        insert::sanitize(&html, mailpit.origin.as_deref()).map_err(|error| match error {
            insert::SanitizeError::Empty => {
                invalid("mailpit", "empty", "the captured email HTML is empty")
            }
            insert::SanitizeError::TooLarge { bytes, cap } => invalid(
                "mailpit",
                "too_large",
                format!("the captured email HTML is {bytes} bytes; the cap is {cap} bytes"),
            ),
        })?;

    let provenance = insert::Provenance {
        source_message_id: message_id.clone(),
        captured_at: captured_at.to_owned(),
        run_address: mailpit.run_address.trim().to_owned(),
        deployed_sha: mailpit.deployed_sha.trim().to_owned(),
    };
    let stripped_count = sanitized
        .stripped_scripts
        .saturating_add(sanitized.stripped_pixels)
        .saturating_add(sanitized.stripped_handlers)
        .saturating_add(sanitized.redacted_links);
    let capture_record = CaptureRecordOut {
        message_id: message_id.clone(),
        captured_at: captured_at.to_owned(),
        run_address: provenance.run_address.clone(),
        deployed_sha: provenance.deployed_sha.clone(),
        byte_size: sanitized.byte_size,
        stripped_scripts: sanitized.stripped_scripts,
        stripped_pixels: sanitized.stripped_pixels,
        stripped_handlers: sanitized.stripped_handlers,
        redacted_links: sanitized.redacted_links,
        stripped_count,
    };
    let check = check_out(
        "mailpit",
        CheckState::Ok,
        ctx.redact(format!(
            "message {message_id} matched {}; {} bytes stored, {} stripped/redacted",
            mailpit.recipient, sanitized.byte_size, stripped_count
        )),
        None,
    );
    Ok(MailpitProbe {
        out: MailpitOut {
            state: "captured".to_owned(),
            reason: None,
            recipient: mailpit.recipient.clone(),
            confirmation_link_found: raw_link.is_some(),
            confirmation_link,
            message_id: Some(message_id.clone()),
            capture_record: Some(capture_record),
            document: None,
        },
        check,
        staged: Some(StagedInsert {
            title: format!("Email static insert: {message_id}"),
            provenance,
            sanitized,
            captured_at: captured_at.to_owned(),
        }),
    })
}

fn mailpit_addresses(message: &Value) -> Vec<String> {
    let mut addresses: Vec<String> = Vec::new();
    let field = message.get("To").or_else(|| message.get("to"));
    match field {
        Some(Value::Array(items)) => {
            for item in items {
                push_address(item, &mut addresses);
            }
        }
        Some(item) => push_address(item, &mut addresses),
        None => {}
    }
    addresses
}

fn push_address(item: &Value, addresses: &mut Vec<String>) {
    match item {
        Value::String(address) => addresses.push(address.clone()),
        Value::Object(map) => {
            if let Some(address) = map
                .get("Address")
                .or_else(|| map.get("address"))
                .and_then(Value::as_str)
            {
                addresses.push(address.to_owned());
            }
        }
        _ => {}
    }
}

// ── helpers: documents and small utilities ──────────────────────────────────────────────────

#[derive(Clone)]
struct RenderedDoc {
    role: &'static str,
    file_name: &'static str,
    title: String,
    content_type: &'static str,
    id: String,
    hash: String,
    byte_size: usize,
    body: String,
}

struct PreparedDocuments {
    package: PackageFields,
    generated_at: String,
    accounts: RenderedDoc,
    prerequisites: RenderedDoc,
    setup_log: RenderedDoc,
    descriptor: RenderedDoc,
    owner_actions: Vec<OwnerAction>,
    scan: ScanReport,
}

fn render_meta(
    role: &'static str,
    file_name: &'static str,
    title: &str,
    content_type: &'static str,
    body: &str,
) -> RenderedDoc {
    let hash = hex_sha256(body.as_bytes());
    let id = stable_id(role, &hash);
    RenderedDoc {
        role,
        file_name,
        title: title.to_owned(),
        content_type,
        id,
        hash,
        byte_size: body.len(),
        body: body.to_owned(),
    }
}

fn document_summary(
    overall: &str,
    identity: Option<&IdentityOut>,
    mailpit: Option<&MailpitOut>,
    windows: Option<&WindowEvaluation>,
) -> BTreeMap<String, String> {
    let mut summary = BTreeMap::new();
    summary.insert("overall".to_owned(), overall.to_owned());
    if let Some(identity) = identity {
        let ok_users = identity
            .users
            .iter()
            .filter(|user| user.state == CheckState::Ok)
            .count();
        summary.insert(
            "identity".to_owned(),
            format!(
                "realm={} client={} credential={} users_ok={}/{} mfa_required={}",
                identity.realm,
                identity.client,
                identity.credential.state.as_str(),
                ok_users,
                identity.users.len(),
                identity
                    .mfa
                    .as_ref()
                    .and_then(|mfa| mfa.required)
                    .map(|required| required.to_string())
                    .unwrap_or_else(|| "unknown".to_owned())
            ),
        );
    }
    if let Some(mailpit) = mailpit {
        summary.insert(
            "mailpit".to_owned(),
            format!(
                "state={} reason={} message_id={} confirmation_link_found={} byte_size={}",
                mailpit.state,
                mailpit.reason.as_deref().unwrap_or("-"),
                mailpit.message_id.as_deref().unwrap_or("-"),
                mailpit.confirmation_link_found,
                mailpit
                    .capture_record
                    .as_ref()
                    .map(|record| record.byte_size.to_string())
                    .unwrap_or_else(|| "-".to_owned())
            ),
        );
    }
    if let Some(windows) = windows {
        summary.insert(
            "windows".to_owned(),
            format!(
                "readiness={} slot_verdict={} queue_verdict={} earliest_bookable={} latest_bookable={} confirmation_required={}",
                windows.readiness,
                windows.slot_verdict,
                windows.queue_verdict,
                windows.earliest_bookable,
                windows.latest_bookable,
                windows.requires_confirmation
            ),
        );
    }
    summary
}

async fn store_environment_document(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    doc: &RenderedDoc,
    package: &PackageFields,
    generated_at: &str,
) -> Result<EmittedDocumentOut, ActionError> {
    let mut meta = Map::new();
    meta.insert("environment_document".to_owned(), json!(doc.role));
    meta.insert("package".to_owned(), json!(package.package.as_str()));
    meta.insert("version".to_owned(), json!(package.version.as_str()));
    meta.insert(
        "deployed_sha".to_owned(),
        json!(package.deployed_sha.as_str()),
    );
    meta.insert("generated_at".to_owned(), json!(generated_at));
    meta.insert("content_id".to_owned(), json!(doc.id.as_str()));
    meta.insert("content_hash".to_owned(), json!(doc.hash.as_str()));
    meta.insert("scan".to_owned(), json!("passed"));
    let title = format!("{} — {}", doc.title, package.package);
    let new_doc = NewBytesDocument {
        action: ACTION,
        title: &title,
        content_type: doc.content_type,
        kind: "document",
        project_id: None,
        card_id: None,
        parent_document_id: None,
        category: None,
        unit: None,
        meta: Some(Value::Object(meta)),
    };
    let (stored, _version) =
        create_from_bytes(conn, &ctx.call(), new_doc, doc.body.as_bytes().to_vec()).await?;
    Ok(EmittedDocumentOut {
        name: doc.file_name.to_owned(),
        id: doc.id.clone(),
        document_id: stored.id,
        title,
        content_type: doc.content_type.to_owned(),
        content_hash: stored.content_hash.unwrap_or_else(|| doc.hash.clone()),
        byte_size: doc.byte_size,
        generated_at: generated_at.to_owned(),
    })
}

async fn store_mailpit_insert(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    staged: &StagedInsert,
) -> Result<EmittedDocumentOut, ActionError> {
    let mut meta = Map::new();
    staged.provenance.insert_into(&mut meta);
    staged.sanitized.insert_counts(&mut meta);
    meta.insert("sanitized".to_owned(), json!(true));
    meta.insert("environment_probe".to_owned(), json!(true));
    let bytes = staged.sanitized.html.as_bytes().to_vec();
    let hash = hex_sha256(&bytes);
    let id = stable_id("insert", &hash);
    let title = staged.title.clone();
    let new_doc = NewBytesDocument {
        action: ACTION,
        title: &title,
        content_type: "text/html",
        kind: "document",
        project_id: None,
        card_id: None,
        parent_document_id: None,
        category: None,
        unit: None,
        meta: Some(Value::Object(meta)),
    };
    let (stored, _version) = create_from_bytes(conn, &ctx.call(), new_doc, bytes).await?;
    Ok(EmittedDocumentOut {
        name: "mailpit_static_insert.html".to_owned(),
        id,
        document_id: stored.id,
        title,
        content_type: "text/html".to_owned(),
        content_hash: stored.content_hash.unwrap_or(hash),
        byte_size: staged.sanitized.byte_size,
        generated_at: staged.captured_at.clone(),
    })
}

fn owner_action_key(check_name: &str) -> String {
    if check_name == "identity_credential" {
        return "configure_identity_credential".to_owned();
    }
    if check_name == "identity_mfa" {
        return "configure_mfa".to_owned();
    }
    if let Some(user) = check_name.strip_prefix("identity_user:") {
        return format!("fix_user_{}", sanitize_key(user));
    }
    format!("fix_{}", sanitize_key(check_name))
}

fn sanitize_key(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn hex_sha256(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn stable_id(prefix: &str, seed: &str) -> String {
    let hash = hex_sha256(seed.as_bytes());
    format!("{prefix}-{}", &hash[..16])
}

fn is_metadata_host(host: &str) -> bool {
    matches!(
        host,
        "169.254.169.254" | "169.254.170.2" | "fd00:ec2::254" | "metadata" | "instance-data"
    )
}

fn check_endpoint(field: &str, raw: &str, allow_private: bool) -> Result<String, ActionError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(invalid(field, "required", format!("{field} is required")));
    }
    let parsed = url::Url::parse(raw).map_err(|_| {
        invalid(
            field,
            "not_a_url",
            format!("{field} must be an absolute http(s) URL"),
        )
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(invalid(
            field,
            "not_a_url",
            format!("{field} must be an http(s) URL"),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(invalid(
            field,
            "credentials_not_allowed",
            format!(
                "{field} must not embed credentials; pass the credential through a sealed secret"
            ),
        ));
    }
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| invalid(field, "no_host", format!("{field} names no host")))?;
    let lowered = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if is_metadata_host(&lowered) {
        return Err(invalid(
            field,
            "metadata_target_refused",
            format!("{field} names a metadata endpoint, which is refused in every case"),
        ));
    }
    if pure::is_private_host(&lowered) && !allow_private {
        return Err(invalid(
            field,
            "private_network_not_allowed",
            format!(
                "{field} is a private, loopback or link-local endpoint; it needs allow_private_network: true (explicit opt-in)"
            ),
        ));
    }
    Ok(parsed.as_str().trim_end_matches('/').to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_ids_and_hashes_are_stable() {
        let first = stable_id("accounts", "hello");
        let second = stable_id("accounts", "hello");
        assert_eq!(first, second);
        assert_eq!(hex_sha256(b"abc").len(), 64);
    }
}
