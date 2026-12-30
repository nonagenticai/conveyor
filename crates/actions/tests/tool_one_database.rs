//! CON-07 for tool authoring (#4081): one service, one database, one database user.
//!
//! Read from the migrated database's own catalog, not from the migration text: the privileges
//! that exist are what another service's user would meet.
//!
//! @verify=t15-wp1.4
//! Scenario: only conveyor's own roles hold a privilege on a tool-authoring table

use crate::support;

const TABLES: [&str; 6] = [
    "tool",
    "tool_binding",
    "tool_call",
    "tool_promotion",
    "tool_source",
    "toolkit",
];

/// Every role holding any privilege on `table`; the empty role is `PUBLIC`.
const GRANTEES: &str = "
    SELECT DISTINCT CASE WHEN acl.grantee = 0 THEN 'PUBLIC'
                         ELSE pg_get_userbyid(acl.grantee)::text END AS grantee
      FROM pg_class c,
           LATERAL aclexplode(coalesce(c.relacl, acldefault('r', c.relowner))) AS acl
     WHERE c.oid = ($1::text)::regclass
     ORDER BY grantee";

#[tokio::test]
async fn only_conveyors_roles_hold_a_privilege_on_a_tool_authoring_table() {
    let pg = support::Pg::fresh().await;
    for table in TABLES {
        let grantees: Vec<String> = sqlx::query_scalar(GRANTEES)
            .bind(table)
            .fetch_all(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{table}: read the grantees: {error}"));
        assert_eq!(
            grantees,
            ["conveyor_migrate", "conveyor_runtime"],
            "{table}: a role outside conveyor holds a privilege"
        );
    }

    // The query is not vacuous: a grant to every role on the cluster is seen.
    let mut tx = pg.super_pool.begin().await.expect("begin the control");
    sqlx::query("GRANT SELECT ON tool_source TO PUBLIC")
        .execute(&mut *tx)
        .await
        .expect("open the table to every role");
    let grantees: Vec<String> = sqlx::query_scalar(GRANTEES)
        .bind("tool_source")
        .fetch_all(&mut *tx)
        .await
        .expect("read the grantees");
    tx.rollback().await.expect("undo the control");
    assert!(
        grantees.iter().any(|grantee| grantee == "PUBLIC"),
        "{grantees:?}"
    );
}
