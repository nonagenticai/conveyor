//! CON-07 for tool authoring (#4081): one service, one database, one database user.
//!
//! Read from the migrated database's own catalog, not from the migration text: the privileges
//! that exist are what another service's user would meet.
//!
//! @verify=t15-wp1.4
//! Scenario: only conveyor's own roles hold a privilege on a tool-authoring table
//!
//! @verify=t15-wp1.1
//! Scenario: another service's user is refused on every tool-authoring table

use crate::support;

use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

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

/// The user is given `CONNECT`, so the refusal is the tables' own. Keeping such a user out of the
/// database altogether is work package T7 `87cca2a4`.
#[tokio::test]
async fn another_services_user_is_refused_on_every_tool_authoring_table() {
    let pg = support::Pg::fresh().await;
    let role = format!("t15_other_{}", Uuid::now_v7().simple());
    for statement in [
        format!("CREATE ROLE {role} LOGIN PASSWORD 'other_dev'"),
        format!("GRANT CONNECT ON DATABASE \"{}\" TO {role}", pg.name),
    ] {
        sqlx::query(AssertSqlSafe(statement))
            .execute(&pg.super_pool)
            .await
            .expect("create another service's user");
    }
    let options = (*pg.super_pool.connect_options())
        .clone()
        .username(&role)
        .password("other_dev");
    let mut other = PgConnection::connect_with(&options)
        .await
        .expect("the other user reaches the database");
    let user: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&mut other)
        .await
        .expect("read the session's user");
    assert_eq!(user, role, "the session is the other service's user");

    for table in TABLES {
        for statement in [
            format!("SELECT count(*) FROM {table}"),
            format!("INSERT INTO {table} DEFAULT VALUES"),
            format!("UPDATE {table} SET tenant_id = tenant_id"),
            format!("DELETE FROM {table}"),
        ] {
            let error = sqlx::query(AssertSqlSafe(statement.clone()))
                .execute(&mut other)
                .await
                .expect_err(&statement);
            let code = error
                .as_database_error()
                .and_then(|error| error.code())
                .map(|code| code.into_owned());
            assert_eq!(code.as_deref(), Some("42501"), "{statement}: {error}");
        }
        // The same read is admitted for the service's own user, so the table is there to refuse.
        sqlx::query(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .execute(&pg.runtime)
            .await
            .unwrap_or_else(|error| panic!("{table}: conveyor_runtime reads it: {error}"));
    }

    other.close().await.expect("close the other session");
    for statement in [format!("DROP OWNED BY {role}"), format!("DROP ROLE {role}")] {
        sqlx::query(AssertSqlSafe(statement))
            .execute(&pg.super_pool)
            .await
            .expect("remove the other service's user");
    }
}
