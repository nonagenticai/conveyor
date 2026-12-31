#![forbid(unsafe_code)]
//! OpenAPI path and query parameters of an authored tool (#4605).
//!
//! [`Placement::import`] turns an operation's parameters into properties of the tool's closed
//! input schema and records where each one goes. [`Placement::request`] puts a validated input
//! back in those places.
//!
//! A value is untrusted: it comes from an agent or a caller. It may fill its own place and
//! nothing else, so the URL starts from the registered base, only its path and query are set,
//! and every byte outside `A-Za-z0-9-._~` is percent-encoded. Parameters never reach a header.
//!
//! How a value is written:
//!
//! * a string as it is, `true`/`false`, an integer in decimal digits, a decimal in its shortest
//!   plain notation without an exponent; a decimal of 2^53 or more is refused, because it may
//!   already have lost digits;
//! * an absent or null optional parameter is left out, and so is an empty optional array; an
//!   empty string in a query is sent as `name=`, and in a path it is refused;
//! * a `default` in the document stays visible in the input schema and is never sent for the
//!   caller: the destination applies it.
//!
//! What a call needs and the import does not carry, it refuses by name. Left out without a refusal
//! is what a client may leave out or what does not describe the call to the registered
//! destination: an optional header or cookie parameter, the header names OpenAPI reserves, the
//! tenant header the dispatcher sets, `servers`, `callbacks`, `links` and `webhooks`. The import
//! answer does not list them.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{closed_object, invalid};
use crate::ingest::{Expansion, TooLarge, VALUE_BYTES};
use crate::invoke::ActionError;

/// The longest URL a call with parameters may send, in bytes. RFC 9110 §4.1 asks every HTTP
/// implementation to support at least this much.
pub(super) const MAX_URL_BYTES: usize = 8000;

/// The input property that carries the JSON body when the operation also has parameters.
const BODY: &str = "body";

/// The refusal code of a parameter, or a path template, the import cannot carry.
const PARAMETER: &str = "openapi_parameter_unsupported";

/// Every integer below this magnitude has an exact `f64`.
const EXACT_F64: f64 = 9_007_199_254_740_992.0;

/// A refusal code and what it is about.
type Refusal = (&'static str, String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Location {
    Path,
    Query,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameter {
    name: String,
    #[serde(rename = "in")]
    location: Location,
    required: bool,
    /// An array is `a=1&a=2` when set and `a=1,2` when not.
    explode: bool,
}

/// Where each property of an operation's input goes on the request.
///
/// Present only on an operation that declares path or query parameters. Every other operation
/// keeps the document, the hash and the dispatch it had before parameters were supported.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Placement {
    parameters: Vec<Parameter>,
    /// The operation has a JSON body, carried as the `body` property.
    body: bool,
}

impl Placement {
    pub(super) fn parameter_count(&self) -> usize {
        self.parameters.len()
    }

    pub(super) fn has_body(&self) -> bool {
        self.body
    }

    /// The placement and input schema of an operation with path or query parameters, or `None`
    /// when it declares neither. `shared` is the parameter list of the path item; it and
    /// `operation` are already resolved.
    pub(super) fn import(
        shared: Option<&Value>,
        operation: &Value,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Option<(Self, Value)>, Refusal> {
        let mut parameters: Vec<Parameter> = Vec::new();
        let mut properties = Map::new();
        for declared in declared(shared, operation)? {
            let Some((parameter, schema)) = carried(declared)? else {
                continue;
            };
            let name = parameter.name.clone();
            if body.is_some() && name == BODY {
                return Err((
                    PARAMETER,
                    "a parameter named \"body\" beside a JSON body".to_owned(),
                ));
            }
            if properties.insert(name.clone(), schema).is_some() {
                return Err((PARAMETER, format!("two parameters named {name:?}")));
            }
            parameters.push(parameter);
        }
        check_template(path, &parameters)?;
        if parameters.is_empty() {
            // Without a placement these two methods send the whole body as a query.
            if matches!(method, "get" | "delete")
                && let Some(fault) = body.and_then(query_fault)
            {
                return Err(("openapi_request_body_unsupported", fault));
            }
            return Ok(None);
        }

        let mut required: Vec<String> = parameters
            .iter()
            .filter(|parameter| parameter.required)
            .map(|parameter| parameter.name.clone())
            .collect();
        if let Some(body) = body {
            if matches!(method, "get" | "delete") {
                return Err((
                    "openapi_request_body_unsupported",
                    "a request body beside parameters on this method".to_owned(),
                ));
            }
            properties.insert(BODY.to_owned(), body.clone());
            if operation.pointer("/requestBody/required") == Some(&Value::Bool(true)) {
                required.push(BODY.to_owned());
            }
        }
        let schema = json!({
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        });
        let placement = Self {
            parameters,
            body: body.is_some(),
        };
        Ok(Some((placement, schema)))
    }

    /// Whether the nested JSON body is a closed object, as a body on its own must be.
    pub(super) fn body_is_closed(&self, input_schema: &Value) -> bool {
        !self.body || closed_object(&input_schema["properties"][BODY])
    }

    /// The URL and JSON body of one call. `base` is the registered destination.
    ///
    /// The broker has already checked `arguments` against the input schema; the rules a wrong
    /// request could break are checked again here. No refusal repeats a value.
    pub(super) fn request(
        &self,
        base: &url::Url,
        template: &str,
        arguments: &Value,
    ) -> Result<(url::Url, Option<Value>), ActionError> {
        if !plain_base(base) {
            return Err(ActionError::new(
                500,
                "tool_misconfigured",
                "the registered URL carries a query or a fragment",
            ));
        }
        let mut path = format!("{}{template}", base.path().trim_end_matches('/'));
        let mut query: Vec<String> = Vec::new();
        // The URL holds every value, so it is too long as soon as the values are.
        let mut left = MAX_URL_BYTES;
        let mut fits = |bytes: usize| {
            left = left.checked_sub(bytes).ok_or_else(too_long)?;
            Ok::<(), ActionError>(())
        };
        for parameter in &self.parameters {
            let name = parameter.name.as_str();
            let value = arguments.get(name).filter(|value| !value.is_null());
            let empty = value.and_then(Value::as_array).is_some_and(Vec::is_empty);
            let Some(value) = value.filter(|_| !empty) else {
                if parameter.required {
                    return Err(invalid(name, "required", "this parameter needs a value"));
                }
                continue;
            };
            match (parameter.location, value) {
                (Location::Path, value) => {
                    let text = scalar(name, value)?;
                    if text.is_empty() || text.len() > MAX_URL_BYTES || hides_dot_segment(&text) {
                        return Err(invalid(
                            name,
                            "invalid_value",
                            format!(
                                "a path value is 1 to {MAX_URL_BYTES} bytes and holds no `.` or \
                                 `..` segment"
                            ),
                        ));
                    }
                    let text = encode(&text);
                    fits(text.len())?;
                    path = path.replace(&format!("{{{name}}}"), &text);
                }
                (Location::Query, Value::Array(items)) => {
                    let items = items
                        .iter()
                        .map(|item| {
                            let text = encode(&scalar(name, item)?);
                            fits(text.len() + if parameter.explode { name.len() } else { 1 })?;
                            Ok(text)
                        })
                        .collect::<Result<Vec<_>, ActionError>>()?;
                    let name = encode(name);
                    if parameter.explode {
                        query.extend(items.iter().map(|item| format!("{name}={item}")));
                    } else {
                        query.push(format!("{name}={}", items.join(",")));
                    }
                }
                (Location::Query, value) => {
                    let text = encode(&scalar(name, value)?);
                    fits(text.len())?;
                    query.push(format!("{}={text}", encode(name)));
                }
            }
        }

        let query = (!query.is_empty()).then(|| query.join("&"));
        let mut url = base.clone();
        url.set_path(&path);
        url.set_query(query.as_deref());
        // `set_path` normalises: a dot segment the template and a value form together, or a brace
        // left unfilled, would show up as a different path.
        if url.path() != path || url.query() != query.as_deref() {
            return Err(invalid(
                "input",
                "invalid_value",
                "the parameters do not form the path the document declares",
            ));
        }
        if url.as_str().len() > MAX_URL_BYTES {
            return Err(too_long());
        }
        let body = self.body.then(|| arguments.get(BODY).cloned()).flatten();
        Ok((url, body))
    }
}

/// What of a JSON body a query cannot carry, if anything: each property is one plain scalar, and
/// the body lists them itself. As with a query parameter, an optional one may be null and is
/// then left out.
fn query_fault(body: &Value) -> Option<String> {
    if ["anyOf", "oneOf", "allOf"]
        .iter()
        .any(|keyword| body.get(keyword).is_some())
    {
        return Some("a request body composed of other schemas on this method".to_owned());
    }
    let properties = body.get("properties").and_then(Value::as_object)?;
    let required = body.get("required").and_then(Value::as_array);
    let (name, _) = properties.iter().find(|(name, schema)| {
        let mut kinds = BTreeSet::new();
        let known = kinds_of(schema, &mut kinds);
        if !required.is_some_and(|required| required.iter().any(|entry| entry == name.as_str())) {
            kinds.remove("null");
        }
        !known || kinds != BTreeSet::from(["scalar"])
    })?;
    Some(format!(
        "the request body property {name:?} on this method: only a plain scalar is supported"
    ))
}

fn too_long() -> ActionError {
    invalid(
        "input",
        "too_long",
        format!("the parameters make a URL longer than {MAX_URL_BYTES} bytes"),
    )
}

/// A base URL that parameters can extend: nothing after its path.
pub(super) fn plain_base(base: &url::Url) -> bool {
    base.query().is_none() && base.fragment().is_none()
}

/// The operation's parameters, then the path item's that it does not override by name and place.
fn declared<'a>(
    shared: Option<&'a Value>,
    operation: &'a Value,
) -> Result<Vec<&'a Value>, Refusal> {
    let list = |parameters: Option<&'a Value>| -> Result<&'a [Value], Refusal> {
        match parameters {
            None => Ok(&[]),
            Some(Value::Array(parameters)) => Ok(parameters),
            Some(_) => Err((
                PARAMETER,
                "a parameter list that is not an array".to_owned(),
            )),
        }
    };
    let place = |parameter: &'a Value| {
        let text = |field: &str| parameter.get(field).and_then(Value::as_str);
        (text("name"), text("in"))
    };
    let own = list(operation.get("parameters"))?;
    let named: BTreeSet<_> = own.iter().map(place).collect();
    let inherited = list(shared)?
        .iter()
        .filter(|parameter| !named.contains(&place(parameter)));
    Ok(own.iter().chain(inherited).collect())
}

/// The parameter and its property schema, or `None` for one the document lets a client leave out.
fn carried(declared: &Value) -> Result<Option<(Parameter, Value)>, Refusal> {
    let text = |field: &str| declared.get(field).and_then(Value::as_str);
    let flag = |field: &str| declared.get(field).and_then(Value::as_bool);
    let name = text("name").unwrap_or_default();
    let place = text("in").unwrap_or_default();
    let refuse = |why: &str| Err((PARAMETER, format!("the {place} parameter {name:?}: {why}")));

    let location = match place {
        "path" => Location::Path,
        "query" => Location::Query,
        // OpenAPI ignores the three reserved header names, and the dispatcher sends the tenant.
        "header"
            if [
                crate::invoke::TENANT_HEADER,
                "Accept",
                "Authorization",
                "Content-Type",
            ]
            .iter()
            .any(|known| name.eq_ignore_ascii_case(known)) =>
        {
            return Ok(None);
        }
        "header" | "cookie" if flag("required") != Some(true) => return Ok(None),
        "header" | "cookie" => return refuse("it is required, and the import cannot send it"),
        _ => return refuse("its location is not supported"),
    };
    if name.is_empty() {
        return refuse("it has no name");
    }
    if flag("allowReserved") == Some(true) {
        return refuse("`allowReserved` is not supported");
    }
    let (style, explode) = match location {
        Location::Path => ("simple", false),
        Location::Query => ("form", true),
    };
    if declared.get("style").is_some_and(|given| given != style) {
        return refuse("its serialisation style is not supported");
    }
    let Some(schema) = declared.get("schema") else {
        return refuse("it declares no schema");
    };
    let mut schema = schema.clone();
    spell_null(&mut schema);
    let mut kinds = BTreeSet::new();
    let known = kinds_of(&schema, &mut kinds);
    let nullable = kinds.remove("null");
    let list = kinds.contains("list");
    if !known || kinds.len() != 1 || (list && location == Location::Path) {
        return refuse("only a scalar, or an array of scalars in a query, is supported");
    }
    let required = location == Location::Path || flag("required") == Some(true);
    if required && nullable {
        return refuse("it is required and may be null, which has no written form");
    }

    if let (Some(schema), Some(description)) = (schema.as_object_mut(), text("description")) {
        schema
            .entry("description")
            .or_insert_with(|| Value::String(description.to_owned()));
    }
    let parameter = Parameter {
        name: name.to_owned(),
        location,
        required,
        explode: flag("explode").unwrap_or(explode),
    };
    Ok(Some((parameter, schema)))
}

/// Writes OpenAPI 3.0's `nullable: true` as the `null` type of 3.1, which the input validator
/// reads. As in 3.0 it counts only beside a `type`.
fn spell_null(schema: &mut Value) {
    let Some(schema) = schema.as_object_mut() else {
        return;
    };
    if schema.contains_key("type") && schema.get("nullable") == Some(&Value::Bool(true)) {
        schema.remove("nullable");
        let mut types = match schema.remove("type") {
            Some(Value::Array(types)) => types,
            single => single.into_iter().collect(),
        };
        if !types.iter().any(|kind| kind == "null") {
            types.push(json!("null"));
        }
        schema.insert("type".to_owned(), Value::Array(types));
    }
    for keyword in ["anyOf", "oneOf"] {
        if let Some(branches) = schema.get_mut(keyword).and_then(Value::as_array_mut) {
            branches.iter_mut().for_each(spell_null);
        }
    }
    if let Some(items) = schema.get_mut("items") {
        spell_null(items);
    }
}

/// Collects what a schema admits: `null`, `scalar` or `list`. False when it admits anything else
/// or does not say.
fn kinds_of(schema: &Value, kinds: &mut BTreeSet<&'static str>) -> bool {
    // The input validator reads `anyOf`, then `oneOf`, then `type`; so does this.
    for keyword in ["anyOf", "oneOf"] {
        if let Some(branches) = schema.get(keyword).and_then(Value::as_array) {
            return branches.iter().all(|branch| kinds_of(branch, kinds));
        }
    }
    let types = match schema.get("type") {
        Some(Value::Array(types)) => types.as_slice(),
        Some(single) => std::slice::from_ref(single),
        None => return false,
    };
    let mut items_known = false;
    types.iter().all(|kind| {
        let kind = match kind.as_str() {
            // A type list may repeat itself; the items are read once.
            Some("array") if items_known => "list",
            Some("null") => "null",
            Some("string" | "integer" | "number" | "boolean") => "scalar",
            Some("array") => {
                let mut items = BTreeSet::new();
                let known = schema
                    .get("items")
                    .is_some_and(|schema| kinds_of(schema, &mut items));
                if !known || items != BTreeSet::from(["scalar"]) {
                    return false;
                }
                items_known = true;
                "list"
            }
            _ => return false,
        };
        kinds.insert(kind);
        true
    })
}

/// Why the path of a stored operation cannot be called, if it cannot. A draft is written by hand
/// or by an earlier version as well as by the import, so the publication gate asks again.
pub(super) fn path_fault(path: &str, placement: Option<&Placement>) -> Option<String> {
    let parameters = placement.map_or(&[][..], |placement| &placement.parameters);
    let (_, fault) = check_template(path, parameters).err()?;
    Some(fault)
}

/// The path template begins with a slash and holds no dot segment, so it extends the path of the
/// base URL and nothing in front of it. It fits in a URL, names each path parameter exactly once
/// and holds nothing a URL would rewrite beside one.
fn check_template(path: &str, parameters: &[Parameter]) -> Result<(), Refusal> {
    let refuse = |why: &str| Err((PARAMETER, format!("the path template {why}")));
    if !path.starts_with('/') {
        return refuse("does not begin with a slash");
    }
    if path.len() > MAX_URL_BYTES {
        return refuse(&format!("is longer than {MAX_URL_BYTES} bytes"));
    }
    let mut literals = path.to_owned();
    for parameter in parameters {
        if parameter.location == Location::Path {
            let field = format!("{{{}}}", parameter.name);
            if parameter.name.contains(['{', '}', '/']) || path.matches(&field).count() != 1 {
                return refuse(&format!("does not name {:?} exactly once", parameter.name));
            }
            literals = literals.replace(&field, "x");
        }
    }
    if literals.contains(['{', '}']) {
        return refuse("names a parameter the operation does not declare");
    }
    let plain = |ch: char| ch.is_ascii_alphanumeric() || "-._~:@!$&'()*+,;=/".contains(ch);
    if !parameters.is_empty() && !literals.chars().all(plain) {
        return refuse("holds a character a URL would rewrite");
    }
    // A URL parser drops tabs and line ends, and a query or a fragment has no segments.
    let segments = literals.split(['?', '#']).next().unwrap_or_default();
    if hides_dot_segment(&segments.replace(['\t', '\r', '\n'], "")) {
        return refuse("holds a dot segment a URL would rewrite");
    }
    Ok(())
}

/// The text of a scalar, before it is percent-encoded.
fn scalar(name: &str, value: &Value) -> Result<String, ActionError> {
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Bool(flag) => Ok(flag.to_string()),
        Value::Number(number) if number.is_i64() || number.is_u64() => Ok(number.to_string()),
        Value::Number(number) => match number.as_f64() {
            Some(decimal) if decimal.abs() < EXACT_F64 => Ok(decimal.to_string()),
            _ => Err(invalid(
                name,
                "invalid_value",
                "the number is too large to be written exactly",
            )),
        },
        _ => Err(invalid(name, "invalid_type", "expected a scalar value")),
    }
}

/// Percent-encodes every byte outside RFC 3986's unreserved set.
fn encode(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Whether a segment is `.` or `..`. `\` separates like `/`, and `;` ends a segment's name,
/// because some servers read them so.
fn dot_segment(path: &str) -> bool {
    path.split(['/', '\\'])
        .any(|segment| matches!(segment.split(';').next(), Some("." | "..")))
}

/// Whether a value holds a dot segment, in plain text or under any number of percent-encodings.
///
/// The value is decoded until nothing is left to decode. A decoded byte can complete another
/// encoding, so the end is read again after each one. Every decoding takes two bytes away, so
/// the work is bounded by the length of the value. A `.`, `/`, `\` or `;` is never part of an
/// encoding, so a segment that appears on the way is still there at the end.
fn hides_dot_segment(value: &str) -> bool {
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let mut decoded: Vec<u8> = Vec::with_capacity(value.len());
    for byte in value.bytes() {
        decoded.push(byte);
        while let [.., b'%', high, low] = decoded[..]
            && let (Some(high), Some(low)) = (digit(high), digit(low))
            && let Ok(plain) = u8::try_from(high * 16 + low)
        {
            decoded.truncate(decoded.len() - 3);
            decoded.push(plain);
        }
    }
    dot_segment(&String::from_utf8_lossy(&decoded))
}

/// Whether the URL of a call stays below the path of the registered URL.
pub(super) fn stays_below(base: &url::Url, url: &url::Url) -> bool {
    let inside = url
        .path()
        .strip_prefix(base.path().trim_end_matches('/'))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    inside && !hides_dot_segment(url.path())
}

/// What a call could not meet of a `security` list, if anything.
///
/// Conveyor sends one bearer token. A requirement list offers alternatives, so one that needs
/// nothing more than a bearer is enough.
/// Every alternative and every scheme it names counts against the document's bound.
pub(super) fn unmet_security(
    declared: &Value,
    document: &Value,
    expansion: &mut Expansion,
) -> Result<Option<String>, TooLarge> {
    let unreadable = || Some("an unreadable security requirement".to_owned());
    let Some(alternatives) = declared.as_array() else {
        return Ok(unreadable());
    };
    let mut unmet = None;
    for alternative in alternatives {
        expansion.take(VALUE_BYTES)?;
        let mut refused = None;
        if let Some(schemes) = alternative.as_object() {
            for name in schemes.keys() {
                refused = unmet_scheme(document, name, expansion)?;
                if refused.is_some() {
                    break;
                }
            }
        } else {
            refused = unreadable();
        }
        // A bearer satisfies this alternative, and one is enough.
        let Some(refused) = refused else {
            return Ok(None);
        };
        unmet.get_or_insert(refused);
    }
    Ok(unmet)
}

fn unmet_scheme(
    document: &Value,
    name: &str,
    expansion: &mut Expansion,
) -> Result<Option<String>, TooLarge> {
    expansion.take(VALUE_BYTES + name.len())?;
    let scheme = document
        .pointer("/components/securitySchemes")
        .and_then(|schemes| schemes.get(name));
    let scheme = match scheme {
        Some(scheme) => crate::ingest::follow(scheme, document, expansion)?,
        None => &Value::Null,
    };
    let text = |field: &str| {
        scheme
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    // The answer repeats these.
    expansion.take(text("type").len() + text("scheme").len() + text("in").len())?;
    let kind = match text("type") {
        "oauth2" | "openIdConnect" => return Ok(None),
        "http" if text("scheme").eq_ignore_ascii_case("bearer") => return Ok(None),
        "http" => format!("HTTP {}", text("scheme")),
        "apiKey" => format!("apiKey in {}", text("in")),
        "" => "undeclared".to_owned(),
        other => other.to_owned(),
    };
    Ok(Some(format!("the {kind} security scheme {name:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `GET /items` declaring exactly `parameters`.
    fn import(path: &str, parameters: Value) -> Result<Option<(Placement, Value)>, Refusal> {
        let operation = json!({"parameters": parameters});
        Placement::import(None, &operation, "get", path, None)
    }

    fn query(schema: Value) -> Value {
        json!({"name": "q", "in": "query", "schema": schema})
    }

    #[test]
    fn a_parameter_the_import_cannot_carry_is_refused() {
        let text = json!({"type": "string"});
        let with = |field: &str, value: Value| {
            let mut parameter = query(text.clone());
            parameter[field] = value;
            json!([parameter])
        };
        let id = json!({"name": "id", "in": "path", "required": true, "schema": text});
        for (path, parameters) in [
            ("/items", with("style", json!("deepObject"))),
            ("/items", with("style", json!("pipeDelimited"))),
            ("/items", with("style", json!("spaceDelimited"))),
            ("/items", with("allowReserved", json!(true))),
            ("/items", with("in", json!("querystring"))),
            ("/items", with("name", json!(""))),
            ("/items", json!([query(json!({"type": "object"}))])),
            ("/items", json!([query(json!({}))])),
            ("/items", json!([query(json!({"type": "array"}))])),
            (
                "/items",
                json!([query(json!({"type": "array", "items": {"type": "object"}}))]),
            ),
            (
                "/items",
                json!([{"name": "q", "in": "query", "content": {"application/json": {}}}]),
            ),
            (
                "/items",
                json!([{"name": "q", "in": "query", "required": true,
                        "schema": {"type": ["string", "null"]}}]),
            ),
            ("/items", json!({"q": "not a list"})),
            (
                "/items/{id}",
                json!([{"name": "id", "in": "path", "required": true,
                        "schema": {"type": "array", "items": {"type": "string"}}}]),
            ),
            (
                "/items/{id}",
                json!([{"name": "id", "in": "path", "required": true, "style": "label",
                        "schema": {"type": "string"}}]),
            ),
            // One name in two places would be one input property.
            (
                "/items/{id}",
                json!([id, {"name": "id", "in": "query", "schema": {"type": "string"}}]),
            ),
            // The template and its parameters disagree.
            ("/items/{id}", json!([])),
            ("/items", json!([id])),
            ("/items/{id}/{id}", json!([id])),
            // The template itself would steer the URL.
            ("/items/{id}?admin=true", json!([id])),
            ("/items/{id}#x", json!([id])),
            ("/a/../{id}", json!([id])),
            ("/a%2e/{id}", json!([id])),
            ("items/{id}", json!([id])),
            ("items", json!([])),
            ("", json!([])),
            ("/../items", json!([])),
            ("/items/%2E%252e/x", json!([])),
            ("/items/.\t./x", json!([])),
            ("/items\\..\\x?q=1", json!([])),
        ] {
            let refused = import(path, parameters.clone());
            assert!(
                matches!(&refused, Err((PARAMETER, _))),
                "{path} {parameters}: {refused:?}"
            );
        }
    }

    #[test]
    fn a_body_that_would_be_shadowed_or_never_sent_is_refused() {
        let body = json!({"type": "object", "properties": {}, "additionalProperties": false});
        let named = |name: &str| json!({"parameters": [{"name": name, "in": "query", "schema": {"type": "string"}}]});
        let import = |name: &str, method: &str, body: Option<&Value>| {
            Placement::import(None, &named(name), method, "/items", body)
        };
        let code = |result: Result<_, Refusal>| result.err().map(|(code, _)| code);

        assert_eq!(code(import("body", "post", Some(&body))), Some(PARAMETER));
        for method in ["get", "delete"] {
            assert_eq!(
                code(import("q", method, Some(&body))),
                Some("openapi_request_body_unsupported")
            );
        }
        // Without a JSON body the name is free.
        assert_eq!(code(import("body", "post", None)), None);

        // A nested body is held to the same rule as a body on its own.
        for (schema, closed) in [(body.clone(), true), (json!({"type": "object"}), false)] {
            let (placement, input) = import("q", "post", Some(&schema))
                .expect("imports")
                .expect("has a placement");
            assert_eq!(placement.body_is_closed(&input), closed, "{input}");
        }
    }

    #[test]
    fn a_scalar_is_written_exactly_or_refused() {
        for (value, text) in [
            (json!("a b"), "a b"),
            (json!(""), ""),
            (json!(true), "true"),
            (json!(false), "false"),
            (json!(-7), "-7"),
            (json!(i64::MIN), "-9223372036854775808"),
            (json!(u64::MAX), "18446744073709551615"),
            (json!(0.1), "0.1"),
            (json!(5.0), "5"),
            (json!(1e-7), "0.0000001"),
            (json!(-1234.5), "-1234.5"),
        ] {
            assert_eq!(scalar("q", &value).expect("written"), text, "{value}");
        }
        for value in [
            // One more than u64::MAX already lost digits when it was parsed.
            serde_json::from_str("18446744073709551616").expect("a number"),
            json!(1e300),
            Value::Null,
            json!([1]),
            json!({"a": 1}),
        ] {
            assert!(scalar("q", &value).is_err(), "{value}");
        }
    }

    #[test]
    fn a_dot_segment_is_found_under_any_encoding() {
        for value in [
            ".",
            "..",
            "../x",
            "x/..",
            "x/./y",
            "..\\x",
            "x\\..",
            "%2e%2e",
            "%2E.",
            "..%2Fx",
            "x%5C..",
            "%252e%252e",
            "%25252e",
            "..;x",
            "..%3Bx",
        ] {
            assert!(hides_dot_segment(value), "{value}");
        }
        for value in [
            "a.b", "...", "..a", "1.2.3", "a/b", "%", "%2", "%zz", "a..b", "",
        ] {
            assert!(!hides_dot_segment(value), "{value}");
        }
    }

    /// @verify=OAPAR.22
    #[test]
    fn a_dot_segment_is_found_when_one_encoding_completes_another() {
        for value in [
            "%%32e",
            "%2%65",
            "x/%%32%65%%32%65/y",
            "%%35c.",
            "a%%32f..",
            "%25%32%65",
        ] {
            assert!(hides_dot_segment(value), "{value}");
        }
        for value in ["%%32", "%2%6", "%%33e", "a%%32eb", "%41.", "%c3%a9"] {
            assert!(!hides_dot_segment(value), "{value}");
        }
        assert!(import("/items/%%32e/x", json!([])).is_err());
    }

    /// @verify=OAPAR.23
    #[test]
    fn a_nullable_parameter_is_read_like_a_null_type() {
        let declare = |place: &str, required: bool, schema: &Value| {
            let path = if place == "path" {
                "/items/{q}"
            } else {
                "/items"
            };
            import(
                path,
                json!([{"name": "q", "in": place, "required": required, "schema": schema}]),
            )
        };
        let nullable = json!({"type": "string", "nullable": true});
        for (place, required, schema) in [
            ("query", true, nullable.clone()),
            ("path", true, nullable.clone()),
            (
                "query",
                true,
                json!({"anyOf": [nullable, {"type": "integer"}]}),
            ),
            ("query", false, json!({"type": "array", "items": nullable})),
        ] {
            let refused = declare(place, required, &schema);
            assert!(
                matches!(&refused, Err((PARAMETER, _))),
                "{place} {schema}: {refused:?}"
            );
        }
        // An optional one imports, and its input may be null.
        let not_nullable = json!({"type": "string", "nullable": false});
        for (schema, stored) in [
            (&nullable, &json!({"type": ["string", "null"]})),
            (&not_nullable, &not_nullable),
        ] {
            let (_, input) = declare("query", false, schema)
                .expect("imports")
                .expect("has a placement");
            assert_eq!(&input["properties"]["q"], stored);
        }
    }

    /// @verify=OAPAR.19
    #[test]
    fn a_body_sent_as_a_query_holds_only_plain_scalars() {
        let body = |properties: Value| json!({"type": "object", "properties": properties, "additionalProperties": false});
        let text = json!({"type": "string"});
        let import = |method: &str, body: &Value| {
            Placement::import(None, &json!({}), method, "/items", Some(body))
        };
        let mut composed = body(json!({}));
        composed["anyOf"] = json!([body(json!({"tags": {"type": "array", "items": text}}))]);
        let nullable = body(json!({"name": {"type": ["string", "null"]}}));
        let either = body(json!({"name": {"anyOf": [text, {"type": "null"}]}}));
        let needed = |body: &Value| {
            let mut body = body.clone();
            body["required"] = json!(["name"]);
            body
        };
        for refused in [
            body(json!({"name": text, "tags": {"type": "array", "items": text}})),
            body(json!({"filter": {"type": "object"}})),
            body(json!({"any": {}})),
            body(json!({"nothing": {"type": "null"}})),
            needed(&nullable),
            needed(&either),
            composed,
        ] {
            for method in ["get", "delete"] {
                let answer = import(method, &refused);
                assert!(
                    matches!(&answer, Err(("openapi_request_body_unsupported", _))),
                    "{method} {refused}: {answer:?}"
                );
            }
            // Another method sends the body as JSON.
            assert!(matches!(import("post", &refused), Ok(None)), "{refused}");
        }
        let plain = body(json!({"name": text, "n": {"type": "integer"}}));
        for method in ["get", "delete"] {
            assert!(matches!(import(method, &plain), Ok(None)), "{method}");
            // An optional property may be null, like an optional query parameter.
            for optional in [&nullable, &either] {
                assert!(
                    matches!(import(method, optional), Ok(None)),
                    "{method} {optional}"
                );
            }
        }
    }

    #[test]
    fn a_dot_segment_the_template_completes_is_refused() {
        let base = url::Url::parse("https://api.example.com/v2").expect("a base");
        let parameters = json!([
            {"name": "a", "in": "path", "required": true, "schema": {"type": "string"}}
        ]);
        let (placement, _) = import("/x/.{a}/y", parameters)
            .expect("imports")
            .expect("has a placement");
        let place = |value: &str| placement.request(&base, "/x/.{a}/y", &json!({"a": value}));
        let (url, body) = place("b").expect("an ordinary value");
        assert_eq!(url.as_str(), "https://api.example.com/v2/x/.b/y");
        assert!(body.is_none());
        assert!(place(".").is_err());

        // A registered base with a query is refused at the call as it is at the import.
        let base = url::Url::parse("https://api.example.com/v2?key=1").expect("a base");
        let refused = placement.request(&base, "/x/.{a}/y", &json!({"a": "b"}));
        assert_eq!(refused.expect_err("a base with a query").status, 500);
    }

    #[test]
    fn a_security_scheme_conveyor_cannot_apply_is_named() {
        let document = json!({"components": {"securitySchemes": {
            "bearer": {"type": "http", "scheme": "Bearer"},
            "oauth": {"type": "oauth2"},
            "basic": {"type": "http", "scheme": "basic"},
            "query_key": {"type": "apiKey", "in": "query", "name": "key"},
            "header_key": {"type": "apiKey", "in": "header", "name": "X-Key"},
            "cookie_key": {"type": "apiKey", "in": "cookie", "name": "key"},
            "tls": {"type": "mutualTLS"},
            "linked": {"$ref": "#/components/securitySchemes/query_key"}
        }}});
        let unmet = |security: Value| {
            unmet_security(&security, &document, &mut Expansion::new()).expect("within the bound")
        };

        for (scheme, named) in [
            ("query_key", "apiKey in query"),
            ("header_key", "apiKey in header"),
            ("cookie_key", "apiKey in cookie"),
            ("linked", "apiKey in query"),
            ("basic", "HTTP basic"),
            ("tls", "mutualTLS"),
            ("absent", "undeclared"),
        ] {
            let refused = unmet(json!([{scheme: []}])).expect("unmet");
            assert!(refused.contains(named), "{scheme}: {refused}");
            // Needed together with a bearer, it is still unmet.
            assert!(unmet(json!([{scheme: [], "bearer": []}])).is_some());
            // As an alternative to a bearer, or to nothing, it is not needed.
            assert!(unmet(json!([{scheme: []}, {"bearer": []}])).is_none());
            assert!(unmet(json!([{scheme: []}, {}])).is_none());
        }
        assert!(unmet(json!([{"bearer": []}])).is_none());
        assert!(unmet(json!([{"oauth": ["read"]}])).is_none());
        assert!(unmet(json!([])).is_none());
        assert!(unmet(json!({"bearer": []})).is_some());
    }
}
