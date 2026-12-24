#![forbid(unsafe_code)]
//! CONTENT WP2 (conveyor#2943) — deterministic copy, evidence and SEO/a11y checks (R8, I7).
//!
//! Three pure-read actions return findings with a stable rule, block id, severity and the pinned
//! `checklist_version`:
//!
//! - `content.copy_check` refuses public-unsafe copy (API routes, port literals, commit hashes,
//!   internal-suffix hostnames, private IPs, localhost, tenant ids, environment prefixes,
//!   private repository paths, design-mock-as-product claims and developer diary), requires
//!   benchmark caveats near tables and warns on tone intensifiers;
//! - `content.evidence_check` refuses superseded or retracted cited claims, a benchmark table
//!   missing its required caveat and mixed committed/branch labels in one labelled group;
//! - `content.seo_a11y_check` refuses broken internal links, an `en_only` page carrying
//!   `data-tr` markers, missing image alt and duplicate block ids.
//!
//! Deterministic `error` findings block; `warning` findings do not. A recorded allowlist
//! exemption is scoped to its named rule and block id (optionally its adapter and audience) and
//! never weakens another finding.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

use super::common;

/// The pinned checklist version every deterministic finding and result carries.
pub const CHECKLIST_VERSION: &str = "content.checklist/1";
/// The document metadata key a stored rendered content plan may use.
pub const RENDERED_PLAN_KEY: &str = "rendered_plan";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

/// One recorded allowlist exemption, scoped to a rule and block id (and optionally adapter/audience).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExemptionIn {
    /// The exact stable rule the exemption covers.
    pub rule: String,
    /// The exact block id the exemption covers.
    pub block_id: String,
    /// Why the exemption was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The adapter the exemption is scoped to, when scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The audience the exemption is scoped to, when scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
}

/// One recorded exemption in a check result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExemptionOut {
    /// The exact rule covered.
    pub rule: String,
    /// The exact block id covered.
    pub block_id: String,
    /// The recorded reason, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The adapter scope, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The audience scope, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// Whether the exemption suppressed at least one finding in this run.
    pub applied: bool,
}

/// One stable finding: rule, block id, severity and the pinned checklist version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// The stable finding code.
    pub code: String,
    /// The stable rule that fired.
    pub rule: String,
    /// The block id (or `document`/`links`) the finding is about.
    pub block_id: String,
    /// `error` (blocks) or `warning` (does not block).
    pub severity: String,
    /// Human-readable detail naming the matched text or field.
    pub detail: String,
    /// The pinned checklist version.
    pub checklist_version: String,
}

/// The common output of the three deterministic checks.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CheckOut {
    /// Whether no non-exempted `error` finding remains.
    pub ok: bool,
    /// The pinned checklist version.
    pub checklist_version: String,
    /// How many units (blocks/claims/links) were checked.
    pub checked: usize,
    /// The non-exempted findings, sorted deterministically.
    pub findings: Vec<Finding>,
    /// Every recorded allowlist exemption with whether it applied.
    pub exemptions: Vec<ExemptionOut>,
}

/// `content.copy_check` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CopyCheckIn {
    /// The rendered content plan (object or JSON string).
    #[serde(
        default,
        alias = "plan",
        alias = "rendered_plan",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_plan: Option<Value>,
    /// An optional stored rendered-plan document.
    #[serde(
        default,
        alias = "plan_document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub document_id: Option<Uuid>,
    /// Top-level blocks when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<Value>>,
    /// Top-level links when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Value>>,
    /// Plain copy snippets checked as the document block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<Vec<String>>,
    /// The channel adapter, for adapter-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The audience, for audience-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// The requested checklist version; a mismatch is refused typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_version: Option<String>,
    /// Recorded allowlist exemptions.
    #[serde(default, alias = "exemptions")]
    pub allowlist: Vec<ExemptionIn>,
    /// Additional required-caveat text recorded with the plan.
    #[serde(default)]
    pub caveats: Vec<String>,
    /// The evidence ledger context, accepted for checks that do not read it.
    #[serde(
        default,
        alias = "evidence_ledger",
        skip_serializing_if = "Option::is_none"
    )]
    pub ledger: Option<Value>,
    /// The evidence ledger document id, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<Uuid>,
    /// The target repository metadata, accepted for checks that do not read it.
    #[serde(default)]
    pub repository_metadata: Vec<Value>,
    /// The target context, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Value>,
    /// The page route, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The known routes, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<String>>,
    /// The i18n policy, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n: Option<String>,
}

/// `content.evidence_check` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCheckIn {
    /// The rendered content plan (object or JSON string).
    #[serde(
        default,
        alias = "plan",
        alias = "rendered_plan",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_plan: Option<Value>,
    /// An optional stored rendered-plan document.
    #[serde(
        default,
        alias = "plan_document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub document_id: Option<Uuid>,
    /// Top-level blocks when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<Value>>,
    /// Top-level links when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Value>>,
    /// An active `content.evidence_ledger/1` document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<Uuid>,
    /// An inline `content.evidence_ledger/1` document.
    #[serde(
        default,
        alias = "evidence_ledger",
        skip_serializing_if = "Option::is_none"
    )]
    pub ledger: Option<Value>,
    /// The channel adapter, for adapter-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The audience, for audience-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// The requested checklist version; a mismatch is refused typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_version: Option<String>,
    /// Recorded allowlist exemptions.
    #[serde(default, alias = "exemptions")]
    pub allowlist: Vec<ExemptionIn>,
    /// Additional required-caveat text recorded with the plan.
    #[serde(default)]
    pub caveats: Vec<String>,
    /// The target repository metadata, accepted for checks that do not read it.
    #[serde(default)]
    pub repository_metadata: Vec<Value>,
    /// The target context, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Value>,
    /// The page route, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The known routes, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<String>>,
    /// The i18n policy, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n: Option<String>,
}

/// `content.seo_a11y_check` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeoA11yCheckIn {
    /// The rendered content plan (object or JSON string).
    #[serde(
        default,
        alias = "plan",
        alias = "rendered_plan",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_plan: Option<Value>,
    /// An optional stored rendered-plan document.
    #[serde(
        default,
        alias = "plan_document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub document_id: Option<Uuid>,
    /// Top-level blocks when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<Value>>,
    /// Top-level links when no nested plan is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Value>>,
    /// The page route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The known routes internal links may resolve to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<String>>,
    /// The page i18n policy (`en_only` or `catalogs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n: Option<String>,
    /// The channel adapter, for adapter-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The audience, for audience-scoped exemptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// The requested checklist version; a mismatch is refused typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_version: Option<String>,
    /// Recorded allowlist exemptions.
    #[serde(default, alias = "exemptions")]
    pub allowlist: Vec<ExemptionIn>,
    /// The evidence ledger context, accepted for checks that do not read it.
    #[serde(
        default,
        alias = "evidence_ledger",
        skip_serializing_if = "Option::is_none"
    )]
    pub ledger: Option<Value>,
    /// The evidence ledger document id, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<Uuid>,
    /// The target repository metadata, accepted for checks that do not read it.
    #[serde(default)]
    pub repository_metadata: Vec<Value>,
    /// The target context, accepted for checks that do not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Value>,
    /// Additional caveat text, accepted for checks that do not read it.
    #[serde(default)]
    pub caveats: Vec<String>,
}

// ── shared plan/text helpers ─────────────────────────────────────────────────────────────

async fn resolve_plan(
    conn: &mut PgConnection,
    tenant: TenantId,
    content_plan: Option<&Value>,
    document_id: Option<Uuid>,
    blocks: Option<&Vec<Value>>,
    links: Option<&Vec<Value>>,
    action: &str,
) -> Result<Value, ActionError> {
    let mut plan = match content_plan {
        Some(Value::Object(map)) => Value::Object(map.clone()),
        Some(Value::String(text)) => {
            let parsed: Value = serde_json::from_str(text).map_err(|error| {
                invalid(
                    "content_plan",
                    "invalid_value",
                    format!("the rendered content plan JSON is unreadable: {error}"),
                )
            })?;
            if !parsed.is_object() {
                return Err(invalid(
                    "content_plan",
                    "invalid_value",
                    "the rendered content plan must be a JSON object",
                ));
            }
            parsed
        }
        Some(_) => {
            return Err(invalid(
                "content_plan",
                "invalid_value",
                "the rendered content plan must be an object",
            ));
        }
        None => json!({}),
    };
    if let Some(document_id) = document_id {
        let record =
            common::load_active_document_tx(&mut *conn, tenant, document_id, "document_id", action)
                .await?;
        let empty = plan.as_object().is_some_and(|map| map.is_empty());
        if empty {
            let stored = record
                .meta
                .get(RENDERED_PLAN_KEY)
                .or_else(|| record.meta.get("content_plan"))
                .or_else(|| record.meta.get("plan"))
                .cloned();
            plan = match stored {
                Some(Value::Object(map)) => Value::Object(map),
                Some(Value::String(text)) => serde_json::from_str(&text).unwrap_or_else(
                    |_| json!({"blocks": [{"id": "document", "kind": "prose", "body": text}]}),
                ),
                Some(other) => other,
                None => match record.body.as_ref() {
                    Some(body) => {
                        json!({"blocks": [{"id": "document", "kind": "prose", "body": body}]})
                    }
                    None => json!({}),
                },
            };
        }
    }
    if let Some(blocks) = blocks
        && let Some(object) = plan.as_object_mut()
    {
        match object.get("blocks") {
            Some(Value::Array(existing)) if !existing.is_empty() => {}
            _ => {
                object.insert("blocks".to_owned(), Value::Array(blocks.clone()));
            }
        }
    }
    if let Some(links) = links
        && let Some(object) = plan.as_object_mut()
    {
        match object.get("links") {
            Some(Value::Array(existing)) if !existing.is_empty() => {}
            _ => {
                object.insert("links".to_owned(), Value::Array(links.clone()));
            }
        }
    }
    if !plan.is_object() {
        plan = json!({});
    }
    Ok(plan)
}

fn validate_checklist(version: Option<&str>) -> Result<(), ActionError> {
    if let Some(version) = version.map(str::trim).filter(|value| !value.is_empty())
        && version != CHECKLIST_VERSION
    {
        return Err(invalid(
            "checklist_version",
            "checklist_version_mismatch",
            format!("the pinned checklist version is {CHECKLIST_VERSION}, not {version:?}"),
        ));
    }
    Ok(())
}

fn normalise_exemptions(allowlist: &[ExemptionIn]) -> Result<Vec<ExemptionIn>, ActionError> {
    let mut out = Vec::with_capacity(allowlist.len());
    for (index, exemption) in allowlist.iter().enumerate() {
        let rule = exemption.rule.trim();
        let block_id = exemption.block_id.trim();
        if rule.is_empty() || block_id.is_empty() {
            return Err(invalid(
                &format!("allowlist[{index}]"),
                "invalid_exemption",
                "an exemption needs both a rule and a block_id",
            ));
        }
        if rule.contains('*') || block_id.contains('*') {
            return Err(invalid(
                &format!("allowlist[{index}]"),
                "invalid_exemption",
                "an exemption is scoped to an exact rule and block id; wildcards are refused",
            ));
        }
        let clean = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        out.push(ExemptionIn {
            rule: rule.to_owned(),
            block_id: block_id.to_owned(),
            reason: clean(&exemption.reason),
            adapter: clean(&exemption.adapter),
            audience: clean(&exemption.audience),
        });
    }
    Ok(out)
}

fn scope_matches(scoped: Option<&str>, actual: Option<&str>) -> bool {
    match scoped {
        None => true,
        Some(wanted) => actual.is_some_and(|have| have.eq_ignore_ascii_case(wanted)),
    }
}

fn apply_exemptions(
    findings: Vec<Finding>,
    allowlist: &[ExemptionIn],
    adapter: Option<&str>,
    audience: Option<&str>,
) -> (Vec<Finding>, Vec<ExemptionOut>) {
    let mut applied = vec![false; allowlist.len()];
    let mut kept = Vec::new();
    for finding in findings {
        let mut exempted = false;
        for (index, exemption) in allowlist.iter().enumerate() {
            if exemption.rule != finding.rule
                || exemption.block_id != finding.block_id
                || !scope_matches(exemption.adapter.as_deref(), adapter)
                || !scope_matches(exemption.audience.as_deref(), audience)
            {
                continue;
            }
            applied[index] = true;
            exempted = true;
        }
        if !exempted {
            kept.push(finding);
        }
    }
    let mut exemptions: Vec<ExemptionOut> = allowlist
        .iter()
        .enumerate()
        .map(|(index, exemption)| ExemptionOut {
            rule: exemption.rule.clone(),
            block_id: exemption.block_id.clone(),
            reason: exemption.reason.clone(),
            adapter: exemption.adapter.clone(),
            audience: exemption.audience.clone(),
            applied: applied[index],
        })
        .collect();
    exemptions.sort_by(|left, right| {
        (
            left.rule.as_str(),
            left.block_id.as_str(),
            left.adapter.as_deref().unwrap_or(""),
            left.audience.as_deref().unwrap_or(""),
        )
            .cmp(&(
                right.rule.as_str(),
                right.block_id.as_str(),
                right.adapter.as_deref().unwrap_or(""),
                right.audience.as_deref().unwrap_or(""),
            ))
    });
    (kept, exemptions)
}

fn finish_out(
    mut findings: Vec<Finding>,
    allowlist: &[ExemptionIn],
    adapter: Option<&str>,
    audience: Option<&str>,
    checked: usize,
) -> CheckOut {
    findings.sort_by(|left, right| {
        (
            left.block_id.as_str(),
            left.rule.as_str(),
            left.code.as_str(),
            left.detail.as_str(),
        )
            .cmp(&(
                right.block_id.as_str(),
                right.rule.as_str(),
                right.code.as_str(),
                right.detail.as_str(),
            ))
    });
    // Only byte-identical findings collapse. Distinct details (for example two different broken
    // links on the same page-level `links` block) are separate findings and must both be reported.
    findings.dedup_by(|left, right| {
        left.block_id == right.block_id
            && left.rule == right.rule
            && left.code == right.code
            && left.detail == right.detail
    });
    let (findings, exemptions) = apply_exemptions(findings, allowlist, adapter, audience);
    let ok = findings.iter().all(|finding| finding.severity != "error");
    CheckOut {
        ok,
        checklist_version: CHECKLIST_VERSION.to_owned(),
        checked,
        findings,
        exemptions,
    }
}

fn error_finding(rule: &str, code: &str, block_id: &str, detail: impl Into<String>) -> Finding {
    Finding {
        code: code.to_owned(),
        rule: rule.to_owned(),
        block_id: block_id.to_owned(),
        severity: "error".to_owned(),
        detail: detail.into(),
        checklist_version: CHECKLIST_VERSION.to_owned(),
    }
}

fn warning_finding(rule: &str, code: &str, block_id: &str, detail: impl Into<String>) -> Finding {
    Finding {
        severity: "warning".to_owned(),
        ..error_finding(rule, code, block_id, detail)
    }
}

fn blocks_of(plan: &Value) -> Vec<&Value> {
    for key in ["blocks", "sections"] {
        if let Some(Value::Array(items)) = plan.get(key) {
            return items.iter().collect();
        }
    }
    Vec::new()
}

fn block_id(block: &Value, index: usize) -> String {
    block
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("block-{}", index + 1))
}

fn page_block_id(plan: &Value) -> String {
    plan.get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| "document".to_owned())
}

fn collect_text(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_text(item, out);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if key == "id"
                    || key.ends_with("_id")
                    || matches!(
                        key.as_str(),
                        "block_id"
                            | "kind"
                            | "tone"
                            | "variant"
                            | "icon"
                            | "type"
                            | "role"
                            | "severity"
                            | "status"
                            | "ref_kind"
                            | "data_tr"
                            | "data_tr_markers"
                            | "benchmark"
                            | "required_caveat"
                            | "schema"
                    )
                {
                    continue;
                }
                collect_text(item, out);
            }
        }
        _ => {}
    }
}

fn block_text(block: &Value) -> String {
    let mut out = Vec::new();
    collect_text(block, &mut out);
    out.join("\n")
}

fn plan_text_units(plan: &Value, extra_copy: Option<&Vec<String>>) -> Vec<(String, String)> {
    let mut units: Vec<(String, String)> = Vec::new();
    for (index, block) in blocks_of(plan).iter().enumerate() {
        let id = block_id(block, index);
        units.push((id, block_text(block)));
    }
    let page_id = page_block_id(plan);
    let mut page_text = Vec::new();
    for key in [
        "title",
        "subtitle",
        "description",
        "meta_description",
        "summary",
        "body",
    ] {
        if let Some(value) = plan.get(key) {
            collect_text(value, &mut page_text);
        }
    }
    if !page_text.is_empty() {
        units.push((page_id.clone(), page_text.join("\n")));
    }
    if let Some(Value::Array(links)) = plan.get("links") {
        for link in links {
            let id = link
                .get("block_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| "links".to_owned());
            let mut text = Vec::new();
            collect_text(link, &mut text);
            units.push((id, text.join("\n")));
        }
    }
    if let Some(copy) = extra_copy {
        for text in copy {
            units.push((page_id.clone(), text.clone()));
        }
    }
    units
}

fn lower_contains(text: &str, needle: &str) -> bool {
    text.to_ascii_lowercase().contains(needle)
}

fn contains_word(text: &str, word: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let trimmed = word.to_ascii_lowercase();
    let mut start = 0_usize;
    while let Some(found) = lower[start..].find(&trimmed) {
        let begin = start + found;
        let end = begin + trimmed.len();
        let before_ok =
            begin == 0 || !bytes[begin - 1].is_ascii_alphanumeric() && bytes[begin - 1] != b'_';
        let after_ok =
            end >= bytes.len() || !bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_';
        if before_ok && after_ok {
            return true;
        }
        start = end;
    }
    false
}

fn contains_word_prefix(text: &str, prefix: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let prefix = prefix.to_ascii_lowercase();
    let mut start = 0_usize;
    while let Some(found) = lower[start..].find(&prefix) {
        let begin = start + found;
        let end = begin + prefix.len();
        let before_ok = begin == 0
            || !bytes[begin - 1].is_ascii_alphanumeric()
                && bytes[begin - 1] != b'_'
                && bytes[begin - 1] != b'-';
        let after_ok =
            end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        start = end;
    }
    false
}

fn find_commit_hash(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut index = 0_usize;
    while index < bytes.len() {
        let is_hex = |byte: u8| byte.is_ascii_hexdigit();
        if !is_hex(bytes[index]) {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && is_hex(bytes[index]) {
            index += 1;
        }
        let length = index - start;
        let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let after_ok = index >= bytes.len() || !bytes[index].is_ascii_alphanumeric();
        if (7..=40).contains(&length) && before_ok && after_ok {
            return Some(lower[start..index].to_owned());
        }
    }
    None
}

fn contains_uuid(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    if bytes.len() < 36 {
        return false;
    }
    for start in 0..=bytes.len() - 36 {
        let slice = &bytes[start..start + 36];
        let pattern = [8, 4, 4, 4, 12];
        let mut cursor = 0_usize;
        let mut valid = true;
        for (segment, length) in pattern.iter().enumerate() {
            if segment > 0 {
                if slice[cursor] != b'-' {
                    valid = false;
                    break;
                }
                cursor += 1;
            }
            for offset in 0..*length {
                if !slice[cursor + offset].is_ascii_hexdigit() {
                    valid = false;
                    break;
                }
            }
            if !valid {
                break;
            }
            cursor += *length;
        }
        if valid {
            let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
            let after_ok = start + 36 >= bytes.len() || !bytes[start + 36].is_ascii_alphanumeric();
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

fn private_ipv4(text: &str) -> Option<String> {
    for token in text.split(|ch: char| !(ch.is_ascii_digit() || ch == '.')) {
        let trimmed = token.trim_matches('.');
        if trimmed.is_empty() {
            continue;
        }
        let octets: Vec<&str> = trimmed.split('.').collect();
        if octets.len() != 4
            || octets
                .iter()
                .any(|octet| octet.is_empty() || octet.len() > 3)
        {
            continue;
        }
        let parsed: Option<Vec<u8>> = octets
            .iter()
            .map(|octet| octet.parse::<u8>().ok())
            .collect();
        let Some(parsed) = parsed else { continue };
        let private = parsed[0] == 10
            || (parsed[0] == 192 && parsed[1] == 168)
            || (parsed[0] == 172 && (16..=31).contains(&parsed[1]));
        if private {
            return Some(trimmed.to_owned());
        }
    }
    None
}

fn contains_port_literal(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    for index in 0..bytes.len() {
        if bytes[index] != b':' {
            continue;
        }
        if index > 0 && bytes[index - 1].is_ascii_digit() {
            continue;
        }
        let mut cursor = index + 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        let length = cursor - (index + 1);
        if !(2..=5).contains(&length) {
            continue;
        }
        if cursor < bytes.len() && bytes[cursor].is_ascii_alphanumeric() {
            continue;
        }
        let digits = &text[index + 1..cursor];
        if let Ok(port) = digits.parse::<u32>()
            && (1..=65535).contains(&port)
        {
            return Some(format!(":{digits}"));
        }
    }
    None
}

fn contains_private_path(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for needle in [
        "/users/",
        "/home/",
        "/private/",
        "~/",
        "c:\\",
        ".worktrees/",
    ] {
        if lower.contains(needle) {
            return Some(needle.to_owned());
        }
    }
    for token in text.split_whitespace() {
        let token = token
            .trim_matches(|ch: char| "\"'(<[{,:;!?)]}>".contains(ch))
            .to_ascii_lowercase();
        let token = token.strip_prefix("./").unwrap_or(&token);
        for prefix in [
            "crates/",
            "apps/",
            "scripts/",
            "migrations/",
            "docs/plans/",
            "seed/",
            "src/",
            "tests/",
            ".github/",
            "config/",
        ] {
            if token.starts_with(prefix) {
                return Some(token.to_owned());
            }
        }
    }
    None
}

fn block_is_design_mock(block: &Value) -> bool {
    if let Some(provenance) = block.get("provenance") {
        if provenance
            .get("origin")
            .and_then(Value::as_str)
            .is_some_and(|origin| origin.eq_ignore_ascii_case("design_mock"))
        {
            return true;
        }
        if provenance
            .get("source_note")
            .and_then(Value::as_str)
            .is_some_and(is_design_mock_note)
        {
            return true;
        }
    }
    block
        .get("source_note")
        .and_then(Value::as_str)
        .is_some_and(is_design_mock_note)
}

fn is_design_mock_note(note: &str) -> bool {
    let lower = note.to_ascii_lowercase();
    lower.contains("design mock") || lower.contains("mockup") || lower.contains("mock-up")
}

fn claims_live_product_ui(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("live product ui")
        || lower.contains("live product interface")
        || lower.contains("live product dashboard")
        || lower.contains("live ui")
        || (lower.contains("live") && lower.contains("product ui"))
}

fn claims_product_screenshot(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("product screenshot")
        || lower.contains("screenshot of the product")
        || lower.contains("live product screenshot")
        || (lower.contains("screenshot") && lower.contains("product"))
}

/// Whether a block is a benchmark/leaderboard table requiring a caveat.
pub(crate) fn is_benchmark_table(block: &Value) -> bool {
    let kind = block
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(
        kind.as_str(),
        "benchmark" | "leaderboard" | "benchmark_table"
    ) {
        return true;
    }
    if kind != "table" {
        return false;
    }
    if block.get("benchmark").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    if block.get("required_caveat").is_some() {
        return true;
    }
    for key in ["title", "label", "heading"] {
        if block.get(key).and_then(Value::as_str).is_some_and(|value| {
            let lower = value.to_ascii_lowercase();
            lower.contains("benchmark") || lower.contains("leaderboard")
        }) {
            return true;
        }
    }
    for key in ["headers", "columns"] {
        if let Some(Value::Array(items)) = block.get(key)
            && items.iter().any(|item| {
                item.as_str().is_some_and(|value| {
                    let lower = value.to_ascii_lowercase();
                    lower.contains("benchmark") || lower.contains("leaderboard")
                })
            })
        {
            return true;
        }
    }
    false
}

fn collect_caveat_values(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_caveat_values(item, out);
            }
        }
        Value::Object(map) => {
            for key in ["text", "caveat", "body", "detail"] {
                if let Some(value) = map.get(key) {
                    collect_caveat_values(value, out);
                }
            }
        }
        _ => {}
    }
}

/// Whether a benchmark table has its required caveat nearby (block, plan, ledger or extra).
pub(crate) fn benchmark_caveat_missing(
    block: &Value,
    plan: &Value,
    extra_caveats: &[String],
    ledger: Option<&Value>,
) -> Option<String> {
    if !is_benchmark_table(block) {
        return None;
    }
    let mut caveats = Vec::new();
    for key in ["caveat", "caveats"] {
        if let Some(value) = block.get(key) {
            collect_caveat_values(value, &mut caveats);
        }
    }
    if let Some(value) = plan.get("caveat").or_else(|| plan.get("caveats")) {
        collect_caveat_values(value, &mut caveats);
    }
    caveats.extend(extra_caveats.iter().cloned());
    if let Some(ledger) = ledger
        && let Some(Value::Array(entries)) = ledger.get("benchmarks")
    {
        for entry in entries {
            if let Some(value) = entry.get("caveats") {
                collect_caveat_values(value, &mut caveats);
            }
        }
    }
    if let Some(required) = block
        .get("required_caveat")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let required_lower = required.to_ascii_lowercase();
        if caveats
            .iter()
            .any(|caveat| caveat.to_ascii_lowercase().contains(&required_lower))
        {
            return None;
        }
        return Some(format!(
            "the benchmark table is missing its required caveat {required:?}"
        ));
    }
    let keywords = [
        "caveat",
        "not an official",
        "official",
        "rank",
        "reference only",
        "reference-only",
        "self-reported",
        "source-reported",
    ];
    if caveats.iter().any(|caveat| {
        let lower = caveat.to_ascii_lowercase();
        keywords.iter().any(|keyword| lower.contains(keyword))
    }) {
        return None;
    }
    Some("the benchmark table is missing its required caveat".to_owned())
}

// ── content.copy_check ───────────────────────────────────────────────────────────────────

fn copy_findings(
    plan: &Value,
    extra_copy: Option<&Vec<String>>,
    extra_caveats: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let units = plan_text_units(plan, extra_copy);
    for (block_id, text) in &units {
        if lower_contains(text, "/api/") {
            findings.push(error_finding(
                "copy.api_route",
                "api_route",
                block_id,
                "copy names an API route (/api/...)",
            ));
        }
        if let Some(port) = contains_port_literal(text) {
            findings.push(error_finding(
                "copy.port_literal",
                "port_literal",
                block_id,
                format!("copy names the port literal {port}"),
            ));
        }
        if let Some(hash) = find_commit_hash(text) {
            findings.push(error_finding(
                "copy.commit_hash",
                "commit_hash",
                block_id,
                format!("copy names the commit-like hash {hash}"),
            ));
        }
        let lower = text.to_ascii_lowercase();
        if lower.contains(".internal")
            || lower.contains(".local")
            || lower.contains(".svc.cluster")
            || lower.contains(".lan")
            || lower.contains(".corp")
        {
            findings.push(error_finding(
                "copy.internal_hostname",
                "internal_hostname",
                block_id,
                "copy names an internal-suffix hostname",
            ));
        }
        if let Some(ip) = private_ipv4(text) {
            findings.push(error_finding(
                "copy.private_ip",
                "private_ip",
                block_id,
                format!("copy names the private IP address {ip}"),
            ));
        }
        if lower_contains(text, "localhost")
            || text.contains("127.0.0.1")
            || text.contains("0.0.0.0")
        {
            findings.push(error_finding(
                "copy.localhost",
                "localhost",
                block_id,
                "copy names localhost or a loopback address",
            ));
        }
        if contains_uuid(text) {
            findings.push(error_finding(
                "copy.tenant_id",
                "tenant_id",
                block_id,
                "copy carries a tenant-like UUID",
            ));
        }
        if let Some(prefix) = [
            "dev-", "prod-", "staging-", "test-", "qa-", "preprod-", "dev_", "prod_", "staging_",
            "test_",
        ]
        .iter()
        .find(|prefix| contains_word_prefix(text, prefix))
        {
            findings.push(error_finding(
                "copy.environment_prefix",
                "environment_prefix",
                block_id,
                format!("copy carries the environment prefix {prefix:?}"),
            ));
        }
        if let Some(path) = contains_private_path(text) {
            findings.push(error_finding(
                "copy.private_path",
                "private_path",
                block_id,
                format!("copy names the private path {path:?}"),
            ));
        }
        if contains_word(text, "todo")
            || contains_word(text, "fixme")
            || lower.contains("note to self")
            || lower.contains("work in progress")
            || contains_word(text, "wip")
            || lower.contains("remember to")
            || lower.contains("as discussed in standup")
        {
            findings.push(error_finding(
                "copy.developer_diary",
                "developer_diary",
                block_id,
                "copy reads as a developer diary note",
            ));
        }
        if ["very", "really", "extremely"]
            .iter()
            .any(|word| contains_word(text, word))
        {
            findings.push(warning_finding(
                "copy.tone",
                "tone_intensifier",
                block_id,
                "copy uses a tone intensifier",
            ));
        }
    }
    for (index, block) in blocks_of(plan).iter().enumerate() {
        let id = block_id(block, index);
        let text = block_text(block);
        if block_is_design_mock(block)
            && (claims_product_screenshot(&text) || claims_live_product_ui(&text))
        {
            findings.push(error_finding(
                "copy.design_mock_as_product",
                "design_mock_as_product",
                &id,
                "a design mock is labelled as a product screenshot or live product UI",
            ));
        }
        if let Some(detail) = benchmark_caveat_missing(block, plan, extra_caveats, None) {
            findings.push(error_finding(
                "copy.benchmark_caveat",
                "benchmark_caveat_missing",
                &id,
                detail,
            ));
        }
    }
    findings
}

/// `content.copy_check` — deterministic public-safe copy rules.
#[crate::action(
    name = "content.copy_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_copy_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CopyCheckIn,
) -> Result<CheckOut, ActionError> {
    validate_checklist(input.checklist_version.as_deref())?;
    let exempts = normalise_exemptions(&input.allowlist)?;
    let plan = resolve_plan(
        &mut *tx,
        ctx.tenant,
        input.content_plan.as_ref(),
        input.document_id,
        input.blocks.as_ref(),
        input.links.as_ref(),
        "content.copy_check",
    )
    .await?;
    let checked = blocks_of(&plan).len();
    let findings = copy_findings(&plan, input.copy.as_ref(), &input.caveats);
    Ok(finish_out(
        findings,
        &exempts,
        input.adapter.as_deref(),
        input.audience.as_deref(),
        checked,
    ))
}

// ── content.evidence_check ───────────────────────────────────────────────────────────────

async fn resolve_ledger(
    conn: &mut PgConnection,
    tenant: TenantId,
    inline: Option<&Value>,
    ledger_document_id: Option<Uuid>,
    plan: &Value,
    action: &str,
) -> Result<Option<Value>, ActionError> {
    if let Some(value) = inline {
        return match value {
            Value::Object(_) => Ok(Some(value.clone())),
            Value::String(text) => {
                let parsed: Value = serde_json::from_str(text).map_err(|error| {
                    invalid(
                        "ledger",
                        "invalid_ledger",
                        format!("the inline evidence ledger JSON is unreadable: {error}"),
                    )
                })?;
                Ok(Some(parsed))
            }
            _ => Err(invalid(
                "ledger",
                "invalid_ledger",
                "the inline evidence ledger must be an object",
            )),
        };
    }
    if let Some(value) = plan.get("ledger").or_else(|| plan.get("evidence_ledger"))
        && value.is_object()
    {
        return Ok(Some(value.clone()));
    }
    let mut document_id = ledger_document_id;
    if document_id.is_none()
        && let Some(raw) = plan
            .get("ledger_document_id")
            .and_then(Value::as_str)
            .or_else(|| {
                plan.get("evidence")
                    .and_then(|evidence| evidence.get("ledger_document_id"))
                    .and_then(Value::as_str)
            })
    {
        document_id = Uuid::parse_str(raw).ok();
    }
    let Some(document_id) = document_id else {
        return Ok(None);
    };
    let record = common::load_active_document_tx(
        &mut *conn,
        tenant,
        document_id,
        "ledger_document_id",
        action,
    )
    .await?;
    if let Some(ledger) = record.meta.get("evidence_ledger").cloned() {
        return Ok(Some(ledger));
    }
    if let Some(body) = record.body.as_deref()
        && let Ok(parsed) = serde_json::from_str::<Value>(body)
        && parsed.is_object()
    {
        return Ok(Some(parsed));
    }
    Err(invalid(
        "ledger_document_id",
        "not_an_evidence_ledger",
        "the document carries no meta.evidence_ledger",
    ))
}

struct CitedClaim {
    block_id: String,
    id: String,
}

fn collect_cited_claims(plan: &Value) -> Vec<CitedClaim> {
    let mut claims = Vec::new();
    for key in ["claims", "cited_claims"] {
        let Some(Value::Array(items)) = plan.get(key) else {
            continue;
        };
        for item in items {
            match item {
                Value::String(id) => {
                    let id = id.trim().to_owned();
                    if !id.is_empty() {
                        claims.push(CitedClaim {
                            block_id: page_block_id(plan),
                            id,
                        });
                    }
                }
                Value::Object(_) => {
                    let id = item
                        .get("id")
                        .or_else(|| item.get("claim_id"))
                        .or_else(|| item.get("claim"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned);
                    if let Some(id) = id {
                        let block_id = item
                            .get("block_id")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(str::to_owned)
                            .unwrap_or_else(|| page_block_id(plan));
                        claims.push(CitedClaim { block_id, id });
                    }
                }
                _ => {}
            }
        }
    }
    for (index, block) in blocks_of(plan).iter().enumerate() {
        let id = block_id(block, index);
        for key in ["claims", "claim_ids"] {
            match block.get(key) {
                Some(Value::String(claim_id)) => {
                    let claim_id = claim_id.trim();
                    if !claim_id.is_empty() {
                        claims.push(CitedClaim {
                            block_id: id.clone(),
                            id: claim_id.to_owned(),
                        });
                    }
                }
                Some(Value::Array(items)) => {
                    for item in items {
                        if let Some(claim_id) = item
                            .as_str()
                            .or_else(|| item.get("id").and_then(Value::as_str))
                            .or_else(|| item.get("claim_id").and_then(Value::as_str))
                        {
                            let claim_id = claim_id.trim();
                            if !claim_id.is_empty() {
                                claims.push(CitedClaim {
                                    block_id: id.clone(),
                                    id: claim_id.to_owned(),
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(claim_id) = block
            .get("claim_id")
            .or_else(|| block.get("claim"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            claims.push(CitedClaim {
                block_id: id.clone(),
                id: claim_id.to_owned(),
            });
        } else if block
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind.eq_ignore_ascii_case("claim"))
            && let Some(id) = block
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
        {
            claims.push(CitedClaim {
                block_id: id.to_owned(),
                id: id.to_owned(),
            });
        }
    }
    claims
}

fn collect_ref_kinds(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, item) in map {
                if matches!(key.as_str(), "ref_kind" | "source_kind")
                    && let Some(text) = item.as_str()
                {
                    let lower = text.to_ascii_lowercase();
                    if lower == "committed" || lower == "branch" {
                        out.insert(lower);
                    }
                }
                collect_ref_kinds(item, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_ref_kinds(item, out);
            }
        }
        _ => {}
    }
}

fn evidence_findings(
    plan: &Value,
    ledger: Option<&Value>,
    extra_caveats: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let ledger_claims: BTreeMap<String, &Value> = ledger
        .and_then(|ledger| ledger.get("claims"))
        .and_then(Value::as_array)
        .map(|claims| {
            claims
                .iter()
                .filter_map(|claim| {
                    claim
                        .get("id")
                        .and_then(Value::as_str)
                        .map(|id| (id.to_owned(), claim))
                })
                .collect()
        })
        .unwrap_or_default();
    for cited in collect_cited_claims(plan) {
        if ledger.is_none() {
            findings.push(error_finding(
                "evidence.claim",
                "claim_missing",
                &cited.block_id,
                format!("claim {:?} is cited without an evidence ledger", cited.id),
            ));
            continue;
        }
        let Some(claim) = ledger_claims.get(&cited.id) else {
            findings.push(error_finding(
                "evidence.claim",
                "claim_missing",
                &cited.block_id,
                format!("claim {:?} is absent from the evidence ledger", cited.id),
            ));
            continue;
        };
        let status = claim
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("verified")
            .to_ascii_lowercase();
        if status == "superseded" {
            findings.push(error_finding(
                "evidence.claim_status",
                "claim_superseded",
                &cited.block_id,
                format!("claim {:?} is superseded and may not be cited", cited.id),
            ));
        } else if status == "retracted" {
            findings.push(error_finding(
                "evidence.claim_status",
                "claim_retracted",
                &cited.block_id,
                format!("claim {:?} is retracted and may not be cited", cited.id),
            ));
        }
    }
    for (index, block) in blocks_of(plan).iter().enumerate() {
        let id = block_id(block, index);
        if let Some(detail) = benchmark_caveat_missing(block, plan, extra_caveats, ledger) {
            findings.push(error_finding(
                "evidence.benchmark_caveat",
                "benchmark_caveat_missing",
                &id,
                detail,
            ));
        }
        let mut kinds = BTreeSet::new();
        collect_ref_kinds(block, &mut kinds);
        if kinds.contains("committed") && kinds.contains("branch") {
            findings.push(error_finding(
                "evidence.ref_kind",
                "mixed_ref_kinds",
                &id,
                "one labelled group mixes committed and branch-rerun labels",
            ));
        }
    }
    let mut kinds = BTreeSet::new();
    collect_ref_kinds(plan, &mut kinds);
    if kinds.contains("committed") && kinds.contains("branch") && blocks_of(plan).is_empty() {
        findings.push(error_finding(
            "evidence.ref_kind",
            "mixed_ref_kinds",
            &page_block_id(plan),
            "one labelled group mixes committed and branch-rerun labels",
        ));
    }
    findings
}

/// `content.evidence_check` — claims, caveats and committed/branch labels against the ledger.
#[crate::action(
    name = "content.evidence_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_evidence_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceCheckIn,
) -> Result<CheckOut, ActionError> {
    validate_checklist(input.checklist_version.as_deref())?;
    let exempts = normalise_exemptions(&input.allowlist)?;
    let plan = resolve_plan(
        &mut *tx,
        ctx.tenant,
        input.content_plan.as_ref(),
        input.document_id,
        input.blocks.as_ref(),
        input.links.as_ref(),
        "content.evidence_check",
    )
    .await?;
    let ledger = resolve_ledger(
        &mut *tx,
        ctx.tenant,
        input.ledger.as_ref(),
        input.ledger_document_id,
        &plan,
        "content.evidence_check",
    )
    .await?;
    let checked = blocks_of(&plan).len() + collect_cited_claims(&plan).len();
    let findings = evidence_findings(&plan, ledger.as_ref(), &input.caveats);
    Ok(finish_out(
        findings,
        &exempts,
        input.adapter.as_deref(),
        input.audience.as_deref(),
        checked,
    ))
}

// ── content.seo_a11y_check ───────────────────────────────────────────────────────────────

fn block_has_data_tr(block: &Value) -> bool {
    for key in [
        "data_tr",
        "data_tr_markers",
        "translation_markers",
        "i18n_markers",
    ] {
        if let Some(value) = block.get(key) {
            match value {
                Value::Bool(true) => return true,
                Value::Array(items) if !items.is_empty() => return true,
                Value::String(text) if !text.trim().is_empty() => return true,
                Value::Number(number) if number.as_u64().unwrap_or(0) > 0 => return true,
                _ => {}
            }
        }
    }
    fn scan(value: &Value) -> bool {
        match value {
            Value::String(text) => text.to_ascii_lowercase().contains("data-tr"),
            Value::Array(items) => items.iter().any(scan),
            Value::Object(map) => map.values().any(scan),
            _ => false,
        }
    }
    scan(block)
}

fn scan_data_tr(value: &Value) -> bool {
    match value {
        Value::String(text) => text.to_ascii_lowercase().contains("data-tr"),
        Value::Array(items) => items.iter().any(scan_data_tr),
        Value::Object(map) => map.values().any(scan_data_tr),
        _ => false,
    }
}

fn plan_has_data_tr(plan: &Value) -> bool {
    if plan.get("data_tr").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    if let Some(value) = plan.get("data_tr_markers") {
        match value {
            Value::Bool(true) => return true,
            Value::Array(items) if !items.is_empty() => return true,
            Value::String(text) if !text.trim().is_empty() => return true,
            _ => {}
        }
    }
    blocks_of(plan).iter().any(|block| block_has_data_tr(block)) || scan_data_tr(plan)
}

fn known_routes(
    plan: &Value,
    extra_routes: Option<&Vec<String>>,
    route: Option<&str>,
) -> BTreeSet<String> {
    let mut routes = BTreeSet::new();
    if let Some(route) = route.map(str::trim).filter(|value| !value.is_empty()) {
        routes.insert(route.to_owned());
    }
    if let Some(value) = plan.get("route").and_then(Value::as_str) {
        routes.insert(value.trim().to_owned());
    }
    for key in ["routes", "known_routes", "pages"] {
        if let Some(Value::Array(items)) = plan.get(key) {
            for item in items {
                match item {
                    Value::String(route) => {
                        routes.insert(route.trim().to_owned());
                    }
                    Value::Object(_) => {
                        for field in ["route", "path", "href"] {
                            if let Some(route) = item.get(field).and_then(Value::as_str) {
                                routes.insert(route.trim().to_owned());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if let Some(extra) = extra_routes {
        for route in extra {
            routes.insert(route.trim().to_owned());
        }
    }
    routes.remove("");
    routes
}

struct PlanLink {
    block_id: String,
    kind: Option<String>,
    target: String,
}

fn collect_links(plan: &Value) -> Vec<PlanLink> {
    let mut links = Vec::new();
    let collect_one = |link: &Value, default_block: &str, out: &mut Vec<PlanLink>| {
        let target = link
            .get("href")
            .or_else(|| link.get("url"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let Some(target) = target else { return };
        let block_id = link
            .get("block_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| default_block.to_owned());
        let kind = link
            .get("kind")
            .and_then(Value::as_str)
            .map(|value| value.trim().to_ascii_lowercase());
        out.push(PlanLink {
            block_id,
            kind,
            target,
        });
    };
    if let Some(Value::Array(items)) = plan.get("links") {
        for link in items {
            collect_one(link, "links", &mut links);
        }
    }
    for (index, block) in blocks_of(plan).iter().enumerate() {
        let id = block_id(block, index);
        if let Some(Value::Array(items)) = block.get("links") {
            for link in items {
                collect_one(link, &id, &mut links);
            }
        }
        if let Some(href) = block
            .get("href")
            .or_else(|| block.get("url"))
            .and_then(Value::as_str)
        {
            let target = href.trim();
            if !target.is_empty() {
                links.push(PlanLink {
                    block_id: id,
                    kind: block
                        .get("kind")
                        .and_then(Value::as_str)
                        .map(|value| value.trim().to_ascii_lowercase()),
                    target: target.to_owned(),
                });
            }
        }
    }
    links
}

fn seo_a11y_findings(
    plan: &Value,
    extra_routes: Option<&Vec<String>>,
    route: Option<&str>,
    i18n_override: Option<&str>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let block_entries: Vec<(String, &Value)> = blocks_of(plan)
        .into_iter()
        .enumerate()
        .map(|(index, block)| (block_id(block, index), block))
        .collect();
    let block_ids: BTreeSet<String> = block_entries
        .iter()
        .map(|(id, _)| id.clone())
        .filter(|id| !id.starts_with("block-"))
        .collect();
    let routes = known_routes(plan, extra_routes, route);

    for link in collect_links(plan) {
        let internal = link.kind.as_deref() == Some("internal")
            || (link.target.starts_with('/') && !link.target.starts_with("//"))
            || link.target.starts_with('#');
        if !internal {
            continue;
        }
        if let Some(anchor) = link.target.strip_prefix('#') {
            let anchor = anchor.split('?').next().unwrap_or(anchor).trim();
            if anchor.is_empty() || !block_ids.contains(anchor) {
                findings.push(error_finding(
                    "seo_a11y.internal_link",
                    "broken_internal_link",
                    &link.block_id,
                    format!("internal anchor #{anchor} matches no block id"),
                ));
            }
            continue;
        }
        let path = link.target.split(['?', '#']).next().unwrap_or(&link.target);
        let valid = path == "/" || routes.contains(path);
        if !valid {
            findings.push(error_finding(
                "seo_a11y.internal_link",
                "broken_internal_link",
                &link.block_id,
                format!("internal link {path:?} resolves to no route in the plan"),
            ));
        }
    }

    let i18n = i18n_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            plan.get("i18n")
                .or_else(|| plan.get("i18n_policy"))
                .and_then(Value::as_str)
                .map(|value| value.trim().to_owned())
        })
        .unwrap_or_default()
        .to_ascii_lowercase();
    if (i18n == "en_only" || i18n == "en-only") && plan_has_data_tr(plan) {
        findings.push(error_finding(
            "seo_a11y.i18n",
            "data_tr_markers",
            &page_block_id(plan),
            "an en_only page must not carry data-tr translation markers",
        ));
    }

    let mut seen_ids: BTreeMap<String, usize> = BTreeMap::new();
    for (id, block) in &block_entries {
        if !id.starts_with("block-") {
            *seen_ids.entry(id.clone()).or_default() += 1;
        }
        let kind = block
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(kind.as_str(), "image" | "figure" | "screenshot" | "still") {
            let has_alt = block
                .get("alt")
                .and_then(Value::as_str)
                .is_some_and(|alt| !alt.trim().is_empty());
            if !has_alt {
                findings.push(error_finding(
                    "seo_a11y.image_alt",
                    "image_alt_missing",
                    id,
                    "an image/figure block carries no alt text",
                ));
            }
        }
    }
    for (id, count) in seen_ids {
        if count > 1 {
            findings.push(error_finding(
                "seo_a11y.duplicate_id",
                "duplicate_block_id",
                &id,
                format!("block id {id:?} appears {count} times"),
            ));
        }
    }
    findings
}

/// `content.seo_a11y_check` — internal links, i18n markers and basic a11y/SEO structure.
#[crate::action(
    name = "content.seo_a11y_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_seo_a11y_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SeoA11yCheckIn,
) -> Result<CheckOut, ActionError> {
    validate_checklist(input.checklist_version.as_deref())?;
    let exempts = normalise_exemptions(&input.allowlist)?;
    let plan = resolve_plan(
        &mut *tx,
        ctx.tenant,
        input.content_plan.as_ref(),
        input.document_id,
        input.blocks.as_ref(),
        input.links.as_ref(),
        "content.seo_a11y_check",
    )
    .await?;
    let checked = blocks_of(&plan).len() + collect_links(&plan).len();
    let findings = seo_a11y_findings(
        &plan,
        input.routes.as_ref(),
        input.route.as_deref(),
        input.i18n.as_deref(),
    );
    Ok(finish_out(
        findings,
        &exempts,
        input.adapter.as_deref(),
        input.audience.as_deref(),
        checked,
    ))
}
