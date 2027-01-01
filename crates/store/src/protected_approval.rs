#![forbid(unsafe_code)]
//! Who counts as an approver of a merge that touches a protected path (#4607).
//!
//! A person does. An agent account does only when the tenant's owner registered exactly that account
//! and its approval has evidence for every point of one fixed list. A change to the database is
//! approved by the owner.
//!
//! The owner and the agent account are data: one `approval_policy` row each, whose conditions name
//! exactly one account (`{"accounts": ["<app_user.id>"]}`). Any other row registers nobody, and
//! without a registration no agent's approval counts and no database change is approved.

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The approval gate of a merge that touches a protected path; its policy row registers the agent
/// account.
pub const GATE: &str = "dev.protected_paths";

/// The policy row that registers the owner.
pub const DATABASE_RULE: &str = "dev.protected_paths.database";

/// The name and version of the fixed list an agent approves under.
pub const CHECKLIST: &str = "protected-paths/1";

/// The points of the list: every required check is green, the change was tested, a separate reviewer
/// accepted it, it is not the approver's own work, and there is a way to undo it.
pub const POINTS: [&str; 5] = ["checks", "tests", "review", "independence", "undo"];

/// The one account of `kind` registered under `rule`, and who registered it.
///
/// Both are active members now, and a registration is a person's act.
async fn registered_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule: &str,
    kind: &str,
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.id, r.id
           FROM approval_policy p
           JOIN app_user u
             ON p.conditions = jsonb_build_object('accounts', jsonb_build_array(u.id::text))
           JOIN membership um ON um.tenant_id = p.tenant_id AND um.user_id = u.id
           JOIN app_user r ON r.id = p.updated_by
           JOIN membership rm ON rm.tenant_id = p.tenant_id AND rm.user_id = r.id
          WHERE p.tenant_id = $1 AND p.action = $2 AND p.approver_kind = $3
            AND (p.expires_at IS NULL OR p.expires_at > now())
            AND u.kind = $3 AND u.status = 'active'
            AND r.kind = 'human' AND r.status = 'active'",
    )
    .bind(tenant.as_uuid())
    .bind(rule)
    .bind(kind)
    .fetch_optional(&mut *conn)
    .await
}

/// The person registered as the owner, who alone approves a change to the database.
pub async fn owner_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, sqlx::Error> {
    Ok(registered_tx(conn, tenant, DATABASE_RULE, "human")
        .await?
        .map(|(owner, _)| owner))
}

/// The agent account that the registered owner registered as the approver.
pub async fn agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some((agent, registrar)) = registered_tx(&mut *conn, tenant, GATE, "agent").await? else {
        return Ok(None);
    };
    let owner = owner_tx(conn, tenant).await?;
    Ok((owner == Some(registrar)).then_some(agent))
}

/// The points of the fixed list that a decision's `item_decisions` give no evidence for.
pub fn unmet(item_decisions: Option<&Value>) -> Vec<&'static str> {
    let points = item_decisions
        .filter(|list| list["checklist"] == CHECKLIST)
        .map(|list| &list["points"]);
    POINTS
        .into_iter()
        .filter(|point| {
            let point = points.map(|points| &points[*point]);
            !point.is_some_and(|point| {
                point["met"] == true
                    && point["evidence"]
                        .as_str()
                        .is_some_and(|evidence| !evidence.trim().is_empty())
            })
        })
        .collect()
}

/// One approving decision, with what its account is registered as now.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Approving {
    /// The deciding account; a job seat has none.
    pub approver_id: Option<Uuid>,
    /// The kind the decision was recorded under.
    pub decided_by_kind: String,
    /// The kind of the account today.
    pub account_kind: Option<String>,
    /// The evidence per point.
    pub item_decisions: Option<Value>,
    /// Whether the decision was admitted as that of the tenant's one person, whom the stored policy
    /// of the gate lets decide on what they started.
    pub sole_holder: bool,
}

/// Every approving decision of one gate, oldest first.
pub async fn approving_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Vec<Approving>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.approver_id, d.decided_by_kind, u.kind AS account_kind, d.item_decisions,
                COALESCE(d.via->'sole_holder_waiver' = 'true', false) AS sole_holder
           FROM approval_decision d
           LEFT JOIN app_user u ON u.id = d.approver_id
          WHERE d.tenant_id = $1 AND d.approval_id = $2 AND d.decision = 'approve'
          ORDER BY d.created_at, d.id",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// @verify=PROTMERGE.19
    #[test]
    fn every_point_of_the_list_needs_evidence() {
        let mut list = json!({"checklist": CHECKLIST, "points": {}});
        assert_eq!(unmet(None), POINTS);
        assert_eq!(unmet(Some(&list)), POINTS);
        for point in POINTS {
            list["points"][point] = json!({"met": true, "evidence": "run 1"});
        }
        assert!(unmet(Some(&list)).is_empty());
        for bad in [
            json!(null),
            json!(true),
            json!({"met": true}),
            json!({"met": true, "evidence": " "}),
            json!({"met": false, "evidence": "run 1"}),
            json!({"met": "yes", "evidence": "run 1"}),
        ] {
            let mut list = list.clone();
            list["points"]["undo"] = bad.clone();
            assert_eq!(unmet(Some(&list)), ["undo"], "{bad}");
        }
        list["checklist"] = json!("another/1");
        assert_eq!(unmet(Some(&list)), POINTS);
    }
}
