//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "backfill_agent_bundle.rs"]
mod backfill_agent_bundle;
#[path = "billing_metering.rs"]
mod billing_metering;
#[path = "billing_teardown.rs"]
mod billing_teardown;
#[path = "bundle_apply_rows.rs"]
mod bundle_apply_rows;
#[path = "bundle_ensure_apply.rs"]
mod bundle_ensure_apply;
#[path = "bundle_ensure_plan.rs"]
mod bundle_ensure_plan;
#[path = "bundle_grants.rs"]
mod bundle_grants;
#[path = "catalogue_apps.rs"]
mod catalogue_apps;
#[path = "catalogue_offerings.rs"]
mod catalogue_offerings;
#[path = "catalogue_plans.rs"]
mod catalogue_plans;
#[path = "close_dormant_terms.rs"]
mod close_dormant_terms;
#[path = "command_argv.rs"]
mod command_argv;
#[path = "command_expire_stale.rs"]
mod command_expire_stale;
#[path = "command_reap_expired.rs"]
mod command_reap_expired;
#[path = "command_reconcile_metering.rs"]
mod command_reconcile_metering;
#[path = "command_revoke_expired_tokens.rs"]
mod command_revoke_expired_tokens;
#[path = "dependencies.rs"]
mod dependencies;
#[path = "ensure_kali_app.rs"]
mod ensure_kali_app;
#[path = "fr_test_unlimited.rs"]
mod fr_test_unlimited;
#[path = "internal_bundles.rs"]
mod internal_bundles;
#[path = "internal_ensure.rs"]
mod internal_ensure;
#[path = "internal_reads.rs"]
mod internal_reads;
#[path = "internal_seat.rs"]
mod internal_seat;
#[path = "introspect.rs"]
mod introspect;
#[path = "issuance.rs"]
mod issuance;
#[path = "licence_admin.rs"]
mod licence_admin;
#[path = "licence_tokens.rs"]
mod licence_tokens;
#[path = "metrics.rs"]
mod metrics;
#[path = "metrics_families.rs"]
mod metrics_families;
#[path = "metrics_refusal.rs"]
mod metrics_refusal;
#[path = "migrations.rs"]
mod migrations;
#[path = "paid_addon.rs"]
mod paid_addon;
#[path = "plan_entitlements.rs"]
mod plan_entitlements;
#[path = "provision_bdd_playwright.rs"]
mod provision_bdd_playwright;
#[path = "provision_service_token.rs"]
mod provision_service_token;
#[path = "reconcile_route.rs"]
mod reconcile_route;
#[path = "require_active_kali_licence.rs"]
mod require_active_kali_licence;
#[path = "retire_fr.rs"]
mod retire_fr;
#[path = "revoke.rs"]
mod revoke;
#[path = "seed_apps.rs"]
mod seed_apps;
#[path = "seed_offerings.rs"]
mod seed_offerings;
#[path = "seed_tenant_terms.rs"]
mod seed_tenant_terms;
#[path = "tenant_erase.rs"]
mod tenant_erase;
#[path = "tenant_offerings.rs"]
mod tenant_offerings;
#[path = "tenants_crud.rs"]
mod tenants_crud;
#[path = "unlimited_plan.rs"]
mod unlimited_plan;
#[path = "user_licence_writes.rs"]
mod user_licence_writes;
#[path = "user_licences.rs"]
mod user_licences;

#[path = "common/mod.rs"]
mod common;
