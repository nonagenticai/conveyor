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

use base64::Engine as _;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

// B07 (#1719): publish and retrieval verification. Each submodule is one action; the pure card
// composition and the Git Data plan live beside the handler that runs them.
pub mod og;
pub mod pr_status;
pub mod publish;
pub mod verify;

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
}

/// `blog.contract_check`: the pinned vocabulary plus one or more articles.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractCheckIn {
    /// The vocabulary loaded at `content_ref` by `blog.vocabulary_load`.
    pub vocabulary: conveyor_blog::Vocabulary,
    /// The articles to check. One article is a one-element list; the corpus is the migration run.
    pub articles: Vec<ContractArticleIn>,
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
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ContractCheckIn,
) -> Result<conveyor_blog::CorpusReport, ActionError> {
    let mut cards: Vec<Option<Vec<u8>>> = Vec::with_capacity(input.articles.len());
    for article in &input.articles {
        let card = match &article.og_card_png_base64 {
            None => None,
            Some(encoded) => Some(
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
        };
        cards.push(card);
    }

    let articles: Vec<conveyor_blog::ArticleInput<'_>> = input
        .articles
        .iter()
        .zip(cards.iter())
        .map(|(article, card)| conveyor_blog::ArticleInput {
            slug: article.slug.as_str(),
            source: article.source.as_str(),
            og_card_png: card.as_deref(),
        })
        .collect();

    Ok(conveyor_blog::check_corpus(&articles, &input.vocabulary))
}

fn vocabulary_error(error: conveyor_blog::LoadError) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: error.field().to_string(),
        code: "invalid_vocabulary".to_string(),
        detail: error.to_string(),
    }])
}

// ── B04 (#1716): the dossier surface ───────────────────────────────────────────────────────

/// A reference to one evidence document: an inline TOML body or a stored document id.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierDocumentIn {
    /// The stored document id (read through the documents store).
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The TOML body, inline.
    #[serde(default)]
    pub inline_toml: Option<String>,
}

/// `blog.dossier_merge`: evidence documents in, one merged dossier out.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierMergeIn {
    /// The evidence documents, in order; the first occurrence of a key wins.
    pub documents: Vec<DossierDocumentIn>,
    /// Reserved: the dedupe key is fixed by B04 (source, chapters, pages, quote). Accepted so a
    /// caller written against the plan's shape compiles; a value does not change the key.
    #[serde(default)]
    pub dedupe_key: Option<String>,
}

/// `blog.dossier_validate`: the dossier, an optional registry and an optional article.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierValidateIn {
    /// The dossier to validate.
    pub dossier: DossierDocumentIn,
    /// The article half (citations + declared sources), when checking coverage.
    #[serde(default)]
    pub article: Option<conveyor_blog::DossierArticleInput>,
    /// The `docs/blog/sources.toml` registry; without it source ids are not resolved (a warning).
    #[serde(default)]
    pub sources_registry: Option<DossierDocumentIn>,
}

/// `blog.dossier_slice`: the named claims and their artefacts, never the whole dossier.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierSliceIn {
    /// The dossier to slice.
    pub dossier: DossierDocumentIn,
    /// The claim stable ids the consuming beat needs.
    pub claim_ids: Vec<String>,
    /// The consuming beat; `frontier` also receives the open questions.
    #[serde(default)]
    pub beat: Option<String>,
}

/// `blog.dossier_export`: the typed rows to render as the site's TOML.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierExportIn {
    /// The typed claim/artefact/open-question rows.
    pub rows: conveyor_blog::ExportRows,
}

/// Read one evidence document's TOML: inline, or the bytes of a stored document.
async fn load_dossier_toml(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    reference: &DossierDocumentIn,
    field: &str,
) -> Result<String, ActionError> {
    if let Some(text) = &reference.inline_toml {
        return Ok(text.clone());
    }
    let id = reference.document_id.ok_or_else(|| {
        ActionError::invalid_input(vec![FieldError {
            field: field.to_owned(),
            code: "required".to_owned(),
            detail: "one of inline_toml or document_id is required".to_owned(),
        }])
    })?;
    let loaded =
        crate::documents::actions::fetch_bytes(&mut *tx, ctx.tenant, id, ctx.action).await?;
    String::from_utf8(loaded.bytes).map_err(|_| {
        ActionError::invalid_input(vec![FieldError {
            field: field.to_owned(),
            code: "invalid_utf8".to_owned(),
            detail: "the document bytes are not UTF-8 TOML".to_owned(),
        }])
    })
}

fn invalid_toml(field: &str, error: impl std::fmt::Display) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_toml".to_owned(),
        detail: error.to_string(),
    }])
}

/// Merge evidence documents into one dossier and return its canonical TOML, SHA-256 and conflicts.
#[crate::action(
    name = "blog.dossier_merge",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierMergeIn,
) -> Result<conveyor_blog::MergedDossier, ActionError> {
    let mut dossiers = Vec::with_capacity(input.documents.len());
    for (index, reference) in input.documents.iter().enumerate() {
        let field = format!("documents[{index}]");
        let text = load_dossier_toml(tx, &ctx, reference, &field).await?;
        dossiers.push(
            conveyor_blog::parse_dossier(&text).map_err(|error| invalid_toml(&field, error))?,
        );
    }
    Ok(conveyor_blog::merge(&dossiers))
}

/// Validate a dossier against the citation contract and return its verdict and coverage.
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
) -> Result<conveyor_blog::ValidationReport, ActionError> {
    let text = load_dossier_toml(tx, &ctx, &input.dossier, "dossier").await?;
    let dossier =
        conveyor_blog::parse_dossier(&text).map_err(|error| invalid_toml("dossier", error))?;
    let registry = match &input.sources_registry {
        None => None,
        Some(reference) => {
            let text = load_dossier_toml(tx, &ctx, reference, "sources_registry").await?;
            Some(
                conveyor_blog::SourceRegistry::from_toml(&text)
                    .map_err(|error| invalid_toml("sources_registry", error))?,
            )
        }
    };
    Ok(conveyor_blog::validate(
        &dossier,
        registry.as_ref(),
        input.article.as_ref(),
    ))
}

/// Return the minimal evidence for the named claims; refuse a slice covering the whole dossier.
#[crate::action(
    name = "blog.dossier_slice",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_slice(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierSliceIn,
) -> Result<conveyor_blog::Slice, ActionError> {
    let text = load_dossier_toml(tx, &ctx, &input.dossier, "dossier").await?;
    let dossier =
        conveyor_blog::parse_dossier(&text).map_err(|error| invalid_toml("dossier", error))?;
    conveyor_blog::slice(&dossier, &input.claim_ids, input.beat.as_deref()).map_err(|error| {
        let code = match error {
            conveyor_blog::SliceError::CoversWholeDossier => "slice_covers_whole_dossier",
            conveyor_blog::SliceError::NoClaimIds => "slice_requires_claim_ids",
            conveyor_blog::SliceError::UnknownClaimId(_) => "unknown_claim_id",
            conveyor_blog::SliceError::InvalidDossier(_) => "invalid_dossier",
        };
        ActionError::invalid_input(vec![FieldError {
            field: "claim_ids".to_owned(),
            code: code.to_owned(),
            detail: error.to_string(),
        }])
    })
}

/// Render the typed rows as the site repository's canonical dossier TOML.
#[crate::action(
    name = "blog.dossier_export",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_export(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: DossierExportIn,
) -> Result<conveyor_blog::ExportedDossier, ActionError> {
    Ok(conveyor_blog::export(&input.rows))
}

// ── B05 (#1717): the divergent-authoring tools ─────────────────────────────────────────────

/// `blog.framings_plan`: the three fixed framings and the beat-to-slice map, or NEEDS-SPLIT.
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
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_workflow::blog::FramingsPlanIn,
) -> Result<conveyor_workflow::blog::FramingsPlanResult, ActionError> {
    Ok(conveyor_workflow::blog::framings_plan(&input))
}

/// `blog.check_merge_plan`: the deterministic boundary/falsifier/beat-assignment guard.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckMergePlanIn {
    /// The judge's verdict.
    pub judgement: conveyor_workflow::blog::Judgement,
    /// The three argument cores the judge ranked.
    pub cores: Vec<conveyor_workflow::blog::ArgumentCore>,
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
    Ok(conveyor_workflow::blog::check_merge_plan(
        &input.judgement,
        &input.cores,
    ))
}

/// `blog.check_shape`: the seven-section order, questions bounds and claim equality.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckShapeIn {
    /// The one article draft.
    pub draft: conveyor_workflow::blog::ArticleDraft,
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
    Ok(conveyor_workflow::blog::check_shape(
        &input.draft,
        &input.manifest_claim,
    ))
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
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: BlogCheckIn,
) -> Result<conveyor_blog::CheckReport, ActionError> {
    Ok(conveyor_blog::check(&input.article, &input.vocabulary))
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
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: conveyor_blog::ClaimMapInput,
) -> Result<conveyor_blog::ClaimMapResult, ActionError> {
    conveyor_blog::claim_map(&input).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "dossier_toml".to_owned(),
            code: error.code().to_owned(),
            detail: error.to_string(),
        }])
    })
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
    /// The editor's verdict with its quoted evidence.
    pub verdict: conveyor_blog::EditorVerdict,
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
#[crate::action(
    name = "blog.review_certify",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_review_certify(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ReviewCertifyIn,
) -> Result<ReviewCertifyOut, ActionError> {
    conveyor_blog::request_verdict(&input.writer_run, &input.verifier_run).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "verifier_run".to_owned(),
            code: "self_certification_refused".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    conveyor_blog::validate_verdict(&input.verdict).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "verdict".to_owned(),
            code: "verdict_requires_quote".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    Ok(ReviewCertifyOut {
        publication_state: input.verdict.verdict.publication_state().to_string(),
        accepted: input.verdict.verdict.clears(),
    })
}

/// `blog.review_fix`: apply a fixer patch that changes only the failing beat.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewFixIn {
    /// The article beats.
    pub sections: conveyor_blog::ArticleSections,
    /// The fixer's patch: the failing beat, its replacement, and the sliced claims it saw.
    pub request: conveyor_blog::FixerRequest,
}

/// The fixed article and the beats that changed.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewFixOut {
    /// The article after the fix.
    pub sections: conveyor_blog::ArticleSections,
    /// The beats whose text changed (exactly the failing beat on success).
    pub changed_beats: Vec<String>,
}

/// Apply the fixer's patch and report the beats that changed.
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
    let next = conveyor_blog::apply_fixer(&input.sections, &input.request).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "request.failing_beat".to_owned(),
            code: "unknown_beat".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let changed_beats = conveyor_blog::changed_beats(&input.sections, &next);
    Ok(ReviewFixOut {
        sections: next,
        changed_beats,
    })
}

/// `blog.review_recheck`: record one re-check attempt and return the bounded decision.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewRecheckIn {
    /// The bounded loop state carried forward from the previous attempt.
    pub state: conveyor_blog::RecheckLoop,
    /// This attempt's outcome.
    pub attempt: conveyor_blog::Attempt,
}

/// The loop state after the attempt and the next decision.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ReviewRecheckOut {
    /// The loop state to carry to the next attempt.
    pub state: conveyor_blog::RecheckLoop,
    /// The next decision (`recheck`, `passed` or `terminal`).
    pub decision: conveyor_blog::Decision,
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
    state.record(input.attempt).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "state".to_owned(),
            code: "recheck_exhausted".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let decision = state.decision();
    Ok(ReviewRecheckOut { state, decision })
}
