//! CONTENT WP1 — the channel-neutral content brief document (`content.content_brief/1`).
//!
//! A content brief is a versioned conveyor document (AD10) stored under `document.meta.
//! content_brief`. [`prepare_content_brief_tx`] is called beside [`prepare_page_spec_tx`] from
//! `documents.compose` and `documents.update`; it validates the field set and re-derives the
//! server-owned `schema`, `tenant` and draft `review_status`.

use conveyor_domain::TenantId;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::ActionError;
use crate::spec::FieldError;

use super::page_spec::{
    ContentTarget, content_channel_error, i18n_error, required_field, tenant_slug_tx,
    validate_content_target,
};

/// The document metadata key carrying a content brief.
pub const CONTENT_BRIEF_KEY: &str = "content_brief";
/// The content-brief schema marker.
pub const CONTENT_BRIEF_SCHEMA: &str = "content.content_brief/1";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// One claim or message in a content brief: a plain string or a structured item.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BriefClaim {
    /// A plain claim string.
    Text(String),
    /// A structured claim naming its text and optional evidence/status.
    Item(BriefClaimItem),
}

/// The structured form of a brief claim.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefClaimItem {
    /// Optional claim id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The claim text (`summary` is accepted as an alias).
    #[serde(default, alias = "summary", skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The claim text, when supplied under that name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
    /// Evidence references supporting the claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Vec<String>>,
    /// Optional claim status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The stored `content.content_brief/1` document inside `document.meta.content_brief`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentBrief {
    /// The schema marker (`content.content_brief/1`).
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    pub tenant: String,
    /// The channel.
    pub channel: String,
    /// The audience.
    pub audience: String,
    /// The content goals.
    pub goals: Vec<String>,
    /// The claims the content must make.
    #[serde(default)]
    pub claims: Vec<BriefClaim>,
    /// The messages the content must carry, when named that way.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<BriefClaim>,
    /// The caveats the content must carry.
    pub caveats: Vec<String>,
    /// The i18n policy.
    pub i18n: String,
    /// The target binding.
    pub target: ContentTarget,
    /// The review lifecycle state at draft time; the authoritative review is the approval row.
    pub review_status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContentBriefInput {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    tenant: Option<String>,
    #[serde(default)]
    review_status: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    audience: Option<String>,
    #[serde(default)]
    goals: Option<Vec<String>>,
    #[serde(default)]
    claims: Option<Vec<BriefClaim>>,
    #[serde(default)]
    messages: Option<Vec<BriefClaim>>,
    #[serde(default)]
    caveats: Option<Vec<String>>,
    #[serde(default, alias = "i18n_policy")]
    i18n: Option<String>,
    #[serde(default, alias = "target_binding")]
    target: Option<ContentTarget>,
}

const BRIEF_KEYS: &[&str] = &[
    "schema",
    "tenant",
    "review_status",
    "channel",
    "audience",
    "goals",
    "claims",
    "messages",
    "caveats",
    "i18n",
    "i18n_policy",
    "target",
    "target_binding",
];

fn trim_string_list(values: &mut [String], field: &str, errors: &mut Vec<FieldError>) {
    for (index, value) in values.iter_mut().enumerate() {
        let trimmed = value.trim().to_owned();
        if trimmed.is_empty() {
            errors.push(required_field(
                &format!("{field}[{index}]"),
                "a value cannot be empty",
            ));
        }
        *value = trimmed;
    }
}

fn validate_brief_claims(claims: &mut [BriefClaim], prefix: &str, errors: &mut Vec<FieldError>) {
    for (index, claim) in claims.iter_mut().enumerate() {
        let field = format!("{prefix}[{index}]");
        match claim {
            BriefClaim::Text(text) => {
                let trimmed = text.trim().to_owned();
                if trimmed.is_empty() {
                    errors.push(required_field(&field, "a claim cannot be empty"));
                }
                *text = trimmed;
            }
            BriefClaim::Item(item) => {
                item.id = item
                    .id
                    .take()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty());
                item.status = item
                    .status
                    .take()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty());
                item.text = item
                    .text
                    .take()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty());
                item.claim = item
                    .claim
                    .take()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty());
                if item.text.is_none() {
                    item.text = item.claim.clone();
                }
                if let Some(evidence) = item.evidence.as_mut() {
                    for (evidence_index, entry) in evidence.iter_mut().enumerate() {
                        let trimmed = entry.trim().to_owned();
                        if trimmed.is_empty() {
                            errors.push(required_field(
                                &format!("{field}.evidence[{evidence_index}]"),
                                "an evidence reference cannot be empty",
                            ));
                        }
                        *entry = trimmed;
                    }
                }
                if item.text.is_none() {
                    errors.push(required_field(
                        &format!("{field}.text"),
                        "a structured claim needs text",
                    ));
                }
            }
        }
    }
}

/// Validate and canonicalise `meta.content_brief` for a content-brief document.
///
/// The tenant and draft review status are always written server-side. A brief without a channel,
/// audience, goals, claims or messages, caveats, i18n policy or target binding is refused with a
/// typed 422 listing the missing fields.
pub(crate) async fn prepare_content_brief_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &mut Value,
) -> Result<Option<ContentBrief>, ActionError> {
    let Some(raw) = meta.get(CONTENT_BRIEF_KEY).cloned() else {
        return Ok(None);
    };
    if !raw.is_object() {
        return Err(invalid(
            "meta.content_brief",
            "invalid_type",
            "the content brief must be a JSON object",
        ));
    }
    if let Some(object) = raw.as_object() {
        for key in object.keys() {
            if !BRIEF_KEYS.contains(&key.as_str()) {
                return Err(invalid(
                    &format!("meta.content_brief.{key}"),
                    "unknown_field",
                    format!("field {key:?} is not a known content brief field"),
                ));
            }
        }
    }
    if let Some(schema) = raw.get("schema").and_then(Value::as_str)
        && schema.trim() != CONTENT_BRIEF_SCHEMA
    {
        return Err(invalid(
            "meta.content_brief.schema",
            "invalid_value",
            format!("the content brief schema must be {CONTENT_BRIEF_SCHEMA:?}"),
        ));
    }
    let input: ContentBriefInput = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "meta.content_brief",
            "invalid_content_brief",
            format!("the content brief does not match the required shape: {error}"),
        )
    })?;
    let ContentBriefInput {
        schema: _echoed_schema,
        tenant: _echoed_tenant,
        review_status: _echoed_review_status,
        channel,
        audience,
        goals,
        claims,
        messages,
        caveats,
        i18n,
        target,
    } = input;
    let mut errors: Vec<FieldError> = Vec::new();

    let channel = match channel.as_deref() {
        Some(raw) => {
            if let Some(error) = content_channel_error("meta.content_brief.channel", raw) {
                errors.push(error);
            }
            raw.trim().to_owned()
        }
        None => {
            errors.push(required_field(
                "meta.content_brief.channel",
                "a content brief needs a channel",
            ));
            String::new()
        }
    };
    let audience = match audience.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => value.to_owned(),
        _ => {
            errors.push(required_field(
                "meta.content_brief.audience",
                "a content brief needs an audience",
            ));
            String::new()
        }
    };
    let mut goals = goals.unwrap_or_default();
    if goals.is_empty() {
        errors.push(required_field(
            "meta.content_brief.goals",
            "a content brief needs at least one goal",
        ));
    }
    trim_string_list(&mut goals, "meta.content_brief.goals", &mut errors);

    let mut claims = claims.unwrap_or_default();
    let mut messages = messages.unwrap_or_default();
    if claims.is_empty() && messages.is_empty() {
        errors.push(required_field(
            "meta.content_brief.claims",
            "a content brief needs at least one claim or message",
        ));
    }
    validate_brief_claims(&mut claims, "meta.content_brief.claims", &mut errors);
    validate_brief_claims(&mut messages, "meta.content_brief.messages", &mut errors);

    let mut caveats = caveats.unwrap_or_default();
    if caveats.is_empty() {
        errors.push(required_field(
            "meta.content_brief.caveats",
            "a content brief needs at least one caveat",
        ));
    }
    trim_string_list(&mut caveats, "meta.content_brief.caveats", &mut errors);

    let i18n = match i18n.as_deref() {
        Some(raw) => {
            if let Some(error) = i18n_error("meta.content_brief.i18n", raw) {
                errors.push(error);
            }
            raw.trim().to_owned()
        }
        None => {
            errors.push(required_field(
                "meta.content_brief.i18n",
                "a content brief needs an i18n policy",
            ));
            String::new()
        }
    };
    let target = match target {
        Some(mut target) => {
            validate_content_target(&mut target, "meta.content_brief.target", &mut errors);
            Some(target)
        }
        None => {
            errors.push(required_field(
                "meta.content_brief.target",
                "a content brief needs a target binding",
            ));
            None
        }
    };
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    let tenant_slug = tenant_slug_tx(conn, tenant).await?;
    let brief = ContentBrief {
        schema: CONTENT_BRIEF_SCHEMA.to_owned(),
        tenant: tenant_slug,
        channel,
        audience,
        goals,
        claims,
        messages,
        caveats,
        i18n,
        target: target.unwrap_or_default(),
        review_status: "draft".to_owned(),
    };
    meta[CONTENT_BRIEF_KEY] = serde_json::to_value(&brief).map_err(|_| ActionError::internal())?;
    Ok(Some(brief))
}
