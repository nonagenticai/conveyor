#![forbid(unsafe_code)]
//! The A2UI 1.0 Basic Catalog renderer (Leptos CSR/WASM).
//!
//! * [`catalog`] — the 18 Basic Catalog components, URL/class/icon allowlists, and the
//!   surface renderer.
//! * [`bind`] — pure `@path` JSON-pointer helpers and `updateDataModel` patching.
//! * [`actions`] — click-time action payload building and the surface action POST.
//!
//! The pure helpers and their unit tests compile on the host target (`cargo test -p
//! conveyor-web --lib`); the Leptos components and `web_sys` event handling are `wasm32` only,
//! matching the rest of the web crate.
//!
//! **S3.2 API.** Render a surface with:
//!
//! ```ignore
//! use crate::surface::{SurfaceAction, SurfaceView};
//!
//! <SurfaceView document=document on_action=Callback::new(move |action: SurfaceAction| {
//!     // call actions::post_surface_action(&client, &conversation_id, &action)
//! })/>
//! ```
//!
//! `document` is the `createSurface` JSON document from the server; `SurfaceView` owns a
//! reactive data model seeded from `createSurface.dataModel`, applies input write-back and
//! Tabs/Modal local state, and calls `on_action` with a built [`SurfaceAction`]. The host wires
//! `on_action` to `POST /api/copilot/conversations/{id}/surface/actions` (the wasm32
//! `actions::post_surface_action` helper posts the payload through the web `Client`).
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

pub mod actions;
pub mod bind;
pub mod catalog;

use std::collections::HashMap;
use std::fmt;

use serde_json::{Map, Value};

#[cfg(target_arch = "wasm32")]
use leptos::prelude::*;

pub use actions::{ActionError, SurfaceAction};
pub use bind::DataModelUpdate;

/// A parsed `createSurface` document: the component map, metadata, initial data model and root
/// id. Components are addressed by id; the renderer starts at [`SurfaceDocument::root_id`].
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceDocument {
    /// `createSurface.surfaceId`.
    pub surface_id: String,
    /// `createSurface.catalogId` (the A2UI Basic Catalog).
    pub catalog_id: String,
    /// `metadata.locale` (defaults to `en`).
    pub locale: String,
    /// `metadata.direction`, normalized to `ltr` or `rtl`.
    pub direction: String,
    /// Components keyed by their `id`.
    pub components: HashMap<String, Value>,
    /// The initial data model (`createSurface.dataModel`, `{}` when absent).
    pub data_model: Value,
    /// The root component id (`createSurface.root` when present, otherwise `root`).
    pub root_id: String,
}

/// Why a surface document cannot be rendered at all. Per-component problems (unknown component
/// or icon name, dangling child id, refused URL) are stated inline in place of that component
/// and do not produce a `RenderError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// The document root is not a JSON object.
    NotObject,
    /// `version` is missing or differs from `1.0`.
    WrongVersion(String),
    /// The document has no `createSurface` envelope object.
    MissingCreateSurface,
    /// `createSurface.surfaceId` is missing or empty.
    MissingSurfaceId,
    /// `createSurface.catalogId` is missing.
    MissingCatalogId,
    /// `createSurface.catalogId` names another catalog.
    UnsupportedCatalog(String),
    /// `createSurface.components` is missing or is not a list.
    InvalidComponents,
    /// One component entry is not an object.
    InvalidComponent,
    /// One component has no non-empty string `id`.
    MissingComponentId,
    /// Two components share one id.
    DuplicateComponentId(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotObject => write!(f, "A2UI document is not a JSON object"),
            Self::WrongVersion(version) => {
                write!(f, "A2UI version is {version}, expected 1.0")
            }
            Self::MissingCreateSurface => write!(f, "document has no createSurface envelope"),
            Self::MissingSurfaceId => write!(f, "createSurface has no surfaceId"),
            Self::MissingCatalogId => write!(f, "createSurface has no catalogId"),
            Self::UnsupportedCatalog(catalog) => {
                write!(f, "catalogId {catalog:?} is not the A2UI Basic Catalog")
            }
            Self::InvalidComponents => write!(f, "createSurface components must be a list"),
            Self::InvalidComponent => write!(f, "createSurface component must be an object"),
            Self::MissingComponentId => write!(f, "component has no id"),
            Self::DuplicateComponentId(id) => write!(f, "duplicate component id {id:?}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Normalize a reading direction: an explicit `ltr`/`rtl` wins; otherwise derive it from the
/// locale (`ar` and `he` are right-to-left), matching the emitter's `Direction::for_locale`.
pub fn normalize_direction(locale: &str, direction: Option<&str>) -> String {
    match direction {
        Some("ltr") => "ltr".to_owned(),
        Some("rtl") => "rtl".to_owned(),
        _ => {
            let base = locale.split(['-', '_']).next().unwrap_or(locale);
            if base.eq_ignore_ascii_case("ar") || base.eq_ignore_ascii_case("he") {
                "rtl".to_owned()
            } else {
                "ltr".to_owned()
            }
        }
    }
}

/// Read `(locale, direction)` from the accepted metadata dialects, per key, in this precedence
/// order:
///
/// 1. canonical `metadata.{locale, direction}`;
/// 2. the extension object `metadata.extensions["nonagentic.ai/ui"].{locale, direction}`;
/// 3. the flat legacy shape `metadata.extensions.{locale, direction}`.
///
/// Each key is resolved independently, and an absent, empty or control-character value is
/// skipped so the next dialect is tried.
pub fn metadata_locale_direction(surface: &Map<String, Value>) -> (String, String) {
    let metadata = surface.get("metadata");
    let extensions = metadata.and_then(|metadata| metadata.get("extensions"));
    let legacy = extensions.and_then(|extensions| extensions.get("nonagentic.ai/ui"));
    let pick_from = |object: Option<&Value>, key: &str| -> Option<String> {
        object
            .and_then(|value| value.get(key))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty() && !value.chars().any(char::is_control))
            .map(str::to_owned)
    };
    let pick = |key: &str| -> Option<String> {
        pick_from(metadata, key)
            .or_else(|| pick_from(legacy, key))
            .or_else(|| pick_from(extensions, key))
    };
    let locale = pick("locale").unwrap_or_else(|| "en".to_owned());
    let direction = normalize_direction(&locale, pick("direction").as_deref());
    (locale, direction)
}

/// Parse a `createSurface` A2UI 1.0 document into a [`SurfaceDocument`].
///
/// Component names are **not** checked here: an unknown component name must reach the renderer
/// so it can state `Unknown A2UI component "X"` in place of that component. Duplicate ids and
/// missing ids are document-level errors.
pub fn parse_surface(document: &Value) -> Result<SurfaceDocument, RenderError> {
    let object = document.as_object().ok_or(RenderError::NotObject)?;
    match object.get("version").and_then(Value::as_str) {
        Some("1.0") => {}
        Some(version) => return Err(RenderError::WrongVersion(format!("{version:?}"))),
        None => return Err(RenderError::WrongVersion("missing".to_owned())),
    }
    let surface = object
        .get("createSurface")
        .and_then(Value::as_object)
        .ok_or(RenderError::MissingCreateSurface)?;
    let surface_id = surface
        .get("surfaceId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or(RenderError::MissingSurfaceId)?
        .to_owned();
    let catalog_id = surface
        .get("catalogId")
        .and_then(Value::as_str)
        .ok_or(RenderError::MissingCatalogId)?
        .to_owned();
    if catalog_id != catalog::BASIC_CATALOG_ID {
        return Err(RenderError::UnsupportedCatalog(catalog_id));
    }
    let (locale, direction) = metadata_locale_direction(surface);
    let components_array = surface
        .get("components")
        .and_then(Value::as_array)
        .ok_or(RenderError::InvalidComponents)?;
    let mut components = HashMap::with_capacity(components_array.len());
    for entry in components_array {
        let component = entry.as_object().ok_or(RenderError::InvalidComponent)?;
        let id = component
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or(RenderError::MissingComponentId)?
            .to_owned();
        if components.contains_key(&id) {
            return Err(RenderError::DuplicateComponentId(id));
        }
        components.insert(id, entry.clone());
    }
    let root_id = surface
        .get("root")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| "root".to_owned());
    let data_model = match surface.get("dataModel") {
        Some(Value::Null) | None => Value::Object(Map::new()),
        Some(value) => value.clone(),
    };
    Ok(SurfaceDocument {
        surface_id,
        catalog_id,
        locale,
        direction,
        components,
        data_model,
        root_id,
    })
}

/// The public surface renderer. Renders the document's root component, sets the metadata
/// direction (`dir`) and locale (`lang`) on the surface root, and reports click-time actions to
/// `on_action`.
///
/// A document that cannot be parsed renders a stated `role="alert"` error (`A2UI surface
/// error: …`); per-component errors render inline in place of the offending component.
#[cfg(target_arch = "wasm32")]
#[component]
pub fn SurfaceView(document: Value, on_action: Callback<SurfaceAction>) -> impl IntoView {
    match parse_surface(&document) {
        Err(error) => view! {
            <div class="a2ui-surface a2ui-surface-error callout warn" role="alert">
                {format!("A2UI surface error: {error}")}
            </div>
        }
        .into_any(),
        Ok(surface) => {
            let direction = surface.direction.clone();
            let locale = surface.locale.clone();
            let body = catalog::render_surface(surface, on_action);
            view! {
                <div class="a2ui-surface" dir=direction lang=locale>
                    {body}
                </div>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn document() -> Value {
        json!({
            "version": "1.0",
            "createSurface": {
                "surfaceId": "surface-intake-1",
                "catalogId": catalog::BASIC_CATALOG_ID,
                "metadata": {"locale": "en", "direction": "ltr"},
                "components": [
                    {"id": "root", "component": "Card", "child": "col"},
                    {"id": "col", "component": "Column", "children": ["title"]},
                    {"id": "title", "component": "Text", "text": {"@path": "/objective"}},
                ],
                "dataModel": {"objective": "Ship it"},
            },
        })
    }

    #[test]
    fn parses_a_create_surface_document() {
        let parsed = parse_surface(&document()).expect("valid surface document");
        assert_eq!(parsed.surface_id, "surface-intake-1");
        assert_eq!(parsed.catalog_id, catalog::BASIC_CATALOG_ID);
        assert_eq!(parsed.locale, "en");
        assert_eq!(parsed.direction, "ltr");
        assert_eq!(parsed.root_id, "root");
        assert_eq!(parsed.components.len(), 3);
        assert_eq!(parsed.data_model, json!({"objective": "Ship it"}));
        assert_eq!(
            parsed.components["title"]["component"].as_str(),
            Some("Text")
        );
    }

    #[test]
    fn create_surface_root_overrides_the_default_root_id() {
        let mut doc = document();
        doc["createSurface"]["root"] = json!("col");
        let parsed = parse_surface(&doc).expect("valid surface document");
        assert_eq!(parsed.root_id, "col");
    }

    #[test]
    fn absent_data_model_defaults_to_an_empty_object() {
        let mut doc = document();
        doc["createSurface"]
            .as_object_mut()
            .expect("createSurface")
            .remove("dataModel");
        let parsed = parse_surface(&doc).expect("valid surface document");
        assert_eq!(parsed.data_model, json!({}));
    }

    #[test]
    fn unknown_component_names_are_kept_for_the_renderer_to_report() {
        let mut doc = document();
        doc["createSurface"]["components"][2]["component"] = json!("Sparkline");
        let parsed = parse_surface(&doc).expect("parser tolerates unknown component names");
        assert_eq!(parsed.components["title"]["component"], json!("Sparkline"));
    }

    #[test]
    fn rejects_malformed_documents_with_stated_errors() {
        assert_eq!(
            parse_surface(&json!("not a document")),
            Err(RenderError::NotObject)
        );
        assert!(matches!(
            parse_surface(&json!({"version": "2.0", "createSurface": {}})),
            Err(RenderError::WrongVersion(_))
        ));
        assert_eq!(
            parse_surface(&json!({"version": "1.0"})),
            Err(RenderError::MissingCreateSurface)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "catalogId": catalog::BASIC_CATALOG_ID,
                    "components": [],
                },
            })),
            Err(RenderError::MissingSurfaceId)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {"surfaceId": "s-1", "components": []},
            })),
            Err(RenderError::MissingCatalogId)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "s-1",
                    "catalogId": "https://example.com/catalog.json",
                    "components": [],
                },
            })),
            Err(RenderError::UnsupportedCatalog(
                "https://example.com/catalog.json".to_owned()
            ))
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "s-1",
                    "catalogId": catalog::BASIC_CATALOG_ID,
                },
            })),
            Err(RenderError::InvalidComponents)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "s-1",
                    "catalogId": catalog::BASIC_CATALOG_ID,
                    "components": ["not an object"],
                },
            })),
            Err(RenderError::InvalidComponent)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "s-1",
                    "catalogId": catalog::BASIC_CATALOG_ID,
                    "components": [{"component": "Text"}],
                },
            })),
            Err(RenderError::MissingComponentId)
        );
        assert_eq!(
            parse_surface(&json!({
                "version": "1.0",
                "createSurface": {
                    "surfaceId": "s-1",
                    "catalogId": catalog::BASIC_CATALOG_ID,
                    "components": [
                        {"id": "root", "component": "Text", "text": "a"},
                        {"id": "root", "component": "Text", "text": "b"},
                    ],
                },
            })),
            Err(RenderError::DuplicateComponentId("root".to_owned()))
        );
        assert_eq!(
            RenderError::MissingSurfaceId.to_string(),
            "createSurface has no surfaceId"
        );
    }

    #[test]
    fn metadata_accepts_the_canonical_and_legacy_dialects() {
        let canonical = json!({"metadata": {"locale": "fr", "direction": "ltr"}});
        assert_eq!(
            metadata_locale_direction(canonical.as_object().unwrap()),
            ("fr".to_owned(), "ltr".to_owned())
        );
        let rtl = json!({"metadata": {"locale": "ar", "direction": "rtl"}});
        assert_eq!(
            metadata_locale_direction(rtl.as_object().unwrap()),
            ("ar".to_owned(), "rtl".to_owned())
        );
        let legacy = json!({
            "metadata": {
                "extensions": {
                    "nonagentic.ai/ui": {"locale": "he", "direction": "rtl"},
                },
            },
        });
        assert_eq!(
            metadata_locale_direction(legacy.as_object().unwrap()),
            ("he".to_owned(), "rtl".to_owned())
        );
        let extensions = json!({
            "metadata": {
                "extensions": {"locale": "de", "direction": "ltr"},
            },
        });
        assert_eq!(
            metadata_locale_direction(extensions.as_object().unwrap()),
            ("de".to_owned(), "ltr".to_owned())
        );
        let absent = json!({});
        assert_eq!(
            metadata_locale_direction(absent.as_object().unwrap()),
            ("en".to_owned(), "ltr".to_owned())
        );
        let derived_rtl = json!({"metadata": {"locale": "ar-EG"}});
        assert_eq!(
            metadata_locale_direction(derived_rtl.as_object().unwrap()),
            ("ar-EG".to_owned(), "rtl".to_owned())
        );
        // The canonical dialect wins over a legacy extension when both are present.
        let both = json!({
            "metadata": {
                "locale": "fr",
                "direction": "ltr",
                "extensions": {
                    "nonagentic.ai/ui": {"locale": "he", "direction": "rtl"},
                },
            },
        });
        assert_eq!(
            metadata_locale_direction(both.as_object().unwrap()),
            ("fr".to_owned(), "ltr".to_owned())
        );
        // Precedence among the legacy dialects: `extensions["nonagentic.ai/ui"]` wins over the
        // flat `extensions.{locale,direction}` shape, per key.
        let ui_over_flat = json!({
            "metadata": {
                "extensions": {
                    "locale": "de",
                    "direction": "ltr",
                    "nonagentic.ai/ui": {"locale": "he", "direction": "rtl"},
                },
            },
        });
        assert_eq!(
            metadata_locale_direction(ui_over_flat.as_object().unwrap()),
            ("he".to_owned(), "rtl".to_owned())
        );
        // Per key: canonical locale, then the ui extension's direction, then flat direction.
        let mixed = json!({
            "metadata": {
                "locale": "fr",
                "extensions": {
                    "locale": "de",
                    "direction": "ltr",
                    "nonagentic.ai/ui": {"direction": "rtl"},
                },
            },
        });
        assert_eq!(
            metadata_locale_direction(mixed.as_object().unwrap()),
            ("fr".to_owned(), "rtl".to_owned())
        );
        assert_eq!(normalize_direction("en", None), "ltr");
        assert_eq!(normalize_direction("ar", None), "rtl");
        assert_eq!(normalize_direction("he", Some("ltr")), "ltr");
    }
}
