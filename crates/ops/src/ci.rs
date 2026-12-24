#![forbid(unsafe_code)]
//! `ops.git_ci_status` — GitHub Actions runs for one tenant-bound repository (`#170` P2, conveyor#3180).
//!
//! The repository and its credential come from the caller tenant's repository binding (a
//! `repository` row with a sealed `secret` alias); there is no platform-wide default repository
//! and no platform token. The action layer resolves the binding from Postgres and builds a
//! [`CiConfig`]; this module only performs the bound read.

use serde_json::Value;

use crate::OpsError;

/// GitHub's public API.
pub const DEFAULT_API_URL: &str = "https://api.github.com";

/// The largest page the action will ask for.
pub const MAX_LIMIT: u32 = 100;

/// How much of an error body is kept.
const BODY_CAP: usize = 2_000;

/// Everything a CI read needs — all of it from the tenant's repository binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiConfig {
    /// The API base URL (`CONVEYOR_GITHUB_API_BASE`, default GitHub).
    pub api_url: String,
    /// The bearer opened from the repository's sealed credential.
    pub token: String,
    /// The bound repository, as `owner/name`.
    pub repo: String,
    /// The sealed credential alias (`secret.name`) that supplied `token`.
    pub credential_alias: String,
}

impl CiConfig {
    /// Build from the tenant's resolved repository binding.
    pub fn new(
        api_url: impl Into<String>,
        token: impl Into<String>,
        repo: impl Into<String>,
        credential_alias: impl Into<String>,
    ) -> Self {
        Self {
            api_url: api_url.into(),
            token: token.into(),
            repo: repo.into(),
            credential_alias: credential_alias.into(),
        }
    }
}

/// One repository's recent workflow runs.
#[derive(Debug)]
pub struct CiRuns {
    /// The repository read, as `owner/name`.
    pub repo: String,
    /// The sealed credential alias used for the read.
    pub credential_alias: String,
    /// The branch filter, when one was given.
    pub branch: Option<String>,
    /// The run objects, exactly as the API returned them.
    pub runs: Vec<Value>,
}

/// List recent workflow runs for the bound repository, newest first.
pub async fn runs(config: &CiConfig, branch: Option<&str>, limit: u32) -> Result<CiRuns, OpsError> {
    let repo = config.repo.trim().to_owned();
    if repo.is_empty() {
        return Err(OpsError::Unconfigured);
    }
    let limit = limit.clamp(1, MAX_LIMIT);
    let mut url = reqwest::Url::parse(&format!(
        "{}/repos/{repo}/actions/runs",
        config.api_url.trim_end_matches('/')
    ))
    .map_err(|error| OpsError::Config(format!("{repo:?}: {error}")))?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("per_page", &limit.to_string());
        if let Some(branch) = branch.filter(|branch| !branch.trim().is_empty()) {
            pairs.append_pair("branch", branch);
        }
    }

    let http = reqwest::Client::builder()
        .timeout(crate::DEFAULT_TIMEOUT)
        .user_agent("conveyor-ops/1")
        .build()
        .map_err(|error| OpsError::Config(error.to_string()))?;
    let response = http
        .get(url)
        .bearer_auth(&config.token)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|error| OpsError::Transport(error.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| OpsError::Transport(error.to_string()))?;
    if !status.is_success() {
        return Err(OpsError::Api {
            status: status.as_u16(),
            body: if body.len() <= BODY_CAP {
                body
            } else {
                body[..BODY_CAP].to_owned()
            },
        });
    }
    let document: Value = serde_json::from_str(&body)
        .map_err(|error| OpsError::Transport(format!("GitHub answered non-JSON: {error}")))?;
    let runs = document
        .get("workflow_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(CiRuns {
        repo,
        credential_alias: config.credential_alias.clone(),
        branch: branch.map(str::to_owned),
        runs,
    })
}
