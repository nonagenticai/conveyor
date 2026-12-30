#![forbid(unsafe_code)]
//! The shared tenant-provisioning routine for the U2 console tenants (#2377 U2).
//!
//! One idempotent path provisions a tenant: the tenant row and its default portfolio (through
//! [`crate::platform::create`]), the first admin's human principal and membership, the seven
//! default capability domains, the starter capability set, the active conveyor entitlement, the
//! website site slug (`tenant.settings.site_slug`) and — when a bearer is supplied — the sealed
//! `licence.token` secret. It is written for tenant C (`commonpractice`) first and reused
//! unchanged for A (`merqi`) and B (`raisemyticket`).
//!
//! Every step converges on a second run: the tenant id is resolved by slug (or adopted from the
//! caller), `platform::create` is idempotent by id, the seven default domains are ensured lazily,
//! a starter capability is created only when its code is absent, `site_slug` is written only
//! when it differs, the entitlement is only upserted when it is not already active, and a sealed
//! `licence.token` is created once (a later rotation is the secret's own `rotate` path).
//!
//! RLS is the backstop everywhere tenant-owned rows are written: each block opens one
//! `begin_scoped` transaction and uses the tenant-scoped store helpers, so a cross-tenant write
//! cannot land and the routine itself is safe to call for every tenant.

use std::collections::HashMap;

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::audit::{self, AuditEntry};
use crate::capability::{self, CapabilityStoreError, NewCapability};
use crate::capability_domain;
use crate::licence::{self, LicenceUpsert};
use crate::platform::{self, PlatformError};
use crate::scope::begin_scoped;
use crate::secret::{self, SecretError};

/// One starter capability the provisioning routine creates in a new tenant.
#[derive(Clone, Copy, Debug)]
pub struct StarterCapability {
    /// The tenant-unique capability code.
    pub code: &'static str,
    /// The display label.
    pub label: &'static str,
    /// One of the seven default domain codes.
    pub domain: &'static str,
    /// What the capability covers.
    pub description: &'static str,
    /// The ordered action patterns this capability covers.
    pub action_patterns: &'static [&'static str],
}

/// The starter capability set, with its domain mapping to the seven defaults (C-U1): the starter
/// codes stay unchanged, and every starter domain is one of `DOMAIN_CODES`. The codes avoid the
/// 24 active catalogue C-IDs so the tenant's agent capabilities and the business catalogue
/// coexist without colliding.
pub const STARTER_CAPABILITIES: &[StarterCapability] = &[
    StarterCapability {
        code: "content",
        label: "Content",
        domain: "market_content",
        description: "Content authoring and production: blog, documents, media, decks and studio.",
        action_patterns: &[
            "blog.*",
            "documents.*",
            "produce.*",
            "decks.*",
            "studio.*",
            "media.*",
            "music.*",
        ],
    },
    StarterCapability {
        code: "website",
        label: "Website",
        domain: "market_content",
        description: "Website planning, publishing and verification.",
        action_patterns: &["site.*", "websites.*"],
    },
    StarterCapability {
        code: "marketing",
        label: "Marketing",
        domain: "market_content",
        description: "Campaigns, outbound email and marketing operations.",
        action_patterns: &[
            "marketing.*",
            "email.*",
            "campaign.*",
            "newsletter.*",
            "strategy.*",
        ],
    },
    StarterCapability {
        code: "sales_crm",
        label: "Sales & CRM",
        domain: "market_content",
        description: "Leads, contacts and the sales pipeline.",
        action_patterns: &["crm.*", "lead.*", "sales.*", "contact.*"],
    },
    StarterCapability {
        code: "fulfilment",
        label: "Fulfilment",
        domain: "delivery_operations",
        description: "Orders, editions and product delivery.",
        action_patterns: &[
            "fulfilment.*",
            "delivery.*",
            "order.*",
            "edition.*",
            "download.*",
        ],
    },
    StarterCapability {
        code: "conversation",
        label: "Conversation",
        domain: "platform_tools",
        description: "Chat, coaching and meeting conversations.",
        action_patterns: &["conversation.*", "chat.*", "coaching.*", "meeting.*"],
    },
    StarterCapability {
        code: "research_insight",
        label: "Research & insight",
        domain: "measurement_data",
        description: "Research, knowledge retrieval and analysis.",
        action_patterns: &["research.*", "knowledge.*", "retrieval.*", "analyse.*"],
    },
    StarterCapability {
        code: "money",
        label: "Money",
        domain: "measurement_data",
        description: "Billing, usage and metering.",
        action_patterns: &["money.*", "billing.*", "usage.*", "metrics.*"],
    },
    StarterCapability {
        code: "operations_governance",
        label: "Operations & governance",
        domain: "organisation_governance",
        description: "Operations, approvals, authority, capabilities and the tenant workspace.",
        action_patterns: &[
            "operations.*",
            "ops.*",
            "approvals.*",
            "authority.*",
            "capabilities.*",
            "capability_domains.*",
            "capability_agents.*",
            "programmes.*",
            "portfolio.*",
            "projects.*",
            "cards.*",
            "boards.*",
            "runs.*",
            "jobs.*",
            "schedules.*",
            "members.*",
            "roles.*",
            "invites.*",
            "tools.*",
            "feedback.*",
        ],
    },
];

/// What one provisioning run needs.
#[derive(Clone, Debug)]
pub struct TenantProvision<'a> {
    /// The canonical tenant slug (`commonpractice`, `merqi`, `raisemyticket`).
    pub slug: &'a str,
    /// The tenant's display name.
    pub name: &'a str,
    /// The website site slug (`commonpractice`, `merqi`, `raisemytickets`), stored in
    /// `tenant.settings.site_slug`.
    pub site_slug: &'a str,
    /// The first admin's verified email — the identity key.
    pub admin_email: &'a str,
    /// The first admin's display name.
    pub admin_name: &'a str,
    /// Adopt this tenant id instead of resolving by slug or minting one.
    pub tenant_id: Option<Uuid>,
    /// A licence bearer to seal as the tenant's `licence.token` when the secret is absent.
    pub licence_token: Option<&'a str>,
    /// The audit request id (defaults to `tenant.provision`).
    pub request_id: Option<&'a str>,
}

/// What one provisioning run did.
#[derive(Clone, Debug)]
pub struct ProvisionedTenant {
    /// The tenant id.
    pub tenant_id: Uuid,
    /// The tenant slug.
    pub slug: String,
    /// The website site slug stored in `tenant.settings.site_slug`.
    pub site_slug: String,
    /// The first admin's `app_user.id`.
    pub admin_user_id: Uuid,
    /// True when this run created the admin's human row.
    pub created_admin: bool,
    /// The seven default capability domains ensured.
    pub domains: usize,
    /// Starter capabilities created by this run (0 on a converged re-run).
    pub created_capabilities: usize,
    /// Every active capability the tenant holds after the run.
    pub total_capabilities: usize,
    /// True once the conveyor entitlement row is active.
    pub licence_active: bool,
    /// True when this run sealed the supplied bearer as `licence.token`.
    pub licence_secret_created: bool,
}

impl ProvisionedTenant {
    /// The CLI's machine-readable line (never includes a credential).
    pub fn json(&self) -> Value {
        json!({
            "tenant_id": self.tenant_id,
            "slug": self.slug,
            "site_slug": self.site_slug,
            "admin_user_id": self.admin_user_id,
            "created_admin": self.created_admin,
            "domains": self.domains,
            "created_capabilities": self.created_capabilities,
            "total_capabilities": self.total_capabilities,
            "licence_active": self.licence_active,
            "licence_secret_created": self.licence_secret_created,
        })
    }
}

/// Why provisioning failed.
#[derive(Debug, thiserror::Error)]
pub enum ProvisionError {
    /// The database refused a read or write.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// The platform create path refused (a slug held by another id, a non-human email).
    #[error("platform: {0}")]
    Platform(#[from] PlatformError),
    /// A capability store write was refused.
    #[error("capability: {0}")]
    Capability(#[from] CapabilityStoreError),
    /// Sealing or creating the licence secret was refused.
    #[error("secret: {0}")]
    Secret(#[from] SecretError),
    /// The audit row was refused.
    #[error("audit: {0}")]
    Audit(#[from] audit::AuditError),
    /// A provisioning input is missing or malformed.
    #[error("invalid provisioning input: {0}")]
    Invalid(String),
}

/// Provision (or converge) one tenant, idempotently.
pub async fn provision(
    pool: &PgPool,
    spec: &TenantProvision<'_>,
    app_key: &str,
) -> Result<ProvisionedTenant, ProvisionError> {
    let slug = spec.slug.trim();
    let name = spec.name.trim();
    let site_slug = spec.site_slug.trim();
    let admin_email = spec.admin_email.trim();
    let admin_name = spec.admin_name.trim();
    if slug.is_empty() {
        return Err(ProvisionError::Invalid("slug must not be empty".to_owned()));
    }
    if name.is_empty() {
        return Err(ProvisionError::Invalid("name must not be empty".to_owned()));
    }
    if site_slug.is_empty() {
        return Err(ProvisionError::Invalid(
            "site_slug must not be empty".to_owned(),
        ));
    }
    if admin_email.is_empty() {
        return Err(ProvisionError::Invalid(
            "admin_email must not be empty".to_owned(),
        ));
    }
    if admin_name.is_empty() {
        return Err(ProvisionError::Invalid(
            "admin_name must not be empty".to_owned(),
        ));
    }
    let licence_token = match spec.licence_token {
        Some(raw) => {
            let token = raw.trim();
            if token.is_empty() {
                return Err(ProvisionError::Invalid("licence_token is empty".to_owned()));
            }
            Some(token.to_owned())
        }
        None => None,
    };

    // Resolve the tenant id: an explicit id is adopted, otherwise an existing slug converges
    // and a fresh tenant gets a v7 id that `platform::create` will insert.
    let (tenant, existing_tenant) = match spec.tenant_id {
        Some(id) => {
            let tenant = TenantId::from_uuid(id)
                .map_err(|error| ProvisionError::Invalid(format!("tenant id: {error}")))?;
            let existing = crate::tenants::id_by_slug(pool, slug).await? == Some(tenant);
            (tenant, existing)
        }
        None => match crate::tenants::id_by_slug(pool, slug).await? {
            Some(found) => (found, true),
            None => (
                TenantId::from_uuid(Uuid::now_v7())
                    .map_err(|error| ProvisionError::Invalid(format!("tenant id: {error}")))?,
                false,
            ),
        },
    };

    // Converge the first admin's human principal first so the tenant audit row names a person.
    let mut tx = begin_scoped(pool, tenant).await?;
    let (admin_user_id, created_admin) =
        platform::ensure_human(&mut tx, admin_email, admin_name).await?;
    tx.commit().await?;

    // An existing tenant converges: `platform::create` writes a `tenant_created` audit row and
    // bumps the admin membership version, so a repeated provision must not call it.
    if !existing_tenant {
        platform::create(
            pool,
            platform::NewTenant {
                tenant,
                slug,
                name,
                email: admin_email,
                display_name: admin_name,
                actor: Some(admin_user_id),
                request_id: spec.request_id.or(Some("tenant.provision")),
            },
        )
        .await?;
    }

    // Domain vocabulary, starter capabilities, site slug and the sealed licence bearer commit
    // together in one tenant-scoped transaction.
    let mut tx = begin_scoped(pool, tenant).await?;
    let domains = capability_domain::ensure_capability_domains_tx(&mut tx, tenant).await?;
    let domain_count = domains.len();
    let mut domain_by_code: HashMap<String, Uuid> = HashMap::with_capacity(domains.len());
    for domain in &domains {
        domain_by_code.insert(domain.code.clone(), domain.id);
    }

    let mut created_capabilities = 0usize;
    for starter in STARTER_CAPABILITIES {
        if capability::get_capability_by_code_tx(&mut tx, tenant, starter.code)
            .await?
            .is_some()
        {
            continue;
        }
        let action_patterns: Vec<String> = starter
            .action_patterns
            .iter()
            .map(|pattern| (*pattern).to_owned())
            .collect();
        capability::install_capability_tx(
            &mut tx,
            tenant,
            &NewCapability {
                portfolio_id: None,
                parent_id: None,
                domain_id: domain_by_code.get(starter.domain).copied(),
                code: starter.code.to_owned(),
                label: starter.label.to_owned(),
                description: starter.description.to_owned(),
                status: "active".to_owned(),
                meta: json!({ "starter": true }),
                action_patterns,
            },
        )
        .await?;
        created_capabilities += 1;
    }

    let mut site_slug_changed = false;
    if let Some(row) = crate::actions::tenant_get(&mut tx, tenant).await? {
        let mut settings = row.settings.clone();
        if !settings.is_object() {
            settings = json!({});
        }
        let current = settings
            .get("site_slug")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if current.as_deref() != Some(site_slug) {
            settings["site_slug"] = Value::String(site_slug.to_owned());
            crate::actions::tenant_update_settings(&mut tx, tenant, &settings, None)
                .await?
                .map_err(|_| {
                    ProvisionError::Invalid(
                        "the tenant vanished while setting the site slug".to_owned(),
                    )
                })?;
            site_slug_changed = true;
        }
    }

    let mut licence_secret_created = false;
    if let Some(token) = licence_token.as_deref()
        && !secret::exists_named_tx(&mut tx, tenant, "licence.token").await?
    {
        secret::create_secret_tx(&mut tx, tenant, "licence.token", token.as_bytes(), "tenant")
            .await?;
        licence_secret_created = true;
    }

    let total_capabilities: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM capability WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&mut *tx)
            .await?;
    let total_capabilities = usize::try_from(total_capabilities).unwrap_or(0);

    if !existing_tenant || created_capabilities > 0 || licence_secret_created || site_slug_changed {
        audit::record(
            &mut tx,
            tenant,
            &AuditEntry {
                actor_id: Some(admin_user_id),
                actor_kind: "user".to_owned(),
                action: "tenant.provisioned".to_owned(),
                status: "ok".to_owned(),
                resource_type: Some("tenant".to_owned()),
                resource_id: Some(tenant.as_uuid()),
                request_id: spec.request_id.map(str::to_owned),
                details: json!({
                    "slug": slug,
                    "site_slug": site_slug,
                    "domains": domain_count,
                    "created_capabilities": created_capabilities,
                    "total_capabilities": total_capabilities,
                    "licence_secret_created": licence_secret_created,
                }),
            },
        )
        .await?;
    }
    tx.commit().await?;

    // The active entitlement row is what the invocation gate requires; an already-active row
    // is left untouched, so a second run writes nothing.
    let licence_active = match licence::get(pool, tenant, app_key).await? {
        Some(row) if row.status == "active" => true,
        _ => {
            licence::upsert(
                pool,
                tenant,
                app_key,
                &LicenceUpsert {
                    status: "active".to_owned(),
                    expires_at: None,
                    raw: json!({ "provisioned": true }),
                },
            )
            .await?;
            true
        }
    };

    Ok(ProvisionedTenant {
        tenant_id: tenant.as_uuid(),
        slug: slug.to_owned(),
        site_slug: site_slug.to_owned(),
        admin_user_id,
        created_admin,
        domains: domain_count,
        created_capabilities,
        total_capabilities,
        licence_active,
        licence_secret_created,
    })
}
