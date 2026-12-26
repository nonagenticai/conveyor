#![forbid(unsafe_code)]
//! Validation for one A2UI 1.0 surface document.
//!
//! An emitted document that fails any rule here is dropped with a warning (see
//! [`crate::surface::emit`]): a UI bug must never fail a turn. The rules enforced are:
//!
//! * the document is a JSON object with `version = "1.0"`;
//! * the serialized document is at most 64 KiB;
//! * exactly one envelope of `createSurface`, `updateComponents` or `updateDataModel`
//!   (`deleteSurface` is refused by the validator);
//! * every envelope names a non-empty `surfaceId`;
//! * a document carries at most 64 components;
//! * every component is reachable from the `root` component (no orphan components);
//! * `createSurface` names the Basic Catalog (`catalogId`), carries the canonical metadata
//!   dialect `{locale, direction}` (direction `ltr` or `rtl`), a `root` component, unique
//!   component ids and component names drawn from the 18 Basic Catalog names;
//! * every `child`, `children`, `Tabs.tabs[].child` and `Modal.trigger`/`content` reference
//!   resolves to a component in the document, and the component graph is acyclic;
//! * every Button carries a non-empty `action.event.name`;
//! * the component-specific shapes the reference renderers require hold (containers and
//!   `children`, Card/Button `child`, Tabs/Modal references, ChoicePicker options/variant,
//!   Slider bounds, DateTimeInput flags, Divider axis, scalar/string field types);
//! * every URL (`url`, `posterUrl`, `poster`, and `action.event.context.url`) matches
//!   `^(https?://|/(?!/))`;
//! * every `{"@path": "/pointer"}` binding is well formed and resolves against the document's
//!   `dataModel` (RFC 6901 resolution, arrays by numeric index).
//!
//! `updateComponents` is checked for component count, shape, literal URLs and binding shape
//! only: it patches a surface whose base and data model are not part of this document, so
//! references and `@path` targets are resolved when the base `createSurface` is validated.
//! `updateDataModel` accepts the upstream `{surfaceId, path?, value}` shape (and the
//! `{surfaceId, dataModel}` alias named in the shared contract) and requires the new value;
//! `deleteSurface` is refused (conveyor never emits a surface deletion).

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use super::catalog::{BASIC_CATALOG_ID, VERSION, is_component_name};

const ENVELOPES: [&str; 4] = [
    "createSurface",
    "updateComponents",
    "updateDataModel",
    "deleteSurface",
];

/// The most components one emitted surface document may carry.
pub const MAX_COMPONENTS: usize = 64;

/// The most bytes one emitted surface document may serialize to (64 KiB).
pub const MAX_SURFACE_BYTES: usize = 64 * 1024;

/// Why a document is not a valid A2UI 1.0 surface document.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    /// The document root is not a JSON object.
    #[error("A2UI document is not a JSON object")]
    NotObject,
    /// `version` is missing or differs from `1.0`.
    #[error("A2UI version is {0}, expected 1.0")]
    WrongVersion(String),
    /// The document carries zero or several envelope kinds.
    #[error("document must carry exactly one envelope, found {count} ({kinds})")]
    EnvelopeCount {
        /// How many envelope keys were present.
        count: usize,
        /// The envelope keys that were present, or `none`.
        kinds: String,
    },
    /// The single envelope's body is not a JSON object.
    #[error("{0} envelope is not an object")]
    InvalidEnvelopeBody(&'static str),
    /// `surfaceId` is missing, not a string, or empty.
    #[error("envelope has no surfaceId")]
    MissingSurfaceId,
    /// `createSurface` carries no `catalogId`.
    #[error("createSurface has no catalogId")]
    MissingCatalogId,
    /// `createSurface` names a catalog other than the Basic Catalog.
    #[error("catalogId {0:?} is not the A2UI Basic Catalog")]
    WrongCatalogId(String),
    /// `createSurface` carries a `catalogId` that is not a string.
    #[error("catalogId must be a string, found {0}")]
    InvalidCatalogId(String),
    /// `metadata` is not the canonical `{locale, direction}` object.
    #[error("metadata must be the canonical {{locale, direction}} dialect: {0}")]
    InvalidMetadata(String),
    /// `dataModel` is present but is not a JSON object.
    #[error("createSurface dataModel must be an object")]
    InvalidDataModel,
    /// `components` is missing or is not a list.
    #[error("components must be a list")]
    InvalidComponents,
    /// One component entry is not a JSON object.
    #[error("component must be an object")]
    InvalidComponent,
    /// One component has no non-empty string `id`.
    #[error("component has no id")]
    MissingComponentId,
    /// Two components share one id.
    #[error("duplicate component id {0:?}")]
    DuplicateComponentId(String),
    /// A component names a component kind outside the 18 Basic Catalog names.
    #[error("component {id:?} has unknown component name {name:?}")]
    UnknownComponent {
        /// The component's id.
        id: String,
        /// The unknown component name (or `<missing>`).
        name: String,
    },
    /// There is no component with id `root`.
    #[error("document has no root component")]
    MissingRoot,
    /// A child, tab, or modal reference names an id not defined in the document.
    #[error("component {from:?} references missing component {to:?}")]
    DanglingReference {
        /// The referring component id.
        from: String,
        /// The missing component id.
        to: String,
    },
    /// The component reference graph contains a cycle.
    #[error("component graph has a cycle through {0:?}")]
    Cycle(String),
    /// A component does not carry the shape its kind requires.
    #[error("component {id:?} is malformed: {reason}")]
    ComponentShape {
        /// The component's id.
        id: String,
        /// Why the component is malformed.
        reason: String,
    },
    /// A Button has no non-empty `action.event.name`.
    #[error("button {0:?} has no action.event.name")]
    UnnamedButton(String),
    /// A URL field does not match `^(https?://|/(?!/))`.
    #[error("URL {url:?} on {field} is not allowed")]
    InvalidUrl {
        /// The component/field that carries the URL.
        field: String,
        /// The rejected URL.
        url: String,
    },
    /// A `@path` binding points at a value absent from the data model.
    #[error("binding on component {component:?} does not resolve: {path:?}")]
    UnresolvedPath {
        /// The component carrying the binding.
        component: String,
        /// The unresolved JSON pointer.
        path: String,
    },
    /// A `@path` binding is malformed (wrong shape or not rooted at `/`).
    #[error("binding on component {component:?} is malformed: {reason}")]
    InvalidBinding {
        /// The component carrying the binding.
        component: String,
        /// Why the binding is malformed.
        reason: String,
    },
    /// `updateComponents` carries no `components` list.
    #[error("updateComponents is missing components")]
    MissingComponents,
    /// `updateDataModel` carries neither `value` nor `dataModel`.
    #[error("updateDataModel is missing its value")]
    MissingUpdateValue,
    /// `updateDataModel.path` is present but is not a JSON pointer rooted at `/`.
    #[error("updateDataModel path {0:?} is not a JSON pointer")]
    InvalidPointer(String),
    /// The document carries more components than the cap permits.
    #[error("document has {count} components; the cap is {max} components")]
    TooManyComponents {
        /// How many components the document carries.
        count: usize,
        /// The component cap.
        max: usize,
    },
    /// The serialized document exceeds the byte cap.
    #[error("document serializes to {bytes} bytes; the cap is {max} bytes ({max} KiB)")]
    DocumentTooLarge {
        /// The measured serialized byte length.
        bytes: usize,
        /// The byte cap.
        max: usize,
    },
    /// A component is not reachable from the root component.
    #[error("component {0:?} is not reachable from the root component")]
    UnreachableComponent(String),
    /// The validator refuses this envelope kind.
    #[error("{0} documents are not admitted by the validator")]
    ForbiddenDocumentKind(&'static str),
}

/// Validate one A2UI 1.0 document: one envelope with the Basic Catalog rules enforced.
pub fn validate(document: &Value) -> Result<(), ValidationError> {
    let object = document.as_object().ok_or(ValidationError::NotObject)?;
    match object.get("version") {
        Some(Value::String(version)) if version == VERSION => {}
        Some(Value::String(version)) => {
            return Err(ValidationError::WrongVersion(format!("{version:?}")));
        }
        Some(other) => {
            return Err(ValidationError::WrongVersion(format!("non-string {other}")));
        }
        None => return Err(ValidationError::WrongVersion("missing".to_owned())),
    }
    let present: Vec<&'static str> = ENVELOPES
        .iter()
        .copied()
        .filter(|kind| object.contains_key(*kind))
        .collect();
    if present.len() != 1 {
        let kinds = if present.is_empty() {
            "none".to_owned()
        } else {
            present.join(", ")
        };
        return Err(ValidationError::EnvelopeCount {
            count: present.len(),
            kinds,
        });
    }
    let kind = present[0];
    let body = object
        .get(kind)
        .and_then(Value::as_object)
        .ok_or(ValidationError::InvalidEnvelopeBody(kind))?;
    let surface_id = body
        .get("surfaceId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty());
    if surface_id.is_none() {
        return Err(ValidationError::MissingSurfaceId);
    }
    // The serialized byte cap applies to every emitted document kind (createSurface,
    // updateComponents and updateDataModel alike).
    let bytes = serde_json::to_vec(document)
        .map(|encoded| encoded.len())
        .unwrap_or(usize::MAX);
    if bytes > MAX_SURFACE_BYTES {
        return Err(ValidationError::DocumentTooLarge {
            bytes,
            max: MAX_SURFACE_BYTES,
        });
    }
    match kind {
        "createSurface" => validate_create_surface(body),
        "updateComponents" => validate_update_components(body),
        "updateDataModel" => validate_update_data_model(body),
        "deleteSurface" => Err(ValidationError::ForbiddenDocumentKind("deleteSurface")),
        other => Err(ValidationError::InvalidEnvelopeBody(other)),
    }
}

fn validate_create_surface(body: &Map<String, Value>) -> Result<(), ValidationError> {
    let Some(raw_catalog_id) = body.get("catalogId") else {
        return Err(ValidationError::MissingCatalogId);
    };
    let Some(catalog_id) = raw_catalog_id.as_str() else {
        return Err(ValidationError::InvalidCatalogId(
            raw_catalog_id.to_string(),
        ));
    };
    if catalog_id != BASIC_CATALOG_ID {
        return Err(ValidationError::WrongCatalogId(catalog_id.to_owned()));
    }
    validate_metadata(body.get("metadata"))?;
    let empty_model = Value::Object(Map::new());
    let data_model = match body.get("dataModel") {
        None => &empty_model,
        Some(value) if value.is_object() => value,
        Some(_) => return Err(ValidationError::InvalidDataModel),
    };
    let components = body
        .get("components")
        .and_then(Value::as_array)
        .ok_or(ValidationError::InvalidComponents)?;
    if components.len() > MAX_COMPONENTS {
        return Err(ValidationError::TooManyComponents {
            count: components.len(),
            max: MAX_COMPONENTS,
        });
    }

    let mut parsed: Vec<(&str, &str, &Map<String, Value>)> = Vec::with_capacity(components.len());
    let mut ids: HashSet<&str> = HashSet::with_capacity(components.len());
    for component in components {
        let object = component
            .as_object()
            .ok_or(ValidationError::InvalidComponent)?;
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or(ValidationError::MissingComponentId)?;
        if !ids.insert(id) {
            return Err(ValidationError::DuplicateComponentId(id.to_owned()));
        }
        let Some(name) = object.get("component").and_then(Value::as_str) else {
            return Err(ValidationError::UnknownComponent {
                id: id.to_owned(),
                name: "<missing>".to_owned(),
            });
        };
        if !is_component_name(name) {
            return Err(ValidationError::UnknownComponent {
                id: id.to_owned(),
                name: name.to_owned(),
            });
        }
        parsed.push((id, name, object));
    }
    if !ids.contains("root") {
        return Err(ValidationError::MissingRoot);
    }

    let mut edges: HashMap<&str, Vec<&str>> = HashMap::with_capacity(parsed.len());
    for &(id, name, object) in &parsed {
        let mut refs: Vec<&str> = Vec::new();
        if let Some(child) = object.get("child") {
            let Some(child) = child.as_str() else {
                return Err(shape_error(id, "child must be a component id"));
            };
            refs.push(check_reference(id, child, &ids)?);
        }
        if let Some(children) = object.get("children") {
            let Some(children) = children.as_array() else {
                return Err(shape_error(id, "children must be a list of component ids"));
            };
            for child in children {
                let Some(child) = child.as_str() else {
                    return Err(shape_error(id, "children must contain only component ids"));
                };
                refs.push(check_reference(id, child, &ids)?);
            }
        }
        match name {
            "Tabs" => {
                let Some(tabs) = object.get("tabs").and_then(Value::as_array) else {
                    return Err(shape_error(id, "Tabs requires a tabs list"));
                };
                for (index, tab) in tabs.iter().enumerate() {
                    let Some(tab) = tab.as_object() else {
                        return Err(shape_error(id, format!("tab {index} must be an object")));
                    };
                    let Some(child) = tab.get("child").and_then(Value::as_str) else {
                        return Err(shape_error(
                            id,
                            format!("tab {index} requires a child component id"),
                        ));
                    };
                    refs.push(check_reference(id, child, &ids)?);
                }
            }
            "Modal" => {
                for field in ["trigger", "content"] {
                    let Some(child) = object.get(field).and_then(Value::as_str) else {
                        return Err(shape_error(
                            id,
                            format!("Modal requires a {field} component id"),
                        ));
                    };
                    refs.push(check_reference(id, child, &ids)?);
                }
            }
            _ => {}
        }
        edges.insert(id, refs);
    }
    let order: Vec<&str> = parsed.iter().map(|(id, _, _)| *id).collect();
    detect_cycle(&edges, &order)?;

    for &(id, name, object) in &parsed {
        validate_component_shape(id, name, object)?;
        validate_component_urls(id, object, data_model)?;
        validate_component_bindings(id, object, data_model)?;
    }
    check_all_reachable(&edges, &order)?;
    Ok(())
}

/// Refuse a component graph with a component that is not reachable from `root`.
fn check_all_reachable(
    edges: &HashMap<&str, Vec<&str>>,
    order: &[&str],
) -> Result<(), ValidationError> {
    let mut reachable: HashSet<&str> = HashSet::with_capacity(edges.len());
    let mut stack: Vec<&str> = vec!["root"];
    while let Some(node) = stack.pop() {
        if !reachable.insert(node) {
            continue;
        }
        if let Some(children) = edges.get(node) {
            for &child in children {
                if !reachable.contains(child) {
                    stack.push(child);
                }
            }
        }
    }
    for &id in order {
        if !reachable.contains(id) {
            return Err(ValidationError::UnreachableComponent(id.to_owned()));
        }
    }
    Ok(())
}

fn validate_update_components(body: &Map<String, Value>) -> Result<(), ValidationError> {
    let Some(components) = body.get("components").and_then(Value::as_array) else {
        return Err(ValidationError::MissingComponents);
    };
    if components.len() > MAX_COMPONENTS {
        return Err(ValidationError::TooManyComponents {
            count: components.len(),
            max: MAX_COMPONENTS,
        });
    }
    // An update patch carries no data model of its own: literal URLs are checked here, while
    // `@path` bindings resolve against the base surface when its `createSurface` is validated.
    let no_model = Value::Object(Map::new());
    let mut ids: HashSet<&str> = HashSet::with_capacity(components.len());
    for component in components {
        let object = component
            .as_object()
            .ok_or(ValidationError::InvalidComponent)?;
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or(ValidationError::MissingComponentId)?;
        if !ids.insert(id) {
            return Err(ValidationError::DuplicateComponentId(id.to_owned()));
        }
        let Some(name) = object.get("component").and_then(Value::as_str) else {
            return Err(ValidationError::UnknownComponent {
                id: id.to_owned(),
                name: "<missing>".to_owned(),
            });
        };
        if !is_component_name(name) {
            return Err(ValidationError::UnknownComponent {
                id: id.to_owned(),
                name: name.to_owned(),
            });
        }
        validate_component_shape(id, name, object)?;
        validate_component_urls(id, object, &no_model)?;
        validate_binding_shapes_in_map(id, object)?;
    }
    Ok(())
}

fn validate_update_data_model(body: &Map<String, Value>) -> Result<(), ValidationError> {
    if let Some(path) = body.get("path") {
        let Some(pointer) = path.as_str() else {
            return Err(ValidationError::InvalidPointer(path.to_string()));
        };
        if !pointer.starts_with('/') {
            return Err(ValidationError::InvalidPointer(pointer.to_owned()));
        }
    }
    if !body.contains_key("value") && !body.contains_key("dataModel") {
        return Err(ValidationError::MissingUpdateValue);
    }
    Ok(())
}

fn validate_metadata(metadata: Option<&Value>) -> Result<(), ValidationError> {
    let Some(metadata) = metadata else {
        return Err(ValidationError::InvalidMetadata(
            "metadata is missing".to_owned(),
        ));
    };
    let Some(map) = metadata.as_object() else {
        return Err(ValidationError::InvalidMetadata(
            "metadata is not an object".to_owned(),
        ));
    };
    let canonical = map.len() == 2 && map.contains_key("locale") && map.contains_key("direction");
    if !canonical {
        return Err(ValidationError::InvalidMetadata(
            "metadata must carry only locale and direction".to_owned(),
        ));
    }
    let locale_ok = map
        .get("locale")
        .and_then(Value::as_str)
        .is_some_and(|locale| !locale.is_empty() && !locale.chars().any(char::is_control));
    if !locale_ok {
        return Err(ValidationError::InvalidMetadata(
            "locale must be a non-empty string".to_owned(),
        ));
    }
    match map.get("direction").and_then(Value::as_str) {
        Some("ltr" | "rtl") => Ok(()),
        _ => Err(ValidationError::InvalidMetadata(
            "direction must be ltr or rtl".to_owned(),
        )),
    }
}

fn check_reference<'a>(
    from: &str,
    to: &'a str,
    ids: &HashSet<&str>,
) -> Result<&'a str, ValidationError> {
    if ids.contains(to) {
        Ok(to)
    } else {
        Err(ValidationError::DanglingReference {
            from: from.to_owned(),
            to: to.to_owned(),
        })
    }
}

fn detect_cycle<'a>(
    edges: &HashMap<&'a str, Vec<&'a str>>,
    order: &[&'a str],
) -> Result<(), ValidationError> {
    fn visit<'a>(
        node: &'a str,
        edges: &HashMap<&'a str, Vec<&'a str>>,
        state: &mut HashMap<&'a str, u8>,
    ) -> Result<(), ValidationError> {
        match state.get(node).copied().unwrap_or(0) {
            1 => return Err(ValidationError::Cycle(node.to_owned())),
            2 => return Ok(()),
            _ => {}
        }
        state.insert(node, 1);
        if let Some(children) = edges.get(node) {
            for &child in children {
                visit(child, edges, state)?;
            }
        }
        state.insert(node, 2);
        Ok(())
    }

    let mut state: HashMap<&'a str, u8> = HashMap::with_capacity(edges.len());
    for &node in order {
        visit(node, edges, &mut state)?;
    }
    Ok(())
}

fn shape_error(id: &str, reason: impl Into<String>) -> ValidationError {
    ValidationError::ComponentShape {
        id: id.to_owned(),
        reason: reason.into(),
    }
}

fn is_scalar(value: &Value) -> bool {
    value.is_string() || value.is_number() || value.is_boolean()
}

fn is_binding(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|map| map.contains_key("@path"))
}

fn check_value(
    id: &str,
    field: &str,
    value: Option<&Value>,
    required: bool,
    accepts: fn(&Value) -> bool,
    expectation: &str,
) -> Result<(), ValidationError> {
    match value {
        None if required => Err(shape_error(id, format!("{field} is required"))),
        None => Ok(()),
        Some(value) if accepts(value) || is_binding(value) => Ok(()),
        Some(_) => Err(shape_error(id, format!("{field} must be {expectation}"))),
    }
}

fn validate_component_shape(
    id: &str,
    name: &str,
    object: &Map<String, Value>,
) -> Result<(), ValidationError> {
    match name {
        "Row" | "Column" | "List" => {
            let Some(children) = object.get("children") else {
                return Err(shape_error(id, format!("{name} requires children")));
            };
            if !children.is_array() {
                return Err(shape_error(id, "children must be a list of component ids"));
            }
            if name == "List"
                && let Some(direction) = object.get("direction")
                && !matches!(direction.as_str(), Some("vertical" | "horizontal"))
            {
                return Err(shape_error(id, "direction must be vertical or horizontal"));
            }
        }
        "Card" => {
            if object.get("child").and_then(Value::as_str).is_none() {
                return Err(shape_error(id, "Card requires a child component id"));
            }
        }
        "Tabs" => {
            let Some(tabs) = object.get("tabs").and_then(Value::as_array) else {
                return Err(shape_error(id, "Tabs requires a tabs list"));
            };
            for (index, tab) in tabs.iter().enumerate() {
                let Some(tab) = tab.as_object() else {
                    return Err(shape_error(id, format!("tab {index} must be an object")));
                };
                if tab.get("child").and_then(Value::as_str).is_none() {
                    return Err(shape_error(
                        id,
                        format!("tab {index} requires a child component id"),
                    ));
                }
                check_value(
                    id,
                    &format!("tabs[{index}].title"),
                    tab.get("title"),
                    false,
                    is_scalar,
                    "a scalar or @path binding",
                )?;
            }
        }
        "Modal" => {
            for field in ["trigger", "content"] {
                if object.get(field).and_then(Value::as_str).is_none() {
                    return Err(shape_error(
                        id,
                        format!("Modal requires a {field} component id"),
                    ));
                }
            }
        }
        "Divider" => {
            if let Some(axis) = object.get("axis")
                && !matches!(axis.as_str(), Some("horizontal" | "vertical"))
            {
                return Err(shape_error(id, "axis must be horizontal or vertical"));
            }
        }
        "Text" => {
            check_value(
                id,
                "text",
                object.get("text"),
                true,
                is_scalar,
                "a scalar or @path binding",
            )?;
        }
        "Image" => {
            check_value(
                id,
                "url",
                object.get("url"),
                true,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "description",
                object.get("description"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
        }
        "Icon" => {
            check_value(
                id,
                "name",
                object.get("name"),
                true,
                Value::is_string,
                "a string or @path binding",
            )?;
        }
        "Video" => {
            check_value(
                id,
                "url",
                object.get("url"),
                true,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "description",
                object.get("description"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            check_value(
                id,
                "posterUrl",
                object.get("posterUrl"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "poster",
                object.get("poster"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
        }
        "AudioPlayer" => {
            check_value(
                id,
                "url",
                object.get("url"),
                true,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "description",
                object.get("description"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
        }
        "Button" => {
            if object.get("child").and_then(Value::as_str).is_none() {
                return Err(shape_error(id, "Button requires a child component id"));
            }
            validate_button_action(id, object)?;
        }
        "TextField" => {
            check_value(
                id,
                "label",
                object.get("label"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "placeholder",
                object.get("placeholder"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "value",
                object.get("value"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
        }
        "CheckBox" => {
            check_value(
                id,
                "label",
                object.get("label"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            check_value(
                id,
                "value",
                object.get("value"),
                false,
                Value::is_boolean,
                "a boolean or @path binding",
            )?;
        }
        "ChoicePicker" => {
            check_value(
                id,
                "label",
                object.get("label"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            check_value(
                id,
                "value",
                object.get("value"),
                false,
                Value::is_array,
                "a list of selected values or @path binding",
            )?;
            let Some(options) = object.get("options").and_then(Value::as_array) else {
                return Err(shape_error(id, "ChoicePicker requires an options list"));
            };
            for (index, option) in options.iter().enumerate() {
                let Some(option) = option.as_object() else {
                    return Err(shape_error(id, format!("option {index} must be an object")));
                };
                if option.get("value").and_then(Value::as_str).is_none() {
                    return Err(shape_error(
                        id,
                        format!("option {index} requires a string value"),
                    ));
                }
                check_value(
                    id,
                    &format!("options[{index}].label"),
                    option.get("label"),
                    false,
                    is_scalar,
                    "a scalar or @path binding",
                )?;
            }
            if let Some(variant) = object.get("variant")
                && !matches!(
                    variant.as_str(),
                    Some("mutuallyExclusive" | "multipleSelection")
                )
            {
                return Err(shape_error(
                    id,
                    "variant must be mutuallyExclusive or multipleSelection",
                ));
            }
            if let Some(display) = object.get("displayStyle")
                && !matches!(display.as_str(), Some("checkbox" | "chips"))
            {
                return Err(shape_error(id, "displayStyle must be checkbox or chips"));
            }
        }
        "Slider" => {
            check_value(
                id,
                "label",
                object.get("label"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            let Some(max) = object.get("max") else {
                return Err(shape_error(id, "Slider requires max"));
            };
            if !max.is_number() {
                return Err(shape_error(id, "max must be a number"));
            }
            if let Some(min) = object.get("min")
                && !min.is_number()
            {
                return Err(shape_error(id, "min must be a number"));
            }
            if let Some(steps) = object.get("steps")
                && !steps.is_number()
            {
                return Err(shape_error(id, "steps must be a number"));
            }
            check_value(
                id,
                "value",
                object.get("value"),
                false,
                Value::is_number,
                "a number or @path binding",
            )?;
        }
        "DateTimeInput" => {
            check_value(
                id,
                "label",
                object.get("label"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            check_value(
                id,
                "value",
                object.get("value"),
                false,
                Value::is_string,
                "a string or @path binding",
            )?;
            check_value(
                id,
                "min",
                object.get("min"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            check_value(
                id,
                "max",
                object.get("max"),
                false,
                is_scalar,
                "a scalar or @path binding",
            )?;
            for field in ["enableDate", "enableTime", "enable_date", "enable_time"] {
                if let Some(flag) = object.get(field)
                    && !flag.is_boolean()
                {
                    return Err(shape_error(id, format!("{field} must be a boolean")));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_button_action(id: &str, object: &Map<String, Value>) -> Result<(), ValidationError> {
    let Some(action) = object.get("action").and_then(Value::as_object) else {
        return Err(ValidationError::UnnamedButton(id.to_owned()));
    };
    let Some(event) = action.get("event").and_then(Value::as_object) else {
        return Err(ValidationError::UnnamedButton(id.to_owned()));
    };
    let named = event
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|name| !name.is_empty());
    if !named {
        return Err(ValidationError::UnnamedButton(id.to_owned()));
    }
    if let Some(context) = event.get("context")
        && !context.is_object()
    {
        return Err(shape_error(id, "action.event.context must be an object"));
    }
    Ok(())
}

fn validate_component_urls(
    id: &str,
    object: &Map<String, Value>,
    data_model: &Value,
) -> Result<(), ValidationError> {
    for field in ["url", "posterUrl", "poster"] {
        if let Some(raw) = object.get(field) {
            check_url_field(id, field, raw, data_model)?;
        }
    }
    if object.get("component").and_then(Value::as_str) == Some("Button")
        && let Some(context) = object
            .get("action")
            .and_then(|action| action.get("event"))
            .and_then(|event| event.get("context"))
            .and_then(Value::as_object)
    {
        check_context_urls(id, context, data_model)?;
    }
    Ok(())
}

fn check_context_urls(
    id: &str,
    context: &Map<String, Value>,
    data_model: &Value,
) -> Result<(), ValidationError> {
    for (key, value) in context {
        if key == "url" {
            check_url_field(id, "action.event.context.url", value, data_model)?;
        } else {
            check_nested_context_urls(id, value, data_model)?;
        }
    }
    Ok(())
}

fn check_nested_context_urls(
    id: &str,
    value: &Value,
    data_model: &Value,
) -> Result<(), ValidationError> {
    match value {
        Value::Object(map) => check_context_urls(id, map, data_model),
        Value::Array(items) => {
            for item in items {
                check_nested_context_urls(id, item, data_model)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn check_url_field(
    id: &str,
    field: &str,
    raw: &Value,
    data_model: &Value,
) -> Result<(), ValidationError> {
    let Some(resolved) = resolve_binding(raw, data_model) else {
        // A missing binding is reported by `validate_bindings`; a malformed one too.
        return Ok(());
    };
    if (field == "poster" || field == "posterUrl")
        && (resolved.is_null() || resolved.as_str() == Some(""))
    {
        return Ok(());
    }
    let Some(url) = resolved.as_str() else {
        return Err(ValidationError::InvalidUrl {
            field: format!("{id}.{field}"),
            url: resolved.to_string(),
        });
    };
    if url_is_allowed(url) {
        Ok(())
    } else {
        Err(ValidationError::InvalidUrl {
            field: format!("{id}.{field}"),
            url: url.to_owned(),
        })
    }
}

/// The URL allowlist shared with the store URL sanitiser and the API `open` route check:
/// absolute `http(s)://` URLs and root-relative `/…` paths, but never `//host` or the
/// backslash variant `/\host` (which browsers normalise into a protocol-relative URL), and
/// never whitespace or control characters.
fn url_is_allowed(url: &str) -> bool {
    if url.is_empty()
        || url
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return false;
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return true;
    }
    if let Some(rest) = url.strip_prefix('/') {
        return !rest.starts_with('/') && !rest.starts_with('\\');
    }
    false
}

fn resolve_binding<'a>(raw: &'a Value, data_model: &'a Value) -> Option<&'a Value> {
    let Some(map) = raw.as_object() else {
        return Some(raw);
    };
    if !map.contains_key("@path") {
        return Some(raw);
    }
    if map.len() != 1 {
        return None;
    }
    let path = map.get("@path").and_then(Value::as_str)?;
    if !path.starts_with('/') {
        return None;
    }
    resolve_path(data_model, path)
}

fn resolve_path<'a>(data_model: &'a Value, pointer: &str) -> Option<&'a Value> {
    if pointer == "/" {
        return Some(data_model);
    }
    let mut current = data_model;
    for raw in pointer.strip_prefix('/')?.split('/') {
        let token = raw.replace("~1", "/").replace("~0", "~");
        current = match current {
            Value::Object(map) => map.get(token.as_str())?,
            Value::Array(items) => {
                if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                let index: usize = token.parse().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    Some(current)
}

fn validate_component_bindings(
    id: &str,
    object: &Map<String, Value>,
    data_model: &Value,
) -> Result<(), ValidationError> {
    validate_bindings_in_map(id, object, data_model)
}

fn validate_bindings(id: &str, value: &Value, data_model: &Value) -> Result<(), ValidationError> {
    match value {
        Value::Object(map) => validate_bindings_in_map(id, map, data_model),
        Value::Array(items) => {
            for item in items {
                validate_bindings(id, item, data_model)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The valid pointer of a `@path` binding map, or `None` when `map` is not a binding.
fn binding_path_in_map<'a>(
    id: &str,
    map: &'a Map<String, Value>,
) -> Result<Option<&'a str>, ValidationError> {
    let Some(path_value) = map.get("@path") else {
        return Ok(None);
    };
    if map.len() != 1 {
        return Err(ValidationError::InvalidBinding {
            component: id.to_owned(),
            reason: "an @path binding must contain only @path".to_owned(),
        });
    }
    let Some(path) = path_value.as_str() else {
        return Err(ValidationError::InvalidBinding {
            component: id.to_owned(),
            reason: "@path must be a string".to_owned(),
        });
    };
    if !path.starts_with('/') {
        return Err(ValidationError::InvalidBinding {
            component: id.to_owned(),
            reason: format!("data path {path:?} must start with /"),
        });
    }
    Ok(Some(path))
}

fn validate_bindings_in_map(
    id: &str,
    map: &Map<String, Value>,
    data_model: &Value,
) -> Result<(), ValidationError> {
    if let Some(path) = binding_path_in_map(id, map)? {
        if resolve_path(data_model, path).is_none() {
            return Err(ValidationError::UnresolvedPath {
                component: id.to_owned(),
                path: path.to_owned(),
            });
        }
        return Ok(());
    }
    for child in map.values() {
        validate_bindings(id, child, data_model)?;
    }
    Ok(())
}

fn validate_binding_shapes(id: &str, value: &Value) -> Result<(), ValidationError> {
    match value {
        Value::Object(map) => validate_binding_shapes_in_map(id, map),
        Value::Array(items) => {
            for item in items {
                validate_binding_shapes(id, item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn validate_binding_shapes_in_map(
    id: &str,
    map: &Map<String, Value>,
) -> Result<(), ValidationError> {
    if binding_path_in_map(id, map)?.is_some() {
        return Ok(());
    }
    for child in map.values() {
        validate_binding_shapes(id, child)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::catalog::{self, Direction};

    fn simple_doc() -> Value {
        catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::card("root", "col"),
                catalog::text("title", "Hello"),
                catalog::column("col", &["title"]),
            ],
            catalog::data_model(&[]),
        )
    }

    fn create_surface_mut(doc: &mut Value) -> &mut Map<String, Value> {
        doc["createSurface"]
            .as_object_mut()
            .expect("createSurface object")
    }

    #[test]
    fn a_well_formed_surface_validates() {
        assert_eq!(validate(&simple_doc()), Ok(()));
    }

    #[test]
    fn rejects_non_object_documents() {
        assert_eq!(
            validate(&Value::from("not a document")),
            Err(ValidationError::NotObject)
        );
    }

    #[test]
    fn rejects_wrong_version() {
        let mut doc = simple_doc();
        doc["version"] = Value::from("2.0");
        assert_eq!(
            validate(&doc),
            Err(ValidationError::WrongVersion("\"2.0\"".to_owned()))
        );
        let mut missing = simple_doc();
        assert!(
            missing
                .as_object_mut()
                .expect("object")
                .remove("version")
                .is_some()
        );
        assert_eq!(
            validate(&missing),
            Err(ValidationError::WrongVersion("missing".to_owned()))
        );
        let mut non_string = simple_doc();
        non_string["version"] = Value::from(2);
        assert_eq!(
            validate(&non_string),
            Err(ValidationError::WrongVersion("non-string 2".to_owned()))
        );
        assert!(
            !ValidationError::WrongVersion("non-string 2".to_owned())
                .to_string()
                .contains("missing")
        );
    }

    #[test]
    fn rejects_zero_or_two_envelopes() {
        let mut two = simple_doc();
        let delete = catalog::delete_surface("surface-1");
        two["deleteSurface"] = delete["deleteSurface"].clone();
        assert!(matches!(
            validate(&two),
            Err(ValidationError::EnvelopeCount { count: 2, .. })
        ));
        let none = catalog::data_model(&[("version", Value::from("1.0"))]);
        assert!(matches!(
            validate(&none),
            Err(ValidationError::EnvelopeCount { count: 0, .. })
        ));
    }

    #[test]
    fn rejects_missing_surface_id() {
        let mut missing = simple_doc();
        assert!(
            create_surface_mut(&mut missing)
                .remove("surfaceId")
                .is_some()
        );
        assert_eq!(validate(&missing), Err(ValidationError::MissingSurfaceId));
        let mut empty = simple_doc();
        create_surface_mut(&mut empty)["surfaceId"] = Value::from("");
        assert_eq!(validate(&empty), Err(ValidationError::MissingSurfaceId));
        assert_eq!(
            validate(&catalog::delete_surface("")),
            Err(ValidationError::MissingSurfaceId)
        );
    }

    #[test]
    fn rejects_missing_or_wrong_catalog_id() {
        let mut missing = simple_doc();
        assert!(
            create_surface_mut(&mut missing)
                .remove("catalogId")
                .is_some()
        );
        assert_eq!(validate(&missing), Err(ValidationError::MissingCatalogId));
        let mut wrong = simple_doc();
        create_surface_mut(&mut wrong)["catalogId"] =
            Value::from("https://example.com/catalog.json");
        assert_eq!(
            validate(&wrong),
            Err(ValidationError::WrongCatalogId(
                "https://example.com/catalog.json".to_owned()
            ))
        );
        let mut non_string = simple_doc();
        create_surface_mut(&mut non_string)["catalogId"] = Value::from(42);
        let error = validate(&non_string).expect_err("non-string catalogId is rejected");
        assert_eq!(error, ValidationError::InvalidCatalogId("42".to_owned()));
        assert!(error.to_string().contains("must be a string"));
        assert!(!error.to_string().contains("has no catalogId"));
    }

    #[test]
    fn rejects_missing_or_malformed_metadata() {
        let mut missing = simple_doc();
        assert!(
            create_surface_mut(&mut missing)
                .remove("metadata")
                .is_some()
        );
        assert!(matches!(
            validate(&missing),
            Err(ValidationError::InvalidMetadata(_))
        ));
        let mut non_object = simple_doc();
        create_surface_mut(&mut non_object)["metadata"] = Value::from("en-ltr");
        assert!(matches!(
            validate(&non_object),
            Err(ValidationError::InvalidMetadata(_))
        ));
    }

    #[test]
    fn rejects_malformed_component_entries() {
        let mut non_object = simple_doc();
        create_surface_mut(&mut non_object)["components"]
            .as_array_mut()
            .expect("components")
            .push(Value::from("not a component"));
        assert_eq!(
            validate(&non_object),
            Err(ValidationError::InvalidComponent)
        );

        let mut missing_id = simple_doc();
        let components = create_surface_mut(&mut missing_id)["components"]
            .as_array_mut()
            .expect("components");
        let title = components
            .iter_mut()
            .find(|component| component["id"].as_str() == Some("title"))
            .expect("title component");
        assert!(
            title
                .as_object_mut()
                .expect("component object")
                .remove("id")
                .is_some()
        );
        assert_eq!(
            validate(&missing_id),
            Err(ValidationError::MissingComponentId)
        );
    }

    #[test]
    fn rejects_wrong_metadata_dialect() {
        let mut extensions = simple_doc();
        create_surface_mut(&mut extensions)["metadata"] = catalog::data_model(&[(
            "extensions",
            catalog::data_model(&[
                ("locale", Value::from("en")),
                ("direction", Value::from("ltr")),
            ]),
        )]);
        assert!(matches!(
            validate(&extensions),
            Err(ValidationError::InvalidMetadata(_))
        ));

        let mut bad_direction = simple_doc();
        create_surface_mut(&mut bad_direction)["metadata"] = catalog::data_model(&[
            ("locale", Value::from("en")),
            ("direction", Value::from("up")),
        ]);
        assert!(matches!(
            validate(&bad_direction),
            Err(ValidationError::InvalidMetadata(_))
        ));

        let mut extra_key = simple_doc();
        create_surface_mut(&mut extra_key)["metadata"] = catalog::data_model(&[
            ("locale", Value::from("en")),
            ("direction", Value::from("ltr")),
            ("theme", Value::from("dark")),
        ]);
        assert!(matches!(
            validate(&extra_key),
            Err(ValidationError::InvalidMetadata(_))
        ));

        let empty_locale = catalog::create_surface(
            "surface-1",
            "",
            Direction::Ltr,
            vec![catalog::text("root", "Hello")],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&empty_locale),
            Err(ValidationError::InvalidMetadata(_))
        ));
    }

    #[test]
    fn rejects_missing_root() {
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![catalog::text("not-root", "Hello")],
            catalog::data_model(&[]),
        );
        assert_eq!(validate(&doc), Err(ValidationError::MissingRoot));
    }

    #[test]
    fn rejects_duplicate_component_ids() {
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["title"]),
                catalog::text("title", "One"),
                catalog::text("title", "Two"),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&doc),
            Err(ValidationError::DuplicateComponentId("title".to_owned()))
        );
    }

    #[test]
    fn rejects_unknown_component() {
        let mut doc = simple_doc();
        let components = create_surface_mut(&mut doc)["components"]
            .as_array_mut()
            .expect("components");
        let title = components
            .iter_mut()
            .find(|component| component["id"].as_str() == Some("title"))
            .expect("title component");
        title["component"] = Value::from("Sparkline");
        assert_eq!(
            validate(&doc),
            Err(ValidationError::UnknownComponent {
                id: "title".to_owned(),
                name: "Sparkline".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_dangling_child_reference() {
        let child = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![catalog::card("root", "missing")],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&child),
            Err(ValidationError::DanglingReference {
                from: "root".to_owned(),
                to: "missing".to_owned(),
            })
        );
        let children = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![catalog::column("root", &["ghost"])],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&children),
            Err(ValidationError::DanglingReference {
                from: "root".to_owned(),
                to: "ghost".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_dangling_tabs_and_modal_references() {
        let tabs = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["tabs"]),
                catalog::tabs("tabs", &[catalog::tab("One", "missing-panel")]),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&tabs),
            Err(ValidationError::DanglingReference {
                from: "tabs".to_owned(),
                to: "missing-panel".to_owned(),
            })
        );
        let modal = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["modal"]),
                catalog::modal("modal", "trigger-missing", "content-missing"),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&modal),
            Err(ValidationError::DanglingReference {
                from: "modal".to_owned(),
                to: "trigger-missing".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_component_cycle() {
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["a"]),
                catalog::column("a", &["root"]),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&doc),
            Err(ValidationError::Cycle("root".to_owned()))
        );
    }

    #[test]
    fn rejects_unnamed_button() {
        let unnamed = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["go"]),
                catalog::button("go", "go-label", "", catalog::context(&[])),
                catalog::text("go-label", "Go"),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&unnamed),
            Err(ValidationError::UnnamedButton("go".to_owned()))
        );

        let mut missing_action = simple_doc();
        let components = create_surface_mut(&mut missing_action)["components"]
            .as_array_mut()
            .expect("components");
        components.push(catalog::button(
            "go",
            "title",
            "open",
            catalog::context(&[]),
        ));
        let button = components
            .iter_mut()
            .find(|component| component["id"].as_str() == Some("go"))
            .expect("button component");
        assert!(
            button
                .as_object_mut()
                .expect("component object")
                .remove("action")
                .is_some()
        );
        assert_eq!(
            validate(&missing_action),
            Err(ValidationError::UnnamedButton("go".to_owned()))
        );
    }

    #[test]
    fn rejects_bad_urls() {
        let javascript = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["img"]),
                catalog::image("img", "javascript:alert(1)", "bad"),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&javascript),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let protocol_relative = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["video"]),
                catalog::video("video", "//evil.example/video.mp4", "bad"),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&protocol_relative),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let bad_action_url = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["open"]),
                catalog::button(
                    "open",
                    "open-label",
                    "open",
                    catalog::context(&[("url", Value::from("javascript:alert(1)"))]),
                ),
                catalog::text("open-label", "Open"),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&bad_action_url),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let backslash_relative = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["img"]),
                catalog::image("img", "/\\evil.example/x.png", "bad"),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&backslash_relative),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let space = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["img"]),
                catalog::image("img", "/evil example/x.png", "bad"),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&space),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let allowed = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["img", "video", "audio"]),
                catalog::image("img", "/assets/cover.png", "ok"),
                catalog::video("video", "https://example.com/v.mp4", "ok"),
                catalog::audio_player("audio", "/assets/tone.wav", "ok"),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(validate(&allowed), Ok(()));

        let allowed_http = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["img"]),
                catalog::image("img", "http://example.com/cover.png", "ok"),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(validate(&allowed_http), Ok(()));
    }

    #[test]
    fn rejects_unresolved_path_binding() {
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["field"]),
                catalog::text_field("field", "Objective", catalog::path("/objective"), None),
            ],
            catalog::data_model(&[]),
        );
        assert_eq!(
            validate(&doc),
            Err(ValidationError::UnresolvedPath {
                component: "field".to_owned(),
                path: "/objective".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_malformed_path_binding() {
        let relative = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["field"]),
                catalog::text_field(
                    "field",
                    "Objective",
                    catalog::path("no-leading-slash"),
                    None,
                ),
            ],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&relative),
            Err(ValidationError::InvalidBinding { .. })
        ));

        let widened = catalog::data_model(&[
            ("@path", Value::from("/x")),
            ("extra", Value::from("not allowed")),
        ]);
        let extra_key = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![
                catalog::column("root", &["field"]),
                catalog::text_field("field", "Objective", widened, None),
            ],
            catalog::data_model(&[("x", Value::from(""))]),
        );
        assert!(matches!(
            validate(&extra_key),
            Err(ValidationError::InvalidBinding { .. })
        ));
    }

    #[test]
    fn rejects_component_shape_violations() {
        let mut slider = catalog::slider("s", "Label", 0.0, 10.0, None, catalog::path("/n"));
        assert!(
            slider
                .as_object_mut()
                .expect("slider object")
                .remove("max")
                .is_some()
        );
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![catalog::column("root", &["s"]), slider],
            catalog::data_model(&[("n", Value::from(0_i64))]),
        );
        assert!(matches!(
            validate(&doc),
            Err(ValidationError::ComponentShape { .. })
        ));

        let mut tabs = catalog::tabs("tabs", &[]);
        assert!(
            tabs.as_object_mut()
                .expect("tabs object")
                .remove("tabs")
                .is_some()
        );
        let doc = catalog::create_surface(
            "surface-1",
            "en",
            Direction::Ltr,
            vec![catalog::column("root", &["tabs"]), tabs],
            catalog::data_model(&[]),
        );
        assert!(matches!(
            validate(&doc),
            Err(ValidationError::ComponentShape { .. })
        ));
    }

    #[test]
    fn update_components_checks_literal_urls_and_shapes() {
        let bad_url = catalog::update_components(
            "surface-1",
            vec![catalog::image("img", "javascript:alert(1)", "bad")],
        );
        assert!(matches!(
            validate(&bad_url),
            Err(ValidationError::InvalidUrl { .. })
        ));

        let bad_button_url = catalog::update_components(
            "surface-1",
            vec![
                catalog::button(
                    "open",
                    "open-label",
                    "open",
                    catalog::context(&[("url", Value::from("//evil.example/x"))]),
                ),
                catalog::text("open-label", "Open"),
            ],
        );
        assert!(matches!(
            validate(&bad_button_url),
            Err(ValidationError::InvalidUrl { .. })
        ));

        assert_eq!(
            validate(&catalog::update_components(
                "surface-1",
                vec![
                    catalog::image("img", "/assets/cover.png", "ok"),
                    catalog::image("bound", catalog::path("/cover"), "resolved later"),
                ]
            )),
            Ok(())
        );

        let malformed_binding = catalog::update_components(
            "surface-1",
            vec![catalog::image("img", catalog::path("relative"), "bad")],
        );
        assert!(matches!(
            validate(&malformed_binding),
            Err(ValidationError::InvalidBinding { .. })
        ));

        let mut missing_components = catalog::update_components("surface-1", vec![]);
        assert!(
            missing_components
                .as_object_mut()
                .expect("update object")
                .get_mut("updateComponents")
                .and_then(Value::as_object_mut)
                .expect("updateComponents object")
                .remove("components")
                .is_some()
        );
        assert_eq!(
            validate(&missing_components),
            Err(ValidationError::MissingComponents)
        );

        let duplicate = catalog::update_components(
            "surface-1",
            vec![catalog::text("t", "One"), catalog::text("t", "Two")],
        );
        assert_eq!(
            validate(&duplicate),
            Err(ValidationError::DuplicateComponentId("t".to_owned()))
        );
    }

    #[test]
    fn update_and_delete_envelopes_validate() {
        assert_eq!(
            validate(&catalog::update_components(
                "surface-1",
                vec![catalog::text("t", "Hello")]
            )),
            Ok(())
        );
        assert_eq!(
            validate(&catalog::update_data_model(
                "surface-1",
                "/objective",
                Value::from("Ship it")
            )),
            Ok(())
        );
        assert_eq!(
            validate(&catalog::delete_surface("surface-1")),
            Err(ValidationError::ForbiddenDocumentKind("deleteSurface"))
        );
        assert_eq!(
            validate(&catalog::update_data_model("surface-1", "bad", Value::Null)),
            Err(ValidationError::InvalidPointer("bad".to_owned()))
        );
        let alias = catalog::data_model(&[
            ("version", Value::from("1.0")),
            (
                "updateDataModel",
                catalog::data_model(&[
                    ("surfaceId", Value::from("surface-1")),
                    ("dataModel", catalog::data_model(&[])),
                ]),
            ),
        ]);
        assert_eq!(validate(&alias), Ok(()));
        let empty = catalog::data_model(&[
            ("version", Value::from("1.0")),
            (
                "updateDataModel",
                catalog::data_model(&[("surfaceId", Value::from("surface-1"))]),
            ),
        ]);
        assert_eq!(validate(&empty), Err(ValidationError::MissingUpdateValue));
    }
}
