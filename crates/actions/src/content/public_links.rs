#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — `content.public_link_check`, the deterministic public-link and
//! repository-licence gate (R8 public-link half).
//!
//! Repository chips and links collected from rendered content must resolve to public, non-fork
//! repositories whose licence is allowlisted, and every absolute link must name an allowlisted
//! host. The check runs offline against declared repository metadata and optionally reads GitHub
//! repository metadata through the tenant's sealed `github.token` secret. Findings are stable:
//! `disallowed_host`, `private_repository`, `fork_repository`, `license_not_allowlisted`,
//! `metadata_missing`, `repository_not_found`, `invalid_repository` and `invalid_url`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::integrations::github::RepoRef;
use crate::invoke::{ActionError, HandlerCtx};

use super::common;

/// The checklist version every finding carries.
pub const CHECKLIST_VERSION: &str = "content.public_link_check/1";
/// The default allowlisted public hosts (overridable through input).
pub const DEFAULT_ALLOWLISTED_HOSTS: [&str; 4] = [
    "github.com",
    "www.github.com",
    "nonagentic.ai",
    "www.nonagentic.ai",
];
/// The default allowlisted SPDX licence ids (compared case-insensitively).
pub const DEFAULT_ALLOWLISTED_LICENSES: [&str; 9] = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "MPL-2.0",
    "CC0-1.0",
    "0BSD",
    "Unlicense",
];

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

/// One link or repository chip collected from rendered content.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicLinkItem {
    /// The link kind (`internal`, `external`, `repo`, …), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The visible label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The link URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The link href.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// A repository slug (`owner/name`) a repository chip names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// A repository chip spelling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chip: Option<String>,
}

/// Declared repository metadata for the offline check.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositoryMetadataIn {
    /// The repository slug (`owner/name`); matched when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// Whether the repository is private.
    #[serde(default)]
    pub private: bool,
    /// Whether the repository is a fork.
    #[serde(default)]
    pub fork: bool,
    /// The SPDX licence identifier.
    #[serde(
        default,
        alias = "license_spdx",
        alias = "spdx_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub license: Option<String>,
    /// The repository's default branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
    /// The repository browser URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html_url: Option<String>,
}

/// `content.public_link_check` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicLinkCheckIn {
    /// Links collected from the rendered content.
    #[serde(default)]
    pub links: Vec<PublicLinkItem>,
    /// Repository chips (`owner/name`) collected from the rendered content.
    #[serde(default)]
    pub repository_chips: Vec<String>,
    /// Declared repository metadata for the offline check.
    #[serde(default)]
    pub repository_metadata: Vec<RepositoryMetadataIn>,
    /// Read repository metadata from GitHub through the tenant's `github.token` secret.
    #[serde(default)]
    pub fetch_github_metadata: bool,
    /// The allowlisted SPDX licence ids; omitted uses the default allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowlisted_licenses: Option<Vec<String>>,
    /// The allowlisted public hosts; omitted uses the default allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowlisted_hosts: Option<Vec<String>>,
}

/// One stable finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LinkFinding {
    /// The stable finding code.
    pub code: String,
    /// The rule that fired.
    pub rule: String,
    /// The severity (`error`).
    pub severity: String,
    /// The link, chip or repository the finding is about.
    pub subject: String,
    /// The finding detail.
    pub detail: String,
}

/// `content.public_link_check` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PublicLinkCheckOut {
    /// Whether every link and repository passed.
    pub ok: bool,
    /// The pinned checklist version.
    pub checklist_version: String,
    /// How many links/chips were checked.
    pub checked: usize,
    /// The stable findings, sorted deterministically.
    pub findings: Vec<LinkFinding>,
}

fn finding(subject: &str, code: &str, rule: &str, detail: impl Into<String>) -> LinkFinding {
    LinkFinding {
        code: code.to_owned(),
        rule: rule.to_owned(),
        severity: "error".to_owned(),
        subject: subject.to_owned(),
        detail: detail.into(),
    }
}

fn normalise_licenses(values: Option<&[String]>) -> Vec<String> {
    match values {
        Some(values) => values
            .iter()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
            .collect(),
        None => DEFAULT_ALLOWLISTED_LICENSES
            .iter()
            .map(|value| value.to_ascii_lowercase())
            .collect(),
    }
}

fn normalise_hosts(values: Option<&[String]>) -> Vec<String> {
    match values {
        Some(values) => values
            .iter()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
            .collect(),
        None => DEFAULT_ALLOWLISTED_HOSTS
            .iter()
            .map(|value| value.to_string())
            .collect(),
    }
}

struct LinkSubject {
    subject: String,
    display: String,
    kind: Option<String>,
    repository: Option<String>,
    url: Option<String>,
    internal: bool,
}

fn push_link(links: &mut Vec<LinkSubject>, item: &PublicLinkItem) {
    let repository = item
        .repository
        .as_deref()
        .or(item.chip.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let raw_url = item
        .url
        .as_deref()
        .or(item.href.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let subject = raw_url
        .clone()
        .or_else(|| repository.clone())
        .or_else(|| item.label.clone().map(|label| label.trim().to_owned()))
        .unwrap_or_default();
    let display = item
        .label
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            repository
                .clone()
                .or_else(|| raw_url.clone())
                .unwrap_or_default()
        });
    let internal = raw_url
        .as_deref()
        .is_some_and(|url| url.starts_with('/') && !url.starts_with("//"));
    links.push(LinkSubject {
        subject,
        display,
        kind: item
            .kind
            .as_ref()
            .map(|kind| kind.trim().to_ascii_lowercase()),
        repository,
        url: raw_url,
        internal,
    });
}

fn is_repo_kind(kind: Option<&str>) -> bool {
    matches!(
        kind,
        Some("repo")
            | Some("repos")
            | Some("repository")
            | Some("repositories")
            | Some("public_repo")
            | Some("public_link")
            | Some("chip")
    )
}

/// Offline host-only findings: internal paths pass, absolute links must name an allowlisted host
/// and repository links must resolve to github.com. Used by the delivery lane before a PR opens.
pub fn host_findings(
    links: &[PublicLinkItem],
    allowlisted_hosts: Option<&[String]>,
) -> Vec<LinkFinding> {
    let allowed_hosts = normalise_hosts(allowlisted_hosts);
    let mut subjects: Vec<LinkSubject> = Vec::new();
    for item in links {
        push_link(&mut subjects, item);
    }
    let mut findings = Vec::new();
    for link in subjects {
        let subject = if link.subject.is_empty() {
            link.display.clone()
        } else {
            link.subject.clone()
        };
        if link.internal {
            continue;
        }
        let Some(url) = link.url.as_deref() else {
            if link.repository.is_none() {
                findings.push(finding(
                    &subject,
                    "invalid_url",
                    "public_link.url",
                    "a link needs a url or href",
                ));
            }
            continue;
        };
        if url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
            findings.push(finding(
                &subject,
                "invalid_url",
                "public_link.url",
                "a link must not contain whitespace or control characters",
            ));
            continue;
        }
        let parsed = match reqwest::Url::parse(url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => parsed,
            _ => {
                findings.push(finding(
                    &subject,
                    "invalid_url",
                    "public_link.url",
                    "a link must be an http(s) URL or a site-relative path",
                ));
                continue;
            }
        };
        let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
        if host.is_empty() || !allowed_hosts.iter().any(|allowed| allowed == &host) {
            findings.push(finding(
                &subject,
                "disallowed_host",
                "public_link.host",
                format!("link resolves to disallowed host {host:?}"),
            ));
            continue;
        }
        if link.repository.is_none() && is_repo_kind(link.kind.as_deref()) && host != "github.com" {
            findings.push(finding(
                &subject,
                "disallowed_host",
                "public_link.host",
                "a repository link must resolve to github.com",
            ));
        }
    }
    findings
}

/// Check the rendered content's links and repository chips against the public-link policy.
#[crate::action(
    name = "content.public_link_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_public_link_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PublicLinkCheckIn,
) -> Result<PublicLinkCheckOut, ActionError> {
    let action = "content.public_link_check";
    let allowed_hosts = normalise_hosts(input.allowlisted_hosts.as_deref());
    let allowed_licenses = normalise_licenses(input.allowlisted_licenses.as_deref());

    let mut links: Vec<LinkSubject> = Vec::new();
    for item in &input.links {
        push_link(&mut links, item);
    }
    for chip in &input.repository_chips {
        let trimmed = chip.trim().to_owned();
        if trimmed.is_empty() {
            return Err(invalid(
                "repository_chips",
                "required",
                "a chip must not be empty",
            ));
        }
        links.push(LinkSubject {
            subject: trimmed.clone(),
            display: trimmed.clone(),
            kind: Some("repo".to_owned()),
            repository: Some(trimmed),
            url: None,
            internal: false,
        });
    }

    // Resolve repository metadata: declared entries first; GitHub metadata when requested.
    let mut metadata: BTreeMap<String, RepositoryMetadataIn> = BTreeMap::new();
    for entry in &input.repository_metadata {
        let Some(slug) = entry
            .repository
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        else {
            continue;
        };
        metadata.insert(slug.to_ascii_lowercase(), entry.clone());
    }
    let mut to_fetch: Vec<String> = Vec::new();
    for link in &links {
        let repository = link.repository.clone().or_else(|| {
            let url = link.url.as_deref()?;
            let parsed = reqwest::Url::parse(url).ok()?;
            let host = parsed.host_str()?.to_ascii_lowercase();
            if host != "github.com" && host != "www.github.com" {
                return None;
            }
            let segments: Vec<&str> = parsed
                .path_segments()?
                .filter(|segment| !segment.is_empty())
                .collect();
            if segments.len() >= 2 {
                Some(format!("{}/{}", segments[0], segments[1]))
            } else {
                None
            }
        });
        let Some(repository) = repository else {
            continue;
        };
        let key = repository.to_ascii_lowercase();
        if metadata.contains_key(&key) || to_fetch.contains(&key) {
            continue;
        }
        to_fetch.push(key);
    }
    let mut github: Option<crate::integrations::github::GitHub> = None;
    for slug in &to_fetch {
        if input.fetch_github_metadata {
            if github.is_none() {
                github = Some(
                    common::tenant_github_read_tx(
                        &mut *tx,
                        ctx.tenant,
                        &ctx.sources.github_api_base,
                        action,
                    )
                    .await?,
                );
            }
            let client = github.as_ref().expect("just built");
            if let Some(repo) = RepoRef::parse_slug(slug) {
                match client.repository_metadata(&repo).await {
                    Ok(remote) => {
                        metadata.insert(
                            slug.clone(),
                            RepositoryMetadataIn {
                                repository: Some(slug.clone()),
                                private: remote.private,
                                fork: remote.fork,
                                license: remote.license,
                                default_branch: Some(remote.default_branch),
                                html_url: Some(remote.html_url),
                            },
                        );
                    }
                    Err(crate::integrations::github::GitHubError::NotFound { .. }) => {
                        metadata.insert(
                            slug.clone(),
                            RepositoryMetadataIn {
                                repository: Some(slug.clone()),
                                private: true,
                                fork: false,
                                license: None,
                                default_branch: None,
                                html_url: None,
                            },
                        );
                    }
                    Err(error) => return Err(crate::blog::github_failure(action, error)),
                }
            }
        }
    }

    let mut findings: Vec<LinkFinding> = Vec::new();
    let checked = links.len();
    for link in &links {
        let subject = if link.subject.is_empty() {
            link.display.as_str()
        } else {
            link.subject.as_str()
        };
        if link.internal {
            // Site-relative internal links are always public-safe.
            continue;
        }
        let mut repository = link
            .repository
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if let Some(url) = link.url.as_deref() {
            if url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
                findings.push(finding(
                    subject,
                    "invalid_url",
                    "public_link.url",
                    "a link must not contain whitespace or control characters",
                ));
                continue;
            }
            let parsed = match reqwest::Url::parse(url) {
                Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => parsed,
                _ => {
                    findings.push(finding(
                        subject,
                        "invalid_url",
                        "public_link.url",
                        "a link must be an http(s) URL or a site-relative path",
                    ));
                    continue;
                }
            };
            let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
            if host.is_empty() || !allowed_hosts.iter().any(|allowed| allowed == &host) {
                findings.push(finding(
                    subject,
                    "disallowed_host",
                    "public_link.host",
                    format!("link resolves to disallowed host {host:?}"),
                ));
                continue;
            }
            if repository.is_none() && is_repo_kind(link.kind.as_deref()) && host != "github.com" {
                findings.push(finding(
                    subject,
                    "disallowed_host",
                    "public_link.host",
                    "a repository link must resolve to github.com",
                ));
                continue;
            }
            if repository.is_none() && (host == "github.com" || host == "www.github.com") {
                let segments: Vec<&str> = parsed
                    .path_segments()
                    .map(|segments| {
                        segments
                            .filter(|segment| !segment.is_empty())
                            .collect::<Vec<&str>>()
                    })
                    .unwrap_or_default();
                if segments.len() >= 2 {
                    repository = Some(format!("{}/{}", segments[0], segments[1]));
                }
            }
        } else if repository.is_none() {
            findings.push(finding(
                subject,
                "invalid_url",
                "public_link.url",
                "a link needs a url or href",
            ));
            continue;
        }
        let Some(slug_raw) = repository else {
            // An external non-repository link on an allowlisted host passes.
            continue;
        };
        let Some(repo) = RepoRef::parse_slug(&slug_raw) else {
            findings.push(finding(
                subject,
                "invalid_repository",
                "public_link.repository",
                format!("repository {slug_raw:?} is not an owner/name slug"),
            ));
            continue;
        };
        let slug = repo.slug();
        let key = slug.to_ascii_lowercase();
        let Some(entry) = metadata.get(&key) else {
            findings.push(finding(
                subject,
                "metadata_missing",
                "public_link.metadata",
                format!("no metadata is available for {slug}; provide it offline or enable GitHub metadata"),
            ));
            continue;
        };
        if entry.private {
            findings.push(finding(
                subject,
                "private_repository",
                "public_link.private",
                format!("repository {slug} is private"),
            ));
        }
        if entry.fork {
            findings.push(finding(
                subject,
                "fork_repository",
                "public_link.fork",
                format!("repository {slug} is a fork"),
            ));
        }
        let licence = entry
            .license
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("");
        if licence.is_empty()
            || !allowed_licenses
                .iter()
                .any(|allowed| allowed == &licence.to_ascii_lowercase())
        {
            findings.push(finding(
                subject,
                "license_not_allowlisted",
                "public_link.license",
                if licence.is_empty() {
                    format!("repository {slug} carries no declared licence")
                } else {
                    format!("repository {slug} licence {licence:?} is not allowlisted")
                },
            ));
        }
    }
    findings.sort_by(|left, right| {
        (
            left.subject.as_str(),
            left.code.as_str(),
            left.rule.as_str(),
        )
            .cmp(&(
                right.subject.as_str(),
                right.code.as_str(),
                right.rule.as_str(),
            ))
    });
    Ok(PublicLinkCheckOut {
        ok: findings.is_empty(),
        checklist_version: CHECKLIST_VERSION.to_owned(),
        checked,
        findings,
    })
}
