#![forbid(unsafe_code)]
//! `conveyor admin provision` — one idempotent tenant-provisioning command for the U2 tenants.
//!
//! The routine itself lives in [`conveyor_store::provisioning`]; this module resolves the
//! three tenant presets (C = `commonpractice`, A = `merqi`, B = `raisemyticket`) and hands the
//! explicit command-line values to it.
//!
//! Exact invocation for the three real tenants (run C first, then A and B):
//!
//! ```sh
//! conveyor admin provision --tenant commonpractice \
//!   --admin-email <admin-email> --admin-name "<admin name>" [--licence-token-stdin]
//! conveyor admin provision --tenant merqi \
//!   --admin-email <admin-email> --admin-name "<admin name>" [--licence-token-stdin]
//! conveyor admin provision --tenant raisemyticket \
//!   --admin-email <admin-email> --admin-name "<admin name>" [--licence-token-stdin]
//! ```
//!
//! `--name` and `--site-slug` default to the preset for a known slug and are required for any
//! other slug. A second run converges: same tenant id, no duplicate domains or capabilities,
//! no duplicate entitlement or secret.

use conveyor_store as store;
use sqlx::PgPool;
use uuid::Uuid;

/// `(tenant slug, display name, website site slug)` for the three real tenants.
///
/// The website model has three site slugs (`merqi`, `raisemytickets`, `commonpractice`); the
/// tenant slug for B is `raisemyticket` (the company) while its site slug is `raisemytickets`.
pub const PRESETS: [(&str, &str, &str); 3] = [
    ("commonpractice", "Common Practice", "commonpractice"),
    ("merqi", "Merqi", "merqi"),
    ("raisemyticket", "RaiseMyTicket", "raisemytickets"),
];

/// The preset `(display name, site slug)` for a tenant slug, when one is named.
pub fn preset(slug: &str) -> Option<(&'static str, &'static str)> {
    PRESETS
        .iter()
        .find(|(key, _, _)| *key == slug)
        .map(|(_, name, site_slug)| (*name, *site_slug))
}

/// What the command needs.
#[derive(Clone, Debug)]
pub struct ProvisionArgs<'a> {
    /// The canonical tenant slug.
    pub tenant: &'a str,
    /// The tenant's display name; the preset's when omitted for a known slug.
    pub name: Option<&'a str>,
    /// The website site slug; the preset's when omitted for a known slug.
    pub site_slug: Option<&'a str>,
    /// The first admin's verified email.
    pub admin_email: &'a str,
    /// The first admin's display name.
    pub admin_name: &'a str,
    /// Adopt this tenant id instead of resolving by slug / minting one.
    pub tenant_id: Option<Uuid>,
    /// A licence bearer read from stdin; sealed as `licence.token` when absent.
    pub licence_token: Option<&'a str>,
}

/// Provision (or converge) one tenant through the shared store routine.
pub async fn run(
    pool: &PgPool,
    args: &ProvisionArgs<'_>,
    app_key: &str,
) -> Result<store::provisioning::ProvisionedTenant, String> {
    let slug = args.tenant.trim();
    let (preset_name, preset_site_slug) = preset(slug).unwrap_or(("", ""));
    let name = args
        .name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(preset_name);
    if name.is_empty() {
        return Err(format!("no preset name for tenant {slug:?}; pass --name"));
    }
    let site_slug = args
        .site_slug
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(preset_site_slug);
    if site_slug.is_empty() {
        return Err(format!(
            "no preset site slug for tenant {slug:?}; pass --site-slug"
        ));
    }
    store::provisioning::provision(
        pool,
        &store::provisioning::TenantProvision {
            slug,
            name,
            site_slug,
            admin_email: args.admin_email,
            admin_name: args.admin_name,
            tenant_id: args.tenant_id,
            licence_token: args.licence_token,
            request_id: Some("admin.provision"),
        },
        app_key,
    )
    .await
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_tenants_resolve_their_presets() {
        assert_eq!(
            preset("commonpractice"),
            Some(("Common Practice", "commonpractice"))
        );
        assert_eq!(preset("merqi"), Some(("Merqi", "merqi")));
        assert_eq!(
            preset("raisemyticket"),
            Some(("RaiseMyTicket", "raisemytickets"))
        );
        assert_eq!(preset("another-tenant"), None);
    }
}
