//! The blog content contract and dossier builtins.
//!
//! B09 (#1721): `blog.manifest_parse`, `blog.vocabulary_load` and `blog.contract_check` are
//! read-only: they touch no row, no file and no clock. The article bytes and the pinned
//! vocabulary (read at B01's `content_ref` by the caller, never vendored here) arrive in the
//! input; the pure engine in `conveyor-blog` returns the findings and the `contract-evidence.json`
//! document. The `blog-contract` gate and procedure call `blog.contract_check`; they are wired
//! where the programme needs them, not here.
//!
//! B04 (#1716): `blog.dossier_merge`, `blog.dossier_validate`, `blog.dossier_slice` and
//! `blog.dossier_export` are the four read-only dossier builtins (`effect = "read"`). Their
//! evidence documents are **documents** — the pilot has no `blog_*` tables. A reference is either
//! an `inline_toml` body or a `document_id` read through the documents store. The pure
//! `conveyor-blog` engine does the work; B01 persists the returned TOML as a document and
//! replaces the content-addressed `document_id` with the store-assigned one.

//! B07 (#1719): `blog.og_render`, `blog.publish`, `blog.pr_status` and `blog.verify_retrieval`
//! turn a reviewed article into exactly one adoptable pull request (which conveyor never merges)
//! and prove the merged page retrievable by a second run pinned to the merge SHA. The publish run
//! ends at the PR; verification is a separate run.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use chrono::NaiveDate;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use conveyor_blog::export::{ExportClaim, ExportRows, export};
use conveyor_blog::merge::merge;
use conveyor_blog::model::{
    Artefact, ConveyorClaim, Dossier, Meta, OpenQuestion, Source, SourceClaim,
};
use conveyor_blog::slice::{derived_claim_ids, slice, with_marker_claims};
use conveyor_blog::validate::{ArticleCitations, ValidateInput, validate};
use conveyor_store::blog_evidence::{
    self, BlogEvidenceError, DossierIdentity, NewArtefact, NewClaim, NewOpenQuestion, NewReview,
};
use conveyor_store::document::{DocumentRecord, NewDocument, create_document_tx, get_document_tx};

use crate::spec::HandlerOutput;

// B07 (#1719): publish and retrieval verification. Each submodule is one action; the pure card
// composition and the Git Data plan live beside the handler that runs them.
pub mod og;
pub mod pr_status;
pub mod publish;
pub mod render;
pub mod verify;
pub mod verify_start;

/// Map a GitHub transport failure onto the action's status surface.
///
/// A missing token is the deployment's `503`; a rejected token, a refusal or a malformed answer is
/// a `502` — the upstream is at fault, not the caller; only `NotFound` is a `404` the caller can
/// act on. The token never appears in the detail.
pub(crate) fn github_failure(
    action: &'static str,
    error: crate::integrations::github::GitHubError,
) -> ActionError {
    use crate::integrations::github::GitHubError;
    match error {
        GitHubError::Unavailable => ActionError::new(
            503,
            "github_unconfigured",
            format!("{action}: the GitHub transport is not configured"),
        ),
        GitHubError::Unauthorized => ActionError::new(
            502,
            "github_unauthorized",
            format!("{action}: GitHub rejected the deployment's token"),
        ),
        GitHubError::NotFound { what } => ActionError::new(
            404,
            "github_not_found",
            format!("{action}: GitHub has no such {what}"),
        ),
        GitHubError::Credential(detail) => {
            ActionError::new(422, "publish_not_configured", format!("{action}: {detail}"))
        }
        error @ GitHubError::Forbidden { .. }
        | error @ GitHubError::Validation { .. }
        | error @ GitHubError::Transport(_)
        | error @ GitHubError::Protocol(_) => {
            tracing::error!(%error, action, "GitHub call failed");
            ActionError::new(
                502,
                "github_failed",
                format!("{action}: the GitHub call failed: {error}"),
            )
        }
    }
}

/// Build the GitHub client for a repository read.
///
/// A repository with a sealed credential uses it (a raw PAT or the JSON App credential) and
/// validates `repository.installation_ref` against it. A repository without one keeps the
/// deployment's `GITHUB_READ_TOKEN`, in either shape. The token never appears in the error detail.
pub(crate) async fn repository_read_client(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    repository: &conveyor_store::repository::RepositoryRecord,
    action: &'static str,
) -> Result<crate::integrations::github::GitHub, ActionError> {
    repository_client(tx, ctx.tenant, &ctx.sources, repository, action).await
}

/// [`repository_read_client`] for a caller that is not an action handler (a run executor).
pub(crate) async fn repository_client(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    sources: &crate::sources::IntegrationSources,
    repository: &conveyor_store::repository::RepositoryRecord,
    action: &'static str,
) -> Result<crate::integrations::github::GitHub, ActionError> {
    use crate::integrations::github::GitHub;
    if let Some(secret_id) = repository.credential_secret_id {
        let bytes = conveyor_store::secret::open_tx(&mut *tx, tenant, secret_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "open the repository credential");
                ActionError::new(
                    503,
                    "publish_credential_unavailable",
                    "the repository credential cannot be opened",
                )
            })?;
        let credential = String::from_utf8(bytes).map_err(|_| {
            ActionError::new(
                422,
                "publish_not_configured",
                "the repository credential is not UTF-8",
            )
        })?;
        return GitHub::with_credential(
            credential.trim(),
            &sources.github_api_base,
            repository.installation_ref.as_deref(),
        )
        .map_err(|error| github_failure(action, error));
    }
    let token = sources
        .github_read_token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| {
            ActionError::new(
                503,
                "github_unconfigured",
                "GITHUB_READ_TOKEN is not configured for this deployment",
            )
        })?;
    GitHub::with_credential(token, &sources.github_api_base, None)
        .map_err(|error| github_failure(action, error))
}

/// `blog.manifest_parse`: one article's `<!--build … -->` manifest.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ManifestParseIn {
    /// The article slug the findings name.
    pub slug: String,
    /// The article source: the manifest block plus the body.
    pub source: String,
}

/// Parse the manifest and apply the manifest key-set rules.
#[crate::action(
    name = "blog.manifest_parse",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_manifest_parse(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ManifestParseIn,
) -> Result<conveyor_blog::ManifestParseReport, ActionError> {
    Ok(conveyor_blog::manifest_parse(&input.slug, &input.source))
}

/// Load the pinned vocabulary from the `content_ref` files and record their digests.
#[crate::action(
    name = "blog.vocabulary_load",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_vocabulary_load(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_blog::VocabularyInput,
) -> Result<conveyor_blog::Vocabulary, ActionError> {
    conveyor_blog::load_vocabulary(&input).map_err(vocabulary_error)
}

/// One article in a contract-check request.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractArticleIn {
    /// The article slug (`/blog/<slug>`).
    pub slug: String,
    /// The article source bytes.
    pub source: String,
    /// The committed OG card's PNG bytes, standard base64, when the article declares `og-slug`.
    #[serde(default)]
    pub og_card_png_base64: Option<String>,
    /// The stored PNG document (as `blog.og_render` returns it), used when the bytes are not
    /// supplied inline. Exactly one of this and `og_card_png_base64` may be given.
    #[serde(default)]
    pub og_card_document_id: Option<Uuid>,
    /// The dossier the article's manifest names, when its bytes are supplied. Canonicalised
    /// through the merged dossier rows before the pure checker sees it only when the pure
    /// checker will use the dossier (not an early return, valid `research:` path, and
    /// `dossier_present` is `true`); otherwise the bytes pass through untouched. The ledger runs
    /// only when the manifest names a valid `research:` path, `dossier_present` is `true` and
    /// this is `Some`; absent with `dossier_present == false` emits `research.missing` alone,
    /// and present without bytes emits `research.dossier` (never a silent pass).
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// Whether the dossier the manifest names exists on disk. See [`Self::dossier_toml`] for the
    /// closed three-way semantics: absent → `research.missing` and no ledger; present without
    /// bytes → `research.dossier`; present with bytes → the ledger.
    #[serde(default)]
    pub dossier_present: bool,
    /// The `docs/blog/sources.toml` registry, for the dossier ledger's source resolution. When
    /// `None`, the ledger falls back to the pinned vocabulary's source registry.
    #[serde(default)]
    pub sources_toml: Option<String>,
}

/// `blog.contract_check`: the pinned vocabulary plus one or more articles.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractCheckIn {
    /// The vocabulary loaded at `content_ref` by `blog.vocabulary_load`.
    pub vocabulary: conveyor_blog::Vocabulary,
    /// The articles to check. One article is a one-element list; the corpus is the migration run.
    pub articles: Vec<ContractArticleIn>,
    /// When `true`, any **error** finding refuses the call with `422 contract_failed` instead of
    /// returning the report; warnings do not block (the same rule `blog.review_recheck`'s
    /// `CheckReport.ok` applies). The process publish chain sets this so a bad article stops
    /// before transport.
    #[serde(default)]
    pub require_clean: bool,
}

/// Run the contract check over the supplied articles and return the corpus evidence.
#[crate::action(
    name = "blog.contract_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_contract_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractCheckIn,
) -> Result<conveyor_blog::CorpusReport, ActionError> {
    let mut cards: Vec<Option<Vec<u8>>> = Vec::with_capacity(input.articles.len());
    for article in &input.articles {
        let card = match (&article.og_card_png_base64, article.og_card_document_id) {
            (Some(encoded), None) => Some(
                base64::engine::general_purpose::STANDARD
                    .decode(encoded.as_bytes())
                    .map_err(|error| {
                        ActionError::invalid_input(vec![FieldError {
                            field: "articles".to_string(),
                            code: "invalid_base64".to_string(),
                            detail: format!(
                                "og_card_png_base64 is not valid base64 for '{}': {error}",
                                article.slug
                            ),
                        }])
                    })?,
            ),
            (None, Some(id)) => {
                let loaded = crate::documents::actions::fetch_bytes(
                    &mut *tx,
                    ctx.tenant,
                    id,
                    "blog.contract_check",
                )
                .await
                .map_err(|error| {
                    if error.status == 404 {
                        ActionError::new(
                            422,
                            "og_card_document_missing",
                            format!(
                                "article '{}' names OG card document {id}, which is not readable",
                                article.slug
                            ),
                        )
                    } else {
                        error
                    }
                })?;
                Some(loaded.bytes)
            }
            (Some(_), Some(_)) => {
                return Err(ActionError::new(
                    422,
                    "og_card_source_conflict",
                    format!(
                        "article '{}' supplies both og_card_png_base64 and og_card_document_id",
                        article.slug
                    ),
                ));
            }
            (None, None) => None,
        };
        cards.push(card);
    }

    // The dossier bytes the caller holds identify the merged dossier; the rows are the ledger.
    // Re-render each row-derived dossier to its canonical TOML so `check_article` sees exactly
    // the evidence the ledger asserts, never the raw input bytes as a second authority (the same
    // canonicalisation `blog.check` performs). Only canonicalise when the pure checker will
    // actually use the dossier: an early-return article (generated page, `fixture-` slug), an
    // absent/invalid `research:` path or `dossier_present == false` ignores the bytes, so they
    // pass through untouched and the pure checker emits its documented finding instead of a
    // canonicalisation refusal.
    let mut dossiers: Vec<Option<String>> = Vec::with_capacity(input.articles.len());
    for article in &input.articles {
        let dossier = match article.dossier_toml.as_deref() {
            Some(toml)
                if conveyor_blog::dossier_ledger_path(
                    &article.slug,
                    &article.source,
                    article.dossier_present,
                )
                .is_some() =>
            {
                let reference = DossierRef {
                    toml: Some(toml.to_owned()),
                    document_id: None,
                };
                let dossier = read_merged_dossier(&mut *tx, &ctx, &reference).await?;
                Some(
                    dossier
                        .to_toml()
                        .map_err(|error| bad("dossier_render_failed", error.to_string()))?,
                )
            }
            other => other.map(str::to_owned),
        };
        dossiers.push(dossier);
    }

    let articles: Vec<conveyor_blog::ArticleInput<'_>> = input
        .articles
        .iter()
        .zip(cards.iter())
        .zip(dossiers.iter())
        .map(|((article, card), dossier)| conveyor_blog::ArticleInput {
            slug: article.slug.as_str(),
            source: article.source.as_str(),
            og_card_png: card.as_deref(),
            dossier_toml: dossier.as_deref(),
            dossier_present: article.dossier_present,
            sources_toml: article.sources_toml.as_deref(),
        })
        .collect();

    let report = conveyor_blog::check_corpus(&articles, &input.vocabulary);
    // Aligned with `blog.review_recheck`'s `CheckReport.ok`: errors block, warnings do not.
    let has_error = report.articles.iter().any(|article| {
        article
            .findings
            .iter()
            .any(|finding| finding.level == conveyor_blog::Severity::Error)
    });
    if input.require_clean && has_error {
        let mut detail = String::from("the article failed the contract check:");
        for article in &report.articles {
            for finding in &article.findings {
                if finding.level != conveyor_blog::Severity::Error {
                    continue;
                }
                use std::fmt::Write as _;
                let _ = write!(
                    detail,
                    " {}: {} ({})",
                    article.slug, finding.rule, finding.message
                );
            }
        }
        let mut error = ActionError::new(422, "contract_failed", detail.clone());
        error.errors.push(FieldError {
            field: "articles".to_owned(),
            code: "contract_failed".to_owned(),
            detail,
        });
        return Err(error);
    }
    Ok(report)
}

fn vocabulary_error(error: conveyor_blog::LoadError) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: error.field().to_string(),
        code: "invalid_vocabulary".to_string(),
        detail: error.to_string(),
    }])
}

/// A dossier given either as an existing document or as inline TOML.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierRef {
    /// An existing document whose body is the dossier TOML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// Inline dossier TOML, for a caller with no document yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toml: Option<String>,
}

fn bad(code: &'static str, message: String) -> ActionError {
    ActionError::new(422, code, message)
}

/// Parse a value arriving at a post-agent action as either the typed JSON object or the model text
/// an `agent.run` node returns.
///
/// A production authoring or review definition passes `{{nodes.<agent>.output.output}}`, which is
/// `AgentRunOut.output` — the model's final text, i.e. a JSON **string**, not the object it decodes
/// to. A hand-fed caller (the B05/B06 tests, or an earlier action's object output) passes the
/// object directly. Both are accepted: model text goes through the shared strict extractor
/// (`conveyor_blog::model_output::extract_json_object`: pure JSON, fenced `json`/unlabelled blocks,
/// or prose around one object with incidental citations ignored), anything else with
/// `serde_json::from_value`. A typed unit variant such as `Attempt::Passed` serialises as a JSON
/// scalar (`"Passed"`), so pure JSON that deserialises to `T` stays accepted; prose never does. A
/// value that fits neither is a typed `invalid_input` naming `field`, so the typed check is
/// enforced in the handler rather than relaxed.
pub(crate) fn parse_object_or_text<T>(value: &Value, field: &str) -> Result<T, ActionError>
where
    T: serde::de::DeserializeOwned,
{
    let parsed: Result<T, String> = match value {
        Value::String(text) => match conveyor_blog::model_output::extract_json_object(text) {
            Ok(value) => serde_json::from_value(value).map_err(|error| error.to_string()),
            Err(extract_error) => match conveyor_blog::model_output::parse_pure_json::<T>(text) {
                Some(typed) => Ok(typed),
                None => Err(extract_error.to_string()),
            },
        },
        other => serde_json::from_value(other.clone()).map_err(|error| error.to_string()),
    };
    parsed.map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: field.to_owned(),
            code: "invalid_input".to_owned(),
            detail: format!(
                "{field} is neither a typed object nor JSON text that parses as one: {error}"
            ),
        }])
    })
}

/// The dossier bytes a [`DossierRef`] names: the inline TOML, or the stored document's text body.
///
/// Kept separate from the row-backed readers because they need the exact bytes to derive the
/// content-addressed identity before they read the ledger.
async fn read_dossier_text(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    reference: &DossierRef,
) -> Result<String, ActionError> {
    match (&reference.toml, reference.document_id) {
        (Some(text), _) => Ok(text.clone()),
        (None, Some(id)) => {
            let document = get_document_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the dossier document");
                    ActionError::internal()
                })?
                .ok_or_else(|| ActionError::resource_not_found("document"))?;
            document.body.ok_or_else(|| {
                bad(
                    "dossier_not_text",
                    format!("document {id} carries no text body, so it is not a dossier"),
                )
            })
        }
        (None, None) => Err(bad(
            "dossier_missing",
            "pass document_id or inline toml".to_owned(),
        )),
    }
}

/// Read a dossier from the typed evidence rows, deriving its identity from the bytes the caller
/// holds and refusing `dossier_not_merged` when no rows exist.
///
/// The rows are the authority for the dossier's evidence (claims, artefacts, open questions); the
/// input bytes are used only to derive the shared content-addressed id and, hash-verified against
/// the rows' recorded sha256, to carry the presentation fields the row schema does not store
/// (article `meta`, source kind/capture, and per-claim kind/sections/url). There is no fallback
/// to the document: the bytes identify, the rows assert.
async fn read_merged_dossier(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    reference: &DossierRef,
) -> Result<Dossier, ActionError> {
    let text = read_dossier_text(&mut *tx, ctx, reference).await?;
    let (id, sha256) = dossier_identity(ctx.tenant, &text);
    let rows = blog_evidence::read_dossier_tx(&mut *tx, ctx.tenant, &id.to_string())
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the dossier evidence rows");
            ActionError::internal()
        })?;
    if rows.claims.is_empty() {
        return Err(bad(
            "dossier_not_merged",
            format!("dossier {id} has no evidence rows; run blog.dossier_merge first"),
        ));
    }
    // The bytes identify the dossier; the rows assert it. A stored sha that disagrees with the
    // bytes the caller holds is a typed refusal, never a silent second authority.
    let stored_sha = rows.claims[0].dossier_sha256.as_str();
    if stored_sha != sha256 {
        return Err(bad(
            "dossier_sha_mismatch",
            format!(
                "the input bytes hash to {sha256}, but the merged rows for {id} record {stored_sha}"
            ),
        ));
    }
    let document = Dossier::parse_toml(&text)
        .map_err(|error| bad("dossier_invalid_toml", error.to_string()))?;
    let meta = document.meta.clone();
    let dossier = dossier_from_rows(meta, &rows, &document);
    enrich_capture_metadata(&mut *tx, ctx, dossier).await
}

/// Attach each source capture document's own status/date metadata (`Status: design, 2026-12-02`)
/// to the dossier artefacts that rest on it.
///
/// The stored capture document the source names is the authority; a missing or body-less capture
/// is skipped rather than refused so older dossiers still read. A source whose metadata is
/// already recorded in the artefact note is idempotently rewritten to the same canonical note.
async fn enrich_capture_metadata(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    mut dossier: Dossier,
) -> Result<Dossier, ActionError> {
    let mut metadata_by_source: BTreeMap<String, conveyor_blog::CaptureMetadata> = BTreeMap::new();
    let mut seen_documents: BTreeMap<String, conveyor_blog::CaptureMetadata> = BTreeMap::new();
    for source in &dossier.source {
        let Some(document_id) = source
            .document_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            continue;
        };
        if let Some(metadata) = seen_documents.get(document_id) {
            if !metadata.is_empty() {
                metadata_by_source.insert(source.id.clone(), metadata.clone());
            }
            continue;
        }
        let Ok(id) = Uuid::parse_str(document_id) else {
            continue;
        };
        let document = get_document_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read a source capture document for status metadata");
                ActionError::internal()
            })?;
        let metadata = document
            .as_ref()
            .and_then(|document| document.body.as_deref())
            .map(conveyor_blog::parse_capture_metadata)
            .unwrap_or_default();
        if !metadata.is_empty() {
            metadata_by_source.insert(source.id.clone(), metadata.clone());
        }
        seen_documents.insert(document_id.to_owned(), metadata);
    }
    conveyor_blog::apply_to_dossier(&mut dossier, &metadata_by_source);
    Ok(dossier)
}

/// Read the repository document a `repo_path` artefact names and attach its own status/date
/// metadata (`Status: design, 2026-12-02`, front matter or a dated heading) to the artefact note.
///
/// The observation `date` on the artefact is left untouched. A missing GitHub client, a read
/// failure or a file with no metadata is skipped rather than refused, so older dossiers and
/// tests without a repository transport still merge.
async fn enrich_repo_path_metadata(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    mut dossier: Dossier,
) -> Result<Dossier, ActionError> {
    let Some(github) = crate::blog_commission::github_client(&mut *tx, ctx).await else {
        return Ok(dossier);
    };
    let mut cache: BTreeMap<String, conveyor_blog::CaptureMetadata> = BTreeMap::new();
    for artefact in &mut dossier.artefact {
        if artefact.kind.as_deref() != Some("repo_path") {
            continue;
        }
        let Some((repo, path, pin)) = repo_document_target(&artefact.reference) else {
            continue;
        };
        let key = format!(
            "{}/{} /{path} @{}",
            repo.owner,
            repo.name,
            pin.as_deref().unwrap_or("")
        );
        let metadata = if let Some(metadata) = cache.get(&key) {
            metadata.clone()
        } else {
            let metadata = match github.file_at(&repo, &path, pin.as_deref()).await {
                Ok(file) => {
                    conveyor_blog::parse_capture_metadata(&String::from_utf8_lossy(&file.content))
                }
                Err(_) => conveyor_blog::CaptureMetadata::default(),
            };
            cache.insert(key, metadata.clone());
            metadata
        };
        if metadata.is_empty() {
            continue;
        }
        artefact.note = conveyor_blog::annotate_note(artefact.note.as_deref(), &metadata);
    }
    Ok(dossier)
}

/// Rebuild the pure [`Dossier`] the evidence rows record.
///
/// The rows are the authority for every evidence field they store (claim text, source, chapter,
/// pages, quote, artefact, open question). The content-addressed document the rows were merged
/// with is hash-verified against `dossier_sha256`, and it supplies the fields the row schema does
/// not carry: article `meta`, source kind/capture, per-claim `kind`/`sections`/`url` (the
/// captured page and locator a secondary research claim uses), and any source the merge accepted
/// with zero claims (which writes no claim rows). Source order follows the hash-verified document
/// so the ledger's per-source findings are stable and match the document's order; claim rows are
/// then attached in the rows' ordinal order. A row naming a source the document does not carry
/// (unreachable while the sha-verified document is the merge's input) is appended in first-row
/// order.
fn dossier_from_rows(meta: Meta, rows: &blog_evidence::DossierRows, document: &Dossier) -> Dossier {
    let mut sources: Vec<Source> = document
        .source
        .iter()
        .map(|source| Source {
            id: source.id.clone(),
            kind: source.kind.clone(),
            url: source.url.clone(),
            document_id: source.document_id.clone(),
            claim: Vec::new(),
        })
        .collect();
    let mut stable_by_row: std::collections::HashMap<Uuid, String> =
        std::collections::HashMap::new();
    type ClaimPresentation = (Option<String>, Option<String>, Option<String>);
    let claim_presentation: std::collections::HashMap<&str, ClaimPresentation> = document
        .source
        .iter()
        .flat_map(|source| source.claim.iter())
        .filter_map(|claim| {
            claim.stable_id.as_deref().map(|id| {
                (
                    id,
                    (
                        claim.kind.clone(),
                        claim.sections.clone(),
                        claim.url.clone(),
                    ),
                )
            })
        })
        .collect();
    let mut conveyor_claim: Vec<ConveyorClaim> = Vec::new();
    for claim in &rows.claims {
        stable_by_row.insert(claim.id, claim.stable_id.clone());
        let Some(source_id) = claim.source_id.clone() else {
            conveyor_claim.push(ConveyorClaim {
                text: claim.claim_text.clone(),
                stable_id: Some(claim.stable_id.clone()),
            });
            continue;
        };
        let chapters = claim
            .chapters
            .as_deref()
            .and_then(|chapters| chapters.first().cloned())
            .unwrap_or_default();
        let (kind, sections, url) = claim_presentation
            .get(claim.stable_id.as_str())
            .cloned()
            .unwrap_or_default();
        let source_claim = SourceClaim {
            text: claim.claim_text.clone(),
            chapters,
            pages: claim.pages.clone(),
            kind,
            sections,
            url,
            quote: claim.quote.clone(),
            page: claim.quote_page.and_then(|page| u32::try_from(page).ok()),
            stable_id: Some(claim.stable_id.clone()),
        };
        match sources.iter_mut().find(|source| source.id == source_id) {
            Some(source) => source.claim.push(source_claim),
            None => sources.push(Source {
                id: source_id,
                claim: vec![source_claim],
                ..Default::default()
            }),
        }
    }
    let artefact = rows
        .artefacts
        .iter()
        .map(|row| Artefact {
            claim: stable_by_row
                .get(&row.claim_id)
                .cloned()
                .unwrap_or_else(|| row.claim_id.to_string()),
            // Merge stored an absent kind as the empty string; map it back to `None` so the
            // validator sees the same shape the document carried.
            kind: if row.kind.is_empty() {
                None
            } else {
                Some(row.kind.clone())
            },
            reference: row.reference.clone(),
            date: row.observed_date.format("%Y-%m-%d").to_string(),
            note: row.note.clone(),
        })
        .collect();
    let open_question = rows
        .open_questions
        .iter()
        .map(|row| OpenQuestion {
            text: row.question_text.clone(),
        })
        .collect();
    Dossier {
        meta,
        source: sources,
        conveyor_claim,
        artefact,
        open_question,
    }
}

/// The content address of a dossier rendered to `toml`: its sha256 and the tenant-scoped UUIDv5 id.
///
/// This is the one place the id is derived. `blog.dossier_merge` writes the document with it, and
/// the read-only dossier actions (`blog.dossier_validate` and `blog.dossier_slice` now, `blog.check`
/// and `blog.claim_map` in their slices) resolve the same id from the same bytes. The tenant is
/// part of the name because `document.id` is a global primary key: without it two tenants with
/// identical dossier bytes would produce one id and the second insert would collide.
pub(crate) fn dossier_identity(tenant: impl std::fmt::Display, toml: &str) -> (Uuid, String) {
    let sha256 = conveyor_blog::sha256_hex(toml.as_bytes());
    let name = format!("conveyor:blog.dossier:{tenant}:{sha256}");
    let id = Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes());
    (id, sha256)
}

async fn write_dossier(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    title: &str,
    toml: &str,
    sha256: &str,
) -> Result<Uuid, ActionError> {
    // Read before inserting: the same id in this tenant is the same document, so return it rather
    // than relying on a conflicting insert.
    if let Some(existing) = get_document_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the existing blog dossier document");
            ActionError::internal()
        })?
    {
        return Ok(existing.id);
    }
    create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(sha256.to_owned()),
            body: Some(toml.to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/plain", "format": "blog-dossier"}),
            publishable: false,
            category: None,
            unit: None,
            // A workflow child's service actor is nil and has no `app_user` row; record no
            // author rather than a foreign id (the documents actions' convention).
            created_by: (!ctx.actor_id.is_nil()).then_some(ctx.actor_id),
            updated_by: (!ctx.actor_id.is_nil()).then_some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "store the blog dossier document");
        ActionError::internal()
    })?;
    Ok(id)
}

/// Render one sliced dossier to TOML, derive its content-addressed identity, and store it as its
/// own `blog-dossier` document.
///
/// This is the one storage step for a slice: `blog.dossier_slice` and `blog.beat_slices` both use
/// it, so the document kind, identity and content hash are never duplicated per action.
async fn store_slice(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    dossier: &Dossier,
    title: String,
) -> Result<DossierOut, ActionError> {
    let toml = dossier
        .to_toml()
        .map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let (id, sha256) = dossier_identity(ctx.tenant, &toml);
    write_dossier(&mut *tx, ctx, id, &title, &toml, &sha256).await?;
    Ok(DossierOut {
        document_id: id.to_string(),
        sha256,
        toml,
    })
}

/// A captured source a research reference rests on.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    /// The stored captured evidence document id: the exact UUID returned by
    /// `research.web_capture` (or a deterministic stored-document alias resolved by the handler).
    /// Kept as a string here so a model-produced hash or repository path refuses with a clear
    /// typed action error instead of a generic schema `UUID parsing failed` 422.
    pub document_id: String,
    /// The captured page URL, when known; when the document records a URL it must match this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// One claim drawn from a research reference, with its locator.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimIn {
    /// The claim, in the author's words.
    pub text: String,
    /// The section heading or `ch. N, pp. X–Y` the claim draws on (§4).
    pub locator: String,
}

/// One artefact a research reference records for one of its own claims, shaped by B04's rules (§5):
/// a closed kind, a non-empty `ref` and an ISO observation date.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArtefactIn {
    /// The exact text of a claim in this same source the artefact backs.
    pub claim: String,
    /// One of [`conveyor_blog::ARTEFACT_KINDS`].
    pub kind: String,
    /// The repo path, pull request, migration, metric or deployment this artefact points at.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The observation date, ISO `YYYY-MM-DD`.
    pub date: String,
    /// Optional note carried into the dossier artefact; capture status/date metadata is merged
    /// deterministically from the stored capture document body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A typed research reference, built from a `research.*` result rather than hand-written TOML.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResearchRef {
    /// The source id; it must resolve in `sources.toml`.
    pub source_id: String,
    /// The source kind (§4). A book is a secondary source, so a `book` must be `secondary`.
    pub kind: String,
    /// The captured source the claims rest on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture: Option<Capture>,
    /// The claims drawn from this captured external source.
    #[serde(default)]
    pub claims: Vec<ClaimIn>,
    /// Conveyor claims attributed to the repository document/artefact (a repository path locator
    /// is bound to the matching `repo_path` artefact). Compose splits these out of `claims`;
    /// merge also accepts a repository-located claim in `claims`.
    #[serde(default)]
    pub conveyor_claims: Vec<ClaimIn>,
    /// Artefacts this source's claims point at (§5), each naming one of this source's claims.
    #[serde(default)]
    pub artefacts: Vec<ArtefactIn>,
    /// Questions this source leaves open, each becoming one `[[open_question]]`.
    #[serde(default)]
    pub open_questions: Vec<String>,
}

/// `blog.dossier_merge` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierMergeIn {
    /// The evidence documents, in the author's order. The first occurrence wins.
    #[serde(default)]
    pub documents: Vec<DossierRef>,
    /// Typed research references, in the author's order. Each becomes one `[[source]]` with its
    /// capture and one `[[source.claim]]` per claim, merged after the documents.
    #[serde(default)]
    pub research: Vec<ResearchRef>,
    /// The article identity written into `[meta]` on every merged document before stable ids are
    /// assigned. The research workflow sets the slug/title/series/rqs from its run inputs, so the
    /// merged dossier is the site's `research/<slug>.toml` identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// The title of the stored merged dossier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The pinned vocabulary fetched before the research child, when supplied. Its
    /// `sources_metadata` tells the merge whether a source id is a captured secondary source
    /// (including a retired book id), so a conveyor repository-path claim set cannot be
    /// attributed to it without a claim from the captured secondary source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocabulary: Option<conveyor_blog::Vocabulary>,
    /// The brief's artefacts (`run.inputs.artefacts`). Every brief repository-path artefact must
    /// be represented by a kind `repo_path` artefact in the merged dossier; one the research
    /// output omitted is added deterministically from its document, with the document's own
    /// status/date metadata attached.
    #[serde(default)]
    pub artefacts: Vec<String>,
}

/// One conflict, as the action returns it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ConflictOut {
    /// The stable id of the claim the dossier kept.
    pub stable_id: String,
    /// The field that disagrees.
    pub field: String,
    /// The kept value, then the refused value(s).
    pub values: Vec<String>,
}

/// Merge counts.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct StatsOut {
    /// Sources.
    pub sources: usize,
    /// Claims.
    pub claims: usize,
    /// Artefacts.
    pub artefacts: usize,
    /// Open questions.
    pub open_questions: usize,
    /// Rows dropped as duplicates or conflicts.
    pub dropped: usize,
}

/// `blog.dossier_merge` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierOut {
    /// The stored document id.
    pub document_id: String,
    /// The sha256 of the canonical bytes.
    pub sha256: String,
    /// The canonical TOML.
    pub toml: String,
}

/// `blog.dossier_merge` output, with what it dropped and what disagrees.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierMergeOut {
    /// The stored document.
    pub dossier: DossierOut,
    /// Same key, different claim text.
    pub conflicts: Vec<ConflictOut>,
    /// Counts.
    pub stats: StatsOut,
}

/// The URL a captured research document recorded: its ingestion `external_ref` first, then
/// `meta.url` (the shape `research.web_capture` stores through `document_from_capture`). A
/// stored document whose URL is blank or absent yields `None`.
fn capture_document_url(captured: &DocumentRecord) -> Option<String> {
    captured
        .external_ref
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            captured
                .meta
                .get("url")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(str::to_owned)
        })
}

/// The file extensions a conveyor repository path locator can carry. A locator token whose
/// extension is outside this set (a decimal `4.7`, a `ch.` abbreviation, a DOI) is not treated as
/// a repository path.
const REPO_PATH_EXTENSIONS: [&str; 25] = [
    "md", "markdown", "rs", "toml", "yaml", "yml", "json", "ts", "tsx", "js", "jsx", "py", "sql",
    "sh", "html", "htm", "css", "bpmn", "mmd", "csv", "txt", "png", "svg", "lock", "pdf",
];

/// Whether a research claim's locator names a conveyor repository path (rather than a book
/// chapter/page locator or a captured external URL), returning the path without any line or
/// anchor suffix. It accepts a `docs/design/GEMBA-WALK-PRESENCE.md §1 Presence` locator, a
/// root-level `SPEC_V2.md §4.7`, a backticked path and an `owner/repo docs/...` prefix, while
/// refusing URLs and DOI-shaped locators.
fn repo_path_locator(locator: &str) -> Option<String> {
    for raw in locator.split_whitespace() {
        let token = raw.trim_matches(|character| {
            matches!(
                character,
                '`' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | '.'
            )
        });
        if token.is_empty() {
            continue;
        }
        let lower = token.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www.")
            || lower.starts_with("doi:")
            || lower.starts_with("10.")
        {
            continue;
        }
        let path = token
            .split(['#', ':'])
            .next()
            .unwrap_or(token)
            .trim_end_matches('.');
        let Some((stem, extension)) = path.rsplit_once('.') else {
            // An `owner/repo` source prefix (`nonagenticai/conveyor`) has no extension; keep
            // looking for the following path token.
            continue;
        };
        let extension = extension.to_ascii_lowercase();
        if stem.is_empty() || !REPO_PATH_EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }
        return Some(path.to_string());
    }
    None
}

/// The repository path a locator names, including a GitHub blob/raw URL form. A plain
/// repository path (with optional section suffix) is returned as-is; a GitHub repository-document
/// URL yields its file path.
fn repository_locator_path(locator: &str) -> Option<String> {
    if let Some(path) = repo_path_locator(locator) {
        return Some(path);
    }
    for raw in locator.split_whitespace() {
        let token = raw.trim_matches(|character: char| {
            matches!(
                character,
                '`' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | '.'
            )
        });
        if !conveyor_blog::is_repository_document_url(token) {
            continue;
        }
        let without_suffix = token.split(['?', '#']).next().unwrap_or(token);
        let rest = without_suffix
            .strip_prefix("https://")
            .or_else(|| without_suffix.strip_prefix("http://"))?;
        let segments: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
        let path_segments = if matches!(
            segments.first(),
            Some(&"raw.githubusercontent.com") | Some(&"raw.github.com")
        ) {
            segments.get(3..)?
        } else {
            // github.com/<owner>/<repo>/<blob|raw|tree|edit>/<ref>/<path...>
            segments.get(5..)?
        };
        if !path_segments.is_empty() {
            return Some(path_segments.join("/"));
        }
    }
    None
}

/// The repository and path a `repo_path` artefact ref names, with an optional commit pin from a
/// trailing `@<sha>`. A bare `docs/...` path targets `nonagenticai/conveyor`; a prefixed
/// `owner/repo docs/...` form carries its own repository.
fn repo_document_target(
    reference: &str,
) -> Option<(crate::integrations::github::RepoRef, String, Option<String>)> {
    let trimmed = reference
        .trim()
        .trim_matches(|character: char| matches!(character, '`' | '"' | '\''));
    if trimmed.is_empty() {
        return None;
    }
    let prefixed = trimmed
        .split_once(char::is_whitespace)
        .and_then(|(first, remainder)| {
            let rest = remainder.trim_start();
            if !rest.starts_with("docs/") && repository_locator_path(rest).is_none() {
                return None;
            }
            crate::integrations::research_evidence::parse_repo(first).map(|repo| (repo, rest))
        });
    let (repo, rest) = match prefixed {
        Some(pair) => pair,
        None => (
            crate::integrations::research_evidence::parse_repo("nonagenticai/conveyor")
                .expect("the default conveyor repository parses"),
            trimmed,
        ),
    };
    // A ref may carry a section locator (`docs/SPEC_V2.md, §4.7 Multiple org charts`), a trailing
    // pin (`docs/file.md@<40-hex>`) or both; only the repository path is fetched, while the pin
    // is honoured when present.
    let mut pin = None;
    let mut cleaned = rest.to_owned();
    for token in rest.split_whitespace() {
        let token =
            token.trim_matches(|character: char| matches!(character, '`' | '"' | '\'' | ',' | ';'));
        if let Some((_, sha)) = token.rsplit_once('@')
            && hex_of_len(sha, CAPTURE_BLOB_SHA1_LEN)
        {
            pin = Some(sha.to_owned());
            cleaned = cleaned.replace(&format!("@{sha}"), "");
        }
    }
    let path = repository_locator_path(&cleaned)
        .or_else(|| {
            cleaned
                .split_whitespace()
                .next()
                .map(|token| token.trim_matches(',').to_owned())
        })?
        .trim_start_matches("./")
        .to_owned();
    if path.is_empty() {
        return None;
    }
    Some((repo, path, pin))
}

/// Whether an artefact's ref names the repository path (`path`, optionally pinned at a commit
/// with `@<sha>`), never an unrelated reference.
fn artefact_refs_repo_path(reference: &str, path: &str) -> bool {
    let reference = reference
        .trim()
        .trim_matches(|character| matches!(character, '`' | '"' | '\''));
    reference == path
        || reference.strip_prefix(path).is_some_and(|rest| {
            rest.starts_with('@')
                || rest.starts_with('#')
                || rest.chars().next().is_some_and(char::is_whitespace)
        })
}

/// Whether `path` is a repository document path (a known file extension), not a metric / PR /
/// migration / deployment label. Mirrors `repo_path_locator` without accepting URLs.
fn is_repo_document_path(path: &str) -> bool {
    let Some((stem, extension)) = path.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty() && REPO_PATH_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
}

/// Resolve a brief artefact string to its repository document target when the artefact is a
/// repository-path artefact (including section and `@<pin>` suffixes such as
/// `docs/SPEC_V2.md §4.7 computed queues`). URLs, metrics, pull requests and deployment labels
/// return `None`: only repository document artefacts are covered deterministically.
fn brief_repo_document_target(
    artefact: &str,
) -> Option<(crate::integrations::github::RepoRef, String, Option<String>)> {
    let trimmed = artefact.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (repo, path, pin) = repo_document_target(trimmed)?;
    is_repo_document_path(&path).then_some((repo, path, pin))
}

/// The canonical `ref` for a repository document artefact: the path alone for the conveyor
/// repository (the prompt's ref form), `owner/repo path` for another repository, with a trailing
/// `@<pin>` only when the brief pinned a commit.
fn canonical_repo_document_ref(
    repo: &crate::integrations::github::RepoRef,
    path: &str,
    pin: Option<&str>,
) -> String {
    let default_repo = crate::integrations::github::RepoRef {
        owner: "nonagenticai".to_owned(),
        name: "conveyor".to_owned(),
    };
    let mut reference = if *repo == default_repo {
        path.to_owned()
    } else {
        format!("{}/{} {path}", repo.owner, repo.name)
    };
    if let Some(pin) = pin.map(str::trim).filter(|pin| !pin.is_empty()) {
        reference.push('@');
        reference.push_str(pin);
    }
    reference
}

/// The section selector suffix of a brief repository-path artefact (`§4.7 computed queues`,
/// `§1 Presence`), used only to select the document section to excerpt; never stored as a chapter
/// or locator field.
fn repo_artefact_selector(artefact: &str) -> Option<String> {
    let trimmed = artefact.trim();
    let start = trimmed.find('§')?;
    let selector = trimmed[start..]
        .split(", at ")
        .next()
        .unwrap_or(&trimmed[start..])
        .trim()
        .trim_end_matches(',')
        .trim();
    (!selector.is_empty()).then(|| selector.to_owned())
}

/// A deterministic fallback claim for a brief repository-path artefact whose document could not
/// be read (missing GitHub transport, transient read error or a file with no usable sentence).
/// It states only what the brief asks for and never invents document content.
fn fallback_brief_repo_claim(artefact: &str) -> String {
    let selector = repo_artefact_selector(artefact);
    match selector.as_deref() {
        Some(selector) => {
            let label = selector.trim_start_matches('§').trim();
            if label.is_empty() {
                "The brief requires evidence from the named repository document.".to_owned()
            } else {
                format!("The brief requires evidence from the repository document section {label}.")
            }
        }
        None => "The brief requires evidence from the named repository document.".to_owned(),
    }
}

/// A brief repository-path artefact target grouped with the brief's exact artefact strings that
/// name the same repository path (sorted deterministically).
struct BriefRepoGroup {
    repo: crate::integrations::github::RepoRef,
    path: String,
    pin: Option<String>,
    briefs: Vec<String>,
}

type BriefRepoKey = (String, String, String);
type BriefRepoGroups = BTreeMap<BriefRepoKey, BriefRepoGroup>;

fn brief_repo_groups(artefacts: &[String]) -> Vec<BriefRepoGroup> {
    let mut groups: BriefRepoGroups = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for artefact in artefacts {
        let trimmed = artefact.trim();
        if trimmed.is_empty() || !seen.insert(trimmed.to_owned()) {
            continue;
        }
        let Some((repo, path, pin)) = brief_repo_document_target(trimmed) else {
            continue;
        };
        let key = (repo.owner.clone(), repo.name.clone(), path.clone());
        let entry = groups.entry(key).or_insert_with(|| BriefRepoGroup {
            repo,
            path,
            pin: pin.clone(),
            briefs: Vec::new(),
        });
        if entry.pin.is_none() {
            entry.pin = pin;
        }
        entry.briefs.push(trimmed.to_owned());
    }
    groups
        .into_values()
        .map(|mut group| {
            group.briefs.sort();
            group.briefs.dedup();
            group
        })
        .collect()
}

/// The fetched document content and parsed metadata for one brief repository target.
struct BriefRepoDocument {
    body: Option<String>,
    metadata: conveyor_blog::CaptureMetadata,
}

async fn fetch_brief_repo_document(
    github: Option<&crate::integrations::github::GitHub>,
    repo: &crate::integrations::github::RepoRef,
    path: &str,
    pin: Option<&str>,
    cache: &mut BTreeMap<String, BriefRepoDocument>,
) -> BriefRepoDocument {
    let key = format!(
        "{}/{} /{path} @{}",
        repo.owner,
        repo.name,
        pin.unwrap_or("")
    );
    if let Some(document) = cache.get(&key) {
        return BriefRepoDocument {
            body: document.body.clone(),
            metadata: document.metadata.clone(),
        };
    }
    let document = match github {
        Some(github) => match github.file_at(repo, path, pin).await {
            Ok(file) => {
                let body = String::from_utf8_lossy(&file.content).into_owned();
                let metadata = conveyor_blog::parse_capture_metadata(&body);
                BriefRepoDocument {
                    body: Some(body),
                    metadata,
                }
            }
            Err(_) => BriefRepoDocument {
                body: None,
                metadata: Default::default(),
            },
        },
        None => BriefRepoDocument {
            body: None,
            metadata: Default::default(),
        },
    };
    cache.insert(
        key,
        BriefRepoDocument {
            body: document.body.clone(),
            metadata: document.metadata.clone(),
        },
    );
    document
}

/// Derive the claim and note for one brief repository-path artefact from the fetched document.
/// The claim is a faithful document-derived sentence framed as requirement/design when the
/// document metadata says so; when the document could not be read or has no usable sentence, the
/// non-content brief-citation fallback is used instead.
fn brief_repo_claim_and_note(
    artefact: &str,
    document: &BriefRepoDocument,
) -> (String, Option<String>) {
    let selector = repo_artefact_selector(artefact);
    let derived = document
        .body
        .as_deref()
        .and_then(|body| {
            conveyor_blog::evidence::repo_document_claim_text(body, selector.as_deref())
        })
        .map(|claim| conveyor_blog::evidence::frame_repo_claim(&claim, &document.metadata))
        .filter(|claim| !claim.trim().is_empty())
        .unwrap_or_else(|| fallback_brief_repo_claim(artefact));
    let note = conveyor_blog::annotate_note(None, &document.metadata);
    (derived, note)
}

/// The latest observation date already present in the research artefacts or dossier, else the
/// document's own capture_date, else the epoch fallback (a deterministic ISO date for documents
/// that carry no date at all).
fn brief_repo_observation_date(
    existing: &[String],
    metadata: &conveyor_blog::CaptureMetadata,
) -> String {
    let mut latest: Option<(NaiveDate, String)> = None;
    for raw in existing {
        let trimmed = raw.trim();
        if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
            && latest.as_ref().is_none_or(|(best, _)| date > *best)
        {
            latest = Some((date, trimmed.to_owned()));
        }
    }
    if let Some((_, date)) = latest {
        return date;
    }
    if let Some(date) = metadata
        .document_date
        .as_deref()
        .map(str::trim)
        .filter(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok())
    {
        return date.to_owned();
    }
    "1970-01-01".to_owned()
}

fn research_artefact_dates(research: &[Value]) -> Vec<String> {
    let mut dates = Vec::new();
    for entry in research {
        let Some(artefacts) = entry.get("artefacts").and_then(Value::as_array) else {
            continue;
        };
        for artefact in artefacts {
            if let Some(date) = artefact.get("date").and_then(Value::as_str) {
                dates.push(date.to_owned());
            }
        }
    }
    dates
}

fn dossier_artefact_dates(dossiers: &[Dossier]) -> Vec<String> {
    dossiers
        .iter()
        .flat_map(|dossier| dossier.artefact.iter())
        .map(|artefact| artefact.date.clone())
        .collect()
}

fn research_artefact_count_for_target(research: &[Value], path: &str) -> usize {
    research
        .iter()
        .flat_map(|entry| {
            entry
                .get("artefacts")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[])
        })
        .filter(|artefact| {
            artefact.get("kind").and_then(Value::as_str) == Some("repo_path")
                && artefact
                    .get("ref")
                    .and_then(Value::as_str)
                    .and_then(repo_document_target)
                    .is_some_and(|(_, target_path, _)| target_path.as_str() == path)
        })
        .count()
}

/// Find an existing model conveyor claim whose locator names repository `path`, returning its
/// research-entry index and text. Used to attach the missing `repo_path` artefact to the model's
/// own claim instead of deriving a second claim.
fn find_research_claim_for_path(research: &[Value], path: &str) -> Option<(usize, String)> {
    for (index, entry) in research.iter().enumerate() {
        for key in ["conveyor_claims", "claims"] {
            let Some(claims) = entry.get(key).and_then(Value::as_array) else {
                continue;
            };
            for claim in claims {
                let locator = claim
                    .get("locator")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let text = claim
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty());
                if let (Some(text), Some(locator_path)) = (text, repository_locator_path(locator))
                    && locator_path == path
                {
                    return Some((index, text.to_owned()));
                }
            }
        }
    }
    None
}

/// Canonicalize a model claim's repository-path locator to the brief target's canonical path
/// (`docs/SPEC_V2.md`, no section suffix) when the brief coverage attaches its missing artefact.
fn canonicalize_research_claim_locator(
    research: &mut [Value],
    entry_index: usize,
    claim_text: &str,
    canonical_ref: &str,
) {
    let Some(entry) = research.get_mut(entry_index).and_then(Value::as_object_mut) else {
        return;
    };
    let claim_key = conveyor_blog::normalize(claim_text);
    let target_path = repository_locator_path(canonical_ref);
    for array_key in ["conveyor_claims", "claims"] {
        let Some(Value::Array(claims)) = entry.get_mut(array_key) else {
            continue;
        };
        for claim in claims {
            let Some(object) = claim.as_object_mut() else {
                continue;
            };
            let text = object
                .get("text")
                .and_then(Value::as_str)
                .map(conveyor_blog::normalize);
            let locator = object
                .get("locator")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            if text.as_deref() == Some(claim_key.as_str())
                && repository_locator_path(locator).as_deref() == target_path.as_deref()
            {
                object.insert(
                    "locator".to_owned(),
                    Value::String(canonical_ref.to_owned()),
                );
            }
        }
    }
}

/// Append a coverage claim and `repo_path` artefact to one composed research entry, deduping on
/// normalized claim text and artefact (claim, kind, ref).
fn append_research_coverage(
    research: &mut [Value],
    entry_index: usize,
    claim_text: &str,
    canonical_ref: &str,
    date: &str,
    note: Option<&str>,
) {
    let Some(entry) = research.get_mut(entry_index).and_then(Value::as_object_mut) else {
        return;
    };
    let claim_key = conveyor_blog::normalize(claim_text);
    let mut conveyor = entry
        .get("conveyor_claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let claim_exists = conveyor.iter().any(|claim| {
        claim
            .get("text")
            .and_then(Value::as_str)
            .map(conveyor_blog::normalize)
            .is_some_and(|text| text == claim_key)
    });
    if !claim_exists {
        conveyor.push(json!({
            "text": claim_text,
            "locator": canonical_ref,
        }));
    }
    entry.insert("conveyor_claims".to_owned(), Value::Array(conveyor));

    let mut artefacts = entry
        .get("artefacts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let artefact_exists = artefacts.iter().any(|artefact| {
        artefact.get("kind").and_then(Value::as_str) == Some("repo_path")
            && artefact.get("ref").and_then(Value::as_str) == Some(canonical_ref)
            && artefact
                .get("claim")
                .and_then(Value::as_str)
                .map(conveyor_blog::normalize)
                .is_some_and(|text| text == claim_key)
    });
    if !artefact_exists {
        let mut artefact = json!({
            "claim": claim_text,
            "kind": "repo_path",
            "ref": canonical_ref,
            "date": date,
        });
        if let Some(note) = note.map(str::trim).filter(|note| !note.is_empty()) {
            artefact["note"] = Value::String(note.to_owned());
        }
        artefacts.push(artefact);
    }
    entry.insert("artefacts".to_owned(), Value::Array(artefacts));
}

/// Deterministic brief repo_path coverage on composed research entries (the compose action).
///
/// Every brief repository-path artefact must be represented by a `repo_path` artefact (and a
/// matching conveyor claim). A model claim located at the brief path without its artefact gets
/// the missing artefact; a completely omitted brief artefact gets a claim derived from the named
/// document/section (or the non-content fallback when the document cannot be read).
async fn cover_brief_repo_artefacts_in_research_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    mut research: Vec<Value>,
    brief_artefacts: &[String],
) -> Result<Vec<Value>, ActionError> {
    let groups = brief_repo_groups(brief_artefacts);
    if groups.is_empty() || research.is_empty() {
        return Ok(research);
    }
    let github = crate::blog_commission::github_client(&mut *tx, ctx).await;
    let existing_dates = research_artefact_dates(&research);
    let mut cache = BTreeMap::new();
    for group in groups {
        let covered = research_artefact_count_for_target(&research, &group.path);
        if covered >= group.briefs.len() {
            continue;
        }
        let document = fetch_brief_repo_document(
            github.as_ref(),
            &group.repo,
            &group.path,
            group.pin.as_deref(),
            &mut cache,
        )
        .await;
        let mut model_claim = find_research_claim_for_path(&research, &group.path);
        for brief in group.briefs.iter().skip(covered) {
            let canonical_ref =
                canonical_repo_document_ref(&group.repo, &group.path, group.pin.as_deref());
            let (entry_index, claim_text, note) = if let Some((index, text)) = model_claim.take()
                && research.get(index).is_some_and(|entry| entry.is_object())
            {
                canonicalize_research_claim_locator(&mut research, index, &text, &canonical_ref);
                (
                    index,
                    text,
                    conveyor_blog::annotate_note(None, &document.metadata),
                )
            } else {
                let (claim, note) = brief_repo_claim_and_note(brief, &document);
                (0, claim, note)
            };
            let date = brief_repo_observation_date(&existing_dates, &document.metadata);
            append_research_coverage(
                &mut research,
                entry_index,
                &claim_text,
                &canonical_ref,
                &date,
                note.as_deref(),
            );
        }
    }
    Ok(research)
}

fn dossier_repo_artefact_count_for_target(
    dossiers: &[Dossier],
    repo: &crate::integrations::github::RepoRef,
    path: &str,
) -> usize {
    dossiers
        .iter()
        .flat_map(|dossier| dossier.artefact.iter())
        .filter(|artefact| {
            artefact.kind.as_deref() == Some("repo_path")
                && artefact_covers_repo_target(&artefact.reference, repo, path)
        })
        .count()
}

fn artefact_covers_repo_target(
    reference: &str,
    repo: &crate::integrations::github::RepoRef,
    path: &str,
) -> bool {
    repo_document_target(reference).is_some_and(|(target_repo, target_path, _)| {
        target_repo == *repo && target_path.as_str() == path
    })
}

/// Replace a compose fallback claim with the document-derived claim when the merge action can
/// read the document (for example the compose action ran without a GitHub transport).
fn refine_brief_fallback_claims(
    dossiers: &mut [Dossier],
    group: &BriefRepoGroup,
    document: &BriefRepoDocument,
) {
    let body = document.body.as_deref();
    let mut replacements: BTreeMap<String, String> = BTreeMap::new();
    for brief in &group.briefs {
        let fallback_key = conveyor_blog::normalize(&fallback_brief_repo_claim(brief));
        if let Some(derived) = body
            .and_then(|body| {
                let selector = repo_artefact_selector(brief);
                conveyor_blog::evidence::repo_document_claim_text(body, selector.as_deref())
            })
            .map(|claim| conveyor_blog::evidence::frame_repo_claim(&claim, &document.metadata))
        {
            replacements.insert(fallback_key, derived);
        }
    }
    if replacements.is_empty() {
        return;
    }
    for dossier in dossiers {
        for claim in &mut dossier.conveyor_claim {
            let key = conveyor_blog::normalize(&claim.text);
            if let Some(derived) = replacements.get(&key) {
                claim.text = derived.clone();
            }
        }
        for artefact in &mut dossier.artefact {
            if artefact.kind.as_deref() != Some("repo_path")
                || !artefact_covers_repo_target(&artefact.reference, &group.repo, &group.path)
            {
                continue;
            }
            let key = conveyor_blog::normalize(&artefact.claim);
            if let Some(derived) = replacements.get(&key) {
                artefact.claim = derived.clone();
            }
            if !document.metadata.is_empty() {
                artefact.note =
                    conveyor_blog::annotate_note(artefact.note.as_deref(), &document.metadata);
            }
        }
    }
}

fn dossiers_have_fallback_for_group(dossiers: &[Dossier], group: &BriefRepoGroup) -> bool {
    let fallbacks: BTreeSet<String> = group
        .briefs
        .iter()
        .map(|brief| conveyor_blog::normalize(&fallback_brief_repo_claim(brief)))
        .collect();
    dossiers
        .iter()
        .flat_map(|dossier| dossier.conveyor_claim.iter())
        .any(|claim| fallbacks.contains(&conveyor_blog::normalize(&claim.text)))
}

/// Reconstruct the brief repository-path targets a composed fallback claim covers when the
/// merge caller did not pass the brief artefacts (for example research composed without a GitHub
/// transport and merged directly with the brief list omitted).
fn discover_fallback_groups(dossiers: &[Dossier]) -> Vec<BriefRepoGroup> {
    const FALLBACK_PREFIX: &str = "The brief requires evidence from the ";
    const SECTION_PREFIX: &str =
        "The brief requires evidence from the repository document section ";
    let mut groups: BriefRepoGroups = BTreeMap::new();
    for dossier in dossiers {
        for claim in &dossier.conveyor_claim {
            let trimmed = claim.text.trim();
            if !trimmed.starts_with(FALLBACK_PREFIX) {
                continue;
            }
            let claim_key = conveyor_blog::normalize(trimmed);
            let selector = trimmed
                .strip_prefix(SECTION_PREFIX)
                .and_then(|label| label.strip_suffix('.'))
                .map(str::trim)
                .filter(|label| !label.is_empty());
            for artefact in &dossier.artefact {
                if artefact.kind.as_deref() != Some("repo_path")
                    || conveyor_blog::normalize(&artefact.claim) != claim_key.as_str()
                {
                    continue;
                }
                let Some((repo, path, pin)) = repo_document_target(&artefact.reference) else {
                    continue;
                };
                let brief = match selector {
                    Some(label) => format!("{path} §{label}"),
                    None => path.clone(),
                };
                let key = (repo.owner.clone(), repo.name.clone(), path.clone());
                let entry = groups.entry(key).or_insert_with(|| BriefRepoGroup {
                    repo,
                    path,
                    pin: pin.clone(),
                    briefs: Vec::new(),
                });
                if entry.pin.is_none() {
                    entry.pin = pin;
                }
                entry.briefs.push(brief);
            }
        }
    }
    groups
        .into_values()
        .map(|mut group| {
            group.briefs.sort();
            group.briefs.dedup();
            group
        })
        .filter(|group| !group.briefs.is_empty())
        .collect()
}

/// Deterministic brief repo_path coverage on the merged dossiers (the merge action): adds a
/// dossier conveyor claim and `repo_path` artefact for every brief repository-path target not yet
/// represented, even when compose had no research reference to attach it to, and refreshes a
/// compose fallback claim once the document is readable.
async fn cover_brief_repo_artefacts_in_dossiers_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    mut dossiers: Vec<Dossier>,
    brief_artefacts: &[String],
) -> Result<Vec<Dossier>, ActionError> {
    let mut groups = brief_repo_groups(brief_artefacts);
    for discovered in discover_fallback_groups(&dossiers) {
        if let Some(existing) = groups
            .iter_mut()
            .find(|group| group.repo == discovered.repo && group.path == discovered.path)
        {
            for brief in discovered.briefs {
                let selector = repo_artefact_selector(&brief);
                if !existing
                    .briefs
                    .iter()
                    .any(|known| repo_artefact_selector(known) == selector)
                {
                    existing.briefs.push(brief);
                }
            }
            existing.briefs.sort();
            existing.briefs.dedup();
            if existing.pin.is_none() {
                existing.pin = discovered.pin;
            }
        } else {
            groups.push(discovered);
        }
    }
    if groups.is_empty() {
        return Ok(dossiers);
    }
    let github = crate::blog_commission::github_client(&mut *tx, ctx).await;
    let existing_dates = dossier_artefact_dates(&dossiers);
    let mut cache = BTreeMap::new();
    for group in groups {
        let covered = dossier_repo_artefact_count_for_target(&dossiers, &group.repo, &group.path);
        let needs_document =
            covered < group.briefs.len() || dossiers_have_fallback_for_group(&dossiers, &group);
        if !needs_document {
            continue;
        }
        let document = fetch_brief_repo_document(
            github.as_ref(),
            &group.repo,
            &group.path,
            group.pin.as_deref(),
            &mut cache,
        )
        .await;
        if covered > 0 {
            refine_brief_fallback_claims(&mut dossiers, &group, &document);
            if covered >= group.briefs.len() {
                continue;
            }
        }
        for brief in group.briefs.iter().skip(covered) {
            let (claim, note) = brief_repo_claim_and_note(brief, &document);
            let canonical_ref =
                canonical_repo_document_ref(&group.repo, &group.path, group.pin.as_deref());
            let date = brief_repo_observation_date(&existing_dates, &document.metadata);
            dossiers.push(Dossier {
                conveyor_claim: vec![ConveyorClaim {
                    text: claim.clone(),
                    stable_id: None,
                }],
                artefact: vec![Artefact {
                    claim,
                    kind: Some("repo_path".to_owned()),
                    reference: canonical_ref,
                    date,
                    note,
                }],
                ..Default::default()
            });
        }
    }
    Ok(dossiers)
}

/// Whether a supplied capture `url` names the stored capture document's URL or a repository
/// path/URL suffix that deterministically identifies that same stored URL (for example the live
/// `docs/design/GEMBA-WALK-PRESENCE.md` path for a stored `.../blob/main/docs/design/...` URL).
fn capture_url_matches(supplied: &str, stored: &str) -> bool {
    let supplied = supplied.trim();
    let stored = stored.trim();
    if supplied == stored {
        return true;
    }
    let lower = supplied.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.") {
        return false;
    }
    let path = repo_path_locator(supplied).or_else(|| {
        if !supplied.chars().any(char::is_whitespace) && supplied.contains('/') {
            Some(supplied.to_owned())
        } else {
            None
        }
    });
    let Some(path) = path else {
        return false;
    };
    let stored_path = stored.split(['?', '#']).next().unwrap_or(stored);
    stored_path == path || stored_path.ends_with(&format!("/{path}"))
}

/// The exact length of a SHA-256 content hash / text hash.
const CAPTURE_SHA256_LEN: usize = 64;
/// The exact length of a git blob SHA-1 (`repo_read` / `repo_snapshot` `blob_sha`).
const CAPTURE_BLOB_SHA1_LEN: usize = 40;

fn hex_of_len(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn capture_id_invalid(source_id: &str, raw: &str, detail: impl AsRef<str>) -> ActionError {
    let shown = if raw.chars().count() > 120 {
        format!("{}…", raw.chars().take(120).collect::<String>())
    } else {
        raw.to_owned()
    };
    bad(
        "capture_document_id_invalid",
        format!(
            "research source '{source_id}' capture.document_id {shown:?} is not a stored capture \
             document id: {}; capture.document_id must be the exact 36-character UUID returned by \
             research.web_capture (never a git blob SHA, content hash, commit SHA or repository \
             path)",
            detail.as_ref()
        ),
    )
}

/// Resolve a model-produced `capture.document_id` to an existing stored document in the tenant.
///
/// An exact UUID is read through the documents store. A 40-hex git blob SHA-1 of a stored
/// document's body, a 64-hex SHA-256 recorded as `content_hash` / `meta.text_sha256` /
/// `meta.sha256`, or a stored document URL or repository path resolves only when exactly one
/// stored document matches. Zero or multiple matches refuse with a typed 422; no document is
/// created or modified here.
async fn resolve_capture_document_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    source_id: &str,
    raw: &str,
) -> Result<DocumentRecord, ActionError> {
    use sqlx::Row as _;

    let value = raw.trim();
    if value.is_empty() {
        return Err(capture_id_invalid(source_id, raw, "the value is empty"));
    }
    if value.len() == 36
        && let Ok(id) = Uuid::parse_str(value)
    {
        return get_document_tx(&mut *tx, tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the research capture document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                bad(
                    "source_uncaptured",
                    format!(
                        "research source '{source_id}' names document {id}, which does not exist \
                         in the tenant"
                    ),
                )
            });
    }

    let mut matches: BTreeSet<Uuid> = BTreeSet::new();
    if hex_of_len(value, CAPTURE_SHA256_LEN) {
        let lower = value.to_ascii_lowercase();
        let rows = sqlx::query(
            "SELECT id FROM document \
              WHERE tenant_id = $1 AND status = 'active' \
                AND (lower(content_hash) = $2 \
                     OR lower(meta->>'text_sha256') = $2 \
                     OR lower(meta->>'sha256') = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(&lower)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "resolve capture document by sha256");
            ActionError::internal()
        })?;
        for row in rows {
            let id: Uuid = row.try_get("id").map_err(|error| {
                tracing::error!(%error, "read capture document id");
                ActionError::internal()
            })?;
            matches.insert(id);
        }
    } else if hex_of_len(value, CAPTURE_BLOB_SHA1_LEN) {
        let lower = value.to_ascii_lowercase();
        let rows = sqlx::query(
            "SELECT id, body FROM document \
              WHERE tenant_id = $1 AND status = 'active' AND body IS NOT NULL \
                AND (category = 'evidence' OR external_ref IS NOT NULL \
                     OR (meta->>'url') IS NOT NULL)",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "resolve capture document by git blob sha");
            ActionError::internal()
        })?;
        for row in rows {
            let id: Uuid = row.try_get("id").map_err(|error| {
                tracing::error!(%error, "read capture document id");
                ActionError::internal()
            })?;
            let body: Option<String> = row.try_get("body").map_err(|error| {
                tracing::error!(%error, "read capture document body");
                ActionError::internal()
            })?;
            let blob_sha =
                crate::integrations::github::git_blob_sha(body.unwrap_or_default().as_bytes());
            if blob_sha == lower {
                matches.insert(id);
            }
        }
    } else {
        let rows = sqlx::query(
            "SELECT id, external_ref, meta FROM document \
              WHERE tenant_id = $1 AND status = 'active' \
                AND (external_ref IS NOT NULL OR (meta->>'url') IS NOT NULL)",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "resolve capture document by URL or repository path");
            ActionError::internal()
        })?;
        let path = repo_path_locator(value).or_else(|| {
            if !value.chars().any(char::is_whitespace) && value.contains('/') {
                Some(value.to_owned())
            } else {
                None
            }
        });
        for row in rows {
            let id: Uuid = row.try_get("id").map_err(|error| {
                tracing::error!(%error, "read capture document id");
                ActionError::internal()
            })?;
            let external_ref: Option<String> = row.try_get("external_ref").map_err(|error| {
                tracing::error!(%error, "read capture document external_ref");
                ActionError::internal()
            })?;
            let meta: Value = row.try_get("meta").map_err(|error| {
                tracing::error!(%error, "read capture document meta");
                ActionError::internal()
            })?;
            let stored = external_ref
                .as_deref()
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(str::to_owned)
                .or_else(|| {
                    meta.get("url")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|url| !url.is_empty())
                        .map(str::to_owned)
                });
            let Some(stored) = stored else {
                continue;
            };
            let stored_path = stored.split(['?', '#']).next().unwrap_or(&stored);
            let exact = stored == value;
            let suffix = path.as_deref().is_some_and(|path| {
                stored_path == path || stored_path.ends_with(&format!("/{path}"))
            });
            if exact || suffix {
                matches.insert(id);
            }
        }
    }

    match matches.len() {
        0 => {
            let detail = if hex_of_len(value, CAPTURE_BLOB_SHA1_LEN) {
                "no stored document has that git blob SHA-1; repo_read/repo_snapshot blob_sha and \
                 commit SHAs are not document ids — call research.web_capture on the document URL \
                 and use the UUID it returns"
            } else if hex_of_len(value, CAPTURE_SHA256_LEN) {
                "no stored capture document records that sha256; call research.web_capture on the \
                 document URL and use the UUID it returns"
            } else {
                "no stored capture document matches that URL or repository path; call \
                 research.web_capture on the document URL and use the UUID it returns"
            };
            Err(capture_id_invalid(source_id, value, detail))
        }
        1 => {
            let id = *matches
                .iter()
                .next()
                .expect("one matching capture document");
            get_document_tx(&mut *tx, tenant, id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the resolved research capture document");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    bad(
                        "source_uncaptured",
                        format!(
                            "research source '{source_id}' resolved to capture document {id}, \
                             which does not exist in the tenant"
                        ),
                    )
                })
        }
        count => Err(bad(
            "capture_document_ambiguous",
            format!(
                "research source '{source_id}' capture.document_id {value:?} matches {count} \
                 stored capture documents; use the exact 36-character UUID returned by \
                 research.web_capture"
            ),
        )),
    }
}

/// Merge evidence documents into one canonical dossier and store it.
#[crate::action(
    name = "blog.dossier_merge",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierMergeIn,
) -> Result<HandlerOutput<DossierMergeOut>, ActionError> {
    let mut dossiers = Vec::with_capacity(input.documents.len());
    for reference in &input.documents {
        // The merge writer reads the bytes it is about to merge: the ledger rows do not exist
        // until this action writes them, so this is the one caller that parses a fresh dossier.
        let text = read_dossier_text(&mut *tx, &ctx, reference).await?;
        dossiers.push(
            Dossier::parse_toml(&text)
                .map_err(|error| bad("dossier_invalid_toml", error.to_string()))?,
        );
    }

    // R03 (#1941): build the typed research references into an evidence document. §4 requires a
    // captured source with a locator, and a book claim to be secondary; the seam refuses what the
    // old hand-written TOML let through.
    let mut research_sources: Vec<Source> = Vec::with_capacity(input.research.len());
    let mut research_conveyor_claims: Vec<ConveyorClaim> = Vec::new();
    let mut research_artefacts: Vec<Artefact> = Vec::new();
    let mut research_questions: Vec<OpenQuestion> = Vec::new();
    // An open question's stable id is a content hash, so a repeated question is the same id; it is
    // refused here rather than silently dropped by the merge's dedupe.
    let mut seen_questions: Vec<String> = Vec::new();
    // Brief repository-path artefacts whose model claim arrived without its matching artefact are
    // covered after the reference loop instead of refusing `artefact_missing` (#3634).
    let brief_groups = brief_repo_groups(&input.artefacts);
    let mut brief_claim_dates: Vec<String> = dossiers
        .iter()
        .flat_map(|dossier| dossier.artefact.iter())
        .map(|artefact| artefact.date.clone())
        .collect();
    for reference in &input.research {
        for artefact in &reference.artefacts {
            brief_claim_dates.push(artefact.date.clone());
        }
    }
    let mut pending_brief_claims: Vec<(String, String, String)> = Vec::new();
    for reference in &input.research {
        if conveyor_workflow::blog_research::is_research_item_id(&reference.source_id) {
            return Err(bad(
                "source_id_invalid",
                format!(
                    "research source '{}' is a research loop item id, not a source id from the source registry; return one of the candidate source ids",
                    reference.source_id
                ),
            ));
        }
        let (url, document_id, capture_metadata, capture_body) = match reference.capture.as_ref() {
            None => {
                return Err(bad(
                    "source_uncaptured",
                    format!(
                        "research source '{}' carries no capture; name a captured document \
                         (capture.document_id)",
                        reference.source_id
                    ),
                ));
            }
            Some(capture) => {
                let mut url = capture
                    .url
                    .as_deref()
                    .map(str::trim)
                    .filter(|url| !url.is_empty())
                    .map(str::to_owned);
                let captured = resolve_capture_document_tx(
                    &mut *tx,
                    ctx.tenant,
                    &reference.source_id,
                    &capture.document_id,
                )
                .await?;
                let document_id = captured.id;
                let document_url = capture_document_url(&captured);
                if let (Some(supplied), Some(stored)) = (url.as_deref(), document_url.as_deref())
                    && supplied != stored
                {
                    if capture_url_matches(supplied, stored) {
                        url = Some(stored.to_owned());
                    } else {
                        return Err(bad(
                            "capture_url_mismatch",
                            format!(
                                "research source '{}' names url {supplied:?}, but capture document {document_id} records {stored:?}",
                                reference.source_id
                            ),
                        ));
                    }
                }
                // A document-only capture stores its URL on the fetched document
                // (`external_ref` / `meta.url`); derive it so the merged secondary claim
                // carries the captured url the ledger requires.
                if url.is_none() {
                    url = document_url.clone();
                }
                // SOURCE-MAP: a conveyor code path is not a source; a repository blob/raw URL
                // is an artefact, never the captured published secondary source for a source id.
                let repository_capture = document_url
                    .as_deref()
                    .is_some_and(conveyor_blog::is_repository_document_reference)
                    || url
                        .as_deref()
                        .is_some_and(conveyor_blog::is_repository_document_reference);
                if repository_capture {
                    return Err(bad(
                        "source_capture_invalid",
                        format!(
                            "research source '{}' names repository document capture {url:?}; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source — capture the published secondary source for the source id instead",
                            reference.source_id
                        ),
                    ));
                }
                // An uploaded capture (`documents.create`) keeps its bytes in the object store
                // with `body` NULL; read those bytes so the fidelity check and claim extraction
                // see the same capture the publish ledger will ship.
                let capture_body = if captured.object_key.is_some() {
                    let loaded = crate::documents::actions::fetch_bytes(
                        &mut *tx,
                        ctx.tenant,
                        document_id,
                        "blog.dossier_merge",
                    )
                    .await
                    .map_err(|error| {
                        if error.status == 404 {
                            ActionError::new(
                                422,
                                "source_uncaptured",
                                format!(
                                    "research source '{}' capture document {document_id} has no readable bytes",
                                    reference.source_id
                                ),
                            )
                        } else {
                            error
                        }
                    })?;
                    String::from_utf8_lossy(&loaded.bytes).into_owned()
                } else {
                    captured.body.clone().unwrap_or_default()
                };
                let metadata = conveyor_blog::parse_capture_metadata(&capture_body);
                (url, Some(document_id.to_string()), metadata, capture_body)
            }
        };

        // §4: a claim drawn from a book is secondary evidence. A reference that names a book id
        // directly (`kind = "book"`) is not a captured secondary; the caller submits the captured
        // secondary with `kind = "secondary"` instead.
        if reference.kind == "book" {
            return Err(bad(
                "secondary_source_required",
                format!(
                    "research source '{}' is a book cited directly; a book claim must be \
                     secondary (kind = \"secondary\")",
                    reference.source_id
                ),
            ));
        }

        // §4 allows only a captured secondary source. Any other kind (`primary`, an empty kind, a
        // value outside the closed set) is not a captured secondary and is refused by name.
        if reference.kind != "secondary" {
            return Err(bad(
                "source_kind_invalid",
                format!(
                    "research source '{}' has kind '{}'; §4 accepts only a captured secondary \
                     source (kind = \"secondary\")",
                    reference.source_id, reference.kind
                ),
            ));
        }

        // When the pinned vocabulary is supplied it is the registry authority: a source id must
        // exist in sources.toml.
        if let Some(vocabulary) = input.vocabulary.as_ref()
            && !vocabulary.sources.contains(&reference.source_id)
            && !vocabulary
                .sources_metadata
                .contains_key(&reference.source_id)
        {
            return Err(bad(
                "source_id_invalid",
                format!(
                    "research source '{}' is not a source id in docs/blog/sources.toml",
                    reference.source_id
                ),
            ));
        }

        let mut effective_claims: Vec<ClaimIn> = reference.claims.clone();
        // Only external-source claims count as claims drawn from the capture. A reference whose
        // `claims` hold only repository-path claims is a misattributed source (refused
        // `source_misattributed` below); do not manufacture an external claim for it here.
        let supplied_claim_texts: Vec<String> = reference
            .claims
            .iter()
            .filter(|claim| !conveyor_blog::is_repository_document_reference(claim.locator.trim()))
            .map(|claim| claim.text.clone())
            .collect();
        let only_repository_claims =
            !reference.claims.is_empty() && supplied_claim_texts.is_empty();
        if !only_repository_claims
            && let Some(text) = conveyor_blog::evidence::missing_capture_claim_text(
                &supplied_claim_texts,
                &capture_body,
            )
        {
            let locator = url.clone().unwrap_or_else(|| "captured source".to_owned());
            effective_claims.push(ClaimIn { text, locator });
        }
        let mut claims = Vec::with_capacity(effective_claims.len());
        let mut reference_conveyor: Vec<ConveyorClaim> = reference
            .conveyor_claims
            .iter()
            .filter(|claim| !claim.text.trim().is_empty())
            .map(|claim| ConveyorClaim {
                text: claim.text.clone(),
                stable_id: None,
            })
            .collect();
        for claim in &effective_claims {
            if claim.locator.trim().is_empty() {
                return Err(bad(
                    "locator_missing",
                    format!(
                        "research source '{}' has a claim with no locator; §4 requires a section \
                         heading or ch./pp.",
                        reference.source_id
                    ),
                ));
            }
            // A repository-document locator (repository path or GitHub blob/raw URL) is not a
            // claim of the subscription source: attribute it to the repository artefact as a
            // conveyor claim, never as a `[[source.claim]]` the ledger forbids citing.
            if conveyor_blog::is_repository_document_reference(claim.locator.trim()) {
                reference_conveyor.push(ConveyorClaim {
                    text: claim.text.clone(),
                    stable_id: None,
                });
                continue;
            }
            // A locator's chapter/page spelling still fills the B04 chapter and page fields
            // (`ch. 4, pp. 1-2` -> chapters + pages), while the full locator is recorded in
            // `sections`. The claim stays the typed secondary the reference declares — never
            // relabelled primary — and carries the captured url so the ledger's secondary rules
            // see the same shape as a hand-written dossier.
            let (chapters, pages) = conveyor_blog::ledger::split_locator(&claim.locator);
            // A short external capture cannot back conveyor implementation detail: that belongs
            // to the repository design record, not to the captured published source.
            if conveyor_blog::evidence::claim_exceeds_capture(&claim.text, &capture_body) {
                let words = capture_body.split_whitespace().count();
                return Err(bad(
                    "claim_exceeds_capture",
                    format!(
                        "research source '{}' has a claim asserting conveyor implementation or design that its {words}-word capture does not contain; keep the source claim within the captured source and attribute conveyor detail to the repository design record (a conveyor claim with a repo_path artefact): {:?}",
                        reference.source_id, claim.text
                    ),
                ));
            }
            let unsupported =
                conveyor_blog::evidence::claim_unsupported_terms(&claim.text, &capture_body);
            if !unsupported.is_empty() {
                return Err(bad(
                    "claim_not_grounded_in_capture",
                    format!(
                        "research source '{}' claim asserts content its capture does not contain; unsupported terms: {}; rewrite the claim as a faithful paraphrase within the captured source text: {:?}",
                        reference.source_id,
                        unsupported.join(", "),
                        claim.text
                    ),
                ));
            }
            claims.push(SourceClaim {
                text: claim.text.clone(),
                chapters: chapters.unwrap_or_default(),
                pages,
                kind: Some(reference.kind.clone()),
                sections: Some(claim.locator.clone()),
                url: url.clone(),
                ..Default::default()
            });
        }

        let external_claim_texts: Vec<String> = claims
            .iter()
            .map(|claim| conveyor_blog::normalize(&claim.text))
            .collect();
        let has_external_claims = !claims.is_empty();
        research_conveyor_claims.extend(reference_conveyor.iter().cloned());
        research_sources.push(Source {
            id: reference.source_id.clone(),
            kind: Some(reference.kind.clone()),
            url,
            document_id,
            claim: claims,
        });

        // §5: every conveyor claim — one located in a repository path — must carry its dated
        // artefact in the same research reference. A missing artefact is refused here, before any
        // stable id is assigned or document written, so the review fact gate can never receive a
        // conveyor claim the dossier has no evidence for.
        for claim in reference
            .claims
            .iter()
            .chain(reference.conveyor_claims.iter())
        {
            let Some(path) = repository_locator_path(&claim.locator) else {
                continue;
            };
            let wanted = conveyor_blog::normalize(&claim.text);
            let covered = reference.artefacts.iter().any(|artefact| {
                artefact.kind == "repo_path"
                    && conveyor_blog::normalize(&artefact.claim) == wanted
                    && artefact_refs_repo_path(&artefact.reference, &path)
            });
            if !covered {
                if let Some(group) = brief_groups.iter().find(|group| group.path == path) {
                    let key = conveyor_blog::normalize(&claim.text);
                    let pending_key = (path.clone(), key);
                    let exists = pending_brief_claims.iter().any(|(text, pending_path, _)| {
                        pending_path == &pending_key.0
                            && conveyor_blog::normalize(text) == pending_key.1
                    });
                    if !exists {
                        let canonical_ref = canonical_repo_document_ref(
                            &group.repo,
                            &group.path,
                            group.pin.as_deref(),
                        );
                        pending_brief_claims.push((
                            claim.text.clone(),
                            path.clone(),
                            canonical_ref,
                        ));
                    }
                    continue;
                }
                return Err(bad(
                    "artefact_missing",
                    format!(
                        "research source '{}' has a claim located in repo path '{path}' with no \
                         matching repo_path artefact; §5 requires a dated artefact naming the \
                         claim (kind repo_path, ref '{path}', date YYYY-MM-DD)",
                        reference.source_id
                    ),
                ));
            }
        }

        // SOURCE-MAP: a conveyor code path is not a source. Every research source needs at least
        // one claim from the captured published source it names, not only repository-path claims.
        if !has_external_claims {
            return Err(bad(
                "source_misattributed",
                format!(
                    "research source '{}' has only conveyor repository-path claims; a source needs at least one claim from its captured published source (a section heading or capture URL locator), not a conveyor repository document",
                    reference.source_id
                ),
            ));
        }

        // B04 (§5): an artefact names one of this source's own claims by exact text, carries a kind
        // from the closed set, a non-empty ref and an ISO date. Refusing in the typed path names the
        // field before the merge assigns ids; `merged_rows` would only refuse the date, after the
        // document had been written.
        for (artefact_index, artefact) in reference.artefacts.iter().enumerate() {
            if !conveyor_blog::ARTEFACT_KINDS.contains(&artefact.kind.as_str()) {
                return Err(bad(
                    "artefact_kind_invalid",
                    format!(
                        "research source '{}' has an artefact kind '{}'; §5 accepts one of {}",
                        reference.source_id,
                        artefact.kind,
                        conveyor_blog::ARTEFACT_KINDS.join(", ")
                    ),
                ));
            }
            if artefact.reference.trim().is_empty() {
                return Err(bad(
                    "artefact_reference_missing",
                    format!(
                        "research source '{}' has an artefact with no ref; §5 requires a repo path, \
                         pull request, migration, metric or deployment",
                        reference.source_id
                    ),
                ));
            }
            if NaiveDate::parse_from_str(&artefact.date, "%Y-%m-%d").is_err() {
                return Err(bad(
                    "artefact_date_invalid",
                    format!(
                        "research source '{}' has an artefact dated '{}'; §5 requires YYYY-MM-DD",
                        reference.source_id, artefact.date
                    ),
                ));
            }
            let wanted = conveyor_blog::normalize(&artefact.claim);
            let claimed_locally = reference
                .claims
                .iter()
                .any(|claim| conveyor_blog::normalize(&claim.text) == wanted)
                || reference
                    .conveyor_claims
                    .iter()
                    .any(|claim| conveyor_blog::normalize(&claim.text) == wanted);
            if !claimed_locally {
                let available = reference
                    .claims
                    .iter()
                    .chain(reference.conveyor_claims.iter())
                    .map(|claim| format!("{:?}", claim.text))
                    .collect::<Vec<_>>();
                let available = if available.is_empty() {
                    "none".to_owned()
                } else {
                    available.join(", ")
                };
                return Err(bad(
                    "artefact_claim_unresolved",
                    format!(
                        "research source '{}' artefact[{artefact_index}] (kind {:?}, ref {:?}, date {:?}) names claim {:?}, which is not in its claims or conveyor_claims; declare the exact claim text in `claims` (captured external source, with a locator) or `conveyor_claims` (repository/conveyor design claim, with a repository-path locator); available claims: {available}",
                        reference.source_id,
                        artefact.kind,
                        artefact.reference,
                        artefact.date,
                        artefact.claim
                    ),
                ));
            }
            // Capture metadata belongs to an artefact whose claim is an external source claim;
            // a repository-path (conveyor) claim's artefact takes metadata from its own file.
            let note = if external_claim_texts.contains(&wanted) {
                conveyor_blog::annotate_note(artefact.note.as_deref(), &capture_metadata)
            } else {
                artefact.note.clone()
            };
            research_artefacts.push(Artefact {
                claim: artefact.claim.clone(),
                kind: Some(artefact.kind.clone()),
                reference: artefact.reference.clone(),
                date: artefact.date.clone(),
                note,
            });
        }

        for question in &reference.open_questions {
            if question.trim().is_empty() {
                return Err(bad(
                    "open_question_empty",
                    format!(
                        "research source '{}' carries an empty open question",
                        reference.source_id
                    ),
                ));
            }
            // A process-leak question (internal spec path, truncation, document-read note) is not a
            // content question: drop it deterministically so it never reaches the dossier prose.
            if conveyor_blog::claim_map::process_leak_reason(question).is_some() {
                continue;
            }
            let key = conveyor_blog::normalize(question);
            if seen_questions.iter().any(|seen| seen == &key) {
                return Err(bad(
                    "open_question_duplicate",
                    format!(
                        "research source '{}' repeats an open question; its content id must be \
                         unique",
                        reference.source_id
                    ),
                ));
            }
            seen_questions.push(key);
            research_questions.push(OpenQuestion {
                text: question.clone(),
            });
        }
    }
    for (claim_text, _path, canonical_ref) in pending_brief_claims {
        let date = brief_repo_observation_date(
            &brief_claim_dates,
            &conveyor_blog::CaptureMetadata::default(),
        );
        research_artefacts.push(Artefact {
            claim: claim_text,
            kind: Some("repo_path".to_owned()),
            reference: canonical_ref,
            date,
            note: None,
        });
    }
    if !research_sources.is_empty() || !research_conveyor_claims.is_empty() {
        dossiers.push(Dossier {
            source: research_sources,
            conveyor_claim: research_conveyor_claims,
            artefact: research_artefacts,
            open_question: research_questions,
            ..Default::default()
        });
    }

    // The caller's explicit meta becomes the first document's meta (merge takes the first) — and
    // every document's, so stable ids derive from the article slug rather than an empty one.
    if let Some(meta) = input.meta.clone() {
        if dossiers.is_empty() {
            dossiers.push(Dossier {
                meta,
                ..Default::default()
            });
        } else {
            for dossier in &mut dossiers {
                dossier.meta = meta.clone();
            }
        }
    }
    let dossiers =
        cover_brief_repo_artefacts_in_dossiers_tx(&mut *tx, &ctx, dossiers, &input.artefacts)
            .await?;
    let mut merged = merge(&dossiers);
    merged.dossier = enrich_capture_metadata(&mut *tx, &ctx, merged.dossier).await?;
    merged.dossier = enrich_repo_path_metadata(&mut *tx, &ctx, merged.dossier).await?;
    // The merged dossier the review certifies and publish ships must declare the effective RQ
    // stances its own evidence justifies (`blog.contract_build` downgrades design-only supports/
    // refutes to context); normalize `[meta].rqs` here so dossier and manifest always agree.
    conveyor_blog::evidence::normalize_dossier_rqs(&mut merged.dossier);
    let toml = merged
        .dossier
        .to_toml()
        .map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let (id, sha256) = dossier_identity(ctx.tenant, &toml);
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier {}", merged.dossier.meta.slug));
    // The document and the typed evidence rows are one transaction: a merge cannot leave the
    // document without its rows, or the rows without their document.
    write_dossier(&mut *tx, &ctx, id, &title, &toml, &sha256).await?;
    let (claims, artefacts, open_questions) = merged_rows(&merged.dossier)?;
    let dossier_id = id.to_string();
    blog_evidence::insert_merged_dossier_tx(
        &mut *tx,
        ctx.tenant,
        DossierIdentity {
            id: &dossier_id,
            slug: &merged.dossier.meta.slug,
            document_id: Some(id),
        },
        &sha256,
        &claims,
        &artefacts,
        &open_questions,
    )
    .await
    .map_err(|error| match error {
        BlogEvidenceError::UnresolvedClaim(stable_id) => bad(
            "artefact_unresolved",
            format!("artefact names claim '{stable_id}', which the merged dossier does not carry"),
        ),
        other => {
            tracing::error!(%other, "write the merged dossier's evidence rows");
            ActionError::internal()
        }
    })?;
    Ok(HandlerOutput::created(DossierMergeOut {
        dossier: DossierOut {
            document_id: id.to_string(),
            sha256,
            toml,
        },
        conflicts: merged
            .conflicts
            .into_iter()
            .map(|conflict| ConflictOut {
                stable_id: conflict.stable_id,
                field: conflict.field,
                values: conflict.values,
            })
            .collect(),
        stats: StatsOut {
            sources: merged.stats.sources,
            claims: merged.stats.claims,
            artefacts: merged.stats.artefacts,
            open_questions: merged.stats.open_questions,
            dropped: merged.stats.dropped,
        },
    }))
}

/// The three typed row families one merge writes, in a single value.
type MergedRows = (Vec<NewClaim>, Vec<NewArtefact>, Vec<NewOpenQuestion>);

/// Map a merged dossier to the typed evidence rows the store writes in the same transaction.
///
/// Claims keep their merge-assigned stable id; artefacts name that id; open questions get a
/// deterministic content id (`q` + the first 12 hex of the sha256 of the normalised text), the same
/// rule the claim id uses. An artefact whose ISO date does not parse is a typed refusal rather than
/// a row with a wrong date.
fn merged_rows(dossier: &Dossier) -> Result<MergedRows, ActionError> {
    let mut claims = Vec::new();
    let mut ordinal = 0i32;
    for source in &dossier.source {
        for claim in &source.claim {
            let Some(stable_id) = claim.stable_id.clone() else {
                // Merge assigns a stable id to every kept claim; a claim without one is not a merge
                // output and contributes no row.
                continue;
            };
            ordinal += 1;
            claims.push(NewClaim {
                stable_id,
                ordinal,
                claim_text: claim.text.clone(),
                source_id: Some(source.id.clone()),
                chapters: if claim.chapters.is_empty() {
                    None
                } else {
                    Some(vec![claim.chapters.clone()])
                },
                pages: claim.pages.clone(),
                quote: claim.quote.clone(),
                quote_page: claim.page.map(|page| page as i32),
            });
        }
    }

    for claim in &dossier.conveyor_claim {
        let Some(stable_id) = claim.stable_id.clone() else {
            continue;
        };
        ordinal += 1;
        claims.push(NewClaim {
            stable_id,
            ordinal,
            claim_text: claim.text.clone(),
            source_id: None,
            chapters: None,
            pages: None,
            quote: None,
            quote_page: None,
        });
    }

    let mut artefacts = Vec::with_capacity(dossier.artefact.len());
    for (artefact_index, artefact) in dossier.artefact.iter().enumerate() {
        let kind = artefact.kind.as_deref().map(str::trim).unwrap_or("");
        if !conveyor_blog::ARTEFACT_KINDS.contains(&kind) {
            return Err(bad(
                "artefact_kind_invalid",
                format!(
                    "artefact '{}' carries kind {kind:?}; §5 accepts one of {}",
                    artefact.reference,
                    conveyor_blog::ARTEFACT_KINDS.join(", ")
                ),
            ));
        }
        if artefact.reference.trim().is_empty() {
            return Err(bad(
                "artefact_reference_missing",
                format!(
                    "artefact for claim '{}' has no ref; §5 requires a repo path, pull request, migration, metric or deployment",
                    artefact.claim
                ),
            ));
        }
        let observed_date =
            NaiveDate::parse_from_str(&artefact.date, "%Y-%m-%d").map_err(|_| {
                bad(
                    "artefact_date_invalid",
                    format!(
                        "artefact '{}' carries date '{}', which is not YYYY-MM-DD",
                        artefact.reference, artefact.date
                    ),
                )
            })?;
        let resolved_claim = claims
            .iter()
            .find(|claim| {
                claim.stable_id == artefact.claim
                    || conveyor_blog::normalize(&claim.claim_text)
                        == conveyor_blog::normalize(&artefact.claim)
            })
            .map(|claim| claim.stable_id.clone());
        let Some(claim_stable_id) = resolved_claim else {
            return Err(bad(
                "artefact_claim_unresolved",
                format!(
                    "artefact[{artefact_index}] (kind {kind:?}, ref {:?}, date {:?}) names claim {:?}, which the merged dossier does not carry as a stable id or claim text; declare the claim in the research reference's `claims` or `conveyor_claims` or correct the artefact claim",
                    artefact.reference, artefact.date, artefact.claim
                ),
            ));
        };
        artefacts.push(NewArtefact {
            claim_stable_id,
            kind: kind.to_owned(),
            reference: artefact.reference.clone(),
            observed_date,
            note: artefact.note.clone(),
        });
    }

    let open_questions = dossier
        .open_question
        .iter()
        .map(|question| NewOpenQuestion {
            stable_id: format!(
                "q{}",
                &conveyor_blog::sha256_hex(conveyor_blog::normalize(&question.text).as_bytes())
                    [..12]
            ),
            question_text: question.text.clone(),
        })
        .collect();

    Ok((claims, artefacts, open_questions))
}

/// `blog.dossier_validate` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("anyOf" = [
    {
        "required": ["dossier"],
        "properties": {"dossier": {"required": ["document_id"]}}
    },
    {
        "required": ["dossier"],
        "properties": {"dossier": {"required": ["toml"]}}
    }
]))]
pub struct DossierValidateIn {
    /// The dossier.
    pub dossier: DossierRef,
    /// The ids `sources.toml` declares, when the caller has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources_registry: Option<Vec<String>>,
    /// Source ids the article cites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<Vec<String>>,
    /// Source ids the article's front matter declares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_sources: Option<Vec<String>>,
}

/// `blog.dossier_validate` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierValidateOut {
    /// True only when there are no errors.
    pub ok: bool,
    /// One entry per violation.
    pub errors: Value,
    /// Non-fatal observations.
    pub warnings: Vec<String>,
    /// The declared/cited/claimed relation.
    pub coverage: Value,
}

/// Validate a dossier; returns a verdict and never writes.
#[crate::action(
    name = "blog.dossier_validate",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_validate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierValidateIn,
) -> Result<HandlerOutput<DossierValidateOut>, ActionError> {
    let dossier = read_merged_dossier(&mut *tx, &ctx, &input.dossier).await?;
    let article = if input.citations.is_some() || input.declared_sources.is_some() {
        Some(ArticleCitations {
            citations: input.citations.unwrap_or_default(),
            declared_sources: input.declared_sources.unwrap_or_default(),
        })
    } else {
        None
    };
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: input.sources_registry.as_deref(),
        article,
    });
    Ok(HandlerOutput::ok(DossierValidateOut {
        ok: out.ok,
        errors: serde_json::to_value(&out.errors).unwrap_or(Value::Null),
        warnings: out.warnings,
        coverage: serde_json::to_value(&out.coverage).unwrap_or(Value::Null),
    }))
}

/// `blog.dossier_slice` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierSliceIn {
    /// The merged dossier (it must carry stable ids).
    pub dossier: DossierRef,
    /// The stable ids this step needs.
    pub claim_ids: Vec<String>,
    /// The beat the slice is for; `frontier` carries the open questions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beat: Option<String>,
    /// The title of the stored slice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `blog.dossier_slice` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierSliceOut {
    /// The stored slice document.
    pub dossier: DossierOut,
    /// The stable ids it carries.
    pub claim_ids: Vec<String>,
}

/// Return the minimal evidence a step needs, and store it as its own document.
#[crate::action(
    name = "blog.dossier_slice",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_slice(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierSliceIn,
) -> Result<HandlerOutput<DossierSliceOut>, ActionError> {
    let dossier = read_merged_dossier(&mut *tx, &ctx, &input.dossier).await?;
    let out =
        slice(&dossier, &input.claim_ids, input.beat.as_deref()).map_err(|error| match error {
            conveyor_blog::slice::SliceError::CoversWholeDossier => {
                bad("slice_covers_whole_dossier", error.to_string())
            }
            conveyor_blog::slice::SliceError::Unknown(id) => bad("slice_unknown_claim", id),
        })?;
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier slice {}", out.dossier.meta.slug));
    let dossier = store_slice(&mut *tx, &ctx, &out.dossier, title).await?;
    Ok(HandlerOutput::created(DossierSliceOut {
        dossier,
        claim_ids: out.claim_ids,
    }))
}

/// `blog.beat_slices` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BeatSlicesIn {
    /// The merged dossier (it must carry stable ids).
    pub dossier: DossierRef,
    /// The outline agent's return: the object `{outline, beat_claims}` or the model's JSON text
    /// for it. [`parse_object_or_text`] accepts both.
    pub outline_result: Value,
    /// The pinned vocabulary fetched before the research child; when present, model-produced
    /// manifest topics, evidence and roles are normalized against it before hand-off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocabulary: Option<conveyor_blog::Vocabulary>,
}

/// The manifest keys the outline planner proposes alongside the outline.
///
/// `blog.contract_build` validates these against the fetched vocabulary and the brief and merges
/// them into the `RenderContract` the authoring and review children consume. The struct lives
/// beside `blog.beat_slices` so the research child's hand-off carries the manifest keys durably.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ManifestSeed {
    /// `title:` — 10–60 chars after model-prose normalization, no colon suffix.
    pub title: String,
    /// `desc:` — the article description, normalized from model prose to 110–160 characters.
    pub description: String,
    /// `roles:` — comma-separated `role-id:relevance` pairs.
    pub roles: String,
    /// `topics:` — 2–5 comma-separated taxonomy topic ids.
    pub topics: String,
    /// `evidence:` — one taxonomy evidence id.
    pub evidence: String,
    /// `share-text:` — the standalone social copy, at most 200 chars after model-prose
    /// normalization.
    pub share_text: String,
}

/// The contract's model-prose character budgets, mirrored from `conveyor_blog::render`.
const TITLE_MIN_CHARS: usize = 10;
const TITLE_MAX_CHARS: usize = 60;
const DESCRIPTION_MIN_CHARS: usize = 110;
const DESCRIPTION_MAX_CHARS: usize = 160;
const SHARE_TEXT_MAX_CHARS: usize = 200;

/// Collapse model prose to one line and deterministically cut it to the contract's length cap.
///
/// The outline planner is a local model that does not count characters reliably, and these
/// manifest fields are model output, not user-authored brief text. Whitespace runs (including
/// newlines) become single spaces; a value above `max_chars` is trimmed at the last word boundary
/// that leaves at least `min_chars`, falling back to a hard cut at `max_chars` when no boundary
/// qualifies. A value already inside the cap is returned unchanged after whitespace collapse, so
/// boundary lengths stay byte-identical.
fn normalize_model_prose(raw: &str, min_chars: usize, max_chars: usize) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = collapsed.chars().collect();
    if chars.len() <= max_chars {
        return collapsed;
    }
    let cut = chars[..max_chars]
        .iter()
        .rposition(|ch| ch.is_whitespace())
        .filter(|&index| index >= min_chars)
        .unwrap_or(max_chars);
    let candidate: String = chars[..cut].iter().collect();
    let trimmed = candidate.trim_end();
    if trimmed.chars().count() >= min_chars {
        trimmed.to_owned()
    } else {
        chars[..max_chars]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_owned()
    }
}

/// Words that would leave an over-cap description cut dangling; dropped while the floor holds.
const DANGLING_DESCRIPTION_WORDS: [&str; 18] = [
    "a", "an", "and", "are", "as", "at", "but", "by", "for", "from", "in", "is", "of", "on", "or",
    "that", "the", "to",
];

/// Trailing separators left by a word-boundary cut; stripped only while the floor holds.
fn strip_trailing_separators(text: &str) -> &str {
    text.trim_end_matches(|ch: char| {
        ch.is_whitespace() || matches!(ch, ',' | ';' | ':' | '-' | '—' | '–')
    })
}

/// Clean a cut description prefix without crossing the 110-character floor or leaving a
/// trailing separator; `None` means the cut landed on a separator at the floor and the caller
/// must recut at the 160-character hard cap.
fn clean_description_prefix(base: &str) -> Option<String> {
    let mut trimmed = base.to_owned();
    loop {
        let without_separators = strip_trailing_separators(&trimmed);
        if without_separators.chars().count() < DESCRIPTION_MIN_CHARS {
            return None;
        }
        trimmed = without_separators.to_owned();
        let Some((prefix, last_word)) = trimmed.rsplit_once(' ') else {
            return Some(trimmed);
        };
        let word = last_word
            .trim_matches(|ch: char| !ch.is_alphanumeric())
            .to_ascii_lowercase();
        if !DANGLING_DESCRIPTION_WORDS.contains(&word.as_str()) {
            return Some(trimmed);
        }
        let candidate = prefix.trim_end();
        if candidate.chars().count() < DESCRIPTION_MIN_CHARS {
            return Some(trimmed);
        }
        trimmed = candidate.to_owned();
    }
}

/// Finish a clean description candidate with a sentence period when it fits inside the cap.
fn finish_description(mut trimmed: String) -> String {
    if !trimmed.ends_with(['.', '!', '?']) && trimmed.chars().count() < DESCRIPTION_MAX_CHARS {
        trimmed.push('.');
    }
    trimmed
}

/// Normalize a model-produced description to one line and the 110–160-character contract range.
fn normalize_description(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= DESCRIPTION_MAX_CHARS {
        return collapsed;
    }
    let base = normalize_model_prose(&collapsed, DESCRIPTION_MIN_CHARS, DESCRIPTION_MAX_CHARS);
    if let Some(cleaned) = clean_description_prefix(&base) {
        return finish_description(cleaned);
    }
    // The word-boundary cut left a separator at the floor; the hard cap at 160 gives a clean
    // prefix whenever the collapsed text carries non-separator content at the floor.
    let chars: Vec<char> = collapsed.chars().collect();
    let hard: String = chars[..DESCRIPTION_MAX_CHARS].iter().collect();
    let hard_clean = strip_trailing_separators(&hard);
    if hard_clean.chars().count() >= DESCRIPTION_MIN_CHARS {
        return finish_description(hard_clean.to_owned());
    }
    base
}

/// Split a model-supplied id into lowercase alphanumeric tokens, for deterministic alias matching
/// against the pinned taxonomy ids.
fn split_model_tokens(text: &str) -> Vec<&str> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect()
}

/// Normalize model-produced topics against the pinned taxonomy: keep exact allowed ids, map an
/// invented id to a deterministic token-overlap allowed topic when one shares a word, fill to the
/// two-topic floor from the sorted allowed set, and cap at five. Never emits an id outside
/// `allowed` when the taxonomy has at least two ids.
fn normalize_model_topics(raw: &str, allowed: &BTreeSet<String>) -> String {
    let mut kept: Vec<String> = Vec::new();
    for term in raw
        .split(',')
        .map(|term| term.trim().to_ascii_lowercase())
        .filter(|term| !term.is_empty())
    {
        if allowed.contains(&term) {
            if !kept.iter().any(|id| id == &term) {
                kept.push(term);
            }
            continue;
        }
        let tokens = split_model_tokens(&term);
        if let Some(matched) = allowed.iter().find(|candidate| {
            let candidate_tokens = split_model_tokens(candidate.as_str());
            tokens.iter().any(|token| candidate_tokens.contains(token))
        }) && !kept.iter().any(|id| id == matched)
        {
            kept.push(matched.clone());
        }
    }
    for candidate in allowed {
        if kept.len() >= 2 {
            break;
        }
        if !kept.iter().any(|id| id == candidate) {
            kept.push(candidate.clone());
        }
    }
    kept.truncate(5);
    kept.join(", ")
}

/// Normalize a model-produced evidence id against the pinned taxonomy: keep/repair with a
/// token-overlap allowed id, falling back to the conservative `hypothesis` id when the guess does
/// not resolve to any allowed evidence level.
fn normalize_model_evidence(raw: &str, allowed: &BTreeSet<String>) -> String {
    let term = raw.trim().to_ascii_lowercase();
    if allowed.contains(&term) {
        return term;
    }
    let tokens = split_model_tokens(&term);
    if let Some(matched) = allowed.iter().find(|candidate| {
        let candidate_tokens = split_model_tokens(candidate.as_str());
        tokens.iter().any(|token| candidate_tokens.contains(token))
    }) {
        return matched.clone();
    }
    if allowed.contains("hypothesis") {
        return "hypothesis".to_owned();
    }
    allowed.iter().next().cloned().unwrap_or(term)
}

/// Normalize model-produced `role-id:relevance` pairs against the pinned role map and taxonomy:
/// keep valid role ids (deduplicating), repair an unknown relevance to `context` when allowed,
/// fall back to one `principal-member:context` pair when no pair survives, and downgrade primary
/// rows past the three-primary cap to `secondary` when that relevance is allowed.
fn normalize_model_roles(
    raw: &str,
    roles: &BTreeSet<String>,
    relevance: &BTreeSet<String>,
) -> String {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for entry in raw.split(',') {
        let Some((id, rel)) = entry.split_once(':') else {
            continue;
        };
        let id = id.trim().to_ascii_lowercase();
        let rel = rel.trim().to_ascii_lowercase();
        if !roles.contains(&id) || pairs.iter().any(|(seen, _)| seen == &id) {
            continue;
        }
        let rel = if relevance.contains(&rel) {
            rel
        } else if relevance.contains("context") {
            "context".to_owned()
        } else if let Some(first) = relevance.iter().next() {
            first.clone()
        } else {
            continue;
        };
        pairs.push((id, rel));
    }
    if pairs.is_empty() {
        let fallback_role = if roles.contains("principal-member") {
            Some("principal-member".to_owned())
        } else {
            roles.iter().next().cloned()
        };
        let fallback_relevance = if relevance.contains("context") {
            Some("context".to_owned())
        } else {
            relevance.iter().next().cloned()
        };
        if let (Some(id), Some(rel)) = (fallback_role, fallback_relevance) {
            pairs.push((id, rel));
        }
    }
    let mut primaries = 0usize;
    for (_, rel) in &mut pairs {
        if rel != "primary" {
            continue;
        }
        if primaries < 3 {
            primaries += 1;
            continue;
        }
        if relevance.contains("secondary") {
            *rel = "secondary".to_owned();
        } else if relevance.contains("context") {
            *rel = "context".to_owned();
        }
    }
    pairs
        .into_iter()
        .map(|(id, rel)| format!("{id}:{rel}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl ManifestSeed {
    /// Normalize the model-produced prose fields to their contract character budgets.
    fn normalized(&self) -> Self {
        Self {
            title: normalize_model_prose(&self.title, TITLE_MIN_CHARS, TITLE_MAX_CHARS),
            description: normalize_description(&self.description),
            roles: self.roles.clone(),
            topics: self.topics.clone(),
            evidence: self.evidence.clone(),
            share_text: normalize_model_prose(&self.share_text, 0, SHARE_TEXT_MAX_CHARS),
        }
    }

    /// Normalize model-produced vocabulary fields (`topics`, `evidence`, `roles`) against the
    /// pinned vocabulary. The brief's `audience` is caller input, not model output; it is validated
    /// against the same taxonomy at `blog.start` and `blog.contract_build`.
    fn normalized_to_vocabulary(&self, vocabulary: &conveyor_blog::Vocabulary) -> Self {
        Self {
            title: self.title.clone(),
            description: self.description.clone(),
            roles: normalize_model_roles(
                &self.roles,
                &vocabulary.roles,
                &vocabulary.taxonomy.relevance,
            ),
            topics: normalize_model_topics(&self.topics, &vocabulary.taxonomy.topics),
            evidence: normalize_model_evidence(&self.evidence, &vocabulary.taxonomy.evidence),
            share_text: self.share_text.clone(),
        }
    }
}

/// The outline agent's return, decoded: the approved outline, the beat→claim-id map and,
/// optionally, the manifest keys `blog.contract_build` needs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct OutlineResult {
    /// The approved outline text, echoed in the output.
    outline: String,
    /// The stable claim ids each beat may see.
    beat_claims: BTreeMap<String, Vec<String>>,
    /// The manifest keys the outline planner proposed (absent in the older hand-fed callers).
    #[serde(default)]
    manifest: Option<ManifestSeed>,
}

/// One captured evidence document the merged dossier rests on, exposed in the research child's
/// hand-off so `blog.publish` can carry its Markdown, sidecar and index row in the publish PR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CaptureOut {
    /// The stored capture document id.
    pub document_id: String,
    /// The captured page URL.
    pub url: String,
    /// When the page was fetched (RFC 3339 UTC).
    pub fetched_at: String,
    /// The capture document title.
    pub title: String,
    /// The sha256 of the captured Markdown bytes, lowercase hex.
    pub text_sha256: String,
}

/// `blog.beat_slices` output: one stored slice per beat, the map `blog.framings_plan` takes, the
/// merged dossier, its captures and the outline as the research child's final hand-off.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BeatSlicesOut {
    /// One stored slice document id per beat, in deterministic (BTree) order.
    pub beat_slices: BTreeMap<String, String>,
    /// The claim ids each beat's slice carries, in deterministic (BTree) order.
    pub claim_ids: BTreeMap<String, Vec<String>>,
    /// The merged dossier the slices were drawn from.
    pub dossier: DossierOut,
    /// The captured evidence documents the dossier names, in source order.
    #[serde(default)]
    pub captures: Vec<CaptureOut>,
    /// The latest evidence observation date (`YYYY-MM-DD`) across the merged dossier's artefact
    /// dates and the captures' `fetched_at` date prefixes; null when the dossier records none.
    ///
    /// `blog.contract_build` consumes this so a stale planned `published` date copied from an
    /// earlier run cannot precede evidence this run actually recorded.
    pub latest_evidence_date: Option<String>,
    /// The approved outline, passed through untouched.
    pub outline: String,
    /// The manifest keys the outline planner proposed, when it returned them.
    #[serde(default)]
    pub manifest: Option<ManifestSeed>,
}

/// Normalize model-produced `beat_claims` to the four mandatory core beats and every remaining
/// article beat.
///
/// The outline planner is a local model: it may omit a mandatory core key or leave it empty even
/// though its outline prose and the dossier's stable claim ids are usable. Unknown beat keys and
/// unknown claim ids are refused before this repair. For each missing core beat (absent or empty),
/// allocate the first dossier claim id not already used by any beat, falling back to the first
/// dossier claim id when every id is already used, in [`conveyor_workflow::blog::CORE_BEATS`]
/// order. A missing core beat with blank outline prose, or a dossier with no claims, refuses
/// `missing_core_beat` because there is no usable outline or evidence to derive from.
///
/// Every other `DRAFT_BEATS` beat the outline omitted or left empty (`evidence`, `action`, and
/// `classical` when absent) is derived deterministically from the dossier so every article beat
/// receives a minimal slice: `evidence` prefers the conveyor artefact claims, `action` and
/// `classical` prefer the external source claims, and the selection never covers the whole
/// dossier.
fn normalize_beat_claims(
    outline: &mut OutlineResult,
    dossier: &Dossier,
) -> Result<(), ActionError> {
    let dossier_claim_ids = conveyor_blog::slice::claim_ids(dossier);
    if let Some(unknown) = outline
        .beat_claims
        .values()
        .flat_map(|ids| ids.iter())
        .find(|id| !dossier_claim_ids.contains(*id))
    {
        return Err(bad("slice_unknown_claim", unknown.clone()));
    }
    let missing: Vec<&str> = conveyor_workflow::blog::CORE_BEATS
        .iter()
        .copied()
        .filter(|beat| outline.beat_claims.get(*beat).is_none_or(Vec::is_empty))
        .collect();
    if !missing.is_empty() {
        if outline.outline.trim().is_empty() {
            return Err(bad(
                "missing_core_beat",
                format!(
                    "core beats {missing:?} need at least one claim id and the outline is empty"
                ),
            ));
        }
        if dossier_claim_ids.is_empty() {
            return Err(bad(
                "missing_core_beat",
                format!(
                    "core beats {missing:?} need at least one claim id but the dossier carries none"
                ),
            ));
        }
    }
    let mut used: Vec<String> = outline
        .beat_claims
        .values()
        .flat_map(|ids| ids.iter().cloned())
        .collect();
    for beat in conveyor_workflow::blog::CORE_BEATS {
        let needs = outline.beat_claims.get(beat).is_none_or(Vec::is_empty);
        if !needs {
            continue;
        }
        let chosen = dossier_claim_ids
            .iter()
            .find(|id| !used.contains(id))
            .or_else(|| dossier_claim_ids.first())
            .cloned()
            .expect("the dossier claim list is non-empty");
        outline
            .beat_claims
            .insert(beat.to_owned(), vec![chosen.clone()]);
        used.push(chosen);
    }
    for beat in conveyor_workflow::blog::DRAFT_BEATS {
        if outline
            .beat_claims
            .get(beat)
            .is_some_and(|ids| !ids.is_empty())
        {
            continue;
        }
        let derived = derived_claim_ids(dossier, beat, &used);
        if derived.is_empty() {
            continue;
        }
        used.extend(derived.iter().cloned());
        outline.beat_claims.insert(beat.to_owned(), derived);
    }
    Ok(())
}

/// Slice a merged dossier once per beat from an explicit beat→claim-id map.
///
/// The core beats (`claim`, `transfer`, `mechanism`, `frontier`) are mandatory and must each name
/// at least one claim id; every other article beat (`classical`, `evidence`, `action`) is derived
/// deterministically from the dossier when the outline omitted it or left its list empty, so every
/// `DRAFT_BEATS` beat gets a minimal slice. Every beat must be one of
/// [`conveyor_workflow::blog::DRAFT_BEATS`]. Because the outline planner is a model, a usable
/// outline whose `beat_claims` omits or empties a core beat is repaired deterministically from
/// unused dossier claim ids before slicing, and when the pinned vocabulary is supplied the
/// model-produced manifest topics/evidence/roles are normalized against it; an unusable outline is
/// refused `missing_core_beat`.
///
/// A beat slice is a strict subset of the dossier: [`conveyor_blog::slice::slice`] refuses a
/// selection that covers every claim, so no writer is ever handed the whole dossier as its beat.
/// Every slice is validated before any slice document is stored.
///
/// Refusals: `outline_unreadable` (the outline result is neither the object nor JSON text for it),
/// `unknown_beat`, `missing_core_beat`, `slice_unknown_claim` and `slice_covers_whole_dossier`.
#[crate::action(
    name = "blog.beat_slices",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_beat_slices(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BeatSlicesIn,
) -> Result<HandlerOutput<BeatSlicesOut>, ActionError> {
    // A post-agent action: the outline agent returns JSON text, a hand-fed caller an object.
    let mut outline =
        parse_object_or_text::<OutlineResult>(&input.outline_result, "outline_result")
            .map_err(|error| bad("outline_unreadable", error.detail))?;
    // The outline planner is a model: normalize its prose manifest lengths and, when the pinned
    // vocabulary is supplied, its vocabulary fields before handing the manifest to the parent
    // process and `blog.contract_build`.
    if let Some(manifest) = outline.manifest.take() {
        let normalized = manifest.normalized();
        outline.manifest = Some(match input.vocabulary.as_ref() {
            Some(vocabulary) => normalized.normalized_to_vocabulary(vocabulary),
            None => normalized,
        });
    }
    for beat in outline.beat_claims.keys() {
        if !conveyor_workflow::blog::DRAFT_BEATS.contains(&beat.as_str()) {
            return Err(bad(
                "unknown_beat",
                format!(
                    "beat {beat:?} is not one of {:?}",
                    conveyor_workflow::blog::DRAFT_BEATS
                ),
            ));
        }
    }

    // The bytes identify the merged dossier; the same content-addressed id and hash are echoed in
    // the hand-off so the parent can carry the dossier the slices were drawn from.
    let merged_toml = read_dossier_text(&mut *tx, &ctx, &input.dossier).await?;
    let (dossier_id, dossier_sha256) = dossier_identity(ctx.tenant, &merged_toml);
    let dossier = read_merged_dossier(&mut *tx, &ctx, &input.dossier).await?;
    // The model-proposed evidence level is capped at what the dossier's metadata actually
    // justifies; design-only evidence cannot be `demonstrated` or `measured`.
    if let Some(manifest) = outline.manifest.as_mut() {
        manifest.evidence =
            conveyor_blog::evidence::effective_evidence_level(&manifest.evidence, &dossier);
    }
    normalize_beat_claims(&mut outline, &dossier)?;
    let captures = capture_summaries(&mut *tx, &ctx, &dossier).await?;
    let mut latest_evidence: Option<NaiveDate> = None;
    for artefact in &dossier.artefact {
        if let Ok(date) = NaiveDate::parse_from_str(artefact.date.trim(), "%Y-%m-%d") {
            latest_evidence = Some(latest_evidence.map_or(date, |current| current.max(date)));
        }
    }
    for capture in &captures {
        if let Some(date) = iso_date_prefix(&capture.fetched_at) {
            latest_evidence = Some(latest_evidence.map_or(date, |current| current.max(date)));
        }
    }
    let latest_evidence_date = latest_evidence.map(|date| date.format("%Y-%m-%d").to_string());

    // Validate and build every slice before storing any document: a refusal (for example a beat
    // covering the whole dossier) must leave the tenant with no new slice document.
    let mut sliced_beats: Vec<(String, conveyor_blog::slice::SliceOutput)> = Vec::new();
    for (beat, ids) in &outline.beat_claims {
        if ids.is_empty() {
            // An optional beat with no claim ids is skipped; a core beat was repaired or refused.
            continue;
        }
        let sliced = slice(&dossier, ids, Some(beat)).map_err(|error| match error {
            conveyor_blog::slice::SliceError::CoversWholeDossier => {
                bad("slice_covers_whole_dossier", error.to_string())
            }
            conveyor_blog::slice::SliceError::Unknown(id) => bad("slice_unknown_claim", id),
        })?;
        sliced_beats.push((beat.clone(), sliced));
    }
    let mut beat_slices = BTreeMap::new();
    let mut claim_ids = BTreeMap::new();
    for (beat, sliced) in sliced_beats {
        let title = format!("dossier slice {} {beat}", sliced.dossier.meta.slug);
        let stored = store_slice(&mut *tx, &ctx, &sliced.dossier, title).await?;
        beat_slices.insert(beat.clone(), stored.document_id);
        claim_ids.insert(beat, sliced.claim_ids);
    }

    Ok(HandlerOutput::created(BeatSlicesOut {
        beat_slices,
        claim_ids,
        dossier: DossierOut {
            document_id: dossier_id.to_string(),
            sha256: dossier_sha256,
            toml: merged_toml,
        },
        captures,
        latest_evidence_date,
        outline: outline.outline,
        manifest: outline.manifest,
    }))
}

/// The leading `YYYY-MM-DD` date of a timestamp string, when it parses.
fn iso_date_prefix(value: &str) -> Option<NaiveDate> {
    let trimmed = value.trim();
    let candidate = trimmed.get(..10).unwrap_or(trimmed);
    NaiveDate::parse_from_str(candidate, "%Y-%m-%d").ok()
}

/// The capture metadata for every source in `dossier` that names a stored capture document.
async fn capture_summaries(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    dossier: &Dossier,
) -> Result<Vec<CaptureOut>, ActionError> {
    let mut captures: Vec<CaptureOut> = Vec::new();
    for source in &dossier.source {
        let Some(document_id) = source.document_id.as_deref() else {
            continue;
        };
        if captures.iter().any(|item| item.document_id == document_id) {
            continue;
        }
        let id = Uuid::parse_str(document_id).map_err(|error| {
            bad(
                "capture_document_invalid",
                format!(
                    "source '{}' names capture document {document_id:?}, which is not a UUID: {error}",
                    source.id
                ),
            )
        })?;
        let document = get_document_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the capture document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                bad(
                    "source_uncaptured",
                    format!(
                        "source '{}' names capture document {document_id}, which does not exist in the tenant",
                        source.id
                    ),
                )
            })?;
        let Some(url) = source
            .url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                document
                    .external_ref
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            })
            .or_else(|| {
                document
                    .meta
                    .get("url")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            })
        else {
            // A capture document stored with no URL (e.g. a plain `documents.create` fixture)
            // cannot become an index row; it stays out of the publish capture list rather than
            // refusing the research hand-off.
            continue;
        };
        let body = document.body.clone().unwrap_or_default();
        let text_sha256 = document
            .meta
            .get("text_sha256")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| document.content_hash.clone())
            .unwrap_or_else(|| conveyor_blog::sha256_hex(body.as_bytes()));
        let fetched_at = document
            .meta
            .get("fetched_at")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| document.created_at.format("%Y-%m-%dT%H:%M:%SZ").to_string());
        let title = if document.title.trim().is_empty() {
            url.clone()
        } else {
            document.title.clone()
        };
        captures.push(CaptureOut {
            document_id: document_id.to_owned(),
            url,
            fetched_at,
            title,
            text_sha256,
        });
    }
    Ok(captures)
}

/// `blog.claims_query` input. Every filter is optional and they compose.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimsQueryIn {
    /// One claim's deterministic stable id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_id: Option<String>,
    /// The source the claim cites, across every dossier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// An article the claim is placed in, through `blog_article_evidence`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub article_slug: Option<String>,
    /// A `blog_artefact.kind` one of the claim's artefacts carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Lower bound on `created_at`, as RFC 3339.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Join each claim's artefacts into its row.
    #[serde(default)]
    pub include_artefacts: bool,
    /// Join the latest review of the claim's dossier into its row.
    #[serde(default)]
    pub include_review: bool,
}

/// One claim row as `blog.claims_query` returns it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ClaimRowOut {
    /// Row id.
    pub id: Uuid,
    /// The content-addressed dossier id.
    pub dossier_id: String,
    /// The human article slug.
    pub dossier_slug: String,
    /// The dossier bytes that first wrote the row.
    pub dossier_sha256: String,
    /// The stored export document, when one was written.
    pub document_id: Option<Uuid>,
    /// The deterministic content id.
    pub stable_id: String,
    /// The claim's position in the merged dossier.
    pub ordinal: i32,
    /// The claim text.
    pub claim_text: String,
    /// The resolved source id; `None` is a conveyor claim.
    pub source_id: Option<String>,
    /// The source's chapter(s).
    pub chapters: Option<Vec<String>>,
    /// The cited span.
    pub pages: Option<String>,
    /// The quote, when present.
    pub quote: Option<String>,
    /// The quote's page.
    pub quote_page: Option<i32>,
    /// When the row was written, RFC 3339.
    pub created_at: String,
}

/// One artefact row as `blog.claims_query` returns it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ArtefactRowOut {
    /// Row id.
    pub id: Uuid,
    /// The claim the artefact evidences.
    pub claim_id: Uuid,
    /// One of the five artefact kinds.
    pub kind: String,
    /// The dated reference.
    #[serde(rename = "ref")]
    pub reference: String,
    /// When the artefact was observed, `YYYY-MM-DD`.
    pub observed_date: String,
    /// An optional note.
    pub note: Option<String>,
    /// When the row was written, RFC 3339.
    pub created_at: String,
}

/// One review row as `blog.claims_query` returns it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReviewRowOut {
    /// Row id.
    pub id: Uuid,
    /// The content-addressed dossier id.
    pub dossier_id: String,
    /// The article reviewed.
    pub article_slug: String,
    /// The checklist version applied.
    pub checklist_version: String,
    /// The exact dossier bytes reviewed.
    pub dossier_sha256: String,
    /// Who reviewed.
    pub reviewer: String,
    /// `pass` | `fail` | `waived`.
    pub verdict: String,
    /// Per §13 row: check, verdict, evidence.
    pub findings: Value,
    /// When the row was written, RFC 3339.
    pub created_at: String,
}

/// One claim with its joined artefacts and review.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ClaimQueryRowOut {
    /// The claim.
    pub claim: ClaimRowOut,
    /// The claim's artefacts, when `include_artefacts` was set.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub artefacts: Vec<ArtefactRowOut>,
    /// The latest review of the claim's dossier, when `include_review` was set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewRowOut>,
}

/// `blog.claims_query` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ClaimsQueryOut {
    /// How many claims matched.
    pub count: usize,
    /// The matched claims, in `(dossier_id, ordinal, stable_id)` order.
    pub claims: Vec<ClaimQueryRowOut>,
}

impl From<&blog_evidence::ClaimRow> for ClaimRowOut {
    fn from(row: &blog_evidence::ClaimRow) -> Self {
        Self {
            id: row.id,
            dossier_id: row.dossier_id.clone(),
            dossier_slug: row.dossier_slug.clone(),
            dossier_sha256: row.dossier_sha256.clone(),
            document_id: row.document_id,
            stable_id: row.stable_id.clone(),
            ordinal: row.ordinal,
            claim_text: row.claim_text.clone(),
            source_id: row.source_id.clone(),
            chapters: row.chapters.clone(),
            pages: row.pages.clone(),
            quote: row.quote.clone(),
            quote_page: row.quote_page,
            created_at: row.created_at.to_rfc3339(),
        }
    }
}

impl From<&blog_evidence::ArtefactRow> for ArtefactRowOut {
    fn from(row: &blog_evidence::ArtefactRow) -> Self {
        Self {
            id: row.id,
            claim_id: row.claim_id,
            kind: row.kind.clone(),
            reference: row.reference.clone(),
            observed_date: row.observed_date.format("%Y-%m-%d").to_string(),
            note: row.note.clone(),
            created_at: row.created_at.to_rfc3339(),
        }
    }
}

impl From<&blog_evidence::ReviewRow> for ReviewRowOut {
    fn from(row: &blog_evidence::ReviewRow) -> Self {
        Self {
            id: row.id,
            dossier_id: row.dossier_id.clone(),
            article_slug: row.article_slug.clone(),
            checklist_version: row.checklist_version.clone(),
            dossier_sha256: row.dossier_sha256.clone(),
            reviewer: row.reviewer.clone(),
            verdict: row.verdict.clone(),
            findings: row.findings.clone(),
            created_at: row.created_at.to_rfc3339(),
        }
    }
}

impl From<&blog_evidence::ClaimQueryRow> for ClaimQueryRowOut {
    fn from(row: &blog_evidence::ClaimQueryRow) -> Self {
        Self {
            claim: ClaimRowOut::from(&row.claim),
            artefacts: row.artefacts.iter().map(ArtefactRowOut::from).collect(),
            review: row.review.as_ref().map(ReviewRowOut::from),
        }
    }
}

/// Query this tenant's claims across dossiers, with optional artefact and review joins.
#[crate::action(
    name = "blog.claims_query",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_claims_query(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimsQueryIn,
) -> Result<HandlerOutput<ClaimsQueryOut>, ActionError> {
    let since = match input.since.as_deref() {
        Some(text) => Some(
            chrono::DateTime::parse_from_rfc3339(text)
                .map_err(|error| {
                    bad(
                        "since_invalid",
                        format!("since {text:?} is not RFC 3339: {error}"),
                    )
                })?
                .with_timezone(&chrono::Utc),
        ),
        None => None,
    };
    let filter = blog_evidence::ClaimsQueryFilter {
        stable_id: input.stable_id,
        source_id: input.source_id,
        article_slug: input.article_slug,
        kind: input.kind,
        since,
        include_artefacts: input.include_artefacts,
        include_review: input.include_review,
    };
    let rows = blog_evidence::claims_query_tx(&mut *tx, ctx.tenant, &filter)
        .await
        .map_err(|error| {
            tracing::error!(%error, "query the blog claims");
            ActionError::internal()
        })?;
    let claims: Vec<ClaimQueryRowOut> = rows.iter().map(ClaimQueryRowOut::from).collect();
    Ok(HandlerOutput::ok(ClaimsQueryOut {
        count: claims.len(),
        claims,
    }))
}

/// `blog.dossier_export` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierExportIn {
    /// The article's identity.
    pub meta: Meta,
    /// The claim rows, each with its source id.
    pub claims: Vec<ExportClaimIn>,
    /// The artefact rows.
    #[serde(default)]
    pub artefacts: Vec<Artefact>,
    /// The open-question rows.
    #[serde(default)]
    pub open_questions: Vec<OpenQuestion>,
    /// The title of the stored export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// One claim row with its source id.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportClaimIn {
    /// The source the claim belongs to.
    pub source_id: String,
    /// The claim.
    pub claim: SourceClaim,
}

/// Export typed rows as the site's dossier TOML and store it.
#[crate::action(
    name = "blog.dossier_export",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_export(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierExportIn,
) -> Result<HandlerOutput<DossierOut>, ActionError> {
    let rows = ExportRows {
        meta: input.meta,
        claims: input
            .claims
            .into_iter()
            .map(|row| ExportClaim {
                source_id: row.source_id,
                claim: row.claim,
            })
            .collect(),
        artefacts: input.artefacts,
        open_questions: input.open_questions,
    };
    let toml = export(&rows).map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let (id, sha256) = dossier_identity(ctx.tenant, &toml);
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier export {}", rows.meta.slug));
    write_dossier(&mut *tx, &ctx, id, &title, &toml, &sha256).await?;
    Ok(HandlerOutput::created(DossierOut {
        document_id: id.to_string(),
        sha256,
        toml,
    }))
}
// ── B05 (#1717): the divergent-authoring tools ─────────────────────────────────────────────

/// `blog.framings_plan`: one to five framings and the beat-to-slice map, or NEEDS-SPLIT.
#[crate::action(
    name = "blog.framings_plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_framings_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: conveyor_workflow::blog::FramingsPlanIn,
) -> Result<conveyor_workflow::blog::FramingsPlanResult, ActionError> {
    let mut result = conveyor_workflow::blog::framings_plan(&input);
    // B05's presence check is key-only. R04 resolves every beat slice id through the documents
    // store before the plan is returned, so an id naming no stored document blocks the run here
    // instead of reaching writer A as an empty prompt. The `framings.ok` condition gates every
    // writer on the `plan` kind, so a refusal returns no plan and no writer starts. The stored
    // slice body is carried per beat as `slice_texts` so the writer and synthesiser prompts render
    // the evidence the model must cite, not only opaque document ids.
    if let conveyor_workflow::blog::FramingsPlanResult::Plan { plan } = &mut result {
        let mut slice_texts: std::collections::BTreeMap<String, String> =
            conveyor_workflow::blog::DRAFT_BEATS
                .iter()
                .map(|beat| ((*beat).to_owned(), String::new()))
                .collect();
        for (beat, slice_id) in &plan.beat_slices {
            let Ok(document_id) = Uuid::parse_str(slice_id.trim()) else {
                return Err(unresolved_slice(beat, slice_id));
            };
            let stored = get_document_tx(&mut *tx, ctx.tenant, document_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "blog.framings_plan: resolve a beat slice");
                    ActionError::internal()
                })?;
            let Some(stored) = stored else {
                return Err(unresolved_slice(beat, slice_id));
            };
            // An uploaded document (`documents.create`) keeps its bytes in the object store
            // with `body` NULL, while a composed document has an inline body. Resolve the text
            // from whichever storage shape the slice was stored in.
            let text = match stored.body {
                Some(text) => text,
                None => {
                    let loaded = crate::documents::actions::fetch_bytes(
                        &mut *tx,
                        ctx.tenant,
                        document_id,
                        "blog.framings_plan",
                    )
                    .await
                    .map_err(|error| {
                        if error.status == 404 {
                            slice_without_text(beat, slice_id)
                        } else {
                            tracing::error!(
                                beat,
                                code = error.code,
                                detail = error.detail,
                                "blog.framings_plan: read a beat slice body"
                            );
                            error
                        }
                    })?;
                    String::from_utf8(loaded.bytes)
                        .map_err(|_| slice_without_text(beat, slice_id))?
                }
            };
            slice_texts.insert(beat.clone(), text);
        }
        plan.slice_texts = slice_texts;
    }
    Ok(result)
}

/// A beat slice stored without readable UTF-8 text. The field is the beat, so the refusal says
/// which beat failed as well as which id.
fn slice_without_text(beat: &str, slice_id: &str) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: beat.to_owned(),
        code: "slice_unresolved".to_owned(),
        detail: format!("beat '{beat}' slice '{slice_id}' is stored without a readable text body"),
    }])
}

/// A beat slice id that names no document stored in the tenant. The field is the beat, so the
/// refusal says which beat failed as well as which id.
fn unresolved_slice(beat: &str, slice_id: &str) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: beat.to_owned(),
        code: "slice_unresolved".to_owned(),
        detail: format!(
            "beat '{beat}' names slice '{slice_id}', which is not a document stored in the tenant"
        ),
    }])
}

/// `blog.check_merge_plan`: the deterministic boundary/falsifier/beat-assignment guard.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckMergePlanIn {
    /// The judge's verdict: the `Judgement` object, or the model's JSON text for it (the
    /// production `{{nodes.judge.output.output}}` string). [`parse_object_or_text`] accepts both.
    pub judgement: serde_json::Value,
    /// The collected cores the judge ranked. Each is a loop iteration's terminal output, which is
    /// `{"output": <ArgumentCore>}`; [`unwrap_core`] accepts either the wrapper or a bare core.
    pub cores: Vec<serde_json::Value>,
    /// The planned framing seeds the writer loop ran against (`{{steps.1.output.plan.seeds}}`).
    /// When present, each collected core's identity is repaired from the seed of its writer
    /// invocation before the guard runs, so a local model's slug/letter confusion cannot turn
    /// every selected slot into `slot_unknown`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Vec<conveyor_workflow::blog::FramingSlot>>,
}

#[crate::action(
    name = "blog.check_merge_plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_check_merge_plan(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: CheckMergePlanIn,
) -> Result<conveyor_workflow::blog::MergeGuardResult, ActionError> {
    let cores = unwrap_cores(&input.cores, input.plan.as_deref())?;
    let judgement: conveyor_workflow::blog::Judgement =
        parse_object_or_text(&input.judgement, "judgement")?;
    Ok(conveyor_workflow::blog::check_merge_plan(
        &judgement, &cores,
    ))
}

/// One loop iteration's terminal output is `{"output": "<model text>"}`, where the model text is
/// JSON, possibly fenced or surrounded by prose. Accept that wrapper (extracting the object with
/// the shared strict extractor) or a bare argument core / object (`from_value`), so the merge
/// guard and the composer see the cores whether or not a caller pre-unwrapped them. A
/// deserialization failure is `invalid_core`.
fn unwrap_core(
    value: &serde_json::Value,
) -> Result<conveyor_workflow::blog::ArgumentCore, ActionError> {
    let inner = value.get("output").unwrap_or(value);
    let parsed: Result<conveyor_workflow::blog::ArgumentCore, String> = match inner {
        serde_json::Value::String(text) => conveyor_blog::model_output::extract_json_object(text)
            .map_err(|error| error.to_string())
            .and_then(|value| serde_json::from_value(value).map_err(|error| error.to_string())),
        other => serde_json::from_value(other.clone()).map_err(|error| error.to_string()),
    };
    parsed.map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "cores".to_owned(),
            code: "invalid_core".to_owned(),
            detail: format!("a collected core did not deserialize: {error}"),
        }])
    })
}

/// Parse every collected core and, when the planned seeds are supplied, repair each core's
/// `slot`/`framing` identity from the seed of its writer invocation. An unrecoverable identity
/// (count mismatch or a core naming another planned seed) is a typed `invalid_input` refusal in
/// the `cores` field with the repair code (`core_plan_mismatch` / `core_identity_conflict`).
fn unwrap_cores(
    values: &[serde_json::Value],
    plan: Option<&[conveyor_workflow::blog::FramingSlot]>,
) -> Result<Vec<conveyor_workflow::blog::ArgumentCore>, ActionError> {
    let mut cores = values
        .iter()
        .map(unwrap_core)
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(seeds) = plan {
        conveyor_workflow::blog::normalize_core_identities(&mut cores, seeds).map_err(|error| {
            ActionError::invalid_input(vec![FieldError {
                field: "cores".to_owned(),
                code: error.code.to_owned(),
                detail: error.detail,
            }])
        })?;
    }
    Ok(cores)
}

/// `blog.cores_compose`: the N collected cores and the rubric, composed into one judge prompt under
/// the judge-prompt budget. An over-budget composition is refused `prompt_over_budget`, and the
/// `judge` node downstream never starts.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComposeCoresIn {
    /// The collected cores, each `{"output": <ArgumentCore>}` (the loop's `outputs`).
    pub cores: Vec<serde_json::Value>,
    /// The planned framing seeds the writer loop ran against (`{{steps.1.output.plan.seeds}}`).
    /// When present, each collected core's identity is repaired from the seed of its writer
    /// invocation before composition, so the judge prompt names the planned slots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Vec<conveyor_workflow::blog::FramingSlot>>,
    /// The rubric guidance prepended to every judge prompt.
    #[serde(default)]
    pub rubric: String,
}

/// The composer's output: one judge prompt in iteration order.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct ComposeCoresOut {
    /// The composed judge prompt.
    pub prompt: String,
}

#[crate::action(
    name = "blog.cores_compose",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_cores_compose(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ComposeCoresIn,
) -> Result<ComposeCoresOut, ActionError> {
    let cores = unwrap_cores(&input.cores, input.plan.as_deref())?;
    let prompt = conveyor_workflow::blog::compose_cores(
        &cores,
        &input.rubric,
        conveyor_workflow::blog::JUDGE_PROMPT_BUDGET,
    )
    .map_err(|refusal| {
        ActionError::invalid_input(vec![FieldError {
            field: "cores".to_owned(),
            code: refusal.code,
            detail: format!(
                "the composed judge prompt is {} chars, over the {}-char budget",
                refusal.measured, refusal.limit
            ),
        }])
    })?;
    Ok(ComposeCoresOut { prompt })
}

/// `blog.check_shape`: the seven-section order, questions bounds and claim equality.
///
/// A draft that fails the shape guard is a typed `422 shape_invalid` refusal carrying the
/// serialized `ShapeReport`, so the action node fails the run before any downstream render.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckShapeIn {
    /// The one article draft: the `ArticleDraft` object, or the model's JSON text for it (the
    /// production `{{nodes.synthesise.output.output}}` string). [`parse_object_or_text`] accepts
    /// both.
    pub draft: serde_json::Value,
    /// The manifest `claim:` field the claim section must equal verbatim.
    pub manifest_claim: String,
}

#[crate::action(
    name = "blog.check_shape",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_check_shape(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: CheckShapeIn,
) -> Result<conveyor_workflow::blog::ShapeReport, ActionError> {
    let draft: conveyor_workflow::blog::ArticleDraft = parse_object_or_text(&input.draft, "draft")?;
    let report = conveyor_workflow::blog::check_shape(&draft, &input.manifest_claim);
    if !report.ok {
        let detail = serde_json::to_string(&report).unwrap_or_else(|_| {
            "the article draft failed the seven-section shape check".to_owned()
        });
        return Err(bad("shape_invalid", detail));
    }
    Ok(report)
}

// ── B06 (#1718): the review rung ────────────────────────────────────────────────────────────

/// `blog.check`: the pinned vocabulary plus one article.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogCheckIn {
    /// The vocabulary loaded at `content_ref` by `blog.vocabulary_load`.
    pub vocabulary: conveyor_blog::Vocabulary,
    /// The article to check, with its OG tree and any dossier.
    pub article: conveyor_blog::CheckInput,
}

/// Run the deterministic review checker (a faithful port of `blog_check.py:check_article`).
#[crate::action(
    name = "blog.check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BlogCheckIn,
) -> Result<conveyor_blog::CheckReport, ActionError> {
    let BlogCheckIn {
        vocabulary,
        mut article,
    } = input;
    // The dossier bytes the caller holds identify the merged dossier; the rows are the ledger.
    // Re-render the row-derived dossier to its canonical TOML so the pure checker sees exactly the
    // evidence the ledger asserts, never the raw input bytes as a second authority. Only
    // canonicalise when the pure checker will actually use the dossier: an early-return article
    // (generated page, `fixture-` slug), an absent/invalid `research:` path or
    // `dossier_present == false` ignores the bytes, so they pass through untouched and the pure
    // checker emits its documented finding instead of a canonicalisation refusal.
    if conveyor_blog::dossier_ledger_path(&article.slug, &article.source, article.dossier_present)
        .is_some()
        && let Some(toml) = article.dossier_toml.take()
    {
        let reference = DossierRef {
            toml: Some(toml),
            document_id: None,
        };
        let dossier = read_merged_dossier(&mut *tx, &ctx, &reference).await?;
        article.dossier_toml = Some(
            dossier
                .to_toml()
                .map_err(|error| bad("dossier_render_failed", error.to_string()))?,
        );
    }
    Ok(conveyor_blog::check(&article, &vocabulary))
}

/// Join an article body's sentences to the dossier's claims (row 5).
#[crate::action(
    name = "blog.claim_map",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_claim_map(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: conveyor_blog::ClaimMapInput,
) -> Result<conveyor_blog::ClaimMapResult, ActionError> {
    // The input bytes identify the merged dossier; the rows are the ledger. There is no fallback to
    // parsing the TOML as authority: a dossier with no rows is `dossier_not_merged`.
    let reference = DossierRef {
        toml: Some(input.dossier_toml),
        document_id: None,
    };
    let dossier = read_merged_dossier(&mut *tx, &ctx, &reference).await?;
    Ok(conveyor_blog::claim_map_dossier_with_sections(
        &input.slug,
        &input.body,
        &dossier,
        input.sections.as_ref(),
    ))
}

/// Check the committed `dist/` tree, sitemap, feed and tracked assets (rows 10, 11, 13, 14, 16).
#[crate::action(
    name = "blog.index_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_index_check(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_blog::IndexCheckInput,
) -> Result<conveyor_blog::IndexCheckReport, ActionError> {
    Ok(conveyor_blog::index_check(&input))
}

/// `blog.review_certify`: enforce independence (writer ≠ verifier) and the quoted verdict.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewCertifyIn {
    /// The authoring run that produced the draft.
    pub writer_run: String,
    /// The fresh run that produced the verdict (the review run's identity).
    pub verifier_run: String,
    /// The editor's verdict with its quoted evidence: the `EditorVerdict` object, or the model's
    /// JSON text for it (the production `{{nodes.editor.output.output}}` string).
    /// [`parse_object_or_text`] accepts both.
    pub verdict: serde_json::Value,
    /// R08: the deterministic convergence result. It is required in practice: an absent result is
    /// refused on the same rejection path as a non-`ok` result, so a caller cannot bypass the fact
    /// gate by omitting it.
    #[serde(default)]
    pub convergence: Option<conveyor_workflow::blog_review::ReviewConvergeOut>,
    /// R09.7: the exact dossier bytes the review certified. When absent the action reads the
    /// review run's own `inputs.dossier_toml`; a pass with neither is a typed `dossier_required`
    /// refusal, never a pass without evidence.
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// The `BLOG-SPEC` §13 checklist version; defaults to
    /// [`conveyor_workflow::blog_review::CHECKLIST_VERSION`].
    #[serde(default)]
    pub checklist_version: Option<String>,
}

/// The certified verdict.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewCertifyOut {
    /// The verdict's recorded publication state (`pass`/`fail`/`unverifiable`).
    pub publication_state: String,
    /// `true` iff the verdict is `pass`.
    pub accepted: bool,
}

/// Refuse a self-certifying run or a verdict without a quote; otherwise record the verdict.
///
/// A `FAIL` verdict is also a review rejection: the failing checklist row it names is written to
/// `approval.meta.checklist_row` through the same `review.reject` writer every other gate uses,
/// so the programme's rework measure (`conveyor_store::metrics::rework_by_checklist_row_tx`)
/// counts the returned run. A `PASS` or `UNVERIFIABLE` verdict writes nothing.
#[crate::action(
    name = "blog.review_certify",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "approvals:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_certify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewCertifyIn,
) -> Result<ReviewCertifyOut, ActionError> {
    conveyor_blog::request_verdict(&input.writer_run, &input.verifier_run).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "verifier_run".to_owned(),
            code: "self_certification_refused".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let verdict: conveyor_blog::EditorVerdict = parse_object_or_text(&input.verdict, "verdict")?;
    conveyor_blog::validate_verdict(&verdict).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "verdict".to_owned(),
            code: "verdict_requires_quote".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    // R08: converge is the one authority over the factual verdicts; certify never re-judges raw
    // verifier text. A non-`ok` convergence can never certify, even when the editor returned PASS.
    let convergence = input.convergence.as_ref();
    let convergence_ok = convergence.is_some_and(|result| result.ok);
    let accepted = verdict.outcome().clears() && convergence_ok;
    if accepted {
        // R09.7: a pass certifies the exact dossier bytes it reviewed. The bytes arrive on the
        // input, or — for a production run — on the run's own `inputs.dossier_toml`. Neither on a
        // pass is a typed refusal, never a pass without evidence.
        let dossier_toml = match input.dossier_toml.as_deref() {
            Some(toml) if !toml.trim().is_empty() => toml.to_owned(),
            _ => read_run_dossier_toml(&mut *tx, &ctx, &input.verifier_run).await?,
        };
        let dossier = Dossier::parse_toml(&dossier_toml)
            .map_err(|error| bad("dossier_invalid_toml", error.to_string()))?;
        let (id, sha256) = dossier_identity(ctx.tenant, &dossier_toml);
        let dossier_id = id.to_string();
        // The article slug is the dossier's own `meta.slug`; the review is of that article.
        let article_slug = dossier.meta.slug.clone();
        let checklist_version = input
            .checklist_version
            .clone()
            .unwrap_or_else(|| conveyor_workflow::blog_review::CHECKLIST_VERSION.to_owned());
        let convergence = convergence.ok_or_else(|| {
            bad(
                "convergence_required",
                "a pass needs the fact-verification convergence it certified".to_owned(),
            )
        })?;
        let findings = certify_findings(&verdict, convergence);
        // The stored dossier document, when this tenant has one, shares the content address the
        // bytes derive; link it so the review row names the export it was merged with.
        let document_id = get_document_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the certified dossier document");
                ActionError::internal()
            })?
            .map(|document| document.id);
        blog_evidence::insert_review_tx(
            &mut *tx,
            ctx.tenant,
            DossierIdentity {
                id: &dossier_id,
                slug: &article_slug,
                document_id,
            },
            &NewReview {
                article_slug: article_slug.clone(),
                checklist_version,
                dossier_sha256: sha256,
                // The fresh review run is the reviewer; the authoring run never certifies.
                reviewer: input.verifier_run.clone(),
                verdict: "pass".to_owned(),
                findings,
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "record the certified review row");
            ActionError::internal()
        })?;
    } else {
        // The editor is the only gate that knows which checklist row failed; record it through
        // `review.reject` so the rejection is one ledger row, not a second class counter. The
        // authoring run is the run returned for rework, so its id (when it is one) is the row's
        // `run_id` — that is what the per-class rework read joins on.
        //
        // An absent convergence is refused here too: a caller that omits it cannot bypass the fact
        // gate. A failed convergence names row 5 (factual support) and every failed sentence;
        // otherwise the editor's own row and quoted evidence are recorded.
        let (checklist_row, reason, evidence) = if !convergence_ok {
            match convergence {
                Some(convergence) => {
                    let reason = format!(
                        "the fact-verification gate failed {} sentence(s): {}",
                        convergence.failing.len(),
                        convergence
                            .failing
                            .iter()
                            .map(|failing| format!("'{}' ({})", failing.sentence, failing.reason))
                            .collect::<Vec<_>>()
                            .join("; ")
                    );
                    (
                        "C5".to_owned(),
                        reason,
                        convergence
                            .failing
                            .iter()
                            .map(|failing| failing.sentence.clone())
                            .collect(),
                    )
                }
                None => (
                    "C5".to_owned(),
                    "the fact-verification convergence result is absent; the fact gate cannot be \
                     bypassed"
                        .to_owned(),
                    Vec::new(),
                ),
            }
        } else {
            // One rejection is one ledger row: it is filed under the first finding's checklist row
            // and carries the reason and quotation of every finding.
            let findings = verdict.findings();
            let checklist_row = findings
                .first()
                .map_or(verdict.row, |finding| finding.row)
                .checklist_row()
                .to_owned();
            let reason = findings
                .iter()
                .map(|finding| {
                    if finding.reason.trim().is_empty() {
                        format!(
                            "the article failed review row {}",
                            finding.row.checklist_row()
                        )
                    } else {
                        finding.reason.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join("; ");
            let evidence = findings.into_iter().map(|finding| finding.quote).collect();
            (checklist_row, reason, evidence)
        };
        let run_id = input.writer_run.trim().parse::<Uuid>().ok();
        let decided_by = resolve_review_decider_tx(tx, ctx.tenant, run_id, ctx.actor_id).await?;
        let decided_by_kind = review_decision_kind_tx(tx, &ctx, decided_by).await?;
        let _ = record_rejection_tx(
            tx,
            ctx.tenant,
            ctx.action,
            decided_by,
            decided_by_kind,
            &ReviewRejectIn {
                gate: "blog.review".to_owned(),
                run_id,
                card_id: None,
                project_id: None,
                checklist_row,
                reason,
                evidence,
            },
        )
        .await?;
    }
    Ok(ReviewCertifyOut {
        publication_state: verdict.outcome().publication_state().to_string(),
        accepted,
    })
}

/// The dossier bytes the review run certifies: its own `inputs.dossier_toml`, when the run row
/// carries one. A rowless run, or a run whose inputs do not carry the dossier, is the
/// `dossier_required` refusal.
async fn read_run_dossier_toml(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    run: &str,
) -> Result<String, ActionError> {
    let run_id = run.trim().parse::<Uuid>().ok();
    let inputs = match run_id {
        Some(run_id) => conveyor_store::run::get_run_context_tx(&mut *conn, ctx.tenant, run_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the review run inputs");
                ActionError::internal()
            })?
            .map(|context| context.inputs),
        None => None,
    };
    inputs
        .as_ref()
        .and_then(|inputs| inputs.get("dossier_toml"))
        .and_then(Value::as_str)
        .filter(|toml| !toml.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            bad(
                "dossier_required",
                "a pass certifies the dossier it reviewed: pass dossier_toml or run the review on \
                 a run whose inputs carry one"
                    .to_owned(),
            )
        })
}

/// The §13 findings a pass records: the editor's judged row with its quote, and the
/// fact-verification convergence (row C5) with the sentences it resolved — the exact rows
/// certified, not a verdict restated without evidence.
fn certify_findings(
    verdict: &conveyor_blog::EditorVerdict,
    convergence: &conveyor_workflow::blog_review::ReviewConvergeOut,
) -> Value {
    json!([
        {
            "check": verdict.row.checklist_row(),
            "verdict": verdict.verdict.publication_state(),
            "evidence": &verdict.quote,
            "reason": &verdict.reason,
        },
        {
            "check": "C5",
            "verdict": if convergence.ok { "pass" } else { "fail" },
            "evidence": {
                "resolved": convergence.resolved,
                "failing": &convergence.failing,
            },
            "reason": format!(
                "the fact-verification convergence resolved {} sentence(s) with {} failing",
                convergence.resolved,
                convergence.failing.len()
            ),
        }
    ])
}

/// The refusal code a `blog.split_refuse` call names; absent defaults to
/// [`RefusalCode::NeedsSplit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefusalCode {
    /// A framings or review plan was split; the default refusal.
    NeedsSplit,
    /// The merge guard disqualified the plan (`merge.ok` was false).
    MergeDisqualified,
    /// The review convergence found at least one failed sentence; the refusal names the
    /// convergence document carrying every failed sentence.
    ConvergenceFailed,
    /// The review re-check loop reached its terminal decision after the third attempt; the
    /// refusal code names the last verdict (`review_terminal_fail`,
    /// `review_terminal_unverifiable`, `review_terminal_pass` or `review_terminal`).
    ReviewTerminal,
}

impl RefusalCode {
    /// The stable error slug the handler returns.
    fn as_str(self) -> &'static str {
        match self {
            Self::NeedsSplit => "needs_split",
            Self::MergeDisqualified => "merge_disqualified",
            Self::ConvergenceFailed => "convergence_failed",
            Self::ReviewTerminal => "review_terminal",
        }
    }
}

/// `blog.split_refuse` input: the split detail a deterministic plan produced, or a named refusal.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SplitRefuseIn {
    /// A named refusal code; absent defaults to `needs_split`.
    #[serde(default)]
    pub code: Option<RefusalCode>,
    /// Explicit refusal detail; overrides the generated split detail. A non-string value is
    /// serialised (the merge guard's whole result, for `merge_disqualified`).
    #[serde(default)]
    pub detail: Option<serde_json::Value>,
    /// The plan discriminator (`needs_split`, `missing_slice`).
    #[serde(default)]
    pub kind: String,
    /// The requested framing count, when the authoring plan refused a count.
    #[serde(default)]
    pub requested: Option<u32>,
    /// The cap the request exceeded, when the authoring plan refused a count.
    #[serde(default)]
    pub cap: Option<u32>,
    /// The sentences a review plan could not place, when the review plan refused.
    #[serde(default)]
    pub sentences: Vec<String>,
    /// The last recorded editor verdict when `code` is [`RefusalCode::ReviewTerminal`]. The
    /// typed refusal code names it (`review_terminal_fail`, `review_terminal_unverifiable`,
    /// `review_terminal_pass`, or plain `review_terminal` for an unknown value).
    #[serde(default)]
    pub last_verdict: Option<String>,
}

/// `blog.split_refuse` never succeeds: it is a terminal typed refusal.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct SplitRefuseOut {
    /// Never returned: the handler answers with the named typed refusal error instead.
    pub refused: bool,
}

/// Render the split detail into one human-readable refusal message.
fn split_refuse_detail(input: &SplitRefuseIn) -> String {
    if let Some(detail) = &input.detail {
        return match detail {
            serde_json::Value::String(text) => text.clone(),
            other => serde_json::to_string(other).unwrap_or_else(|error| {
                format!("the plan refused (detail unserialisable: {error})")
            }),
        };
    }
    let kind = if input.kind.trim().is_empty() {
        "needs_split"
    } else {
        input.kind.trim()
    };
    let mut detail = format!("the plan refused ({kind}); no node downstream of a split may run");
    if let (Some(requested), Some(cap)) = (input.requested, input.cap) {
        detail.push_str(&format!(
            ": {requested} framing(s) requested, the cap is {cap}"
        ));
    }
    if !input.sentences.is_empty() {
        detail.push_str(&format!(
            ": {} sentence(s) could not be placed: {}",
            input.sentences.len(),
            input.sentences.join("; ")
        ));
    }
    if let Some(last_verdict) = input
        .last_verdict
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        detail.push_str(&format!("; last verdict: {last_verdict}"));
    }
    detail
}

/// `blog.split_refuse`: fail the run on a typed split or a terminal review refusal.
///
/// Without this node a refused plan leaves every downstream node Pending and the engine reports
/// `Succeeded` — a green review (or run) that never happened. The handler always returns a typed
/// error with the named code, so the node fails and the run ends `Failed`, never `Succeeded`.
///
/// Refusal codes: `needs_split` (the default), `merge_disqualified` (the merge guard's false
/// branch), `convergence_failed` (the review convergence found a failed sentence), and — when
/// `code` is `review_terminal` — `review_terminal_fail`, `review_terminal_unverifiable`,
/// `review_terminal_pass` or `review_terminal`, naming the last editor verdict from
/// `last_verdict`. The detail is the supplied `detail` (the terminal finding or the convergence
/// document) when present, else the generated split detail, which names `last_verdict` when it
/// was supplied.
#[crate::action(
    name = "blog.split_refuse",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 5000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_split_refuse(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: SplitRefuseIn,
) -> Result<SplitRefuseOut, ActionError> {
    let named = input.code.unwrap_or(RefusalCode::NeedsSplit);
    let code = match (named, input.last_verdict.as_deref().map(str::trim)) {
        (RefusalCode::ReviewTerminal, Some("fail")) => "review_terminal_fail",
        (RefusalCode::ReviewTerminal, Some("unverifiable")) => "review_terminal_unverifiable",
        (RefusalCode::ReviewTerminal, Some("pass")) => "review_terminal_pass",
        _ => named.as_str(),
    };
    Err(bad(code, split_refuse_detail(&input)))
}

/// The fixer output value from a loop item (`{"output": "<JSON text>"}`) or a direct patch.
///
/// The review workflow collects each per-beat fixer output as the loop terminal node output, so
/// `blog.review_fix` accepts both the agent wrapper and the direct `FixerRequest` object/text.
fn fixer_request_value(value: &serde_json::Value) -> &serde_json::Value {
    if let Some(map) = value.as_object()
        && !map.contains_key("failing_beat")
        && let Some(inner) = map.get("output")
    {
        return inner;
    }
    value
}

/// `blog.review_fix`: apply one fixer patch or a batch of per-beat fixer patches.
///
/// The bounded review round targets every failing beat: `requests` carries one fixer output per
/// beat, each changing only its own beat. A round where every replacement equals the current beat
/// text makes no progress and is refused (`review_fix_no_progress`) instead of rendering the
/// identical article and retrying the same target. A partial batch applies its changed beats but
/// reports `progressed: false` and names each unchanged requested beat in `unchanged_beats`, so
/// progress is judged per requested beat and the next review round re-targets the unchanged beat.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewFixIn {
    /// The article beats.
    pub sections: conveyor_blog::ArticleSections,
    /// One fixer patch: the failing beat, its replacement, and the sliced claims it saw. A
    /// `FixerRequest` object, or the model's JSON text for it (the production
    /// `{{nodes.fixN.output.output}}` string). [`parse_object_or_text`] accepts both.
    #[serde(default)]
    pub request: Option<serde_json::Value>,
    /// A batch of per-beat fixer patches, one per targeted beat (`loops.fixloopN.outputs`).
    /// Mutually exclusive with `request`.
    #[serde(default)]
    pub requests: Vec<serde_json::Value>,
    /// The render contract (its `series` selects the taxonomy word band). Optional: a legacy
    /// direct caller without it keeps the scope-only application behaviour.
    #[serde(default)]
    pub contract: Option<conveyor_blog::RenderContract>,
    /// The pinned vocabulary whose taxonomy carries the series word bands. Optional with
    /// `contract` and `questions`.
    #[serde(default)]
    pub vocabulary: Option<conveyor_blog::Vocabulary>,
    /// The closing questions the article renders with, needed to compute the exact visible word
    /// count the checker judges. Optional with `contract` and `vocabulary`.
    #[serde(default)]
    pub questions: Option<Vec<ReviewFixQuestion>>,
}

/// One closing question-answer pair carried by the review-fix word-band guard.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewFixQuestion {
    /// The question text.
    pub question: String,
    /// The answer text.
    pub answer: String,
}

/// The closing questions in the renderer's own type.
fn render_questions(questions: &[ReviewFixQuestion]) -> Vec<conveyor_blog::Question> {
    questions
        .iter()
        .map(|question| conveyor_blog::Question {
            question: question.question.clone(),
            answer: question.answer.clone(),
        })
        .collect()
}

/// The article's word budget, when the caller supplied everything the guard needs to measure it.
///
/// `blog.review_target` shows it to the fixer and `blog.review_fix` enforces it.
fn review_word_budget(
    sections: &conveyor_blog::ArticleSections,
    contract: Option<&conveyor_blog::RenderContract>,
    vocabulary: Option<&conveyor_blog::Vocabulary>,
    questions: Option<&[ReviewFixQuestion]>,
) -> Option<conveyor_blog::WordBudget> {
    conveyor_blog::WordBudget::measure(
        sections,
        contract?,
        vocabulary?,
        &render_questions(questions?),
    )
}

/// The fixed article and the beats that changed.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewFixOut {
    /// The article after the fix.
    pub sections: conveyor_blog::ArticleSections,
    /// The beats whose text changed between the input and fixed article.
    pub changed_beats: Vec<String>,
    /// The requested beats whose final text is byte-identical to the input beat.
    #[serde(default)]
    pub unchanged_beats: Vec<String>,
    /// Every targeted beat named by the fixer patch(es), in request order, deduplicated.
    #[serde(default)]
    pub requested_beats: Vec<String>,
    /// `true` only when every requested beat changed; a partial batch reports `false` and names
    /// the unchanged beat(s) in `unchanged_beats` so the next round re-targets them.
    #[serde(default)]
    pub progressed: bool,
}

/// Apply the fixer's patch(es) and report the beats that changed.
///
/// Refusal codes (`422`): `frozen_claim_immutable` / `unknown_beat` (a patch names the frozen
/// claim or an absent beat), `request_conflict` (both `request` and `requests` supplied),
/// `requests_required` (neither supplied), `review_fix_no_progress` (every targeted beat's
/// replacement is unchanged, naming the unchanged beats and replaying nothing), and
/// `review_fix_word_shrink` (the replacement set reduces the rendered article below the contract
/// series minimum from the vocabulary word band).
#[crate::action(
    name = "blog.review_fix",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_fix(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ReviewFixIn,
) -> Result<ReviewFixOut, ActionError> {
    let ReviewFixIn {
        sections,
        request,
        requests,
        contract,
        vocabulary,
        questions,
    } = input;
    let (raw_requests, batch) = match (request, requests.is_empty()) {
        (Some(request), true) => (vec![request], false),
        (None, false) => (requests, true),
        (Some(_), false) => {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "request".to_owned(),
                code: "request_conflict".to_owned(),
                detail: "pass either request or requests, not both".to_owned(),
            }]));
        }
        (None, true) => {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "requests".to_owned(),
                code: "requests_required".to_owned(),
                detail: "pass a request or a non-empty requests array".to_owned(),
            }]));
        }
    };
    let mut next = sections.clone();
    let mut requested_beats: Vec<String> = Vec::new();
    for (index, raw) in raw_requests.iter().enumerate() {
        let label = if batch {
            format!("requests[{index}]")
        } else {
            "request".to_owned()
        };
        let request: conveyor_blog::FixerRequest =
            parse_object_or_text(fixer_request_value(raw), &label)?;
        if !requested_beats.contains(&request.failing_beat) {
            requested_beats.push(request.failing_beat.clone());
        }
        next = conveyor_blog::apply_fixer(&next, &request).map_err(|error| {
            let code = match error {
                conveyor_blog::FixerError::FrozenClaim => "frozen_claim_immutable",
                conveyor_blog::FixerError::UnknownBeat(_) => "unknown_beat",
            };
            ActionError::invalid_input(vec![FieldError {
                field: format!("{label}.failing_beat"),
                code: code.to_owned(),
                detail: error.to_string(),
            }])
        })?;
    }
    let changed_beats = conveyor_blog::changed_beats(&sections, &next);
    if changed_beats.is_empty() {
        let beats = requested_beats.join(", ");
        return Err(bad(
            "review_fix_no_progress",
            format!(
                "review_fix_no_progress: the fixer returned unchanged replacement text for every \
                 targeted beat ({beats}); the article is byte-identical and the review workflow \
                 cannot converge by retrying the same target. Repair every failing sentence or \
                 check finding in each targeted beat (per-sentence citations, design/requirement \
                 attribution) or fix the target/dossier contract, then run review again."
            ),
        ));
    }
    let unchanged_beats: Vec<String> = requested_beats
        .iter()
        .filter(|beat| sections.beats.get(*beat) == next.beats.get(*beat))
        .cloned()
        .collect();
    let progressed = unchanged_beats.is_empty();
    if let (Some(contract), Some(questions)) = (contract.as_ref(), questions.as_deref())
        && let Some(budget) = review_word_budget(
            &sections,
            Some(contract),
            vocabulary.as_ref(),
            Some(questions),
        )
        && let Some(after) =
            conveyor_blog::rendered_word_count(&next, contract, &render_questions(questions))
        && budget.refuses(after)
    {
        let conveyor_blog::WordBudget {
            article_words: before,
            min_words,
            max_words,
        } = budget;
        let series = contract.series.trim();
        let beats = requested_beats.join(", ");
        return Err(bad(
            "review_fix_word_shrink",
            format!(
                "review_fix_word_shrink: the replacement set for {beats} reduces the article from \
                 {before} to {after} visible words, below the {series} series minimum of \
                 {min_words} words (band {min_words}–{max_words}). The fixer must preserve or \
                 expand the beat with supported prose from the Dossier slice and must never repair \
                 a failing words.range by deleting more; expand the beat with supported prose or \
                 leave the article inside the series word band."
            ),
        ));
    }
    Ok(ReviewFixOut {
        sections: next,
        changed_beats,
        unchanged_beats,
        requested_beats,
        progressed,
    })
}

/// `blog.review_recheck`: record one re-check attempt and return the bounded decision.
///
/// One attempt source is required:
/// * `attempt` — a direct [`conveyor_blog::Attempt`] object or model JSON text (the existing
///   caller contract), or
/// * `check` + `verdict` — the deterministic [`conveyor_blog::CheckReport`] on the re-rendered
///   fixed article and the editor's [`conveyor_blog::EditorVerdict`] (object or model JSON text).
///   The attempt is derived deterministically from ALL checks: [`conveyor_blog::Attempt::Passed`]
///   requires the check to be clean (`ok` — errors block, warnings do not), the editor's verdict
///   to clear, **and** the fact-verification convergence to be `ok`. Otherwise the attempt is
///   `StillFailing`, carrying the failing verdict and the first error finding's message (or the
///   editor's reason with its quoted sentence when the mechanical check passed, or the failed
///   fact-verification sentence(s) and reason when the re-run convergence failed).
///
/// Refusal codes (`422`): `action-invalid-input` (unreadable `attempt`), `attempt_required` (neither
/// source supplied), `attempt_conflict` (both supplied), `verdict_required` (a `check` result with
/// no editor verdict), `convergence_required` (a `check` result with no re-run convergence),
/// `verdict_unreadable` (the editor verdict is not an `EditorVerdict`), and `recheck_exhausted`
/// (a fourth attempt is refused; the bound is three).
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewRecheckIn {
    /// The bounded loop state carried forward from the previous attempt.
    pub state: conveyor_blog::RecheckLoop,
    /// This attempt's outcome as an `Attempt` object, or the model's JSON text for it.
    /// Mutually exclusive with `check`.
    #[serde(default)]
    pub attempt: Option<serde_json::Value>,
    /// The deterministic `blog.check` result on the re-rendered fixed article. When present the
    /// attempt is derived from it; `attempt` must be absent.
    #[serde(default)]
    pub check: Option<conveyor_blog::CheckReport>,
    /// The editor's verdict (`EditorVerdict` object or model JSON text), required whenever
    /// `check` is supplied; B06 requires both the mechanical and the L2 check on the fixed
    /// article, so a clean check with a failing editor verdict is `StillFailing`.
    #[serde(default)]
    pub verdict: Option<serde_json::Value>,
    /// The deterministic convergence of the re-run claim map and sentence verifiers on the fixed
    /// article. Required whenever `check` is supplied: an absent result is refused
    /// `convergence_required` so the fact gate cannot be bypassed, and a non-`ok` result is
    /// `StillFailing` even when the check and editor pass. The legacy `attempt`-only path needs
    /// none.
    #[serde(default)]
    pub convergence: Option<conveyor_workflow::blog_review::ReviewConvergeOut>,
}

/// The loop state after the attempt and the next decision.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewRecheckOut {
    /// The loop state to carry to the next attempt.
    pub state: conveyor_blog::RecheckLoop,
    /// The next decision (`Recheck`, `Passed` or `Terminal { finding, last_verdict, attempts }`).
    pub decision: conveyor_blog::Decision,
}

/// Derive one [`conveyor_blog::Attempt`] from the deterministic check result, the editor's
/// verdict and the re-run fact-verification convergence. B06 re-runs the checks on the whole fixed
/// article: `Passed` needs a clean check (errors block, warnings do not), an editor verdict that
/// clears AND an `ok` convergence; a failed convergence is `StillFailing` naming the failed
/// sentence(s) and reason even when the check and editor pass, and also the editor's finding when
/// the editor failed too.
fn attempt_from_check(
    report: &conveyor_blog::CheckReport,
    verdict: Option<&serde_json::Value>,
    convergence: Option<&conveyor_workflow::blog_review::ReviewConvergeOut>,
) -> Result<conveyor_blog::Attempt, ActionError> {
    let first_error = report
        .findings
        .iter()
        .find(|finding| finding.level == conveyor_blog::Severity::Error);
    let raw = verdict.ok_or_else(|| {
        bad(
            "verdict_required",
            "a check result needs the editor's verdict to record the attempt".to_owned(),
        )
    })?;
    let editor: conveyor_blog::EditorVerdict =
        parse_object_or_text(raw, "verdict").map_err(|error| {
            bad(
                "verdict_unreadable",
                format!("the editor's verdict did not parse: {}", error.detail),
            )
        })?;
    let convergence = convergence.ok_or_else(|| {
        bad(
            "convergence_required",
            "a re-check needs the re-run fact-verification convergence; the fact gate cannot be \
             bypassed"
                .to_owned(),
        )
    })?;
    if !convergence.ok {
        let detail = if convergence.failing.is_empty() {
            "no failing sentence was named".to_owned()
        } else {
            convergence
                .failing
                .iter()
                .map(|failing| format!("'{}' ({})", failing.sentence, failing.reason))
                .collect::<Vec<_>>()
                .join("; ")
        };
        let mut finding = format!(
            "the fact-verification gate failed {} sentence(s): {detail}",
            convergence.failing.len()
        );
        if !editor.outcome().clears() {
            for failed in editor.findings() {
                finding.push_str(&format!(
                    "; the editor also returned {} on checklist row {}: {}",
                    failed.verdict.publication_state(),
                    failed.row.checklist_row(),
                    editor_finding(&failed)
                ));
            }
        }
        return Ok(conveyor_blog::Attempt::StillFailing {
            verdict: conveyor_blog::Verdict::Fail,
            finding,
        });
    }
    if report.ok && first_error.is_none() && editor.outcome().clears() {
        return Ok(conveyor_blog::Attempt::Passed);
    }
    let finding = if let Some(finding) = first_error {
        finding.message.clone()
    } else if !editor.outcome().clears() {
        editor
            .findings()
            .iter()
            .map(editor_finding)
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        "the check failed without an error finding".to_owned()
    };
    Ok(conveyor_blog::Attempt::StillFailing {
        verdict: editor.outcome(),
        finding,
    })
}

/// The editor's reason with its quoted sentence.
fn editor_finding(editor: &conveyor_blog::EditorVerdict) -> String {
    let reason = if editor.reason.trim().is_empty() {
        format!("the editor returned {}", editor.verdict.publication_state())
    } else {
        editor.reason.clone()
    };
    let quote = editor.quote.trim();
    if quote.is_empty() || reason.contains(quote) {
        reason
    } else {
        format!("{reason} (quote: {quote})")
    }
}

/// Record one re-check attempt; refuse a fourth (the bound is three).
#[crate::action(
    name = "blog.review_recheck",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_recheck(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ReviewRecheckIn,
) -> Result<ReviewRecheckOut, ActionError> {
    let mut state = input.state;
    let attempt = match (&input.attempt, &input.check) {
        (Some(_), Some(_)) => {
            return Err(bad(
                "attempt_conflict",
                "pass either attempt or check, not both".to_owned(),
            ));
        }
        (None, None) => {
            return Err(bad(
                "attempt_required",
                "pass an attempt object or a check result".to_owned(),
            ));
        }
        (Some(value), None) => parse_object_or_text::<conveyor_blog::Attempt>(value, "attempt")?,
        (None, Some(report)) => {
            attempt_from_check(report, input.verdict.as_ref(), input.convergence.as_ref())?
        }
    };
    state.record(attempt).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "state".to_owned(),
            code: "recheck_exhausted".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let decision = state.decision();
    Ok(ReviewRecheckOut { state, decision })
}

/// `blog.review_target` input: derive the structural beat a fixer may change and its minimal
/// dossier slice from the actual failure.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewTargetIn {
    /// The editor's verdict with its quoted evidence (`EditorVerdict` object or model JSON text).
    pub verdict: serde_json::Value,
    /// The deterministic convergence result; a failed sentence selects the beat that carries it.
    #[serde(default)]
    pub convergence: Option<conveyor_workflow::blog_review::ReviewConvergeOut>,
    /// The deterministic `blog.check` report on the current article.
    #[serde(default)]
    pub check: Option<conveyor_blog::CheckReport>,
    /// The current article sections the failing sentence is located in.
    pub sections: conveyor_blog::ArticleSections,
    /// The per-beat slice document ids the research child handed over (`beat` → document id).
    #[serde(default)]
    pub beat_slices: std::collections::BTreeMap<String, String>,
    /// The merged dossier bytes, only to refuse a slice that equals the whole dossier.
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// Beats the previous fixer round returned unchanged (`blog.review_fix.unchanged_beats`);
    /// each targeted beat here receives a no-progress re-target instruction in its failure list.
    #[serde(default)]
    pub previous_unchanged: Vec<String>,
    /// The render contract, to measure the word budget `blog.review_fix` enforces. Optional with
    /// `vocabulary` and `questions`; without them no budget is reported.
    #[serde(default)]
    pub contract: Option<conveyor_blog::RenderContract>,
    /// The pinned vocabulary whose taxonomy carries the series word bands.
    #[serde(default)]
    pub vocabulary: Option<conveyor_blog::Vocabulary>,
    /// The closing questions the article renders with.
    #[serde(default)]
    pub questions: Option<Vec<ReviewFixQuestion>>,
}

/// One failure recorded on a target beat (a failed convergence sentence, the editor quote or a
/// deterministic check finding).
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewTargetFailure {
    /// How the failure was derived (`convergence`, `editor_row`, `check_finding` or
    /// `no_progress`).
    pub source: String,
    /// The failing sentence, quote or finding.
    pub evidence: String,
    /// Why the failure occurred.
    pub reason: String,
}

/// One beat target in a review round: all failures for that beat, its current text and its
/// minimal dossier slice.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewBeatTarget {
    /// The structural beat the fixer may change.
    pub beat: String,
    /// The current full text of the failing beat, so the fixer can rewrite or remove the failing
    /// evidence without discarding supported prose.
    pub beat_text: String,
    /// The minimal dossier slice TOML for that beat (never the whole dossier); empty when an
    /// optional beat's slice was absent from the research hand-off.
    pub dossier_slice: String,
    /// The stored slice document id; empty when an optional beat's slice was absent.
    pub slice_document_id: String,
    /// How the first failure for this beat was derived (`convergence`, `editor_row`,
    /// `check_finding` or `no_progress`).
    pub source: String,
    /// The first failing evidence for this beat (every failure is also in `failures` and
    /// `failures_text`).
    pub evidence: String,
    /// The first failure's reason for this beat (every reason is also in `failures` and
    /// `failures_text`).
    pub reason: String,
    /// Every failure for this beat in derivation order.
    #[serde(default)]
    pub failures: Vec<ReviewTargetFailure>,
    /// The failures rendered as a readable list for the fixer prompt.
    #[serde(default)]
    pub failures_text: String,
    /// The most visible words this beat's replacement may lose: its share of what the whole
    /// article can lose in this round. Absent when the article could not be measured.
    #[serde(default)]
    pub removable_words: Option<u64>,
    /// The word budget rendered for the fixer prompt.
    #[serde(default)]
    pub word_budget_text: String,
}

/// The derived fixer targets and their minimal dossier slices.
///
/// The top-level fields carry the first target for backward compatibility; `targets` lists every
/// failing beat the round's fixer loop must fix.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewTargetOut {
    /// The structural beat the fixer may change (first target).
    pub beat: String,
    /// The current full text of the failing beat (first target).
    pub beat_text: String,
    /// The minimal dossier slice TOML for that beat (first target).
    pub dossier_slice: String,
    /// The stored slice document id (first target).
    pub slice_document_id: String,
    /// How the first target's beat was derived.
    pub source: String,
    /// The failing evidence for the first target.
    pub evidence: String,
    /// Why the first target failed.
    pub reason: String,
    /// Every failure for the first target beat.
    #[serde(default)]
    pub failures: Vec<ReviewTargetFailure>,
    /// Every failure for the first target beat rendered for the prompt.
    #[serde(default)]
    pub failures_text: String,
    /// Every failing beat target for this review round, in deterministic derivation order.
    #[serde(default)]
    pub targets: Vec<ReviewBeatTarget>,
}

/// Derive every failing beat and its minimal dossier slice, failing closed on anything underivable.
///
/// The derivation is deterministic and never guesses: every failed convergence sentence locates
/// the beat that carries it; an editor `fail` maps its quote or row structurally (row 3 →
/// `transfer`, row 6 → `evidence`, row 12 → `claim`); and every beat-mappable deterministic check
/// error finding adds its beat. Failures are grouped per beat so one fixer call repairs every
/// failing sentence in that beat. An unverifiable verdict, an unmappable first check finding, a
/// sentence outside every beat or a missing core/whole-dossier slice is a typed refusal; an absent
/// optional-beat slice is a typed empty slice.
#[derive(Clone, Debug)]
struct DerivedFailure {
    source: &'static str,
    evidence: String,
    reason: String,
}

/// One failing beat with all failures that must be repaired together.
#[derive(Clone, Debug)]
struct DerivedTarget {
    beat: String,
    failures: Vec<DerivedFailure>,
}

/// Add a failure to its beat target, creating the target on first appearance.
fn push_derived_failure(targets: &mut Vec<DerivedTarget>, beat: String, failure: DerivedFailure) {
    if let Some(target) = targets.iter_mut().find(|target| target.beat == beat) {
        target.failures.push(failure);
    } else {
        targets.push(DerivedTarget {
            beat,
            failures: vec![failure],
        });
    }
}

/// Render one beat's failures as a readable prompt list.
fn derived_failures_text(failures: &[DerivedFailure]) -> String {
    failures
        .iter()
        .map(|failure| {
            format!(
                "- [{}] {}\n  reason: {}",
                failure.source, failure.evidence, failure.reason
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a deterministic check rule is a citation/source-parity rule.
fn is_citation_rule(rule: &str) -> bool {
    matches!(
        rule,
        conveyor_blog::contract::rules::SOURCES_DECLARED_NOT_CITED
            | conveyor_blog::contract::rules::SOURCES_CITED_NOT_DECLARED
            | conveyor_blog::contract::rules::SOURCES_CITATION_OUTSIDE_SPAN
            | conveyor_blog::contract::rules::SOURCES_EXTERNAL_UNCITED
    )
}

/// The first error finding whose rule is a citation/source-parity rule.
fn citation_check_finding(
    check: Option<&conveyor_blog::CheckReport>,
) -> Option<&conveyor_blog::Finding> {
    check.and_then(|report| {
        report.findings.iter().find(|finding| {
            finding.level == conveyor_blog::Severity::Error && is_citation_rule(&finding.rule)
        })
    })
}

/// Whether the failure text names a citation/source-parity failure.
fn is_citation_text(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "citation",
        "cite",
        "cited",
        "cites",
        "never cites",
        "declared source",
    ]
    .iter()
    .any(|term| lower.contains(term))
}

/// Whether the editor's row `evidence` failure is about the frozen manifest evidence/RQ fields
/// rather than article prose. The manifest is frozen during review, so the fixer cannot repair
/// it; review fails fast with an actionable contract error instead of burning fixer attempts.
fn manifest_evidence_incoherence(
    verdict: &conveyor_blog::EditorVerdict,
    check: Option<&conveyor_blog::CheckReport>,
) -> Option<String> {
    if verdict.row != conveyor_blog::Row::Evidence
        || verdict.verdict != conveyor_blog::Verdict::Fail
    {
        return None;
    }
    let reason = verdict.reason.to_ascii_lowercase();
    let quote = verdict.quote.to_ascii_lowercase();
    let reason_terms = [
        "manifest",
        "evidence level",
        "evidence field",
        "rq-",
        "rqs",
        "stance",
        "coherent",
        "incoherent",
        "demonstrated",
        "hypothesis",
        "frozen",
    ];
    // Terms that explicitly name the frozen manifest evidence/RQ fields. A failure naming one of
    // these stays the frozen-contract error even when the deterministic check also reports a
    // citation finding: the manifest is still frozen and the fixer cannot repair it.
    let manifest_field_terms = [
        "manifest evidence",
        "manifest field",
        "manifest contract",
        "evidence level",
        "evidence field",
        "rq-",
        "rqs",
        "stance",
        "coherent",
        "incoherent",
        "demonstrated",
        "hypothesis",
        "frozen",
    ];
    // An article quote that merely says the evidence is a design record is prose the fixer can
    // act on; only a manifest-field name in the quote (or the editor's reason) is contract.
    let quote_terms = [
        "manifest evidence",
        "manifest field",
        "manifest contract",
        "evidence level",
        "evidence field",
        "rq-",
        "rqs",
        "stance",
        "demonstrated",
        "hypothesis",
    ];
    // "requires a citation to a declared manifest source" names the manifest `sources` list, a
    // fixable citation defect, not the frozen manifest evidence/RQ fields.
    let reason_citation = is_citation_text(&reason) || reason.contains("manifest source");
    let citation_signal = reason_citation || citation_check_finding(check).is_some();
    let explicit_manifest_field = manifest_field_terms
        .iter()
        .any(|term| reason.contains(term));
    // A citation-repair reason ("missing citation for <source>") is fixable prose even when its
    // quote happens to mention a design record; manifest incoherence is named by an explicit
    // frozen field in the reason, a non-citation quote, or a non-citation manifest mention. A
    // generic evidence beat complaint ("the evidence is not sufficient") stays with the article
    // fixer.
    let strong = explicit_manifest_field
        || (!citation_signal && reason_terms.iter().any(|term| reason.contains(term)))
        || (!reason_citation && quote_terms.iter().any(|term| quote.contains(term)));
    if !strong {
        return None;
    }
    Some(format!(
        "the editor failed review row 6 (evidence) on frozen manifest evidence/RQ fields, not on \
         article prose: quote {:?}, reason {:?}. The review cannot repair the frozen manifest \
         (evidence and rqs); correct the brief/outline/blog.contract_build evidence level and RQ \
         stances so they match the evidence the article shows, then rerun review.",
        verdict.quote, verdict.reason
    ))
}

/// Whether the editor failed row `evidence` on a citation/declared-source defect the fixer can
/// repair by editing the evidence beat.
fn editor_citation_failure(
    verdict: &conveyor_blog::EditorVerdict,
    check: Option<&conveyor_blog::CheckReport>,
) -> bool {
    if verdict.row != conveyor_blog::Row::Evidence
        || verdict.verdict != conveyor_blog::Verdict::Fail
    {
        return false;
    }
    is_citation_text(&format!("{} {}", verdict.reason, verdict.quote))
        || citation_check_finding(check).is_some()
}

/// The deterministic citation guidance for the source(s) named by a citation failure.
///
/// For a legacy/dossier claim whose `sections` is a conveyor repository path, a `§` citation
/// derived from it is rejected by the ledger (`sources.cited_not_declared`). Guide the fixer to
/// the captured external URL or section the ledger accepts, or fail fast with
/// `dossier_source_misattributed` when the source has only repository-path claims — never let a
/// fixer loop over an impossible citation.
fn citation_locator_guidance(
    dossier_toml: Option<&str>,
    failure_text: &str,
) -> Result<Option<String>, ActionError> {
    let Some(dossier_toml) = dossier_toml.filter(|toml| !toml.trim().is_empty()) else {
        return Ok(None);
    };
    let source_ids = conveyor_blog::dossier_source_ids(dossier_toml);
    if source_ids.is_empty() {
        return Ok(None);
    }
    let lower = failure_text.to_ascii_lowercase();
    let named: Vec<&String> = source_ids
        .iter()
        .filter(|id| lower.contains(&id.to_ascii_lowercase()))
        .collect();
    let targets: Vec<&String> = if !named.is_empty() {
        named
    } else if source_ids.len() == 1 && is_citation_text(&lower) {
        vec![&source_ids[0]]
    } else {
        Vec::new()
    };
    let mut guidance = Vec::new();
    for source_id in targets {
        let Some(locators) =
            conveyor_blog::dossier_source_locators(dossier_toml, source_id.as_str())
        else {
            continue;
        };
        if locators.repository_paths.is_empty() {
            continue;
        }
        let paths = locators.repository_paths.join(", ");
        if let Some(url) = locators.external_urls.first() {
            guidance.push(format!(
                "source '{source_id}' has repository-path claim sections ({paths}); never write a \
                 § heading citation derived from them. Cite its captured external URL instead: \
                 {{{{cite:{source_id}, {url}}}}}"
            ));
        } else if let Some(heading) = locators
            .external_sections
            .iter()
            .map(|section| section.trim_start_matches('§').trim())
            .find(|section| !section.is_empty())
        {
            guidance.push(format!(
                "source '{source_id}' has repository-path claim sections ({paths}); never write a \
                 § heading citation derived from them. Cite its captured external section \
                 instead: {{{{cite:{source_id}, § {heading}}}}}"
            ));
        } else {
            return Err(bad(
                "dossier_source_misattributed",
                format!(
                    "source '{source_id}' is declared but its dossier claims are only conveyor \
                     repository paths ({paths}) with no captured external section or URL; a \
                     conveyor repository path is an artefact, not an external source citation. \
                     Repair the research capture/dossier for '{source_id}' (capture the published \
                     secondary source, not a repository document) and rerun review; the fixer \
                     cannot invent an external locator."
                ),
            ));
        }
    }
    if guidance.is_empty() {
        Ok(None)
    } else {
        Ok(Some(format!("Citation contract: {}.", guidance.join("; "))))
    }
}

/// The typed fail-fast refusal for a dossier open question that leaks process commentary.
fn dossier_process_leak_error(leak: &conveyor_blog::DossierProcessLeak) -> ActionError {
    bad(
        "dossier_process_leak",
        format!(
            "the dossier {} leaks process commentary ({}): {:?}; sanitise the dossier \
             open_question at the research/merge step rather than looping the article fixer",
            leak.row, leak.leak, leak.text
        ),
    )
}

/// The capture status of the first unbuilt/design artefact note in the dossier, when present.
fn dossier_design_status(dossier_toml: Option<&str>) -> Option<String> {
    let toml = dossier_toml?.trim();
    if toml.is_empty() {
        return None;
    }
    let dossier = conveyor_blog::Dossier::parse_toml(toml).ok()?;
    dossier.artefact.iter().find_map(|artefact| {
        let metadata =
            conveyor_blog::CaptureMetadata::from_note(artefact.note.as_deref().unwrap_or(""));
        if metadata.status_is_unbuilt() {
            Some(metadata.status.unwrap_or_else(|| "design".to_owned()))
        } else {
            None
        }
    })
}

/// Refuse to target the frozen manifest claim beat.
///
/// The claim beat carries the contract claim verbatim and the renderer refuses any article whose
/// claim beat no longer contains it (`claim_absent_from_lede`). A present-tense brief claim
/// flagged `unbuilt_as_built` against design-only artefacts is a contract/claim-evidence
/// incoherence: the review fixer cannot repair it, so review fails fast naming the frozen claim
/// and the design capture status instead of looping the fixer.
fn frozen_claim_target_error(
    frozen_claim: &str,
    failure_reason: &str,
    dossier_toml: Option<&str>,
) -> ActionError {
    let lower = failure_reason.to_ascii_lowercase();
    let unbuilt_signal = lower.contains("unbuilt")
        || lower.contains("built")
        || lower.contains("design-only")
        || lower.contains("design only")
        || lower.contains("present-tense")
        || lower.contains("present tense");
    if unbuilt_signal && let Some(status) = dossier_design_status(dossier_toml) {
        return bad(
            "contract_claim_incoherence",
            format!(
                "the frozen manifest claim {frozen_claim:?} in the claim beat is present-tense and \
                 failed the fact gate ({failure_reason:?}) against design-only dossier artefacts \
                 (capture_status={status}): the review fixer cannot rewrite the frozen claim beat. \
                 Change the brief claim so it is design-attributed (for example 'a design document \
                 dated ... proposes ...') or supply a built/dated artefact whose capture_status is \
                 not design, then rerun review."
            ),
        );
    }
    bad(
        "frozen_claim_immutable",
        format!(
            "the frozen manifest claim {frozen_claim:?} in the claim beat cannot be rewritten by \
             the review fixer (failure: {failure_reason:?}); the claim beat carries the contract \
             claim verbatim and review may only change other beats. Fix the contract claim or the \
             failing beat outside the claim beat, then rerun review."
        ),
    )
}

/// Derive every failing beat from the actual failures, refusing typed when none maps.
fn derive_review_targets(
    verdict: &conveyor_blog::EditorVerdict,
    convergence: Option<&conveyor_workflow::blog_review::ReviewConvergeOut>,
    check: Option<&conveyor_blog::CheckReport>,
    sections: &conveyor_blog::ArticleSections,
    dossier_toml: Option<&str>,
    previous_unchanged: &[String],
) -> Result<Vec<DerivedTarget>, ActionError> {
    let convergence_process_leak = convergence.is_some_and(|result| {
        !result.ok
            && result.failing.iter().any(|failing| {
                let lower = failing.reason.to_ascii_lowercase();
                lower.contains("process_leak")
                    || lower.contains("process leak")
                    || conveyor_blog::claim_map::process_leak_reason(&failing.sentence).is_some()
            })
    });
    let outcome = verdict.outcome();
    let findings = verdict.findings();
    let verdict_process_leak = outcome == conveyor_blog::Verdict::Fail
        && findings
            .iter()
            .any(|finding| finding.row == conveyor_blog::Row::ProcessLeak);
    if (convergence_process_leak || verdict_process_leak)
        && let Some(leak) = dossier_toml.and_then(conveyor_blog::dossier_process_leak)
    {
        return Err(dossier_process_leak_error(&leak));
    }

    let mut targets: Vec<DerivedTarget> = Vec::new();
    let convergence_failed = convergence.is_some_and(|result| !result.ok);
    if let Some(convergence) = convergence
        && !convergence.ok
    {
        // A failing sentence in the frozen claim beat is never a fixer target: fail fast with
        // the contract/claim-evidence error even when another failing sentence comes first.
        if let Some(failing) = convergence.failing.iter().find(|failing| {
            conveyor_blog::beats_for_text(sections, &failing.sentence)
                .iter()
                .any(|beat| beat == conveyor_blog::FROZEN_CLAIM_BEAT)
        }) {
            let frozen_claim = sections
                .beats
                .get(conveyor_blog::FROZEN_CLAIM_BEAT)
                .cloned()
                .unwrap_or_else(|| failing.sentence.clone());
            return Err(frozen_claim_target_error(
                &frozen_claim,
                &failing.reason,
                dossier_toml,
            ));
        }
        if convergence.failing.is_empty() {
            return Err(bad(
                "review_target_underivable",
                "the fact gate failed without naming a failing sentence".to_owned(),
            ));
        }
        for failing in &convergence.failing {
            let beats = conveyor_blog::beats_for_text(sections, &failing.sentence);
            if beats.is_empty() {
                return Err(bad(
                    "review_target_underivable",
                    format!(
                        "the failing sentence {:?} does not occur in any article beat",
                        failing.sentence
                    ),
                ));
            }
            let mut reason = failing.reason.clone();
            if conveyor_blog::claim_map::process_leak_reason(&failing.sentence).is_some()
                && !reason.to_ascii_lowercase().contains("process_leak")
            {
                reason = format!("process_leak: {reason}");
            }
            for beat in beats {
                if beat == conveyor_blog::FROZEN_CLAIM_BEAT {
                    let frozen_claim = sections
                        .beats
                        .get(&beat)
                        .cloned()
                        .unwrap_or_else(|| failing.sentence.clone());
                    return Err(frozen_claim_target_error(
                        &frozen_claim,
                        &failing.reason,
                        dossier_toml,
                    ));
                }
                push_derived_failure(
                    &mut targets,
                    beat,
                    DerivedFailure {
                        source: "convergence",
                        evidence: failing.sentence.clone(),
                        reason: reason.clone(),
                    },
                );
            }
        }
    }

    match outcome {
        conveyor_blog::Verdict::Unverifiable => {
            if targets.is_empty() {
                return Err(bad(
                    "review_unverifiable",
                    "the editor returned unverifiable; no beat can be derived and no fixer runs"
                        .to_owned(),
                ));
            }
        }
        conveyor_blog::Verdict::Fail => {
            for verdict in &findings {
                if let Some(detail) = manifest_evidence_incoherence(verdict, check) {
                    return Err(bad("contract_evidence_incoherence", detail));
                }
                // The editor quotes the exact sentence it judged; locate that quote in EVERY authored
                // beat that carries it (a duplicate design-only sentence can sit in evidence and
                // frontier, and both must be targeted), then fall back to the row's fixed structural
                // beat only when the quote is not locatable.
                let located: Vec<String> = conveyor_blog::beats_for_text(sections, &verdict.quote)
                    .into_iter()
                    .filter(|beat| sections.beats.contains_key(beat))
                    .collect();
                let target_beats: Vec<String> = if located.is_empty() {
                    vec![verdict.row.structural_beat().to_owned()]
                } else {
                    located
                };
                for beat in &target_beats {
                    if !sections.beats.contains_key(beat) {
                        return Err(bad(
                            "review_target_underivable",
                            format!(
                                "editor row {} maps to beat {beat:?}, which the article does not carry",
                                verdict.row.checklist_row()
                            ),
                        ));
                    }
                    if beat == conveyor_blog::FROZEN_CLAIM_BEAT {
                        let frozen_claim = sections
                            .beats
                            .get(beat)
                            .cloned()
                            .unwrap_or_else(|| verdict.quote.clone());
                        let failure_reason = format!("{} {}", verdict.quote, verdict.reason);
                        return Err(frozen_claim_target_error(
                            &frozen_claim,
                            &failure_reason,
                            dossier_toml,
                        ));
                    }
                }
                let mut reason = if verdict.reason.trim().is_empty() {
                    format!(
                        "the editor failed review row {}",
                        verdict.row.checklist_row()
                    )
                } else {
                    verdict.reason.clone()
                };
                if verdict.row == conveyor_blog::Row::ProcessLeak
                    && !reason.to_ascii_lowercase().contains("process_leak")
                {
                    reason = format!("process_leak: {reason}");
                }
                if editor_citation_failure(verdict, check) {
                    let check_messages = check
                        .map(|report| {
                            report
                                .findings
                                .iter()
                                .filter(|finding| is_citation_rule(&finding.rule))
                                .map(|finding| finding.message.as_str())
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .unwrap_or_default();
                    let failure_text =
                        format!("{} {} {}", verdict.reason, verdict.quote, check_messages);
                    if let Some(guidance) = citation_locator_guidance(dossier_toml, &failure_text)?
                    {
                        reason = format!("{reason} {guidance}");
                    }
                }
                for beat in target_beats {
                    push_derived_failure(
                        &mut targets,
                        beat,
                        DerivedFailure {
                            source: "editor_row",
                            evidence: verdict.quote.clone(),
                            reason: reason.clone(),
                        },
                    );
                }
            }
        }
        conveyor_blog::Verdict::Pass => {}
    }

    let pass_check_only = outcome == conveyor_blog::Verdict::Pass && !convergence_failed;
    if pass_check_only {
        let first = check
            .and_then(|report| {
                report
                    .findings
                    .iter()
                    .find(|finding| finding.level == conveyor_blog::Severity::Error)
            })
            .ok_or_else(|| {
                bad(
                    "review_target_underivable",
                    "the article passed the editor and the deterministic check; there is no \
                     failing beat to fix"
                        .to_owned(),
                )
            })?;
        let Some(beat) = conveyor_blog::beat_for_check_finding_with_sections(
            &first.rule,
            &first.message,
            sections,
        ) else {
            return Err(bad(
                "review_target_underivable",
                format!(
                    "the deterministic check rule {:?} names no single article beat",
                    first.rule
                ),
            ));
        };
        if !sections.beats.contains_key(&beat) {
            return Err(bad(
                "review_target_underivable",
                format!(
                    "check rule {:?} maps to beat {beat:?}, which the article does not carry",
                    first.rule
                ),
            ));
        }
        if beat == conveyor_blog::FROZEN_CLAIM_BEAT {
            let frozen_claim = sections
                .beats
                .get(&beat)
                .cloned()
                .unwrap_or_else(|| first.message.clone());
            return Err(frozen_claim_target_error(
                &frozen_claim,
                &first.message,
                dossier_toml,
            ));
        }
    }

    if let Some(report) = check {
        for finding in report
            .findings
            .iter()
            .filter(|finding| finding.level == conveyor_blog::Severity::Error)
        {
            let Some(beat) = conveyor_blog::beat_for_check_finding_with_sections(
                &finding.rule,
                &finding.message,
                sections,
            ) else {
                // A pass-only check finding already failed closed above; when a convergence or
                // editor failure drives the round, an unrelated unmappable rule does not block
                // the fixable beats.
                continue;
            };
            if !sections.beats.contains_key(&beat) {
                if pass_check_only {
                    return Err(bad(
                        "review_target_underivable",
                        format!(
                            "check rule {:?} maps to beat {beat:?}, which the article does not \
                             carry",
                            finding.rule
                        ),
                    ));
                }
                continue;
            }
            if beat == conveyor_blog::FROZEN_CLAIM_BEAT {
                let frozen_claim = sections
                    .beats
                    .get(&beat)
                    .cloned()
                    .unwrap_or_else(|| finding.message.clone());
                return Err(frozen_claim_target_error(
                    &frozen_claim,
                    &finding.message,
                    dossier_toml,
                ));
            }
            let mut reason = format!(
                "the deterministic check reported rule {}: {}",
                finding.rule, finding.message
            );
            if is_citation_rule(&finding.rule)
                && let Some(guidance) = citation_locator_guidance(dossier_toml, &finding.message)?
            {
                reason = format!("{reason} {guidance}");
            }
            push_derived_failure(
                &mut targets,
                beat,
                DerivedFailure {
                    source: "check_finding",
                    evidence: finding.message.clone(),
                    reason,
                },
            );
        }
    }

    if targets.is_empty() {
        return Err(match outcome {
            conveyor_blog::Verdict::Unverifiable => bad(
                "review_unverifiable",
                "the editor returned unverifiable; no beat can be derived and no fixer runs"
                    .to_owned(),
            ),
            _ => bad(
                "review_target_underivable",
                "the article passed the editor and the deterministic check; there is no failing \
                 beat to fix"
                    .to_owned(),
            ),
        });
    }
    for target in &mut targets {
        if previous_unchanged.contains(&target.beat) {
            target.failures.push(DerivedFailure {
                source: "no_progress",
                evidence: format!(
                    "the previous fixer round returned the {} beat unchanged",
                    target.beat
                ),
                reason: "the previous round left this requested beat unchanged; rewrite it with \
                         supported prose from the Dossier slice and do not return the current \
                         beat text unchanged"
                    .to_owned(),
            });
        }
    }
    Ok(targets)
}

/// Derive a minimal per-beat slice from the merged dossier when the research hand-off carried no
/// stored slice for an optional beat.
///
/// The slice is never empty: an absent optional slice with a usable `dossier_toml` gets the same
/// deterministic claim selection `blog.beat_slices` uses (external source claims for
/// `classical`/`action`, conveyor artefact claims for `evidence`, never the whole dossier) plus the
/// claims the beat's own `{{claim:…}}` markers name; when no
/// dossier is available or it carries no claim, the refusal is the typed `review_slice_missing`
/// rather than an empty slice handed to the fixer.
fn derive_review_slice(
    beat: &str,
    beat_text: &str,
    dossier_toml: Option<&str>,
) -> Result<(String, String), ActionError> {
    let Some(toml) = dossier_toml.map(str::trim).filter(|text| !text.is_empty()) else {
        return Err(bad(
            "review_slice_missing",
            format!(
                "no per-beat slice was handed over for beat {beat:?} and no dossier_toml is \
                 available to derive a minimal slice"
            ),
        ));
    };
    let dossier = conveyor_blog::Dossier::parse_toml(toml).map_err(|error| {
        bad(
            "review_slice_missing",
            format!("the dossier_toml for beat {beat:?} is not a dossier: {error}"),
        )
    })?;
    let ids = with_marker_claims(&dossier, &derived_claim_ids(&dossier, beat, &[]), beat_text);
    if ids.is_empty() {
        return Err(bad(
            "review_slice_missing",
            format!("the dossier_toml carries no claims to derive a slice for beat {beat:?}"),
        ));
    }
    let sliced = slice(&dossier, &ids, Some(beat)).map_err(|error| {
        bad(
            "review_slice_missing",
            format!("cannot derive a minimal slice for beat {beat:?}: {error}"),
        )
    })?;
    let text = sliced.dossier.to_toml().map_err(|error| {
        bad(
            "review_slice_missing",
            format!("cannot render the derived slice for beat {beat:?}: {error}"),
        )
    })?;
    Ok((text, String::new()))
}

/// Read the minimal per-beat slice document and refuse a slice equal to the whole dossier.
///
/// The four core beats are mandatory: a missing core slice is the typed `review_slice_missing`
/// refusal. The optional beats (`classical`, `evidence`, `action`) may be absent from an older
/// research hand-off; the slice lookup then derives a non-empty minimal slice from `dossier_toml`
/// (never an empty slice handed to the fixer), refusing `review_slice_missing` when no usable
/// dossier is available. A present optional slice is loaded and whole-dossier-checked exactly like
/// a core slice.
async fn load_review_slice(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    beat: &str,
    beat_text: &str,
    beat_slices: &std::collections::BTreeMap<String, String>,
    dossier_toml: Option<&str>,
) -> Result<(String, String), ActionError> {
    let optional = conveyor_workflow::blog::DRAFT_BEATS.contains(&beat)
        && !conveyor_workflow::blog::CORE_BEATS.contains(&beat);
    let Some(slice_id) = beat_slices.get(beat).filter(|id| !id.trim().is_empty()) else {
        if optional {
            return derive_review_slice(beat, beat_text, dossier_toml);
        }
        return Err(bad(
            "review_slice_missing",
            format!("no per-beat slice was handed over for beat {beat:?}"),
        ));
    };
    let slice_uuid = Uuid::parse_str(slice_id).map_err(|error| {
        bad(
            "review_slice_missing",
            format!("the {beat:?} slice id {slice_id:?} is not a document id: {error}"),
        )
    })?;
    let document = get_document_tx(&mut *tx, ctx.tenant, slice_uuid)
        .await
        .map_err(|error| {
            tracing::error!(%error, "blog.review_target: read the beat slice document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            bad(
                "review_slice_missing",
                format!("the stored slice document {slice_uuid} for beat {beat:?} does not exist"),
            )
        })?;
    let dossier_slice = document
        .body
        .filter(|body| !body.trim().is_empty())
        .ok_or_else(|| {
            bad(
                "review_slice_missing",
                format!("the stored slice document {slice_uuid} for beat {beat:?} has no body"),
            )
        })?;
    if let Some(dossier) = dossier_toml
        && dossier.trim() == dossier_slice.trim()
    {
        return Err(bad(
            "review_slice_whole_dossier",
            format!("the {beat:?} slice equals the whole dossier; the fixer may not see it"),
        ));
    }
    Ok((dossier_slice, slice_uuid.to_string()))
}

/// Derive the failing beat and its minimal dossier slice, failing closed on anything underivable.
///
/// The derivation is deterministic and never guesses: a failed convergence sentence locates the
/// beat that carries it; an editor `fail` maps its row structurally (row 3 → `transfer`, row 6 →
/// `evidence`, row 12 → `claim`); a pass with a dirty deterministic check maps only a rule that
/// names one beat. An unverifiable verdict, an unmappable finding, a sentence outside every beat
/// or a missing core/whole-dossier slice is a typed refusal; an absent optional-beat slice is a typed empty slice.
#[crate::action(
    name = "blog.review_target",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_target(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewTargetIn,
) -> Result<ReviewTargetOut, ActionError> {
    let verdict: conveyor_blog::EditorVerdict = parse_object_or_text(&input.verdict, "verdict")
        .map_err(|error| bad("verdict_unreadable", error.detail))?;
    let derived = derive_review_targets(
        &verdict,
        input.convergence.as_ref(),
        input.check.as_ref(),
        &input.sections,
        input.dossier_toml.as_deref(),
        &input.previous_unchanged,
    )?;
    let budget = review_word_budget(
        &input.sections,
        input.contract.as_ref(),
        input.vocabulary.as_ref(),
        input.questions.as_deref(),
    );
    let target_count = derived.len();
    let mut targets = Vec::with_capacity(target_count);
    for (index, target) in derived.into_iter().enumerate() {
        let beat_text = input
            .sections
            .beats
            .get(&target.beat)
            .cloned()
            .unwrap_or_default();
        let (dossier_slice, slice_document_id) = load_review_slice(
            tx,
            &ctx,
            &target.beat,
            &beat_text,
            &input.beat_slices,
            input.dossier_toml.as_deref(),
        )
        .await?;
        let failures: Vec<ReviewTargetFailure> = target
            .failures
            .iter()
            .map(|failure| ReviewTargetFailure {
                source: failure.source.to_owned(),
                evidence: failure.evidence.clone(),
                reason: failure.reason.clone(),
            })
            .collect();
        let failures_text = derived_failures_text(&target.failures);
        let first_failure = failures.first();
        let source = first_failure
            .map(|failure| failure.source.clone())
            .unwrap_or_default();
        let evidence = first_failure
            .map(|failure| failure.evidence.clone())
            .unwrap_or_default();
        let reason = first_failure
            .map(|failure| failure.reason.clone())
            .unwrap_or_default();
        targets.push(ReviewBeatTarget {
            beat: target.beat,
            beat_text,
            dossier_slice,
            slice_document_id,
            source,
            evidence,
            reason,
            failures,
            failures_text,
            removable_words: budget.map(|budget| budget.share(index, target_count)),
            word_budget_text: budget.map_or_else(
                || "not measured; remove no more than the failing sentences".to_owned(),
                |budget| budget.instruction(index, target_count),
            ),
        });
    }
    let first = targets.first().cloned().ok_or_else(|| {
        bad(
            "review_target_underivable",
            "no failing beat could be derived for the review round".to_owned(),
        )
    })?;
    Ok(ReviewTargetOut {
        beat: first.beat,
        beat_text: first.beat_text,
        dossier_slice: first.dossier_slice,
        slice_document_id: first.slice_document_id,
        source: first.source,
        evidence: first.evidence,
        reason: first.reason,
        failures: first.failures,
        failures_text: first.failures_text,
        targets,
    })
}

// ── R08 (#1979): the deterministic review fan-out ─────────────────────────────────────────────

/// `blog.review_plan`: filter the claim map to its unresolved sentences, deterministically.
///
/// Only `unresolved` sentences enter the plan; a `failed` sentence is a failed assertion and is not
/// re-verified. Above the sentence ceiling the plan is a typed `needs_split` (never a truncation),
/// and the `review.ok` condition then starts no verifier.
#[crate::action(
    name = "blog.review_plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_plan(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_workflow::blog_review::ReviewPlanIn,
) -> Result<conveyor_workflow::blog_review::ReviewPlanResult, ActionError> {
    Ok(conveyor_workflow::blog_review::review_plan(&input))
}

/// `blog.review_converge`: reduce the claim map and the collected verdicts to one pass/fail.
///
/// Deterministic and read-only. An open-question-only sentence fails, a missing/malformed verdict
/// fails, and any failed verdict fails the article; `certify` consumes this result and never
/// re-derives it from raw verifier text.
#[crate::action(
    name = "blog.review_converge",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_converge(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_workflow::blog_review::ReviewConvergeIn,
) -> Result<conveyor_workflow::blog_review::ReviewConvergeOut, ActionError> {
    Ok(conveyor_workflow::blog_review::review_converge(&input))
}

// ── B10 (#1722): programme governance, metrics and change control ───────────────────────────

/// The default governance window when a caller names none: the last 90 days.
const BLOG_METRICS_WINDOW_DAYS: i64 = 90;

fn blog_store_error(
    action: &'static str,
) -> impl Fn(conveyor_store::metrics::MetricsStoreError) -> ActionError {
    move |error| {
        tracing::error!(%error, action, "blog: metrics store failure");
        ActionError::internal()
    }
}

/// The kind a review outcome attributed to `decided_by` is stored with: the caller's kind by the
/// one rule every approval follows (`decider_kind_tx`), and `human` only when the account the
/// outcome is attributed to is a person too. A machine that is not an agent is a `rule` here.
async fn review_decision_kind_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    decided_by: Uuid,
) -> Result<&'static str, ActionError> {
    use conveyor_domain::DeciderKind;
    Ok(
        match crate::control::approvals::decider_kind_tx(&mut *tx, ctx).await? {
            DeciderKind::Human => {
                let person = conveyor_store::approval::account_is_person_tx(&mut *tx, decided_by)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, action = ctx.action, "read the decider's account");
                        ActionError::internal()
                    })?;
                if person { "human" } else { "rule" }
            }
            DeciderKind::Agent => "agent",
            _ => "rule",
        },
    )
}

/// A refused review outcome keeps its reason (a gate that only a person decides, a closure gate, a
/// parent that is not there); a database fault is logged and stays an internal error.
fn review_outcome_error(
    error: conveyor_store::ApprovalStoreError,
    action: &'static str,
) -> ActionError {
    match error {
        conveyor_store::ApprovalStoreError::Database(error) => {
            tracing::error!(%error, action, "record a review outcome");
            ActionError::internal()
        }
        error => crate::control::approval_error(error, action),
    }
}

/// `blog.metrics` — the blog programme's five measures, composed from the ledgers.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("anyOf" = [
    {"required": ["project_id"]},
    {"required": ["programme_id"]},
    {"required": ["tranche_id"]}
]))]
pub struct BlogMetricsIn {
    /// The article project's id; the cost grain and the rework denominator.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The blog programme; the tranche roll-up's scope.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// The blog tranche; narrows the flow and names the tranche row.
    #[serde(default)]
    pub tranche_id: Option<Uuid>,
    /// Window start; defaults to 90 days before `until`.
    #[serde(default)]
    pub since: Option<chrono::DateTime<chrono::Utc>>,
    /// Window end; defaults to now.
    #[serde(default)]
    pub until: Option<chrono::DateTime<chrono::Utc>>,
}

/// One defect class's rework, its terms supplied so the caller divides.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogReworkOut {
    /// The checklist row the rejection named (`C1`…`C19`).
    pub checklist_row: String,
    /// The runs in the window — the ratio's denominator.
    pub total: i64,
    /// The runs returned under that row — the numerator.
    pub rework: i64,
}

/// One gate's counts over the window.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogGateOut {
    pub gate: String,
    pub approved: i64,
    pub rejected: i64,
    pub decided: i64,
    pub with_evidence: i64,
    pub refused: i64,
    pub latency_seconds: Option<f64>,
}

/// The blog tranche's latest recorded review decision.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogTrancheOut {
    pub id: String,
    pub number: i32,
    pub state: String,
    /// `continue | pause | stop | close`, or `None` when no review has been taken.
    pub decision: Option<String>,
}

/// The five measures with their terms. Every figure is a read; nothing is stored.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogMetricsOut {
    /// Average cycle time per article that reached done in the window.
    pub cycle_time_seconds: Option<f64>,
    /// Articles that reached a done list in the window.
    pub articles_done: i64,
    /// Rework grouped by the checklist row a rejection named.
    pub rework: Vec<BlogReworkOut>,
    /// Inference + tool spend at the article project's grain; `None` when not project-scoped.
    pub cost_usd: Option<f64>,
    /// `cost_usd` divided by accepted articles; `None` when either term has no evidence.
    pub cost_per_accepted_article_usd: Option<f64>,
    /// `refused / (decided + refused)` across the gates in the window.
    pub gate_refusal_rate: Option<f64>,
    /// Per-gate counts, the refusal rate's terms.
    pub gates: Vec<BlogGateOut>,
    /// The blog tranche and its latest review decision.
    pub tranche: Option<BlogTrancheOut>,
    /// Cards that reached done in the window, scoped to the blog programme/tranche.
    pub tranche_throughput: i64,
    /// `false` while the pilot's small-n measures are queries only (B10 open question 4).
    pub cadence_allowed: bool,
}

/// Read the blog programme's measures over a window. Writes nothing and stores no roll-up.
#[crate::action(
    name = "blog.metrics",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_metrics(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BlogMetricsIn,
) -> Result<BlogMetricsOut, ActionError> {
    if input.project_id.is_none() && input.programme_id.is_none() && input.tranche_id.is_none() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "project_id".to_owned(),
            code: "blog_scope_required".to_owned(),
            detail: "blog.metrics is read for the blog programme: name its project, programme or \
                     tranche; a tenant-wide read is not a blog measure"
                .to_owned(),
        }]));
    }
    let until = input.until.unwrap_or_else(chrono::Utc::now);
    let since = input
        .since
        .unwrap_or_else(|| until - chrono::Duration::days(BLOG_METRICS_WINDOW_DAYS));
    let metrics = conveyor_store::metrics::blog_metrics_tx(
        &mut *tx,
        ctx.tenant,
        &conveyor_store::metrics::BlogMetricsFilter {
            project_id: input.project_id,
            programme_id: input.programme_id,
            tranche_id: input.tranche_id,
        },
        since,
        until,
    )
    .await
    .map_err(blog_store_error(ctx.action))?;
    Ok(BlogMetricsOut {
        cycle_time_seconds: metrics.cycle_time_seconds,
        articles_done: metrics.articles_done,
        rework: metrics
            .rework_by_class
            .into_iter()
            .map(|row| BlogReworkOut {
                checklist_row: row.checklist_row,
                total: row.total,
                rework: row.rework,
            })
            .collect(),
        cost_usd: metrics.cost_usd,
        cost_per_accepted_article_usd: metrics.cost_per_accepted_article_usd,
        gate_refusal_rate: metrics.gate_refusal_rate,
        gates: metrics
            .gates
            .into_iter()
            .map(|gate| BlogGateOut {
                gate: gate.gate,
                approved: gate.approved,
                rejected: gate.rejected,
                decided: gate.decided,
                with_evidence: gate.with_evidence,
                refused: gate.refused,
                latency_seconds: gate.latency_seconds,
            })
            .collect(),
        tranche: metrics.tranche.map(|tranche| BlogTrancheOut {
            id: tranche.id.to_string(),
            number: tranche.number,
            state: tranche.state,
            decision: tranche.decision,
        }),
        tranche_throughput: metrics.tranche_throughput,
        cadence_allowed: metrics.cadence_allowed,
    })
}

/// `blog.rq` — the research-question register rule over a register diff.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogRqIn {
    /// The pinned register ref the check read.
    pub register_ref: String,
    /// `true` iff this is the publish PR that carries the article and the register update.
    pub publish_pr: bool,
    /// The article slugs this PR publishes.
    #[serde(default)]
    pub published_articles: Vec<String>,
    /// The register at the pinned ref, before the change.
    #[serde(default)]
    pub base: Vec<conveyor_domain::blog::RqEntry>,
    /// The register after the change.
    #[serde(default)]
    pub head: Vec<conveyor_domain::blog::RqEntry>,
}

/// The check's verdict: accepted, else the refusal that names the rule.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogRqOut {
    pub accepted: bool,
    pub register_ref: String,
    pub refusal: Option<String>,
}

/// Check a register diff: a status moves only in the publish PR carrying its article and evidence.
#[crate::action(
    name = "blog.rq",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_rq(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: BlogRqIn,
) -> Result<BlogRqOut, ActionError> {
    let change = conveyor_domain::blog::RqChange {
        register_ref: input.register_ref.clone(),
        publish_pr: input.publish_pr,
        published_articles: input.published_articles,
        base: input.base,
        head: input.head,
    };
    let refusal = conveyor_domain::blog::check_rq_change(&change).err();
    Ok(BlogRqOut {
        accepted: refusal.is_none(),
        register_ref: input.register_ref,
        refusal: refusal.map(|error| error.to_string()),
    })
}

/// `review.reject` — record a review refusal with the checklist row it failed.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewRejectIn {
    /// The gate that refused.
    pub gate: String,
    #[serde(default)]
    pub run_id: Option<Uuid>,
    #[serde(default)]
    pub card_id: Option<Uuid>,
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The review checklist row the article failed (`C1`…`C19`).
    pub checklist_row: String,
    /// Why the gate refused; free text stays allowed but does not enter the class rate.
    pub reason: String,
    /// The evidence references the refusal cites.
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// The recorded refusal.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewRejectOut {
    pub approval_id: String,
    pub gate: String,
    pub checklist_row: String,
    pub status: String,
}

/// Record a rejected review approval (with its defect class) and the gate's refusal row.
#[crate::action(
    name = "review.reject",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_reject(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewRejectIn,
) -> Result<ReviewRejectOut, ActionError> {
    let decided_by_kind = review_decision_kind_tx(tx, &ctx, ctx.actor_id).await?;
    record_rejection_tx(
        tx,
        ctx.tenant,
        ctx.action,
        ctx.actor_id,
        decided_by_kind,
        &input,
    )
    .await
}

/// The one review-rejection writer: validate, then record the classified approval and the gate
/// refusal. Shared by the `review.reject` action and `blog.review_certify`, so a review loop's
/// `FAIL` is the same ledger row a human gate writes — never a second class counter.
async fn record_rejection_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    action: &'static str,
    decided_by: Uuid,
    decided_by_kind: &str,
    input: &ReviewRejectIn,
) -> Result<ReviewRejectOut, ActionError> {
    if input.gate.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "gate".to_owned(),
            code: "gate_required".to_owned(),
            detail: "a review refusal names the gate that refused".to_owned(),
        }]));
    }
    if !conveyor_domain::blog::is_checklist_row(&input.checklist_row) {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "checklist_row".to_owned(),
            code: "checklist_row_out_of_range".to_owned(),
            detail: "checklist_row is one of C1…C19".to_owned(),
        }]));
    }
    if input.reason.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "reason".to_owned(),
            code: "reason_required".to_owned(),
            detail: "a refusal is recorded with its reason".to_owned(),
        }]));
    }
    let meta = serde_json::json!({
        "kind": "rejection",
        "checklist_row": &input.checklist_row,
        "reason": &input.reason,
        "evidence": &input.evidence,
    });
    let approval = conveyor_store::approval::record_review_outcome_tx(
        &mut *tx,
        tenant,
        &conveyor_store::approval::NewReviewOutcome {
            run_id: input.run_id,
            card_id: input.card_id,
            project_id: input.project_id,
            gate: input.gate.as_str(),
            status: "rejected",
            meta,
            decided_by,
            decided_by_kind,
            note: input.reason.as_str(),
        },
    )
    .await
    .map_err(|error| review_outcome_error(error, action))?;
    conveyor_store::metrics::record_gate_refusal_tx(
        &mut *tx,
        tenant,
        &input.gate,
        "review.reject",
        &input.reason,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "review.reject: record the gate refusal");
        ActionError::internal()
    })?;
    Ok(ReviewRejectOut {
        approval_id: approval.id.to_string(),
        gate: input.gate.clone(),
        checklist_row: input.checklist_row.clone(),
        status: "rejected".to_owned(),
    })
}

/// The `app_user` a recorded rejection is attributed to.
///
/// The workflow engine invokes action nodes as a nil service actor, which is not an `app_user`;
/// a decision needs a real one. The article project's owner (the person who commissioned the
/// run) is the authority that stands behind the review, so it is preferred. A human/agent caller
/// whose own id is already valid is used directly when the run names no owner.
async fn resolve_review_decider_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    run_id: Option<Uuid>,
    actor: Uuid,
) -> Result<Uuid, ActionError> {
    let owner = match run_id {
        Some(run_id) => sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT p.owner_user_id
               FROM run r
               JOIN project p ON p.tenant_id = r.tenant_id AND p.id = r.project_id
              WHERE r.tenant_id = $1 AND r.id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "blog.review_certify: resolve the review decider");
            ActionError::internal()
        })?
        .flatten(),
        None => None,
    };
    Ok(owner.filter(|id| *id != Uuid::nil()).unwrap_or(actor))
}

/// `review.waive` — an exception granted on a gate, counted as an approval, never an edit.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewWaiveIn {
    /// The gate the waiver applies to.
    pub gate: String,
    #[serde(default)]
    pub run_id: Option<Uuid>,
    #[serde(default)]
    pub card_id: Option<Uuid>,
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The rule or checklist row waived.
    pub waived_rule: String,
    /// Why the exception is granted.
    pub reason: String,
    /// When the waiver lapses.
    #[serde(default)]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// The recorded waiver.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewWaiveOut {
    pub approval_id: String,
    pub gate: String,
    pub status: String,
    pub kind: String,
}

/// Record a waiver as an approved approval row with `meta.kind = "waiver"`.
#[crate::action(
    name = "review.waive",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_waive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewWaiveIn,
) -> Result<ReviewWaiveOut, ActionError> {
    if input.gate.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "gate".to_owned(),
            code: "gate_required".to_owned(),
            detail: "a waiver names the gate it applies to".to_owned(),
        }]));
    }
    if input.waived_rule.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "waived_rule".to_owned(),
            code: "waived_rule_required".to_owned(),
            detail: "a waiver names the rule it waives".to_owned(),
        }]));
    }
    if input.reason.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "reason".to_owned(),
            code: "reason_required".to_owned(),
            detail: "a waiver is recorded with its reason".to_owned(),
        }]));
    }
    let checklist_row = conveyor_domain::blog::is_checklist_row(&input.waived_rule)
        .then(|| input.waived_rule.clone());
    let meta = serde_json::json!({
        "kind": "waiver",
        "waived_rule": &input.waived_rule,
        "checklist_row": checklist_row,
        "reason": &input.reason,
        "expires_at": input.expires_at,
    });
    let decided_by_kind = review_decision_kind_tx(tx, &ctx, ctx.actor_id).await?;
    // A waiver approves, so on a governed gate it is a person's act (conveyor#4717). A closing gate
    // takes no review outcome from anybody: the writer below refuses it with its own reason.
    if decided_by_kind != "human"
        && !conveyor_store::approval::is_closure_gate(&input.gate)
        && crate::control::policies::is_governed_name_tx(&mut *tx, ctx.tenant, &input.gate).await?
    {
        return Err(crate::control::approvals::person_only(
            ctx.action,
            &format!(
                "only a person waives a rule of the governed gate {:?}; the gate itself is decided \
                 through approvals.decide",
                input.gate
            ),
        ));
    }
    let approval = conveyor_store::approval::record_review_outcome_tx(
        &mut *tx,
        ctx.tenant,
        &conveyor_store::approval::NewReviewOutcome {
            run_id: input.run_id,
            card_id: input.card_id,
            project_id: input.project_id,
            gate: input.gate.as_str(),
            status: "approved",
            meta,
            decided_by: ctx.actor_id,
            decided_by_kind,
            note: input.reason.as_str(),
        },
    )
    .await
    .map_err(|error| review_outcome_error(error, ctx.action))?;
    Ok(ReviewWaiveOut {
        approval_id: approval.id.to_string(),
        gate: input.gate,
        status: "approved".to_owned(),
        kind: "waiver".to_owned(),
    })
}

/// `blog.spec_bundle` — the pinned spec bundle: one version, every item defined, corpus migrated.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct BlogSpecBundleOut {
    pub accepted: bool,
    pub content_ref: String,
    pub version: String,
    pub articles_checked: usize,
    pub refusal: Option<String>,
}

/// Check one bundle change at its pinned `content_ref`: the vocabulary moves as one version,
/// every item carries a definition, and no article cites a term the bundle does not define.
#[crate::action(
    name = "blog.spec_bundle",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_spec_bundle(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_domain::blog::SpecBundleChange,
) -> Result<BlogSpecBundleOut, ActionError> {
    let refusal = conveyor_domain::blog::check_spec_bundle(&input).err();
    Ok(BlogSpecBundleOut {
        accepted: refusal.is_none(),
        content_ref: input.content_ref,
        version: input.head.version,
        articles_checked: input.articles.len(),
        refusal: refusal.map(|error| error.to_string()),
    })
}

// ── R07 (#1979): the deterministic research plan ─────────────────────────────────────────────

/// `blog.research_plan`: partition a brief into at most eight research items, deterministically.
///
/// The partition is pure (`conveyor_workflow::blog_research::research_plan`): identical input
/// returns identical items, with no clock or map-order input (R11 replays runs byte-for-byte). A
/// brief with no source has a typed `refused` result, and one that cannot fit its questions in the
/// cap (or give each one a distinct source) returns `needs_split` naming the unplaced questions —
/// never an empty plan and never a silent drop. The `research.ok` condition in the `blog.research`
/// workflow routes only `kind == "plan"` into the loop.
#[crate::action(
    name = "blog.research_plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_research_plan(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_workflow::blog_research::ResearchPlanIn,
) -> Result<conveyor_workflow::blog_research::ResearchPlanResult, ActionError> {
    Ok(conveyor_workflow::blog_research::research_plan(&input))
}

// ── R07 (#1979): compose the loop's collected research outputs ───────────────────────────────

/// `blog.research_compose` input: the loop's collected outputs, each `{"output": "<model text>"}`.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComposeResearchIn {
    /// The collected loop outputs, in iteration order.
    pub items: Vec<serde_json::Value>,
    /// The research plan's ordered items (`steps.1.output.items`), used to map a loop item id
    /// returned as `source_id` back to the item's real brief source id.
    #[serde(default)]
    pub plan: Vec<conveyor_workflow::blog_research::ResearchItem>,
    /// The brief's source ids (`run.inputs.sources`), the only ids a mapped dossier source may
    /// take.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The pinned vocabulary fetched before the research child, when supplied; rendered into the
    /// exact allowed-id guidance the outline planner prompt carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocabulary: Option<conveyor_blog::Vocabulary>,
    /// The brief's artefacts (`run.inputs.artefacts`); joined with the plan's `artefact_ids` so
    /// every brief repository-path artefact is deterministically represented in the composed
    /// research even when the model omits it.
    #[serde(default)]
    pub artefacts: Vec<String>,
}

/// `blog.research_compose` output: the flattened typed research references.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct ComposeResearchOut {
    /// The research references, flattened in iteration order.
    pub research: Vec<serde_json::Value>,
    /// The exact allowed manifest vocabulary ids rendered as scalar text for the outline prompt.
    pub outline_vocabulary: String,
}

/// Resolve and normalize every composed research reference's `capture.document_id` before the
/// merge node starts: a stored UUID stays canonical, a deterministic stored hash or repository
/// path maps to that document's UUID, and anything else refuses typed here rather than as a
/// generic schema `action-invalid-input` at `blog.dossier_merge`.
async fn normalize_research_captures_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    mut research: Vec<Value>,
) -> Result<Vec<Value>, ActionError> {
    for entry in &mut research {
        let Some(object) = entry.as_object_mut() else {
            continue;
        };
        let source_id = object
            .get("source_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let Some(capture) = object.get_mut("capture") else {
            continue;
        };
        if capture.is_null() {
            continue;
        }
        let Some(capture_object) = capture.as_object_mut() else {
            return Err(bad(
                "capture_document_id_invalid",
                format!("research source '{source_id}' capture must be an object with document_id"),
            ));
        };
        let Some(raw) = capture_object
            .get("document_id")
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return Err(bad(
                "capture_document_id_invalid",
                format!(
                    "research source '{source_id}' capture.document_id is required and must be a \
                     string: the exact 36-character UUID returned by research.web_capture"
                ),
            ));
        };
        let document = resolve_capture_document_tx(&mut *tx, tenant, &source_id, &raw).await?;
        capture_object.insert(
            "document_id".to_owned(),
            Value::String(document.id.to_string()),
        );
        let stored_url = capture_document_url(&document);
        if stored_url
            .as_deref()
            .is_some_and(conveyor_blog::is_repository_document_reference)
        {
            return Err(bad(
                "source_capture_invalid",
                format!(
                    "research source '{source_id}' capture document {} names repository document {:?}; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source",
                    document.id,
                    stored_url.as_deref().unwrap_or("")
                ),
            ));
        }
        if let Some(supplied) = capture_object.get("url").and_then(Value::as_str)
            && let Some(stored) = stored_url.as_deref()
            && supplied.trim() != stored
        {
            if capture_url_matches(supplied, stored) {
                capture_object.insert("url".to_owned(), Value::String(stored.to_owned()));
            } else {
                return Err(bad(
                    "capture_url_mismatch",
                    format!(
                        "research source '{source_id}' names url {supplied:?}, but capture document {} records {stored:?}",
                        document.id
                    ),
                ));
            }
        }
        let final_url = capture_object
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| stored_url.clone());
        if final_url
            .as_deref()
            .is_some_and(conveyor_blog::is_repository_document_reference)
        {
            return Err(bad(
                "source_capture_invalid",
                format!(
                    "research source '{source_id}' names repository document capture {:?}; a conveyor repository path is an artefact (kind repo_path), not a captured published secondary source",
                    final_url.as_deref().or(stored_url.as_deref()).unwrap_or("")
                ),
            ));
        }
        // Deterministic substantive-claim guard for the stored capture body: when no supplied
        // source claim draws substantive content from the capture (empty claims, or a thin
        // attribution claim such as the live LEI lexicon sentence), append the capture's most
        // substantive sentence verbatim with the capture URL locator. Repository-path claims
        // already partitioned into `conveyor_claims` stay conveyor claims; the capture still
        // supplies its own source claim.
        let mut claim_values = object
            .get("claims")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let claim_texts: Vec<String> = claim_values
            .iter()
            .filter_map(|claim| claim.get("text").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let capture_body = if document.object_key.is_some() {
            let loaded = crate::documents::actions::fetch_bytes(
                &mut *tx,
                tenant,
                document.id,
                "blog.research_compose",
            )
            .await
            .map_err(|error| {
                if error.status == 404 {
                    ActionError::new(
                        422,
                        "source_uncaptured",
                        format!(
                            "research source '{source_id}' capture document {} has no readable bytes",
                            document.id
                        ),
                    )
                } else {
                    error
                }
            })?;
            String::from_utf8_lossy(&loaded.bytes).into_owned()
        } else {
            document.body.clone().unwrap_or_default()
        };
        if let Some(text) =
            conveyor_blog::evidence::missing_capture_claim_text(&claim_texts, &capture_body)
        {
            let locator = final_url
                .clone()
                .or_else(|| stored_url.clone())
                .unwrap_or_else(|| "captured source".to_owned());
            claim_values.push(json!({"text": text, "locator": locator}));
            object.insert("claims".to_owned(), Value::Array(claim_values));
        }
    }
    Ok(research)
}

/// `blog.research_compose`: flatten the loop's collected outputs into the research references
/// `blog.dossier_merge` reads, resolve/validate each capture document id against the tenant's
/// stored documents, and render the fetched vocabulary into the exact allowed-id guidance the
/// outline planner prompt carries. A malformed item, a loop item id used as a `source_id`, or an
/// unresolved capture id is refused typed naming the iteration/source, so the `merge` node never
/// starts on untyped research.
#[crate::action(
    name = "blog.research_compose",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_research_compose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComposeResearchIn,
) -> Result<ComposeResearchOut, ActionError> {
    let research = conveyor_workflow::blog_research::compose_research_with_plan(
        &input.items,
        &input.plan,
        &input.sources,
    )
    .map_err(|refusal| {
        ActionError::invalid_input(vec![FieldError {
            field: "items".to_owned(),
            code: refusal.code,
            detail: refusal.detail,
        }])
    })?;
    let research = normalize_research_captures_tx(&mut *tx, ctx.tenant, research).await?;
    let mut brief_artefacts = input.artefacts.clone();
    for item in &input.plan {
        if item.artefact_ids.is_empty() {
            brief_artefacts.extend(
                item.artefacts
                    .split(',')
                    .map(str::trim)
                    .filter(|artefact| !artefact.is_empty())
                    .map(str::to_owned),
            );
        } else {
            brief_artefacts.extend(item.artefact_ids.iter().cloned());
        }
    }
    let research =
        cover_brief_repo_artefacts_in_research_tx(&mut *tx, &ctx, research, &brief_artefacts)
            .await?;
    Ok(ComposeResearchOut {
        research,
        outline_vocabulary: conveyor_workflow::blog_research::outline_vocabulary_guidance(
            input.vocabulary.as_ref(),
        ),
    })
}

// ── Phase 4 (#2574): the vocabulary fetch and render-contract builder ───────────────────────

/// `docs/blog/role-map.md` — the role ids the article's `roles:` pairs must name.
pub const ROLE_MAP_PATH: &str = "docs/blog/role-map.md";
/// `docs/blog/research-questions.md` — the register the `rqs:` ids resolve in.
pub const RESEARCH_QUESTIONS_PATH: &str = "docs/blog/research-questions.md";
/// `docs/blog/sources.toml` — the source registry the `sources:` ids resolve in.
pub const SOURCES_TOML_PATH: &str = "docs/blog/sources.toml";
/// `scripts/build.py` — the site build file whose `I18N_PAGES` block is read.
pub const BUILD_PY_PATH: &str = "scripts/build.py";

/// `blog.vocabulary_fetch` input: the homepage repository and the pinned reference.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VocabularyFetchIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The pinned commit (or ref) the five vocabulary files are read at.
    pub reference: String,
}

async fn fetch_vocabulary_file(
    github: &crate::integrations::github::GitHub,
    repo: &crate::integrations::github::RepoRef,
    reference: &str,
    path: &str,
) -> Result<String, ActionError> {
    use crate::integrations::github::GitHubError;
    let file = github
        .file_at(repo, path, Some(reference))
        .await
        .map_err(|error| {
            let status = match error {
                GitHubError::NotFound { .. } => 422,
                _ => 502,
            };
            ActionError::new(
                status,
                "vocabulary_file_unreadable",
                format!(
                    "blog.vocabulary_fetch: {path} could not be read at {reference:?}: {error}"
                ),
            )
        })?;
    String::from_utf8(file.content).map_err(|_| {
        ActionError::new(
            422,
            "vocabulary_file_unreadable",
            format!("blog.vocabulary_fetch: {path} is not UTF-8 at {reference:?}"),
        )
    })
}

/// `blog.vocabulary_fetch`: read the five pinned vocabulary files at `reference` and load the
/// [`conveyor_blog::Vocabulary`] the review child consumes.
///
/// The GitHub client is the one the blog commission uses: the invocation's
/// `sources.github_read_token`, falling back to the tenant's sealed `github.token` secret. A
/// missing credential is a typed `503 github_unconfigured`; a file that cannot be read at the ref
/// is `422` (missing) or `502` (transport) `vocabulary_file_unreadable`; a malformed file surfaces
/// the loader's own field error as `422 invalid_vocabulary`.
#[crate::action(
    name = "blog.vocabulary_fetch",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_vocabulary_fetch(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VocabularyFetchIn,
) -> Result<conveyor_blog::Vocabulary, ActionError> {
    use crate::integrations::github::RepoRef;

    let raw_repo = input.repo.trim();
    let repo = RepoRef::parse(raw_repo)
        .or_else(|| RepoRef::parse_slug(raw_repo))
        .ok_or_else(|| {
            bad(
                "invalid_repo",
                format!("blog.vocabulary_fetch: {raw_repo:?} is not an owner/name or GitHub URL"),
            )
        })?;
    let reference = input.reference.trim();
    if reference.is_empty() {
        return Err(bad(
            "reference_missing",
            "blog.vocabulary_fetch: reference must name the pinned commit or ref".to_owned(),
        ));
    }
    let Some(github) = crate::blog_commission::github_client(&mut *tx, &ctx).await else {
        return Err(ActionError::new(
            503,
            "github_unconfigured",
            "blog.vocabulary_fetch: no GitHub credential is configured \
             (sources.github_read_token or the tenant github.token secret)",
        ));
    };
    let taxonomy_json = fetch_vocabulary_file(
        &github,
        &repo,
        reference,
        crate::blog_commission::TAXONOMY_PATH,
    )
    .await?;
    let role_map_md = fetch_vocabulary_file(&github, &repo, reference, ROLE_MAP_PATH).await?;
    let research_questions_md =
        fetch_vocabulary_file(&github, &repo, reference, RESEARCH_QUESTIONS_PATH).await?;
    let sources_toml = fetch_vocabulary_file(&github, &repo, reference, SOURCES_TOML_PATH).await?;
    let build_py = fetch_vocabulary_file(&github, &repo, reference, BUILD_PY_PATH).await?;
    conveyor_blog::load_vocabulary(&conveyor_blog::VocabularyInput {
        content_ref: reference.to_owned(),
        taxonomy_json,
        role_map_md,
        research_questions_md,
        sources_toml,
        build_py,
    })
    .map_err(vocabulary_error)
}

/// `blog.contract_build` input: the pinned vocabulary, the outline planner's manifest keys, the
/// brief fields, the explicit publication dates and the research hand-off's latest evidence date.
///
/// The action is pure and deterministic — no clock, no network, no row. `published` and `updated`
/// are explicit inputs frozen into the run by `blog.start`; when the research hand-off's
/// `latest_evidence_date` is later than `published`, the contract advances `published` (and
/// `updated` when earlier) to that evidence date, so a stale planned date copied from an earlier
/// run never precedes evidence this run recorded. The same explicit inputs replay to the same
/// contract bytes.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractBuildIn {
    /// The vocabulary fetched at the pinned reference by `blog.vocabulary_fetch`.
    pub vocabulary: conveyor_blog::Vocabulary,
    /// The manifest keys the research child's outline planner returned.
    #[serde(default)]
    pub manifest: Option<ManifestSeed>,
    /// The article slug (`og-slug` is `blog-<slug>`).
    pub slug: String,
    /// The falsifiable claim, verbatim from the brief.
    pub claim: String,
    /// The series id from the brief (must exist in the taxonomy).
    pub series: String,
    /// The audience id(s) from the brief (comma-separated, 1–2 taxonomy ids).
    pub audience: String,
    /// The brief's research questions (`RQ-n:stance` entries).
    #[serde(default)]
    pub rqs: Vec<String>,
    /// The brief's source ids.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The merged dossier TOML from the research child, when supplied. Its artefact metadata
    /// derives the highest justified evidence level and the coherent RQ stances.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dossier_toml: Option<String>,
    /// The article's publication date, `YYYY-MM-DD`.
    pub published: String,
    /// The article's last-updated date, `YYYY-MM-DD` (not earlier than `published`).
    pub updated: String,
    /// The latest evidence observation date (`YYYY-MM-DD`) from the research hand-off: the max
    /// of the merged dossier's artefact dates and the captures' `fetched_at` date prefixes.
    /// When later than `published`, the contract advances `published` and `updated` to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_evidence_date: Option<String>,
}

fn contract_error(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// Split a comma-separated manifest field into trimmed non-empty values.
fn comma_values(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Split `id:value` comma pairs, refusing an entry without a colon.
fn colon_pairs(raw: &str, field: &str) -> Result<Vec<(String, String)>, ActionError> {
    let mut out = Vec::new();
    for entry in comma_values(raw) {
        let Some((id, value)) = entry.split_once(':') else {
            return Err(contract_error(
                field,
                "pair_format",
                format!("{field} entry {entry:?} is not an id:value pair"),
            ));
        };
        let id = id.trim();
        let value = value.trim();
        if id.is_empty() || value.is_empty() {
            return Err(contract_error(
                field,
                "pair_format",
                format!("{field} entry {entry:?} has an empty id or value"),
            ));
        }
        out.push((id.to_owned(), value.to_owned()));
    }
    Ok(out)
}

/// Build and validate the `RenderContract` from the brief, the outline planner's manifest keys and
/// the pinned vocabulary.
///
/// This settles the issue's open question 1: the contract is **not** hand-fed by the caller. The
/// research child's outline planner returns the manifest keys (`manifest`), the orchestration
/// fetches the vocabulary at the pinned ref (`blog.vocabulary_fetch`), and this deterministic
/// builtin validates every field against the taxonomy, role map, research-question register and
/// sources registry before emitting the `RenderContract`. The claim, series, audience, rqs and
/// sources come from the brief; `og_slug` is `blog-<slug>`, `research` is `research/<slug>.toml`,
/// and the site keys carry their deterministic defaults; `published`/`updated` are explicit
/// inputs frozen into the run by `blog.start` (this action never reads the clock). A valid
/// contract renders an article whose manifest satisfies the pinned `blog.check` and
/// `blog.contract_check` field rules. The result is stored durably in the parent step's output and
/// passed to the authoring and review children through their run inputs.
#[crate::action(
    name = "blog.contract_build",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_contract_build(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ContractBuildIn,
) -> Result<conveyor_blog::render::RenderContract, ActionError> {
    let manifest = input
        .manifest
        .as_ref()
        .ok_or_else(|| {
            contract_error(
                "manifest",
                "manifest_missing",
                "the outline planner returned no manifest keys",
            )
        })?
        .normalized();
    let manifest = &manifest;
    let vocabulary = &input.vocabulary;

    let claim = input.claim.clone();
    if claim.trim().is_empty() {
        return Err(contract_error(
            "claim",
            "claim_empty",
            "the brief carries no claim",
        ));
    }
    let claim_chars = claim.chars().count();
    if claim_chars > 200 {
        return Err(contract_error(
            "claim",
            "claim_too_long",
            format!("claim is {claim_chars} characters; the cap is 200"),
        ));
    }
    if conveyor_blog::contract::sentence_count(&claim) != 1 {
        return Err(contract_error(
            "claim",
            "claim_sentences",
            "claim must be exactly one sentence",
        ));
    }
    let slug = input.slug.trim();
    if slug.is_empty() {
        return Err(contract_error(
            "slug",
            "slug_empty",
            "the article slug is empty",
        ));
    }
    let kebab = !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    if !kebab {
        return Err(contract_error(
            "slug",
            "slug_kebab",
            format!("slug {slug:?} is not kebab-case"),
        ));
    }
    let slug_words = slug.split('-').count();
    if slug_words > 6 {
        return Err(contract_error(
            "slug",
            "slug_words",
            format!("slug is {slug_words} words; the cap is 6"),
        ));
    }

    let title = manifest.title.trim();
    let title_chars = title.chars().count();
    if !(10..=60).contains(&title_chars) {
        return Err(contract_error(
            "manifest.title",
            "title_out_of_range",
            format!("title is {title_chars} chars; expected 10–60"),
        ));
    }
    if title.contains(": ") {
        return Err(contract_error(
            "manifest.title",
            "title_colon_suffix",
            "title has a colon suffix; the title is a claim, not a label",
        ));
    }
    let description = manifest.description.trim();
    let desc_chars = description.chars().count();
    if !(110..=160).contains(&desc_chars) {
        return Err(contract_error(
            "manifest.description",
            "description_out_of_range",
            format!("description is {desc_chars} chars; expected 110–160"),
        ));
    }
    if description.contains('"') || description.contains('\n') || description.contains('\r') {
        return Err(contract_error(
            "manifest.description",
            "description_invalid",
            "description must be one line and carry no double quote",
        ));
    }
    let share = manifest.share_text.trim();
    if share.chars().count() > 200 {
        return Err(contract_error(
            "manifest.share_text",
            "share_text_too_long",
            format!(
                "share_text is {} chars; the cap is 200",
                share.chars().count()
            ),
        ));
    }
    let hashtags = share
        .split_whitespace()
        .filter(|word| word.starts_with('#'))
        .count();
    if hashtags > 2 {
        return Err(contract_error(
            "manifest.share_text",
            "share_text_hashtags",
            format!("share_text carries {hashtags} hashtags; the cap is 2"),
        ));
    }
    if share.to_ascii_lowercase().contains("this article") {
        return Err(contract_error(
            "manifest.share_text",
            "share_text_self_reference",
            "share_text must stand alone and must not say 'this article'",
        ));
    }

    let series = input.series.trim();
    if !vocabulary.taxonomy.series.contains_key(series) {
        return Err(contract_error(
            "series",
            "vocab_unknown_series",
            format!("series {series:?} is not in the taxonomy"),
        ));
    }

    let audiences = comma_values(&input.audience);
    if !(1..=2).contains(&audiences.len()) {
        return Err(contract_error(
            "audience",
            "audience_count",
            format!("{} audiences; expected 1 or 2", audiences.len()),
        ));
    }
    for audience in &audiences {
        if !vocabulary.taxonomy.audience.contains(audience.as_str()) {
            return Err(contract_error(
                "audience",
                "vocab_unknown_audience",
                format!("audience {audience:?} is not in the taxonomy"),
            ));
        }
    }

    let topics = comma_values(&manifest.topics);
    if !(2..=5).contains(&topics.len()) {
        return Err(contract_error(
            "manifest.topics",
            "topics_count",
            format!("{} topics; expected 2–5", topics.len()),
        ));
    }
    for topic in &topics {
        if !vocabulary.taxonomy.topics.contains(topic.as_str()) {
            return Err(contract_error(
                "manifest.topics",
                "vocab_unknown_topic",
                format!("topic {topic:?} is not in the taxonomy"),
            ));
        }
    }

    let declared_evidence = manifest.evidence.trim();
    if !vocabulary.taxonomy.evidence.contains(declared_evidence) {
        return Err(contract_error(
            "manifest.evidence",
            "vocab_unknown_evidence",
            format!("evidence {declared_evidence:?} is not in the taxonomy"),
        ));
    }
    let evidence = match input
        .dossier_toml
        .as_deref()
        .map(str::trim)
        .filter(|toml| !toml.is_empty())
    {
        Some(toml) => {
            let dossier = Dossier::parse_toml(toml)
                .map_err(|error| bad("dossier_invalid_toml", error.to_string()))?;
            conveyor_blog::evidence::effective_evidence_level(declared_evidence, &dossier)
        }
        None => declared_evidence.to_ascii_lowercase(),
    };

    let roles = colon_pairs(&manifest.roles, "manifest.roles")?;
    let mut primaries = 0usize;
    for (id, relevance) in &roles {
        if !vocabulary.roles.contains(id.as_str()) {
            return Err(contract_error(
                "manifest.roles",
                "vocab_unknown_role",
                format!("role {id:?} is not in role-map.md"),
            ));
        }
        if !vocabulary.taxonomy.relevance.contains(relevance.as_str()) {
            return Err(contract_error(
                "manifest.roles",
                "vocab_unknown_relevance",
                format!("role {id:?} relevance {relevance:?} is not in the taxonomy"),
            ));
        }
        if relevance == "primary" {
            primaries += 1;
        }
    }
    if primaries > 3 {
        return Err(contract_error(
            "manifest.roles",
            "roles_too_many_primary",
            format!("{primaries} primary roles; the cap is 3"),
        ));
    }

    let mut rq_pairs = Vec::new();
    for raw in &input.rqs {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((id, stance)) = entry.split_once(':') else {
            return Err(contract_error(
                "rqs",
                "pair_format",
                format!("rqs entry {entry:?} is not an id:stance pair"),
            ));
        };
        let id = id.trim();
        let stance = conveyor_blog::evidence::coherent_stance(stance.trim(), &evidence);
        if !vocabulary.rqs.contains_key(id) {
            return Err(contract_error(
                "rqs",
                "vocab_unknown_rq",
                format!("research question {id:?} is not in research-questions.md"),
            ));
        }
        if !vocabulary.taxonomy.stance.contains(stance.as_str()) {
            return Err(contract_error(
                "rqs",
                "vocab_unknown_stance",
                format!("research question {id:?} stance {stance:?} is not in the taxonomy"),
            ));
        }
        rq_pairs.push((id.to_owned(), stance));
    }

    // The manifest contract and the merged dossier it names must agree on the effective RQ
    // stances; a legacy dossier whose [meta].rqs was not normalized fails fast with an actionable
    // contract error instead of surfacing later as an editor evidence failure.
    if let Some(toml) = input
        .dossier_toml
        .as_deref()
        .map(str::trim)
        .filter(|toml| !toml.is_empty())
    {
        let dossier = Dossier::parse_toml(toml)
            .map_err(|error| bad("dossier_invalid_toml", error.to_string()))?;
        let have: Vec<String> = dossier
            .meta
            .rqs
            .iter()
            .map(|entry| entry.trim())
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect();
        if !have.is_empty() {
            let expected: Vec<String> = rq_pairs
                .iter()
                .map(|(id, stance)| format!("{id}:{stance}"))
                .collect();
            let mut have_sorted = have.clone();
            have_sorted.sort();
            let mut expected_sorted = expected.clone();
            expected_sorted.sort();
            if have_sorted != expected_sorted {
                return Err(contract_error(
                    "rqs",
                    "dossier_rqs_incoherent",
                    format!(
                        "the effective contract rqs [{}] do not match the merged dossier                          [meta].rqs [{}]; the dossier and manifest must agree on the effective RQ                          stances (rerun blog.dossier_merge so it normalizes [meta].rqs against the                          dossier evidence, or make the brief rqs coherent with the evidence level)",
                        expected.join(", "),
                        have.join(", ")
                    ),
                ));
            }
        }
    }

    let mut sources: Vec<String> = input
        .sources
        .iter()
        .map(|source| source.trim().to_owned())
        .filter(|source| !source.is_empty())
        .collect();
    sources.retain(|source| source != "none");
    for source in &sources {
        if !vocabulary.sources.contains(source.as_str()) {
            return Err(contract_error(
                "sources",
                "sources_unknown",
                format!("source {source:?} is not in sources.toml"),
            ));
        }
    }
    if series == "origins" && sources.is_empty() {
        return Err(contract_error(
            "sources",
            "sources_origins_empty",
            "an origins article must cite at least one source",
        ));
    }
    let sources_text = if sources.is_empty() {
        "none".to_owned()
    } else {
        sources.join(", ")
    };

    let mut published =
        NaiveDate::parse_from_str(input.published.trim(), "%Y-%m-%d").map_err(|_| {
            contract_error(
                "published",
                "date_format",
                format!("published {:?} is not YYYY-MM-DD", input.published),
            )
        })?;
    let mut updated =
        NaiveDate::parse_from_str(input.updated.trim(), "%Y-%m-%d").map_err(|_| {
            contract_error(
                "updated",
                "date_format",
                format!("updated {:?} is not YYYY-MM-DD", input.updated),
            )
        })?;
    if updated < published {
        return Err(contract_error(
            "updated",
            "date_order",
            "updated is earlier than published",
        ));
    }
    // A stale planned date copied from an earlier run must not precede the evidence this run
    // recorded: advance the publication/updated dates to the research hand-off's latest
    // evidence date. The action stays deterministic; the evidence date is an explicit input.
    if let Some(raw) = input
        .latest_evidence_date
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let evidence = NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
            contract_error(
                "latest_evidence_date",
                "date_format",
                format!("latest_evidence_date {raw:?} is not YYYY-MM-DD"),
            )
        })?;
        if evidence > published {
            published = evidence;
        }
        if updated < published {
            updated = published;
        }
    }

    let join_pairs = |pairs: &[(String, String)]| -> String {
        pairs
            .iter()
            .map(|(id, value)| format!("{id}:{value}"))
            .collect::<Vec<_>>()
            .join(", ")
    };

    Ok(conveyor_blog::render::RenderContract {
        title: title.to_owned(),
        description: description.to_owned(),
        claim,
        series: series.to_owned(),
        audience: audiences.join(", "),
        roles: join_pairs(&roles),
        topics: topics.join(", "),
        rqs: join_pairs(&rq_pairs),
        evidence: evidence.clone(),
        sources: sources_text,
        research: format!("research/{slug}.toml"),
        published: published.format("%Y-%m-%d").to_string(),
        updated: updated.format("%Y-%m-%d").to_string(),
        og_slug: format!("blog-{slug}"),
        share_text: share.to_owned(),
        ..conveyor_blog::render::RenderContract::default()
    })
}

#[cfg(test)]
mod tests {
    use super::{
        attempt_from_check, derive_review_slice, parse_object_or_text, unwrap_core, unwrap_cores,
    };
    use serde::Deserialize;
    use serde_json::json;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Probe {
        verdict: String,
    }

    #[derive(Debug, Deserialize, PartialEq)]
    enum LegacyUnit {
        Passed,
    }

    /// @verify=BLR.3 — blog model-output parsers use the shared strict extractor: pure JSON,
    /// fenced `json`/unlabelled blocks and prose-wrapped objects with citations parse; malformed,
    /// non-object and scalar text still refuse as typed action errors.
    #[test]
    fn model_output_parser_accepts_fenced_and_prose_json() {
        assert_eq!(
            parse_object_or_text::<Probe>(&json!("{\"verdict\":\"pass\"}"), "verdict")
                .expect("pure JSON parses"),
            Probe {
                verdict: "pass".to_owned()
            }
        );
        assert_eq!(
            parse_object_or_text::<Probe>(
                &json!("```json\n{\"verdict\":\"pass\"}\n```"),
                "verdict"
            )
            .expect("fenced json parses"),
            Probe {
                verdict: "pass".to_owned()
            }
        );
        assert_eq!(
            parse_object_or_text::<Probe>(
                &json!("Result:\n```\n{\"verdict\":\"fail\"}\n```\nDone"),
                "verdict"
            )
            .expect("prose plus unlabelled fence parses"),
            Probe {
                verdict: "fail".to_owned()
            }
        );
        assert_eq!(
            parse_object_or_text::<Probe>(
                &json!("As shown in [1], the verdict is {\"verdict\":\"pass\"}."),
                "verdict"
            )
            .expect("prose around an object with a citation parses"),
            Probe {
                verdict: "pass".to_owned()
            }
        );

        for bad in [
            json!("the verdict agent returned prose"),
            json!("```json\n{\"verdict\": }\n```"),
            json!("[\"not\", \"an\", \"object\"]"),
            json!("42"),
            json!("[{\"verdict\":\"pass\"}]"),
        ] {
            let refusal = parse_object_or_text::<Probe>(&bad, "verdict")
                .expect_err("invalid or non-object text refuses");
            assert_eq!(refusal.errors[0].code, "invalid_input", "{bad}");
            assert_eq!(refusal.errors[0].field, "verdict");
        }

        // A typed unit variant serialises as a JSON scalar (the legacy Attempt::Passed shape).
        assert_eq!(
            parse_object_or_text::<LegacyUnit>(&json!("\"Passed\""), "attempt")
                .expect("pure JSON scalar deserialising to T stays accepted"),
            LegacyUnit::Passed
        );
        let prose_scalar = parse_object_or_text::<LegacyUnit>(&json!("is \"Passed\""), "attempt")
            .expect_err("prose around a scalar stays refused");
        assert_eq!(prose_scalar.errors[0].code, "invalid_input");

        let core = json!({
            "slot": "A",
            "framing": "constraint-first",
            "sections": [
                {"id": "claim", "text": "The goal is throughput."},
                {"id": "transfer", "text": "The queue bound does not transfer."},
                {"id": "mechanism", "text": "A bounded queue sets the pace."},
                {"id": "frontier", "text": "Disproved if queue time stops tracking."}
            ]
        });
        let core_text = serde_json::to_string(&core).expect("core serialises");
        let wrapped = json!({"output": format!("Here is the core:\n```json\n{core_text}\n```")});
        assert_eq!(
            unwrap_core(&wrapped)
                .expect("fenced core output parses")
                .slot,
            "A"
        );
        let prose = json!({"output": format!("See [1]: {core_text}")});
        assert_eq!(
            unwrap_core(&prose).expect("prose-wrapped core parses").slot,
            "A"
        );
        let refusal =
            unwrap_core(&json!({"output": "[\"not a core\"]"})).expect_err("non-object refuses");
        assert_eq!(refusal.errors[0].code, "invalid_core");
    }

    /// @verify=R07.8 — the real collected core is `{"output": "<JSON text>"}`, not `{"output": <object>}`.
    #[test]
    fn unwrap_core_accepts_the_collected_string_shape() {
        let core = json!({
            "slot": "A",
            "framing": "constraint-first",
            "sections": [
                {"id": "claim", "text": "The goal is throughput."},
                {"id": "transfer", "text": "The queue bound does not transfer."},
                {"id": "mechanism", "text": "A bounded queue sets the pace."},
                {"id": "frontier", "text": "Disproved if queue time stops tracking."}
            ]
        });
        let wrapped = json!({"output": serde_json::to_string(&core).expect("core serialises")});
        let parsed = unwrap_core(&wrapped).expect("the real collected string shape parses");
        assert_eq!(parsed.slot, "A");

        // A pre-unwrapped object wrapper still parses.
        let object = json!({"output": core});
        assert_eq!(
            unwrap_core(&object).expect("object wrapper parses").slot,
            "A"
        );

        // A bare core still parses.
        assert_eq!(unwrap_core(&core).expect("bare core parses").slot, "A");

        // A deserialization failure stays `invalid_core`.
        let refusal = unwrap_core(&json!({"output": "not json"})).expect_err("garbage refuses");
        assert_eq!(refusal.status, 422);
        assert_eq!(refusal.errors.len(), 1);
        assert_eq!(refusal.errors[0].code, "invalid_core");
    }

    fn planned_seeds() -> Vec<conveyor_workflow::blog::FramingSlot> {
        vec![
            conveyor_workflow::blog::FramingSlot {
                slot: "A".to_owned(),
                framing_id: "constraint-first".to_owned(),
                argument_from: "Argue from the governing constraint.".to_owned(),
            },
            conveyor_workflow::blog::FramingSlot {
                slot: "B".to_owned(),
                framing_id: "practitioner-lesson".to_owned(),
                argument_from: "Argue from a dated defect.".to_owned(),
            },
            conveyor_workflow::blog::FramingSlot {
                slot: "C".to_owned(),
                framing_id: "measured-mechanism".to_owned(),
                argument_from: "Argue from a mechanism and measurement.".to_owned(),
            },
        ]
    }

    /// The live B-023 failure (2026-12-20): every writer echoed the article slug as `slot` and
    /// the slot letter as `framing`; `unwrap_cores` repairs identity from the planned seed.
    #[test]
    fn unwrap_cores_repairs_live_slug_letter_identity() {
        let slug = "visual-management-visible-without-asking";
        let cores: Vec<serde_json::Value> = ["A", "B", "C"]
            .iter()
            .map(|letter| {
                json!({
                    "output": serde_json::to_string(&json!({
                        "slot": slug,
                        "framing": letter,
                        "sections": [
                            {"id": "claim", "text": "claim"},
                            {"id": "transfer", "text": "transfer"},
                            {"id": "mechanism", "text": "mechanism"},
                            {"id": "frontier", "text": "frontier"}
                        ]
                    }))
                    .expect("core serialises")
                })
            })
            .collect();
        let seeds = planned_seeds();
        let cores = unwrap_cores(&cores, Some(&seeds)).expect("the live confusion is repaired");
        let identities: Vec<(&str, &str)> = cores
            .iter()
            .map(|core| (core.slot.as_str(), core.framing.as_str()))
            .collect();
        assert_eq!(
            identities,
            vec![
                ("A", "constraint-first"),
                ("B", "practitioner-lesson"),
                ("C", "measured-mechanism")
            ]
        );
    }

    /// A count mismatch or a core naming another planned seed refuses a typed `invalid_input`.
    #[test]
    fn unwrap_cores_refuses_unrecoverable_identity() {
        let seeds = planned_seeds();
        let one = vec![json!({
            "output": serde_json::to_string(&json!({
                "slot": "A",
                "framing": "constraint-first",
                "sections": []
            }))
            .expect("core serialises")
        })];
        let mismatch = unwrap_cores(&one, Some(&seeds)).expect_err("count mismatch refuses");
        assert_eq!(mismatch.errors[0].code, "core_plan_mismatch");

        let conflict = vec![
            json!({
                "output": serde_json::to_string(&json!({
                    "slot": "B",
                    "framing": "practitioner-lesson",
                    "sections": []
                }))
                .expect("core serialises")
            }),
            json!({
                "output": serde_json::to_string(&json!({
                    "slot": "A",
                    "framing": "constraint-first",
                    "sections": []
                }))
                .expect("core serialises")
            }),
        ];
        let refused = unwrap_cores(&conflict, Some(&seeds[..2])).expect_err("conflict refuses");
        assert_eq!(refused.errors[0].code, "core_identity_conflict");
    }

    fn recorded_review_run() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../../blog/tests/fixtures/b023_review_run_01a2bb27.json"
        ))
        .expect("the recorded run fixture parses")
    }

    fn clean_check() -> conveyor_blog::CheckReport {
        serde_json::from_value(json!({
            "slug": "visual-management-visible-without-asking",
            "ok": true,
            "findings": [],
            "evidence": {
                "words": 1000, "sections": [], "first_40_words": "first",
                "beats_present": [], "claim": "a claim", "generated": false
            }
        }))
        .expect("a check report")
    }

    /// @verify=B023RUN3.10 — when the fact gate and the editor both fail, the recorded finding
    /// carries both; a passing editor adds nothing and never clears the fact gate.
    #[test]
    fn a_failed_fact_gate_still_reports_the_editor_finding() {
        let run = recorded_review_run();
        let convergence = serde_json::from_value(run["round_3_convergence"].clone())
            .expect("the recorded convergence");
        for round in ["round_1", "round_3"] {
            let verdict = &run["editor_verdicts"][round];
            let attempt = attempt_from_check(&clean_check(), Some(verdict), Some(&convergence))
                .expect("a recorded attempt");
            let conveyor_blog::Attempt::StillFailing { finding, .. } = attempt else {
                panic!("{round}: a failed fact gate never passes");
            };
            assert!(
                finding.starts_with("the fact-verification gate failed 5 sentence(s)")
                    && finding.contains("the editor also returned")
                    && finding.contains("checklist row C5")
                    && finding.contains(verdict["reason"].as_str().expect("a reason"))
                    && finding.contains(verdict["quote"].as_str().expect("a quote")),
                "{round}: {finding}"
            );
        }

        let passing = json!({
            "row": "transfer", "verdict": "pass", "quote": "A quote.", "reason": "named"
        });
        let attempt = attempt_from_check(&clean_check(), Some(&passing), Some(&convergence))
            .expect("a recorded attempt");
        let conveyor_blog::Attempt::StillFailing { finding, .. } = attempt else {
            panic!("a passing editor never clears the fact gate");
        };
        assert!(!finding.contains("the editor also returned"), "{finding}");
    }

    /// @verify=B023RUN3.11 — the slice derived for the recorded `action` beat hands the fixer the
    /// two conveyor claims the beat cites.
    #[test]
    fn the_derived_action_slice_includes_the_beats_marked_claims() {
        let run = recorded_review_run();
        let dossier = run["dossier_toml"].as_str().expect("the dossier");
        let beat = run["action_beat"].as_str().expect("the action beat");
        let (with_markers, _) =
            derive_review_slice("action", beat, Some(dossier)).expect("the slice derives");
        for id in [
            "c85027da84a82",
            "c280435d2d990",
            "c7b72b7c1724e",
            "c0900461daece",
        ] {
            assert!(with_markers.contains(id), "{id}: {with_markers}");
        }
        assert!(!with_markers.contains("c2757b08cdd33"), "{with_markers}");
        let (without, _) =
            derive_review_slice("action", "No marker.", Some(dossier)).expect("the slice derives");
        assert!(!without.contains("c7b72b7c1724e"), "{without}");
    }
}
