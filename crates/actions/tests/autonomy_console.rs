//! #2377 U2 — the autonomy console's data contract, the shared tenant provisioning and the
//! plan's U2 verification bullets.
//!
//! `cargo test -p conveyor-actions --test autonomy_console`.
//!
//! @verify=U2-CONSOLE.1 `automatic_without_grant_reads_assist`: an Automatic ceiling with no grant
//! above `write` reads Assist and names the grant layer.
//! @verify=U2-CONSOLE.2 `explicit_deny_beats_broader_allow`: a capability allow plus an explicit
//! deny for one covered action reads Prohibited and the deny resolves false.
//! @verify=U2-CONSOLE.3 `programme_override_changes_that_scope_only`: the programme ceiling
//! changes only that programme scope; the tenant default and a sibling programme keep theirs.
//! @verify=U2-CONSOLE.4 `halt_collapses_automatic_and_writes_one_audit_row`: halting turns
//! Automatic into Approval, names `halt`, and writes exactly one `authority.halt_set`
//! invocation and audit row.
//! @verify=U2-CONSOLE.5 `two_tenants_different_modes_and_operations_visible_to_a`: two tenants
//! resolve different modes; tenant A's seven default domains include `organisation_governance`.
//! @verify=U2-CONSOLE.6 `a_cannot_read_b_or_c_console_data`: tenant A cannot read B's or C's
//! capabilities, domains, approvals, audit rows or autonomy reads.
//! @verify=U2-CONSOLE.7 `provisioning_three_tenants_twice_is_idempotent`: C, A and B are
//! provisioned C-first, then re-provisioned; every count converges and RLS is forced from both
//! sides (superuser sees all, owner sees none unscoped, runtime is confined and a forged write
//! fails).

use crate::support;

use std::collections::BTreeSet;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
struct TenantSpec {
    slug: &'static str,
    name: &'static str,
    site_slug: &'static str,
    admin_email: &'static str,
    admin_name: &'static str,
}

const TENANT_C: TenantSpec = TenantSpec {
    slug: "commonpractice",
    name: "Common Practice",
    site_slug: "commonpractice",
    admin_email: "cp-admin@example.test",
    admin_name: "CP Admin",
};
const TENANT_A: TenantSpec = TenantSpec {
    slug: "merqi",
    name: "Merqi",
    site_slug: "merqi",
    admin_email: "merqi-admin@example.test",
    admin_name: "Merqi Admin",
};
const TENANT_B: TenantSpec = TenantSpec {
    slug: "raisemyticket",
    name: "RaiseMyTicket",
    site_slug: "raisemytickets",
    admin_email: "rmt-admin@example.test",
    admin_name: "RMT Admin",
};

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    call_with(pg, seeded, action, input, None).await
}

async fn call_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

async fn provision_one(
    pg: &support::Pg,
    spec: &TenantSpec,
    token: &str,
) -> store::provisioning::ProvisionedTenant {
    store::provisioning::provision(
        &pg.runtime,
        &store::provisioning::TenantProvision {
            slug: spec.slug,
            name: spec.name,
            site_slug: spec.site_slug,
            admin_email: spec.admin_email,
            admin_name: spec.admin_name,
            tenant_id: None,
            licence_token: Some(token),
            request_id: Some("test.provision"),
        },
        "conveyor",
    )
    .await
    .expect("provision the tenant")
}

fn seeded_from(report: &store::provisioning::ProvisionedTenant) -> support::Seeded {
    support::Seeded {
        tenant: TenantId::from_uuid(report.tenant_id).expect("a non-nil tenant id"),
        tenant_id: report.tenant_id,
        user_id: report.admin_user_id,
    }
}

async fn capability_id_by_code(pg: &support::Pg, seeded: &support::Seeded, code: &str) -> Uuid {
    let found = call(pg, seeded, "capabilities.get", json!({ "code": code }))
        .await
        .unwrap_or_else(|error| panic!("capabilities.get {code}: {error}"));
    Uuid::parse_str(
        found
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("no capability id in {found}")),
    )
    .expect("a capability uuid")
}

async fn set_ceiling(
    pg: &support::Pg,
    seeded: &support::Seeded,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
    ceiling: &str,
) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the ceiling write");
    store::autonomy::set_ceiling_tx(
        &mut tx,
        seeded.tenant,
        capability_id,
        programme_id,
        ceiling,
        None,
    )
    .await
    .expect("set the ceiling");
    tx.commit().await.expect("commit the ceiling");
}

async fn grant_above_write(
    pg: &support::Pg,
    seeded: &support::Seeded,
    meta_role: &str,
    action: &str,
    allowed: bool,
) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the authority write");
    store::job_authority::set(
        &mut tx,
        seeded.tenant,
        meta_role,
        action,
        allowed,
        "test:actor",
    )
    .await
    .expect("set the job authority cell");
    tx.commit().await.expect("commit the job authority cell");
}

async fn approved(pg: &support::Pg, seeded: &support::Seeded, action: &str, target: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the approval insert");
    let new = store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: action.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({ "target": target }),
    };
    let approval = store::approval::insert_approval_tx(&mut tx, seeded.tenant, &new)
        .await
        .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

async fn capability_ids(pg: &support::Pg, tenant_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT id::text FROM capability WHERE tenant_id = $1 ORDER BY code")
        .bind(tenant_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("read capability ids")
}

fn domain_codes(domains: &Value) -> BTreeSet<String> {
    domains
        .as_array()
        .expect("capability_domains.list returns an array")
        .iter()
        .filter_map(|domain| {
            domain
                .get("code")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}

/// Automatic with no grant above `write` reads below Automatic and names the layer.
#[tokio::test]
async fn automatic_without_grant_reads_assist() {
    let pg = support::Pg::fresh().await;
    let report = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let seeded = seeded_from(&report);
    let capability_id = capability_id_by_code(&pg, &seeded, "content").await;
    set_ceiling(&pg, &seeded, capability_id, None, "automatic").await;

    let read = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id }),
    )
    .await
    .expect("authority.autonomy");

    assert_eq!(
        read["mode"].as_str(),
        Some("assist"),
        "no grant above write stops the ladder at Assist: {read}"
    );
    assert_eq!(
        read["decided_by"].as_str(),
        Some("grant"),
        "the read names the lowering layer: {read}"
    );
    assert_eq!(read["ceiling"].as_str(), Some("automatic"), "{read}");
}

/// An allow for the capability with an explicit deny for one of its actions reads Prohibited.
#[tokio::test]
async fn explicit_deny_beats_broader_allow() {
    let pg = support::Pg::fresh().await;
    let report = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let seeded = seeded_from(&report);
    let capability_id = capability_id_by_code(&pg, &seeded, "content").await;

    grant_above_write(&pg, &seeded, "delivery", "blog.publish", true).await;
    grant_above_write(&pg, &seeded, "delivery", "blog.delete", false).await;

    let read = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id }),
    )
    .await
    .expect("authority.autonomy");
    assert_eq!(
        read["mode"].as_str(),
        Some("prohibited"),
        "an explicit deny on a covered action prohibits the capability: {read}"
    );
    assert_eq!(
        read["decided_by"].as_str(),
        Some("deny"),
        "the deny is the layer that decided: {read}"
    );

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let denied =
        store::job_authority::effective(&mut tx, seeded.tenant, "delivery", "blog.delete", true)
            .await
            .expect("the effective decision");
    let _ = tx.rollback().await;
    assert!(
        !denied,
        "the explicit deny resolves false over the broader allow"
    );
}

/// The programme override changes that scope only.
#[tokio::test]
async fn programme_override_changes_that_scope_only() {
    let pg = support::Pg::fresh().await;
    let report = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let seeded = seeded_from(&report);
    let capability_id = capability_id_by_code(&pg, &seeded, "content").await;
    grant_above_write(&pg, &seeded, "delivery", "blog.publish", true).await;

    let programme_one: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Autonomy P1 {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert programme one");
    let programme_two: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Autonomy P2 {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert programme two");

    set_ceiling(&pg, &seeded, capability_id, None, "assist").await;
    set_ceiling(
        &pg,
        &seeded,
        capability_id,
        Some(programme_one),
        "automatic",
    )
    .await;
    set_ceiling(&pg, &seeded, capability_id, Some(programme_two), "approval").await;

    let tenant = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id }),
    )
    .await
    .expect("authority.autonomy (tenant)");
    assert_eq!(tenant["mode"].as_str(), Some("assist"), "{tenant}");

    let one = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id, "programme_id": programme_one }),
    )
    .await
    .expect("authority.autonomy (programme one)");
    assert_eq!(one["mode"].as_str(), Some("automatic"), "{one}");
    assert_eq!(one["ceiling"].as_str(), Some("automatic"), "{one}");

    let two = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id, "programme_id": programme_two }),
    )
    .await
    .expect("authority.autonomy (programme two)");
    assert_eq!(two["mode"].as_str(), Some("approval"), "{two}");
    assert_eq!(two["ceiling"].as_str(), Some("approval"), "{two}");
}

/// Halt turns Automatic into Approval and writes exactly one audit row.
#[tokio::test]
async fn halt_collapses_automatic_and_writes_one_audit_row() {
    let pg = support::Pg::fresh().await;
    let report = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let seeded = seeded_from(&report);
    let capability_id = capability_id_by_code(&pg, &seeded, "content").await;
    grant_above_write(&pg, &seeded, "delivery", "blog.publish", true).await;
    set_ceiling(&pg, &seeded, capability_id, None, "automatic").await;

    let before = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id }),
    )
    .await
    .expect("authority.autonomy before halt");
    assert_eq!(before["mode"].as_str(), Some("automatic"), "{before}");

    let gate = approved(&pg, &seeded, "authority.halt_set", "tenant/halt").await;
    call_with(
        &pg,
        &seeded,
        "authority.halt_set",
        json!({ "halted": true, "reason": "console halt drill" }),
        Some(gate),
    )
    .await
    .expect("authority.halt_set halt");

    let after = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({ "capability_id": capability_id }),
    )
    .await
    .expect("authority.autonomy while halted");
    assert_eq!(
        after["mode"].as_str(),
        Some("approval"),
        "halt collapses Automatic to Approval: {after}"
    );
    assert_eq!(
        after["decided_by"].as_str(),
        Some("halt"),
        "the halt is the layer that decided: {after}"
    );

    let invocations: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM action_invocation
          WHERE tenant_id = $1 AND action = 'authority.halt_set'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count halt invocations");
    assert_eq!(invocations, 1, "one authority.halt_set invocation row");

    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM audit_event
          WHERE tenant_id = $1 AND action = 'authority.halt_set'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count halt audit rows");
    assert_eq!(audits, 1, "exactly one authority.halt_set audit row");
}

/// Two tenants resolve different modes, and tenant A sees the `organisation_governance` domain.
#[tokio::test]
async fn two_tenants_different_modes_and_operations_visible_to_a() {
    let pg = support::Pg::fresh().await;
    let report_a = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let report_b = provision_one(&pg, &TENANT_B, "rmt-token").await;
    let a = seeded_from(&report_a);
    let b = seeded_from(&report_b);

    let a_capability = capability_id_by_code(&pg, &a, "content").await;
    let b_capability = capability_id_by_code(&pg, &b, "content").await;
    grant_above_write(&pg, &a, "delivery", "blog.publish", true).await;
    grant_above_write(&pg, &b, "delivery", "blog.publish", true).await;
    set_ceiling(&pg, &a, a_capability, None, "automatic").await;
    set_ceiling(&pg, &b, b_capability, None, "approval").await;

    let a_read = call(
        &pg,
        &a,
        "authority.autonomy",
        json!({ "capability_id": a_capability }),
    )
    .await
    .expect("authority.autonomy (A)");
    let b_read = call(
        &pg,
        &b,
        "authority.autonomy",
        json!({ "capability_id": b_capability }),
    )
    .await
    .expect("authority.autonomy (B)");
    assert_eq!(a_read["mode"].as_str(), Some("automatic"), "{a_read}");
    assert_eq!(b_read["mode"].as_str(), Some("approval"), "{b_read}");
    assert_ne!(
        a_read["mode"], b_read["mode"],
        "two tenants resolve different modes"
    );

    // organisation_governance is visible to tenant A: all seven default domains, including it,
    // and the operations_governance starter capability sits in that domain (C-U1).
    let domains = call(&pg, &a, "capability_domains.list", json!({}))
        .await
        .expect("capability_domains.list (A)");
    let codes = domain_codes(&domains);
    let expected: BTreeSet<String> = [
        "strategy_architecture",
        "programme_benefits",
        "organisation_governance",
        "delivery_operations",
        "market_content",
        "measurement_data",
        "platform_tools",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(
        codes, expected,
        "tenant A sees the seven default domains: {domains}"
    );

    let governance_domain_id = domains
        .as_array()
        .expect("domains array")
        .iter()
        .find(|domain| {
            domain.get("code").and_then(Value::as_str) == Some("organisation_governance")
        })
        .and_then(|domain| domain.get("id").and_then(Value::as_str))
        .expect("the organisation_governance domain id");
    let governance_capability = call(
        &pg,
        &a,
        "capabilities.get",
        json!({ "code": "operations_governance" }),
    )
    .await
    .expect("capabilities.get operations_governance");
    assert_eq!(
        governance_capability["domain_id"].as_str(),
        Some(governance_domain_id),
        "the operations_governance starter sits in organisation_governance: {governance_capability}"
    );
    let content_capability = call(&pg, &a, "capabilities.get", json!({ "code": "content" }))
        .await
        .expect("capabilities.get content");
    let market_domain_id = domains
        .as_array()
        .expect("domains array")
        .iter()
        .find(|domain| domain.get("code").and_then(Value::as_str) == Some("market_content"))
        .and_then(|domain| domain.get("id").and_then(Value::as_str))
        .expect("the market_content domain id");
    assert_eq!(
        content_capability["domain_id"].as_str(),
        Some(market_domain_id),
        "the content starter maps to market_content: {content_capability}"
    );

    // Cross-tenant capability reads are not found, not hidden.
    let cross = call(
        &pg,
        &a,
        "authority.autonomy",
        json!({ "capability_id": b_capability }),
    )
    .await
    .expect_err("tenant A must not read tenant B's capability");
    assert_eq!(cross.status, 404, "{}: {}", cross.code, cross.detail);
}

/// Tenant A cannot read B's or C's console data.
#[tokio::test]
async fn a_cannot_read_b_or_c_console_data() {
    let pg = support::Pg::fresh().await;
    // C first (the book campaign owns C's provisioning), then A and B.
    let report_c = provision_one(&pg, &TENANT_C, "cp-token").await;
    let report_a = provision_one(&pg, &TENANT_A, "merqi-token").await;
    let report_b = provision_one(&pg, &TENANT_B, "rmt-token").await;
    let a = seeded_from(&report_a);
    let b = seeded_from(&report_b);
    let c = seeded_from(&report_c);

    // A visible B approval, so approvals.list isolation is a real assertion.
    let mut tx = begin_scoped(&pg.runtime, b.tenant)
        .await
        .expect("scope B's approval insert");
    let new = store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: "charter".to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({ "target": "project-b" }),
    };
    store::approval::insert_approval_tx(&mut tx, b.tenant, &new)
        .await
        .expect("insert B's gate");
    tx.commit().await.expect("commit B's gate");

    let a_ids: BTreeSet<String> = capability_ids(&pg, a.tenant_id).await.into_iter().collect();
    let b_ids: BTreeSet<String> = capability_ids(&pg, b.tenant_id).await.into_iter().collect();
    let c_ids: BTreeSet<String> = capability_ids(&pg, c.tenant_id).await.into_iter().collect();
    assert_eq!(a_ids.len(), store::provisioning::STARTER_CAPABILITIES.len());

    let listed_a = call(&pg, &a, "capabilities.list", json!({ "limit": 200 }))
        .await
        .expect("capabilities.list (A)");
    let listed_ids: BTreeSet<String> = listed_a["items"]
        .as_array()
        .expect("items array")
        .iter()
        .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    assert_eq!(listed_ids, a_ids, "A lists only its own capabilities");
    assert!(
        listed_ids.is_disjoint(&b_ids) && listed_ids.is_disjoint(&c_ids),
        "A's capability list must not include B's or C's rows"
    );

    let b_capability_id = b_ids.iter().next().expect("B has a capability").clone();
    let c_capability_id = c_ids.iter().next().expect("C has a capability").clone();
    for foreign in [&b_capability_id, &c_capability_id] {
        let refused = call(
            &pg,
            &a,
            "capabilities.get",
            json!({ "capability_id": foreign }),
        )
        .await
        .expect_err("A must not read another tenant's capability");
        assert_eq!(refused.status, 404, "{}: {}", refused.code, refused.detail);
        let mode_refused = call(
            &pg,
            &a,
            "authority.autonomy",
            json!({ "capability_id": foreign }),
        )
        .await
        .expect_err("A must not resolve another tenant's dial");
        assert_eq!(
            mode_refused.status, 404,
            "{}: {}",
            mode_refused.code, mode_refused.detail
        );
    }

    // Domains are tenant rows too: A sees its seven and none of B's or C's ids.
    let domains_a = call(&pg, &a, "capability_domains.list", json!({}))
        .await
        .expect("capability_domains.list (A)");
    let domain_ids_a: BTreeSet<String> = domains_a
        .as_array()
        .expect("domains array")
        .iter()
        .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let foreign_domain_ids: BTreeSet<String> = sqlx::query_scalar(
        "SELECT id::text FROM capability_domain WHERE tenant_id = $1 OR tenant_id = $2",
    )
    .bind(b.tenant_id)
    .bind(c.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("foreign domain ids")
    .into_iter()
    .collect();
    assert!(
        domain_ids_a.is_disjoint(&foreign_domain_ids),
        "A's domain list must not include B's or C's domains"
    );

    // Approvals: B's gate is visible to B and not to A (or C).
    let approvals_a = call(
        &pg,
        &a,
        "approvals.list",
        json!({ "status": "pending", "limit": 100 }),
    )
    .await
    .expect("approvals.list (A)");
    assert_eq!(
        approvals_a["items"].as_array().map(Vec::len),
        Some(0),
        "A sees no gate from B or C: {approvals_a}"
    );
    let approvals_b = call(
        &pg,
        &b,
        "approvals.list",
        json!({ "status": "pending", "limit": 100 }),
    )
    .await
    .expect("approvals.list (B)");
    assert_eq!(
        approvals_b["items"].as_array().map(Vec::len),
        Some(1),
        "B sees its own gate: {approvals_b}"
    );

    // Audit rows are tenant-scoped: none of A's rows names B's or C's tenant id or slug.
    let audit_a = call(&pg, &a, "audit.list", json!({ "limit": 200 }))
        .await
        .expect("audit.list (A)");
    let b_tenant_text = report_b.tenant_id.to_string();
    let c_tenant_text = report_c.tenant_id.to_string();
    for row in audit_a["items"].as_array().cloned().unwrap_or_default() {
        let resource_id = row.get("resource_id").and_then(Value::as_str);
        assert_ne!(
            resource_id,
            Some(b_tenant_text.as_str()),
            "A's audit list carries a B row: {row}"
        );
        assert_ne!(
            resource_id,
            Some(c_tenant_text.as_str()),
            "A's audit list carries a C row: {row}"
        );
        if let Some(slug) = row.pointer("/details/slug").and_then(Value::as_str) {
            assert!(
                slug == TENANT_A.slug,
                "A's audit list carries a foreign tenant slug {slug:?}: {row}"
            );
        }
    }

    // C cannot read A's dial either.
    let c_cross = call(
        &pg,
        &c,
        "authority.autonomy",
        json!({ "capability_id": a_ids.iter().next().expect("A capability") }),
    )
    .await
    .expect_err("C must not read A's capability");
    assert_eq!(c_cross.status, 404, "{}: {}", c_cross.code, c_cross.detail);
}

/// Provisioning three tenants twice is idempotent, and RLS is verified from both sides.
#[tokio::test]
async fn provisioning_three_tenants_twice_is_idempotent() {
    let pg = support::Pg::fresh().await;

    // C first, then A and B — the same routine for all three.
    let first_c = provision_one(&pg, &TENANT_C, "cp-licence-bearer").await;
    let first_a = provision_one(&pg, &TENANT_A, "merqi-licence-bearer").await;
    let first_b = provision_one(&pg, &TENANT_B, "rmt-licence-bearer").await;

    let starters = store::provisioning::STARTER_CAPABILITIES.len();
    for first in [&first_c, &first_a, &first_b] {
        assert!(first.licence_active, "the entitlement is active");
        assert!(first.licence_secret_created, "the bearer is sealed once");
        assert_eq!(first.domains, 7, "seven default domains are ensured");
        assert_eq!(first.created_capabilities, starters);
        assert_eq!(first.total_capabilities, starters);
    }

    let second_c = provision_one(&pg, &TENANT_C, "cp-licence-bearer").await;
    let second_a = provision_one(&pg, &TENANT_A, "merqi-licence-bearer").await;
    let second_b = provision_one(&pg, &TENANT_B, "rmt-licence-bearer").await;
    for (first, second) in [
        (&first_c, &second_c),
        (&first_a, &second_a),
        (&first_b, &second_b),
    ] {
        assert_eq!(
            first.tenant_id, second.tenant_id,
            "the slug converges on one id"
        );
        assert_eq!(
            second.created_capabilities, 0,
            "a second run creates no capability"
        );
        assert!(
            !second.licence_secret_created,
            "a second run seals no second secret"
        );
        assert_eq!(second.total_capabilities, starters);
        assert_eq!(second.domains, 7);
        assert!(!second.created_admin, "the admin human row already exists");
    }

    let tenant_count: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM tenant WHERE slug = ANY($1)")
            .bind(vec![
                TENANT_C.slug.to_owned(),
                TENANT_A.slug.to_owned(),
                TENANT_B.slug.to_owned(),
            ])
            .fetch_one(&pg.super_pool)
            .await
            .expect("tenant count");
    assert_eq!(tenant_count, 3, "three tenants, not duplicates");

    let portfolio_count: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM portfolio WHERE tenant_id = ANY($1)")
            .bind(vec![
                first_c.tenant_id,
                first_a.tenant_id,
                first_b.tenant_id,
            ])
            .fetch_one(&pg.super_pool)
            .await
            .expect("portfolio count");
    assert_eq!(portfolio_count, 3, "one default portfolio per tenant");

    let domain_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM capability_domain WHERE tenant_id = ANY($1)",
    )
    .bind(vec![
        first_c.tenant_id,
        first_a.tenant_id,
        first_b.tenant_id,
    ])
    .fetch_one(&pg.super_pool)
    .await
    .expect("domain count");
    assert_eq!(domain_count, 21, "seven domains each, no duplicates");

    let capability_count: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM capability WHERE tenant_id = ANY($1)")
            .bind(vec![
                first_c.tenant_id,
                first_a.tenant_id,
                first_b.tenant_id,
            ])
            .fetch_one(&pg.super_pool)
            .await
            .expect("capability count");
    assert_eq!(
        capability_count,
        (starters * 3) as i64,
        "the starter set each, no duplicates"
    );

    let licence_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM app_licence
          WHERE tenant_id = ANY($1) AND app_key = 'conveyor' AND status = 'active'",
    )
    .bind(vec![
        first_c.tenant_id,
        first_a.tenant_id,
        first_b.tenant_id,
    ])
    .fetch_one(&pg.super_pool)
    .await
    .expect("licence count");
    assert_eq!(licence_count, 3, "one active entitlement per tenant");

    let secret_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM secret WHERE tenant_id = ANY($1) AND name = 'licence.token'",
    )
    .bind(vec![
        first_c.tenant_id,
        first_a.tenant_id,
        first_b.tenant_id,
    ])
    .fetch_one(&pg.super_pool)
    .await
    .expect("secret count");
    assert_eq!(secret_count, 3, "one licence.token secret per tenant");

    let membership_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM membership WHERE tenant_id = ANY($1) AND role = 'admin'",
    )
    .bind(vec![
        first_c.tenant_id,
        first_a.tenant_id,
        first_b.tenant_id,
    ])
    .fetch_one(&pg.super_pool)
    .await
    .expect("membership count");
    assert_eq!(membership_count, 3, "one admin membership per tenant");

    for (report, site_slug, bearer) in [
        (&first_c, TENANT_C.site_slug, "cp-licence-bearer"),
        (&first_a, TENANT_A.site_slug, "merqi-licence-bearer"),
        (&first_b, TENANT_B.site_slug, "rmt-licence-bearer"),
    ] {
        let tenant = TenantId::from_uuid(report.tenant_id).expect("tenant id");
        let stored_site: Option<String> =
            sqlx::query_scalar("SELECT settings->>'site_slug' FROM tenant WHERE id = $1")
                .bind(report.tenant_id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("site slug");
        assert_eq!(
            stored_site.as_deref(),
            Some(site_slug),
            "site slug persisted"
        );
        let mut tx = begin_scoped(&pg.runtime, tenant)
            .await
            .expect("scope the secret read");
        let opened = store::secret::open_named_tx(&mut tx, tenant, "licence.token")
            .await
            .expect("open the sealed licence bearer");
        tx.commit().await.expect("commit the read");
        assert_eq!(
            opened,
            bearer.as_bytes(),
            "the bearer opened for its own tenant"
        );
    }

    // ── RLS from both sides ────────────────────────────────────────────────────────────────
    // Superuser bypasses RLS (the positive control), the schema owner sees zero rows unscoped
    // (FORCE RLS), and the runtime role scoped to A sees A's rows only and cannot forge B's.
    // Migration 0232 seeds the seven defaults for every tenant row, including the system
    // `kata` tenant from 0113 — the superuser total is seven per tenant row (the three
    // provisioned tenants plus any pre-existing system tenant).
    let tenant_rows: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM tenant")
        .fetch_one(&pg.super_pool)
        .await
        .expect("tenant count");
    let super_domains: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM capability_domain")
        .fetch_one(&pg.super_pool)
        .await
        .expect("superuser domain count");
    assert_eq!(
        super_domains,
        tenant_rows * 7,
        "superuser sees seven default domains for every tenant row"
    );
    let super_caps: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM capability")
        .fetch_one(&pg.super_pool)
        .await
        .expect("superuser capability count");
    assert_eq!(super_caps, (starters * 3) as i64);

    for sql in [
        "SELECT count(*)::bigint FROM capability_domain",
        "SELECT count(*)::bigint FROM capability",
        "SELECT count(*)::bigint FROM portfolio",
    ] {
        let unscoped: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_one(&pg.owner)
            .await
            .expect("owner unscoped count");
        assert_eq!(unscoped, 0, "FORCE RLS: owner unscoped sees zero ({sql})");
    }

    let a = seeded_from(&first_a);
    let b = seeded_from(&first_b);
    let c = seeded_from(&first_c);
    let mut tx = begin_scoped(&pg.runtime, a.tenant)
        .await
        .expect("scope to tenant A");
    let a_domains: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM capability_domain")
        .fetch_one(&mut *tx)
        .await
        .expect("A's domain count");
    let a_caps: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM capability")
        .fetch_one(&mut *tx)
        .await
        .expect("A's capability count");
    let foreign_domains: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM capability_domain WHERE tenant_id = $1 OR tenant_id = $2",
    )
    .bind(b.tenant_id)
    .bind(c.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("foreign domain count as A");
    assert_eq!(
        a_domains, 7,
        "runtime scoped to A sees only A's seven domains"
    );
    assert_eq!(
        a_caps, starters as i64,
        "runtime scoped to A sees only A's capabilities"
    );
    assert_eq!(
        foreign_domains, 0,
        "runtime scoped to A sees zero of B's or C's domains"
    );

    let forged = sqlx::query(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'forged_rls', 'Forged')",
    )
    .bind(b.tenant_id)
    .execute(&mut *tx)
    .await;
    assert!(
        matches!(forged, Err(sqlx::Error::Database(_))),
        "a forged tenant_id insert fails the WITH CHECK policy: {forged:?}"
    );
    let _ = tx.rollback().await;

    // The other direction too: C sees only C.
    let mut tx = begin_scoped(&pg.runtime, c.tenant)
        .await
        .expect("scope to tenant C");
    let c_caps: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM capability")
        .fetch_one(&mut *tx)
        .await
        .expect("C's capability count");
    let c_sees_a: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM capability WHERE tenant_id = $1")
            .bind(a.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("A capability count as C");
    tx.commit().await.expect("commit C's read");
    assert_eq!(
        c_caps, starters as i64,
        "runtime scoped to C sees only C's capabilities"
    );
    assert_eq!(
        c_sees_a, 0,
        "runtime scoped to C sees zero of A's capabilities"
    );
}
