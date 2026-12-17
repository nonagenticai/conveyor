//! #2743 (F5) — the pure half of `analyse.design_tokens`: unresolved and cyclic custom-property
//! expressions are reported with their property name and raw value, and no token is invented.

use conveyor_analysis::design_tokens::{CssSource, analyse};

// @verify=DT.P1.3
#[test]
fn unresolved_and_cyclic_properties_are_reported() {
    let css = r#"
        :root {
            --undefined-ref: var(--does-not-exist);
            --cycle-a: var(--cycle-b);
            --cycle-b: var(--cycle-a);
            --blended: color-mix(in srgb, #ffffff, #000000);
            --valid: #123456;
        }
    "#;
    let source = CssSource::document("doc-css", "hash-css", css);
    let analysis = analyse(&[source], Some("Unresolved"));

    let entry = |property: &str| {
        analysis
            .unresolved
            .iter()
            .find(|entry| entry.property == property)
            .unwrap_or_else(|| panic!("{property} must appear in the unresolved list"))
    };

    let undefined = entry("--undefined-ref");
    assert_eq!(undefined.raw_value, "var(--does-not-exist)");
    assert_eq!(undefined.reason, "undefined_custom_property");
    assert_eq!(undefined.selector, ":root");
    assert_eq!(undefined.source, "doc-css");
    assert_eq!(undefined.content_hash, "hash-css");

    let cycle_a = entry("--cycle-a");
    assert_eq!(cycle_a.raw_value, "var(--cycle-b)");
    assert_eq!(cycle_a.reason, "cyclic_var");
    let cycle_b = entry("--cycle-b");
    assert_eq!(cycle_b.raw_value, "var(--cycle-a)");
    assert_eq!(cycle_b.reason, "cyclic_var");

    let blended = entry("--blended");
    assert_eq!(blended.raw_value, "color-mix(in srgb, #ffffff, #000000)");
    assert_eq!(blended.reason, "unsupported_expression");

    // No colour token, and no profile colour, is invented for an unresolved expression.
    for property in ["--undefined-ref", "--cycle-a", "--cycle-b", "--blended"] {
        assert!(
            !analysis
                .tokens
                .iter()
                .any(|token| token.property == property),
            "{property} must not become a token"
        );
    }
    assert_eq!(analysis.tokens.len(), 1, "{:?}", analysis.tokens);
    let valid = &analysis.tokens[0];
    assert_eq!(valid.property, "--valid");
    assert_eq!(valid.kind, "color");
    assert_eq!(valid.resolved_light, "#123456");
    assert_eq!(valid.resolved_dark, "#123456");
    assert_eq!(valid.content_hash, "hash-css");
    assert_eq!(analysis.profile.palette.background, "");
}
