#![forbid(unsafe_code)]
//! The GitHub channel's tenant-scoped fact rows (SPEC_V2 §9.1, §12 row T6; conveyor#3177).
//!
//! One sync of a registered repository writes one current row per GitHub fact — an issue by its
//! number, a branch by its name, a pull request by its number, a check run by its GitHub id and a
//! merge by its merge commit SHA. A repeated sync is idempotent: an unchanged fact writes
//! nothing, a changed fact updates its row in place and appends the previous and current
//! snapshots to `github_fact_history`, so no duplicate row is created and the prior fact is kept
//! as history.
//!
//! Every function takes the caller's already-scoped transaction (`_tx` shape, CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// One issue fact as the sync writes and reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GithubIssueFact {
    /// GitHub's numeric issue id.
    pub github_id: i64,
    /// The issue number within the repository.
    pub number: i64,
    /// The issue title.
    pub title: String,
    /// `open` or `closed`.
    pub state: String,
    /// The issue's browser URL.
    pub html_url: String,
}

/// One branch fact: the branch name and the commit SHA its head points at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GithubBranchFact {
    /// The branch name.
    pub name: String,
    /// The commit SHA at the branch head.
    pub head_sha: String,
}

/// One pull-request fact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GithubPullRequestFact {
    /// GitHub's numeric pull request id.
    pub github_id: i64,
    /// The pull request number within the repository.
    pub number: i64,
    /// The pull request title.
    pub title: String,
    /// The pull request body (carries the unit's closing reference and branch facts).
    pub body: String,
    /// `open` or `closed`.
    pub state: String,
    /// The head branch name.
    pub head_ref: String,
    /// The head commit SHA.
    pub head_sha: String,
    /// The base branch name.
    pub base_ref: String,
    /// Whether the pull request has been merged.
    pub merged: bool,
    /// When it was merged, when it was.
    pub merged_at: Option<DateTime<Utc>>,
    /// GitHub's merge commit SHA, when merged.
    pub merge_commit_sha: Option<String>,
    /// The pull request's browser URL.
    pub html_url: String,
}

/// One check-run fact on a commit SHA.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GithubCheckRunFact {
    /// GitHub's numeric check-run id.
    pub github_id: i64,
    /// The commit SHA the check ran on.
    pub head_sha: String,
    /// The check's name.
    pub name: String,
    /// `queued | in_progress | completed | waiting | requested | pending`.
    pub status: String,
    /// `success | failure | neutral | cancelled | skipped | timed_out | action_required |
    /// stale | startup_failure`; `None` until the run completes.
    pub conclusion: Option<String>,
    /// The pull request number this check belongs to, when GitHub names one.
    pub pull_number: Option<i64>,
}

/// One merge fact: a merged pull request and its merge commit SHA.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GithubMergeFact {
    /// The merged pull request's number.
    pub pull_number: i64,
    /// The merge commit SHA (the queue squashes; this is `mergeCommit.oid`).
    pub merge_sha: String,
    /// The merged pull request's head SHA.
    pub head_sha: String,
    /// The base branch the pull request merged into.
    pub base_ref: String,
    /// When the pull request was merged.
    pub merged_at: DateTime<Utc>,
}

/// Everything one sync fetched for one repository.
#[derive(Clone, Debug, Default)]
pub struct GithubSnapshot {
    /// Issue facts.
    pub issues: Vec<GithubIssueFact>,
    /// Branch facts.
    pub branches: Vec<GithubBranchFact>,
    /// Pull-request facts.
    pub pull_requests: Vec<GithubPullRequestFact>,
    /// Check-run facts.
    pub check_runs: Vec<GithubCheckRunFact>,
    /// Merge facts.
    pub merges: Vec<GithubMergeFact>,
}

/// How many rows one sync wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SyncCounts {
    /// Issue facts inserted or updated.
    pub issues: i64,
    /// Branch facts inserted or updated.
    pub branches: i64,
    /// Pull-request facts inserted or updated.
    pub pull_requests: i64,
    /// Check-run facts inserted or updated.
    pub check_runs: i64,
    /// Merge facts inserted or updated.
    pub merges: i64,
    /// Rows inserted across every fact kind.
    pub inserted: i64,
    /// Rows updated across every fact kind.
    pub updated: i64,
    /// History rows appended for the updated facts.
    pub history: i64,
}

/// One `github_fact_history` row: the previous and current snapshot of a changed fact.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct FactHistoryRow {
    /// The fact kind (`issue | branch | pull_request | check_run | merge`).
    pub fact_kind: String,
    /// The fact's key within the repository (number, branch name, GitHub id or merge SHA).
    pub fact_key: String,
    /// The previous snapshot.
    pub previous: Value,
    /// The current snapshot.
    pub current: Value,
    /// When the change was recorded.
    pub recorded_at: DateTime<Utc>,
}

/// One write outcome for one fact.
struct WriteOutcome {
    inserted: bool,
    updated: bool,
    history: bool,
}

impl SyncCounts {
    fn absorb(&mut self, kind: &str, outcome: &WriteOutcome) {
        self.inserted += i64::from(outcome.inserted);
        self.updated += i64::from(outcome.updated);
        self.history += i64::from(outcome.history);
        let written = i64::from(outcome.inserted || outcome.updated);
        match kind {
            "issues" => self.issues += written,
            "branches" => self.branches += written,
            "pull_requests" => self.pull_requests += written,
            "check_runs" => self.check_runs += written,
            "merges" => self.merges += written,
            _ => {}
        }
    }
}

async fn history_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact_kind: &str,
    fact_key: &str,
    previous: &Value,
    current: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO github_fact_history
             (tenant_id, repository_id, fact_kind, fact_key, previous, current)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(fact_kind)
    .bind(fact_key)
    .bind(previous)
    .bind(current)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

fn snapshot(fact: &impl Serialize) -> Result<Value, sqlx::Error> {
    serde_json::to_value(fact).map_err(|error| sqlx::Error::Protocol(error.to_string()))
}

async fn upsert_issue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact: &GithubIssueFact,
) -> Result<WriteOutcome, sqlx::Error> {
    let existing: Option<GithubIssueFact> = sqlx::query_as(
        "SELECT github_id, number, title, state, html_url
           FROM github_issue_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND number = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(fact.number)
    .fetch_optional(&mut *conn)
    .await?;
    match existing {
        None => {
            sqlx::query(
                "INSERT INTO github_issue_fact
                     (tenant_id, repository_id, github_id, number, title, state, html_url)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.github_id)
            .bind(fact.number)
            .bind(&fact.title)
            .bind(&fact.state)
            .bind(&fact.html_url)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: true,
                updated: false,
                history: false,
            })
        }
        Some(old) if old == *fact => Ok(WriteOutcome {
            inserted: false,
            updated: false,
            history: false,
        }),
        Some(old) => {
            history_tx(
                &mut *conn,
                tenant,
                repository_id,
                "issue",
                &fact.number.to_string(),
                &snapshot(&old)?,
                &snapshot(fact)?,
            )
            .await?;
            sqlx::query(
                "UPDATE github_issue_fact
                    SET github_id = $3, title = $4, state = $5, html_url = $6, synced_at = now()
                  WHERE tenant_id = $1 AND repository_id = $2 AND number = $7",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.github_id)
            .bind(&fact.title)
            .bind(&fact.state)
            .bind(&fact.html_url)
            .bind(fact.number)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: false,
                updated: true,
                history: true,
            })
        }
    }
}

async fn upsert_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact: &GithubBranchFact,
) -> Result<WriteOutcome, sqlx::Error> {
    let existing: Option<GithubBranchFact> = sqlx::query_as(
        "SELECT name, head_sha
           FROM github_branch_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND name = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(&fact.name)
    .fetch_optional(&mut *conn)
    .await?;
    match existing {
        None => {
            sqlx::query(
                "INSERT INTO github_branch_fact (tenant_id, repository_id, name, head_sha)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(&fact.name)
            .bind(&fact.head_sha)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: true,
                updated: false,
                history: false,
            })
        }
        Some(old) if old == *fact => Ok(WriteOutcome {
            inserted: false,
            updated: false,
            history: false,
        }),
        Some(old) => {
            history_tx(
                &mut *conn,
                tenant,
                repository_id,
                "branch",
                &fact.name,
                &snapshot(&old)?,
                &snapshot(fact)?,
            )
            .await?;
            sqlx::query(
                "UPDATE github_branch_fact
                    SET head_sha = $3, synced_at = now()
                  WHERE tenant_id = $1 AND repository_id = $2 AND name = $4",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(&fact.head_sha)
            .bind(&fact.name)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: false,
                updated: true,
                history: true,
            })
        }
    }
}

async fn upsert_pull_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact: &GithubPullRequestFact,
) -> Result<WriteOutcome, sqlx::Error> {
    let existing: Option<GithubPullRequestFact> = sqlx::query_as(
        "SELECT github_id, number, title, body, state, head_ref, head_sha, base_ref, merged, \
                merged_at, merge_commit_sha, html_url
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND number = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(fact.number)
    .fetch_optional(&mut *conn)
    .await?;
    match existing {
        None => {
            sqlx::query(
                "INSERT INTO github_pull_request_fact
                     (tenant_id, repository_id, github_id, number, title, body, state, head_ref, \
                      head_sha, base_ref, merged, merged_at, merge_commit_sha, html_url)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.github_id)
            .bind(fact.number)
            .bind(&fact.title)
            .bind(&fact.body)
            .bind(&fact.state)
            .bind(&fact.head_ref)
            .bind(&fact.head_sha)
            .bind(&fact.base_ref)
            .bind(fact.merged)
            .bind(fact.merged_at)
            .bind(&fact.merge_commit_sha)
            .bind(&fact.html_url)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: true,
                updated: false,
                history: false,
            })
        }
        Some(old) if old == *fact => Ok(WriteOutcome {
            inserted: false,
            updated: false,
            history: false,
        }),
        Some(old) => {
            history_tx(
                &mut *conn,
                tenant,
                repository_id,
                "pull_request",
                &fact.number.to_string(),
                &snapshot(&old)?,
                &snapshot(fact)?,
            )
            .await?;
            sqlx::query(
                "UPDATE github_pull_request_fact
                    SET github_id = $3, title = $4, body = $5, state = $6, head_ref = $7, \
                        head_sha = $8, base_ref = $9, merged = $10, merged_at = $11, \
                        merge_commit_sha = $12, html_url = $13, synced_at = now()
                  WHERE tenant_id = $1 AND repository_id = $2 AND number = $14",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.github_id)
            .bind(&fact.title)
            .bind(&fact.body)
            .bind(&fact.state)
            .bind(&fact.head_ref)
            .bind(&fact.head_sha)
            .bind(&fact.base_ref)
            .bind(fact.merged)
            .bind(fact.merged_at)
            .bind(&fact.merge_commit_sha)
            .bind(&fact.html_url)
            .bind(fact.number)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: false,
                updated: true,
                history: true,
            })
        }
    }
}

async fn upsert_check_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact: &GithubCheckRunFact,
) -> Result<WriteOutcome, sqlx::Error> {
    let existing: Option<GithubCheckRunFact> = sqlx::query_as(
        "SELECT github_id, head_sha, name, status, conclusion, pull_number
           FROM github_check_run_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND github_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(fact.github_id)
    .fetch_optional(&mut *conn)
    .await?;
    match existing {
        None => {
            sqlx::query(
                "INSERT INTO github_check_run_fact
                     (tenant_id, repository_id, github_id, head_sha, name, status, conclusion, \
                      pull_number)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.github_id)
            .bind(&fact.head_sha)
            .bind(&fact.name)
            .bind(&fact.status)
            .bind(&fact.conclusion)
            .bind(fact.pull_number)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: true,
                updated: false,
                history: false,
            })
        }
        Some(old) if old == *fact => Ok(WriteOutcome {
            inserted: false,
            updated: false,
            history: false,
        }),
        Some(old) => {
            history_tx(
                &mut *conn,
                tenant,
                repository_id,
                "check_run",
                &fact.github_id.to_string(),
                &snapshot(&old)?,
                &snapshot(fact)?,
            )
            .await?;
            sqlx::query(
                "UPDATE github_check_run_fact
                    SET head_sha = $3, name = $4, status = $5, conclusion = $6, \
                        pull_number = $7, synced_at = now()
                  WHERE tenant_id = $1 AND repository_id = $2 AND github_id = $8",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(&fact.head_sha)
            .bind(&fact.name)
            .bind(&fact.status)
            .bind(&fact.conclusion)
            .bind(fact.pull_number)
            .bind(fact.github_id)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: false,
                updated: true,
                history: true,
            })
        }
    }
}

async fn upsert_merge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact: &GithubMergeFact,
) -> Result<WriteOutcome, sqlx::Error> {
    let existing: Option<GithubMergeFact> = sqlx::query_as(
        "SELECT pull_number, merge_sha, head_sha, base_ref, merged_at
           FROM github_merge_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND merge_sha = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(&fact.merge_sha)
    .fetch_optional(&mut *conn)
    .await?;
    match existing {
        None => {
            sqlx::query(
                "INSERT INTO github_merge_fact
                     (tenant_id, repository_id, pull_number, merge_sha, head_sha, base_ref, \
                      merged_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.pull_number)
            .bind(&fact.merge_sha)
            .bind(&fact.head_sha)
            .bind(&fact.base_ref)
            .bind(fact.merged_at)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: true,
                updated: false,
                history: false,
            })
        }
        Some(old) if old == *fact => Ok(WriteOutcome {
            inserted: false,
            updated: false,
            history: false,
        }),
        Some(old) => {
            history_tx(
                &mut *conn,
                tenant,
                repository_id,
                "merge",
                &fact.merge_sha,
                &snapshot(&old)?,
                &snapshot(fact)?,
            )
            .await?;
            sqlx::query(
                "UPDATE github_merge_fact
                    SET pull_number = $3, head_sha = $4, base_ref = $5, merged_at = $6, \
                        synced_at = now()
                  WHERE tenant_id = $1 AND repository_id = $2 AND merge_sha = $7",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(fact.pull_number)
            .bind(&fact.head_sha)
            .bind(&fact.base_ref)
            .bind(fact.merged_at)
            .bind(&fact.merge_sha)
            .execute(&mut *conn)
            .await?;
            Ok(WriteOutcome {
                inserted: false,
                updated: true,
                history: true,
            })
        }
    }
}

/// Write one repository's fetched facts into its tenant-scoped rows.
///
/// A fact already present with the same values writes nothing. A changed fact updates its row
/// in place and appends its previous and current snapshots to `github_fact_history`. A new fact
/// inserts one row. The returned counts name every row inserted or updated per fact kind.
pub async fn sync_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    snapshot: &GithubSnapshot,
) -> Result<SyncCounts, sqlx::Error> {
    let mut counts = SyncCounts::default();
    for fact in &snapshot.issues {
        let written = upsert_issue_tx(&mut *conn, tenant, repository_id, fact).await?;
        counts.absorb("issues", &written);
    }
    for fact in &snapshot.branches {
        let written = upsert_branch_tx(&mut *conn, tenant, repository_id, fact).await?;
        counts.absorb("branches", &written);
    }
    for fact in &snapshot.pull_requests {
        let written = upsert_pull_request_tx(&mut *conn, tenant, repository_id, fact).await?;
        counts.absorb("pull_requests", &written);
    }
    for fact in &snapshot.check_runs {
        let written = upsert_check_run_tx(&mut *conn, tenant, repository_id, fact).await?;
        counts.absorb("check_runs", &written);
    }
    for fact in &snapshot.merges {
        let written = upsert_merge_tx(&mut *conn, tenant, repository_id, fact).await?;
        counts.absorb("merges", &written);
    }
    Ok(counts)
}

/// Whether the repository carries any synced fact at all. A repository that has never been
/// synced keeps the pre-channel behaviour; once facts exist, a contradicting claim is refused.
pub async fn repository_has_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM github_issue_fact
                         WHERE tenant_id = $1 AND repository_id = $2)
             OR EXISTS (SELECT 1 FROM github_branch_fact
                         WHERE tenant_id = $1 AND repository_id = $2)
             OR EXISTS (SELECT 1 FROM github_pull_request_fact
                         WHERE tenant_id = $1 AND repository_id = $2)
             OR EXISTS (SELECT 1 FROM github_check_run_fact
                         WHERE tenant_id = $1 AND repository_id = $2)
             OR EXISTS (SELECT 1 FROM github_merge_fact
                         WHERE tenant_id = $1 AND repository_id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_one(&mut *conn)
    .await
}

/// Every synced issue of a repository, ordered by number.
pub async fn list_issues_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Vec<GithubIssueFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, number, title, state, html_url
           FROM github_issue_fact
          WHERE tenant_id = $1 AND repository_id = $2
          ORDER BY number, id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_all(&mut *conn)
    .await
}

/// One synced issue by its number.
pub async fn issue_by_number_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    number: i64,
) -> Result<Option<GithubIssueFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, number, title, state, html_url
           FROM github_issue_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND number = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(number)
    .fetch_optional(&mut *conn)
    .await
}

/// Every synced branch of a repository, ordered by name.
pub async fn list_branches_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Vec<GithubBranchFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT name, head_sha
           FROM github_branch_fact
          WHERE tenant_id = $1 AND repository_id = $2
          ORDER BY name, id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every synced pull request of a repository, ordered by number.
pub async fn list_pull_requests_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Vec<GithubPullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, number, title, body, state, head_ref, head_sha, base_ref, merged, \
                merged_at, merge_commit_sha, html_url
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND repository_id = $2
          ORDER BY number, id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_all(&mut *conn)
    .await
}

/// One synced pull request by its number.
pub async fn pull_request_by_number_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    number: i64,
) -> Result<Option<GithubPullRequestFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, number, title, body, state, head_ref, head_sha, base_ref, merged, \
                merged_at, merge_commit_sha, html_url
           FROM github_pull_request_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND number = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(number)
    .fetch_optional(&mut *conn)
    .await
}

/// Every synced check run of a repository, ordered by commit SHA then name.
pub async fn list_check_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Vec<GithubCheckRunFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, head_sha, name, status, conclusion, pull_number
           FROM github_check_run_fact
          WHERE tenant_id = $1 AND repository_id = $2
          ORDER BY head_sha, name, github_id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every synced check run on one commit SHA.
pub async fn check_runs_for_sha_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    head_sha: &str,
) -> Result<Vec<GithubCheckRunFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT github_id, head_sha, name, status, conclusion, pull_number
           FROM github_check_run_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND head_sha = $3
          ORDER BY name, github_id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(head_sha)
    .fetch_all(&mut *conn)
    .await
}

/// Every synced merge of a repository, ordered by merge time then pull number.
pub async fn list_merges_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Vec<GithubMergeFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT pull_number, merge_sha, head_sha, base_ref, merged_at
           FROM github_merge_fact
          WHERE tenant_id = $1 AND repository_id = $2
          ORDER BY merged_at, pull_number, id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_all(&mut *conn)
    .await
}

/// One synced merge by its merge commit SHA.
pub async fn merge_by_sha_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    merge_sha: &str,
) -> Result<Option<GithubMergeFact>, sqlx::Error> {
    sqlx::query_as(
        "SELECT pull_number, merge_sha, head_sha, base_ref, merged_at
           FROM github_merge_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND merge_sha = $3",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(merge_sha)
    .fetch_optional(&mut *conn)
    .await
}

/// Whether the content of merge `merge_sha` had reached `branch` by `by`.
///
/// It did when the merge itself went into `branch`, or when a chain of later pull requests, each
/// merged from the branch the one before went into, ends there. Only synced facts are read: a link
/// without a stored merge breaks the chain.
pub async fn merge_reached_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    merge_sha: &str,
    branch: &str,
    by: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "WITH RECURSIVE reached (ref, at) AS (
             SELECT m.base_ref, m.merged_at
               FROM github_merge_fact m
              WHERE m.tenant_id = $1 AND m.repository_id = $2 AND m.merge_sha = $3
                AND m.merged_at <= $5
             UNION
             SELECT up.base_ref, up.merged_at
               FROM reached
               JOIN github_pull_request_fact pull
                 ON pull.tenant_id = $1 AND pull.repository_id = $2
                AND pull.head_ref = reached.ref
               JOIN github_merge_fact up
                 ON up.tenant_id = $1 AND up.repository_id = $2
                AND up.pull_number = pull.number
              WHERE reached.ref <> $4 AND up.merged_at >= reached.at AND up.merged_at <= $5
         )
         SELECT EXISTS (SELECT 1 FROM reached WHERE ref = $4)",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(merge_sha)
    .bind(branch)
    .bind(by)
    .fetch_one(&mut *conn)
    .await
}

/// The recorded history of one fact, oldest first.
pub async fn fact_history_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    fact_kind: &str,
    fact_key: &str,
) -> Result<Vec<FactHistoryRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT fact_kind, fact_key, previous, current, recorded_at
           FROM github_fact_history
          WHERE tenant_id = $1 AND repository_id = $2 AND fact_kind = $3 AND fact_key = $4
          ORDER BY recorded_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .bind(fact_kind)
    .bind(fact_key)
    .fetch_all(&mut *conn)
    .await
}
