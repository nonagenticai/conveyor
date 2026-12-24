//! R15-A of the research capability (`docs/plans/research-capability/README.md` §4.1 principle
//! 6; PLAN.md § R15-A; tracking issue #3423): content-rights predicates over the `rights`
//! snapshots recorded on `research_source` and `research_evidence`, and (R20-A, S1) the
//! per-(action × use_basis) grant evaluator with territory, attribution, expiry and link-only
//! checks.
//!
//! A rights snapshot is a JSON object such as
//! `{"default_display":"restricted","store":true,"process":true,"export":false,
//! "redistribute":false}`. The kernel refuses only on an **explicit** denial — a boolean set to
//! `false`, or the `restricted` display class — so a snapshot that does not name a field does
//! not deny it:
//!
//! * `store_allowed` / `process_allowed` — `store` / `process` is not explicitly `false`;
//! * `redistribute_allowed` — `redistribute` is not explicitly `false`;
//! * `merge_rights_snapshot` — a rights snapshot merged over a default rights object (the
//!   snapshot's keys win, missing keys are filled from the defaults);
//! * `display_allowed` — `display` is not explicitly `false` (the gated tenant read API: a
//!   caller holding `research:read` may read a `restricted`-class record, it carries its
//!   rights snapshot);
//! * `export_allowed` — `display` and `export` are not explicitly `false` and the display class
//!   is not `restricted`: an export bundle (and a published artifact's rendering) leaves the
//!   gated read API, so restricted display material is refused there.
//!
//! ## R20-A — rights as (action × use_basis)
//!
//! Every existing predicate now delegates to [`evaluate_use`], which evaluates **one**
//! `use_basis` ([`USE_BASES`]: `store`, `display`, `export`, `analysis_input`, `redistribute`,
//! `provider_send`, `model_inference`, `translation`) for **one** action and honours:
//!
//! * an explicit per-basis boolean (`use_bases.<basis>` in the snapshot, or a top-level key
//!   named after the basis), falling back to the legacy flags (`store`, `display`, `export`,
//!   `process`, `redistribute`) so a legacy snapshot evaluates exactly as before;
//! * `territories` / `territory` (an array or a string of territory codes): a territory-
//!   constrained snapshot allows the use only for a listed territory (or `*` / `world`);
//! * `expires_at` / `valid_until` (RFC 3339): an expired snapshot refuses every use;
//! * `attribution_required: true` (or `attribution: "required"`): a basis that publishes or
//!   sends the content (display, export, redistribute, provider_send, model_inference,
//!   translation) needs the caller to carry the attribution text;
//! * `link_only: true` or `zone: "link_only"`: only the gated `display` use is allowed.
//!
//! The per-subject grant rows (`research_rights_grant`, append-only: a change is a new row)
//! are an override layer: the latest row per (subject, action, use_basis) wins, a subject row
//! beats a tenant row, and an exact action beats the `*` wildcard. [`apply_grants`] folds the
//! current grants into an effective snapshot and [`evaluate_subject_use_tx`] is the database-
//! backed entry point the enforcement sites call.
//!
//! The enforcement points are `research.evidence_get` / `research.source_get` (typed
//! `409 rights_denied` on an explicit `display: false`), `research.output_compile` (same, over
//! every evidence row the output snapshot references) and `research.output_export` (typed
//! `409 rights_denied` when any referenced evidence row's snapshot refuses export); the
//! analysis-input, generated-draft inference and document-source rights gates evaluate their
//! own basis through [`evaluate_subject_use_tx`].

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Map, Value};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed `use_basis` vocabulary (R20-A, S1).
pub const USE_BASES: [&str; 8] = [
    "store",
    "display",
    "export",
    "analysis_input",
    "redistribute",
    "provider_send",
    "model_inference",
    "translation",
];

/// The closed `subject_kind` vocabulary of a `research_rights_grant` row.
pub const GRANT_SUBJECT_KINDS: [&str; 3] = ["tenant", "source", "evidence"];

/// The action wildcard a grant row may name: it applies to every action.
pub const ANY_ACTION: &str = "*";

/// Bases whose use shows or sends the content, so an attribution requirement binds them.
const ATTRIBUTION_BASES: [&str; 6] = [
    "display",
    "export",
    "redistribute",
    "provider_send",
    "model_inference",
    "translation",
];

fn display_class(rights: &Value) -> Option<&str> {
    rights
        .get("default_display")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|class| !class.is_empty())
}

fn explicit_denied(rights: &Value, key: &str) -> bool {
    rights.get(key).and_then(Value::as_bool) == Some(false)
}

/// The evaluation context of one use check: the territory the use happens in, the attribution
/// the caller will carry, and the instant ("now" when omitted — an expired snapshot refuses).
#[derive(Clone, Debug, Default)]
pub struct UseCheck<'a> {
    /// The territory code of the use, when known (e.g. `NL`, `EU`).
    pub territory: Option<&'a str>,
    /// The attribution text the caller will carry for the use, when any.
    pub attribution: Option<&'a str>,
    /// The instant to evaluate expiry against; `None` means the current time.
    pub at: Option<DateTime<Utc>>,
}

/// The verdict of one (action × use_basis) evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsVerdict {
    /// Whether the use is allowed.
    pub allowed: bool,
    /// The machine reason when refused: `denied`, `expired`, `territory`,
    /// `attribution_required`, `link_only` or `unknown_use_basis`.
    pub reason: Option<&'static str>,
    /// The basis the verdict was evaluated for.
    pub use_basis: String,
    /// Whether the snapshot (or a grant) requires attribution for this use.
    pub attribution_required: bool,
    /// The attribution text recorded with the snapshot or grant, when any.
    pub attribution: Option<String>,
    /// Whether the snapshot is in a link-only zone.
    pub link_only: bool,
}

impl RightsVerdict {
    fn deny(use_basis: &str, reason: &'static str) -> Self {
        Self {
            allowed: false,
            reason: Some(reason),
            use_basis: use_basis.to_owned(),
            attribution_required: false,
            attribution: None,
            link_only: false,
        }
    }
}

fn bool_at(rights: &Value, key: &str) -> Option<bool> {
    rights.get(key).and_then(Value::as_bool)
}

/// The explicit per-basis boolean of a snapshot: `use_bases.<basis>` first, then the top-level
/// key named after the basis.
fn basis_flag(rights: &Value, basis: &str) -> Option<bool> {
    if let Some(map) = rights.get("use_bases").and_then(Value::as_object)
        && let Some(value) = map.get(basis).and_then(Value::as_bool)
    {
        return Some(value);
    }
    rights.get(basis).and_then(Value::as_bool)
}

fn link_only(rights: &Value) -> bool {
    rights.get("link_only").and_then(Value::as_bool) == Some(true)
        || rights
            .get("zone")
            .and_then(Value::as_str)
            .map(|zone| zone.trim().eq_ignore_ascii_case("link_only"))
            .unwrap_or(false)
}

/// The territory codes a snapshot constrains the use to, when it names any. `None` means the
/// snapshot does not constrain territory.
fn territories(rights: &Value) -> Option<Vec<String>> {
    let value = rights
        .get("territories")
        .or_else(|| rights.get("territory_allowed"))
        .or_else(|| rights.get("territory"))?;
    let mut codes: Vec<String> = Vec::new();
    match value {
        Value::String(code) => {
            let code = code.trim();
            if !code.is_empty() {
                codes.push(code.to_owned());
            }
        }
        Value::Array(items) => {
            for item in items {
                if let Some(code) = item.as_str() {
                    let code = code.trim();
                    if !code.is_empty() {
                        codes.push(code.to_owned());
                    }
                }
            }
        }
        _ => {}
    }
    (!codes.is_empty()).then_some(codes)
}

fn expiry(rights: &Value) -> Option<DateTime<Utc>> {
    let raw = rights
        .get("expires_at")
        .or_else(|| rights.get("valid_until"))
        .and_then(Value::as_str)?;
    DateTime::parse_from_rfc3339(raw.trim())
        .ok()
        .map(|instant| instant.with_timezone(&Utc))
}

fn attribution_required(rights: &Value) -> bool {
    rights.get("attribution_required").and_then(Value::as_bool) == Some(true)
        || rights
            .get("attribution")
            .and_then(Value::as_str)
            .map(|text| text.trim().eq_ignore_ascii_case("required"))
            .unwrap_or(false)
}

fn attribution_text(rights: &Value) -> Option<String> {
    let text = rights
        .get("attribution_text")
        .and_then(Value::as_str)
        .or_else(|| {
            rights
                .get("attribution")
                .and_then(Value::as_str)
                .filter(|text| {
                    let lowered = text.trim().to_ascii_lowercase();
                    !matches!(lowered.as_str(), "" | "required" | "none")
                })
        })?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Whether the snapshot permits storing the content (`store` is not explicitly `false`).
pub fn store_allowed(rights: &Value) -> bool {
    use_allowed(rights, "store")
}

/// Whether the snapshot permits processing the content (`process` is not explicitly `false`).
pub fn process_allowed(rights: &Value) -> bool {
    !explicit_denied(rights, "process")
}

/// Whether the snapshot permits display inside the gated tenant read API: refused only on an
/// explicit `display: false`. The `restricted` display class stays readable by a caller holding
/// `research:read` and is refused on the un-gated export surface ([`export_allowed`]).
pub fn display_allowed(rights: &Value) -> bool {
    use_allowed(rights, "display")
}

/// Whether the snapshot permits an export bundle that leaves the gated read API: refused on an
/// explicit `display: false` or `export: false`, or the `restricted` display class.
pub fn export_allowed(rights: &Value) -> bool {
    use_allowed(rights, "export")
}

/// Whether the snapshot permits using the content as an analysis input: `process` is not
/// explicitly `false` and the content may be stored.
pub fn analysis_input_allowed(rights: &Value) -> bool {
    use_allowed(rights, "analysis_input")
}

/// Whether the snapshot permits redistributing the content (`redistribute` is not explicitly
/// `false`).
pub fn redistribute_allowed(rights: &Value) -> bool {
    use_allowed(rights, "redistribute")
}

/// Whether the snapshot permits sending the content to a third-party provider (`process` is not
/// explicitly `false` and `provider_send` is not explicitly `false`).
pub fn provider_send_allowed(rights: &Value) -> bool {
    use_allowed(rights, "provider_send")
}

/// Whether the snapshot permits sending the content to a model for inference (`process` is not
/// explicitly `false` and `model_inference` is not explicitly `false`).
pub fn model_inference_allowed(rights: &Value) -> bool {
    use_allowed(rights, "model_inference")
}

/// Whether the snapshot permits translating the content (`process` is not explicitly `false`
/// and `translation` is not explicitly `false`).
pub fn translation_allowed(rights: &Value) -> bool {
    use_allowed(rights, "translation")
}

fn use_allowed(rights: &Value, use_basis: &str) -> bool {
    evaluate_use(rights, ANY_ACTION, use_basis, &UseCheck::default()).allowed
}

/// Evaluate one (action × use_basis) use of a content-rights snapshot (R20-A, S1).
///
/// The evaluator is pure: it honours the explicit per-basis flag (or the legacy flag when no
/// per-basis flag is named), the territory constraint, the expiry, the attribution requirement
/// and the link-only zone. See the module documentation for each rule.
pub fn evaluate_use(
    rights: &Value,
    action: &str,
    use_basis: &str,
    check: &UseCheck<'_>,
) -> RightsVerdict {
    let _ = action;
    if !USE_BASES.contains(&use_basis) {
        return RightsVerdict::deny(use_basis, "unknown_use_basis");
    }
    let linked_only = link_only(rights);
    let requires_attribution = attribution_required(rights);
    let attribution = attribution_text(rights);
    let mut verdict = RightsVerdict {
        allowed: true,
        reason: None,
        use_basis: use_basis.to_owned(),
        attribution_required: requires_attribution,
        attribution,
        link_only: linked_only,
    };
    if linked_only && use_basis != "display" {
        verdict.allowed = false;
        verdict.reason = Some("link_only");
        return verdict;
    }
    let now = check.at.unwrap_or_else(Utc::now);
    if let Some(expires_at) = expiry(rights)
        && now >= expires_at
    {
        verdict.allowed = false;
        verdict.reason = Some("expired");
        return verdict;
    }
    if let Some(allowed_codes) = territories(rights) {
        let unrestricted = allowed_codes
            .iter()
            .any(|code| code == "*" || code.eq_ignore_ascii_case("world"));
        let matched = match check.territory.map(str::trim) {
            Some(territory) if !territory.is_empty() => allowed_codes
                .iter()
                .any(|code| code.eq_ignore_ascii_case(territory)),
            _ => false,
        };
        if !unrestricted && !matched {
            verdict.allowed = false;
            verdict.reason = Some("territory");
            return verdict;
        }
    }
    let allowed = match use_basis {
        "store" => basis_flag(rights, "store").unwrap_or(true),
        "display" => basis_flag(rights, "display").unwrap_or(true),
        "export" => {
            basis_flag(rights, "display").unwrap_or(true)
                && basis_flag(rights, "export").unwrap_or(true)
                && display_class(rights) != Some("restricted")
        }
        "analysis_input" => match basis_flag(rights, "analysis_input") {
            Some(flag) => flag,
            None => process_allowed(rights) && basis_flag(rights, "store").unwrap_or(true),
        },
        "redistribute" => basis_flag(rights, "redistribute").unwrap_or(true),
        "provider_send" | "model_inference" | "translation" => {
            basis_flag(rights, use_basis).unwrap_or_else(|| process_allowed(rights))
        }
        _ => false,
    };
    if !allowed {
        verdict.allowed = false;
        verdict.reason = Some("denied");
        return verdict;
    }
    if requires_attribution
        && ATTRIBUTION_BASES.contains(&use_basis)
        && check
            .attribution
            .map(str::trim)
            .map(str::is_empty)
            .unwrap_or(true)
    {
        verdict.allowed = false;
        verdict.reason = Some("attribution_required");
        return verdict;
    }
    verdict
}

/// Merge a rights snapshot over a default rights object: the snapshot's own keys win, and every
/// key missing from it is filled from `defaults`. A non-object snapshot is treated as empty; a
/// non-object `defaults` is ignored.
pub fn merge_rights_snapshot(rights: &Value, defaults: &Value) -> Value {
    let mut merged = serde_json::Map::new();
    if let Some(default_map) = defaults.as_object() {
        for (key, value) in default_map {
            merged.insert(key.clone(), value.clone());
        }
    }
    if let Some(rights_map) = rights.as_object() {
        for (key, value) in rights_map {
            merged.insert(key.clone(), value.clone());
        }
    }
    Value::Object(merged)
}

// ── R20-A — the per-subject grant rows ───────────────────────────────────────────────────

/// Why a rights-grant read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchRightsError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the rights model refuses.
    #[error("research_rights_invalid: {0}")]
    Invalid(&'static str),
}

/// One `research_rights_grant` row (append-only).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchRightsGrantRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// `tenant | source | evidence`.
    pub subject_kind: String,
    /// The source/evidence id; `None` for a tenant-wide grant.
    pub subject_id: Option<Uuid>,
    /// The action the grant is scoped to, or `*` for every action.
    pub action: String,
    /// One of [`USE_BASES`].
    pub use_basis: String,
    /// Whether the use is granted.
    pub allowed: bool,
    /// Territory codes the grant constrains the use to (empty = unconstrained).
    pub territory: Value,
    /// The attribution text the use must carry, when any.
    pub attribution: Option<String>,
    /// The grant's expiry, when any.
    pub expires_at: Option<DateTime<Utc>>,
    /// Whether the grant puts the subject in a link-only zone.
    pub link_only: bool,
    /// Free-text note.
    pub note: String,
    /// The actor who recorded the grant.
    pub created_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

/// The input of [`grant_set_tx`].
#[derive(Clone, Debug)]
pub struct NewResearchRightsGrant {
    /// `tenant | source | evidence`.
    pub subject_kind: String,
    /// The subject id; must be `None` for `tenant`.
    pub subject_id: Option<Uuid>,
    /// The action the grant is scoped to (`*` for every action).
    pub action: String,
    /// One of [`USE_BASES`].
    pub use_basis: String,
    /// Whether the use is granted.
    pub allowed: bool,
    /// Territory codes the grant constrains the use to.
    pub territory: Vec<String>,
    /// The attribution text the use must carry.
    pub attribution: Option<String>,
    /// The grant's expiry.
    pub expires_at: Option<DateTime<Utc>>,
    /// Whether the grant puts the subject in a link-only zone.
    pub link_only: bool,
    /// Free-text note.
    pub note: String,
    /// The actor recording the grant.
    pub created_by: Option<Uuid>,
}

const GRANT_COLUMNS: &str = "id, tenant_id, subject_kind, subject_id, action, use_basis, allowed, \
    territory, attribution, expires_at, link_only, note, created_by, created_at";

/// Record a new grant row (append-only: a change is a new row; the latest row wins). Validates
/// the vocabularies and that a `source` or `evidence` subject exists in the tenant.
pub async fn grant_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchRightsGrant,
) -> Result<ResearchRightsGrantRow, ResearchRightsError> {
    if !GRANT_SUBJECT_KINDS.contains(&input.subject_kind.as_str()) {
        return Err(ResearchRightsError::Invalid(
            "subject_kind is tenant, source or evidence",
        ));
    }
    if (input.subject_kind == "tenant") != input.subject_id.is_none() {
        return Err(ResearchRightsError::Invalid(
            "a tenant grant has no subject_id and a source/evidence grant requires one",
        ));
    }
    let action = input.action.trim();
    if action.is_empty() || action.chars().count() > 64 {
        return Err(ResearchRightsError::Invalid(
            "action must be 1 to 64 characters (`*` for every action)",
        ));
    }
    if !USE_BASES.contains(&input.use_basis.as_str()) {
        return Err(ResearchRightsError::Invalid(
            "use_basis is store, display, export, analysis_input, redistribute, provider_send, \
             model_inference or translation",
        ));
    }
    if let Some(subject_id) = input.subject_id {
        let exists: bool = match input.subject_kind.as_str() {
            "source" => sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_one(&mut *conn)
            .await
            .map_err(ResearchRightsError::Database)?,
            "evidence" => sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_one(&mut *conn)
            .await
            .map_err(ResearchRightsError::Database)?,
            _ => true,
        };
        if !exists {
            let what: &'static str = if input.subject_kind == "source" {
                "research source"
            } else {
                "research evidence"
            };
            return Err(ResearchRightsError::NotFound(what));
        }
    }
    let territory = Value::Array(
        input
            .territory
            .iter()
            .map(|code| Value::String(code.trim().to_owned()))
            .filter(|value| !value.as_str().unwrap_or("").is_empty())
            .collect(),
    );
    let sql = format!(
        "INSERT INTO research_rights_grant \
             (tenant_id, subject_kind, subject_id, action, use_basis, allowed, territory, \
              attribution, expires_at, link_only, note, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         RETURNING {GRANT_COLUMNS}"
    );
    sqlx::query_as::<_, ResearchRightsGrantRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.subject_kind)
        .bind(input.subject_id)
        .bind(action)
        .bind(&input.use_basis)
        .bind(input.allowed)
        .bind(&territory)
        .bind(
            input
                .attribution
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty()),
        )
        .bind(input.expires_at)
        .bind(input.link_only)
        .bind(input.note.trim())
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(ResearchRightsError::Database)
}

/// List the tenant's grant rows (newest first), optionally narrowed to one subject.
pub async fn grant_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<Vec<ResearchRightsGrantRow>, ResearchRightsError> {
    if let Some(kind) = subject_kind
        && !GRANT_SUBJECT_KINDS.contains(&kind)
    {
        return Err(ResearchRightsError::Invalid(
            "subject_kind is tenant, source or evidence",
        ));
    }
    let sql = format!(
        "SELECT {GRANT_COLUMNS} FROM research_rights_grant \
          WHERE tenant_id = $1 \
            AND ($2::text IS NULL OR subject_kind = $2) \
            AND ($3::uuid IS NULL OR subject_id = $3) \
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as::<_, ResearchRightsGrantRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_kind)
        .bind(subject_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(ResearchRightsError::Database)
}

/// The grant rows that can speak for one (subject, action): the subject's own rows (tenant-wide
/// when `subject_id` is `None`, which yields only tenant rows) and the tenant-wide rows, for the
/// exact action or the `*` wildcard, newest first.
pub async fn grant_candidates_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Option<Uuid>,
    action: &str,
) -> Result<Vec<ResearchRightsGrantRow>, ResearchRightsError> {
    if !GRANT_SUBJECT_KINDS.contains(&subject_kind) {
        return Err(ResearchRightsError::Invalid(
            "subject_kind is tenant, source or evidence",
        ));
    }
    let sql = format!(
        "SELECT {GRANT_COLUMNS} FROM research_rights_grant \
          WHERE tenant_id = $1 \
            AND (action = $2 OR action = '*') \
            AND ((subject_kind = 'tenant' AND subject_id IS NULL) \
                 OR (subject_kind = $3 AND subject_id IS NOT DISTINCT FROM $4)) \
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as::<_, ResearchRightsGrantRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(action)
        .bind(subject_kind)
        .bind(subject_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(ResearchRightsError::Database)
}

/// Fold the current grants for one action over a rights snapshot: the winning grant per
/// `use_basis` sets that basis's flag and carries its territory, attribution, expiry and
/// link-only constraints into the effective snapshot.
pub fn apply_grants(snapshot: &Value, grants: &[ResearchRightsGrantRow], action: &str) -> Value {
    let mut effective = snapshot.as_object().cloned().unwrap_or_default();
    let mut winners: Vec<&ResearchRightsGrantRow> = Vec::new();
    let mut ordered: Vec<&ResearchRightsGrantRow> = grants
        .iter()
        .filter(|row| row.action == action || row.action == ANY_ACTION)
        .collect();
    ordered.sort_by(|a, b| {
        let rank = |row: &ResearchRightsGrantRow| {
            let specific = row.subject_kind != "tenant";
            let exact = row.action == action;
            match (specific, exact) {
                (true, true) => 4u8,
                (true, false) => 3,
                (false, true) => 2,
                (false, false) => 1,
            }
        };
        rank(b)
            .cmp(&rank(a))
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| b.id.cmp(&a.id))
    });
    for row in ordered {
        if winners
            .iter()
            .any(|winner| winner.use_basis == row.use_basis)
        {
            continue;
        }
        winners.push(row);
    }
    if winners.is_empty() {
        return Value::Object(effective);
    }
    let mut use_bases: Map<String, Value> = effective
        .get("use_bases")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for row in winners {
        use_bases.insert(row.use_basis.clone(), Value::Bool(row.allowed));
        if let Some(codes) = row.territory.as_array() {
            let codes: Vec<Value> = codes
                .iter()
                .filter_map(Value::as_str)
                .map(|code| Value::String(code.to_owned()))
                .collect();
            if !codes.is_empty() {
                effective.insert("territories".to_owned(), Value::Array(codes));
            }
        }
        if let Some(attribution) = row.attribution.as_deref() {
            let attribution = attribution.trim();
            if !attribution.is_empty() {
                effective.insert("attribution_required".to_owned(), Value::Bool(true));
                effective.insert(
                    "attribution_text".to_owned(),
                    Value::String(attribution.to_owned()),
                );
            }
        }
        if let Some(expires_at) = row.expires_at {
            effective.insert(
                "expires_at".to_owned(),
                Value::String(expires_at.to_rfc3339()),
            );
        }
        if row.link_only {
            effective.insert("link_only".to_owned(), Value::Bool(true));
        }
    }
    effective.insert("use_bases".to_owned(), Value::Object(use_bases));
    Value::Object(effective)
}

/// Evaluate one use of a subject's content: the snapshot overlaid with the current grant rows
/// for the subject and tenant, evaluated for `(action, use_basis)` with `check`.
#[allow(clippy::too_many_arguments)]
pub async fn evaluate_subject_use_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Option<Uuid>,
    snapshot: &Value,
    action: &str,
    use_basis: &str,
    check: &UseCheck<'_>,
) -> Result<RightsVerdict, ResearchRightsError> {
    let grants = grant_candidates_tx(&mut *conn, tenant, subject_kind, subject_id, action).await?;
    let effective = apply_grants(snapshot, &grants, action);
    Ok(evaluate_use(&effective, action, use_basis, check))
}
