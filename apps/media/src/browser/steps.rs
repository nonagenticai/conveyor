//! Shared scripted browser steps: the closed step model, locator parsing/resolution and the
//! live-time execution loop used by `media.record_browser`.
//!
//! The grammar is deliberately small and closed. Every step object is `{"kind": "...", ...}`;
//! an unknown kind or an unknown field for a kind is refused by name instead of being skipped.
//! Locators are either plain CSS (`#id`, `.class`, `tag`, `[attr=value]`, …) or one of three
//! accessible locator forms resolved through the page's own DOM:
//!
//! - `role=<role>[name="<text>"]` — an element whose explicit or implicit ARIA role matches,
//!   filtered by its accessible name when a name is supplied;
//! - `text="<text>"` — the smallest element whose rendered text contains the text;
//! - `label="<text>"` — the form control associated with a matching `<label>` (or `aria-label`).
//!
//! Non-CSS locators are resolved to a temporary unique attribute on the matching element and
//! returned as a CSS selector, so the existing [`super::cdp::Session`] input methods (click, hover,
//! focus, …) drive the same browser element without a second dispatch path.
//!
//! The execution loop is live-time: frames are captured on the wall-clock cadence while the steps
//! run, and each `mark` step records its chapter key with the captured-frame `at_seconds` offset. The
//! parser and execution loop live here (not in `record.rs`) so later slices can extend the same
//! step engine (HTTP polls, variables, regex extraction, …).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::common::CapabilityError;

use super::cdp::Session;
use super::poll;

/// The closed set of step kinds a `steps` list may name.
pub const STEP_KINDS: [&str; 17] = [
    "goto",
    "click",
    "fill",
    "type",
    "press",
    "select",
    "scroll",
    "hover",
    "wait_for_selector",
    "wait_for_text",
    "wait_ms",
    "screenshot",
    "mark",
    "set_viewport",
    "poll_http",
    "extract_regex",
    "capture_document",
];

/// One parsed step.
#[derive(Debug, Clone)]
pub struct Step {
    pub action: StepAction,
}

impl Step {
    /// The kind slug, as the request named it.
    pub fn kind(&self) -> &'static str {
        match self.action {
            StepAction::Goto { .. } | StepAction::GotoVariable { .. } => "goto",
            StepAction::Click { .. } => "click",
            StepAction::Fill { .. } => "fill",
            StepAction::Type { .. } => "type",
            StepAction::Press { .. } => "press",
            StepAction::Select { .. } => "select",
            StepAction::Scroll { .. } => "scroll",
            StepAction::Hover { .. } => "hover",
            StepAction::WaitForSelector { .. } => "wait_for_selector",
            StepAction::WaitForText { .. } => "wait_for_text",
            StepAction::WaitMs { .. } => "wait_ms",
            StepAction::Screenshot { .. } => "screenshot",
            StepAction::Mark { .. } => "mark",
            StepAction::SetViewport { .. } => "set_viewport",
            StepAction::PollHttp { .. } => "poll_http",
            StepAction::ExtractRegex { .. } => "extract_regex",
            StepAction::CaptureDocument { .. } => "capture_document",
        }
    }
}

/// The action a step performs.
#[derive(Debug, Clone)]
pub enum StepAction {
    Goto {
        url: String,
    },
    /// A `goto` whose URL is a `{{variable}}` template, interpolated per run before navigating.
    GotoVariable {
        url: String,
    },
    Click {
        selector: Locator,
    },
    Fill {
        selector: Locator,
        text: String,
        delay_ms: u64,
    },
    Type {
        selector: Locator,
        text: String,
        delay_ms: u64,
    },
    Press {
        key: String,
        selector: Option<Locator>,
    },
    Select {
        selector: Locator,
        value: String,
    },
    Scroll {
        dy: i64,
    },
    Hover {
        selector: Locator,
    },
    WaitForSelector {
        selector: Locator,
        timeout_ms: Option<u64>,
    },
    WaitForText {
        text: String,
        timeout_ms: Option<u64>,
    },
    WaitMs {
        ms: u64,
    },
    Screenshot {
        name: String,
    },
    Mark {
        key: String,
    },
    SetViewport {
        width: u32,
        height: u32,
    },
    /// Read-only HTTP GET repeated until the text or JSONPath condition matches.
    PollHttp {
        url: String,
        until_jsonpath: Option<String>,
        until_text: Option<String>,
        interval_ms: u64,
        timeout_ms: u64,
    },
    /// Extract a capture group from the last poll response or captured document into a variable.
    ExtractRegex {
        pattern: String,
        group: Option<u32>,
        source: String,
        variable: String,
    },
    /// Store a response body (the live page HTML or the last poll response) as an HTML document.
    CaptureDocument {
        name: String,
        source: String,
    },
}

/// A parsed selector/locator.
#[derive(Debug, Clone)]
pub enum Locator {
    Css(String),
    Role { role: String, name: Option<String> },
    Text(String),
    Label(String),
    TestId(String),
}

impl Locator {
    /// Parse one selector string. CSS passes through (an optional `css=` prefix is stripped);
    /// `role=`, `text=`, `label=` and `testid=` use the accessible locator grammar.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err("must not be empty".to_string());
        }
        if let Some(rest) = raw.strip_prefix("role=") {
            return parse_role(rest);
        }
        if let Some(rest) = raw.strip_prefix("text=") {
            return Ok(Locator::Text(parse_quoted(rest, "text")?));
        }
        if let Some(rest) = raw.strip_prefix("label=") {
            return Ok(Locator::Label(parse_quoted(rest, "label")?));
        }
        if let Some(rest) = raw.strip_prefix("testid=") {
            return parse_testid(rest);
        }
        let css = raw.strip_prefix("css=").unwrap_or(raw).trim();
        if css.is_empty() {
            return Err("must not be empty".to_string());
        }
        Ok(Locator::Css(css.to_string()))
    }

    /// A JavaScript expression evaluating to every element the locator matches, as an array.
    pub fn find_all_js(&self) -> String {
        match self {
            Locator::Css(css) => {
                format!("Array.from(document.querySelectorAll({}))", js_string(css))
            }
            Locator::Role { role, name } => {
                let wanted_name = match name {
                    Some(name) => js_string(name),
                    None => "null".to_string(),
                };
                let script = r#"(() => {
  const wantedRole = __ROLE__;
  const wantedName = __NAME__;
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const implicit = (el) => {
    const explicit = el.getAttribute('role');
    if (explicit) return explicit.toLowerCase();
    const tag = el.tagName.toLowerCase();
    if (tag === 'button') return 'button';
    if (tag === 'a' && el.hasAttribute('href')) return 'link';
    if (tag === 'input') {
      const type = (el.getAttribute('type') || 'text').toLowerCase();
      if (type === 'submit' || type === 'button' || type === 'reset') return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      return 'textbox';
    }
    if (tag === 'textarea') return 'textbox';
    if (tag === 'select') return 'combobox';
    if (/^h[1-6]$/.test(tag)) return 'heading';
    if (tag === 'img') return 'img';
    if (tag === 'nav') return 'navigation';
    if (tag === 'main') return 'main';
    return null;
  };
  const nameOf = (el) => {
    const aria = el.getAttribute('aria-label');
    if (aria) return norm(aria);
    const ids = el.getAttribute('aria-labelledby');
    if (ids) {
      const text = ids.split(/\s+/).map((id) => {
        const node = document.getElementById(id);
        return node ? node.innerText || node.textContent || '' : '';
      }).join(' ');
      if (norm(text)) return norm(text);
    }
    const tag = el.tagName.toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select') {
      if (el.labels && el.labels.length) {
        const text = Array.from(el.labels).map((label) => label.innerText || '').join(' ');
        if (norm(text)) return norm(text);
      }
      const placeholder = el.getAttribute('aria-placeholder') || el.getAttribute('placeholder');
      if (placeholder) return norm(placeholder);
    }
    return norm(el.innerText || el.textContent || '');
  };
  const found = [];
  for (const el of document.querySelectorAll('*')) {
    if (implicit(el) !== wantedRole) continue;
    if (wantedName !== null && nameOf(el) !== norm(wantedName)) continue;
    found.push(el);
  }
  return found;
})()"#;
                script
                    .replace("__ROLE__", &js_string(&role.to_ascii_lowercase()))
                    .replace("__NAME__", &wanted_name)
            }
            Locator::Text(text) => {
                let script = r#"(() => {
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const wanted = norm(__TEXT__);
  const matches = [];
  for (const el of document.querySelectorAll('*')) {
    const text = norm(el.innerText || el.textContent || '');
    if (text.includes(wanted)) matches.push({ el: el, length: text.length });
  }
  if (matches.length === 0) return [];
  let min = Infinity;
  for (const item of matches) {
    if (item.length < min) min = item.length;
  }
  const minimal = matches.filter((item) => item.length === min).map((item) => item.el);
  return minimal.filter(
    (el) => !minimal.some((other) => other !== el && el.contains(other))
  );
})()"#;
                script.replace("__TEXT__", &js_string(text))
            }
            Locator::Label(label) => {
                let script = r#"(() => {
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const wanted = norm(__LABEL__);
  const found = [];
  const push = (el) => {
    if (el && found.indexOf(el) === -1) found.push(el);
  };
  for (const node of document.querySelectorAll('label')) {
    const text = norm(node.innerText || node.textContent || '');
    if (text === wanted || text.includes(wanted)) {
      if (node.control) push(node.control);
      else push(node.querySelector('input,select,textarea,button,output'));
    }
  }
  for (const el of document.querySelectorAll('[aria-label]')) {
    if (norm(el.getAttribute('aria-label')) === wanted) push(el);
  }
  return found;
})()"#;
                script.replace("__LABEL__", &js_string(label))
            }
            Locator::TestId(id) => {
                let script = r#"(() => {
  const wanted = __TESTID__;
  const found = [];
  for (const el of document.querySelectorAll('[data-testid]')) {
    if (el.getAttribute('data-testid') === wanted) found.push(el);
  }
  return found;
})()"#;
                script.replace("__TESTID__", &js_string(id))
            }
        }
    }

    /// How many elements the locator matches right now.
    pub async fn count(&self, session: &mut Session, step: &str) -> Result<usize, CapabilityError> {
        let script = format!(
            "(() => {{ const list = {}; return Array.isArray(list) ? list.length : 0; }})()",
            self.find_all_js()
        );
        let value = session.evaluate(&script, step).await?;
        Ok(value.as_u64().unwrap_or(0) as usize)
    }

    /// Resolve the locator to a CSS selector the CDP input helpers can drive, refusing an
    /// accessible locator that matches more than one element with the stable `selector_ambiguous`
    /// code. A CSS locator is returned unchanged.
    pub async fn resolve_unique(
        &self,
        session: &mut Session,
        step: &str,
    ) -> Result<String, CapabilityError> {
        match self {
            Locator::Css(css) => Ok(css.clone()),
            other => {
                static NEXT: AtomicU64 = AtomicU64::new(1);
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let attr = id.to_string();
                let selector = format!("[data-conveyor-loc=\"{id}\"]");
                let script = format!(
                    "(() => {{ const list = {}; if (!Array.isArray(list) || list.length === 0) return {{ count: 0 }}; if (list.length > 1) return {{ count: list.length }}; const el = list[0]; el.setAttribute('data-conveyor-loc', {}); return {{ count: 1, selector: {} }}; }})()",
                    other.find_all_js(),
                    js_string(&attr),
                    js_string(&selector),
                );
                let value = session.evaluate(&script, step).await?;
                let count = value.get("count").and_then(Value::as_u64).unwrap_or(0);
                if count == 0 {
                    return Err(CapabilityError::Failed(format!(
                        "{step}: no element matched the locator"
                    )));
                }
                if count > 1 {
                    return Err(CapabilityError::refused(
                        "selector_ambiguous",
                        format!(
                            "{step}: the locator matched {count} elements; use a more specific \
                             locator"
                        ),
                    ));
                }
                match value.get("selector").and_then(Value::as_str) {
                    Some(selector) => Ok(selector.to_string()),
                    None => Err(CapabilityError::Failed(format!(
                        "{step}: no element matched the locator"
                    ))),
                }
            }
        }
    }

    /// A JavaScript expression evaluating to the matching element or `null`.
    fn finder(&self) -> String {
        match self {
            Locator::Css(css) => format!("document.querySelector({})", js_string(css)),
            Locator::Role { role, name } => {
                let wanted_name = match name {
                    Some(name) => js_string(name),
                    None => "null".to_string(),
                };
                format!(
                    r#"(() => {{
  const wantedRole = {role};
  const wantedName = {wanted_name};
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const implicit = (el) => {{
    const explicit = el.getAttribute('role');
    if (explicit) return explicit;
    const tag = el.tagName.toLowerCase();
    if (tag === 'button') return 'button';
    if (tag === 'a' && el.hasAttribute('href')) return 'link';
    if (tag === 'input') {{
      const type = (el.getAttribute('type') || 'text').toLowerCase();
      if (type === 'submit' || type === 'button' || type === 'reset') return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      return 'textbox';
    }}
    if (tag === 'textarea') return 'textbox';
    if (tag === 'select') return 'combobox';
    if (/^h[1-6]$/.test(tag)) return 'heading';
    if (tag === 'img') return 'img';
    if (tag === 'nav') return 'navigation';
    if (tag === 'main') return 'main';
    return null;
  }};
  const nameOf = (el) => {{
    const aria = el.getAttribute('aria-label');
    if (aria) return norm(aria);
    const ids = el.getAttribute('aria-labelledby');
    if (ids) {{
      const text = ids.split(/\s+/).map((id) => {{
        const node = document.getElementById(id);
        return node ? node.innerText || node.textContent || '' : '';
      }}).join(' ');
      if (norm(text)) return norm(text);
    }}
    const tag = el.tagName.toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select') {{
      if (el.labels && el.labels.length) {{
        const text = Array.from(el.labels).map((label) => label.innerText || '').join(' ');
        if (norm(text)) return norm(text);
      }}
      const placeholder = el.getAttribute('aria-placeholder') || el.getAttribute('placeholder');
      if (placeholder) return norm(placeholder);
    }}
    return norm(el.innerText || el.textContent || '');
  }};
  for (const el of document.querySelectorAll('*')) {{
    if (implicit(el) !== wantedRole) continue;
    if (wantedName !== null && nameOf(el) !== norm(wantedName)) continue;
    return el;
  }}
  return null;
}})()"#,
                    role = js_string(role),
                )
            }
            Locator::Text(text) => format!(
                r#"(() => {{
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const wanted = norm({text});
  let best = null;
  let bestLength = Infinity;
  for (const el of document.querySelectorAll('*')) {{
    const text = norm(el.innerText || el.textContent || '');
    if (text.includes(wanted) && text.length < bestLength) {{
      best = el;
      bestLength = text.length;
    }}
  }}
  return best;
}})()"#,
                text = js_string(text),
            ),
            Locator::Label(label) => format!(
                r#"(() => {{
  const norm = (s) => (s || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const wanted = norm({label});
  for (const node of document.querySelectorAll('label')) {{
    const text = norm(node.innerText || node.textContent || '');
    if (text === wanted || text.includes(wanted)) {{
      if (node.control) return node.control;
      const control = node.querySelector('input,select,textarea,button,output');
      if (control) return control;
    }}
  }}
  for (const el of document.querySelectorAll('[aria-label]')) {{
    if (norm(el.getAttribute('aria-label')) === wanted) return el;
  }}
  return null;
}})()"#,
                label = js_string(label),
            ),
            Locator::TestId(id) => format!(
                r#"(() => {{
  const wanted = {id};
  for (const el of document.querySelectorAll('[data-testid]')) {{
    if (el.getAttribute('data-testid') === wanted) return el;
  }}
  return null;
}})()"#,
                id = js_string(id),
            ),
        }
    }

    /// Whether the locator resolves to an element right now.
    pub async fn exists(&self, session: &mut Session, step: &str) -> Result<bool, CapabilityError> {
        let script = format!(
            "(() => {{ const el = {}; return el !== null; }})()",
            self.finder()
        );
        let value = session.evaluate(&script, step).await?;
        Ok(value.as_bool() == Some(true))
    }

    /// Resolve the locator to a CSS selector the CDP input helpers can drive.
    ///
    /// A CSS locator is returned unchanged. A role/text/label locator is resolved in the page,
    /// stamped with a unique temporary attribute, and returned as `[data-conveyor-loc="N"]`.
    pub async fn resolve(
        &self,
        session: &mut Session,
        step: &str,
    ) -> Result<String, CapabilityError> {
        match self {
            Locator::Css(css) => Ok(css.clone()),
            other => {
                static NEXT: AtomicU64 = AtomicU64::new(1);
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let selector = format!("[data-conveyor-loc=\"{id}\"]");
                let script = format!(
                    "(() => {{ const el = {}; if (!el) return null; el.setAttribute('data-conveyor-loc', {id}); return {selector}; }})()",
                    other.finder(),
                    id = js_string(&id.to_string()),
                    selector = js_string(&selector),
                );
                let value = session.evaluate(&script, step).await?;
                match value.as_str() {
                    Some(selector) => Ok(selector.to_string()),
                    None => Err(CapabilityError::Failed(format!(
                        "{step}: no element matched the locator"
                    ))),
                }
            }
        }
    }
}

fn js_string(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}

fn parse_quoted(input: &str, label: &str) -> Result<String, String> {
    let input = input.trim();
    let mut chars = input.chars();
    let quote = match chars.next() {
        Some('"') => '"',
        Some('\'') => '\'',
        _ => return Err(format!("{label}= must be a quoted string")),
    };
    let rest = chars.as_str();
    let mut out = String::new();
    let mut escaped = false;
    let mut close_at = None;
    for (index, ch) in rest.char_indices() {
        if escaped {
            out.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            close_at = Some(index);
            break;
        }
        out.push(ch);
    }
    let Some(close_at) = close_at else {
        return Err(format!("{label}= quote is not closed"));
    };
    if !rest[close_at + quote.len_utf8()..].trim().is_empty() {
        return Err(format!(
            "{label}= has trailing text after the closing quote"
        ));
    }
    Ok(out)
}

fn parse_testid(input: &str) -> Result<Locator, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("testid= requires an id".to_string());
    }
    if input.starts_with('"') || input.starts_with('\'') {
        let value = parse_quoted(input, "testid")?;
        if value.is_empty() {
            return Err("testid= must not be empty".to_string());
        }
        return Ok(Locator::TestId(value));
    }
    if input
        .chars()
        .any(|ch| ch.is_whitespace() || matches!(ch, '=' | '[' | ']' | '"' | '\''))
    {
        return Err("testid= requires one id token".to_string());
    }
    Ok(Locator::TestId(input.to_string()))
}

fn parse_role(rest: &str) -> Result<Locator, String> {
    let rest = rest.trim();
    if rest.is_empty() {
        return Err("role= requires a role name".to_string());
    }
    let (role_part, name) = match rest.find('[') {
        Some(open) => {
            let role_part = rest[..open].trim();
            let bracket = rest[open..].trim();
            if !bracket.ends_with(']') {
                return Err("role= ... [name=\"...\"] is malformed".to_string());
            }
            let inner = bracket[1..bracket.len() - 1].trim();
            let value = match inner.strip_prefix("name=") {
                Some(value) => parse_quoted(value.trim(), "role name")?,
                None => {
                    return Err(
                        "role= only supports [name=\"...\"] as its bracket clause".to_string()
                    );
                }
            };
            (role_part, Some(value))
        }
        None => (rest, None),
    };
    if role_part.is_empty() || role_part.chars().any(|ch| ch.is_whitespace() || ch == '=') {
        return Err("role= requires one role token".to_string());
    }
    Ok(Locator::Role {
        role: role_part.to_string(),
        name,
    })
}

/// Parse and strictly validate a `steps` value.
pub fn parse_steps(value: &Value) -> Result<Vec<Step>, CapabilityError> {
    let Some(items) = value.as_array() else {
        return Err(CapabilityError::Invalid(
            "steps must be a list of step objects".to_string(),
        ));
    };
    let mut steps = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        steps.push(parse_step(index, item)?);
    }
    Ok(steps)
}

fn step_error(index: usize, field: &str, detail: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(format!("steps.{index}.{field}: {}", detail.into()))
}

fn step_string(
    map: &serde_json::Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<String, CapabilityError> {
    match map.get(field) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(Value::String(_)) => Err(step_error(index, field, "must not be empty")),
        Some(_) => Err(step_error(index, field, "must be a string")),
        None => Err(step_error(index, field, "is required")),
    }
}

fn step_optional_string(
    map: &serde_json::Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<Option<String>, CapabilityError> {
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.clone())),
        Some(Value::String(_)) => Err(step_error(index, field, "must not be empty")),
        Some(_) => Err(step_error(index, field, "must be a string")),
    }
}

fn step_optional_u64(
    map: &serde_json::Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<Option<u64>, CapabilityError> {
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| step_error(index, field, "must be a non-negative integer")),
    }
}

fn step_locator(
    map: &serde_json::Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<Locator, CapabilityError> {
    let raw = step_string(map, index, field)?;
    Locator::parse(&raw).map_err(|error| step_error(index, field, error))
}

fn parse_step(index: usize, item: &Value) -> Result<Step, CapabilityError> {
    let Some(map) = item.as_object() else {
        return Err(step_error(index, "kind", "a step must be a JSON object"));
    };
    let kind = match map.get("kind") {
        Some(Value::String(kind)) if !kind.is_empty() => kind.as_str(),
        Some(Value::String(_)) => return Err(step_error(index, "kind", "must not be empty")),
        Some(_) => return Err(step_error(index, "kind", "must be a string")),
        None => return Err(step_error(index, "kind", "is required")),
    };
    if !STEP_KINDS.contains(&kind) {
        return Err(step_error(
            index,
            "kind",
            format!(
                "unknown step kind {kind:?}; expected one of {}",
                STEP_KINDS.join(", ")
            ),
        ));
    }
    for key in map.keys() {
        let allowed = match kind {
            "goto" => matches!(key.as_str(), "kind" | "url"),
            "click" | "hover" => matches!(key.as_str(), "kind" | "selector"),
            "fill" | "type" => {
                matches!(
                    key.as_str(),
                    "kind" | "selector" | "text" | "value" | "delay_ms"
                )
            }
            "press" => matches!(key.as_str(), "kind" | "key" | "selector"),
            "select" => matches!(key.as_str(), "kind" | "selector" | "value"),
            "scroll" => matches!(key.as_str(), "kind" | "dy" | "pixels"),
            "wait_for_selector" => matches!(key.as_str(), "kind" | "selector" | "timeout_ms"),
            "wait_for_text" => matches!(key.as_str(), "kind" | "text" | "timeout_ms"),
            "wait_ms" => matches!(key.as_str(), "kind" | "ms"),
            "screenshot" => matches!(key.as_str(), "kind" | "name"),
            "mark" => matches!(key.as_str(), "kind" | "key"),
            "set_viewport" => matches!(key.as_str(), "kind" | "width" | "height"),
            "poll_http" => matches!(
                key.as_str(),
                "kind" | "url" | "until_jsonpath" | "until_text" | "interval_ms" | "timeout_ms"
            ),
            "extract_regex" => {
                matches!(
                    key.as_str(),
                    "kind" | "pattern" | "group" | "source" | "variable"
                )
            }
            "capture_document" => matches!(key.as_str(), "kind" | "name" | "source"),
            _ => false,
        };
        if !allowed {
            return Err(step_error(
                index,
                key,
                format!("unknown field {key:?} for step kind {kind:?}"),
            ));
        }
    }
    let action = match kind {
        "goto" => {
            let url = step_string(map, index, "url")?;
            if poll::has_template(&url) {
                poll::validate_template(&url).map_err(|error| step_error(index, "url", error))?;
                if !url.starts_with("http://")
                    && !url.starts_with("https://")
                    && !url.starts_with("{{")
                {
                    return Err(step_error(
                        index,
                        "url",
                        "must be an http(s) URL or a {{variable}} URL template",
                    ));
                }
                StepAction::GotoVariable { url }
            } else {
                if !url.starts_with("http://") && !url.starts_with("https://") {
                    return Err(step_error(index, "url", "must be an http(s) URL"));
                }
                StepAction::Goto { url }
            }
        }
        "click" => StepAction::Click {
            selector: step_locator(map, index, "selector")?,
        },
        "hover" => StepAction::Hover {
            selector: step_locator(map, index, "selector")?,
        },
        "fill" | "type" => {
            let selector = step_locator(map, index, "selector")?;
            let text = match (map.get("text"), map.get("value")) {
                (Some(Value::String(text)), _) => text.clone(),
                (Some(Value::Null) | None, Some(Value::String(text))) => text.clone(),
                (Some(Value::Null) | None, Some(_)) => {
                    return Err(step_error(index, "value", "must be a string"));
                }
                (Some(_), _) => return Err(step_error(index, "text", "must be a string")),
                (None, None) => return Err(step_error(index, "text", "is required")),
            };
            let delay_ms = step_optional_u64(map, index, "delay_ms")?.unwrap_or(0);
            if delay_ms > 10_000 {
                return Err(step_error(index, "delay_ms", "must be at most 10000"));
            }
            if kind == "fill" {
                StepAction::Fill {
                    selector,
                    text,
                    delay_ms,
                }
            } else {
                StepAction::Type {
                    selector,
                    text,
                    delay_ms,
                }
            }
        }
        "press" => StepAction::Press {
            key: step_string(map, index, "key")?,
            selector: match step_optional_string(map, index, "selector")? {
                Some(raw) => Some(
                    Locator::parse(&raw).map_err(|error| step_error(index, "selector", error))?,
                ),
                None => None,
            },
        },
        "select" => StepAction::Select {
            selector: step_locator(map, index, "selector")?,
            value: match map.get("value") {
                Some(Value::String(value)) => value.clone(),
                Some(_) => return Err(step_error(index, "value", "must be a string")),
                None => return Err(step_error(index, "value", "is required")),
            },
        },
        "scroll" => {
            let dy = match (map.get("dy"), map.get("pixels")) {
                (Some(value), _) => value
                    .as_i64()
                    .ok_or_else(|| step_error(index, "dy", "must be an integer"))?,
                (None, Some(value)) => value
                    .as_i64()
                    .ok_or_else(|| step_error(index, "pixels", "must be an integer"))?,
                (None, None) => return Err(step_error(index, "dy", "is required")),
            };
            StepAction::Scroll { dy }
        }
        "wait_for_selector" => {
            let selector = step_locator(map, index, "selector")?;
            let timeout_ms = step_optional_u64(map, index, "timeout_ms")?;
            if let Some(timeout) = timeout_ms
                && !(1..=600_000).contains(&timeout)
            {
                return Err(step_error(
                    index,
                    "timeout_ms",
                    "must be an integer in [1, 600000]",
                ));
            }
            StepAction::WaitForSelector {
                selector,
                timeout_ms,
            }
        }
        "wait_for_text" => {
            let text = step_string(map, index, "text")?;
            let timeout_ms = step_optional_u64(map, index, "timeout_ms")?;
            if let Some(timeout) = timeout_ms
                && !(1..=600_000).contains(&timeout)
            {
                return Err(step_error(
                    index,
                    "timeout_ms",
                    "must be an integer in [1, 600000]",
                ));
            }
            StepAction::WaitForText { text, timeout_ms }
        }
        "wait_ms" => {
            let ms = step_optional_u64(map, index, "ms")?
                .ok_or_else(|| step_error(index, "ms", "is required"))?;
            if ms > 600_000 {
                return Err(step_error(index, "ms", "must be at most 600000"));
            }
            StepAction::WaitMs { ms }
        }
        "screenshot" => {
            let name = step_string(map, index, "name")?;
            if name.len() > 128
                || name.contains('%')
                || Path::new(&name).file_name().and_then(|part| part.to_str())
                    != Some(name.as_str())
                || name
                    .chars()
                    .any(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-')))
            {
                return Err(step_error(
                    index,
                    "name",
                    "must match ^[A-Za-z0-9_.-]+$, be a bare file name and at most 128 characters",
                ));
            }
            StepAction::Screenshot { name }
        }
        "mark" => StepAction::Mark {
            key: step_string(map, index, "key")?,
        },
        "set_viewport" => {
            let width = viewport_dimension(map, index, "width", 7680)?;
            let height = viewport_dimension(map, index, "height", 4320)?;
            StepAction::SetViewport { width, height }
        }
        "poll_http" => {
            let url = step_string(map, index, "url")?;
            if poll::has_template(&url) {
                poll::validate_template(&url).map_err(|error| step_error(index, "url", error))?;
                if !url.starts_with("http://")
                    && !url.starts_with("https://")
                    && !url.starts_with("{{")
                {
                    return Err(step_error(
                        index,
                        "url",
                        "must be an http(s) URL or a {{variable}} URL template",
                    ));
                }
            } else if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err(step_error(index, "url", "must be an http(s) URL"));
            }
            let until_jsonpath = step_optional_string(map, index, "until_jsonpath")?;
            let until_text = step_optional_string(map, index, "until_text")?;
            if until_jsonpath.is_none() && until_text.is_none() {
                return Err(step_error(
                    index,
                    "until_text",
                    "one of until_text or until_jsonpath is required",
                ));
            }
            let interval_ms = step_optional_u64(map, index, "interval_ms")?.unwrap_or(500);
            if !(1..=600_000).contains(&interval_ms) {
                return Err(step_error(
                    index,
                    "interval_ms",
                    "must be an integer in [1, 600000]",
                ));
            }
            let timeout_ms = step_optional_u64(map, index, "timeout_ms")?.unwrap_or(30_000);
            if !(1..=600_000).contains(&timeout_ms) {
                return Err(step_error(
                    index,
                    "timeout_ms",
                    "must be an integer in [1, 600000]",
                ));
            }
            StepAction::PollHttp {
                url,
                until_jsonpath,
                until_text,
                interval_ms,
                timeout_ms,
            }
        }
        "extract_regex" => {
            let pattern = step_string(map, index, "pattern")?;
            poll::validate_regex(&pattern).map_err(|error| step_error(index, "pattern", error))?;
            let variable = step_string(map, index, "variable")?;
            if !poll::is_variable_name(&variable) {
                return Err(step_error(
                    index,
                    "variable",
                    "must match ^[A-Za-z_][A-Za-z0-9_]*$",
                ));
            }
            let group =
                match step_optional_u64(map, index, "group")? {
                    Some(raw) => Some(u32::try_from(raw).map_err(|_| {
                        step_error(index, "group", "must be an integer in [0, 1024]")
                    })?),
                    None => None,
                };
            if let Some(group) = group
                && group > 1024
            {
                return Err(step_error(
                    index,
                    "group",
                    "must be an integer in [0, 1024]",
                ));
            }
            let source =
                step_optional_string(map, index, "source")?.unwrap_or_else(|| "poll".to_string());
            if !matches!(source.as_str(), "poll" | "document") {
                return Err(step_error(
                    index,
                    "source",
                    "must be \"poll\" or \"document\"",
                ));
            }
            StepAction::ExtractRegex {
                pattern,
                group,
                source,
                variable,
            }
        }
        "capture_document" => {
            let name = step_string(map, index, "name")?;
            poll::validate_capture_name(&name).map_err(|error| step_error(index, "name", error))?;
            let source =
                step_optional_string(map, index, "source")?.unwrap_or_else(|| "page".to_string());
            if !matches!(source.as_str(), "page" | "poll") {
                return Err(step_error(index, "source", "must be \"page\" or \"poll\""));
            }
            StepAction::CaptureDocument { name, source }
        }
        other => {
            return Err(step_error(
                index,
                "kind",
                format!("unknown step kind {other:?}"),
            ));
        }
    };
    Ok(Step { action })
}

fn viewport_dimension(
    map: &serde_json::Map<String, Value>,
    index: usize,
    field: &str,
    max: u32,
) -> Result<u32, CapabilityError> {
    let raw = map
        .get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| step_error(index, field, "is required and must be an integer"))?;
    let value = u32::try_from(raw).map_err(|_| step_error(index, field, "is out of range"))?;
    if value < 2 || !value.is_multiple_of(2) || value > max {
        return Err(step_error(
            index,
            field,
            format!("must be an even integer in [2, {max}]"),
        ));
    }
    Ok(value)
}

/// The output file name of a `screenshot` step (`<name>.png`).
pub fn screenshot_file_name(name: &str) -> String {
    if name.to_ascii_lowercase().ends_with(".png") {
        name.to_string()
    } else {
        format!("{name}.png")
    }
}

/// One auto-scroll timeline the live step capture applies while frames are taken.
#[derive(Debug, Clone)]
pub struct AutoScroll {
    pub speed_px_per_second: f64,
    pub start_delay_ms: u64,
    /// Pause after the scroll phase completes, before the capture deadline (mirrors
    /// `scroll_config.end_delay_seconds`).
    pub end_delay_ms: u64,
}

/// The runtime knobs the step execution loop honours.
#[derive(Debug, Clone)]
pub struct LiveOptions {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub capture_scale: f64,
    pub slow_mo: Duration,
    pub default_timeout: Duration,
    pub max_duration: Duration,
    pub bypass_csp: bool,
    pub color_scheme: String,
    pub hide_css: Option<String>,
    pub hide_selectors: Vec<String>,
    pub out_dir: PathBuf,
    pub frames_dir: PathBuf,
    pub scroll: Option<AutoScroll>,
    /// Capture wall-clock frames until `max_duration` after the steps finish. Used when a
    /// requested duration is the clip's own length (a remote-URL recording routed through the
    /// live path) rather than only the ceiling of a scripted flow.
    pub fill_duration: bool,
}

/// One chapter mark emitted by a `mark` step.
#[derive(Debug, Clone)]
pub struct Mark {
    pub key: String,
    pub at_seconds: f64,
}

impl Mark {
    pub fn to_json(&self) -> Value {
        json!({"key": self.key.clone(), "at_seconds": self.at_seconds})
    }
}

/// What one live-time scripted run produced.
#[derive(Debug)]
pub struct LiveOutcome {
    pub frames: u64,
    pub marks: Vec<Mark>,
    pub screenshots: Vec<String>,
    pub steps: Vec<String>,
    /// The documents written by `capture_document` steps, as structured result entries.
    pub documents: Vec<poll::CaptureDocument>,
    /// The run's variable table (`extract_regex` writes, `{{name}}` templates read).
    pub variables: poll::Variables,
    /// The URL the browser ended on, when a page was loaded.
    pub final_url: Option<String>,
    /// The last scroll offset the auto-scroll timeline reached (0 when none was configured).
    pub scroll_y: f64,
}

/// Configure the page session and execute the steps, capturing frames on the wall-clock cadence.
pub async fn execute_scripted(
    session: &mut Session,
    initial_page: Option<&str>,
    steps: &[Step],
    options: &LiveOptions,
) -> Result<LiveOutcome, CapabilityError> {
    configure(session, options).await?;
    if let Some(url) = initial_page {
        session.navigate(url).await?;
    }
    let mut capture = Capture::new(
        options.frames_dir.clone(),
        options.fps,
        options.scroll.clone(),
    );
    let deadline = capture.started + options.max_duration;
    let mut marks = Vec::new();
    let mut screenshots = Vec::new();
    let mut executed = Vec::with_capacity(steps.len());
    let mut variables: poll::Variables = poll::Variables::new();
    let mut documents: Vec<poll::CaptureDocument> = Vec::new();
    let mut last_poll_body: Option<String> = None;
    let mut last_document_body: Option<String> = None;
    let policy = poll::NetworkPolicy::granted();

    capture.tick(session, deadline).await?;
    for step in steps {
        if Instant::now() > deadline {
            return Err(deadline_error());
        }
        match &step.action {
            StepAction::Goto { url } => {
                session.navigate(url).await?;
            }
            StepAction::GotoVariable { url } => {
                let resolved = poll::interpolate(url, &variables)?;
                poll::check_url(&resolved, &policy)?;
                session.navigate(&resolved).await?;
            }
            StepAction::Click { selector } => {
                let css = selector.resolve(session, "click").await?;
                session.click(&css).await?;
            }
            StepAction::Fill {
                selector,
                text,
                delay_ms,
            } => {
                let css = selector.resolve(session, "fill").await?;
                fill_or_type(session, &mut capture, &css, text, *delay_ms, true, deadline).await?;
            }
            StepAction::Type {
                selector,
                text,
                delay_ms,
            } => {
                let css = selector.resolve(session, "type").await?;
                fill_or_type(
                    session,
                    &mut capture,
                    &css,
                    text,
                    *delay_ms,
                    false,
                    deadline,
                )
                .await?;
            }
            StepAction::Press { key, selector } => {
                if let Some(selector) = selector {
                    let css = selector.resolve(session, "press").await?;
                    focus_element(session, &css, "press").await?;
                }
                press_key(session, key).await?;
            }
            StepAction::Select { selector, value } => {
                let css = selector.resolve(session, "select").await?;
                select_option(session, &css, value).await?;
            }
            StepAction::Scroll { dy } => {
                session.scroll(*dy).await?;
            }
            StepAction::Hover { selector } => {
                let css = selector.resolve(session, "hover").await?;
                session.hover(&css).await?;
            }
            StepAction::WaitForSelector {
                selector,
                timeout_ms,
            } => {
                let timeout = Duration::from_millis(
                    timeout_ms.unwrap_or(options.default_timeout.as_millis() as u64),
                );
                let end = Instant::now() + timeout;
                loop {
                    capture.tick(session, deadline).await?;
                    if selector
                        .exists(session, "wait_for_selector")
                        .await
                        .unwrap_or(false)
                    {
                        break;
                    }
                    if Instant::now() >= end {
                        return Err(CapabilityError::Failed(format!(
                            "wait_for_selector: no element matched the selector within {} ms",
                            timeout.as_millis()
                        )));
                    }
                    let remaining = end.saturating_duration_since(Instant::now());
                    capture
                        .sleep(session, remaining.min(Duration::from_millis(40)), deadline)
                        .await?;
                }
            }
            StepAction::WaitForText { text, timeout_ms } => {
                let timeout = Duration::from_millis(
                    timeout_ms.unwrap_or(options.default_timeout.as_millis() as u64),
                );
                let script = format!(
                    "(() => {{ const body = document.body ? (document.body.innerText || '') : ''; return body.toLowerCase().includes({}.toLowerCase()); }})()",
                    js_string(text)
                );
                let end = Instant::now() + timeout;
                loop {
                    capture.tick(session, deadline).await?;
                    match session.evaluate(&script, "wait_for_text").await {
                        Ok(value) if value.as_bool() == Some(true) => break,
                        _ => {}
                    }
                    if Instant::now() >= end {
                        return Err(CapabilityError::Failed(format!(
                            "wait_for_text: the page did not contain the text within {} ms",
                            timeout.as_millis()
                        )));
                    }
                    let remaining = end.saturating_duration_since(Instant::now());
                    capture
                        .sleep(session, remaining.min(Duration::from_millis(40)), deadline)
                        .await?;
                }
            }
            StepAction::WaitMs { ms } => {
                capture
                    .sleep(session, Duration::from_millis(*ms), deadline)
                    .await?;
            }
            StepAction::Screenshot { name } => {
                let file_name = screenshot_file_name(name);
                let path = options.out_dir.join(&file_name);
                session.screenshot(&path).await?;
                screenshots.push(file_name);
            }
            StepAction::Mark { key } => {
                capture.tick(session, deadline).await?;
                marks.push(Mark {
                    key: key.clone(),
                    at_seconds: round_seconds(capture.frame_seconds()),
                });
            }
            StepAction::SetViewport { width, height } => {
                session
                    .call(
                        "Emulation.setDeviceMetricsOverride",
                        json!({
                            "width": width,
                            "height": height,
                            "deviceScaleFactor": options.capture_scale,
                            "mobile": false,
                        }),
                    )
                    .await?;
            }
            StepAction::PollHttp {
                url,
                until_jsonpath,
                until_text,
                interval_ms,
                timeout_ms,
            } => {
                let resolved = poll::interpolate(url, &variables)?;
                let request = poll::PollRequest {
                    url: &resolved,
                    until_jsonpath: until_jsonpath.as_deref(),
                    until_text: until_text.as_deref(),
                    interval_ms: *interval_ms,
                    timeout_ms: *timeout_ms,
                };
                let outcome = poll::poll_http(&request, &policy).await?;
                last_poll_body = Some(outcome.body);
            }
            StepAction::ExtractRegex {
                pattern,
                group,
                source,
                variable,
            } => {
                let body = if source == "document" {
                    last_document_body.clone().ok_or_else(|| {
                        CapabilityError::Failed(
                            "extract_regex: no capture_document body is available".to_string(),
                        )
                    })?
                } else {
                    last_poll_body.clone().ok_or_else(|| {
                        CapabilityError::Failed(
                            "extract_regex: no poll_http response is available".to_string(),
                        )
                    })?
                };
                let value =
                    poll::extract_regex(&body, pattern, (*group).map(|group| group as usize))?;
                variables.insert(variable.clone(), value);
            }
            StepAction::CaptureDocument { name, source } => {
                let body = if source == "poll" {
                    last_poll_body.clone().ok_or_else(|| {
                        CapabilityError::Failed(
                            "capture_document: no poll_http response is available".to_string(),
                        )
                    })?
                } else {
                    session.dump_dom().await?
                };
                let document = poll::write_capture(name, &body, &options.out_dir)?;
                last_document_body = Some(body);
                documents.push(document);
            }
        }
        capture.tick(session, deadline).await?;
        if !options.slow_mo.is_zero() {
            capture.sleep(session, options.slow_mo, deadline).await?;
        }
        executed.push(step.kind().to_string());
    }
    if options.fill_duration {
        // Stop a little before the ceiling so the last tick never crosses the deadline check.
        let end = deadline
            .checked_sub(Duration::from_millis(50))
            .unwrap_or(deadline);
        while Instant::now() < end {
            capture.tick(session, deadline).await?;
            let remaining = end.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            tokio::time::sleep(remaining.min(Duration::from_millis(40))).await;
        }
    } else {
        capture.tick(session, deadline).await?;
    }
    if capture.next_index == 0 {
        capture.capture_one(session, deadline).await?;
    }
    let final_url = session.current_url().await.ok();
    Ok(LiveOutcome {
        frames: capture.next_index,
        marks,
        screenshots,
        steps: executed,
        documents,
        variables,
        final_url,
        scroll_y: capture.scroll_y,
    })
}

async fn configure(session: &mut Session, options: &LiveOptions) -> Result<(), CapabilityError> {
    session
        .call(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width": options.width,
                "height": options.height,
                "deviceScaleFactor": options.capture_scale,
                "mobile": false,
            }),
        )
        .await?;
    session
        .call(
            "Emulation.setEmulatedMedia",
            json!({
                "features": [{
                    "name": "prefers-color-scheme",
                    "value": options.color_scheme.clone(),
                }],
            }),
        )
        .await?;
    if options.bypass_csp {
        session
            .call("Page.setBypassCSP", json!({"enabled": true}))
            .await?;
    }
    let mut css = String::new();
    if let Some(extra) = &options.hide_css {
        css.push_str(extra);
        css.push('\n');
    }
    for selector in &options.hide_selectors {
        css.push_str(selector);
        css.push_str(" { display: none !important; }\n");
    }
    if !css.is_empty() {
        let source = format!(
            "(() => {{ const install = () => {{ const style = document.createElement('style'); style.setAttribute('data-conveyor-hide', '1'); style.textContent = {}; (document.head || document.documentElement).appendChild(style); }}; if (document.readyState === 'loading') {{ document.addEventListener('DOMContentLoaded', install); }} else {{ install(); }} }})()",
            js_string(&css)
        );
        session
            .call(
                "Page.addScriptToEvaluateOnNewDocument",
                json!({"source": source}),
            )
            .await?;
    }
    Ok(())
}

struct Capture {
    frames_dir: PathBuf,
    fps: u32,
    started: Instant,
    next_index: u64,
    scroll: Option<AutoScroll>,
    scroll_y: f64,
}

impl Capture {
    fn new(frames_dir: PathBuf, fps: u32, scroll: Option<AutoScroll>) -> Self {
        Self {
            frames_dir,
            fps,
            started: Instant::now(),
            next_index: 0,
            scroll,
            scroll_y: 0.0,
        }
    }

    fn elapsed_seconds(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// The encoded video's timestamp for the next captured frame.
    ///
    /// Marks must name a position in the written MP4, which is frames/fps. On a slow runner the
    /// wall clock outruns frame capture, so a wall-clock mark can fall past the end of the clip;
    /// the frame count is what the composition trims against.
    fn frame_seconds(&self) -> f64 {
        self.next_index as f64 / f64::from(self.fps)
    }

    async fn tick(
        &mut self,
        session: &mut Session,
        deadline: Instant,
    ) -> Result<(), CapabilityError> {
        if Instant::now() > deadline {
            return Err(deadline_error());
        }
        let elapsed = self.started.elapsed();
        let target = (elapsed.as_secs_f64() * f64::from(self.fps)).floor() as u64 + 1;
        let mut produced = 0;
        while self.next_index < target && produced < 60 {
            self.capture_one(session, deadline).await?;
            produced += 1;
        }
        Ok(())
    }

    async fn capture_one(
        &mut self,
        session: &mut Session,
        deadline: Instant,
    ) -> Result<(), CapabilityError> {
        if Instant::now() > deadline {
            return Err(deadline_error());
        }
        if let Some(scroll) = &self.scroll {
            let elapsed_ms = self.elapsed_seconds() * 1000.0;
            // Mirror the legacy virtual-time timeline: scroll at a fixed speed from
            // `start_delay_ms` until the page reaches its maximum (clamped in JS below), and
            // finish the scroll phase `end_delay_ms` before the capture deadline so the final
            // position is held for the end pause.
            let total_ms = deadline
                .saturating_duration_since(self.started)
                .as_secs_f64()
                * 1000.0;
            let scroll_end_ms = (total_ms - scroll.end_delay_ms as f64).max(0.0);
            let scroll_ms = elapsed_ms.min(scroll_end_ms);
            let start_delay = scroll.start_delay_ms as f64;
            let y = if scroll_ms > start_delay {
                (scroll_ms - start_delay) / 1000.0 * scroll.speed_px_per_second
            } else {
                0.0
            };
            let expression = format!(
                "(function(){{const max=Math.max(0, Math.max(document.documentElement?document.documentElement.scrollHeight:0, document.body?document.body.scrollHeight:0)-window.innerHeight); const y=Math.min({y:.3}, max); window.scrollTo(0, y); return window.scrollY||0;}})()"
            );
            if let Value::Number(value) = session.evaluate(&expression, "scroll").await?
                && let Some(offset) = value.as_f64()
            {
                self.scroll_y = offset;
            }
        }
        let path = self
            .frames_dir
            .join(format!("frame-{:05}.png", self.next_index));
        session.screenshot(&path).await?;
        self.next_index += 1;
        Ok(())
    }

    async fn sleep(
        &mut self,
        session: &mut Session,
        duration: Duration,
        deadline: Instant,
    ) -> Result<(), CapabilityError> {
        let end = Instant::now() + duration;
        loop {
            self.tick(session, deadline).await?;
            let now = Instant::now();
            if now >= end {
                break;
            }
            let remaining = end.saturating_duration_since(now);
            tokio::time::sleep(remaining.min(Duration::from_millis(40))).await;
        }
        self.tick(session, deadline).await
    }
}

fn deadline_error() -> CapabilityError {
    CapabilityError::Failed("the scripted recording exceeded duration_ms".to_string())
}

fn round_seconds(seconds: f64) -> f64 {
    (seconds * 1000.0).round() / 1000.0
}

async fn fill_or_type(
    session: &mut Session,
    capture: &mut Capture,
    css: &str,
    text: &str,
    delay_ms: u64,
    replace: bool,
    deadline: Instant,
) -> Result<(), CapabilityError> {
    let selector = js_string(css);
    let clear = if replace {
        "if (el.isContentEditable) { el.textContent = ''; } else { el.value = ''; } el.dispatchEvent(new Event('input', { bubbles: true }));"
    } else {
        ""
    };
    let script = format!(
        "(() => {{ const el = document.querySelector({selector}); if (!el) return false; el.focus(); {clear} if (!el.isContentEditable && typeof el.value === 'string') {{ try {{ el.setSelectionRange(el.value.length, el.value.length); }} catch (_) {{ /* email/number inputs reject selection ranges */ }} }} return true; }})()"
    );
    let focused = session.evaluate(&script, "fill").await?;
    if focused.as_bool() != Some(true) {
        return Err(CapabilityError::Failed(format!(
            "fill: no element matches the selector {css:?}"
        )));
    }
    if !text.is_empty() {
        if delay_ms > 0 {
            for ch in text.chars() {
                session
                    .call("Input.insertText", json!({"text": ch.to_string()}))
                    .await?;
                capture
                    .sleep(session, Duration::from_millis(delay_ms), deadline)
                    .await?;
            }
        } else {
            session
                .call("Input.insertText", json!({"text": text}))
                .await?;
        }
    }
    let _ = session
        .evaluate(
            "new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            "fill",
        )
        .await;
    Ok(())
}

async fn focus_element(
    session: &mut Session,
    css: &str,
    step: &str,
) -> Result<(), CapabilityError> {
    let selector = js_string(css);
    let script = format!(
        "(() => {{ const el = document.querySelector({selector}); if (!el) return false; el.focus(); return true; }})()"
    );
    let focused = session.evaluate(&script, step).await?;
    if focused.as_bool() != Some(true) {
        return Err(CapabilityError::Failed(format!(
            "{step}: no element matches the selector {css:?}"
        )));
    }
    Ok(())
}

async fn select_option(
    session: &mut Session,
    css: &str,
    value: &str,
) -> Result<(), CapabilityError> {
    let selector = js_string(css);
    let value = js_string(value);
    let script = format!(
        "(() => {{ const el = document.querySelector({selector}); if (!el) return false; el.value = {value}; el.dispatchEvent(new Event('input', {{ bubbles: true }})); el.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()"
    );
    let selected = session.evaluate(&script, "select").await?;
    if selected.as_bool() != Some(true) {
        return Err(CapabilityError::Failed(format!(
            "select: no element matches the selector {css:?}"
        )));
    }
    Ok(())
}

async fn press_key(session: &mut Session, key: &str) -> Result<(), CapabilityError> {
    let (code, key_code, text) = key_info(key);
    let mut down = json!({
        "type": "keyDown",
        "key": key,
        "code": code.clone(),
        "windowsVirtualKeyCode": key_code,
        "nativeVirtualKeyCode": key_code,
    });
    if let Some(text) = &text {
        down["text"] = json!(text);
    }
    session.call("Input.dispatchKeyEvent", down).await?;
    session
        .call(
            "Input.dispatchKeyEvent",
            json!({
                "type": "keyUp",
                "key": key,
                "code": code,
                "windowsVirtualKeyCode": key_code,
                "nativeVirtualKeyCode": key_code,
            }),
        )
        .await?;
    let _ = session
        .evaluate(
            "new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            "press",
        )
        .await;
    Ok(())
}

fn key_info(key: &str) -> (String, i64, Option<String>) {
    match key {
        "Enter" => ("Enter".to_string(), 13, Some("\r".to_string())),
        "Tab" => ("Tab".to_string(), 9, None),
        "Escape" => ("Escape".to_string(), 27, None),
        "Backspace" => ("Backspace".to_string(), 8, None),
        "Delete" => ("Delete".to_string(), 46, None),
        "ArrowUp" => ("ArrowUp".to_string(), 38, None),
        "ArrowDown" => ("ArrowDown".to_string(), 40, None),
        "ArrowLeft" => ("ArrowLeft".to_string(), 37, None),
        "ArrowRight" => ("ArrowRight".to_string(), 39, None),
        " " | "Space" => ("Space".to_string(), 32, Some(" ".to_string())),
        other => {
            let text = if other.chars().count() == 1 {
                Some(other.to_string())
            } else {
                None
            };
            (other.to_string(), 0, text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Capture;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    /// @verify=DV2-3.1 — a mark offset is the captured frame time, not wall-clock elapsed time.
    #[test]
    fn a_mark_points_at_the_captured_frame_time_not_the_wall_clock() {
        let capture = Capture {
            frames_dir: PathBuf::new(),
            fps: 30,
            started: Instant::now() - Duration::from_secs(30),
            next_index: 90,
            scroll: None,
            scroll_y: 0.0,
        };
        assert_eq!(capture.frame_seconds(), 3.0);
        assert!(capture.elapsed_seconds() >= 30.0);
    }
}
