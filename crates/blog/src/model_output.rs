#![forbid(unsafe_code)]
//! Strict extraction of one JSON value from local-LLM model text.
//!
//! Local models wrap a JSON answer in prose or a fenced markdown block, and prose often carries
//! bracketed citations such as `[1]`. This is the one shared extractor every blog model-output
//! consumer uses; it accepts pure JSON, a fenced `json`/unlabelled block, or one unambiguous JSON
//! object (or array of objects) surrounded by prose while ignoring incidental prose JSON. It never
//! recovers a nested fragment from malformed outer JSON and never returns a scalar as the answer.

use serde_json::Value;

/// Why model text did not yield one structured JSON value (an object or an array of objects).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModelJsonError {
    /// No balanced JSON object or array exists in the text.
    #[error("no JSON object or array found in the model output")]
    Missing,
    /// A JSON-looking candidate did not parse.
    #[error("the JSON text is malformed: {0}")]
    Malformed(String),
    /// The JSON found was a scalar or an array of non-objects.
    #[error("the JSON is not a JSON object or an array of objects")]
    NotStructured,
    /// The extracted structured value was an array of objects where an object was required.
    #[error("the JSON value is not a JSON object")]
    NotObject,
    /// More than one structured JSON candidate was present, so the answer is ambiguous.
    #[error("found more than one candidate JSON value in the model output")]
    Ambiguous,
}

/// Whether `value` is a shape a model answer may carry: an object, or a non-empty array of objects.
fn is_structured(value: &Value) -> bool {
    match value {
        Value::Object(_) => true,
        Value::Array(items) => !items.is_empty() && items.iter().all(Value::is_object),
        _ => false,
    }
}

/// The bodies of fenced markdown code blocks tagged `json` or with no language tag.
fn fenced_json_blocks(text: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let Some(end) = after.find("```") else {
            break;
        };
        let inner = &after[..end];
        let trimmed = inner.trim_start();
        if trimmed.is_empty() {
            blocks.push("");
        } else {
            let (tag, rest_body) = match trimmed.find(char::is_whitespace) {
                Some(pos) => (&trimmed[..pos], trimmed[pos..].trim()),
                None => (trimmed, ""),
            };
            let tag_like = tag
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '+'));
            if tag_like {
                // A language tag: accept `json` (either case) and nothing else.
                if tag.eq_ignore_ascii_case("json") {
                    blocks.push(rest_body);
                }
            } else {
                // No language tag: the fence body starts with the JSON itself.
                blocks.push(trimmed.trim_end());
            }
        }
        rest = &after[end + 3..];
    }
    blocks
}

/// The index of the closing brace/bracket for a JSON value starting at `start`.
fn json_value_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut closers: Vec<u8> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for (offset, &byte) in bytes[start..].iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => closers.push(b'}'),
            b'[' => closers.push(b']'),
            b'}' | b']' => {
                if closers.pop() != Some(byte) {
                    return None;
                }
                if closers.is_empty() {
                    return Some(start + offset);
                }
            }
            _ => {}
        }
    }
    None
}

/// Every balanced `{...}`/`[...]` candidate in the text, including candidates surrounded by prose.
fn json_slices(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut slices = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if matches!(bytes[index], b'{' | b'[') {
            // An opener with no matching closer is malformed outer JSON; do not descend inside it
            // to recover a nested fragment as if it were the whole answer.
            let Some(end) = json_value_end(bytes, index) else {
                break;
            };
            slices.push(&text[index..=end]);
            index = end + 1;
        } else {
            index += 1;
        }
    }
    slices
}

/// The text with every fenced code block replaced by whitespace, so the surrounding-prose scan
/// never counts a fenced value twice or picks incidental JSON out of a non-JSON code fence.
fn text_outside_fences(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("```") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 3..];
        let Some(end) = after.find("```") else {
            // An unclosed fence is not a fence; ignore the trailing text so its contents are not
            // recovered as an answer.
            return out;
        };
        let fenced = &rest[start..start + 3 + end + 3];
        for ch in fenced.chars() {
            out.push(if ch == '\n' { '\n' } else { ' ' });
        }
        rest = &after[end + 3..];
    }
    out.push_str(rest);
    out
}

/// One unambiguous structured candidate; more than one is ambiguous.
fn select_candidate(mut candidates: Vec<Value>) -> Result<Value, ModelJsonError> {
    match candidates.len() {
        0 => Err(ModelJsonError::Missing),
        1 => Ok(candidates.pop().expect("one candidate")),
        _ => Err(ModelJsonError::Ambiguous),
    }
}

/// Extract one structured JSON value (an object or a non-empty array of objects) from model text.
///
/// Supported wrappers, in precedence order: pure JSON; a fenced `json` or unlabelled block; one
/// balanced JSON object/array of objects in prose (incidental citations such as `[1]` are
/// ignored). Malformed, ambiguous, scalar and non-object candidates are typed errors.
pub fn extract_json(text: &str) -> Result<Value, ModelJsonError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(ModelJsonError::Missing);
    }
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        return if is_structured(&value) {
            Ok(value)
        } else {
            Err(ModelJsonError::NotStructured)
        };
    }

    let mut fenced_values = Vec::new();
    let mut fenced_error: Option<String> = None;
    let mut non_structured = false;
    for block in fenced_json_blocks(trimmed) {
        if block.is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(block) {
            Ok(value) if is_structured(&value) => fenced_values.push(value),
            Ok(_) => non_structured = true,
            Err(error) => {
                if fenced_error.is_none() {
                    fenced_error = Some(error.to_string());
                }
            }
        }
    }

    let mut surrounding_values = Vec::new();
    let mut malformed: Option<String> = None;
    let outside = text_outside_fences(trimmed);
    for slice in json_slices(&outside) {
        match serde_json::from_str::<Value>(slice) {
            Ok(value) if is_structured(&value) => surrounding_values.push(value),
            Ok(_) => non_structured = true,
            Err(error) => {
                if slice.starts_with('[') {
                    // A bracketed prose citation such as `[1]` or `[Smith 2020]` is incidental,
                    // not a malformed JSON answer; ignore it like a parsed `[1]`. Malformed JSON
                    // inside a fence was already recorded as `fenced_error`.
                    non_structured = true;
                } else if malformed.is_none() {
                    malformed = Some(error.to_string());
                }
            }
        }
    }
    if let Some(error) = malformed.or(fenced_error) {
        return Err(ModelJsonError::Malformed(error));
    }
    let mut structured = fenced_values;
    structured.extend(surrounding_values);
    if !structured.is_empty() {
        return select_candidate(structured);
    }
    if non_structured {
        return Err(ModelJsonError::NotStructured);
    }
    Err(ModelJsonError::Missing)
}

/// Extract one JSON object from model text (an array of objects is refused [`ModelJsonError::NotObject`]).
pub fn extract_json_object(text: &str) -> Result<Value, ModelJsonError> {
    match extract_json(text)? {
        value @ Value::Object(_) => Ok(value),
        _ => Err(ModelJsonError::NotObject),
    }
}

/// Parse pure JSON text (no prose or fence) and deserialize it to `T`.
///
/// Used for the legacy typed-unit-variant shape (a JSON scalar such as `Attempt::Passed`'s
/// `"Passed"`) after the strict structured extractor has refused. Invalid JSON and shapes that
/// do not deserialize to `T` return `None`; prose never parses as JSON here.
pub fn parse_pure_json<T: serde::de::DeserializeOwned>(text: &str) -> Option<T> {
    let value: Value = serde_json::from_str(text.trim()).ok()?;
    serde_json::from_value(value).ok()
}
