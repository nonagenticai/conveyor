//! B09 (#1721) — the blog content contract's three pure builtins.
//!
//! `blog.manifest_parse`, `blog.vocabulary_load` and `blog.contract_check` are read-only: they
//! touch no row, no file and no clock. The article bytes and the pinned vocabulary (read at
//! B01's `content_ref` by the caller, never vendored here) arrive in the input; the pure engine
//! in `conveyor-blog` returns the findings and the `contract-evidence.json` document. The
//! `blog-contract` gate and procedure call `blog.contract_check`; they are wired where the
//! programme needs them, not here.

use base64::Engine as _;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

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
