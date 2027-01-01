//! The reserved `_version` member: how an action declares it and when a sent value is unusable.
//!
//! CONTRACT §3 requires `If-Match` for an edit and §6 lets a caller without headers (MCP, the
//! copilot, a workflow step) send the same value as the reserved input member `_version`. An
//! action that reads the precondition says so once, in its `#[action]` attribute
//! (`precondition = "version"`), and every projection of its input schema — the MCP tool, the
//! OpenAPI operation, `actions.describe`, the copilot tool — then carries the member.
//!
//! The member is never listed in `required`: an HTTP caller may send `If-Match` instead, and the
//! engine removes `_version` before it validates the input. Its absence stays the guard's `412`
//! with the current representation, not a `422`.

use schemars::Schema;
use serde_json::{Map, Value, json};

use crate::invoke::{ActionError, Precondition};
use crate::spec::FieldError;

/// The reserved input member (CONTRACT §6).
pub const MEMBER: &str = "_version";

/// What the `precondition` key of `#[action]` declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declared {
    /// `"version"`: the action replaces a versioned row and always needs its version.
    Version,
    /// `"version_on_replace"`: needed only when the record already exists.
    VersionOnReplace,
    /// `"version_optional"`: the action checks a version when the caller sends one.
    VersionOptional,
    /// `"etag"`: the row has no version column; the precondition is an opaque string.
    Etag,
}

impl Declared {
    /// The member's own schema.
    fn member(self) -> Value {
        match self {
            Declared::Version => integer(
                "The row's current version, as a JSON integer (not a string). Required unless \
                 the request carries `If-Match`. Read the row first and send the version it \
                 returns.",
            ),
            Declared::VersionOnReplace => integer(
                "The row's current version, as a JSON integer (not a string). Needed only when \
                 the record already exists (for example a card that already has a spec): send \
                 that record's own version, not its parent's. Leave it out on the first write.",
            ),
            Declared::VersionOptional => integer(
                "The row's current version, as a JSON integer (not a string). Optional: when it \
                 is sent, the call is refused if the row has moved to another version.",
            ),
            Declared::Etag => json!({
                "type": "string",
                "description": "The row's current ETag, as an opaque JSON string. Required \
                                unless the request carries `If-Match`. Send it exactly as it \
                                was read.",
            }),
        }
    }
}

fn integer(description: &str) -> Value {
    json!({"type": "integer", "minimum": 1, "description": description})
}

/// Add the declared `_version` member to an action's input schema.
pub fn declare(mut schema: Schema, declared: Declared) -> Schema {
    let properties = schema
        .ensure_object()
        .entry("properties")
        .or_insert_with(|| Value::Object(Map::new()));
    if let Some(properties) = properties.as_object_mut() {
        properties.insert(MEMBER.to_owned(), declared.member());
    }
    schema
}

/// Refuse a precondition that was sent but cannot be the type the action declares.
///
/// `input` is the schema the action serves, `sent` the `_version` member as it arrived, `header`
/// the parsed `If-Match`. JSON `null` counts as not sent. A string is never converted to a row
/// version, not even `"1"`: a string is an opaque ETag by contract, and the declared type is
/// integer. An action that declares no `_version` keeps the engine's previous behaviour.
pub fn check_usable(
    action: &str,
    input: &Value,
    sent: Option<&Value>,
    header: Option<&Precondition>,
) -> Result<(), ActionError> {
    let declared = input
        .get("properties")
        .and_then(|properties| properties.get(MEMBER))
        .and_then(|member| member.get("type"))
        .and_then(Value::as_str);
    let sent = sent.filter(|value| !value.is_null());
    match declared {
        Some("integer") => {
            if let Some(value) = sent
                && value.as_i64().is_none_or(|version| version < 1)
            {
                return Err(unusable(
                    action,
                    "`_version` must be a JSON integer of 1 or higher",
                    &describe(value),
                ));
            }
            match header {
                Some(Precondition::Tag(_)) => Err(unusable(
                    action,
                    "`If-Match` must be a version number of 1 or higher",
                    "an opaque ETag",
                )),
                Some(Precondition::Version(version)) if *version < 1 => Err(unusable(
                    action,
                    "`If-Match` must be a version number of 1 or higher",
                    &version.to_string(),
                )),
                _ => Ok(()),
            }
        }
        Some("string") => match sent {
            Some(value) if !value.is_string() => Err(unusable(
                action,
                "`_version` must be a JSON string, the row's ETag",
                &describe(value),
            )),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// The refusal of a received but unusable precondition: a `412` like every failed precondition.
fn unusable(action: &str, rule: &str, got: &str) -> ActionError {
    let detail = format!("{action}: a version was received but cannot be used: {rule}, got {got}");
    ActionError::precondition(detail.clone()).with_errors(vec![FieldError {
        field: MEMBER.to_owned(),
        code: "invalid_type".to_owned(),
        detail,
    }])
}

/// The sent value for the message: a number in full, any other value by its JSON type only.
fn describe(value: &Value) -> String {
    match value {
        Value::Number(number) => number.to_string(),
        Value::String(_) => "a JSON string".to_owned(),
        Value::Bool(_) => "a JSON boolean".to_owned(),
        Value::Array(_) => "a JSON array".to_owned(),
        Value::Object(_) => "a JSON object".to_owned(),
        Value::Null => "JSON null".to_owned(),
    }
}
