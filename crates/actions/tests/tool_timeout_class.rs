//! P5 (#2359) — a tool's published timeout comes from its `timeout_class`.
//!
//! @verify=TOCLASS.1
//! Scenario: The fast class publishes a 30-second tool
//!
//! The publish action resolves a class through `ToolManifest::resolved_timeout_secs`, and both
//! `manifest::validate` and the publication contract `publish::check_contract` refuse a class the
//! resolver cannot name. These tests exercise exactly those functions, so a regression in the
//! class→seconds table or in the refusal is caught without a database.

use conveyor_actions::registry::registry;
use conveyor_actions::toolkits::manifest::{self, ManifestError, ToolManifest, ToolkitManifest};
use conveyor_actions::toolkits::publish;

/// A one-tool CRM-style manifest whose read tool is a real external action (`coding_jobs.get`), so
/// `validate` and `check_contract` treat it as a genuine publication, not a bare struct.
fn crm_manifest(class: Option<&str>) -> ToolkitManifest {
    ToolkitManifest {
        key: "crm".to_owned(),
        service: "coding".to_owned(),
        destination: None,
        title: "CRM".to_owned(),
        owner: "platform".to_owned(),
        auth_adapter: "none".to_owned(),
        licence_app: None,
        status: "published".to_owned(),
        health_path: "/health".to_owned(),
        tools: vec![ToolManifest {
            key: "contacts_get".to_owned(),
            action: "coding_jobs.get".to_owned(),
            idempotency: None,
            redact: Vec::new(),
            verification: None,
            verify: None,
            timeout_class: class.map(str::to_owned),
            scope_echo: None,
        }],
    }
}

fn action_timeout_ms() -> u32 {
    registry()
        .get("coding_jobs.get")
        .expect("coding_jobs.get is a registered action")
        .timeout_ms
}

/// The slow timeout class and the agent/tool ceiling agree on 1,500 s (#3563).
///
/// @verify=timeout-ceiling-1500
#[test]
fn the_slow_ceiling_is_1500_everywhere() {
    assert_eq!(manifest::TIMEOUT_CLASS_SLOW_SECS, 1_500);
    assert_eq!(manifest::timeout_class_secs("slow"), Some(1_500));
    // conveyor#3769 P6: the capability ceiling sits 60 s above the 1,500 s tool ceiling.
    assert_eq!(conveyor_domain::capability::MAX_TIMEOUT_SECS, 1_560);
    assert_eq!(manifest::TOOL_TIMEOUT_SECS_CAP, 1_500);
}

/// The acceptance scenario: a `fast` class publishes a 30-second tool. A lower class only changes
/// *this* publish — every existing binding pins a toolkit version, so none is touched by it.
#[test]
fn crm_fast_30() {
    let manifest = crm_manifest(Some("fast"));
    manifest::validate(&manifest).expect("a fast tool is a valid manifest");
    publish::check_contract(&manifest).expect("a fast read tool is publishable");
    assert_eq!(
        manifest.tools[0].resolved_timeout_secs(action_timeout_ms()),
        30,
        "the fast class publishes a 30-second tool"
    );
}

#[test]
fn unknown_class_rejected() {
    let manifest = crm_manifest(Some("turbo"));
    assert_eq!(
        manifest::validate(&manifest),
        Err(ManifestError::InvalidTimeoutClass {
            tool: "contacts_get".to_owned(),
            value: "turbo".to_owned(),
        })
    );
    assert!(
        publish::check_contract(&manifest).is_err(),
        "publish refuses a class it cannot resolve"
    );
}

#[test]
fn absent_uses_action_spec() {
    let manifest = crm_manifest(None);
    manifest::validate(&manifest).expect("an absent class is valid");
    let expected = i32::try_from(action_timeout_ms().div_ceil(1000))
        .expect("the action budget fits in i32")
        .clamp(1, manifest::TOOL_TIMEOUT_SECS_CAP);
    assert_eq!(
        manifest.tools[0].resolved_timeout_secs(action_timeout_ms()),
        expected,
        "an absent class falls back to the action's own budget, clamped"
    );
}
