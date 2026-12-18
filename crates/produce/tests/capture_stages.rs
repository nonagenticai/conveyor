//! #2109 P5.1 — the four capture stages carry their capture fields and a sealed-session reference.
//!
//! @verify=M5A-BC-5.1 — `demo_video`/`screen_capture`, `generic`/`site_capture`,
//! `generic`/`motion_graphics` and `lesson`/`record` bind `media.record_browser` with the capture
//! fields as references to the caller's phase input, and a session reference — never an inline
//! cookie payload or password. The committed document is the node's template, so the same
//! published workflow serves every run's values.

use std::collections::BTreeMap;

use conveyor_domain::template::{TemplateCtx, resolve};
use conveyor_produce::define;
use conveyor_produce::manifest;
use serde_json::{Value, json};

/// The four capture phases the issue names, as `(blueprint key, phase id)`.
const CAPTURE_STAGES: [(&str, &str); 4] = [
    ("demo_video", "screen_capture"),
    ("generic", "site_capture"),
    ("generic", "motion_graphics"),
    ("lesson", "record"),
];

const CAPTURE_FIELDS: [&str; 6] = ["url", "session", "duration_ms", "fps", "width", "height"];

/// Whether a phase takes a caller input, matching `define::build`'s rule: an empty-params phase
/// takes the caller's whole input, and a phase whose committed params read its own caller input
/// names the fields the caller supplies. A phase whose params are self-contained (run/step
/// references only) refuses a caller input, so it gets no entry here.
fn needs_caller_input(phase: &manifest::Phase) -> bool {
    let own = format!("run.inputs.phases.{}", phase.id);
    fn has_own(value: &Value, own: &str) -> bool {
        match value {
            Value::String(text) => text.contains(own),
            Value::Array(items) => items.iter().any(|item| has_own(item, own)),
            Value::Object(map) => map.values().any(|item| has_own(item, own)),
            _ => false,
        }
    }
    match &phase.params {
        Value::Object(map) => map.is_empty() || has_own(&phase.params, &own),
        _ => false,
    }
}

#[test]
// @verify=M5A-BC-5.1
fn the_capture_stages_carry_the_capture_fields() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert_eq!(CAPTURE_STAGES.len(), 4);

    for (blueprint_key, phase_id) in CAPTURE_STAGES {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == blueprint_key)
            .unwrap_or_else(|| panic!("blueprint {blueprint_key:?} is committed"));
        let phase = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == phase_id)
            .unwrap_or_else(|| panic!("{blueprint_key}/{phase_id} is committed"));
        assert_eq!(phase.action, "media.record_browser");

        let params = phase
            .params
            .as_object()
            .unwrap_or_else(|| panic!("{blueprint_key}/{phase_id}: committed capture params"));
        for field in CAPTURE_FIELDS {
            let expected = format!("{{{{ run.inputs.phases.{phase_id}.{field} }}}}");
            assert_eq!(
                params.get(field).and_then(Value::as_str),
                Some(expected.as_str()),
                "{blueprint_key}/{phase_id}: {field} must be the caller's input reference"
            );
        }
        assert_eq!(
            params.get("allow_network"),
            Some(&json!(true)),
            "{blueprint_key}/{phase_id}: a public web capture needs the egress flag"
        );

        // The session is a reference: no cookie value, storage-state payload or password is
        // committed into the blueprint.
        let rendered = phase.params.to_string();
        for forbidden in ["cookies", "storageState", "password", "value"] {
            assert!(
                !rendered.contains(forbidden),
                "{blueprint_key}/{phase_id} commits an inline credential fragment {forbidden:?}: \
                 {rendered}"
            );
        }

        // The committed document is the node template, and the caller's phase input resolves it.
        let caller = json!({
            "url": "https://example.test/",
            "session": {"cookies": [{"name": "sid", "value": "SEALED-BY-THE-ACTION"}]},
            "duration_ms": 5000,
            "fps": 25,
            "width": 1280,
            "height": 720,
            "part_id": "motion-1",
            "motion_html": "<html><body>motion page</body></html>",
            "title_card": true,
            "ken_burns": {"from": {"scale": 1.0}, "to": {"scale": 1.08}},
            "slide_durations_ms": [3200, 4100],
            "title_card_duration_ms": 1800,
        });
        let inputs: BTreeMap<String, Value> = blueprint
            .phases
            .iter()
            .filter(|phase| needs_caller_input(phase))
            .map(|phase| {
                if phase.id == phase_id {
                    (phase.id.clone(), caller.clone())
                } else {
                    (phase.id.clone(), json!({}))
                }
            })
            .collect();
        let definition = define::build(blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{blueprint_key}/{phase_id}: {error}"));
        let node = definition
            .nodes
            .iter()
            .find(|node| node.id == phase_id)
            .expect("the capture node");
        let context = TemplateCtx {
            run: json!({"inputs": define::run_inputs(&inputs)}),
            steps: Vec::new(),
            card: json!({}),
            board: json!({}),
            process: json!({}),
            loops: json!({}),
            nodes: json!({}),
            position: 1,
        };
        let resolved = resolve(
            node.input_template.as_ref().expect("the capture template"),
            &context,
        )
        .unwrap_or_else(|error| panic!("{blueprint_key}/{phase_id}: {error}"));
        assert_eq!(resolved["url"], json!("https://example.test/"));
        assert_eq!(resolved["duration_ms"], json!(5000));
        assert_eq!(resolved["fps"], json!(25));
        assert_eq!(resolved["width"], json!(1280));
        assert_eq!(resolved["height"], json!(720));
        // The value is only the caller's sealed reference; the action seals it before enqueue.
        assert_eq!(
            resolved["session"]["cookies"][0]["value"],
            json!("SEALED-BY-THE-ACTION")
        );
    }
}
