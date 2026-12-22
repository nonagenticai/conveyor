#![forbid(unsafe_code)]
//! B02 (#1714): commissioning and claim — `blog.start` and the `blog.brief` document.
//!
//! One unclaimed `docs/blog/BACKLOG.md` row becomes one project, one `blog_article` card and one
//! article run, exactly once. The row is first proven unclaimed through the same check
//! `blog.commission_check` exposes ([`crate::blog_commission::run_commission`]); a claimed,
//! duplicate, or unprovable row refuses before any row is written.
//!
//! **Ordering is project → card → run.** Migration 0097 makes a cardless job run unrepresentable,
//! so the card is written before the run starts, and the brief document is attached to the card
//! before the run so the workflow's first node can address its id through `run.inputs`.
//!
//! **Row-level idempotency** is keyed on `(tenant, backlog_row, slug)`, made physical by the
//! deterministic project key `BLOG-<ROW>-<SLUG>` and the project's unique `(tenant, key)` index.
//! A replay is answered **before the four claim signals are read**: once the article branch or PR
//! exists — the intended next step — a repeat call must return the existing project/card/run/
//! brief ids, never a `blog.claimed` refusal. The binding lives in the project's `meta.blog`;
//! a caller-supplied `project_key` is advisory and cannot move the binding. A card already in
//! `DOING` is returned, never reopened. `ActionSpec.idempotent` alone is not enough — that store
//! keys a caller-supplied `Idempotency-Key`, and this action must be safe without one.
//!
//! **Lanes.** The domain has five list kinds (`intake`, `active`, `waiting`, `done`, `archive`);
//! the plan's `READY` / `DOING` / `NEEDS-SPLIT` names are the board template's stages mapped onto
//! them (READY → intake, DOING → active, NEEDS-SPLIT → waiting). The mapping is returned in
//! `lanes` so a caller never hard-codes a UUID, and a missing lane is a 422, never a fallback.
//!
//! **NEEDS-SPLIT is a committed outcome, not a rollback.** A handler `Err` rolls the invocation
//! transaction back, so returning one would lose the card move the scenario requires. The handler
//! commits the `READY → NEEDS-SPLIT` move and answers `422` through `HandlerOutput.status`, the
//! same committed-refusal shape `cards.claim` uses for its `409`.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use conveyor_domain::{ListKind, Project};
use conveyor_store as store;
use conveyor_store::project::{NewProject, ProjectPatch};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::blog_commission::{
    self, BACKLOG_PATH, DEFAULT_SOURCE_REF, VERDICT_CLAIMED, VERDICT_DUPLICATE, VERDICT_UNCLAIMED,
    VERDICT_UNKNOWN,
};
use crate::integrations::github::GitHub;
use crate::invoke::{ActionError, HandlerCtx};
use crate::process::runs::process_runs_start;
use crate::process::views::ProcessRunStartIn;
use crate::spec::{FieldError, HandlerOutput};

/// The card type every commissioned article carries.
pub const BLOG_CARD_TYPE: &str = "blog_article";
/// The project type a commissioned article project carries (B01).
pub const BLOG_PROJECT_TYPE: &str = "blog_article";
/// The published process the article run executes: the one orchestration process that calls
/// `blog.research`, `blog.divergent_authoring` and `blog.review` in order (#2574).
pub const BLOG_DOING_PROCESS: &str = "blog_article.article";
/// The per-child model spend ceiling a commission freezes into its run inputs (`limits`), so the
/// orchestration's workflow children satisfy the D45 spend-budget gate before any model call.
pub const DEFAULT_ARTICLE_COST_BUDGET_USD: f64 = 10.0;
/// The fixed argument shape the workflow carries.
pub const SEVEN_BEAT_SHAPE: &str = "seven_beat";
/// The most claim batches the fixed shape accepts (R07 raised this from 3 to 8; above it
/// `blog.start` returns `NEEDS-SPLIT`, never truncation).
pub const CLAIM_BATCH_CAP: u32 = 8;
/// The project meta member that carries the row-level binding.
pub const PROJECT_BINDING: &str = "blog";
/// The card meta member naming the backlog row (the card-level mirror of the binding).
pub const CARD_ROW_META: &str = "blog_backlog_row";

/// The brief the commissioner hands over; row, slug and series come from the action input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefIn {
    /// The falsifiable claim the article tests, verbatim.
    #[serde(default)]
    pub claim: String,
    /// The research questions and stances (`RQ-3:supports`); empty for a zero-RQ article.
    #[serde(default)]
    pub rqs: Vec<String>,
    /// The source ids the article rests on.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The artefacts (repo/PR/metric) the evidence waits on.
    #[serde(default)]
    pub artefacts: Vec<String>,
    /// The evidence that must exist first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependency: Option<String>,
    /// Why this row now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why_now: Option<String>,
    /// The audience the piece serves — one of the taxonomy's audience ids (`leader`,
    /// `consultant`, `technical`). B05's `Commission` authors from this; it is checked against
    /// the pinned `docs/blog/taxonomy.json`, never a forked copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// The target word count. It must sit inside the band the row's `series` selects in the
    /// pinned taxonomy; an out-of-band target is refused before anything is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word_target: Option<u32>,
}

/// `blog.start` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlogStartIn {
    /// The backlog row (`B-042`).
    pub backlog_row: String,
    /// The article slug the row assigns.
    pub slug: String,
    /// The series the row names.
    pub series: String,
    /// Advisory only: the binding key is derived from `(backlog_row, slug)` and cannot be
    /// changed here, so a replayed command with a different key still lands on the same
    /// commissioning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_key: Option<String>,
    /// The pinned homepage ref. Absent means `main`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    /// The commissioner's brief; a fresh start requires it with a non-empty `claim`, an
    /// `audience` and a `word_target`, and any `rqs` entries in `RQ-n:stance` form (an empty
    /// list is allowed for a zero-RQ article) so `blog.contract_build` and Commission receive
    /// complete inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<BriefIn>,
    /// How many independent claim batches the brief carries. Default 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_batches: Option<u32>,
    /// The argument shape. Default [`SEVEN_BEAT_SHAPE`]; anything else is `needs_split`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    /// The planned publication date frozen into the run (`YYYY-MM-DD`). Absent takes the
    /// commission date; the orchestration's `blog.contract_build` consumes this stored value and
    /// advances it to the research hand-off's latest evidence date when the planned date is
    /// earlier, never reading a clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<String>,
    /// The spend ceiling (USD) forwarded as `run.inputs.limits.cost_budget_usd` to the research,
    /// authoring and review workflow children. Defaults to
    /// [`DEFAULT_ARTICLE_COST_BUDGET_USD`]; a positive value is required by the D45 gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_budget_usd: Option<f64>,
    /// The `repository` row the publish step targets. Absent leaves the run unconfigured: the
    /// publish step then refuses `publish_not_configured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository_id: Option<Uuid>,
    /// The publish PR's base branch. Absent defaults to `main`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

/// The lanes a commissioned article resolves to, named as the plan names them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BlogLanes {
    /// The `READY` lane (board `intake`).
    #[serde(rename = "READY")]
    pub ready: String,
    /// The `DOING` lane (board `active`).
    #[serde(rename = "DOING")]
    pub doing: String,
    /// The `NEEDS-SPLIT` lane (board `waiting`).
    #[serde(rename = "NEEDS-SPLIT")]
    pub needs_split: String,
    /// The `QA` lane (board `waiting`).
    #[serde(rename = "QA")]
    pub qa: String,
    /// The `DONE` lane (board `done`).
    #[serde(rename = "DONE")]
    pub done: String,
    /// The `ARCHIVE` lane (board `archive`).
    #[serde(rename = "ARCHIVE")]
    pub archive: String,
}

/// `blog.start` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BlogStartOut {
    /// The project the article lives in.
    pub project_id: String,
    /// The article card.
    pub card_id: String,
    /// The started run; `None` on a `needs_split` outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// The `blog.brief` document on the card.
    pub brief_document_id: String,
    /// The lanes the article resolves to.
    pub lanes: BlogLanes,
    /// `started | replayed | needs_split`.
    pub outcome: String,
    /// The reason the row was split, on a `needs_split` outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_split_reason: Option<String>,
}

/// The deterministic project key for `(backlog row, slug)`.
///
/// This is the row-level idempotency key the plan names, made physical: the project's unique
/// `(tenant, key)` index is what makes two starts for one row converge, so the caller cannot
/// change the key by supplying a different `project_key`. The caller's key is advisory (logged
/// when it differs); the binding is always `BLOG-<ROW>-<SLUG>`.
pub fn binding_key(backlog_row: &str, slug: &str) -> String {
    let mut key = format!(
        "BLOG-{}-{}",
        backlog_row.trim().to_ascii_uppercase(),
        slug.trim().to_ascii_uppercase()
    );
    key.truncate(64);
    key
}

/// Map the board's five lanes onto the plan's six names. A missing lane is a 422.
fn lanes_from(lists: &[store::list::ListRecord]) -> Result<BlogLanes, ActionError> {
    let by_kind: BTreeMap<&str, Uuid> = lists
        .iter()
        .map(|record| (record.list.kind.as_str(), record.list.id))
        .collect();
    let lane = |kind: ListKind| -> Result<String, ActionError> {
        by_kind
            .get(kind.as_str())
            .map(|id| id.to_string())
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "board_template_missing",
                    format!(
                        "the article board has no {} lane; the `standard` board template must \
                         list it",
                        kind.as_str()
                    ),
                )
            })
    };
    let waiting = lane(ListKind::Waiting)?;
    Ok(BlogLanes {
        ready: lane(ListKind::Intake)?,
        doing: lane(ListKind::Active)?,
        needs_split: waiting.clone(),
        qa: waiting,
        done: lane(ListKind::Done)?,
        archive: lane(ListKind::Archive)?,
    })
}

/// Fetch the project's board and lanes, creating the board from the `standard` template when the
/// project has none (a pre-existing project a caller named by key may predate this action).
async fn ensure_article_board(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Uuid,
) -> Result<(Uuid, BlogLanes), ActionError> {
    let code =
        conveyor_domain::Code::parse(store::board::DEFAULT_TEMPLATE_CODE).map_err(|error| {
            tracing::error!(%error, "blog.start: board template code");
            ActionError::internal()
        })?;
    let kinds = store::board::template_lanes_tx(&mut *tx, tenant, &code)
        .await
        .map_err(|error| store_error(error, "template lanes"))?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "board_template_missing",
                format!(
                    "no active board_template catalogue row lists any lane for {:?}; run the \
                     catalogue seed",
                    store::board::DEFAULT_TEMPLATE_CODE
                ),
            )
        })?;
    let board = store::board::ensure_board_from_template_tx(
        &mut *tx,
        tenant,
        project_id,
        store::board::DEFAULT_BOARD_NAME,
        &kinds,
        json!({ "default_card_type_code": BLOG_CARD_TYPE }),
    )
    .await
    .map_err(|error| store_error(error, "ensure board"))?
    .board;
    let lists = store::list::list_records_tx(&mut *tx, tenant, board.id)
        .await
        .map_err(|error| store_error(error, "list lanes"))?;
    Ok((board.id, lanes_from(&lists)?))
}

/// Persist the row-level binding on the project.
async fn write_binding(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &Project,
    binding: Value,
) -> Result<(), ActionError> {
    let mut meta = match project.meta.clone() {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    meta.insert(PROJECT_BINDING.to_owned(), binding);
    let patch = ProjectPatch {
        meta: Some(Value::Object(meta)),
        ..Default::default()
    };
    store::project::update_project_tx(&mut *tx, tenant, project.id, project.version, &patch)
        .await
        .map_err(|error| {
            tracing::error!(%error, "write the blog project binding");
            ActionError::internal()
        })?;
    Ok(())
}

/// A refusal that writes nothing: the claim check has already answered.
fn refuse_claimed(out: &blog_commission::CommissionCheckOut) -> ActionError {
    match out.verdict.as_str() {
        VERDICT_DUPLICATE => ActionError::new(
            422,
            "blog.duplicate_subject",
            format!(
                "{} rows assign this slug; BLOG-SPEC §14 allows exactly one",
                out.assignment_count
            ),
        ),
        VERDICT_CLAIMED => match out.signals.first_match() {
            Some((signal, evidence)) => ActionError::new(
                422,
                "blog.claimed",
                format!("the slug is already claimed by {signal}: {evidence}"),
            ),
            None => ActionError::new(
                422,
                "blog.claimed",
                "the backlog row is not open for commissioning (only an open row is claimable)",
            ),
        },
        _ => ActionError::new(
            422,
            "blog.unknown",
            "the claim cannot be proven unclaimed: the register or a claim signal could not be read",
        ),
    }
}

/// Build the nine-field brief plus `claim_batches` from the validated commissioner brief.
fn build_brief(
    input: &BlogStartIn,
    row: &blog_commission::BacklogRow,
    brief: &BriefIn,
    claim_batches: u32,
) -> Value {
    let dependency = brief.dependency.clone().unwrap_or_else(|| {
        if row.status.starts_with("blocked") {
            row.status.clone()
        } else {
            "none".to_owned()
        }
    });
    let rqs: Vec<String> = brief
        .rqs
        .iter()
        .map(|entry| entry.trim().to_owned())
        .filter(|entry| !entry.is_empty())
        .collect();
    json!({
        "row": input.backlog_row.trim(),
        "slug": input.slug.trim().to_ascii_lowercase(),
        "series": input.series.trim(),
        "claim": brief.claim.clone(),
        "rqs": rqs,
        "sources": brief.sources.clone(),
        "artefacts": brief.artefacts.clone(),
        "dependency": dependency,
        "why_now": brief.why_now.clone().unwrap_or_default(),
        // B05 authors from these; the brief carries them so the commission is not re-derived.
        "audience": brief.audience.as_deref().map(str::trim).unwrap_or(""),
        "word_target": brief.word_target.unwrap_or(0),
        "claim_batches": claim_batches,
    })
}

/// Read the pinned taxonomy the brief's audience and word target are validated against.
///
/// The taxonomy is homepage data read at the same `source_ref` as the register; it is never
/// vendored. An unreadable or malformed taxonomy refuses the start (fail closed) rather than
/// passing a brief the action could not check.
async fn read_taxonomy(
    github: &GitHub,
    reference: &str,
) -> Result<conveyor_blog::Taxonomy, ActionError> {
    let file = github
        .file_at(
            &blog_commission::homepage(),
            blog_commission::TAXONOMY_PATH,
            Some(reference),
        )
        .await
        .map_err(|error| {
            ActionError::new(
                422,
                "blog.unknown",
                format!(
                    "{} could not be read: {error}",
                    blog_commission::TAXONOMY_PATH
                ),
            )
        })?;
    let text = String::from_utf8(file.content).map_err(|_| {
        ActionError::new(
            422,
            "blog.unknown",
            format!("{} is not UTF-8", blog_commission::TAXONOMY_PATH),
        )
    })?;
    conveyor_blog::vocabulary::parse_taxonomy(&text).map_err(|error| {
        ActionError::new(
            422,
            "blog.unknown",
            format!("{} is malformed: {error}", blog_commission::TAXONOMY_PATH),
        )
    })
}

/// Require the commissioner's brief on a fresh start.
///
/// Downstream `blog.contract_build` and B05's `Commission` need the claim, `id:stance` RQ pairs,
/// audience and word target. A register-derived start cannot supply those from `BACKLOG.md`
/// (which carries only bare RQ ids and no claim/audience), so an absent brief is a typed input
/// refusal before any project, card or run is written.
fn require_brief(brief: Option<&BriefIn>) -> Result<&BriefIn, ActionError> {
    brief.ok_or_else(|| {
        ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "brief_required".to_owned(),
            detail: "blog.start requires a brief with claim, audience and word_target, and any \
                     rqs entries as RQ-n:stance, so downstream contract_build and Commission \
                     inputs are complete"
                .to_owned(),
        }])
    })
}

/// Validate the brief's required fields and its taxonomy-backed audience, word target and stances.
///
/// Local presence and `RQ-n:stance` syntax are checked before the taxonomy read; an unknown
/// audience, out-of-band word target or unknown stance is a `422` before any project, card or run
/// is written.
async fn validate_brief(
    github: &GitHub,
    reference: &str,
    series: &str,
    brief: &BriefIn,
) -> Result<(), ActionError> {
    let mut errors = Vec::new();
    if brief.claim.trim().is_empty() {
        errors.push(FieldError {
            field: "brief.claim".to_owned(),
            code: "claim_empty".to_owned(),
            detail: "the brief carries no claim".to_owned(),
        });
    }
    let audience = brief.audience.as_deref().map(str::trim);
    let audience_ok = matches!(audience, Some(value) if !value.is_empty());
    if !audience_ok {
        errors.push(FieldError {
            field: "brief.audience".to_owned(),
            code: "audience_required".to_owned(),
            detail:
                "the brief must name a taxonomy audience id (`leader`, `consultant`, `technical`)"
                    .to_owned(),
        });
    }
    if brief.word_target.is_none() {
        errors.push(FieldError {
            field: "brief.word_target".to_owned(),
            code: "word_target_required".to_owned(),
            detail: "the brief must carry a word_target inside the series word band".to_owned(),
        });
    }
    let mut stances = Vec::new();
    for raw in &brief.rqs {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((id, stance)) = entry.split_once(':') else {
            errors.push(FieldError {
                field: "brief.rqs".to_owned(),
                code: "pair_format".to_owned(),
                detail: format!("rqs entry {entry:?} is not an id:stance pair"),
            });
            continue;
        };
        let id = id.trim();
        let stance = stance.trim();
        if id.is_empty() || stance.is_empty() {
            errors.push(FieldError {
                field: "brief.rqs".to_owned(),
                code: "pair_format".to_owned(),
                detail: format!("rqs entry {entry:?} has an empty id or stance"),
            });
            continue;
        }
        stances.push(stance.to_owned());
    }
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    let taxonomy = read_taxonomy(github, reference).await?;
    if let Some(audience) = audience
        && !taxonomy.knows_audience(audience)
    {
        errors.push(FieldError {
            field: "brief.audience".to_owned(),
            code: "vocab_unknown_audience".to_owned(),
            detail: format!("audience {audience:?} is not one of the taxonomy's audience ids"),
        });
    }
    if let Some(target) = brief.word_target {
        let band = taxonomy.word_band(series).ok_or_else(|| {
            ActionError::invalid_input(vec![FieldError {
                field: "brief.word_target".to_owned(),
                code: "series_not_in_taxonomy".to_owned(),
                detail: format!("series {series:?} has no word band in the taxonomy"),
            }])
        })?;
        if !(band[0]..=band[1]).contains(&u64::from(target)) {
            errors.push(FieldError {
                field: "brief.word_target".to_owned(),
                code: "word_target_out_of_band".to_owned(),
                detail: format!(
                    "word_target {target} is outside the {series} band {}–{}",
                    band[0], band[1]
                ),
            });
        }
    }
    for stance in stances {
        if !taxonomy.stance.contains(stance.as_str()) {
            errors.push(FieldError {
                field: "brief.rqs".to_owned(),
                code: "vocab_unknown_stance".to_owned(),
                detail: format!(
                    "research question stance {stance:?} is not one of the taxonomy's stance ids"
                ),
            });
        }
    }
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn store_error(error: impl std::fmt::Display, what: &str) -> ActionError {
    tracing::error!(%error, "blog.start: {what}");
    ActionError::internal()
}

/// The `needs_split` verdict, before any run is planned.
fn split_reason(input: &BlogStartIn, claim_batches: u32) -> Option<String> {
    let shape = input
        .shape
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(SEVEN_BEAT_SHAPE);
    if shape != SEVEN_BEAT_SHAPE {
        return Some(format!(
            "the row needs a workflow other than the fixed seven-beat shape ({shape})"
        ));
    }
    if claim_batches > CLAIM_BATCH_CAP {
        return Some(format!(
            "claim_batches is {claim_batches}; the fixed seven-beat shape carries at most \
             {CLAIM_BATCH_CAP}"
        ));
    }
    None
}

/// Commission one unclaimed row into a project, card, brief and run.
#[crate::action(
    name = "blog.start",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "documents:write", "processes:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BlogStartIn,
) -> Result<HandlerOutput<BlogStartOut>, ActionError> {
    let slug = blog_commission::validate_slug(&input.slug)?;
    let backlog_row = input.backlog_row.trim().to_owned();
    let series = input.series.trim().to_owned();
    if backlog_row.is_empty() {
        return Err(ActionError::new(
            422,
            "invalid_input",
            "backlog_row must not be empty",
        ));
    }
    if series.is_empty() {
        return Err(ActionError::new(
            422,
            "invalid_input",
            "series must not be empty",
        ));
    }
    let reference = input
        .source_ref
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_SOURCE_REF)
        .to_owned();
    let published = match input
        .published
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(raw) => NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map_err(|_| {
                ActionError::invalid_input(vec![FieldError {
                    field: "published".to_owned(),
                    code: "date_format".to_owned(),
                    detail: format!("published {raw:?} is not YYYY-MM-DD"),
                }])
            })?
            .format("%Y-%m-%d")
            .to_string(),
        None => chrono::Utc::now()
            .date_naive()
            .format("%Y-%m-%d")
            .to_string(),
    };
    let tenant = ctx.tenant;
    let actor = ctx.actor_id;

    // ── replay first: an existing binding is the answer, before any signal is read ───────
    //
    // Once the article branch or PR exists — the intended next step — a repeat call must still
    // return the ids it commissioned. Reading the four signals first would turn that replay
    // into a `blog.claimed` refusal, so the binding is the first thing this action consults.
    let key = binding_key(&backlog_row, &slug);
    if let Some(raw) = input.project_key.as_deref() {
        let requested = raw.trim().to_ascii_uppercase();
        if requested != key {
            tracing::info!(
                requested,
                binding = %key,
                "blog.start: project_key is advisory; the binding is keyed on the backlog row \
                 and slug"
            );
        }
    }
    let existing = store::project::get_project_by_key_tx(&mut *tx, tenant, &key)
        .await
        .map_err(|error| store_error(error, "read the article project"))?;
    if let Some(project) = existing.as_ref()
        && let Some(binding) = project
            .meta
            .get(PROJECT_BINDING)
            .filter(|value| value.is_object())
    {
        return replay_bound(tx, tenant, project, binding, &backlog_row, &slug, &key).await;
    }

    // ── a first start: the claim check, before any write ─────────────────────────────────
    let Some(github) = blog_commission::github_client(&mut *tx, &ctx).await else {
        return Err(ActionError::new(
            422,
            "blog.unknown",
            "GitHub is not configured, so the claim cannot be proven unclaimed",
        ));
    };
    // P4.8: freeze the ref to its immutable 40-hex commit at commission time. Every read below
    // (register, taxonomy, claim signals) and every later child uses this pinned SHA, so a
    // commission and its replay read the same homepage bytes.
    let reference = blog_commission::resolve_source_ref(&github, &reference)
        .await
        .map_err(|error| {
            ActionError::new(
                422,
                "source_ref_unresolved",
                format!(
                    "source_ref {:?} could not be resolved to a 40-hex commit SHA: {error}",
                    reference
                ),
            )
        })?;
    let check = blog_commission::run_commission(&github, &backlog_row, &slug, &reference).await;
    if check.verdict != VERDICT_UNCLAIMED {
        debug_assert!(
            matches!(
                check.verdict.as_str(),
                VERDICT_CLAIMED | VERDICT_DUPLICATE | VERDICT_UNKNOWN
            ),
            "the commission check returns one of the four verdicts"
        );
        return Err(refuse_claimed(&check));
    }
    let row = blog_commission::read_backlog(&github, &reference)
        .await
        .map_err(|reason| {
            ActionError::new(
                422,
                "blog.unknown",
                format!("the register could not be read again: {reason}"),
            )
        })?
        .into_iter()
        .find(|row| row.id == backlog_row && row.slug == slug)
        .ok_or_else(|| {
            ActionError::new(
                422,
                "blog.unknown",
                format!("{backlog_row} no longer assigns {slug} in {BACKLOG_PATH}"),
            )
        })?;
    if !row.series.eq_ignore_ascii_case(&series) {
        return Err(ActionError::new(
            422,
            "invalid_input",
            format!(
                "the register assigns {backlog_row} to series {:?}, not {series:?}",
                row.series
            ),
        ));
    }

    // ── the brief, before any write ─────────────────────────────────────────────────────
    // Downstream contract_build and B05's Commission need the claim, id:stance RQ pairs,
    // audience and word target from the brief. Refuse an absent or incomplete brief before a
    // project, card or run exists; the register's series spelling selects the word band.
    let brief_in = require_brief(input.brief.as_ref())?;
    validate_brief(&github, &reference, &row.series, brief_in).await?;

    // ── the project, resolved by its deterministic tenant-scoped key ────────────────────
    // The insert carries NO binding: the binding is written only after the project's card and
    // run exist, so a returned binding is an existing commissioning, never this call's own
    // half-written insert. Two concurrent starts converge on `ON CONFLICT DO NOTHING`; the
    // loser's read blocks until the winner commits, so it sees the winner's binding and replays
    // in the check just below.
    let project = store::project::ensure_project_tx(
        &mut *tx,
        tenant,
        &NewProject {
            key: key.clone(),
            name: format!("Blog article — {slug}"),
            description: format!("Commissioned from {BACKLOG_PATH} row {backlog_row}."),
            status: Some("active".to_owned()),
            programme_id: None,
            portfolio_id: None,
            tranche_id: None,
            project_type_code: Some(BLOG_PROJECT_TYPE.to_owned()),
            phase_code: None,
            owner_user_id: Some(actor),
            repo_url: None,
            meta: Value::Object(serde_json::Map::new()),
        },
    )
    .await
    .map_err(|error| match error {
        store::project::ProjectStoreError::Parent(parent) => {
            tracing::error!(%parent, "blog.start: project parent");
            ActionError::internal()
        }
        other => store_error(other, "ensure the article project"),
    })?;

    // A concurrent winner may have committed its binding while this transaction blocked on the
    // unique key. Replay it rather than open a second card.
    if let Some(binding) = project
        .meta
        .get(PROJECT_BINDING)
        .filter(|value| value.is_object())
    {
        return replay_bound(tx, tenant, &project, binding, &backlog_row, &slug, &key).await;
    }

    let (board_id, lanes) = ensure_article_board(&mut *tx, tenant, project.id).await?;
    let card_type = store::board::get_card_type_by_code_tx(&mut *tx, tenant, BLOG_CARD_TYPE)
        .await
        .map_err(|error| store_error(error, "read the blog_article card type"))?
        .filter(|card_type| card_type.is_active)
        .ok_or_else(|| {
            ActionError::new(
                422,
                "card_type_missing",
                format!("no active card_type row has the code {BLOG_CARD_TYPE:?}"),
            )
        })?;

    // ── project → card in READY → brief → run ──────────────────────────────────────────
    store::position::lock_board_tx(&mut *tx, tenant, board_id)
        .await
        .map_err(|error| store_error(error, "lock the board"))?;
    let ready = Uuid::parse_str(&lanes.ready).map_err(|_| ActionError::internal())?;
    let position = store::position::next_card_position_tx(&mut *tx, tenant, board_id, ready)
        .await
        .map_err(|error| store_error(error, "card position"))?;
    let mut new_card = store::card::NewCard::new(
        ready,
        card_type.id,
        format!("Blog article — {slug}"),
        position,
    );
    new_card.created_by = Some(actor);
    new_card.description = format!("Commissioned from {BACKLOG_PATH} row {backlog_row}.");
    new_card.meta = json!({
        (CARD_ROW_META): backlog_row,
        "blog_slug": slug,
        "blog_series": series,
        "blog_lane": "READY",
    });
    let card = store::card::insert_card_tx(&mut *tx, tenant, &new_card)
        .await
        .map_err(|error| store_error(error, "create the article card"))?;

    let claim_batches = input.claim_batches.unwrap_or(1);
    let brief = build_brief(&input, &row, brief_in, claim_batches);
    let body = serde_json::to_string_pretty(&brief).map_err(|_| ActionError::internal())?;
    let content_hash = sha256_hex(body.as_bytes());
    let brief_document_id = Uuid::now_v7();
    store::document::create_document_tx(
        &mut *tx,
        tenant,
        &store::document::NewDocument {
            id: brief_document_id,
            project_id: Some(project.id),
            card_id: Some(card.id),
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("blog.brief — {backlog_row} {slug}"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body.clone()),
            external_ref: None,
            meta: json!({
                "type": "blog.brief",
                "content_type": "application/json",
                "size_bytes": body.len() as i64,
                "brief": brief,
            }),
            publishable: false,
            category: None,
            unit: Some(backlog_row.clone()),
            created_by: Some(actor),
            updated_by: Some(actor),
        },
    )
    .await
    .map_err(|error| store_error(error, "attach the blog.brief document"))?;

    if let Some(reason) = split_reason(&input, claim_batches) {
        let waiting = Uuid::parse_str(&lanes.needs_split).map_err(|_| ActionError::internal())?;
        let moved = move_card(tx, tenant, &card, waiting, board_id).await?;
        let mut meta = moved.meta.clone();
        meta["blog_lane"] = json!("NEEDS-SPLIT");
        meta["needs_split_reason"] = json!(reason);
        store::card::set_card_meta_tx(&mut *tx, tenant, moved.card.id, &meta, moved.card.version)
            .await
            .map_err(|error| store_error(error, "record the split on the card"))?
            .ok_or_else(|| ActionError::new(409, "conflict", "the card moved while splitting"))?;
        write_binding(
            &mut *tx,
            tenant,
            &project,
            json!({
                "backlog_row": backlog_row,
                "slug": slug,
                "series": series,
                "card_id": card.id.to_string(),
                "brief_document_id": brief_document_id.to_string(),
                "lane": "NEEDS-SPLIT",
                "needs_split_reason": reason,
            }),
        )
        .await?;
        return Ok(HandlerOutput {
            value: BlogStartOut {
                project_id: project.id.to_string(),
                card_id: card.id.to_string(),
                run_id: None,
                brief_document_id: brief_document_id.to_string(),
                lanes,
                outcome: "needs_split".to_owned(),
                needs_split_reason: Some(reason),
            },
            status: 422,
            etag: None,
        });
    }

    let doing = Uuid::parse_str(&lanes.doing).map_err(|_| ActionError::internal())?;
    move_card(tx, tenant, &card, doing, board_id).await?;

    // The orchestration process addresses the brief through the run's inputs; the card is the
    // run's scope and already exists (0097). `rqs` stays an array (the research plan takes it
    // typed); `rqs_text` is its scalar rendering for the outline prompt; `published` freezes the
    // planned contract date into the run so `blog.contract_build` is deterministic, never the
    // clock, and the contract advances it to the research hand-off's latest evidence date when a
    // copied run input is stale.
    let cost_budget_usd = input
        .cost_budget_usd
        .unwrap_or(DEFAULT_ARTICLE_COST_BUDGET_USD);
    if !cost_budget_usd.is_finite() || cost_budget_usd <= 0.0 {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "cost_budget_usd".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "cost_budget_usd must be a positive number".to_owned(),
        }]));
    }
    let rqs = brief.get("rqs").cloned().unwrap_or_else(|| json!([]));
    let rqs_text = rqs
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    // Every brief RQ travels in `rqs` (the publish register edit applies one edit per manifest
    // RQ; a zero-RQ brief leaves the list empty).
    let base = input
        .base
        .as_deref()
        .map(str::trim)
        .filter(|branch| !branch.is_empty())
        .unwrap_or("main")
        .to_owned();
    let started = process_runs_start(
        &mut *tx,
        ctx,
        ProcessRunStartIn {
            card_id: card.id,
            process_id: None,
            process_key: Some(BLOG_DOING_PROCESS.to_owned()),
            inputs: json!({
                "brief_document_id": brief_document_id.to_string(),
                "backlog_row": backlog_row,
                "slug": slug,
                "series": series,
                "claim": brief.get("claim").cloned().unwrap_or(Value::Null),
                "rqs": rqs,
                "rqs_text": rqs_text,
                "sources": brief.get("sources").cloned().unwrap_or_else(|| json!([])),
                "artefacts": brief.get("artefacts").cloned().unwrap_or_else(|| json!([])),
                "audience": brief.get("audience").cloned().unwrap_or(Value::Null),
                "word_target": brief.get("word_target").cloned().unwrap_or(Value::Null),
                "claim_batches": claim_batches,
                "source_ref": reference,
                "published": published,
                "repository_id": input.repository_id,
                "base": base,
                "limits": {"cost_budget_usd": cost_budget_usd},
            }),
            job_binding_id: None,
            release_hash: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
        },
    )
    .await?;
    let run_id = started.value.id.clone();

    // Refresh the card's version: the run start does not move it, but a concurrent writer may
    // have. The move itself is the committed lane change; this mirrors the run and brief ids.
    let current = store::card::get_card_record_tx(&mut *tx, tenant, card.id)
        .await
        .map_err(|error| store_error(error, "re-read the article card"))?
        .ok_or_else(|| ActionError::resource_not_found("the article card"))?;
    let mut meta = current.meta.clone();
    meta["blog_lane"] = json!("DOING");
    meta["blog_run_id"] = json!(run_id);
    meta["blog_brief_document_id"] = json!(brief_document_id.to_string());
    store::card::set_card_meta_tx(
        &mut *tx,
        tenant,
        current.card.id,
        &meta,
        current.card.version,
    )
    .await
    .map_err(|error| store_error(error, "record the run on the card"))?
    .ok_or_else(|| ActionError::new(409, "conflict", "the card moved while starting"))?;

    write_binding(
        &mut *tx,
        tenant,
        &project,
        json!({
            "backlog_row": backlog_row,
            "slug": slug,
            "series": series,
            "card_id": card.id.to_string(),
            "brief_document_id": brief_document_id.to_string(),
            "run_id": run_id,
            "lane": "DOING",
        }),
    )
    .await?;

    Ok(HandlerOutput::created(BlogStartOut {
        project_id: project.id.to_string(),
        card_id: card.id.to_string(),
        run_id: Some(run_id),
        brief_document_id: brief_document_id.to_string(),
        lanes,
        outcome: "started".to_owned(),
        needs_split_reason: None,
    }))
}

/// Move a card to a lane and return its fresh record.
async fn move_card(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    card: &conveyor_domain::Card,
    to_list: Uuid,
    board_id: Uuid,
) -> Result<store::card::CardRecord, ActionError> {
    let position = store::position::next_card_position_tx(&mut *tx, tenant, board_id, to_list)
        .await
        .map_err(|error| store_error(error, "lane position"))?;
    let moved =
        store::card::move_card_tx(&mut *tx, tenant, card.id, to_list, position, card.version)
            .await
            .map_err(|error| store_error(error, "move the article card"))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "conflict",
                    "the card moved between the read and the lane change",
                )
            })?;
    store::card::get_card_record_tx(&mut *tx, tenant, moved.id)
        .await
        .map_err(|error| store_error(error, "re-read the moved card"))?
        .ok_or_else(|| ActionError::resource_not_found("the moved article card"))
}

/// Replay a project that already carries a binding, or refuse a binding for another row.
///
/// The binding is keyed on `(backlog_row, slug)`; a project whose binding names another row is
/// a different commissioning and must not be silently reused.
async fn replay_bound(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &Project,
    binding: &Value,
    backlog_row: &str,
    slug: &str,
    key: &str,
) -> Result<HandlerOutput<BlogStartOut>, ActionError> {
    let same = binding.get("backlog_row").and_then(Value::as_str) == Some(backlog_row)
        && binding.get("slug").and_then(Value::as_str) == Some(slug);
    if !same {
        return Err(ActionError::new(
            409,
            "blog.project_conflict",
            format!(
                "project {key} is already bound to backlog row {:?}; the same slug cannot be \
                 commissioned twice",
                binding
                    .get("backlog_row")
                    .and_then(Value::as_str)
                    .unwrap_or("?")
            ),
        ));
    }
    replay(tx, tenant, project, binding).await
}

/// Serve the existing binding: the same ids, or the same committed `needs_split` refusal.
async fn replay(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &Project,
    binding: &Value,
) -> Result<HandlerOutput<BlogStartOut>, ActionError> {
    let card_id: Uuid = binding
        .get("card_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "blog.project_conflict",
                "the project binding names no card; it was written by another producer",
            )
        })?;
    let card = store::card::get_card_record_tx(&mut *tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "read the bound card"))?
        .ok_or_else(|| ActionError::resource_not_found("the bound article card"))?;
    let lists = store::list::list_records_tx(&mut *tx, tenant, card.card.board_id)
        .await
        .map_err(|error| store_error(error, "read the bound board"))?;
    let lanes = lanes_from(&lists)?;
    let brief_document_id = binding
        .get("brief_document_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if let Some(reason) = binding.get("needs_split_reason").and_then(Value::as_str) {
        return Ok(HandlerOutput {
            value: BlogStartOut {
                project_id: project.id.to_string(),
                card_id: card_id.to_string(),
                run_id: None,
                brief_document_id,
                lanes,
                outcome: "needs_split".to_owned(),
                needs_split_reason: Some(reason.to_owned()),
            },
            status: 422,
            etag: None,
        });
    }
    let run_id = binding
        .get("run_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(HandlerOutput::ok(BlogStartOut {
        project_id: project.id.to_string(),
        card_id: card_id.to_string(),
        run_id,
        brief_document_id,
        lanes,
        outcome: "replayed".to_owned(),
        needs_split_reason: None,
    }))
}
