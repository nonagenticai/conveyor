//! Login identity resolution: subject -> the ONE membership the caller acts in.
//!
//! CONTRACT §9: the tenant is derived from `membership`, never from a client-supplied
//! header. `app_user` is reachable without a tenant (it carries no `tenant_id` and no RLS);
//! `membership` is FORCE-RLS'd, so the lookup sets `app.current_user` transaction-locally
//! and the migration's `membership_self_read` policy exposes exactly that user's own rows.
//! Nothing else about another tenant is readable in that transaction — the policy is
//! SELECT-only, scoped to `conveyor_runtime`, and never applies to the owner.

use conveyor_domain::{Id, IdError, TenantId};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::scope::begin_scoped;

/// One membership of the resolved user.
#[derive(Clone, Debug)]
pub struct MembershipRow {
    pub tenant_id: TenantId,
    pub tenant_slug: String,
    pub tenant_name: String,
    pub tenant_status: String,
    pub role: String,
}

/// A resolved principal and every membership its subject has.
#[derive(Clone, Debug)]
pub struct Identity {
    pub user_id: Id,
    pub subject: String,
    pub display_name: String,
    pub email: Option<String>,
    /// `app_user.kind` — `human | agent | service` (007's CHECK). A machine credential must
    /// never resolve to a human, so the caller compares this, not the credential's word.
    pub kind: String,
    pub memberships: Vec<MembershipRow>,
}

fn decode(e: IdError) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(e))
}

/// The active `app_user` for an OIDC subject and its memberships, ordered by tenant slug.
///
/// `Ok(None)` means no such user. A user with zero or several memberships is returned as
/// found: the caller refuses it (401), because S02 has no tenant-switch path.
pub async fn resolve_identity(db: &PgPool, subject: &str) -> Result<Option<Identity>, sqlx::Error> {
    let user: Option<(uuid::Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT id, oidc_subject, display_name, coalesce(email, ''), kind
           FROM app_user
          WHERE oidc_subject = $1 AND status = 'active'",
    )
    .bind(subject)
    .fetch_optional(db)
    .await?;
    let Some((user_id, oidc_subject, display_name, email, kind)) = user else {
        return Ok(None);
    };
    let user_id = Id::from_uuid(user_id).map_err(decode)?;

    let mut tx = db.begin().await?;
    sqlx::query("SELECT set_config('app.current_user', $1, true)")
        .bind(user_id.to_string())
        .execute(&mut *tx)
        .await?;
    let rows: Vec<(uuid::Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT m.tenant_id, t.slug, t.name, t.status, m.role
           FROM membership m
           JOIN tenant t ON t.id = m.tenant_id
          WHERE m.user_id = app_current_user()
          ORDER BY t.slug, t.id",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;

    let memberships = rows
        .into_iter()
        .map(|(tenant_id, slug, name, status, role)| {
            Ok(MembershipRow {
                tenant_id: TenantId::from_uuid(tenant_id).map_err(decode)?,
                tenant_slug: slug,
                tenant_name: name,
                tenant_status: status,
                role,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;

    Ok(Some(Identity {
        user_id,
        subject: oidc_subject,
        display_name,
        email: (!email.is_empty()).then_some(email),
        kind,
        memberships,
    }))
}

/// The display name of one `app_user`, for a document that names its actor.
///
/// `app_user` carries no `tenant_id` and no RLS (data-architecture §2.1), so this is a
/// plain read; it is a MISSING name, never an authorization decision.
pub async fn display_name_tx(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT display_name FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await
}

/// The user an administrative CLI acts as inside one tenant.
///
/// The import path drives the REAL actions, so it needs an actor id and a tenant role. It
/// acts as the tenant's first active admin (falling back to the first active member) —
/// never as a fabricated user, and never above the tenant. `None` means the tenant has no
/// member to act as, which the caller reports rather than inventing one.
pub async fn tenant_actor(pool: &PgPool, tenant: TenantId) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT m.user_id
           FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE m.tenant_id = $1 AND u.status = 'active'
          ORDER BY (m.role = 'admin') DESC, m.created_at, m.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// The `oidc_subject` an agent principal is minted under.
///
/// `app_user` carries no `tenant_id` (`0001_platform.sql`) and the agent catalogue is per-tenant
/// (`UNIQUE (tenant_id, key)`), so the tenant id is part of the subject. The `agent:` prefix never
/// collides with the `licence:` service principals (`crates/auth/src/machine.rs`).
pub fn agent_subject(tenant: TenantId, key: &str) -> String {
    format!("agent:{}:{key}", tenant.as_uuid())
}

/// Mint (or find) the `app_user` of kind `agent` for one capability agent.
///
/// Called by both create paths — the action's `create_agent_tx` and the catalogue seeder's direct
/// INSERT — because a principal that exists for only one of them is the same defect as the dead
/// `toolset` slot: a mechanism half the estate never reaches.
pub async fn ensure_agent_principal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Uuid, sqlx::Error> {
    let subject = agent_subject(tenant, key);
    sqlx::query(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ($1, $2, 'agent')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL DO NOTHING",
    )
    .bind(&subject)
    .bind(key)
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
        .bind(&subject)
        .fetch_one(conn)
        .await
}

/// The principal an agent's own invocations are attributed to, when it has one.
///
/// A missing agent, a non-active agent (`capability_agent.status <> 'active'`), or a missing or
/// inactive `app_user` principal returns `None`; the caller falls back to the tenant actor so an
/// agent installed before the backfill keeps working. This is attribution, never authorization:
/// `invoke` performs no membership check on the actor.
pub async fn agent_actor(
    pool: &PgPool,
    tenant: TenantId,
    agent_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT u.id
           FROM capability_agent a
           JOIN app_user u
             ON u.oidc_subject = 'agent:' || a.tenant_id::text || ':' || a.key
            AND u.kind = 'agent'
          WHERE a.tenant_id = $1
            AND a.id = $2
            AND a.status = 'active'
            AND u.status = 'active'",
    )
    .bind(tenant.as_uuid())
    .bind(agent_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// The active capability agents whose own `app_user` principal is `actor_id`.
///
/// The deterministic subject (`agent:<tenant>:<key>`) and `u.kind = 'agent'` are the only
/// trusted link between an authenticated caller's principal and an executor spec; a human or
/// service row squatting the reserved prefix is not an agent. Empty means the caller is not a
/// provably active capability agent in this tenant (the caller-facing fail-closed condition).
pub async fn actor_capability_agents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT a.id
           FROM capability_agent a
           JOIN app_user u
             ON u.oidc_subject = 'agent:' || a.tenant_id::text || ':' || a.key
            AND u.kind = 'agent'
          WHERE a.tenant_id = $1
            AND u.id = $2
            AND a.status = 'active'
            AND u.status = 'active'
          ORDER BY a.id",
    )
    .bind(tenant.as_uuid())
    .bind(actor_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// The first active person in `tenant` other than `excluded` — the distinct approver §5.4
/// requires. An account registered as an agent or service, or on the agent-operated
/// registration, is not a person (the rule of `approval::account_is_person_tx`). `None` means the
/// tenant has no second person, and the caller must report that rather than relaxing the
/// exclusion (ledger v1-w4b-4).
pub async fn tenant_actor_excluding(
    pool: &PgPool,
    tenant: TenantId,
    excluded: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let agent_operated =
        crate::approval::agent_operated_account_ids().map_err(sqlx::Error::Protocol)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT m.user_id
           FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE m.tenant_id = $1 AND m.user_id <> $2 AND u.status = 'active'
            AND u.kind = 'human' AND m.user_id <> ALL($3)
          ORDER BY (m.role = 'admin') DESC, m.created_at, m.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(excluded)
    .bind(agent_operated)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// Whether `user_id` is an **active** member of `tenant`.
///
/// The operator CLI's `--actor-id` names the user a governance act is performed BY; the id is
/// validated here rather than trusted, so a typo, another tenant's user or a deactivated one is
/// refused before any action runs. `app_user.status` is part of the check: an inactive person is
/// not an actor.
pub async fn tenant_member(
    pool: &PgPool,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    let member: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM membership m
               JOIN app_user u ON u.id = m.user_id
              WHERE m.tenant_id = $1 AND m.user_id = $2 AND u.status = 'active'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(member)
}

/// The active `app_user` whose email is `email`, with its memberships.
///
/// This is the email-keyed half of login (owner ruling 2026-11-09): a Keycloak account may be
/// deleted and a new one created, and the new subject must still be the same person. The lookup
/// is case-insensitive and returns the SAME [`Identity`] shape as [`resolve_identity`], so the
/// caller can rebind the subject and carry on.
///
/// `Ok(None)` means no active user holds that email. It is not an authorization decision on its
/// own — the caller still requires a verified email and, failing a row, a pending invite.
pub async fn resolve_identity_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<Identity>, sqlx::Error> {
    let user: Option<(uuid::Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT id, coalesce(oidc_subject, ''), display_name, coalesce(email, ''), kind
           FROM app_user
          WHERE lower(email) = lower($1) AND status = 'active'
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(email)
    .fetch_optional(db)
    .await?;
    let Some((user_id, oidc_subject, display_name, email, kind)) = user else {
        return Ok(None);
    };
    let user_id = Id::from_uuid(user_id).map_err(decode)?;
    let memberships = memberships_of(db, user_id).await?;
    Ok(Some(Identity {
        user_id,
        subject: oidc_subject,
        display_name,
        email: (!email.is_empty()).then_some(email),
        kind,
        memberships,
    }))
}

/// Every membership of `user_id`, read under `membership_self_read`.
pub async fn memberships_of(db: &PgPool, user_id: Id) -> Result<Vec<MembershipRow>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("SELECT set_config('app.current_user', $1, true)")
        .bind(user_id.to_string())
        .execute(&mut *tx)
        .await?;
    let rows: Vec<(uuid::Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT m.tenant_id, t.slug, t.name, t.status, m.role
           FROM membership m
           JOIN tenant t ON t.id = m.tenant_id
          WHERE m.user_id = app_current_user()
          ORDER BY t.slug, t.id",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    rows.into_iter()
        .map(|(tenant_id, slug, name, status, role)| {
            Ok(MembershipRow {
                tenant_id: TenantId::from_uuid(tenant_id).map_err(decode)?,
                tenant_slug: slug,
                tenant_name: name,
                tenant_status: status,
                role,
            })
        })
        .collect()
}

/// Rebind an existing user row to a new OIDC subject.
///
/// The person is the email, not the subject: a deleted-and-recreated Keycloak account presents a
/// new `sub` and must land on the same `app_user` row, or their memberships and history fork.
/// Returns the row count so the caller can log a real change rather than a no-op.
pub async fn rebind_subject(db: &PgPool, user_id: Uuid, subject: &str) -> Result<u64, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE app_user
            SET oidc_subject = $2, version = version + 1, updated_at = now()
          WHERE id = $1 AND (oidc_subject IS NULL OR oidc_subject <> $2)",
    )
    .bind(user_id)
    .bind(subject)
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Create the `app_user` row for an invited person, keyed by the verified subject.
///
/// Called only after a pending invite for `email` was found; there is no silent sign-up.
pub async fn create_invited_user(
    db: &PgPool,
    subject: &str,
    email: &str,
    display_name: &str,
) -> Result<Id, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind, status)
         VALUES ($1, $2, $3, 'human', 'active')
         RETURNING id",
    )
    .bind(subject)
    .bind(email)
    .bind(display_name)
    .fetch_one(db)
    .await?;
    Id::from_uuid(id).map_err(decode)
}
