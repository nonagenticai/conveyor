//! `prompt_findings.apply` section updates — `apply_finding` over non-`system` sections.
//!
//! A non-system section carries a selector, a budget and a required flag rather than literal
//! template text. Its `rewrite` replacement is a JSON object naming any of `selector`,
//! `budget_chars` and `required`; `remove` is allowed for any section kind while the
//! last-section refusal stays; `system` sections keep the literal template behaviour.

use conveyor_domain::prompt::{PromptDefinition, PromptSection, PromptSource};
use conveyor_domain::prompt_audit::{ApplyError, FindingAction, FindingApplication, apply_finding};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The identity the audit records for one section: template for `system`, selector JSON otherwise.
fn section_sha(section: &PromptSection) -> String {
    if section.source == PromptSource::System {
        sha256_hex(&section.template)
    } else {
        sha256_hex(&serde_json::to_string(&section.selector).expect("serialise the selector"))
    }
}

fn section(
    position: i32,
    source: PromptSource,
    required: bool,
    template: &str,
    selector: Value,
    budget_chars: Option<u32>,
) -> PromptSection {
    PromptSection {
        position,
        source,
        required,
        template: template.to_owned(),
        selector,
        budget_chars,
    }
}

fn base_recipe() -> PromptDefinition {
    PromptDefinition {
        key: "apply_sections".to_owned(),
        version: 1,
        title: "Apply sections".to_owned(),
        sections: vec![
            section(
                1,
                PromptSource::System,
                true,
                "You audit prompts.",
                json!({}),
                None,
            ),
            section(
                2,
                PromptSource::Memory,
                false,
                "",
                json!({"limit": 4}),
                None,
            ),
            section(
                3,
                PromptSource::Knowledge,
                false,
                "",
                json!({"query": "the ticket"}),
                Some(900),
            ),
        ],
        budget_chars: None,
    }
}

fn finding(
    base: &PromptDefinition,
    action: FindingAction,
    position: i32,
    replacement: Option<&str>,
) -> FindingApplication {
    let section = base
        .sections
        .iter()
        .find(|section| section.position == position)
        .expect("the target section exists");
    FindingApplication {
        action,
        replacement: replacement.map(str::to_owned),
        section_position: position,
        section_sha256: section_sha(section),
        prompt_version: 1,
    }
}

#[test]
fn rewrite_updates_a_non_system_selector() {
    let base = base_recipe();
    let rewrite = finding(
        &base,
        FindingAction::Rewrite,
        2,
        Some(r#"{"selector":{"kinds":["fact"],"limit":2}}"#),
    );
    let sections = apply_finding(&base, &rewrite, false).expect("the selector update applies");
    assert_eq!(sections[1].selector, json!({"kinds": ["fact"], "limit": 2}));
    assert_eq!(sections[1].template, "", "the template is untouched");
    assert!(!sections[1].required, "unmentioned fields keep their value");
    assert_eq!(sections[1].budget_chars, None);
    assert_eq!(sections[0], base.sections[0]);
    assert_eq!(sections[2], base.sections[2]);
}

#[test]
fn rewrite_updates_budget_and_required_and_null_clears_budget() {
    let base = base_recipe();
    let update = finding(
        &base,
        FindingAction::Rewrite,
        2,
        Some(r#"{"budget_chars":1200,"required":true}"#),
    );
    let sections =
        apply_finding(&base, &update, false).expect("the budget/required update applies");
    assert_eq!(sections[1].budget_chars, Some(1200));
    assert!(sections[1].required);
    assert_eq!(
        sections[1].selector,
        json!({"limit": 4}),
        "the selector is untouched"
    );

    // An explicit null clears a budget; an absent key keeps it.
    let clear = finding(
        &base,
        FindingAction::Rewrite,
        3,
        Some(r#"{"budget_chars":null}"#),
    );
    let cleared = apply_finding(&base, &clear, false).expect("null clears the section budget");
    assert_eq!(cleared[2].budget_chars, None);

    let keep = finding(
        &base,
        FindingAction::Rewrite,
        3,
        Some(r#"{"required":true}"#),
    );
    let kept = apply_finding(&base, &keep, false).expect("absent budget keeps 900");
    assert_eq!(kept[2].budget_chars, Some(900));
    assert!(kept[2].required);
}

#[test]
fn rewrite_refuses_an_invalid_non_system_replacement() {
    let base = base_recipe();
    let position = 2;
    let invalid = [
        None,
        Some("   "),
        Some("plain text, not JSON"),
        Some("[]"),
        Some("{}"),
        Some(r#"{"unknown":true}"#),
        Some(r#"{"selector":42}"#),
        Some(r#"{"selector":[]}"#),
        Some(r#"{"budget_chars":0}"#),
        Some(r#"{"budget_chars":-5}"#),
        Some(r#"{"budget_chars":"500"}"#),
        Some(r#"{"required":"yes"}"#),
    ];
    for replacement in invalid {
        let rewrite = finding(&base, FindingAction::Rewrite, position, replacement);
        let refused = apply_finding(&base, &rewrite, false)
            .expect_err("an invalid replacement must be refused");
        assert!(
            matches!(refused, ApplyError::NotApplicable(_)),
            "{replacement:?} produced {refused:?}"
        );
    }
}

#[test]
fn remove_is_allowed_for_a_non_system_section() {
    let base = base_recipe();
    let remove = finding(&base, FindingAction::Remove, 2, None);
    let sections = apply_finding(&base, &remove, false).expect("a memory section is removable");
    assert_eq!(sections.len(), 2);
    assert!(sections.iter().all(|section| section.position != 2));
    assert_eq!(sections[0].source, PromptSource::System);
    assert_eq!(sections[1].source, PromptSource::Knowledge);
}

#[test]
fn remove_refuses_the_last_section_even_when_it_is_not_system() {
    let mut base = base_recipe();
    base.sections.retain(|section| section.position == 2);
    let remove = finding(&base, FindingAction::Remove, 2, None);
    let refused = apply_finding(&base, &remove, false).expect_err("the last section stays");
    assert!(
        matches!(&refused, ApplyError::NotApplicable(detail) if detail.contains("last section")),
        "{refused:?}"
    );
}

#[test]
fn system_sections_keep_the_literal_rewrite_add_and_remove_behaviour() {
    let base = base_recipe();

    // A system rewrite sets the template to the literal replacement text (never parsed as JSON).
    let literal = r#"{"selector":{"limit":1}}"#;
    let rewrite = finding(&base, FindingAction::Rewrite, 1, Some(literal));
    let rewritten = apply_finding(&base, &rewrite, false).expect("system rewrite applies");
    assert_eq!(rewritten[0].template, literal);
    assert_eq!(rewritten[0].selector, json!({}));

    // Blank or absent replacement text is refused on a system section.
    for replacement in [None, Some("   ")] {
        let blank = finding(&base, FindingAction::Rewrite, 1, replacement);
        assert!(matches!(
            apply_finding(&base, &blank, false),
            Err(ApplyError::NotApplicable(_))
        ));
    }

    // Add appends a new non-required system section at max(position) + 1. Its
    // `section_position` names the section the finding was recorded against.
    let add = finding(
        &base,
        FindingAction::Add,
        1,
        Some("Always cite the card id."),
    );
    let added = apply_finding(&base, &add, false).expect("add applies");
    assert_eq!(added.len(), 4);
    assert_eq!(added[3].position, 4);
    assert_eq!(added[3].source, PromptSource::System);
    assert!(!added[3].required);
    assert_eq!(added[3].template, "Always cite the card id.");

    // Remove deletes a system section when another remains.
    let remove = finding(&base, FindingAction::Remove, 1, None);
    let removed = apply_finding(&base, &remove, false).expect("system remove applies");
    assert_eq!(removed.len(), 2);
    assert!(removed.iter().all(|section| section.position != 1));
}

#[test]
fn a_non_system_finding_recorded_with_the_audit_descriptor_sha_applies() {
    let base = base_recipe();
    let descriptor = json!({
        "source_kind": "memory",
        "required": false,
        "selector": base.sections[1].selector,
        "budget_chars": Value::Null,
    });
    let mut rewrite = finding(
        &base,
        FindingAction::Rewrite,
        2,
        Some(r#"{"required":true}"#),
    );
    rewrite.section_sha256 =
        sha256_hex(&serde_json::to_string(&descriptor).expect("serialise the descriptor"));
    let applied = apply_finding(&base, &rewrite, false).expect("the descriptor identity matches");
    assert!(applied[1].required);
}

#[test]
fn non_system_sections_are_refused_as_stale_when_the_selector_changed() {
    let base = base_recipe();
    let mut rewrite = finding(
        &base,
        FindingAction::Rewrite,
        2,
        Some(r#"{"required":true}"#),
    );
    rewrite.section_sha256 = sha256_hex(r#"{"limit":99}"#);
    assert!(matches!(
        apply_finding(&base, &rewrite, false),
        Err(ApplyError::Stale(_))
    ));
    // With allow_stale the section still exists at the recorded position, so it applies.
    let applied = apply_finding(&base, &rewrite, true).expect("allow_stale applies");
    assert!(applied[1].required);
    assert_eq!(applied[1].selector, json!({"limit": 4}));
}
