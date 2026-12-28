//! MCP tool-surface filter (`X-Conveyor-Mcp-Tools`).
//!
//! The full granted surface is every registry action a session may call — over a thousand
//! tool definitions, several megabytes of JSON a client loads into its context before it can
//! call anything. A filter narrows what `tools/list` advertises and what `tools/call` accepts
//! for one request:
//!
//! * unset, empty or `all` — the full granted surface (the default, unchanged);
//! * a comma-separated list of action families (the prefix before the first `.`, e.g.
//!   `projects`) and/or exact action ids (e.g. `projects.get`) — the actions whose family or
//!   id is named.
//!
//! An unknown token is an error, never silently ignored: a request with a bad
//! `X-Conveyor-Mcp-Tools` header is answered JSON-RPC `-32602`.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use crate::registry::registry;

/// HTTP request header selecting the tools this MCP server exposes for one request.
pub const TOOLS_HEADER: &str = "x-conveyor-mcp-tools";

/// Which actions `tools/list` advertises and `tools/call` accepts for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFilter {
    /// The selected action families; `None` = every family (the full surface).
    families: Option<BTreeSet<String>>,
    /// Exact action ids selected beside the families.
    actions: BTreeSet<String>,
}

impl ToolFilter {
    /// The full surface: every action.
    #[must_use]
    pub fn all() -> Self {
        Self {
            families: None,
            actions: BTreeSet::new(),
        }
    }

    /// Parse a filter expression: `all`, or comma-separated action-family / exact-action tokens.
    ///
    /// # Errors
    ///
    /// The message names the unknown token, the empty selection or the misplaced `all`.
    pub fn parse(raw: Option<&str>) -> Result<Self, String> {
        let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(Self::all());
        };
        if value.eq_ignore_ascii_case("all") {
            return Ok(Self::all());
        }
        let mut families = BTreeSet::new();
        let mut actions = BTreeSet::new();
        for token in value
            .split(',')
            .map(|token| token.trim().to_ascii_lowercase())
            .filter(|token| !token.is_empty())
        {
            if token == "all" {
                return Err("\"all\" cannot be combined with other tokens".to_owned());
            }
            if token.contains('.') {
                if !is_known_action(&token) {
                    return Err(unknown_token(&token));
                }
                actions.insert(token);
            } else if is_known_family(&token) {
                families.insert(token);
            } else {
                return Err(unknown_token(&token));
            }
        }
        if families.is_empty() && actions.is_empty() {
            return Err("selects no tools".to_owned());
        }
        Ok(Self {
            families: Some(families),
            actions,
        })
    }

    /// Whether the action `action` (its `object.verb` id) is exposed by this filter.
    ///
    /// An unknown action is allowed through on the full surface, so the dispatcher still
    /// answers its own `unknown tool` error; a narrowed filter refuses it.
    #[must_use]
    pub fn allows_action(&self, action: &str) -> bool {
        let Some(families) = &self.families else {
            return true;
        };
        if self.actions.contains(action) {
            return true;
        }
        action
            .split('.')
            .next()
            .is_some_and(|family| families.contains(family))
    }
}

/// The per-request filter from the `X-Conveyor-Mcp-Tools` header, or the full surface when the
/// header is absent.
///
/// # Errors
///
/// The message names the header and what is wrong with it (not UTF-8, an unknown token, an
/// empty selection).
pub fn from_headers(headers: &http::HeaderMap) -> Result<ToolFilter, String> {
    let Some(value) = headers.get(TOOLS_HEADER) else {
        return Ok(ToolFilter::all());
    };
    let Ok(text) = value.to_str() else {
        return Err(format!("{TOOLS_HEADER}: header is not valid UTF-8"));
    };
    ToolFilter::parse(Some(text)).map_err(|message| format!("{TOOLS_HEADER}: {message}"))
}

fn unknown_token(token: &str) -> String {
    format!(
        "unknown token {token:?}; expected \"all\", an action family ({}) or an exact action id",
        family_tokens().join(", ")
    )
}

/// Every action family of the compiled registry: the prefix before the first `.`, sorted.
fn family_tokens() -> &'static [String] {
    static FAMILIES: OnceLock<Vec<String>> = OnceLock::new();
    FAMILIES.get_or_init(|| {
        let mut families: BTreeSet<String> = BTreeSet::new();
        for spec in registry().iter() {
            if let Some((family, _verb)) = spec.name.split_once('.') {
                families.insert(family.to_owned());
            }
        }
        families.into_iter().collect()
    })
}

fn is_known_family(token: &str) -> bool {
    family_tokens().iter().any(|family| family == token)
}

fn is_known_action(token: &str) -> bool {
    registry().get(token).is_some()
}
