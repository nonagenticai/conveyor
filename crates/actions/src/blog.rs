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
    conveyor_blog::validate_verdict(&input.verdict).map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: "verdict".to_owned(),
            code: "verdict_requires_quote".to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let accepted = input.verdict.verdict.clears();
    if !accepted {
        // The editor is the only gate that knows which checklist row failed; record it through
        // `review.reject` so the rejection is one ledger row, not a second class counter. The
        // authoring run is the run returned for rework, so its id (when it is one) is the row's
        // `run_id` — that is what the per-class rework read joins on.
        let checklist_row = input.verdict.row.checklist_row();
        let reason = if input.verdict.reason.trim().is_empty() {
            format!("the article failed review row {checklist_row}")
        } else {
            input.verdict.reason.clone()
        };
        let run_id = input.writer_run.trim().parse::<Uuid>().ok();
        let decided_by = resolve_review_decider_tx(tx, ctx.tenant, run_id, ctx.actor_id).await?;
        let _ = record_rejection_tx(
            tx,
            ctx.tenant,
            ctx.action,
            decided_by,
            review_decision_kind(&ctx.actor_kind),
            &ReviewRejectIn {
                gate: "blog.review".to_owned(),
                run_id,
                card_id: None,
                project_id: None,
                checklist_row: checklist_row.to_owned(),
                reason,
                evidence: vec![input.verdict.quote.clone()],
            },
        )
        .await?;
    }
    Ok(ReviewCertifyOut {
        publication_state: input.verdict.verdict.publication_state().to_string(),
        accepted,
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

fn review_decision_kind(actor_kind: &str) -> &'static str {
    match actor_kind {
        "user" => "human",
        "agent" => "agent",
        _ => "rule",
    }
}

/// `blog.metrics` — the blog programme's five measures, composed from the ledgers.
#[derive(Clone, Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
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
    record_rejection_tx(
        tx,
        ctx.tenant,
        ctx.action,
        ctx.actor_id,
        review_decision_kind(&ctx.actor_kind),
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
    .map_err(|error| {
        tracing::error!(%error, action, "review.reject: record the refusal");
        ActionError::internal()
    })?;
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
            decided_by_kind: review_decision_kind(&ctx.actor_kind),
            note: input.reason.as_str(),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ctx.action, "review.waive: record the waiver");
        ActionError::internal()
    })?;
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
