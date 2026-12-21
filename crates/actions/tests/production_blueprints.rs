// @verify=UNBLOCK.1
//! The committed production blueprints and the seeded content procedures validate against the
//! registered action input schemas, and the demo-film chain is wired from real outputs.
//!
//! The schema check concretises every template placeholder to a value of the shape the target
//! schema expects (so a whole-string placeholder in an integer/array/object field is substituted
//! with a sample of that shape) and then calls the same `validate_input` the invocation path
//! uses. Unknown fields, missing required fields and wrong shapes therefore fail here rather than
//! at runtime.

use std::fs;
use std::path::{Path, PathBuf};

use conveyor_actions::spec::validate_input;
use conveyor_produce::manifest;
use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn schema_for(action: &str) -> Value {
    conveyor_actions::registry()
        .get(action)
        .unwrap_or_else(|| panic!("action {action} is not registered"))
        .input_schema()
}

fn is_placeholder(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.starts_with("{{") && trimmed.ends_with("}}") && trimmed.matches("{{").count() == 1
}

fn resolve_ref<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
        return schema;
    };
    let Some(path) = reference.strip_prefix("#/") else {
        return schema;
    };
    let mut current = root;
    for segment in path.split('/') {
        let segment = segment.replace("~1", "/").replace("~0", "~");
        match current.get(&segment) {
            Some(next) => current = next,
            None => return schema,
        }
    }
    current
}

fn merged_schema(root: &Value, schema: &Value) -> Value {
    let resolved = resolve_ref(root, schema);
    let mut out = resolved.clone();
    let Some(members) = resolved.get("allOf").and_then(Value::as_array) else {
        return out;
    };
    let Some(target) = out.as_object_mut() else {
        return out;
    };
    target.remove("allOf");
    for member in members {
        let member = merged_schema(root, member);
        if let Some(object) = member.as_object() {
            for (key, value) in object {
                match key.as_str() {
                    "required" => {
                        if let (Some(existing), Some(extra)) = (
                            target.get_mut("required").and_then(Value::as_array_mut),
                            value.as_array(),
                        ) {
                            for item in extra {
                                if !existing.contains(item) {
                                    existing.push(item.clone());
                                }
                            }
                        } else {
                            target.insert(key.clone(), value.clone());
                        }
                    }
                    "properties" => {
                        if let (Some(existing), Some(extra)) = (
                            target.get_mut("properties").and_then(Value::as_object_mut),
                            value.as_object(),
                        ) {
                            for (name, schema) in extra {
                                existing
                                    .entry(name.clone())
                                    .or_insert_with(|| schema.clone());
                            }
                        } else {
                            target.insert(key.clone(), value.clone());
                        }
                    }
                    _ => {
                        target.entry(key.clone()).or_insert_with(|| value.clone());
                    }
                }
            }
        }
    }
    out
}

fn pick_type(schema: &Value) -> Option<String> {
    match schema.get("type") {
        Some(Value::String(kind)) => Some(kind.as_str().to_owned()),
        Some(Value::Array(kinds)) => kinds
            .iter()
            .filter_map(Value::as_str)
            .find(|kind| *kind != "null")
            .map(str::to_owned),
        _ => None,
    }
}

fn is_null_only(schema: &Value) -> bool {
    match schema.get("type") {
        Some(Value::String(kind)) => kind.as_str() == "null",
        Some(Value::Array(kinds)) => {
            !kinds.is_empty() && kinds.iter().all(|kind| kind.as_str() == Some("null"))
        }
        _ => false,
    }
}

fn sample_string(schema: &Value) -> Value {
    let format = schema.get("format").and_then(Value::as_str).unwrap_or("");
    let base = match format {
        "uuid" => "00000000-0000-0000-0000-000000000000".to_owned(),
        "date" => "2026-12-18".to_owned(),
        "date-time" => "2026-12-18T00:00:00Z".to_owned(),
        "uri" | "url" => "https://example.test/x".to_owned(),
        _ => "x".to_owned(),
    };
    let min = schema.get("minLength").and_then(Value::as_u64).unwrap_or(0) as usize;
    let mut text = base;
    while text.chars().count() < min {
        text.push('x');
    }
    Value::String(text)
}

fn sample_number(schema: &Value, integer: bool) -> Value {
    let mut value = 1.0_f64;
    if let Some(min) = schema.get("minimum").and_then(Value::as_f64) {
        value = value.max(min);
    }
    if let Some(exclusive) = schema.get("exclusiveMinimum").and_then(Value::as_f64) {
        value = value.max(exclusive + 1.0);
    }
    if let Some(max) = schema.get("maximum").and_then(Value::as_f64) {
        value = value.min(max);
    }
    if let Some(exclusive) = schema.get("exclusiveMaximum").and_then(Value::as_f64) {
        value = value.min(exclusive - 1.0);
    }
    if integer {
        if value.fract() != 0.0 {
            value = value.ceil();
        }
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn sample_value(root: &Value, schema: &Value, depth: usize) -> Value {
    let schema = merged_schema(root, schema);
    if depth > 12 {
        return Value::Null;
    }
    for keyword in ["anyOf", "oneOf"] {
        if let Some(branches) = schema.get(keyword).and_then(Value::as_array) {
            for branch in branches {
                let branch = merged_schema(root, branch);
                if !is_null_only(&branch) {
                    return sample_value(root, &branch, depth + 1);
                }
            }
            if let Some(branch) = branches.first() {
                return sample_value(root, branch, depth + 1);
            }
        }
    }
    if let Some(constant) = schema.get("const") {
        return constant.clone();
    }
    if let Some(choices) = schema.get("enum").and_then(Value::as_array)
        && let Some(first) = choices.first()
    {
        return first.clone();
    }
    if let Some(kind) = pick_type(&schema) {
        match kind.as_str() {
            "null" => return Value::Null,
            "boolean" => return json!(true),
            "integer" => return sample_number(&schema, true),
            "number" => return sample_number(&schema, false),
            "string" => return sample_string(&schema),
            "array" => {
                let count = schema.get("minItems").and_then(Value::as_u64).unwrap_or(0) as usize;
                let item_schema = schema.get("items").cloned().unwrap_or(Value::Null);
                let items = (0..count)
                    .map(|_| sample_value(root, &item_schema, depth + 1))
                    .collect();
                return Value::Array(items);
            }
            "object" => {
                let mut object = serde_json::Map::new();
                let required: Vec<String> = schema
                    .get("required")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let properties = schema.get("properties").and_then(Value::as_object);
                for name in required {
                    let child = properties
                        .and_then(|map| map.get(&name))
                        .cloned()
                        .unwrap_or(Value::Null);
                    object.insert(name, sample_value(root, &child, depth + 1));
                }
                return Value::Object(object);
            }
            _ => {}
        }
    }
    if schema.get("properties").is_some() || schema.get("required").is_some() {
        let mut object_schema = serde_json::Map::new();
        object_schema.insert("type".to_owned(), json!("object"));
        if let Some(properties) = schema.get("properties") {
            object_schema.insert("properties".to_owned(), properties.clone());
        }
        if let Some(required) = schema.get("required") {
            object_schema.insert("required".to_owned(), required.clone());
        }
        return sample_value(root, &Value::Object(object_schema), depth + 1);
    }
    if schema.get("items").is_some() {
        let mut array_schema = serde_json::Map::new();
        array_schema.insert("type".to_owned(), json!("array"));
        if let Some(items) = schema.get("items") {
            array_schema.insert("items".to_owned(), items.clone());
        }
        if let Some(min_items) = schema.get("minItems") {
            array_schema.insert("minItems".to_owned(), min_items.clone());
        }
        return sample_value(root, &Value::Object(array_schema), depth + 1);
    }
    Value::String("x".to_owned())
}

fn concretize(root: &Value, schema: &Value, template: &Value, depth: usize) -> Value {
    let schema_here = merged_schema(root, schema);
    if let Some(text) = template.as_str() {
        if is_placeholder(text) {
            return sample_value(root, &schema_here, depth + 1);
        }
        if text.contains("{{") && text.contains("}}") {
            let mut out = String::new();
            let mut rest = text;
            while let Some(start) = rest.find("{{") {
                out.push_str(&rest[..start]);
                if let Some(end) = rest[start..].find("}}") {
                    out.push('x');
                    rest = &rest[start + end + 2..];
                } else {
                    rest = &rest[start..];
                    break;
                }
            }
            out.push_str(rest);
            return Value::String(out);
        }
        return template.clone();
    }
    match template {
        Value::Array(items) => {
            let item_schema = schema_here.get("items").cloned().unwrap_or(Value::Null);
            Value::Array(
                items
                    .iter()
                    .map(|item| concretize(root, &item_schema, item, depth + 1))
                    .collect(),
            )
        }
        Value::Object(object) => {
            let properties = schema_here.get("properties").and_then(Value::as_object);
            let additional = schema_here.get("additionalProperties");
            let mut out = serde_json::Map::new();
            for (name, value) in object {
                let child = properties
                    .and_then(|map| map.get(name))
                    .cloned()
                    .or_else(|| additional.filter(|value| value.is_object()).cloned())
                    .unwrap_or(Value::Null);
                let concrete = if child.is_null() {
                    value.clone()
                } else {
                    concretize(root, &child, value, depth + 1)
                };
                out.insert(name.clone(), concrete);
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn validate_template(label: &str, action: &str, template: &Value) {
    let schema = schema_for(action);
    let concrete = concretize(&schema, &schema, template, 0);
    let errors = validate_input(&schema, &concrete);
    assert!(
        errors.is_empty(),
        "{label} ({action}) does not validate against the action schema: {errors:?}\ntemplate: {template}\nconcrete: {concrete}"
    );
}

// @verify=UNBLOCK.1
#[test]
fn blueprints_validate_and_wire_the_film_chain() {
    let names = conveyor_actions::registry().names();

    for key in ["demo_video", "lesson", "promo"] {
        let path = repo_root().join(format!("crates/produce/blueprints/{key}.json"));
        let raw = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let loaded = manifest::load(&raw, &names)
            .unwrap_or_else(|error| panic!("load blueprint {key}: {error}"));
        assert!(
            loaded.unresolved.is_empty(),
            "{key}: committed phases name unregistered actions: {:?}",
            loaded.unresolved
        );
        for phase in &loaded.blueprint.phases {
            validate_template(&format!("{key}/{}", phase.id), &phase.action, &phase.params);
        }
    }

    // Every seeded procedure step template validates against the action it names.
    let document = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    for section in ["stages", "procedures"] {
        let rows = document[section]
            .as_array()
            .unwrap_or_else(|| panic!("content-produce-procedures {section} is an array"));
        for row in rows {
            let key = row["key"].as_str().expect("a content row key");
            let steps = row["steps"].as_array().expect("content row steps");
            for (index, step) in steps.iter().enumerate() {
                let action = step["action"].as_str().expect("a step action");
                let template = step
                    .get("input_template")
                    .unwrap_or_else(|| panic!("{key} step {} has no input_template", index + 1));
                validate_template(
                    &format!("seed/{section}/{key} step {}", index + 1),
                    action,
                    template,
                );
            }
        }
    }

    // The demo_video chain is wired by real output references, in dependency order.
    let demo_path = repo_root().join("crates/produce/blueprints/demo_video.json");
    let demo = read_json(&demo_path);
    let phases = demo["phases"].as_array().expect("demo_video phases");
    let phase = |id: &str| {
        phases
            .iter()
            .find(|phase| phase["id"] == json!(id))
            .unwrap_or_else(|| panic!("demo_video has no phase {id}"))
    };
    let position = |id: &str| {
        phases
            .iter()
            .position(|phase| phase["id"] == json!(id))
            .unwrap_or_else(|| panic!("demo_video has no phase {id}"))
    };
    let step = |id: &str| position(id) + 1;
    let output_ref =
        |id: &str, field: &str| json!(format!("{{{{ steps.{}.output.{field} }}}}", step(id)));
    let input_ref =
        |id: &str, field: &str| json!(format!("{{{{ run.inputs.phases.{id}.{field} }}}}"));

    for id in [
        "film_storyboard",
        "vo_pack",
        "film_timeline",
        "screen_capture",
        "static_insert",
        "demo_film",
        "verify_recording",
    ] {
        let _ = phase(id);
    }
    assert!(position("film_storyboard") < position("vo_pack"));
    assert!(position("vo_pack") < position("film_timeline"));
    assert!(position("film_timeline") < position("screen_capture"));
    assert!(position("screen_capture") < position("static_insert"));
    assert!(position("film_timeline") < position("demo_film"));
    assert!(position("demo_film") < position("verify_recording"));
    assert!(position("demo_film") < position("publish"));
    assert_eq!(
        phase("screen_capture")["action"],
        json!("media.record_browser"),
        "the demo keeps its browser screen-capture phase for the studio chain"
    );
    assert_eq!(
        phase("screen_capture")["params"]["url"],
        input_ref("screen_capture", "url"),
        "screen_capture reads the caller's url"
    );

    assert_eq!(
        phase("vo_pack")["params"]["storyboard"],
        output_ref("film_storyboard", "document_id"),
        "vo_pack aligns against the storyboard"
    );
    assert_eq!(
        phase("film_timeline")["params"]["storyboard_document"],
        output_ref("film_storyboard", "document_id"),
        "film_timeline consumes the storyboard document"
    );
    assert_eq!(
        phase("film_timeline")["params"]["voice_over_document"],
        output_ref("vo_pack", "timing_document_id"),
        "film_timeline consumes the voice-over timing document"
    );
    assert_eq!(
        phase("demo_film")["params"]["timeline_document"],
        output_ref("film_timeline", "document_id"),
        "demo_film composes the film from the timeline document"
    );
    assert_eq!(
        phase("demo_film")["params"]["deck"],
        input_ref("demo_film", "deck"),
        "demo_film receives the deck so slide chapters work"
    );
    assert_eq!(
        phase("verify_recording")["params"]["film_document"],
        output_ref("demo_film", "film_document_id"),
        "verify_recording verifies the composed film"
    );
    assert_eq!(
        phase("verify_recording")["params"]["expected_duration_seconds"],
        output_ref("demo_film", "duration_s"),
        "verify_recording checks the composed film's measured duration"
    );
    assert_eq!(
        phase("publish")["params"]["document_id"],
        output_ref("demo_film", "film_document_id"),
        "publish uploads the composed film document, never the caller's raw document_id"
    );
    assert_ne!(
        phase("publish")["params"]["document_id"],
        input_ref("publish", "document_id"),
        "publish no longer takes the uploaded document id from the caller"
    );
    assert_eq!(
        phase("publish")["params"]["title"],
        input_ref("publish", "title"),
        "publish keeps the caller's title"
    );
    assert_eq!(
        phase("publish")["params"]["privacy"],
        input_ref("publish", "privacy"),
        "publish keeps the caller's privacy"
    );

    let file_map = phase("package")["params"]["file_map"]
        .as_array()
        .expect("package file_map is an array");
    let mapped = |path: &str| {
        file_map
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("package file_map has no {path} entry"))
    };
    assert_eq!(
        mapped("film/storyboard.json")["document_id"],
        output_ref("film_storyboard", "document_id")
    );
    assert_eq!(
        mapped("film/timeline.json")["document_id"],
        output_ref("film_timeline", "document_id")
    );
    assert_eq!(
        mapped("capture/static-insert.html")["document_id"],
        output_ref("static_insert", "document.id")
    );
    assert_eq!(
        mapped("vo/timing.json")["document_id"],
        output_ref("vo_pack", "timing_document_id")
    );
    assert_eq!(
        mapped("film/marks.json")["document_id"],
        output_ref("demo_film", "marks_document_id")
    );
    assert_eq!(
        mapped("film/demo-film.mp4")["document_id"],
        output_ref("demo_film", "film_document_id")
    );
    assert_eq!(
        mapped("film/verification.json")["document_id"],
        output_ref("verify_recording", "report_document_id")
    );
    assert!(
        file_map
            .iter()
            .all(|entry| entry["document_id"] != output_ref("screen_capture", "job_id")),
        "screen_capture's job id is not a document id and must not be wired into the package's file map"
    );
}
