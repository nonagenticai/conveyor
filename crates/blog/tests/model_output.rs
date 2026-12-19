//! Tests for the shared strict model-output JSON extractor.

use conveyor_blog::model_output::{ModelJsonError, extract_json, extract_json_object};
use serde_json::json;

/// `@verify=BLR.1`
#[test]
fn extractor_accepts_pure_fenced_prose_and_citations() {
    // Pure JSON object and array of objects.
    assert_eq!(
        extract_json(r#"{"source_id":"src-01","claims":[]}"#).expect("pure object"),
        json!({"source_id": "src-01", "claims": []})
    );
    assert_eq!(
        extract_json(r#"[{"source_id":"src-02"},{"source_id":"src-03"}]"#).expect("pure array"),
        json!([{"source_id": "src-02"}, {"source_id": "src-03"}])
    );

    // Fenced ```json block.
    assert_eq!(
        extract_json("```json\n{\"source_id\":\"src-04\"}\n```").expect("fenced json"),
        json!({"source_id": "src-04"})
    );
    // Fenced unlabelled block, object and array of objects.
    assert_eq!(
        extract_json("```\n{\"source_id\":\"src-05\"}\n```").expect("unlabelled fence"),
        json!({"source_id": "src-05"})
    );
    assert_eq!(
        extract_json("```\n[{\"source_id\":\"src-06\"},{\"source_id\":\"src-07\"}]\n```")
            .expect("unlabelled fence array"),
        json!([{"source_id": "src-06"}, {"source_id": "src-07"}])
    );
    // Same-line language tag and uppercase tag.
    assert_eq!(
        extract_json("```JSON {\"source_id\":\"src-08\"}```").expect("same-line tag"),
        json!({"source_id": "src-08"})
    );

    // Prose plus fence.
    assert_eq!(
        extract_json("Here is the reference:\n```json\n{\"source_id\":\"src-09\"}\n```\nDone.")
            .expect("prose with fence"),
        json!({"source_id": "src-09"})
    );

    // Prose around one object.
    assert_eq!(
        extract_json(
            "After reading the source, the result is {\"source_id\":\"src-10\"} and that is final."
        )
        .expect("prose around object"),
        json!({"source_id": "src-10"})
    );

    // An incidental prose citation `[1]` does not mask the real object.
    assert_eq!(
        extract_json("As shown in [1], the reference is {\"source_id\":\"src-11\"}.")
            .expect("citation plus object"),
        json!({"source_id": "src-11"})
    );
    // A prose citation that is not valid JSON brackets (e.g. `[Smith 2020]`) is also incidental.
    assert_eq!(
        extract_json("As shown in [Smith 2020], the reference is {\"source_id\":\"src-11b\"}.")
            .expect("textual citation plus object"),
        json!({"source_id": "src-11b"})
    );

    // A prose citation plus an array of objects still yields the array of objects.
    assert_eq!(
        extract_json("See [2] for both: [{\"source_id\":\"src-12\"},{\"source_id\":\"src-13\"}].")
            .expect("citation plus array of objects"),
        json!([{"source_id": "src-12"}, {"source_id": "src-13"}])
    );

    // A citation in prose does not collide with a fenced JSON object.
    assert_eq!(
        extract_json("See [1].\n```json\n{\"source_id\":\"src-14\"}\n```")
            .expect("citation plus fence"),
        json!({"source_id": "src-14"})
    );

    // An object (or fenced object) is what the object-only helper returns.
    assert_eq!(
        extract_json_object("```json\n{\"verdict\":\"pass\"}\n```").expect("object helper"),
        json!({"verdict": "pass"})
    );
}

/// `@verify=BLR.2`
#[test]
fn extractor_refuses_malformed_ambiguous_and_non_object() {
    // No JSON at all.
    assert_eq!(
        extract_json("I could not find any usable evidence.").expect_err("prose"),
        ModelJsonError::Missing
    );
    assert_eq!(
        extract_json("   ").expect_err("empty"),
        ModelJsonError::Missing
    );

    // Malformed JSON candidate.
    assert!(matches!(
        extract_json("The answer is {\"source_id\": }.").expect_err("malformed"),
        ModelJsonError::Malformed(_)
    ));
    assert!(matches!(
        extract_json("```json\n{\"source_id\": }\n```").expect_err("malformed fenced"),
        ModelJsonError::Malformed(_)
    ));

    // Malformed outer JSON is never recovered as a nested fragment.
    assert!(
        extract_json("{\"broken\": {\"source_id\":\"src-09\"}").is_err(),
        "unbalanced outer object must refuse"
    );

    // Two structured candidates are ambiguous.
    assert_eq!(
        extract_json("First {\"a\":1} then {\"b\":2}.").expect_err("two objects"),
        ModelJsonError::Ambiguous
    );
    assert_eq!(
        extract_json("```json\n{\"a\":1}\n```\n```json\n{\"b\":2}\n```")
            .expect_err("two fenced objects"),
        ModelJsonError::Ambiguous
    );
    assert_eq!(
        extract_json("{\"a\":1} [{\"b\":2}]").expect_err("object plus array"),
        ModelJsonError::Ambiguous
    );
    assert_eq!(
        extract_json("{\"a\":1} ```json\n{\"b\":2}\n```")
            .expect_err("prose object plus fenced object"),
        ModelJsonError::Ambiguous
    );

    // A malformed candidate beside a valid one is still malformed, never silently ignored.
    assert!(matches!(
        extract_json("{\"a\": } {\"b\":2}").expect_err("malformed beside valid"),
        ModelJsonError::Malformed(_)
    ));
    // JSON inside a non-JSON fence is not the answer.
    assert_eq!(
        extract_json("```python\n{\"a\": 1}\n```").expect_err("python fence"),
        ModelJsonError::Missing
    );

    // Scalars, arrays of non-objects and empty arrays are not structured answers.
    for text in [
        "42",
        "null",
        "\"just a string\"",
        "[\"just a string\", 42]",
        "[]",
        "```json\n[\"just a string\", 42]\n```",
        "As shown in [1].",
    ] {
        assert_eq!(
            extract_json(text).expect_err("non-structured answer must refuse"),
            ModelJsonError::NotStructured,
            "text: {text:?}"
        );
    }
}

#[test]
fn extractor_refuses_scalar_and_non_object_shapes_with_typed_errors() {
    assert_eq!(
        extract_json("42").expect_err("scalar"),
        ModelJsonError::NotStructured
    );
    assert_eq!(
        extract_json("```json\n[\"just a string\", 42]\n```").expect_err("array of non-objects"),
        ModelJsonError::NotStructured
    );
    assert_eq!(
        extract_json("As shown in [1].").expect_err("incidental array only"),
        ModelJsonError::NotStructured
    );
    assert_eq!(
        extract_json_object("[{\"a\":1}]").expect_err("array is not an object"),
        ModelJsonError::NotObject
    );
}
