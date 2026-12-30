//! Least-privilege runtime grants (`scripts/grants-runtime.sql`), proven on a migrated
//! database as `conveyor_runtime`.
//!
//! `has_table_privilege` reports the effective privilege for the role (it includes anything
//! granted through `PUBLIC`), which is exactly the question: can the request path rewrite a
//! fact or delete the isolation anchor?
//!
//! `cargo test -p conveyor-store --test privileges -- --nocapture`.

use crate::support;

#[tokio::test]
async fn the_runtime_role_cannot_rewrite_facts_or_delete_the_anchor() {
    let db = support::TestDb::fresh().await;

    let rows: Vec<(String, bool, bool, bool, bool, bool)> = sqlx::query_as(
        "SELECT t,
                has_table_privilege('conveyor_runtime', t, 'SELECT') AS can_select,
                has_table_privilege('conveyor_runtime', t, 'INSERT') AS can_insert,
                has_table_privilege('conveyor_runtime', t, 'UPDATE') AS can_update,
                has_table_privilege('conveyor_runtime', t, 'DELETE') AS can_delete,
                has_table_privilege('conveyor_runtime', t, 'TRUNCATE') AS can_truncate
           FROM unnest(ARRAY['audit_event', 'event', 'action_invocation', 'tenant',
                             'app_user', 'job']) AS t
          ORDER BY t",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read the effective privileges");

    let mut seen = 0;
    for (table, can_select, can_insert, can_update, can_delete, can_truncate) in &rows {
        seen += 1;
        println!(
            "{table}: select={can_select} insert={can_insert} update={can_update} \
             delete={can_delete} truncate={can_truncate}"
        );
        assert!(!can_truncate, "{table}: TRUNCATE was never granted");
        assert!(can_select, "{table}: the runtime role reads it");
        assert!(can_insert, "{table}: the runtime role writes new rows");
        match table.as_str() {
            // Append-only facts: written once, read forever.
            "audit_event" | "event" | "action_invocation" => {
                assert!(!can_update, "{table} must not be rewritable");
            }
            _ => {}
        }
        match table.as_str() {
            // `event.prune` and `job.prune` delete by retention; everything else keeps DELETE
            // only where no path uses it (the assertion below is the contract).
            "event" | "job" => assert!(can_delete, "{table}.prune needs DELETE"),
            "tenant" | "app_user" => {
                assert!(
                    !can_delete,
                    "{table} must not be deletable by the runtime role"
                )
            }
            _ => {}
        }
    }
    assert_eq!(seen, 6, "every probed table answered");
}

/// `memory_record_exclusion` is an append-only isolation anchor like the audit trail: the
/// runtime role may read and insert, but never rewrite or delete an exclusion row.
#[tokio::test]
async fn the_runtime_role_cannot_rewrite_or_delete_memory_record_exclusions() {
    let db = support::TestDb::fresh().await;

    let (can_select, can_insert, can_update, can_delete, can_truncate): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = sqlx::query_as(
        "SELECT has_table_privilege('conveyor_runtime', 'memory_record_exclusion', 'SELECT'),
                has_table_privilege('conveyor_runtime', 'memory_record_exclusion', 'INSERT'),
                has_table_privilege('conveyor_runtime', 'memory_record_exclusion', 'UPDATE'),
                has_table_privilege('conveyor_runtime', 'memory_record_exclusion', 'DELETE'),
                has_table_privilege('conveyor_runtime', 'memory_record_exclusion', 'TRUNCATE')",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("read the effective privileges for memory_record_exclusion");

    assert!(can_select, "the runtime role reads exclusions");
    assert!(can_insert, "the runtime role inserts new exclusions");
    assert!(
        !can_update,
        "memory_record_exclusion must not be rewritable by the runtime role"
    );
    assert!(
        !can_delete,
        "memory_record_exclusion must not be deletable by the runtime role"
    );
    assert!(!can_truncate, "TRUNCATE was never granted");
}

/// Every table and sequence in the schema that somebody other than conveyor's own two logins
/// owns or was granted, as `(name, reason)`. Read from the catalogue, so a new table is covered.
async fn relations_open_to_another_login(pool: &sqlx::PgPool) -> Vec<(String, String)> {
    sqlx::query_as(
        "WITH relation AS (
             SELECT oid, relname::text AS name, pg_get_userbyid(relowner)::text AS owner, relacl
               FROM pg_class
              WHERE relnamespace = 'public'::regnamespace
                AND relkind IN ('r', 'p', 'S', 'v', 'm', 'f')
         )
         SELECT name, 'owned by ' || owner AS reason
           FROM relation WHERE owner <> 'conveyor_migrate'
         UNION
         SELECT r.name,
                'granted to ' || CASE WHEN g.grantee = 0 THEN 'PUBLIC'
                                      ELSE pg_get_userbyid(g.grantee)::text END
           FROM relation r CROSS JOIN LATERAL aclexplode(r.relacl) g
          WHERE g.grantee <> ALL (ARRAY['conveyor_migrate'::regrole::oid,
                                        'conveyor_runtime'::regrole::oid])
          ORDER BY 1, 2",
    )
    .fetch_all(pool)
    .await
    .expect("read the owners and grants of every relation")
}

/// CON-07: conveyor's tables belong to conveyor's migration login, and no login but the two
/// conveyor uses can reach one. Three planted tables prove that the query can see a breach.
// @verify=S03-CON07.1
#[tokio::test]
async fn every_table_belongs_to_the_migration_login_and_no_other_login_is_granted_one() {
    let db = support::TestDb::fresh().await;

    let tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_class
          WHERE relnamespace = 'public'::regnamespace AND relkind IN ('r', 'p')",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count the tables");
    assert!(
        tables > 300,
        "the migrated schema is there: {tables} tables"
    );
    let open = relations_open_to_another_login(&db.super_pool).await;
    assert!(
        open.is_empty(),
        "owned by, or granted to, a login that is not conveyor's: {open:?}"
    );

    // `pg_monitor` stands in for another service's login: it exists on every server, so the test
    // creates no role on the shared one.
    sqlx::raw_sql(
        "CREATE TABLE planted_a_foreign_owner (id int);
         ALTER TABLE planted_a_foreign_owner OWNER TO pg_monitor;
         CREATE TABLE planted_b_foreign_grant (id int);
         ALTER TABLE planted_b_foreign_grant OWNER TO conveyor_migrate;
         GRANT SELECT ON planted_b_foreign_grant TO pg_monitor;
         CREATE TABLE planted_c_public (id int);
         ALTER TABLE planted_c_public OWNER TO conveyor_migrate;
         GRANT SELECT ON planted_c_public TO PUBLIC;",
    )
    .execute(&db.super_pool)
    .await
    .expect("plant three tables another login can reach");
    let planted: Vec<(String, String)> = relations_open_to_another_login(&db.super_pool)
        .await
        .into_iter()
        .filter(|(name, _)| name.starts_with("planted_"))
        .collect();
    let expected = [
        ("planted_a_foreign_owner", "owned by pg_monitor"),
        ("planted_b_foreign_grant", "granted to pg_monitor"),
        ("planted_c_public", "granted to PUBLIC"),
    ]
    .map(|(name, reason)| (name.to_owned(), reason.to_owned()));
    assert_eq!(planted, expected);
}
