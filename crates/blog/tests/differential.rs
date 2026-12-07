//! B09.1 differential — the Rust parser equals the pinned `scripts/blog_check.py:parse_manifest`
//! on the whole committed corpus, not just one fixture.
//!
//! The corpus is every `contract/*.html` and `corpus/*.html` fixture. The oracle is the pinned
//! Python function (commit `e181075b3bc3`), run with `python3 -I` so no directory can shadow its
//! imports.

mod common;

use conveyor_blog::parse_manifest;

#[test]
fn corpus_parse_matches_pinned_python() {
    let fixtures = common::all_articles();
    assert!(
        fixtures.len() >= 18,
        "the differential corpus is too small: {} articles",
        fixtures.len()
    );

    let mut compared = 0usize;
    for path in fixtures {
        let text = std::fs::read_to_string(&path).expect("read a fixture");
        let python = common::python_parse(&path);
        let python_fields = python.get("fields").and_then(|value| value.as_object());

        match parse_manifest(&text) {
            Some(rust) => {
                let fields = python_fields
                    .unwrap_or_else(|| panic!("{} has no fields from Python", path.display()));
                assert_eq!(
                    rust.fields.len(),
                    fields.len(),
                    "{} field count",
                    path.display()
                );
                for (key, value) in &rust.fields {
                    assert_eq!(
                        Some(value.as_str()),
                        fields.get(key).and_then(|value| value.as_str()),
                        "{} field {key}",
                        path.display()
                    );
                }
                assert_eq!(
                    Some(rust.body.as_str()),
                    python.get("body").and_then(|value| value.as_str()),
                    "{} body",
                    path.display()
                );
            }
            None => assert!(
                python_fields.is_none(),
                "{} parsed in Python but not in Rust",
                path.display()
            ),
        }
        compared += 1;
    }

    assert_eq!(compared, common::all_articles().len());
}
