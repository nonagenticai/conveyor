#![forbid(unsafe_code)]
//! SPEC_V2 §5.8 (D69): the `@verify` id is a citation the Definition-of-Done gate matches.
//!
//! The scenario key is the slug of the scenario's name (SPEC_V2:673), and the `@verify=<id>`
//! tag is the author's own identifier. Evidence may cite either: an object naming `P2-one`
//! verifies the scenario tagged `@verify=P2-one` even though its key is `one-spec-per-card`.
//! Two scenarios sharing one `@verify` id would make that citation ambiguous, so the spec is
//! refused rather than matched to both.
//!
//! `cargo test -p conveyor-domain --test work_package_spec`.

use conveyor_domain::work_package_spec::{
    SpecError, WorkPackageSpecIn, dod, says_the_same, scenarios_in_markdown, validate,
};
use serde_json::json;

fn spec(feature: &str) -> WorkPackageSpecIn {
    WorkPackageSpecIn {
        story_persona: "a delivery owner".to_owned(),
        story_action: "the DoD gate to accept my citation".to_owned(),
        story_benefit: "evidence names the scenario the author intended".to_owned(),
        feature: feature.to_owned(),
        dor: json!({}),
    }
}

#[test]
fn an_verify_id_citation_is_accepted_or_refused() {
    // The author's id is `P2-one`; the scenario key is the slug of its name.
    let scenarios = validate(&spec(
        "Feature: one spec per card\n  @verify=P2-one\n  Scenario: one spec per card\n    Given a card\n    When the spec is written\n    Then one row exists\n",
    ))
    .expect("the feature is valid");
    assert_eq!(scenarios[0].key, "one-spec-per-card");
    assert_eq!(scenarios[0].verify, "P2-one");

    // Evidence citing the id verifies the scenario, exactly as a citation of the key does.
    let rows = dod(
        &scenarios,
        &[json!({"scenario": "P2-one", "run_id": "01930000-0000-7000-8000-000000000003"})],
    );
    assert!(
        rows[0].verified,
        "an evidence citation of @verify=P2-one must verify the scenario it tags: {:?}",
        rows[0]
    );
}

#[test]
fn a_background_is_refused_at_validation() {
    // Card mode sends one scenario per job; a Background's steps cannot travel with it, and
    // dropping them would run the scenario without the preconditions its author declared.
    let refused = validate(&spec(
        "Feature: a background\n  Background:\n    Given a shared precondition\n  @verify=P2-bg\n  Scenario: one scenario\n    Given a card\n    When the spec is written\n    Then one row exists\n",
    ))
    .expect_err("a Background cannot run in the one-scenario executor");
    match refused {
        SpecError::ScenarioInvalid(detail) => assert!(
            detail.contains("Background"),
            "the refusal names the Background: {detail}"
        ),
        other => panic!("expected a scenario refusal, got {other:?}"),
    }
}

#[test]
fn a_rule_scoped_background_is_refused_at_validation() {
    // gherkin keeps a Rule's background on the rule, not the feature; a rule's scenarios are
    // flattened into the spec, so its background would be dropped exactly as a Feature-level
    // one would.
    let refused = validate(&spec(
        "Feature: a rule background\n  Rule: a rule\n    Background:\n      Given a shared precondition\n    @verify=P2-rb\n    Scenario: one scenario\n      Given a card\n      When the spec is written\n      Then one row exists\n",
    ))
    .expect_err("a Rule-scoped Background cannot run in the one-scenario executor");
    match refused {
        SpecError::ScenarioInvalid(detail) => assert!(
            detail.contains("Background"),
            "the refusal names the Background: {detail}"
        ),
        other => panic!("expected a scenario refusal, got {other:?}"),
    }
}

#[test]
fn duplicate_verify_ids_are_refused() {
    // Two scenarios, distinct names/keys, one shared @verify id: a citation could not name
    // one of them, so the spec is refused.
    let refused = validate(&spec(
        "Feature: two scenarios\n  @verify=P2-one\n  Scenario: the first\n    Given a\n    When b\n    Then c\n\n  @verify=P2-one\n  Scenario: the second\n    Given d\n    When e\n    Then f\n",
    ))
    .expect_err("a duplicate @verify id must be refused");
    match refused {
        SpecError::ScenarioInvalid(detail) => assert!(
            detail.contains("P2-one"),
            "the refusal names the duplicated id: {detail}"
        ),
        other => panic!("expected a scenario refusal, got {other:?}"),
    }
}

/// A scenario's steps carry the structure Gherkin attaches to them: the resolved kind and text
/// in authored order, a Given's docstring and a Then's data table. The actions test carries the
/// tag; this one proves the domain shape beneath it.
#[test]
fn a_scenarios_steps_carry_their_docstring_and_data_table() {
    let scenarios = validate(&spec(
        r#"Feature: structured steps
  @verify=SPEC.2
  Scenario: a reviewed scenario reads back as written
    Given a card with a spec
      """
      the authored docstring
      """
    When the spec is read
    Then the step carries its table
      | column | value |
      | kind   | then  |
    And the arrays are unchanged
"#,
    ))
    .expect("the feature is valid");

    let steps = &scenarios[0].steps;
    assert_eq!(steps.len(), 4, "{steps:?}");

    assert_eq!(steps[0].kind, "given");
    assert_eq!(steps[0].text, "a card with a spec");
    assert_eq!(
        steps[0].docstring.as_deref().map(str::trim),
        Some("the authored docstring"),
        "the Given's docstring travels: {:?}",
        steps[0]
    );
    assert!(steps[0].table.is_none());

    assert_eq!(steps[1].kind, "when");
    assert_eq!(steps[1].text, "the spec is read");
    assert!(steps[1].docstring.is_none());
    assert!(steps[1].table.is_none());

    assert_eq!(steps[2].kind, "then");
    assert_eq!(steps[2].text, "the step carries its table");
    assert_eq!(
        steps[2].table,
        Some(vec![
            vec!["column".to_owned(), "value".to_owned()],
            vec!["kind".to_owned(), "then".to_owned()],
        ]),
        "the Then's data table travels with its header row"
    );
    assert!(steps[2].docstring.is_none());

    // `And` resolves to the preceding `Then` and keeps its context.
    assert_eq!(steps[3].kind, "then");
    assert_eq!(steps[3].text, "the arrays are unchanged");

    // Regression: the given/when/then text arrays are unchanged by the structured steps.
    assert_eq!(scenarios[0].given, vec!["a card with a spec".to_owned()]);
    assert_eq!(scenarios[0].when, vec!["the spec is read".to_owned()]);
    assert_eq!(
        scenarios[0].then,
        vec![
            "the step carries its table".to_owned(),
            "the arrays are unchanged".to_owned(),
        ]
    );
}

/// A `Scenario Outline`'s example substitution reaches the structure too: a docstring and a data
/// table cell carrying `<columns>` are expanded with the step text, so an example never reads
/// back with a placeholder the plain text has already resolved.
#[test]
fn an_outlines_docstring_and_table_are_expanded_with_its_examples() {
    let scenarios = validate(&spec(
        r#"Feature: expanded structure
  @verify=SPEC.3
  Scenario Outline: the structure follows the example
    Given a card named <name>
      """
      the docstring for <name>
      """
    When the spec is read
    Then the table says <name>
      | who  | <name> |
      | role | <role> |

    Examples:
      | name | role |
      | Ana  | lead |
"#,
    ))
    .expect("the outline is valid");

    assert_eq!(scenarios.len(), 1);
    let steps = &scenarios[0].steps;
    assert_eq!(steps[0].text, "a card named Ana");
    assert_eq!(
        steps[0].docstring.as_deref().map(str::trim),
        Some("the docstring for Ana"),
        "{:?}",
        steps[0]
    );
    assert_eq!(steps[1].text, "the spec is read");
    assert_eq!(
        steps[2].table,
        Some(vec![
            vec!["who".to_owned(), "Ana".to_owned()],
            vec!["role".to_owned(), "lead".to_owned()],
        ])
    );
}

/// The text of an issue is compared scenario by scenario, whatever stands around it.
#[test]
fn a_scenario_is_compared_with_the_text_of_an_issue() {
    let stated = "  @verify=I.1\n  Scenario: it works\n    Given a thing\n    When it is used\n\
                  \u{20}   Then it works\n";
    let card = validate(&spec(&format!(
        "Feature: a thing\n{}",
        stated.replace("@verify=I.1", "@verify=I.1 @test=a.rs::b")
    )))
    .expect("the card's spec");
    let issue = |feature: &str| format!("# The work\n\n```gherkin\n{feature}```\n\nMore text.\n");
    let same = |markdown: &str| {
        scenarios_in_markdown(markdown)
            .iter()
            .any(|scenario| says_the_same(scenario, &card[0]))
    };
    assert!(same(&issue(&format!("Feature: another title\n{stated}"))));
    assert!(same(&issue(&format!(
        "Feature: a thing\n{}",
        stated.replace("Given a thing", "Given   a thing")
    ))));
    for (from, to) in [
        ("Then it works", "Then it prints its help"),
        ("Given a thing", "Given another thing"),
        ("Scenario: it works", "Scenario: it starts"),
        ("I.1", "I.2"),
        // A block that is no valid feature states nothing.
        ("@verify=I.1", ""),
    ] {
        let changed = issue(&format!("Feature: a thing\n{}", stated.replace(from, to)));
        assert!(!same(&changed), "{changed}");
    }
    // Text outside a block of scenarios states nothing either.
    assert!(!same(&format!("Feature: a thing\n{stated}")));
}
