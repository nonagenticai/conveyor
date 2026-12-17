#![forbid(unsafe_code)]
//! `analyse.design_tokens` — the pure half of the CSS design-token extraction (#2743).
//!
//! No clock, no network, no storage: the action in `conveyor-actions` loads the stored CSS
//! documents and reads an optional entry URL's same-origin linked stylesheets through the
//! webscraper, then hands the content and provenance here. This module parses the stylesheet
//! subset, resolves `var()` chains and `light-dark(light, dark)` pairs, classifies colour,
//! font-family, radius and spacing tokens with provenance, lists unresolved or cyclic
//! expressions rather than guessing, and maps the recognised semantic custom properties onto
//! the deck theme profile shape (`crates/deck/src/theme.rs`).
//!
//! Everything here is deterministic: collections that reach a document are ordered maps or
//! vectors in source/declaration order, so the same stylesheets produce the same profile and
//! the same serialised `design-theme` document bytes.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;

/// The required theme profile roles, as field paths, in the order gaps are reported.
pub const REQUIRED_ROLES: [&str; 9] = [
    "palette.background",
    "palette.surface",
    "palette.border",
    "palette.text",
    "palette.muted",
    "palette.accent",
    "palette.accent_strong",
    "palette.accent_soft",
    "font_family",
];

/// The theme profile shape the deck actions consume (`conveyor_deck::theme::Theme`).
///
/// Kept as a local copy because the analysis crate is pure and has no dependency on the deck
/// crate; the JSON shape is the contract (field names, optional-role omission, `#RRGGBB`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeProfile {
    /// The display name, when the caller supplied one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The colour roles.
    #[serde(default)]
    pub palette: PaletteProfile,
    /// The primary font family.
    #[serde(default)]
    pub font_family: String,
    /// The corner radius in pixels.
    #[serde(default)]
    pub radius: u32,
}

/// The theme profile's palette roles: eight required and four optional colours.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaletteProfile {
    /// The slide background.
    #[serde(default)]
    pub background: String,
    /// The card/surface fill.
    #[serde(default)]
    pub surface: String,
    /// The card/outline border.
    #[serde(default)]
    pub border: String,
    /// Primary text.
    #[serde(default)]
    pub text: String,
    /// Secondary text.
    #[serde(default)]
    pub muted: String,
    /// The primary accent.
    #[serde(default)]
    pub accent: String,
    /// The stronger accent.
    #[serde(default)]
    pub accent_strong: String,
    /// The soft accent wash.
    #[serde(default)]
    pub accent_soft: String,
    /// The brand colour (optional; the deck writer falls back to `accent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    /// The success colour (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<String>,
    /// The danger colour (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub danger: Option<String>,
    /// The warning colour (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// One stylesheet input: stored document bytes or fetched URL content, with its provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssSource {
    /// `document` or `url`.
    pub source_kind: String,
    /// The stored document id, when the source is a document.
    pub document_id: Option<String>,
    /// The URL, when the source was fetched over HTTP.
    pub url: Option<String>,
    /// The lowercase sha256 hex of the source bytes.
    pub content_hash: String,
    /// The CSS text.
    pub content: String,
}

impl CssSource {
    /// A stored CSS document with its id and content hash.
    pub fn document(
        id: impl Into<String>,
        hash: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            source_kind: "document".to_owned(),
            document_id: Some(id.into()),
            url: None,
            content_hash: hash.into(),
            content: content.into(),
        }
    }

    /// A stylesheet fetched from a URL with its content hash.
    pub fn url(
        url: impl Into<String>,
        hash: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            source_kind: "url".to_owned(),
            document_id: None,
            url: Some(url.into()),
            content_hash: hash.into(),
            content: content.into(),
        }
    }
}

/// One extracted token with its provenance and resolved light/dark values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DesignToken {
    /// The declaration property name (`--accent`, `font-family`, ...).
    pub property: String,
    /// The selector the declaration appeared under.
    pub selector: String,
    /// The declaration's raw value as authored.
    pub raw_value: String,
    /// `color | font_family | radius | spacing | other`.
    pub kind: String,
    /// The value resolved for the light scheme.
    pub resolved_light: String,
    /// The value resolved for the dark scheme.
    pub resolved_dark: String,
    /// `document` or `url`.
    pub source_kind: String,
    /// The source document id, or the URL the stylesheet came from.
    pub source: String,
    /// The stored document id, when the source is a document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// The stylesheet URL, when the source is a URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The lowercase sha256 hex of the source bytes.
    pub content_hash: String,
}

/// One expression that could not be resolved statically.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnresolvedExpression {
    /// The declaration property name.
    pub property: String,
    /// The selector the declaration appeared under.
    pub selector: String,
    /// The declaration's raw value.
    pub raw_value: String,
    /// `undefined_custom_property | cyclic_var | unsupported_expression`.
    pub reason: String,
    /// The source document id or URL.
    pub source: String,
    /// The lowercase sha256 hex of the source bytes.
    pub content_hash: String,
}

/// The provenance of one stylesheet the analysis read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceProvenance {
    /// `document` or `url`.
    pub kind: String,
    /// The stored document id, when the source is a document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// The URL, when the source was fetched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The lowercase sha256 hex of the source bytes.
    pub content_hash: String,
}

/// One mapped role's resolved light and dark string values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RoleValue {
    /// The light-scheme value.
    pub light: String,
    /// The dark-scheme value.
    pub dark: String,
}

/// The provenance carried beside the stored theme profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ThemeProvenance {
    /// The entry URL whose linked stylesheets were read, when one was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_url: Option<String>,
    /// Every stylesheet source that contributed, in read order.
    pub sources: Vec<SourceProvenance>,
    /// Mapped roles with their resolved light and dark values.
    pub roles: BTreeMap<String, RoleValue>,
    /// Required roles that were not found, as theme field paths.
    pub gaps: Vec<String>,
    /// Every resolved token in source/declaration order.
    pub tokens: Vec<DesignToken>,
    /// Every unresolved or cyclic expression.
    pub unresolved: Vec<UnresolvedExpression>,
}

/// The deterministic `design-theme` JSON document stored as an `application/json` document.
///
/// `profile` is the exact `conveyor_deck::theme::Theme` shape; `provenance` carries the source
/// content hashes, tokens, unresolved expressions, mapped roles and gaps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DesignThemeDocument {
    /// The theme profile consumed by the deck actions.
    pub profile: ThemeProfile,
    /// The extraction provenance.
    pub provenance: ThemeProvenance,
}

/// The result of analysing a set of stylesheets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignTokensAnalysis {
    /// Resolved tokens with provenance.
    pub tokens: Vec<DesignToken>,
    /// Unresolved or cyclic expressions.
    pub unresolved: Vec<UnresolvedExpression>,
    /// Mapped role values.
    pub roles: BTreeMap<String, RoleValue>,
    /// The theme profile (required roles left empty when absent).
    pub profile: ThemeProfile,
    /// Missing required role field paths.
    pub gaps: Vec<String>,
    /// The stylesheet sources read.
    pub sources: Vec<SourceProvenance>,
}

/// Analyse the supplied stylesheet sources into tokens, unresolved expressions and a profile.
pub fn analyse(sources: &[CssSource], profile_name: Option<&str>) -> DesignTokensAnalysis {
    let mut declarations: Vec<Declaration> = Vec::new();
    for (source_index, source) in sources.iter().enumerate() {
        for raw in parse_css(&source.content) {
            declarations.push(Declaration {
                selector: raw.selector,
                property: raw.property,
                raw_value: raw.raw_value,
                source_index,
            });
        }
    }

    let mut lookup: BTreeMap<String, usize> = BTreeMap::new();
    for (index, declaration) in declarations.iter().enumerate() {
        lookup.insert(declaration.property.clone(), index);
    }

    let mut tokens: Vec<DesignToken> = Vec::new();
    let mut unresolved: Vec<UnresolvedExpression> = Vec::new();
    for (index, declaration) in declarations.iter().enumerate() {
        let source = &sources[declaration.source_index];
        let label = source_label(source);
        let mut stack: Vec<String> = Vec::new();
        match resolve_decl(index, &declarations, &lookup, &mut stack) {
            Ok((light, dark)) => {
                let kind = classify(&declaration.property, &light, &dark);
                let (resolved_light, resolved_dark) = if kind == "color" {
                    (
                        normalise_colour(&light).unwrap_or_else(|| light.clone()),
                        normalise_colour(&dark).unwrap_or_else(|| dark.clone()),
                    )
                } else {
                    (light, dark)
                };
                tokens.push(DesignToken {
                    property: declaration.property.clone(),
                    selector: declaration.selector.clone(),
                    raw_value: declaration.raw_value.clone(),
                    kind: kind.to_owned(),
                    resolved_light,
                    resolved_dark,
                    source_kind: source.source_kind.clone(),
                    source: label,
                    document_id: source.document_id.clone(),
                    url: source.url.clone(),
                    content_hash: source.content_hash.clone(),
                });
            }
            Err(error) => unresolved.push(UnresolvedExpression {
                property: declaration.property.clone(),
                selector: declaration.selector.clone(),
                raw_value: declaration.raw_value.clone(),
                reason: error.as_str().to_owned(),
                source: label,
                content_hash: source.content_hash.clone(),
            }),
        }
    }

    let mut roles: BTreeMap<String, RoleValue> = BTreeMap::new();
    let mut palette = PaletteProfile::default();
    let mut font_family = String::new();
    let mut radius: Option<u32> = None;

    for token in &tokens {
        let Some(role) = semantic_role(&token.property) else {
            continue;
        };
        match role {
            "font_family" => {
                if roles.contains_key("font_family") {
                    continue;
                }
                let primary = primary_font_family(&token.resolved_light);
                if primary.is_empty() {
                    continue;
                }
                roles.insert(
                    "font_family".to_owned(),
                    RoleValue {
                        light: primary.clone(),
                        dark: primary.clone(),
                    },
                );
                font_family = primary;
            }
            "radius" => {
                if roles.contains_key("radius") {
                    continue;
                }
                if let Some(value) = parse_radius(&token.resolved_light) {
                    roles.insert(
                        "radius".to_owned(),
                        RoleValue {
                            light: value.to_string(),
                            dark: value.to_string(),
                        },
                    );
                    radius = Some(value);
                }
            }
            colour_role => {
                if roles.contains_key(colour_role) {
                    continue;
                }
                let Some(light) = normalise_colour(&token.resolved_light) else {
                    continue;
                };
                let dark = normalise_colour(&token.resolved_dark).unwrap_or_else(|| light.clone());
                roles.insert(
                    colour_role.to_owned(),
                    RoleValue {
                        light: light.clone(),
                        dark,
                    },
                );
                set_palette_role(&mut palette, colour_role, light);
            }
        }
    }

    let mut gaps: Vec<String> = Vec::new();
    for (field, value) in [
        ("palette.background", palette.background.as_str()),
        ("palette.surface", palette.surface.as_str()),
        ("palette.border", palette.border.as_str()),
        ("palette.text", palette.text.as_str()),
        ("palette.muted", palette.muted.as_str()),
        ("palette.accent", palette.accent.as_str()),
        ("palette.accent_strong", palette.accent_strong.as_str()),
        ("palette.accent_soft", palette.accent_soft.as_str()),
    ] {
        if value.is_empty() {
            gaps.push(field.to_owned());
        }
    }
    if font_family.is_empty() {
        gaps.push("font_family".to_owned());
    }

    let name = profile_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    let profile = ThemeProfile {
        name,
        palette,
        font_family,
        radius: radius.unwrap_or(0),
    };
    let sources_out = sources
        .iter()
        .map(|source| SourceProvenance {
            kind: source.source_kind.clone(),
            document_id: source.document_id.clone(),
            url: source.url.clone(),
            content_hash: source.content_hash.clone(),
        })
        .collect();

    DesignTokensAnalysis {
        tokens,
        unresolved,
        roles,
        profile,
        gaps,
        sources: sources_out,
    }
}

/// Build the deterministic `design-theme` document wrapper for an analysis.
pub fn design_theme_document(
    analysis: &DesignTokensAnalysis,
    entry_url: Option<&str>,
) -> DesignThemeDocument {
    DesignThemeDocument {
        profile: analysis.profile.clone(),
        provenance: ThemeProvenance {
            entry_url: entry_url.map(str::to_owned),
            sources: analysis.sources.clone(),
            roles: analysis.roles.clone(),
            gaps: analysis.gaps.clone(),
            tokens: analysis.tokens.clone(),
            unresolved: analysis.unresolved.clone(),
        },
    }
}

// ── HTML stylesheet discovery ───────────────────────────────────────────────────────────────

/// The same-origin linked stylesheet URLs of an HTML entry page, in document order.
///
/// Relative hrefs resolve against `base_url`; cross-origin, non-HTTP(S) and duplicate links are
/// dropped. The caller fetches only the returned URLs.
pub fn linked_stylesheets(html: &str, base_url: &str) -> Vec<String> {
    let Ok(base) = Url::parse(base_url) else {
        return Vec::new();
    };
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut search = 0usize;
    while let Some(relative) = lower[search..].find("<link") {
        let start = search + relative;
        let after = start + 5;
        let boundary = lower[after..].chars().next();
        if !matches!(boundary, Some(ch) if ch.is_ascii_whitespace() || ch == '>' || ch == '/') {
            search = after;
            continue;
        }
        let Some(tag_close) = lower[after..].find('>') else {
            break;
        };
        let tag_end = after + tag_close;
        let attributes = parse_attributes(&html[after..tag_end]);
        search = tag_end + 1;
        let mut rel: Option<&str> = None;
        let mut href: Option<&str> = None;
        for (name, value) in &attributes {
            match name.as_str() {
                "rel" => rel = Some(value.as_str()),
                "href" => href = Some(value.as_str()),
                _ => {}
            }
        }
        let Some(rel) = rel else {
            continue;
        };
        if !rel
            .split_whitespace()
            .any(|token| token.eq_ignore_ascii_case("stylesheet"))
        {
            continue;
        }
        let Some(href) = href else {
            continue;
        };
        let href = href.trim();
        if href.is_empty() {
            continue;
        }
        let Ok(resolved) = base.join(href) else {
            continue;
        };
        if !matches!(resolved.scheme(), "http" | "https") {
            continue;
        }
        if !same_origin(&base, &resolved) {
            continue;
        }
        let value = resolved.to_string();
        if seen.insert(value.clone()) {
            out.push(value);
        }
    }
    out
}

/// Whether two URLs share scheme, host and effective port.
pub fn same_origin(a: &Url, b: &Url) -> bool {
    a.scheme() == b.scheme()
        && a.host_str() == b.host_str()
        && a.port_or_known_default() == b.port_or_known_default()
}

/// The inline `<style>` block contents of an HTML page, in document order.
pub fn style_blocks(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut blocks = Vec::new();
    let mut search = 0usize;
    while let Some(relative) = lower[search..].find("<style") {
        let start = search + relative;
        let after = start + 6;
        let boundary = lower[after..].chars().next();
        if !matches!(boundary, Some(ch) if ch.is_ascii_whitespace() || ch == '>' || ch == '/') {
            search = after;
            continue;
        }
        let Some(tag_close) = lower[after..].find('>') else {
            break;
        };
        let content_start = after + tag_close + 1;
        let end = lower[content_start..]
            .find("</style")
            .map(|relative| content_start + relative)
            .unwrap_or(html.len());
        blocks.push(html[content_start..end].to_owned());
        search = if end < html.len() {
            end + "</style".len()
        } else {
            html.len()
        };
    }
    blocks
}

/// Whether the bytes look like a CSS stylesheet (braces plus a declaration colon).
pub fn looks_like_css(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.contains('{') || !trimmed.contains('}') {
        return false;
    }
    let stripped = strip_comments(trimmed);
    let Some(open) = stripped.find('{') else {
        return false;
    };
    let Some(close) = stripped[open + 1..].find('}') else {
        return false;
    };
    let block = &stripped[open + 1..open + 1 + close];
    let block = block.trim_start();
    if block.starts_with('"') || block.starts_with('{') {
        return false;
    }
    block.contains(':')
}

/// Whether the bytes look like an HTML entry page.
pub fn looks_like_html(text: &str) -> bool {
    let lower = text.trim_start().to_ascii_lowercase();
    lower.starts_with("<!doctype html")
        || lower.starts_with("<html")
        || (lower.contains("<head") && lower.contains("</head>"))
        || lower.contains("<link")
        || lower.contains("<style")
}

fn parse_attributes(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    let n = raw.len();
    while i < n {
        while i < n && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/' || bytes[i] == b'>') {
            i += 1;
        }
        if i >= n {
            break;
        }
        let name_start = i;
        while i < n {
            let byte = bytes[i];
            if byte.is_ascii_whitespace() || byte == b'=' || byte == b'/' || byte == b'>' {
                break;
            }
            i += 1;
        }
        let name = raw[name_start..i].to_ascii_lowercase();
        if name.is_empty() {
            i += 1;
            continue;
        }
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < n && bytes[i] == b'=' {
            i += 1;
            while i < n && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < n && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let value_start = i;
                while i < n && bytes[i] != quote {
                    i += 1;
                }
                value = raw[value_start..i].to_owned();
                if i < n {
                    i += 1;
                }
            } else {
                let value_start = i;
                while i < n && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                value = raw[value_start..i].trim_end_matches('/').to_owned();
            }
        }
        attrs.push((name, value));
    }
    attrs
}

// ── CSS parsing ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
struct RawDeclaration {
    selector: String,
    property: String,
    raw_value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Declaration {
    selector: String,
    property: String,
    raw_value: String,
    source_index: usize,
}

fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut chars = css.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(inner) = chars.next() {
                if inner == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_css(css: &str) -> Vec<RawDeclaration> {
    let stripped = strip_comments(css);
    let mut out = Vec::new();
    parse_rules(&stripped, &mut out);
    out
}

fn parse_rules(css: &str, out: &mut Vec<RawDeclaration>) {
    let bytes = css.as_bytes();
    let n = css.len();
    let mut i = 0usize;
    while i < n {
        while i < n {
            let byte = bytes[i];
            if byte.is_ascii_whitespace() || byte == b';' || byte == b'}' {
                i += 1;
            } else {
                break;
            }
        }
        if i >= n {
            break;
        }
        let prelude_start = i;
        let mut quote: Option<u8> = None;
        let mut statement_end = false;
        while i < n {
            let byte = bytes[i];
            if let Some(active) = quote {
                if byte == b'\\' {
                    i += 2;
                    continue;
                }
                if byte == active {
                    quote = None;
                }
                i += 1;
                continue;
            }
            match byte {
                b'"' | b'\'' => {
                    quote = Some(byte);
                    i += 1;
                }
                b';' => {
                    i += 1;
                    statement_end = true;
                    break;
                }
                b'{' => break,
                _ => i += 1,
            }
        }
        if statement_end {
            continue;
        }
        if i >= n {
            break;
        }
        let prelude = css[prelude_start..i].trim().to_owned();
        let body_start = i + 1;
        let mut depth = 1i32;
        let mut j = body_start;
        let mut inner_quote: Option<u8> = None;
        while j < n {
            let byte = bytes[j];
            if let Some(active) = inner_quote {
                if byte == b'\\' {
                    j += 2;
                    continue;
                }
                if byte == active {
                    inner_quote = None;
                }
                j += 1;
                continue;
            }
            match byte {
                b'"' | b'\'' => inner_quote = Some(byte),
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        let body_end = j.min(n);
        let body = &css[body_start..body_end];
        if prelude.starts_with('@') {
            parse_rules(body, out);
        } else if !prelude.is_empty() {
            parse_declarations(body, &prelude, out);
        }
        i = if body_end < n { body_end + 1 } else { n };
    }
}

fn parse_declarations(body: &str, selector: &str, out: &mut Vec<RawDeclaration>) {
    for segment in split_top_level(body, ';') {
        let Some(colon) = find_top_level_colon(&segment) else {
            continue;
        };
        let property = segment[..colon].trim();
        if property.is_empty() {
            continue;
        }
        let lower = property.to_ascii_lowercase();
        let keep =
            property.starts_with("--") || matches!(lower.as_str(), "font-family" | "border-radius");
        if !keep {
            continue;
        }
        let raw_value = segment[colon + 1..].trim();
        if raw_value.is_empty() {
            continue;
        }
        out.push(RawDeclaration {
            selector: selector.trim().to_owned(),
            property: property.to_owned(),
            raw_value: raw_value.to_owned(),
        });
    }
}

fn find_top_level_colon(value: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut chars = value.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if let Some(active) = quote {
            if ch == '\\' {
                chars.next();
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' => depth += 1,
            ')' => depth -= 1,
            ':' if depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

// ── value resolution ───────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResolveError {
    Undefined,
    Cyclic,
    Unsupported,
}

impl ResolveError {
    fn as_str(self) -> &'static str {
        match self {
            ResolveError::Undefined => "undefined_custom_property",
            ResolveError::Cyclic => "cyclic_var",
            ResolveError::Unsupported => "unsupported_expression",
        }
    }
}

fn resolve_decl(
    index: usize,
    declarations: &[Declaration],
    lookup: &BTreeMap<String, usize>,
    stack: &mut Vec<String>,
) -> Result<(String, String), ResolveError> {
    let declaration = &declarations[index];
    let property = declaration.property.clone();
    if stack.iter().any(|active| active == &property) {
        return Err(ResolveError::Cyclic);
    }
    stack.push(property);
    let result = resolve_value(&declaration.raw_value, declarations, lookup, stack);
    stack.pop();
    result
}

fn resolve_value(
    raw: &str,
    declarations: &[Declaration],
    lookup: &BTreeMap<String, usize>,
    stack: &mut Vec<String>,
) -> Result<(String, String), ResolveError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ResolveError::Unsupported);
    }
    if let Some(inner) = whole_function(trimmed, "light-dark(") {
        let mut parts = split_top_level(inner, ',');
        if parts.len() != 2 {
            return Err(ResolveError::Unsupported);
        }
        let dark_part = parts.pop().unwrap_or_default();
        let light_part = parts.pop().unwrap_or_default();
        let (light, _) = resolve_value(&light_part, declarations, lookup, stack)?;
        let (_, dark) = resolve_value(&dark_part, declarations, lookup, stack)?;
        return finish_value(&light, &dark);
    }
    let (light, dark) = substitute_vars(trimmed, declarations, lookup, stack)?;
    finish_value(&light, &dark)
}

fn substitute_vars(
    raw: &str,
    declarations: &[Declaration],
    lookup: &BTreeMap<String, usize>,
    stack: &mut Vec<String>,
) -> Result<(String, String), ResolveError> {
    let mut light = String::new();
    let mut dark = String::new();
    let bytes = raw.as_bytes();
    let n = raw.len();
    let mut i = 0usize;
    while i < n {
        let byte = bytes[i];
        if byte == b'"' || byte == b'\'' {
            let start = i;
            let quote = byte;
            i += 1;
            while i < n {
                let inner = bytes[i];
                if inner == b'\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                i += 1;
                if inner == quote {
                    break;
                }
            }
            let segment = &raw[start..i.min(n)];
            light.push_str(segment);
            dark.push_str(segment);
            continue;
        }
        if let Some(prefix) = raw.get(i..i.saturating_add(4))
            && prefix.eq_ignore_ascii_case("var(")
        {
            let open = i + 3;
            let close = matching_paren(raw, open).ok_or(ResolveError::Unsupported)?;
            let inner = &raw[i + 4..close];
            let (name_part, fallback) = split_once_top_level(inner, ',');
            let name = name_part.trim();
            if !name.starts_with("--") || name.len() < 3 {
                return Err(ResolveError::Unsupported);
            }
            let (reference_light, reference_dark) =
                resolve_var(name, fallback.map(str::trim), declarations, lookup, stack)?;
            light.push_str(&reference_light);
            dark.push_str(&reference_dark);
            i = close + 1;
            continue;
        }
        let Some(character) = raw[i..].chars().next() else {
            break;
        };
        light.push(character);
        dark.push(character);
        i += character.len_utf8();
    }
    Ok((light, dark))
}

fn resolve_var(
    name: &str,
    fallback: Option<&str>,
    declarations: &[Declaration],
    lookup: &BTreeMap<String, usize>,
    stack: &mut Vec<String>,
) -> Result<(String, String), ResolveError> {
    if stack.iter().any(|active| active == name) {
        return Err(ResolveError::Cyclic);
    }
    if let Some(&index) = lookup.get(name) {
        return resolve_decl(index, declarations, lookup, stack);
    }
    if let Some(fallback) = fallback {
        return resolve_value(fallback, declarations, lookup, stack);
    }
    Err(ResolveError::Undefined)
}

fn finish_value(light: &str, dark: &str) -> Result<(String, String), ResolveError> {
    let light = light.trim();
    let dark = dark.trim();
    if light.is_empty() || dark.is_empty() {
        return Err(ResolveError::Unsupported);
    }
    if light.contains('(') || dark.contains('(') {
        return Err(ResolveError::Unsupported);
    }
    if is_css_wide_keyword(light) || is_css_wide_keyword(dark) {
        return Err(ResolveError::Unsupported);
    }
    Ok((light.to_owned(), dark.to_owned()))
}

fn is_css_wide_keyword(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "inherit" | "initial" | "unset" | "revert" | "revert-layer"
    )
}

fn whole_function<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    if value.len() <= name.len() || !value.ends_with(')') {
        return None;
    }
    let prefix = value.get(..name.len())?;
    if !prefix.eq_ignore_ascii_case(name) {
        return None;
    }
    let open = name.len() - 1;
    let close = matching_paren(value, open)?;
    if close + 1 != value.len() {
        return None;
    }
    Some(&value[name.len()..close])
}

fn matching_paren(value: &str, open: usize) -> Option<usize> {
    let bytes = value.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut i = open;
    while i < bytes.len() {
        let byte = bytes[i];
        if let Some(active) = quote {
            if byte == b'\\' {
                i += 2;
                continue;
            }
            if byte == active {
                quote = None;
            }
            i += 1;
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn split_top_level(value: &str, delimiter: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(active) = quote {
            current.push(ch);
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                current.push(ch);
            }
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            character if character == delimiter && depth == 0 => {
                parts.push(current.trim().to_owned());
                current = String::new();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() || !parts.is_empty() {
        parts.push(current.trim().to_owned());
    }
    parts
}

fn split_once_top_level(value: &str, delimiter: char) -> (&str, Option<&str>) {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut chars = value.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if let Some(active) = quote {
            if ch == '\\' {
                chars.next();
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' => depth += 1,
            ')' => depth -= 1,
            character if character == delimiter && depth == 0 => {
                let rest_at = index + character.len_utf8();
                return (&value[..index], Some(&value[rest_at..]));
            }
            _ => {}
        }
    }
    (value, None)
}

// ── classification and semantic mapping ─────────────────────────────────────────────────────

fn source_label(source: &CssSource) -> String {
    if let Some(document_id) = &source.document_id {
        document_id.clone()
    } else {
        source.url.clone().unwrap_or_default()
    }
}

fn classify(property: &str, light: &str, dark: &str) -> &'static str {
    let name = property
        .trim()
        .trim_start_matches("--")
        .to_ascii_lowercase()
        .replace('_', "-");
    if is_font_name(&name) {
        return "font_family";
    }
    if name.contains("radius") {
        return "radius";
    }
    if name.contains("spacing")
        || name == "space"
        || name.starts_with("space-")
        || name.contains("gap")
        || name.contains("padding")
        || name.contains("margin")
    {
        return "spacing";
    }
    if normalise_colour(light).is_some() || normalise_colour(dark).is_some() {
        return "color";
    }
    "other"
}

fn is_font_name(name: &str) -> bool {
    name == "font"
        || name == "font-family"
        || name == "font-sans"
        || name == "font-base"
        || name.contains("font-family")
        || name.ends_with("-font")
}

fn semantic_role(property: &str) -> Option<&'static str> {
    let mut name = property
        .trim()
        .trim_start_matches("--")
        .to_ascii_lowercase()
        .replace('_', "-");
    loop {
        let mut stripped = false;
        for prefix in ["color-", "colour-", "theme-", "app-", "ui-", "ds-"] {
            if let Some(rest) = name.strip_prefix(prefix) {
                name = rest.to_owned();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    match name.as_str() {
        "background" | "bg" | "page-background" | "page-bg" => Some("background"),
        "surface" | "card" | "card-bg" | "card-background" | "panel" | "surface-card" => {
            Some("surface")
        }
        "border" | "line" | "border-color" => Some("border"),
        "text" | "ink" | "foreground" | "fg" | "body-text" => Some("text"),
        "muted" | "subtle" | "text-muted" | "muted-text" | "text-subtle" => Some("muted"),
        "accent" | "primary" | "link" => Some("accent"),
        "accent-strong" | "accent-dark" | "accent-hover" | "primary-strong" | "primary-dark"
        | "accent-2" => Some("accent_strong"),
        "accent-soft" | "accent-light" | "accent-weak" | "accent-bg" | "primary-soft"
        | "primary-light" | "accent-1" => Some("accent_soft"),
        "brand" | "secondary" | "brand-color" => Some("brand"),
        "success" | "positive" | "ok" | "green" => Some("success"),
        "danger" | "error" | "negative" | "destructive" | "red" => Some("danger"),
        "warning" | "warn" | "caution" | "amber" => Some("warning"),
        "font-family" | "font" | "font-sans" | "font-base" | "body-font" | "heading-font" => {
            Some("font_family")
        }
        "radius" | "border-radius" | "corner-radius" | "radius-base" | "radius-md"
        | "radius-default" => Some("radius"),
        _ => None,
    }
}

fn set_palette_role(palette: &mut PaletteProfile, role: &str, value: String) {
    match role {
        "background" => palette.background = value,
        "surface" => palette.surface = value,
        "border" => palette.border = value,
        "text" => palette.text = value,
        "muted" => palette.muted = value,
        "accent" => palette.accent = value,
        "accent_strong" => palette.accent_strong = value,
        "accent_soft" => palette.accent_soft = value,
        "brand" => palette.brand = Some(value),
        "success" => palette.success = Some(value),
        "danger" => palette.danger = Some(value),
        "warning" => palette.warning = Some(value),
        _ => {}
    }
}

/// Normalise `#RGB` or `#RRGGBB` to uppercase `#RRGGBB`; anything else is `None`.
pub fn normalise_colour(raw: &str) -> Option<String> {
    let value = raw.trim();
    let hex = value.strip_prefix('#')?;
    let bytes = hex.as_bytes();
    match bytes.len() {
        3 => {
            if !bytes.iter().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            let text = hex.to_ascii_uppercase();
            let mut expanded = String::with_capacity(7);
            expanded.push('#');
            for character in text.chars() {
                expanded.push(character);
                expanded.push(character);
            }
            Some(expanded)
        }
        6 => {
            if !bytes.iter().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            Some(format!("#{}", hex.to_ascii_uppercase()))
        }
        _ => None,
    }
}

/// The first family of a font stack, with surrounding quotes stripped.
pub fn primary_font_family(raw: &str) -> String {
    let first = split_top_level(raw, ',')
        .into_iter()
        .next()
        .unwrap_or_default();
    let trimmed = first.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        })
        .unwrap_or(trimmed);
    unquoted.trim().to_owned()
}

fn parse_radius(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    let numeric = trimmed
        .strip_suffix("px")
        .or_else(|| trimmed.strip_suffix("PX"))
        .unwrap_or(trimmed)
        .trim();
    numeric.parse::<u32>().ok()
}
