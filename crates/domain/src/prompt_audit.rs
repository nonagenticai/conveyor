//! The prompt audit's vocabulary and state machines (S16, D23).
//!
//! Pure: the audit's four statuses, the finding's decision machine, the tenant's cadence policy and
//! the surface selection. The store writes rows the functions here agreed to; the database CHECKs
//! guard the same vocabulary.
//!
//! **Findings are inert without a person.** A finding moves `open → accepted | rejected`; an
//! accepted process finding is applied by the ordinary `processes.update` that carries the text,
//! while an accepted recipe finding is applied by the explicit `prompt_findings.apply` action,
//! which creates a draft through the catalogue and still goes through the activation gate. The
//! audit itself never writes the surface it audits (CONTRACT §18).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::capability::PromptRef;
use crate::prompt::{PromptDefinition, PromptSection, PromptSource};

/// The audit's four statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditStatus {
    /// Accepted, not started (the row and its job exist).
    Queued,
    /// The one bounded model call is in flight.
    Running,
    /// Findings persisted; terminal.
    Succeeded,
    /// The run failed; `prompt_audit.error` says why; terminal.
    Failed,
}

impl AuditStatus {
    /// Every status.
    pub const ALL: [AuditStatus; 4] = [
        AuditStatus::Queued,
        AuditStatus::Running,
        AuditStatus::Succeeded,
        AuditStatus::Failed,
    ];

    /// The stored `prompt_audit.status`.
    pub fn as_str(self) -> &'static str {
        match self {
            AuditStatus::Queued => "queued",
            AuditStatus::Running => "running",
            AuditStatus::Succeeded => "succeeded",
            AuditStatus::Failed => "failed",
        }
    }

    /// Read a stored status.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == raw)
    }

    /// True for `succeeded | failed`.
    pub fn is_terminal(self) -> bool {
        matches!(self, AuditStatus::Succeeded | AuditStatus::Failed)
    }

    /// The documented transition table.
    pub fn may_transition_to(self, to: AuditStatus) -> bool {
        matches!(
            (self, to),
            (AuditStatus::Queued, AuditStatus::Running)
                | (AuditStatus::Queued, AuditStatus::Failed)
                | (AuditStatus::Running, AuditStatus::Succeeded)
                | (AuditStatus::Running, AuditStatus::Failed)
        )
    }
}

/// One prompt surface the audit can inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    /// Process step templates and the process's own title/description.
    Processes,
    /// Action descriptions — **declared, not yet auditable**: `ActionSpec` carries no authored
    /// description today, so this surface yields no findings (S16 CCR-7).
    Actions,
    /// The copilot's system prompt.
    Copilot,
    /// The catalogue recipes' literal `System` sections.
    Recipe,
}

impl Surface {
    /// Every surface.
    pub const ALL: [Surface; 4] = [
        Surface::Processes,
        Surface::Actions,
        Surface::Copilot,
        Surface::Recipe,
    ];

    /// The stored spelling (also the action's input).
    pub fn as_str(self) -> &'static str {
        match self {
            Surface::Processes => "processes",
            Surface::Actions => "actions",
            Surface::Copilot => "copilot",
            Surface::Recipe => "recipe",
        }
    }

    /// Read a requested surface.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|surface| surface.as_str() == raw)
    }
}

/// `prompt_audits.start`'s `scope` object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditScope {
    /// The surfaces to inventory; never empty.
    pub surfaces: Vec<Surface>,
    /// The process versions to restrict the process surface to; empty means every draft and
    /// published version the tenant holds.
    pub process_ids: Vec<Uuid>,
    /// Exact recipe versions (`<key>@<version>`) to restrict the recipe surface to; empty means
    /// every key's active version plus its latest draft.
    pub prompt_refs: Vec<String>,
}

/// Why a scope was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ScopeError {
    /// No surfaces were named.
    #[error("scope.surfaces must name at least one surface")]
    Empty,
    /// A surface outside the closed vocabulary.
    #[error("{0:?} is not a prompt surface")]
    UnknownSurface(String),
    /// A `process_ids` member that is not a UUID.
    #[error("{0:?} is not a process id")]
    BadProcessId(String),
    /// A `prompt_refs` member that is not `<key>@<version>`.
    #[error("{0:?} is not a prompt ref")]
    BadPromptRef(String),
}

impl AuditScope {
    /// Parse `{"surfaces": [...], "process_ids": [...]}`.
    pub fn from_value(value: &Value) -> Result<Self, ScopeError> {
        let surfaces = value
            .get("surfaces")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        item.as_str()
                            .and_then(Surface::parse)
                            .ok_or_else(|| ScopeError::UnknownSurface(item.to_string()))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        if surfaces.is_empty() {
            return Err(ScopeError::Empty);
        }
        let process_ids = value
            .get("process_ids")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        item.as_str()
                            .and_then(|raw| Uuid::parse_str(raw).ok())
                            .ok_or_else(|| ScopeError::BadProcessId(item.to_string()))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        let prompt_refs = value
            .get("prompt_refs")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        item.as_str()
                            .and_then(|raw| PromptRef::parse(raw).ok())
                            .filter(|parsed| i32::try_from(parsed.version).is_ok())
                            .map(|parsed| parsed.as_string())
                            .ok_or_else(|| ScopeError::BadPromptRef(item.to_string()))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            surfaces,
            process_ids,
            prompt_refs,
        })
    }

    /// The stored `prompt_audit.scope` document.
    pub fn to_value(&self) -> Value {
        serde_json::json!({
            "surfaces": self.surfaces.iter().map(|surface| surface.as_str()).collect::<Vec<_>>(),
            "process_ids": self.process_ids,
            "prompt_refs": self.prompt_refs,
        })
    }
}

/// `tenant.settings.prompt_audit`, the cadence policy.
///
/// `target_model` is an S16 addition: an event-created audit has no caller to supply the model the
/// DDL requires, so the policy names it. An enabled policy without one is *not armed* — the
/// capture seam logs and skips; it never guesses a model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditSettings {
    /// Whether the after-N-executions trigger is on.
    pub enabled: bool,
    /// The threshold, in captured calls since the tenant's last audit.
    pub after_executions: Option<u32>,
    /// The surfaces an automatic audit inventories.
    pub surfaces: Vec<Surface>,
    /// The model the automatic audit calls.
    pub target_model: Option<String>,
}

impl AuditSettings {
    /// Read the policy out of a tenant's `settings` document. Absent or malformed is disabled.
    pub fn from_settings(settings: &Value) -> Self {
        let Some(policy) = settings.get("prompt_audit").and_then(Value::as_object) else {
            return Self::default();
        };
        let enabled = policy
            .get("enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let after_executions = policy
            .get("after_executions")
            .and_then(Value::as_u64)
            .and_then(|raw| u32::try_from(raw).ok())
            .filter(|raw| *raw > 0);
        let surfaces = policy
            .get("surfaces")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .filter_map(Surface::parse)
                    .collect()
            })
            .unwrap_or_default();
        let target_model = policy
            .get("target_model")
            .and_then(Value::as_str)
            .filter(|raw| !raw.trim().is_empty())
            .map(str::to_owned);
        Self {
            enabled,
            after_executions,
            surfaces,
            target_model,
        }
    }

    /// The model an automatic audit should call, when the policy is armed and `calls` have been
    /// captured since the last audit. `None` is "do not start one" — never an error.
    pub fn due(&self, calls: i64) -> Option<&str> {
        if !self.enabled {
            return None;
        }
        let threshold = i64::from(self.after_executions?);
        if calls < threshold {
            return None;
        }
        self.target_model.as_deref()
    }

    /// The scope an automatic audit records; it defaults to `processes` when the policy names
    /// none, and never adds another surface on its own.
    pub fn automatic_scope(&self) -> AuditScope {
        let surfaces = if self.surfaces.is_empty() {
            vec![Surface::Processes]
        } else {
            self.surfaces.clone()
        };
        AuditScope {
            surfaces,
            process_ids: Vec::new(),
            prompt_refs: Vec::new(),
        }
    }
}

/// The `claude-api` prompt-audit method's pattern vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pattern {
    /// Group 1a: a dated or obsolete instruction.
    #[serde(rename = "1a")]
    DatedInstruction,
    /// Group 1b.
    #[serde(rename = "1b")]
    RedundantConstraint,
    /// Group 1c.
    #[serde(rename = "1c")]
    StaleModelName,
    /// Group 1d.
    #[serde(rename = "1d")]
    ObsoleteApiFeature,
    /// Group 1e.
    #[serde(rename = "1e")]
    ContradictoryRule,
    /// Group 1f.
    #[serde(rename = "1f")]
    OverSpecifiedFormat,
    /// Group 2.
    #[serde(rename = "2")]
    WrongAltitude,
    /// Group 3.
    #[serde(rename = "3")]
    MissingStructure,
    /// Group 4.
    #[serde(rename = "4")]
    CacheHostileOrder,
}

impl Pattern {
    /// Every pattern.
    pub const ALL: [Pattern; 9] = [
        Pattern::DatedInstruction,
        Pattern::RedundantConstraint,
        Pattern::StaleModelName,
        Pattern::ObsoleteApiFeature,
        Pattern::ContradictoryRule,
        Pattern::OverSpecifiedFormat,
        Pattern::WrongAltitude,
        Pattern::MissingStructure,
        Pattern::CacheHostileOrder,
    ];

    /// The stored `prompt_audit_finding.pattern`.
    pub fn as_str(self) -> &'static str {
        match self {
            Pattern::DatedInstruction => "1a",
            Pattern::RedundantConstraint => "1b",
            Pattern::StaleModelName => "1c",
            Pattern::ObsoleteApiFeature => "1d",
            Pattern::ContradictoryRule => "1e",
            Pattern::OverSpecifiedFormat => "1f",
            Pattern::WrongAltitude => "2",
            Pattern::MissingStructure => "3",
            Pattern::CacheHostileOrder => "4",
        }
    }

    /// Read a stored pattern.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|pattern| pattern.as_str() == raw)
    }
}

/// The finding's confidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Blocks publishing unless acknowledged.
    High,
    /// Reported, never blocking.
    Medium,
    /// Reported, never blocking.
    Low,
}

impl Confidence {
    /// Every confidence.
    pub const ALL: [Confidence; 3] = [Confidence::High, Confidence::Medium, Confidence::Low];

    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Confidence::High => "high",
            Confidence::Medium => "medium",
            Confidence::Low => "low",
        }
    }

    /// Read a stored confidence.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == raw)
    }
}

/// What the audit proposes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingAction {
    /// Delete the text.
    Remove,
    /// Replace it with `replacement`.
    Rewrite,
    /// Move it where it belongs.
    Move,
    /// Replace it with a provider feature.
    ReplaceWithApiFeature,
    /// Add the missing text in `replacement`.
    Add,
    /// Flag it for a person; no proposed diff.
    Flag,
}

impl FindingAction {
    /// Every action.
    pub const ALL: [FindingAction; 6] = [
        FindingAction::Remove,
        FindingAction::Rewrite,
        FindingAction::Move,
        FindingAction::ReplaceWithApiFeature,
        FindingAction::Add,
        FindingAction::Flag,
    ];

    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            FindingAction::Remove => "remove",
            FindingAction::Rewrite => "rewrite",
            FindingAction::Move => "move",
            FindingAction::ReplaceWithApiFeature => "replace_with_api_feature",
            FindingAction::Add => "add",
            FindingAction::Flag => "flag",
        }
    }

    /// Read a stored action.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == raw)
    }

    /// `rewrite` and `add` always carry replacement text (the DDL's CHECK).
    pub fn needs_replacement(self) -> bool {
        matches!(self, FindingAction::Rewrite | FindingAction::Add)
    }
}

/// The finding's decision state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    /// Nobody has decided.
    Open,
    /// A person accepted the proposal; an ordinary `processes.update` (process findings) or
    /// `prompt_findings.apply` (recipe findings) may apply it.
    Accepted,
    /// A person rejected it.
    Rejected,
    /// The proposed text has been applied to the surface.
    Applied,
}

impl FindingStatus {
    /// Every status.
    pub const ALL: [FindingStatus; 4] = [
        FindingStatus::Open,
        FindingStatus::Accepted,
        FindingStatus::Rejected,
        FindingStatus::Applied,
    ];

    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            FindingStatus::Open => "open",
            FindingStatus::Accepted => "accepted",
            FindingStatus::Rejected => "rejected",
            FindingStatus::Applied => "applied",
        }
    }

    /// Read a stored status.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == raw)
    }

    /// `open → accepted | rejected`, `accepted → applied`. Nothing leaves a terminal state.
    pub fn may_transition_to(self, to: FindingStatus) -> bool {
        matches!(
            (self, to),
            (FindingStatus::Open, FindingStatus::Accepted)
                | (FindingStatus::Open, FindingStatus::Rejected)
                | (FindingStatus::Accepted, FindingStatus::Applied)
        )
    }
}

/// One finding the scanner (or the model) produced, before it has an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindingDraft {
    /// `process:<id>` | `process_step:<id>` | `action:<name>` | `copilot:SYSTEM_PROMPT` |
    /// `recipe:<key>@<version>#<position>`.
    pub location: String,
    /// The text the finding is about.
    pub evidence: String,
    /// The anti-pattern code.
    pub pattern: Pattern,
    /// Why the text is obsolete.
    pub why_obsolete: String,
    /// How sure the audit is.
    pub confidence: Confidence,
    /// What it proposes.
    pub action: FindingAction,
    /// The replacement, required for `rewrite`/`add`.
    pub replacement: Option<String>,
}

/// The recipe identity a `recipe:` finding names. The server computes this from the audited
/// recipe version; a model's claim is never trusted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindingIdentity {
    /// The recipe key.
    pub prompt_key: String,
    /// The recipe version.
    pub prompt_version: i32,
    /// The section's 1-based position.
    pub section_position: i32,
    /// SHA-256 of the section's template text, lower-case hex.
    pub section_sha256: String,
}

impl FindingIdentity {
    /// The identity invariants the DDL enforces before the insert.
    pub fn validate(&self) -> Result<(), FindingError> {
        if self.prompt_key.trim().is_empty() {
            return Err(FindingError::BadIdentity(
                "prompt_key must not be empty".to_owned(),
            ));
        }
        if self.prompt_version < 1 {
            return Err(FindingError::BadIdentity(
                "prompt_version must be at least 1".to_owned(),
            ));
        }
        if self.section_position < 1 {
            return Err(FindingError::BadIdentity(
                "section_position must be at least 1".to_owned(),
            ));
        }
        if !is_sha256_hex(&self.section_sha256) {
            return Err(FindingError::BadIdentity(
                "section_sha256 must be 64 lower-case hex characters".to_owned(),
            ));
        }
        Ok(())
    }
}

/// True for a 64-character lower-case hexadecimal SHA-256.
pub fn is_sha256_hex(raw: &str) -> bool {
    raw.len() == 64
        && raw
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

impl FindingDraft {
    /// The DDL's location and replacement invariants, enforced before the insert so a bad model
    /// answer is a refusal rather than a 500.
    pub fn validate(&self) -> Result<(), FindingError> {
        let known = [
            "process:",
            "process_step:",
            "copilot:",
            "action:",
            "recipe:",
        ]
        .iter()
        .any(|prefix| self.location.starts_with(prefix));
        if !known {
            return Err(FindingError::BadLocation(self.location.clone()));
        }
        if self.action.needs_replacement()
            && self
                .replacement
                .as_deref()
                .is_none_or(|value| value.is_empty())
        {
            return Err(FindingError::MissingReplacement);
        }
        Ok(())
    }
}

/// Why a finding draft was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FindingError {
    /// A `rewrite`/`add` proposal with no replacement text.
    #[error("a rewrite/add finding needs replacement text")]
    MissingReplacement,
    /// A location outside the documented prefixes.
    #[error("{0:?} is not a finding location")]
    BadLocation(String),
    /// A recipe identity that does not satisfy its grammar.
    #[error("bad finding identity: {0}")]
    BadIdentity(String),
}

/// The material an accepted recipe finding needs to be applied to a recipe's section layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindingApplication {
    /// The proposed change.
    pub action: FindingAction,
    /// The replacement text, for `rewrite`/`add`.
    pub replacement: Option<String>,
    /// The 1-based section position the finding was recorded against.
    pub section_position: i32,
    /// SHA-256 of the section template the audit saw.
    pub section_sha256: String,
    /// The audited recipe version (named in refusal messages).
    pub prompt_version: i32,
}

/// Why an accepted recipe finding cannot be applied to the latest recipe version.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    /// The finding's action has no mechanical whole-section application, or the finding lacks the
    /// replacement text or identity the application needs.
    #[error("{0}")]
    NotApplicable(String),
    /// The section the finding was recorded against has moved or changed in the latest version.
    #[error("{0}")]
    Stale(String),
}

/// Apply an accepted finding to the latest recipe definition, returning the next version's
/// sections. Whole sections are changed, never the truncated `evidence` excerpt:
///
/// * `rewrite` replaces the target `system` section's template with `replacement`; on any other
///   section kind, `replacement` is a JSON object naming at least one of `selector` (object),
///   `budget_chars` (positive number or `null`) and `required` (bool), and those fields are
///   updated on the section;
/// * `add` appends a new `system` section at `max(position) + 1` carrying `replacement`;
/// * `remove` deletes the target section of any kind, except the recipe's last section.
///
/// The target section must still exist at `section_position` in `base`. Its identity is
/// [`section_fingerprint`] — the template for a `system` section, the canonical selector JSON
/// for any other kind — and when it no longer hashes to `section_sha256`, the application is
/// refused as stale unless `allow_stale` is set and the section still exists — the caller has
/// then explicitly accepted applying to the section that is there now. A missing section is
/// always stale, even with `allow_stale`: there is no safe target left to apply to.
pub fn apply_finding(
    base: &PromptDefinition,
    finding: &FindingApplication,
    allow_stale: bool,
) -> Result<Vec<PromptSection>, ApplyError> {
    match finding.action {
        FindingAction::Rewrite | FindingAction::Add | FindingAction::Remove => {}
        other => {
            return Err(ApplyError::NotApplicable(format!(
                "a {} finding has no mechanical section change",
                other.as_str()
            )));
        }
    }
    let Some(index) = base
        .sections
        .iter()
        .position(|section| section.position == finding.section_position)
    else {
        return Err(ApplyError::Stale(format!(
            "section {} no longer exists in {}@{}",
            finding.section_position, base.key, base.version
        )));
    };
    if !section_sha_matches(&base.sections[index], &finding.section_sha256) && !allow_stale {
        return Err(ApplyError::Stale(format!(
            "section {} of {}@{} changed since version {}",
            finding.section_position, base.key, base.version, finding.prompt_version
        )));
    }
    let replacement = || -> Result<String, ApplyError> {
        match finding.replacement.as_deref() {
            Some(text) if !text.trim().is_empty() => Ok(text.to_owned()),
            _ => Err(ApplyError::NotApplicable(
                "the finding has no replacement text".to_owned(),
            )),
        }
    };
    let target_is_system = base.sections[index].source == PromptSource::System;
    let mut sections = base.sections.clone();
    match finding.action {
        FindingAction::Rewrite => {
            if target_is_system {
                sections[index].template = replacement()?;
            } else {
                apply_section_update(&mut sections[index], finding.replacement.as_deref())?;
            }
        }
        FindingAction::Add => {
            let position = base
                .sections
                .iter()
                .map(|section| section.position)
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or_else(|| {
                    ApplyError::NotApplicable(
                        "the recipe has no room for another section position".to_owned(),
                    )
                })?;
            sections.push(PromptSection {
                position,
                source: PromptSource::System,
                required: false,
                template: replacement()?,
                selector: serde_json::json!({}),
                budget_chars: None,
            });
        }
        FindingAction::Remove => {
            if sections.len() == 1 {
                return Err(ApplyError::NotApplicable(format!(
                    "section {} is the recipe's last section; a recipe must keep at least one section",
                    finding.section_position
                )));
            }
            sections.remove(index);
        }
        _ => unreachable!("the action was checked above"),
    }
    Ok(sections)
}

/// Apply a non-`system` `rewrite` replacement (a JSON object naming at least one of `selector`,
/// `budget_chars` and `required`) to one section, validating every named field before any
/// mutation.
fn apply_section_update(
    section: &mut PromptSection,
    replacement: Option<&str>,
) -> Result<(), ApplyError> {
    let raw = match replacement.map(str::trim) {
        Some(text) if !text.is_empty() => text,
        _ => {
            return Err(ApplyError::NotApplicable(
                "the finding has no replacement text".to_owned(),
            ));
        }
    };
    let object = match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(object)) => object,
        _ => {
            return Err(ApplyError::NotApplicable(format!(
                "section {} is {}: a rewrite replacement must be a JSON object naming at least \
                 one of selector, budget_chars or required",
                section.position,
                section.source.as_str()
            )));
        }
    };
    if let Some(unknown) = object
        .keys()
        .find(|key| !matches!(key.as_str(), "selector" | "budget_chars" | "required"))
    {
        return Err(ApplyError::NotApplicable(format!(
            "section {} rewrite replacement has unknown member {unknown:?}; allowed members are \
             selector, budget_chars and required",
            section.position
        )));
    }
    if object.is_empty() {
        return Err(ApplyError::NotApplicable(format!(
            "section {} rewrite replacement must name at least one of selector, budget_chars or \
             required",
            section.position
        )));
    }
    if let Some(selector) = object.get("selector")
        && !selector.is_object()
    {
        return Err(ApplyError::NotApplicable(format!(
            "section {} rewrite replacement selector must be a JSON object",
            section.position
        )));
    }
    let budget_chars: Option<Option<u32>> = match object.get("budget_chars") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(value) => {
            let limit = value
                .as_u64()
                .filter(|limit| *limit > 0 && *limit <= u64::from(u32::MAX))
                .and_then(|limit| u32::try_from(limit).ok())
                .ok_or_else(|| {
                    ApplyError::NotApplicable(format!(
                        "section {} rewrite replacement budget_chars must be null or a positive \
                         integer",
                        section.position
                    ))
                })?;
            Some(Some(limit))
        }
    };
    let required = match object.get("required") {
        None => None,
        Some(value) => Some(value.as_bool().ok_or_else(|| {
            ApplyError::NotApplicable(format!(
                "section {} rewrite replacement required must be a boolean",
                section.position
            ))
        })?),
    };
    if let Some(selector) = object.get("selector") {
        section.selector = selector.clone();
    }
    if let Some(budget_chars) = budget_chars {
        section.budget_chars = budget_chars;
    }
    if let Some(required) = required {
        section.required = required;
    }
    Ok(())
}

/// Whether `recorded` is the current identity of `section`.
///
/// A `system` section's identity is the SHA-256 of its template. A non-`system` section's
/// identity is the SHA-256 of its canonical selector JSON or of the audit's stable descriptor
/// (`{source_kind, required, selector, budget_chars}`) — both change whenever the selector
/// changes, and the descriptor also covers the budget and required flag the audit records.
fn section_sha_matches(section: &PromptSection, recorded: &str) -> bool {
    if section.source == PromptSource::System {
        return section_sha256(&section.template) == recorded;
    }
    if section_fingerprint(section) == recorded {
        return true;
    }
    let descriptor = serde_json::json!({
        "source_kind": section.source.as_str(),
        "required": section.required,
        "selector": section.selector,
        "budget_chars": section.budget_chars,
    });
    let text = serde_json::to_string(&descriptor).unwrap_or_default();
    section_sha256(&text) == recorded
}

/// SHA-256 of a non-`system` section's canonical selector JSON (the `system` template hash for a
/// `system` section). Mirrors the audit identity helper.
fn section_fingerprint(section: &PromptSection) -> String {
    if section.source == PromptSource::System {
        section_sha256(&section.template)
    } else {
        let selector = serde_json::to_string(&section.selector).unwrap_or_default();
        section_sha256(&selector)
    }
}

/// SHA-256 of a section's template text, lower-case hex. Mirrors `prompt::sha256_hex` (private to
/// `prompt.rs`) so the domain's apply check and the store's audit identity compute one value.
fn section_sha256(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn audit_transitions_are_the_four_state_machine() {
        assert!(AuditStatus::Queued.may_transition_to(AuditStatus::Running));
        assert!(AuditStatus::Queued.may_transition_to(AuditStatus::Failed));
        assert!(AuditStatus::Running.may_transition_to(AuditStatus::Succeeded));
        assert!(AuditStatus::Running.may_transition_to(AuditStatus::Failed));
        assert!(!AuditStatus::Succeeded.may_transition_to(AuditStatus::Running));
        assert!(!AuditStatus::Failed.may_transition_to(AuditStatus::Queued));
        assert!(!AuditStatus::Queued.may_transition_to(AuditStatus::Succeeded));
    }

    #[test]
    fn finding_decisions_never_leave_a_terminal_state() {
        assert!(FindingStatus::Open.may_transition_to(FindingStatus::Accepted));
        assert!(FindingStatus::Open.may_transition_to(FindingStatus::Rejected));
        assert!(FindingStatus::Accepted.may_transition_to(FindingStatus::Applied));
        assert!(!FindingStatus::Rejected.may_transition_to(FindingStatus::Applied));
        assert!(!FindingStatus::Applied.may_transition_to(FindingStatus::Open));
    }

    #[test]
    fn settings_are_disabled_by_default_and_armed_only_with_a_model() {
        let absent = AuditSettings::from_settings(&json!({}));
        assert!(!absent.enabled);
        assert_eq!(absent.due(1_000), None);

        let incomplete = AuditSettings::from_settings(&json!({
            "prompt_audit": {"enabled": true, "after_executions": 5}
        }));
        assert_eq!(incomplete.due(10), None, "no target_model is not armed");

        let armed = AuditSettings::from_settings(&json!({
            "prompt_audit": {
                "enabled": true,
                "after_executions": 5,
                "surfaces": ["processes"],
                "target_model": "audit-model"
            }
        }));
        assert_eq!(armed.due(4), None);
        assert_eq!(armed.due(5), Some("audit-model"));
        assert_eq!(armed.automatic_scope().surfaces, vec![Surface::Processes]);
    }

    #[test]
    fn scope_requires_a_surface_and_rejects_unknown_ones() {
        assert_eq!(
            AuditScope::from_value(&json!({"surfaces": []})),
            Err(ScopeError::Empty)
        );
        assert!(matches!(
            AuditScope::from_value(&json!({"surfaces": ["nope"]})),
            Err(ScopeError::UnknownSurface(_))
        ));
        let scope = AuditScope::from_value(&json!({
            "surfaces": ["processes", "copilot"]
        }))
        .expect("scope");
        assert_eq!(scope.surfaces, vec![Surface::Processes, Surface::Copilot]);
        assert!(scope.prompt_refs.is_empty());
    }

    #[test]
    fn the_recipe_surface_and_prompt_refs_round_trip_and_bad_refs_are_refused() {
        assert_eq!(Surface::parse("recipe"), Some(Surface::Recipe));
        assert_eq!(Surface::Recipe.as_str(), "recipe");
        let scope = AuditScope::from_value(&json!({
            "surfaces": ["recipe"],
            "prompt_refs": ["agent@1", "copilot_system@1"]
        }))
        .expect("scope");
        assert_eq!(scope.surfaces, vec![Surface::Recipe]);
        assert_eq!(scope.prompt_refs, vec!["agent@1", "copilot_system@1"]);
        assert_eq!(
            AuditScope::from_value(&scope.to_value()).expect("round trip"),
            scope
        );
        assert!(matches!(
            AuditScope::from_value(&json!({"surfaces": ["recipe"], "prompt_refs": ["nope"]})),
            Err(ScopeError::BadPromptRef(_))
        ));
        assert!(matches!(
            AuditScope::from_value(&json!({"surfaces": ["recipe"], "prompt_refs": ["agent@0"]})),
            Err(ScopeError::BadPromptRef(_))
        ));
    }

    #[test]
    fn recipe_findings_validate_and_identity_requires_a_sha256() {
        let draft = FindingDraft {
            location: "recipe:agent@1#2".to_owned(),
            evidence: "old".to_owned(),
            pattern: Pattern::CacheHostileOrder,
            why_obsolete: "volatile first".to_owned(),
            confidence: Confidence::Medium,
            action: FindingAction::Flag,
            replacement: None,
        };
        assert!(draft.validate().is_ok());
        let bad = FindingDraft {
            location: "nowhere:2".to_owned(),
            ..draft
        };
        assert!(matches!(bad.validate(), Err(FindingError::BadLocation(_))));
        let mut identity = FindingIdentity {
            prompt_key: "agent".to_owned(),
            prompt_version: 1,
            section_position: 2,
            section_sha256: "a".repeat(64),
        };
        assert!(identity.validate().is_ok());
        identity.section_sha256 = "A".repeat(64);
        assert!(matches!(
            identity.validate(),
            Err(FindingError::BadIdentity(_))
        ));
        identity.section_sha256 = "a".repeat(63);
        assert!(matches!(
            identity.validate(),
            Err(FindingError::BadIdentity(_))
        ));
    }

    #[test]
    fn rewrite_and_add_require_replacement_text() {
        let mut draft = FindingDraft {
            location: "process_step:00000000-0000-0000-0000-000000000000".to_owned(),
            evidence: "old".to_owned(),
            pattern: Pattern::DatedInstruction,
            why_obsolete: "dated".to_owned(),
            confidence: Confidence::High,
            action: FindingAction::Rewrite,
            replacement: None,
        };
        assert!(draft.validate().is_err());
        draft.replacement = Some("new".to_owned());
        assert!(draft.validate().is_ok());
        draft.action = FindingAction::Flag;
        draft.replacement = None;
        assert!(draft.validate().is_ok());
    }

    fn recipe_definition() -> PromptDefinition {
        PromptDefinition {
            key: "agent_custom".to_owned(),
            version: 1,
            title: "Custom".to_owned(),
            sections: vec![
                PromptSection {
                    position: 1,
                    source: PromptSource::System,
                    required: true,
                    template: "Think step by step and answer.".to_owned(),
                    selector: json!({}),
                    budget_chars: None,
                },
                PromptSection {
                    position: 2,
                    source: PromptSource::Memory,
                    required: false,
                    template: String::new(),
                    selector: json!({"limit": 4}),
                    budget_chars: None,
                },
            ],
            budget_chars: None,
        }
    }

    fn finding_application(
        action: FindingAction,
        replacement: Option<&str>,
        position: i32,
        sha: Option<&str>,
        version: i32,
    ) -> FindingApplication {
        FindingApplication {
            action,
            replacement: replacement.map(str::to_owned),
            section_position: position,
            section_sha256: sha
                .map(str::to_owned)
                .unwrap_or_else(|| section_sha256("Think step by step and answer.")),
            prompt_version: version,
        }
    }

    #[test]
    fn apply_rewrites_adds_and_removes_whole_sections_and_refuses_non_mechanical_actions() {
        let base = recipe_definition();
        let rewrite = finding_application(
            FindingAction::Rewrite,
            Some("Answer briefly and cite the card id."),
            1,
            None,
            1,
        );
        let rewritten = apply_finding(&base, &rewrite, false).expect("rewrite applies");
        assert_eq!(rewritten.len(), 2);
        assert_eq!(
            rewritten[0].template,
            "Answer briefly and cite the card id."
        );
        assert_eq!(rewritten[1].source, PromptSource::Memory);

        let add = finding_application(
            FindingAction::Add,
            Some("Always cite the card id."),
            1,
            None,
            1,
        );
        let added = apply_finding(&base, &add, false).expect("add applies");
        assert_eq!(added.len(), 3);
        assert_eq!(added[2].position, 3);
        assert_eq!(added[2].source, PromptSource::System);
        assert!(!added[2].required);
        assert_eq!(added[2].template, "Always cite the card id.");

        let remove = finding_application(FindingAction::Remove, None, 1, None, 1);
        let removed = apply_finding(&base, &remove, false).expect("remove applies");
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].source, PromptSource::Memory);

        for action in [
            FindingAction::Flag,
            FindingAction::Move,
            FindingAction::ReplaceWithApiFeature,
        ] {
            let refused = finding_application(action, None, 1, None, 1);
            assert!(matches!(
                apply_finding(&base, &refused, false),
                Err(ApplyError::NotApplicable(_))
            ));
        }

        let blank = finding_application(FindingAction::Rewrite, Some("   "), 1, None, 1);
        assert!(matches!(
            apply_finding(&base, &blank, false),
            Err(ApplyError::NotApplicable(_))
        ));

        let mut non_system = finding_application(FindingAction::Rewrite, Some("text"), 2, None, 1);
        non_system.section_sha256 = section_fingerprint(&base.sections[1]);
        assert!(matches!(
            apply_finding(&base, &non_system, false),
            Err(ApplyError::NotApplicable(_))
        ));
    }

    #[test]
    fn apply_refuses_removing_the_last_section_of_a_recipe() {
        let mut base = recipe_definition();
        base.sections.truncate(1);
        let remove = finding_application(FindingAction::Remove, None, 1, None, 1);
        let refused = apply_finding(&base, &remove, false).expect_err("the last section stays");
        assert!(
            matches!(&refused, ApplyError::NotApplicable(detail) if detail.contains("last section")),
            "{refused:?}"
        );
        // A two-section recipe still allows removing one of them.
        let full = recipe_definition();
        let allowed =
            apply_finding(&full, &remove, false).expect("one of two sections is removable");
        assert_eq!(allowed.len(), 1);
    }

    #[test]
    fn apply_refuses_a_changed_section_as_stale_unless_allow_stale_and_it_still_exists() {
        let mut base = recipe_definition();
        let finding = finding_application(
            FindingAction::Rewrite,
            Some("Answer briefly."),
            1,
            Some(&"0".repeat(64)),
            1,
        );
        // Latest version's section changed since the audited version: stale by default.
        assert!(matches!(
            apply_finding(&base, &finding, false),
            Err(ApplyError::Stale(_))
        ));
        // With allow_stale the section still exists at the recorded position, so it applies to
        // the section that is there now.
        let sections = apply_finding(&base, &finding, true).expect("allow_stale applies");
        assert_eq!(sections[0].template, "Answer briefly.");

        // A missing section is stale even with allow_stale: there is no target left.
        base.sections.retain(|section| section.position != 1);
        assert!(matches!(
            apply_finding(&base, &finding, true),
            Err(ApplyError::Stale(_))
        ));
    }
}
