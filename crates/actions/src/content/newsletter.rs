#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — the newsletter issue spec, preview/QA and the approval-gated
//! send.
//!
//! * `content.newsletter_preview` validates the newsletter issue (`subject`, explicit
//!   `recipients` or an `audience_rule`, `plain_text`, optional `html_body`, `consent_policy` and
//!   `caveats`) on a `site.page_spec/2` with `channel: newsletter`, renders the preview through
//!   the existing render path and records a `content.qa_report/1` document bound to the issue
//!   version.
//! * `content.newsletter_send` composes the existing approval primitive and the existing
//!   single-recipient `email.send`: it requires a current distinct-reviewer approval for the issue
//!   version, an approved recipient set, a stored server-side consent record per recipient (the
//!   caller-supplied `consent_granted` boolean is ignored) and the server-side
//!   `email_suppression` check (zero network calls when suppressed), then calls `email.send` once
//!   per recipient. There is no new transport and no bulk or automatic send path.

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentRecord, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};

use super::common;

/// The document metadata key carrying a newsletter issue.
pub const NEWSLETTER_ISSUE_KEY: &str = "newsletter_issue";
/// The newsletter issue schema marker.
pub const NEWSLETTER_ISSUE_SCHEMA: &str = "content.newsletter_issue/1";
/// The QA report metadata key.
pub const QA_REPORT_KEY: &str = "qa_report";
/// The QA report schema marker.
pub const QA_REPORT_SCHEMA: &str = "content.qa_report/1";
/// The approval gate newsletter sends are recorded under.
pub const NEWSLETTER_SEND_GATE: &str = "content.newsletter_send";
/// The default QA runner profile named on the preview report.
pub const DEFAULT_QA_PROFILE: &str = "content.newsletter.preview";
/// The existing single-recipient send action composed once per recipient.
pub const EMAIL_SEND_ACTION: &str = "email.send";
/// The preview QA path recorded on the report: the actual registered preview action, not an
/// unregistered runner profile.
pub const QA_RUNNER_PROFILE: &str = "content.newsletter_preview";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

/// The stored `content.newsletter_issue/1` issue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterIssue {
    /// The schema marker.
    pub schema: String,
    /// The owning tenant slug.
    pub tenant: String,
    /// The issue subject line.
    pub subject: String,
    /// The explicit recipient list.
    #[serde(default)]
    pub recipients: Vec<String>,
    /// The audience rule when recipients are not listed explicitly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience_rule: Option<String>,
    /// The plain-text body.
    pub plain_text: String,
    /// The optional HTML body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// The tenant consent policy.
    pub consent_policy: String,
    /// The issue caveats.
    #[serde(default)]
    pub caveats: Vec<String>,
}

/// The draft shape accepted from `meta.newsletter_issue` or an inline issue.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct NewsletterIssueDraft {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    tenant: Option<String>,
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    recipients: Option<Vec<String>>,
    #[serde(default, alias = "audience", alias = "recipient_rule")]
    audience_rule: Option<String>,
    #[serde(default, alias = "body", alias = "text_body", alias = "text")]
    plain_text: Option<String>,
    #[serde(default, alias = "html")]
    html_body: Option<String>,
    #[serde(default, alias = "consent")]
    consent_policy: Option<String>,
    #[serde(default)]
    caveats: Option<Vec<String>>,
}

/// Normalise and validate one recipient email address.
fn normalize_address(raw: &str, field: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    if lower.is_empty()
        || lower.len() > 254
        || lower.chars().any(char::is_whitespace)
        || lower.chars().any(char::is_control)
    {
        return Err(invalid(
            field,
            "invalid_address",
            "must be an email address of at most 254 characters",
        ));
    }
    let mut parts = lower.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid(
            field,
            "invalid_address",
            "must be an email address with one '@'",
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return Err(invalid(
            field,
            "invalid_address",
            "must be an email address whose domain has a dot",
        ));
    }
    Ok(lower)
}

fn validate_issue(raw: &Value, tenant_slug: &str) -> Result<NewsletterIssue, ActionError> {
    let draft: NewsletterIssueDraft = serde_json::from_value(raw.clone()).map_err(|error| {
        invalid(
            NEWSLETTER_ISSUE_KEY,
            "invalid_newsletter_issue",
            format!("the newsletter issue does not match the required shape: {error}"),
        )
    })?;
    if let Some(schema) = draft.schema.as_deref()
        && !schema.trim().is_empty()
        && schema.trim() != NEWSLETTER_ISSUE_SCHEMA
    {
        return Err(invalid(
            "newsletter_issue.schema",
            "invalid_value",
            format!("the newsletter issue schema must be {NEWSLETTER_ISSUE_SCHEMA:?}"),
        ));
    }
    let mut errors: Vec<crate::spec::FieldError> = Vec::new();
    let subject = draft
        .subject
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if subject.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.subject".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a subject".to_owned(),
        });
    } else if subject.len() > 998 {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.subject".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "the subject must be at most 998 characters".to_owned(),
        });
    }
    let mut recipients = Vec::new();
    if let Some(list) = draft.recipients.as_ref() {
        for (index, raw) in list.iter().enumerate() {
            match normalize_address(raw, &format!("newsletter_issue.recipients[{index}]")) {
                Ok(address) => {
                    if !recipients.contains(&address) {
                        recipients.push(address);
                    }
                }
                Err(error) => errors.extend(error.errors),
            }
        }
    }
    let audience_rule = draft
        .audience_rule
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if recipients.is_empty() && audience_rule.is_none() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.recipients".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs recipients or an audience_rule".to_owned(),
        });
    }
    let plain_text = draft
        .plain_text
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if plain_text.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.plain_text".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a plain-text body".to_owned(),
        });
    } else if plain_text.len() > 256 * 1024 {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.plain_text".to_owned(),
            code: "too_large".to_owned(),
            detail: "the plain-text body must be at most 256 KiB".to_owned(),
        });
    }
    let html_body = draft
        .html_body
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(html) = html_body.as_ref()
        && html.len() > 512 * 1024
    {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.html_body".to_owned(),
            code: "too_large".to_owned(),
            detail: "the HTML body must be at most 512 KiB".to_owned(),
        });
    }
    let consent_policy = draft
        .consent_policy
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if consent_policy.is_empty() {
        errors.push(crate::spec::FieldError {
            field: "newsletter_issue.consent_policy".to_owned(),
            code: "required".to_owned(),
            detail: "a newsletter issue needs a consent policy".to_owned(),
        });
    }
    let mut caveats = draft.caveats.unwrap_or_default();
    for (index, caveat) in caveats.iter_mut().enumerate() {
        let trimmed = caveat.trim().to_owned();
        if trimmed.is_empty() {
            errors.push(crate::spec::FieldError {
                field: format!("newsletter_issue.caveats[{index}]"),
                code: "required".to_owned(),
                detail: "a caveat cannot be empty".to_owned(),
            });
        }
        *caveat = trimmed;
    }
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    Ok(NewsletterIssue {
        schema: NEWSLETTER_ISSUE_SCHEMA.to_owned(),
        tenant: tenant_slug.to_owned(),
        subject,
        recipients,
        audience_rule,
        plain_text,
        html_body,
        consent_policy,
        caveats,
    })
}

fn require_newsletter_spec(spec_document: &DocumentRecord) -> Result<(), ActionError> {
    let Some(spec) = spec_document.meta.get("page_spec") else {
        return Err(invalid(
            "document_id",
            "not_a_newsletter_spec",
            "the issue document carries no meta.page_spec",
        ));
    };
    let schema = spec
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if schema != crate::site::page_spec::PAGE_SPEC_SCHEMA_V2 {
        return Err(invalid(
            "document_id",
            "not_a_newsletter_spec",
            format!("the issue needs a {schema} site.page_spec/2 document"),
        ));
    }
    let channel = spec
        .get("channel")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if channel != "newsletter" {
        return Err(invalid(
            "document_id",
            "channel_mismatch",
            format!("the newsletter channel requires channel `newsletter`, not {channel:?}"),
        ));
    }
    Ok(())
}

fn issue_plan_sha(issue: &NewsletterIssue, issue_version: u64) -> String {
    common::content_hash(&json!({
        "schema": NEWSLETTER_ISSUE_SCHEMA,
        "issue_version": issue_version,
        "subject": issue.subject,
        "recipients": issue.recipients,
        "audience_rule": issue.audience_rule,
        "plain_text": issue.plain_text,
        "html_body": issue.html_body,
        "consent_policy": issue.consent_policy,
        "caveats": issue.caveats,
    }))
}

fn escape_html_text(text: &str, line_breaks: bool) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            '\n' if line_breaks => escaped.push_str("<br>"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn preview_html(issue: &NewsletterIssue) -> String {
    if let Some(html) = issue.html_body.as_ref() {
        return html.clone();
    }
    format!(
        "<article><h1>{}</h1><div>{}</div></article>",
        escape_html_text(&issue.subject, false),
        escape_html_text(&issue.plain_text, true)
    )
}

/// Whether a newsletter HTML body contains any active or unsafe construct. The validator is a
/// strict, fail-closed HTML-subset scanner; it is not a blacklist of literal strings.
fn html_has_unsafe_construct(html: &str) -> bool {
    validate_newsletter_html(html).is_err()
}

fn html_local_name(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn is_banned_html_tag(local: &str) -> bool {
    matches!(
        local,
        "script"
            | "iframe"
            | "frame"
            | "frameset"
            | "object"
            | "embed"
            | "applet"
            | "base"
            | "basefont"
            | "bgsound"
            | "isindex"
            | "keygen"
            | "link"
            | "meta"
            | "form"
            | "input"
            | "button"
            | "select"
            | "option"
            | "optgroup"
            | "textarea"
            | "svg"
            | "math"
            | "template"
            | "portal"
            | "noscript"
    )
}

fn is_void_html_tag(local: &str) -> bool {
    matches!(
        local,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_html_name_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_' | b'.')
}

fn html_named_entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{00a0}',
        "colon" => ':',
        "tab" | "Tab" => '\t',
        "newline" | "NewLine" => '\n',
        "sol" => '/',
        "semi" => ';',
        "lpar" => '(',
        "rpar" => ')',
        "comma" => ',',
        "period" => '.',
        "excl" => '!',
        "num" => '#',
        "dollar" => '$',
        "percnt" => '%',
        "ast" => '*',
        "plus" => '+',
        "equals" => '=',
        "quest" => '?',
        "commat" => '@',
        "lsqb" => '[',
        "bsol" => '\\',
        "rsqb" => ']',
        "Hat" => '^',
        "lowbar" => '_',
        "grave" => '`',
        "lcub" => '{',
        "verbar" => '|',
        "rcub" => '}',
        "copy" => '\u{00a9}',
        "reg" => '\u{00ae}',
        "trade" => '\u{2122}',
        "mdash" => '\u{2014}',
        "ndash" => '\u{2013}',
        "hellip" => '\u{2026}',
        "laquo" => '\u{00ab}',
        "raquo" => '\u{00bb}',
        "lsquo" => '\u{2018}',
        "rsquo" => '\u{2019}',
        "ldquo" => '\u{201c}',
        "rdquo" => '\u{201d}',
        "bull" => '\u{2022}',
        "middot" => '\u{00b7}',
        "euro" => '\u{20ac}',
        "pound" => '\u{00a3}',
        "yen" => '\u{00a5}',
        "cent" => '\u{00a2}',
        "deg" => '\u{00b0}',
        "plusmn" => '\u{00b1}',
        "times" => '\u{00d7}',
        "divide" => '\u{00f7}',
        "frac12" => '\u{00bd}',
        "frac14" => '\u{00bc}',
        "frac34" => '\u{00be}',
        "sup1" => '\u{00b9}',
        "sup2" => '\u{00b2}',
        "sup3" => '\u{00b3}',
        "sect" => '\u{00a7}',
        "para" => '\u{00b6}',
        _ => return None,
    })
}

fn decode_html_entities(raw: &str) -> Result<String, String> {
    let mut decoded = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(position) = rest.find('&') {
        decoded.push_str(&rest[..position]);
        let after = &rest[position + 1..];
        if let Some(semicolon) = after.find(';')
            && semicolon > 0
            && semicolon <= 32
        {
            let entity = &after[..semicolon];
            if let Some(number) = entity.strip_prefix('#') {
                let parsed = if let Some(hex) = number
                    .strip_prefix('x')
                    .or_else(|| number.strip_prefix('X'))
                {
                    u32::from_str_radix(hex, 16)
                } else {
                    number.parse::<u32>()
                };
                let Some(ch) = parsed.ok().and_then(char::from_u32) else {
                    return Err(format!("invalid numeric entity '&{entity};'"));
                };
                decoded.push(ch);
                rest = &after[semicolon + 1..];
                continue;
            }
            if entity.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                let Some(ch) = html_named_entity(entity) else {
                    return Err(format!("unknown or external entity '&{entity};'"));
                };
                decoded.push(ch);
                rest = &after[semicolon + 1..];
                continue;
            }
        }
        decoded.push('&');
        rest = after;
    }
    decoded.push_str(rest);
    Ok(decoded)
}

/// Lower-case, strip CSS comments, decode CSS backslash escapes and remove all
/// whitespace/control characters so obfuscated active content cannot hide.
fn normalize_html_css_for_scan(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut unescaped = String::with_capacity(value.len());
    let mut index = 0_usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '/' && index + 1 < chars.len() && chars[index + 1] == '*' {
            let mut skip = index + 2;
            let mut closed = false;
            while skip + 1 < chars.len() {
                if chars[skip] == '*' && chars[skip + 1] == '/' {
                    skip += 2;
                    closed = true;
                    break;
                }
                skip += 1;
            }
            if closed {
                index = skip;
                continue;
            }
        }
        if ch == '\\' && index + 1 < chars.len() {
            let mut next = index + 1;
            let mut hex = String::new();
            while next < chars.len() && hex.len() < 6 && chars[next].is_ascii_hexdigit() {
                hex.push(chars[next]);
                next += 1;
            }
            if !hex.is_empty() {
                if next < chars.len() && chars[next].is_whitespace() {
                    next += 1;
                }
                if let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(decoded) = char::from_u32(code)
                {
                    unescaped.push(decoded);
                }
                index = next;
                continue;
            }
            unescaped.push(chars[index + 1]);
            index += 2;
            continue;
        }
        unescaped.push(ch);
        index += 1;
    }
    unescaped
        .chars()
        .filter(|ch| !ch.is_whitespace() && !ch.is_control())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn compact_url_lower(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_whitespace() && !ch.is_control())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn check_css_safety(css: &str) -> Result<(), String> {
    let compact = normalize_html_css_for_scan(css);
    for (needle, label) in [
        ("javascript:", "a javascript: URI"),
        ("vbscript:", "a vbscript: URI"),
        ("data:", "a data: URI"),
        ("expression(", "a CSS expression()"),
        ("@import", "a CSS @import"),
        ("url(", "a CSS url(...)"),
        ("-moz-binding", "a CSS -moz-binding"),
        ("behavior:", "a CSS behavior"),
    ] {
        if compact.contains(needle) {
            return Err(format!("the HTML carries {label}"));
        }
    }
    Ok(())
}

fn check_href_scheme(value: &str) -> Result<(), String> {
    let compact = compact_url_lower(value);
    if compact.is_empty() || compact.starts_with('#') {
        return Ok(());
    }
    if compact.contains('\\') {
        return Err("the HTML href carries a backslash".to_owned());
    }
    if compact.starts_with("//") {
        return Err("the HTML href carries a protocol-relative external reference".to_owned());
    }
    for scheme in [
        "javascript:",
        "vbscript:",
        "data:",
        "file:",
        "blob:",
        "jar:",
    ] {
        if compact.starts_with(scheme) {
            return Err(format!("the HTML href uses a forbidden {scheme} URI"));
        }
    }
    if let Some(colon) = compact.find(':') {
        let separator = compact.find(['/', '?', '#']).unwrap_or(usize::MAX);
        if colon < separator {
            let scheme = &compact[..colon];
            if !matches!(scheme, "http" | "https" | "mailto" | "tel") {
                return Err(format!("the HTML href uses forbidden scheme {scheme:?}"));
            }
        }
    }
    Ok(())
}

fn check_local_reference(value: &str) -> Result<(), String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        Ok(())
    } else {
        Err(format!(
            "the HTML attribute references {trimmed:?}; only local #fragment references are allowed"
        ))
    }
}

fn validate_html_attribute(tag: &str, attribute: &str, value: &str) -> Result<(), String> {
    let local = html_local_name(attribute);
    if (attribute.starts_with("on") && attribute.len() > 2)
        || (local.starts_with("on") && local.len() > 2)
    {
        return Err(format!(
            "the HTML carries the event handler attribute {attribute:?}"
        ));
    }
    if matches!(attribute, "srcdoc" | "http-equiv") {
        return Err(format!(
            "the HTML carries the forbidden attribute {attribute:?}"
        ));
    }
    if attribute == "xmlns" || attribute.starts_with("xmlns:") {
        return Ok(());
    }
    let compact = normalize_html_css_for_scan(value);
    if compact.contains("javascript:")
        || compact.contains("vbscript:")
        || compact.contains("data:text/html")
        || compact.contains("data:image/svg+xml")
    {
        return Err(format!(
            "the HTML attribute {attribute:?} carries a script or active data URI"
        ));
    }
    if attribute == "style" || local == "style" {
        return check_css_safety(value);
    }
    if attribute == "href" || local == "href" || attribute == "xlink:href" {
        if matches!(tag, "a" | "area") {
            return check_href_scheme(value);
        }
        return check_local_reference(value);
    }
    if local == "srcset" || attribute == "srcset" {
        if value.trim().is_empty() {
            return Ok(());
        }
        return Err("the HTML carries an external srcset reference".to_owned());
    }
    if matches!(
        local,
        "src"
            | "action"
            | "formaction"
            | "poster"
            | "background"
            | "data"
            | "cite"
            | "longdesc"
            | "usemap"
            | "ping"
            | "dynsrc"
            | "lowsrc"
            | "codebase"
            | "manifest"
            | "profile"
    ) || matches!(
        attribute,
        "src"
            | "action"
            | "formaction"
            | "poster"
            | "background"
            | "data"
            | "cite"
            | "longdesc"
            | "usemap"
            | "ping"
            | "dynsrc"
            | "lowsrc"
            | "codebase"
            | "manifest"
            | "profile"
    ) {
        return check_local_reference(value);
    }
    Ok(())
}

fn scan_html_text(text: &str, in_style: bool) -> Result<(), String> {
    if text.is_empty() {
        return Ok(());
    }
    let decoded = decode_html_entities(text)?;
    let compact = normalize_html_css_for_scan(&decoded);
    for needle in [
        "javascript:",
        "vbscript:",
        "data:text/html",
        "data:image/svg+xml",
        "expression(",
    ] {
        if compact.contains(needle) {
            return Err(format!("the HTML text carries {needle:?}"));
        }
    }
    if in_style {
        check_css_safety(&decoded)?;
    }
    Ok(())
}

fn validate_newsletter_html(html: &str) -> Result<(), String> {
    let bytes = html.as_bytes();
    let mut index = 0_usize;
    let mut stack: Vec<String> = Vec::new();

    while index < bytes.len() {
        let Some(relative) = html[index..].find('<') else {
            let in_style = stack.iter().any(|name| name.as_str() == "style");
            scan_html_text(&html[index..], in_style)?;
            break;
        };
        let start = index + relative;
        if start > index {
            let in_style = stack.iter().any(|name| name.as_str() == "style");
            scan_html_text(&html[index..start], in_style)?;
        }
        let rest = &html[start..];
        if let Some(after_open) = rest.strip_prefix("<!--") {
            let Some(end) = after_open.find("-->") else {
                return Err("the HTML contains an unterminated comment".to_owned());
            };
            let body = &after_open[..end];
            let compact = normalize_html_css_for_scan(&decode_html_entities(body)?);
            if body.contains('<')
                || body.contains('>')
                || compact.contains("javascript:")
                || compact.contains("vbscript:")
                || compact.contains("@import")
                || compact.contains("url(")
                || compact.contains("expression(")
            {
                return Err("the HTML comment carries markup or active content".to_owned());
            }
            index = start + 4 + end + 3;
            continue;
        }
        if let Some(after_open) = rest.strip_prefix("<!") {
            let Some(gt) = after_open.find('>') else {
                return Err("the HTML contains an unterminated declaration".to_owned());
            };
            let declaration = after_open[..gt].trim().to_ascii_lowercase();
            if declaration != "doctype html" {
                return Err(format!(
                    "the HTML carries the forbidden declaration <!{}>",
                    declaration
                ));
            }
            index = start + 2 + gt + 1;
            continue;
        }
        if rest.starts_with("<?") {
            return Err("the HTML carries a processing instruction".to_owned());
        }
        if rest.starts_with("</") {
            let mut cursor = start + 2;
            let name_start = cursor;
            while cursor < bytes.len() && is_html_name_char(bytes[cursor]) {
                cursor += 1;
            }
            if cursor == name_start {
                return Err("the HTML contains a malformed closing tag".to_owned());
            }
            let name = html[name_start..cursor].to_ascii_lowercase();
            let local = html_local_name(&name);
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor >= bytes.len() || bytes[cursor] != b'>' {
                return Err(format!("the HTML closing tag </{name}> is malformed"));
            }
            let Some(open) = stack.pop() else {
                return Err(format!(
                    "the HTML closes </{local}> with no matching open element"
                ));
            };
            if open != local {
                return Err(format!(
                    "the HTML closes </{local}> inside <{open}>; markup is unbalanced"
                ));
            }
            index = cursor + 1;
            continue;
        }
        // Opening tag.
        let mut cursor = start + 1;
        if cursor >= bytes.len() || !is_html_name_char(bytes[cursor]) {
            return Err("the HTML contains a malformed '<'".to_owned());
        }
        let name_start = cursor;
        while cursor < bytes.len() && is_html_name_char(bytes[cursor]) {
            cursor += 1;
        }
        let name = html[name_start..cursor].to_ascii_lowercase();
        let local = html_local_name(&name);
        if is_banned_html_tag(local) {
            return Err(format!("the HTML contains a forbidden <{name}> element"));
        }
        if cursor < bytes.len()
            && !(bytes[cursor].is_ascii_whitespace()
                || bytes[cursor] == b'/'
                || bytes[cursor] == b'>')
        {
            return Err(format!("the HTML tag <{name}> has a malformed name"));
        }
        let mut self_closing = false;
        loop {
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                return Err(format!("the HTML tag <{name}> is unterminated"));
            }
            if bytes[cursor] == b'>' {
                cursor += 1;
                break;
            }
            if bytes[cursor] == b'/' {
                if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'>' {
                    self_closing = true;
                    cursor += 2;
                    break;
                }
                cursor += 1;
                continue;
            }
            let attr_start = cursor;
            while cursor < bytes.len() && is_html_name_char(bytes[cursor]) {
                cursor += 1;
            }
            if cursor == attr_start {
                return Err(format!(
                    "the HTML tag <{name}> carries a malformed attribute"
                ));
            }
            let attribute = html[attr_start..cursor].to_ascii_lowercase();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            let mut value = String::new();
            if cursor < bytes.len() && bytes[cursor] == b'=' {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor >= bytes.len() {
                    return Err(format!(
                        "the HTML attribute {attribute:?} on <{name}> is unterminated"
                    ));
                }
                if bytes[cursor] == b'"' || bytes[cursor] == b'\'' {
                    let quote = bytes[cursor];
                    cursor += 1;
                    let value_start = cursor;
                    while cursor < bytes.len() && bytes[cursor] != quote {
                        cursor += 1;
                    }
                    if cursor >= bytes.len() {
                        return Err(format!(
                            "the HTML attribute {attribute:?} on <{name}> is unterminated"
                        ));
                    }
                    value = decode_html_entities(&html[value_start..cursor])?;
                    cursor += 1;
                } else {
                    let value_start = cursor;
                    while cursor < bytes.len()
                        && !bytes[cursor].is_ascii_whitespace()
                        && bytes[cursor] != b'>'
                    {
                        cursor += 1;
                    }
                    value = decode_html_entities(&html[value_start..cursor])?;
                }
            }
            validate_html_attribute(local, &attribute, &value)?;
        }
        if !self_closing && !is_void_html_tag(local) {
            stack.push(local.to_owned());
        }
        index = cursor;
    }
    if !stack.is_empty() {
        return Err(format!(
            "the HTML ends with unclosed element(s): {}",
            stack.join(", ")
        ));
    }
    Ok(())
}

/// Validate and canonicalise `meta.newsletter_issue` for a newsletter document. The schema and
/// tenant are written server-side and the issue must satisfy the closed issue contract.
pub(crate) async fn prepare_newsletter_issue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &mut Value,
) -> Result<(), ActionError> {
    let Some(raw) = meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
        return Ok(());
    };
    let tenant_slug = common::tenant_slug_tx(&mut *conn, tenant).await?;
    let issue = validate_issue(&raw, &tenant_slug)?;
    let canonical = serde_json::to_value(&issue).map_err(|_| ActionError::internal())?;
    if let Value::Object(map) = meta {
        map.insert(NEWSLETTER_ISSUE_KEY.to_owned(), canonical);
    }
    Ok(())
}

/// Server-side recipient-set approval binding target (issue, plan sha and exact recipient set).
pub fn recipient_set_hash(recipients: &[String], audience_rule: Option<&str>) -> String {
    let mut sorted: Vec<String> = recipients.to_vec();
    sorted.sort();
    sorted.dedup();
    common::content_hash(&json!({
        "recipients": sorted,
        "audience_rule": audience_rule,
    }))
}

/// The approval target for `content.newsletter_send`: binds the issue id, plan sha (which binds
/// the issue version) and the exact normalised recipient set (and audience rule, when used).
pub fn newsletter_send_target(
    issue_id: Uuid,
    plan_sha: &str,
    recipients: &[String],
    audience_rule: Option<&str>,
) -> String {
    format!(
        "newsletter_issue/{issue_id}/{plan_sha}/{}",
        recipient_set_hash(recipients, audience_rule)
    )
}

fn newsletter_recipient_idempotency_key(
    issue_id: Uuid,
    issue_version: u64,
    plan_sha: &str,
    record_id: Uuid,
) -> String {
    format!(
        "content.newsletter_send:{issue_id}:{issue_version}:{}:{record_id}",
        &plan_sha[..plan_sha.len().min(16)]
    )
}

// ── content.newsletter_preview ───────────────────────────────────────────────────────────

/// `content.newsletter_preview` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterPreviewIn {
    /// The newsletter issue + spec document, when stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// An inline newsletter issue (mutually exclusive with `document_id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<Value>,
    /// Optional QA runner profile override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner_profile: Option<String>,
}

/// One deterministic preview QA check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PreviewCheckOut {
    /// The check name.
    pub name: String,
    /// Whether the check passed.
    pub ok: bool,
    /// A short detail.
    pub detail: String,
}

/// `content.newsletter_preview` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterPreviewOut {
    /// The issue document id, when stored.
    pub issue_document_id: Option<String>,
    /// The issue version the QA report binds.
    pub issue_version: u64,
    /// The issue plan sha the QA report binds.
    pub issue_plan_sha: String,
    /// The recorded `content.qa_report/1` document id.
    pub qa_report_document_id: String,
    /// The QA report schema marker.
    pub qa_report_schema: String,
    /// The QA runner profile.
    pub profile: String,
    /// The QA status (`pass`).
    pub status: String,
    /// The deterministic checks.
    pub checks: Vec<PreviewCheckOut>,
    /// The rendered plain-text preview.
    pub preview_text: String,
    /// The rendered HTML preview.
    pub preview_html: String,
    /// Whether this call created the QA report document.
    pub created: bool,
}

/// Validate a newsletter issue, render its preview and record a `content.qa_report/1` document.
#[crate::action(
    name = "content.newsletter_preview",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_newsletter_preview(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NewsletterPreviewIn,
) -> Result<NewsletterPreviewOut, ActionError> {
    let action = "content.newsletter_preview";
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let (document, raw_issue, issue_version, issue_doc_id) =
        match (input.document_id, input.issue.as_ref()) {
            (Some(document_id), None) => {
                let document = common::load_active_document_tx(
                    &mut *tx,
                    ctx.tenant,
                    document_id,
                    "document_id",
                    action,
                )
                .await?;
                require_newsletter_spec(&document)?;
                let Some(raw) = document.meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
                    return Err(invalid(
                        "document_id",
                        "not_a_newsletter_issue",
                        "the document carries no meta.newsletter_issue",
                    ));
                };
                (
                    Some(document.clone()),
                    raw,
                    document.version.get(),
                    Some(document.id),
                )
            }
            (None, Some(raw)) => (None, raw.clone(), 1, None),
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "issue",
                    "invalid_value",
                    "provide exactly one of document_id or issue",
                ));
            }
            (None, None) => {
                return Err(invalid(
                    "document_id",
                    "required",
                    "provide a newsletter issue document_id or an inline issue",
                ));
            }
        };
    let issue = validate_issue(&raw_issue, &tenant_slug)?;
    let plan_sha = issue_plan_sha(&issue, issue_version);
    let profile = input
        .runner_profile
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| DEFAULT_QA_PROFILE.to_owned());
    let checks = vec![
        PreviewCheckOut {
            name: "subject".to_owned(),
            ok: !issue.subject.is_empty()
                && issue.subject.len() <= 998
                && !issue.subject.chars().any(char::is_control),
            detail: "subject present, bounded and free of control characters".to_owned(),
        },
        PreviewCheckOut {
            name: "recipient_rule".to_owned(),
            ok: (!issue.recipients.is_empty() || issue.audience_rule.is_some())
                && issue.recipients.iter().all(|address| {
                    normalize_address(address, "newsletter_issue.recipients").is_ok()
                }),
            detail: "recipients or audience rule present and valid".to_owned(),
        },
        PreviewCheckOut {
            name: "plain_text".to_owned(),
            ok: !issue.plain_text.is_empty() && issue.plain_text.len() <= 256 * 1024,
            detail: "plain-text body present and bounded".to_owned(),
        },
        PreviewCheckOut {
            name: "consent_policy".to_owned(),
            ok: !issue.consent_policy.is_empty() && issue.consent_policy.len() <= 1024,
            detail: "consent policy present and bounded".to_owned(),
        },
        PreviewCheckOut {
            name: "html_bounded".to_owned(),
            ok: issue
                .html_body
                .as_ref()
                .map(|html| html.len() <= 512 * 1024 && !html_has_unsafe_construct(html))
                .unwrap_or(true),
            detail: "optional HTML body is bounded and carries no active script or event handler"
                .to_owned(),
        },
    ];
    let status = if checks.iter().all(|check| check.ok) {
        "pass"
    } else {
        "fail"
    };
    if status != "pass" {
        return Err(ActionError::new(
            422,
            "newsletter_preview_failed",
            "the newsletter preview QA checks did not pass",
        ));
    }
    let preview_text = issue.plain_text.clone();
    let preview_html = preview_html(&issue);
    let qa_report = json!({
        "schema": QA_REPORT_SCHEMA,
        "page_plan_sha": plan_sha,
        "source_commit": issue_doc_id.map(|id| format!("issue:{id}@{issue_version}")),
        "profile": {
            "name": profile,
            "runner": QA_RUNNER_PROFILE,
            "render_path": "content.newsletter_preview",
        },
        "viewports": ["newsletter"],
        "checks": checks,
        "status": status,
        "caveats": issue.caveats,
        "issue_document_id": issue_doc_id.map(|id| id.to_string()),
        "issue_version": issue_version,
        "subject": issue.subject,
        "recipients": issue.recipients,
        "audience_rule": issue.audience_rule,
        "consent_policy": issue.consent_policy,
        "artifacts": [],
    });
    let qa_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.newsletter_preview:{}:{}:{issue_version}:{plan_sha}",
            ctx.tenant,
            issue_doc_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "inline".to_owned())
        )
        .as_bytes(),
    );
    let mut created = false;
    let qa_document_id = if let Some(existing) =
        store::document::get_document_tx(&mut *tx, ctx.tenant, qa_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
    {
        if existing.status == "active" {
            existing.id
        } else {
            return Err(ActionError::internal());
        }
    } else {
        let body = format!(
            "# Newsletter QA report\n\nSubject: {}\nIssue version: {issue_version}\nPage plan SHA: `{plan_sha}`\nStatus: {status}\n",
            issue.subject
        );
        let body_sha = crate::spec::sha256_hex(body.as_bytes());
        let actor = common::recorded_actor(ctx.actor_id);
        let mut meta_map = serde_json::Map::new();
        meta_map.insert("content_type".to_owned(), json!("text/markdown"));
        meta_map.insert("size_bytes".to_owned(), json!(body.len() as i64));
        meta_map.insert("sha256".to_owned(), json!(body_sha));
        meta_map.insert("schema".to_owned(), json!(QA_REPORT_SCHEMA));
        meta_map.insert("page_plan_sha".to_owned(), json!(plan_sha));
        meta_map.insert(QA_REPORT_KEY.to_owned(), qa_report);
        let new_document = NewDocument {
            id: qa_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("Newsletter QA report {}", issue.subject),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(body_sha),
            body: Some(body),
            external_ref: None,
            meta: Value::Object(meta_map),
            publishable: false,
            category: Some("content_qa_report".to_owned()),
            unit: None,
            created_by: actor,
            updated_by: actor,
        };
        let record = store::document::create_document_tx(&mut *tx, ctx.tenant, &new_document)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
        common::write_revision_tx(&mut *tx, ctx.tenant, &record, "created", actor).await?;
        common::emit_created_tx(&mut *tx, &ctx, &record, QA_REPORT_SCHEMA).await?;
        created = true;
        record.id
    };
    let issue_document_id = document
        .as_ref()
        .map(|document| document.id.to_string())
        .or_else(|| issue_doc_id.map(|id| id.to_string()));
    Ok(NewsletterPreviewOut {
        issue_document_id,
        issue_version,
        issue_plan_sha: plan_sha,
        qa_report_document_id: qa_document_id.to_string(),
        qa_report_schema: QA_REPORT_SCHEMA.to_owned(),
        profile,
        status: "pass".to_owned(),
        checks,
        preview_text,
        preview_html,
        created,
    })
}

// ── content.newsletter_send ──────────────────────────────────────────────────────────────

/// The approved recipient set for a newsletter send.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovedRecipientSetIn {
    /// The recipients the set names.
    pub recipients: Vec<String>,
    /// Deprecated self-asserted flag; ignored, because the recipient set is approved
    /// server-side by the `content.newsletter_send` gate bound to the exact recipient hash.
    #[serde(default)]
    pub approved: bool,
    /// The audience rule the set was resolved under, when the issue uses one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience_rule: Option<String>,
}

/// `content.newsletter_send` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewsletterSendIn {
    /// The newsletter issue (+ spec) document.
    pub issue_document_id: Uuid,
    /// The passing `content.qa_report/1` document for this exact issue version and plan sha
    /// (required).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qa_report_document_id: Option<Uuid>,
    /// The approved recipient set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_set: Option<ApprovedRecipientSetIn>,
    /// The approved `content.newsletter_send` gate id; omitted finds the current approved gate
    /// for the issue version, and a missing gate refuses the send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// Deprecated caller-asserted flag; ignored. Consent is enforced server-side per recipient
    /// from stored consent records (`lead` / `lead_qualification`); a caller boolean never grants
    /// consent on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_granted: Option<bool>,
    /// Optional sender config id passed to `email.send`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
}

/// One sent recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterSendResult {
    /// The normalised recipient.
    pub recipient: String,
    /// The `email_send` row id the existing `email.send` wrote.
    pub email_send_id: String,
}

/// `content.newsletter_send` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NewsletterSendOut {
    /// The issue document id.
    pub issue_document_id: String,
    /// The issue version sent.
    pub issue_version: u64,
    /// The issue plan sha.
    pub issue_plan_sha: String,
    /// The QA report document id, when one was named and checked.
    pub qa_report_document_id: Option<String>,
    /// The approving gate id.
    pub approval_id: String,
    /// The per-recipient sends through the existing `email.send`.
    pub sends: Vec<NewsletterSendResult>,
    /// How many recipients were sent to.
    pub sent_count: usize,
    /// The transport used (always the existing `email.send`).
    pub transport: String,
}

/// Whether a recipient has a positive server-side consent record in the tenant's stored data.
///
/// The record is a `lead` row or a `lead_qualification` snapshot that names the address and
/// consent. Both are copies from an earlier moment, so the card they belong to must still have
/// this address and consent now (`store::lead_handover::lead_contact_tx`). There is no dedicated
/// newsletter-subscriber table; a recipient with no such record fails closed.
async fn recipient_has_stored_consent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    address: &str,
) -> Result<bool, ActionError> {
    let failed = |error: sqlx::Error| {
        tracing::error!(%error, "content.newsletter_send: check stored consent");
        ActionError::internal()
    };
    let cards: Vec<Uuid> = sqlx::query_scalar(
        "SELECT card_id FROM lead
          WHERE tenant_id = $1
            AND email IS NOT NULL
            AND lower(btrim(email)) = $2
            AND consent_to_contact
            AND consent_recorded_at IS NOT NULL
         UNION
         SELECT card_id FROM lead_qualification
          WHERE tenant_id = $1 AND address = $2 AND consent_to_contact",
    )
    .bind(tenant.as_uuid())
    .bind(address)
    .fetch_all(&mut *conn)
    .await
    .map_err(failed)?;
    for card in cards {
        let contact = store::lead_handover::lead_contact_tx(&mut *conn, tenant, card)
            .await
            .map_err(failed)?;
        if contact.is_some_and(|contact| {
            contact.consent
                && contact
                    .address
                    .is_some_and(|current| current.trim().to_lowercase() == address)
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The oldest stored record with this address. It names the recipient in ids that are kept for a
/// long time, where neither the address nor a plain hash of it may stand. A withdrawn consent or
/// a newer record does not change it, so a repeated send finds the messages that already went out.
async fn recipient_record_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    address: &str,
) -> Result<Uuid, ActionError> {
    sqlx::query_scalar(
        "SELECT id FROM (
             SELECT id, created_at FROM lead
              WHERE tenant_id = $1 AND lower(btrim(email)) = $2
             UNION ALL
             SELECT id, created_at FROM lead_qualification
              WHERE tenant_id = $1 AND address = $2
         ) AS record
         ORDER BY created_at, id
         LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(address)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "content.newsletter_send: read the recipient's record");
        ActionError::internal()
    })
}

async fn require_newsletter_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    issue: &DocumentRecord,
    target: &str,
    approval_id: Option<Uuid>,
    action: &'static str,
) -> Result<Uuid, ActionError> {
    let state = store::approval::approved_target_state_tx(
        &mut *conn,
        tenant,
        NEWSLETTER_SEND_GATE,
        target,
        issue.updated_at,
    )
    .await
    .map_err(|error| {
        crate::control::approval_error(store::ApprovalStoreError::Database(error), action)
    })?;
    let Some(state) = state else {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "newsletter issue {} has no current approved `{NEWSLETTER_SEND_GATE}` gate for `{target}`; request and decide one after the latest version",
                issue.id
            ),
        ));
    };
    if let Some(requested) = approval_id
        && state.id != requested
    {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "approval {requested} is not the current approved gate for newsletter issue {}",
                issue.id
            ),
        ));
    }
    let approvers = common::human_approvers_tx(&mut *conn, tenant, state.id, action).await?;
    if approvers.is_empty() {
        return Err(ActionError::new(
            409,
            "newsletter_not_approved",
            format!(
                "approval {} has no human approving decision; a person must decide the newsletter send gate",
                state.id
            ),
        ));
    }
    let self_approved = approvers.iter().any(|approver| {
        Some(*approver) == issue.created_by
            || Some(*approver) == issue.updated_by
            || state.requested_by == Some(*approver)
    });
    if self_approved {
        return Err(ActionError::new(
            409,
            "self_approved",
            format!(
                "newsletter issue {} was approved by its author or requester; a distinct reviewer must decide the send gate",
                issue.id
            ),
        ));
    }
    Ok(state.id)
}

/// Send one approved newsletter issue through the existing single-recipient `email.send`.
#[crate::action(
    name = "content.newsletter_send",
    version = 1,
    kind = "internal",
    scopes = ["messages:write", "documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "send",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_newsletter_send(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NewsletterSendIn,
) -> Result<NewsletterSendOut, ActionError> {
    let action = "content.newsletter_send";
    let document = common::load_active_document_tx(
        &mut *tx,
        ctx.tenant,
        input.issue_document_id,
        "issue_document_id",
        action,
    )
    .await?;
    require_newsletter_spec(&document)?;
    let Some(raw_issue) = document.meta.get(NEWSLETTER_ISSUE_KEY).cloned() else {
        return Err(invalid(
            "issue_document_id",
            "not_a_newsletter_issue",
            "the document carries no meta.newsletter_issue",
        ));
    };
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let issue = validate_issue(&raw_issue, &tenant_slug)?;
    let issue_version = document.version.get();
    let plan_sha = issue_plan_sha(&issue, issue_version);

    // A passing QA report is required and must bind this exact issue document version and plan.
    let Some(qa_id) = input.qa_report_document_id else {
        return Err(ActionError::new(
            422,
            "qa_report_required",
            "content.newsletter_send requires a passing content.qa_report/1 document bound to this issue version",
        ));
    };
    let qa_document = common::load_active_document_tx(
        &mut *tx,
        ctx.tenant,
        qa_id,
        "qa_report_document_id",
        action,
    )
    .await?;
    let qa = qa_document
        .meta
        .get(QA_REPORT_KEY)
        .cloned()
        .ok_or_else(|| {
            ActionError::new(
                422,
                "qa_report_not_passing",
                "the named QA report document carries no meta.qa_report",
            )
        })?;
    let schema = qa.get("schema").and_then(Value::as_str).unwrap_or_default();
    let status = qa.get("status").and_then(Value::as_str).unwrap_or_default();
    let qa_sha = qa
        .get("page_plan_sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let qa_issue_doc = qa
        .get("issue_document_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let qa_issue_version = qa.get("issue_version").and_then(Value::as_u64);
    let qa_checks_ok = qa
        .get("checks")
        .and_then(Value::as_array)
        .filter(|checks| !checks.is_empty())
        .is_some_and(|checks| {
            checks.iter().all(|check| {
                check.get("ok").and_then(Value::as_bool) == Some(true)
                    || check
                        .get("status")
                        .and_then(Value::as_str)
                        .map(|status| {
                            status.eq_ignore_ascii_case("pass") || status.eq_ignore_ascii_case("ok")
                        })
                        .unwrap_or(false)
            })
        });
    if schema != QA_REPORT_SCHEMA
        || status != "pass"
        || qa_sha != plan_sha
        || qa_issue_doc != document.id.to_string()
        || qa_issue_version != Some(issue_version)
        || !qa_checks_ok
    {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!(
                "the QA report must be a passing {QA_REPORT_SCHEMA} bound to issue {} version {issue_version} and plan sha {plan_sha}, with every recorded check passing",
                document.id
            ),
        ));
    }

    // Consent policy: the issue must name one. The caller-supplied `consent_granted` boolean is
    // deprecated and ignored; server-side per-recipient consent is enforced below.
    if issue.consent_policy.trim().is_empty() {
        return Err(invalid(
            "consent_policy",
            "required",
            "the newsletter issue names no consent policy",
        ));
    }

    // Recipient set: normalised and bound to the issue's declared recipients or audience rule.
    // The `recipient_set.approved` flag is never trusted; the approval gate below is the
    // server-side approval and is bound to the exact recipient set hash.
    let Some(set) = input.recipient_set.as_ref() else {
        return Err(ActionError::new(
            422,
            "recipient_set_required",
            "content.newsletter_send requires an approved recipient set",
        ));
    };
    let mut recipients: Vec<String> = Vec::new();
    for (index, raw) in set.recipients.iter().enumerate() {
        let address = normalize_address(raw, &format!("recipient_set.recipients[{index}]"))?;
        if !recipients.contains(&address) {
            recipients.push(address);
        }
    }
    if recipients.is_empty() {
        return Err(invalid(
            "recipient_set.recipients",
            "required",
            "the approved recipient set is empty",
        ));
    }
    let set_rule = set
        .audience_rule
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(issue_rule) = issue.audience_rule.as_deref() {
        if set_rule != Some(issue_rule) {
            return Err(ActionError::new(
                422,
                "recipient_set_mismatch",
                "the recipient set's audience rule does not match the issue's audience rule",
            ));
        }
    } else if set_rule.is_some() {
        return Err(ActionError::new(
            422,
            "recipient_set_mismatch",
            "the recipient set names an audience rule the issue does not declare",
        ));
    }
    if !issue.recipients.is_empty() {
        let mut declared = issue.recipients.clone();
        declared.sort();
        let mut requested = recipients.clone();
        requested.sort();
        if declared != requested {
            return Err(ActionError::new(
                422,
                "recipient_set_mismatch",
                "the approved recipient set does not match the issue's declared recipients",
            ));
        }
    } else if issue.audience_rule.is_none() {
        return Err(ActionError::new(
            422,
            "recipient_set_mismatch",
            "the issue declares neither recipients nor an audience rule",
        ));
    }

    // Server-side per-recipient consent: every recipient needs a positive stored consent record.
    // A caller-supplied `consent_granted: true` never satisfies this check; missing consent fails
    // closed before the approval lookup, suppression check or any send.
    let mut unconsented: Vec<&str> = Vec::new();
    for recipient in &recipients {
        if !recipient_has_stored_consent_tx(&mut *tx, ctx.tenant, recipient).await? {
            unconsented.push(recipient.as_str());
        }
    }
    if !unconsented.is_empty() {
        return Err(ActionError::new(
            422,
            "consent_required",
            format!(
                "no stored server-side consent record grants contact for recipient(s): {}; a caller-supplied consent_granted flag does not permit this newsletter send",
                unconsented.join(", ")
            ),
        ));
    }

    // Current distinct human approval bound to this issue version, plan sha and recipient set.
    let target = newsletter_send_target(
        document.id,
        &plan_sha,
        &recipients,
        issue.audience_rule.as_deref(),
    );
    let approval_id = require_newsletter_approval_tx(
        &mut *tx,
        ctx.tenant,
        &document,
        &target,
        input.approval_id,
        action,
    )
    .await?;

    // Server-side suppression pre-check: any suppressed recipient refuses the whole send with
    // zero network calls and zero send rows.
    // (`email_suppression`, and the people erased on request, #4773.)
    for (index, address) in recipients.iter().enumerate() {
        let suppressed = store::suppression::reason_tx(&mut *tx, ctx.tenant, address)
            .await
            .map_err(|error| crate::board::store_error(error, action))?;
        if let Some(reason) = suppressed {
            return Err(ActionError::new(
                422,
                "recipient_suppressed",
                format!(
                    "recipient {} of the set may not be contacted ({reason}); message not sent",
                    index + 1
                ),
            ));
        }
    }

    // Compose the existing single-recipient `email.send` once per recipient. Each recipient gets
    // a deterministic idempotency key (a retry after a partial failure replays settled sends
    // instead of duplicating them) and its own durable outbox row written in a separate short
    // transaction, so partial progress is recorded even if a later recipient fails.
    let pool = ctx.pool.as_ref().ok_or_else(ActionError::internal)?.clone();
    let mut sends: Vec<NewsletterSendResult> = Vec::with_capacity(recipients.len());
    for recipient in &recipients {
        // The record stands for the address in everything that outlives the person's data: the
        // audit trail keeps request ids for good.
        let record_id = recipient_record_id_tx(&mut *tx, ctx.tenant, recipient).await?;
        let idempotency_key =
            newsletter_recipient_idempotency_key(document.id, issue_version, &plan_sha, record_id);
        let mut email_input = json!({
            "to": recipient,
            "subject": issue.subject,
            "body": issue.plain_text,
            "html_body": issue.html_body,
            "metadata": {
                "newsletter_issue_document_id": document.id.to_string(),
                "newsletter_issue_version": issue_version,
                "issue_plan_sha": plan_sha,
            },
        });
        if let Some(sender_id) = input.sender_id {
            email_input["sender_id"] = json!(sender_id);
        }
        let request = InvokeRequest {
            action: EMAIL_SEND_ACTION.to_owned(),
            input: email_input,
            precondition: None,
            idempotency_key: Some(idempotency_key.clone()),
            approval_id: None,
            actor_id: ctx.actor_id,
            actor_kind: ctx.actor_kind.clone(),
            role: ctx.role,
            policy: ctx.policy.clone(),
            authority: Authority::Internal,
            request_id: Some(format!(
                "content.newsletter_send:{}:{record_id}",
                document.id
            )),
            trace_id: None,
            depth: ctx.depth.saturating_add(1),
            app_key: ctx.app_key.clone(),
            usage: None,
            credential_alias: None,
        };
        let outcome =
            crate::invoke::invoke(&pool, crate::registry::registry(), ctx.tenant, request)
                .await
                .inspect_err(|error| {
                    tracing::warn!(
                        action,
                        %record_id,
                        status = error.status,
                        code = error.code,
                        "content.newsletter_send: email.send refused"
                    );
                })?;
        let email_send_id = outcome
            .body
            .get("output")
            .and_then(|output| output.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(ActionError::internal)?;
        // Durable per-recipient bookkeeping outside the handler's parent transaction: a later
        // recipient's failure cannot roll back the record of an already-sent message.
        let mut side = store::begin_scoped(&pool, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "begin the per-recipient send ledger transaction");
                ActionError::internal()
            })?;
        common::append_event_tx(
            &mut side,
            ctx.tenant,
            "newsletter.recipient_sent",
            "newsletter",
            document.id,
            json!({
                "issue_document_id": document.id,
                "issue_version": issue_version,
                "issue_plan_sha": plan_sha,
                "approval_id": approval_id,
                "recipient_record_id": record_id,
                "email_send_id": email_send_id,
                "idempotency_key": idempotency_key,
                "transport": EMAIL_SEND_ACTION,
            }),
        )
        .await?;
        side.commit().await.map_err(|error| {
            tracing::error!(%error, action, "commit the per-recipient send ledger row");
            ActionError::internal()
        })?;
        sends.push(NewsletterSendResult {
            recipient: recipient.clone(),
            email_send_id,
        });
    }
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "newsletter.sent",
        "newsletter",
        document.id,
        json!({
            "issue_document_id": document.id,
            "issue_version": issue_version,
            "issue_plan_sha": plan_sha,
            "approval_id": approval_id,
            "recipient_count": recipients.len(),
            "email_send_ids": sends.iter().map(|send| &send.email_send_id).collect::<Vec<_>>(),
            "transport": EMAIL_SEND_ACTION,
        }),
    )
    .await?;
    Ok(NewsletterSendOut {
        issue_document_id: document.id.to_string(),
        issue_version,
        issue_plan_sha: plan_sha,
        qa_report_document_id: input.qa_report_document_id.map(|id| id.to_string()),
        approval_id: approval_id.to_string(),
        sent_count: sends.len(),
        sends,
        transport: EMAIL_SEND_ACTION.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benign_newsletter_html_passes() {
        for html in [
            "<p>Hello <strong>world</strong>.</p>",
            "<a href=\"https://example.com/path?q=1&amp;r=2\">link</a>",
            "<a href=\"mailto:team@example.com\">mail</a>",
            "<ul><li>One</li><li>Two</li></ul>",
            "<br><hr>",
            "<p style=\"color: red; font-weight: bold;\">Hi</p>",
            "<style>p { color: #333; }</style>",
            "<p>Tom &amp; Jerry &mdash; Dec 2026</p>",
            "<!DOCTYPE html><html><body><p>x</p></body></html>",
            "<p>Hello &lt;script&gt; is just text here</p>",
            "Plain text without tags",
        ] {
            assert!(
                !html_has_unsafe_construct(html),
                "benign HTML must pass: {html}"
            );
        }
    }

    #[test]
    fn html_bypasses_are_refused() {
        for html in [
            "<p onclick = \"alert(1)\">hi</p>",
            "<img onerror = \"alert(1)\">",
            "<img src=x onerror = alert(1)>",
            "<svg/onmouseover=alert(1)>",
            "<s:script>alert(1)</s:script>",
            "<script>alert(1)</script>",
            "<iframe src=\"https://evil.example\"></iframe>",
            "<object data=\"https://evil.example\"></object>",
            "<embed src=\"https://evil.example\">",
            "<meta http-equiv=\"refresh\" content=\"0;url=https://evil.example\">",
            "<link rel=\"stylesheet\" href=\"https://evil.example/x.css\">",
            "<form action=\"https://evil.example\"><input></form>",
            "<math><mi>x</mi></math>",
            "<style>@import url(https://evil.example/x.css);</style>",
            "<style>@im\\70 ort url(https://evil.example/x.css);</style>",
            "<p style=\"background: url(https://evil.example/x.png)\">hi</p>",
            "<p style=\"width: expr/**/ession(alert(1))\">hi</p>",
            "<a href=\"&#106;avascript:alert(1)\">x</a>",
            "<a href=\"java&#x73;cript:alert(1)\">x</a>",
            "<a href=\"javascript&colon;alert(1)\">x</a>",
            "<a href=\"data:text/html;base64,PHNjcmlwdD4=\">x</a>",
            "<a href=\"vbscript:msgbox(1)\">x</a>",
            "<img src=\"https://evil.example/x.png\">",
            "<p>java&Tab;script:alert(1)</p>",
            "<p>&#x6a;avascript:alert(1)</p>",
            "<!--[if mso]><script>alert(1)</script><![endif]--><p>hi</p>",
            "<p><strong>unbalanced</p>",
            "<p>unterminated",
            "<p title=\"unterminated>hi</p>",
        ] {
            assert!(
                html_has_unsafe_construct(html),
                "unsafe HTML must be refused: {html}"
            );
        }
    }
}
