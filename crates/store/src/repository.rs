//! Repositories as references, never clones (S09 §5.3).
//!
//! A repository row describes where code lives — `provider`, `url`, `default_branch`, the provider's
//! installation handle — and optionally points at a `secret` row for its credential. The conveyor does not
//! clone, mirror or index anything here: coding work is an external `coding_jobs.create`, and the repository
//! is what that call names.
//!
//! `project_repository` is the link. It has no id and no version: the identity is `(project, repository)`,
//! and the only writes are link and unlink.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_parent_tx};

/// A repository row as the API returns it.
#[derive(Clone, Debug, PartialEq)]
pub struct RepositoryRecord {
    /// The row id.
    pub id: Uuid,
    /// `github` today; free text because the provider handle is the consumer's.
    pub provider: String,
    /// The clone URL.
    pub url: String,
    /// The branch a job uses when it names none.
    pub default_branch: String,
    /// The provider's installation id, opaque.
    pub installation_ref: Option<String>,
    /// The `secret` row that holds the credential, when one is configured.
    pub credential_secret_id: Option<Uuid>,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// The fields a create supplies.
#[derive(Clone, Debug)]
pub struct NewRepository {
    /// `github` unless the caller says otherwise.
    pub provider: String,
    /// The clone URL.
    pub url: String,
    /// The default branch.
    pub default_branch: String,
    /// The provider installation handle.
    pub installation_ref: Option<String>,
    /// The credential secret, resolved in the caller's tenant.
    pub credential_secret_id: Option<Uuid>,
}

/// What an update may change. `url` is immutable: it is the repository's identity.
#[derive(Clone, Debug, Default)]
pub struct RepositoryPatch {
    /// The new default branch.
    pub default_branch: Option<String>,
    /// The new installation handle.
    pub installation_ref: Option<Option<String>>,
    /// The new credential secret (`Some(None)` clears it).
    pub credential_secret_id: Option<Option<Uuid>>,
}

/// Why a repository read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryStoreError {
    /// No such row in this tenant.
    #[error("the repository does not exist in this tenant")]
    NotFound,
    /// `(tenant_id, url)` is unique.
    #[error("a repository with that url already exists in this tenant")]
    UrlTaken,
    /// The row moved.
    #[error("the repository is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The link already exists.
    #[error("that repository is already linked to the project")]
    AlreadyLinked,
    /// A referenced parent does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// More than one repository is registered and no project context selects one.
    #[error("more than one repository is registered ({count}); name the project or repository")]
    Ambiguous {
        /// How many repository rows this tenant holds.
        count: usize,
    },
    /// An explicitly named repository is not registered in this tenant.
    #[error("no repository {reference:?} is registered in this tenant")]
    NotRegistered {
        /// The repository slug or URL the caller named.
        reference: String,
    },
    /// A registered repository has no sealed credential.
    #[error("the repository {url:?} has no sealed credential")]
    CredentialMissing {
        /// The repository URL.
        url: String,
    },
    /// A registered repository's sealed credential could not be opened.
    #[error("the repository credential {alias:?} could not be opened: {reason}")]
    CredentialUnavailable {
        /// The secret name (the credential alias).
        alias: String,
        /// Why opening failed.
        reason: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// A tenant's registered repository together with the alias of its sealed credential.
///
/// The repository row is the tenant's binding; `credential_alias` is the `secret.name` its
/// `credential_secret_id` points at (the same alias the tool broker names). It is `None` when the
/// repository row names no credential.
#[derive(Clone, Debug, PartialEq)]
pub struct RepositoryBinding {
    /// The bound repository row.
    pub repository: RepositoryRecord,
    /// The sealed credential alias (`secret.name`), when one is bound.
    pub credential_alias: Option<String>,
}

/// Parse the GitHub `owner/name` slug from a registered repository URL or a bare slug.
///
/// Accepts `https://github.com/<owner>/<name>[.git]`, `http://github.com/...`,
/// `git@github.com:<owner>/<name>.git` and bare `owner/name`. Anything else (another host, an extra
/// path segment, a dot segment) is `None` — a repository that cannot be named in a GitHub API path.
pub fn github_repo_slug(input: &str) -> Option<String> {
    let trimmed = input.trim().trim_end_matches('/');
    let path = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
        .or_else(|| trimmed.strip_prefix("git@github.com:"))
        .unwrap_or(trimmed);
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut parts = path.split('/');
    let owner = parts.next()?;
    let name = parts.next()?;
    if parts.next().is_some() || !valid_github_segment(owner) || !valid_github_segment(name) {
        return None;
    }
    Some(format!("{owner}/{name}"))
}

fn valid_github_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

impl RepositoryRecord {
    /// The GitHub `owner/name` slug this row names, when its URL is a GitHub repository.
    pub fn github_slug(&self) -> Option<String> {
        github_repo_slug(&self.url)
    }
}

/// Resolve the tenant's repository binding.
///
/// * `project_id` — the repository linked to that project (`primary` preferred).
/// * `repo` — an explicitly named repository; it must be registered by this tenant, and an
///   unknown slug is [`RepositoryStoreError::NotRegistered`], never a fallback to another row.
/// * neither — the tenant's default: the one repository, or the single repository linked as
///   `primary` to a project. More than one unlinked repository is
///   [`RepositoryStoreError::Ambiguous`] rather than a silent arbitrary pick.
pub async fn resolve_repository_binding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    repo: Option<&str>,
) -> Result<Option<RepositoryBinding>, RepositoryStoreError> {
    let record = if let Some(reference) = repo.map(str::trim).filter(|repo| !repo.is_empty()) {
        let wanted =
            github_repo_slug(reference).ok_or_else(|| RepositoryStoreError::NotRegistered {
                reference: reference.to_owned(),
            })?;
        let records = list_repositories_tx(&mut *conn, tenant).await?;
        records
            .into_iter()
            .find(|record| {
                record
                    .github_slug()
                    .is_some_and(|slug| slug.eq_ignore_ascii_case(&wanted))
            })
            .ok_or_else(|| RepositoryStoreError::NotRegistered {
                reference: reference.to_owned(),
            })?
    } else if let Some(project_id) = project_id {
        let linked = list_project_repositories_tx(&mut *conn, tenant, project_id).await?;
        let mut first: Option<RepositoryRecord> = None;
        let mut primary: Option<RepositoryRecord> = None;
        for (record, role) in linked {
            if first.is_none() {
                first = Some(record.clone());
            }
            if role == "primary" {
                primary = Some(record);
            }
        }
        match primary.or(first) {
            Some(record) => record,
            None => return Ok(None),
        }
    } else {
        let records = list_repositories_tx(&mut *conn, tenant).await?;
        match records.len() {
            0 => return Ok(None),
            1 => records.into_iter().next().expect("one repository"),
            count => {
                let primaries = primary_linked_repository_ids_tx(&mut *conn, tenant).await?;
                if primaries.len() == 1 {
                    let id = primaries[0];
                    records
                        .into_iter()
                        .find(|record| record.id == id)
                        .ok_or(RepositoryStoreError::NotFound)?
                } else {
                    return Err(RepositoryStoreError::Ambiguous { count });
                }
            }
        }
    };
    let credential_alias =
        credential_alias_tx(&mut *conn, tenant, record.credential_secret_id).await?;
    if credential_alias.is_none() && record.credential_secret_id.is_some() {
        return Err(RepositoryStoreError::CredentialMissing {
            url: record.url.clone(),
        });
    }
    Ok(Some(RepositoryBinding {
        repository: record,
        credential_alias,
    }))
}

async fn primary_linked_repository_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<Uuid>, RepositoryStoreError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT repository_id FROM project_repository
          WHERE tenant_id = $1 AND role = 'primary'",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(ids)
}

async fn credential_alias_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    secret_id: Option<Uuid>,
) -> Result<Option<String>, RepositoryStoreError> {
    let Some(secret_id) = secret_id else {
        return Ok(None);
    };
    let name: Option<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(secret_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(name)
}

/// Open the sealed credential for a resolved repository binding, returning `(alias, bytes)`.
///
/// The plaintext never leaves the process that must use it; callers decode it with
/// [`credential_token`] where a bearer token is what the upstream expects. A binding with no
/// credential is [`RepositoryStoreError::CredentialMissing`]; a secret that cannot be opened is
/// [`RepositoryStoreError::CredentialUnavailable`].
pub async fn open_repository_credential_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding: &RepositoryBinding,
) -> Result<(String, Vec<u8>), RepositoryStoreError> {
    let Some(secret_id) = binding.repository.credential_secret_id else {
        return Err(RepositoryStoreError::CredentialMissing {
            url: binding.repository.url.clone(),
        });
    };
    let Some(alias) = binding.credential_alias.clone() else {
        return Err(RepositoryStoreError::CredentialMissing {
            url: binding.repository.url.clone(),
        });
    };
    match crate::secret::open_tx(&mut *conn, tenant, secret_id).await {
        Ok(bytes) => Ok((alias, bytes)),
        Err(error) => Err(RepositoryStoreError::CredentialUnavailable {
            alias,
            reason: error.to_string(),
        }),
    }
}

/// Decode a sealed credential's bytes into its bearer token string.
///
/// A raw BYO credential is stored as its token bytes; a licence-minted credential is the JSON
/// envelope `{"token": "...", ...}`. Both shapes are accepted; a JSON envelope without a usable
/// `token` member, a PEM key and a document behind a byte-order mark are refused rather than sent as
/// a raw bearer.
pub fn credential_token(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{') {
        let value: serde_json::Value = serde_json::from_str(trimmed).ok()?;
        let token = value
            .get("token")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|token| crate::secret::is_raw_bearer(token))?;
        return Some(token.to_owned());
    }
    crate::secret::is_raw_bearer(trimmed).then(|| trimmed.to_owned())
}

const REPOSITORY_COLUMNS: &str = "id, provider, url, default_branch, installation_ref, \
                                  credential_secret_id, version, created_at, updated_at";

type RepositoryRow = (
    Uuid,
    String,
    String,
    String,
    Option<String>,
    Option<Uuid>,
    i64,
    DateTime<Utc>,
    DateTime<Utc>,
);

/// One row of the linked-repositories join: the repository columns plus the link's role.
type ProjectRepositoryRow = (
    Uuid,
    String,
    String,
    String,
    Option<String>,
    Option<Uuid>,
    i64,
    DateTime<Utc>,
    DateTime<Utc>,
    String,
);

impl From<RepositoryRow> for RepositoryRecord {
    fn from(row: RepositoryRow) -> Self {
        Self {
            id: row.0,
            provider: row.1,
            url: row.2,
            default_branch: row.3,
            installation_ref: row.4,
            credential_secret_id: row.5,
            version: crate::version_of(row.6),
            created_at: row.7,
            updated_at: row.8,
        }
    }
}

/// Insert one repository.
pub async fn create_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewRepository,
) -> Result<RepositoryRecord, RepositoryStoreError> {
    if let Some(secret) = input.credential_secret_id {
        ensure_parent_tx(&mut *conn, tenant, Parent::Secret, secret).await?;
    }
    let sql = format!(
        "INSERT INTO repository (tenant_id, provider, url, default_branch, installation_ref, \
                                 credential_secret_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {REPOSITORY_COLUMNS}"
    );
    let row: RepositoryRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.provider)
        .bind(&input.url)
        .bind(&input.default_branch)
        .bind(&input.installation_ref)
        .bind(input.credential_secret_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(db) if db.is_unique_violation() => RepositoryStoreError::UrlTaken,
            _ => RepositoryStoreError::Database(error),
        })?;
    Ok(row.into())
}

/// One repository, or `None` when it is not this tenant's.
pub async fn get_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RepositoryRecord>, RepositoryStoreError> {
    let sql =
        format!("SELECT {REPOSITORY_COLUMNS} FROM repository WHERE tenant_id = $1 AND id = $2");
    let row: Option<RepositoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// This tenant's repositories, ordered by url.
pub async fn list_repositories_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<RepositoryRecord>, RepositoryStoreError> {
    let sql = format!(
        "SELECT {REPOSITORY_COLUMNS} FROM repository WHERE tenant_id = $1 ORDER BY url, id LIMIT 1000"
    );
    let rows: Vec<RepositoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Update a repository's mutable fields, at the caller's version.
pub async fn update_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &RepositoryPatch,
) -> Result<RepositoryRecord, RepositoryStoreError> {
    let current = lock_repository_tx(&mut *conn, tenant, id).await?;
    if current.version != expected_version {
        return Err(RepositoryStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let secret = match patch.credential_secret_id {
        Some(value) => value,
        None => current.credential_secret_id,
    };
    if let Some(secret) = secret {
        ensure_parent_tx(&mut *conn, tenant, Parent::Secret, secret).await?;
    }
    let installation_ref = match &patch.installation_ref {
        Some(value) => value.clone(),
        None => current.installation_ref.clone(),
    };
    let sql = format!(
        "UPDATE repository
            SET default_branch = $3, installation_ref = $4, credential_secret_id = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {REPOSITORY_COLUMNS}"
    );
    let row: RepositoryRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(
            patch
                .default_branch
                .clone()
                .unwrap_or(current.default_branch.clone()),
        )
        .bind(installation_ref)
        .bind(secret)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Delete one repository and every project link to it, guarded by the caller's version.
///
/// The versioned delete is what makes `If-Match` mean something on a destructive action: the
/// handler's read and this delete are two statements, and a concurrent update between them must be
/// refused (412) rather than destroyed. The link rows are removed only after the guard passes.
pub async fn delete_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
) -> Result<(), RepositoryStoreError> {
    let current: Option<(i64,)> = sqlx::query_as(
        "SELECT version FROM repository WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let (current,) = current.ok_or(RepositoryStoreError::NotFound)?;
    let current_version = crate::version_of(current);
    if current_version != expected_version {
        return Err(RepositoryStoreError::VersionMismatch {
            current: current_version,
        });
    }
    sqlx::query("DELETE FROM project_repository WHERE tenant_id = $1 AND repository_id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM repository WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Link a repository to a project. Idempotency is the caller's: a second link is `AlreadyLinked`.
pub async fn link_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    repository_id: Uuid,
    role: &str,
) -> Result<(), RepositoryStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::Project, project_id).await?;
    ensure_parent_tx(&mut *conn, tenant, Parent::Repository, repository_id).await?;
    sqlx::query(
        "INSERT INTO project_repository (tenant_id, project_id, repository_id, role)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(repository_id)
    .bind(role)
    .execute(&mut *conn)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            RepositoryStoreError::AlreadyLinked
        }
        _ => RepositoryStoreError::Database(error),
    })?;
    Ok(())
}

/// Unlink a repository from a project; the row must exist.
pub async fn unlink_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    repository_id: Uuid,
) -> Result<(), RepositoryStoreError> {
    let affected = sqlx::query(
        "DELETE FROM project_repository
          WHERE tenant_id = $1 AND project_id = $2 AND repository_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(repository_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(RepositoryStoreError::NotFound);
    }
    Ok(())
}

/// The repositories linked to one project, as `(repository, role)`.
pub async fn list_project_repositories_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<(RepositoryRecord, String)>, RepositoryStoreError> {
    let sql = "SELECT r.id, r.provider, r.url, r.default_branch, r.installation_ref, \
                r.credential_secret_id, r.version, r.created_at, r.updated_at, pr.role
           FROM project_repository pr
           JOIN repository r ON r.tenant_id = pr.tenant_id AND r.id = pr.repository_id
          WHERE pr.tenant_id = $1 AND pr.project_id = $2
          ORDER BY pr.role, r.url";
    let rows: Vec<ProjectRepositoryRow> = sqlx::query_as(sql)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let role = row.9.clone();
            let record = RepositoryRecord::from((
                row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8,
            ));
            (record, role)
        })
        .collect())
}

/// One link between a project and a repository.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct ProjectLink {
    /// The repository.
    pub repository_id: Uuid,
    /// Its clone URL.
    pub url: String,
    /// The role the project plays with it.
    pub role: String,
    /// When the link was made, which is not when the repository was registered. A link cannot be
    /// changed; linking again makes a new one.
    pub linked_at: DateTime<Utc>,
}

/// The repository links of one project.
pub async fn project_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<ProjectLink>, RepositoryStoreError> {
    Ok(sqlx::query_as(
        "SELECT r.id AS repository_id, r.url, pr.role, pr.created_at AS linked_at
           FROM project_repository pr
           JOIN repository r ON r.tenant_id = pr.tenant_id AND r.id = pr.repository_id
          WHERE pr.tenant_id = $1 AND pr.project_id = $2
          ORDER BY pr.role, r.url",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Read the row `FOR UPDATE` and fail with `NotFound` when it is absent.
async fn lock_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<RepositoryRecord, RepositoryStoreError> {
    let sql = format!(
        "SELECT {REPOSITORY_COLUMNS} FROM repository WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<RepositoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Into::into).ok_or(RepositoryStoreError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::credential_token;

    #[test]
    fn only_a_raw_token_or_an_envelope_token_is_a_bearer() {
        assert_eq!(credential_token(b" ghp_raw\n").as_deref(), Some("ghp_raw"));
        assert_eq!(
            credential_token(br#"{"token":"minted","source":"licences"}"#).as_deref(),
            Some("minted")
        );
        for value in [
            r#"{"app_id":1,"private_key_pem":"KEY_MARKER"}"#,
            "\u{feff}{\"app_id\":1,\"private_key_pem\":\"KEY_MARKER\"}",
            "-----BEGIN KEY_MARKER",
            r#"{"token":"-----BEGIN KEY_MARKER"}"#,
        ] {
            assert_eq!(credential_token(value.as_bytes()), None, "{value:?}");
        }
    }
}
