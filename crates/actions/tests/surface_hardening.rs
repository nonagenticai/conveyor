// @verify=SURFACE-CAPS.1.1 — over_component_cap_is_refused_and_dropped
// @verify=SURFACE-CAPS.1.2 — byte_cap_boundary_is_enforced
// @verify=SURFACE-CAPS.4.1 — update_components_over_cap_is_refused
// @verify=SURFACE-CAPS.4.2 — operation_cap_and_delete_surface_are_refused
// @verify=SURFACE-CAPS.4.3 — unrooted_or_cyclic_component_graph_is_refused
//! #3766 — A2UI surface document caps and graph hardening.
//!
//! Proves the emitted-document rules added by SURFACE-CAPS.1 and SURFACE-CAPS.4:
//! `validate` refuses a document over the 64-component or 64 KiB cap, refuses a
//! `deleteSurface` envelope, refuses a cyclic or unrooted component graph, and the emitter
//! drops every refused document with a warning (`emit::finish_document` returns `None`).
//!
//! `cargo test -p conveyor-actions --test integration surface_hardening`.

use serde_json::Value;

use conveyor_actions::surface::catalog::{self, Direction};
use conveyor_actions::surface::emit;
use conveyor_actions::surface::validate::{
    MAX_COMPONENTS, MAX_SURFACE_BYTES, ValidationError, validate,
};

/// A valid `createSurface` with `total` components: one Column `root` plus Text children.
fn doc_with_components(total: usize) -> Value {
    assert!(total >= 1, "a document needs a root component");
    let mut children: Vec<String> = Vec::with_capacity(total.saturating_sub(1));
    let mut components: Vec<Value> = Vec::with_capacity(total);
    for index in 1..total {
        let id = format!("item-{index}");
        components.push(catalog::text(&id, format!("Item {index}")));
        children.push(id);
    }
    let mut all = vec![catalog::column("root", &children)];
    all.extend(components);
    catalog::create_surface(
        "surface-caps-1",
        "en",
        Direction::Ltr,
        all,
        catalog::data_model(&[]),
    )
}

/// SURFACE-CAPS.1.1 — a document over the component cap is refused and dropped by the emitter.
#[test]
fn over_component_cap_is_refused_and_dropped() {
    let document = doc_with_components(MAX_COMPONENTS + 1);
    let error = validate(&document).expect_err("65 components exceed the 64-component cap");
    assert_eq!(
        error,
        ValidationError::TooManyComponents {
            count: MAX_COMPONENTS + 1,
            max: MAX_COMPONENTS,
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("64") && message.contains("components") && message.contains("65"),
        "the refusal names the 64-component cap and the count: {message}"
    );
    assert_eq!(
        emit::finish_document("intake", "surface-caps-1", document),
        None,
        "the emitter drops the over-cap document with a warning and serves no surface"
    );
}

/// SURFACE-CAPS.1.2 — the byte cap refuses an oversized document while a document at the
/// component cap/under the byte cap passes.
#[test]
fn byte_cap_boundary_is_enforced() {
    let at_cap = doc_with_components(MAX_COMPONENTS);
    assert_eq!(
        validate(&at_cap),
        Ok(()),
        "a valid 64-component document under 64 KiB passes"
    );
    assert!(
        serde_json::to_vec(&at_cap).expect("serialize").len() <= MAX_SURFACE_BYTES,
        "the boundary document is under the byte cap"
    );

    let oversized_text = "x".repeat(MAX_SURFACE_BYTES + 1024);
    let oversized = catalog::create_surface(
        "surface-caps-large",
        "en",
        Direction::Ltr,
        vec![
            catalog::column("root", &["big"]),
            catalog::text("big", oversized_text),
        ],
        catalog::data_model(&[]),
    );
    let bytes = serde_json::to_vec(&oversized).expect("serialize").len();
    assert!(
        bytes > MAX_SURFACE_BYTES,
        "the oversized document is over the byte cap"
    );
    let error = validate(&oversized).expect_err("over 64 KiB is refused");
    assert!(
        matches!(&error, ValidationError::DocumentTooLarge { .. }),
        "typed byte-cap error, got {error:?}"
    );
    let message = error.to_string();
    assert!(
        message.contains(&MAX_SURFACE_BYTES.to_string()) && message.contains("KiB"),
        "the refusal names the byte cap: {message}"
    );
    assert_eq!(
        emit::finish_document("intake", "surface-caps-large", oversized),
        None,
        "the emitter drops the over-byte-cap document"
    );
}

/// SURFACE-CAPS.4.1 — an over-cap `updateComponents` document is refused and dropped.
#[test]
fn update_components_over_cap_is_refused() {
    let too_many: Vec<Value> = (0..=MAX_COMPONENTS)
        .map(|index| catalog::text(&format!("item-{index}"), "Hello"))
        .collect();
    let over_components = catalog::update_components("surface-1", too_many);
    let error = validate(&over_components).expect_err("65 components exceed the cap");
    assert_eq!(
        error,
        ValidationError::TooManyComponents {
            count: MAX_COMPONENTS + 1,
            max: MAX_COMPONENTS,
        }
    );
    assert!(error.to_string().contains("64"), "{error}");
    assert_eq!(
        emit::finish_document("update", "surface-1", over_components),
        None,
        "the emitter drops the over-component-cap update"
    );

    let big_text = "y".repeat(MAX_SURFACE_BYTES + 1024);
    let oversized = catalog::update_components("surface-1", vec![catalog::text("big", big_text)]);
    let error = validate(&oversized).expect_err("over 64 KiB update is refused");
    assert!(
        matches!(&error, ValidationError::DocumentTooLarge { .. }),
        "{error:?}"
    );
    assert!(
        error.to_string().contains(&MAX_SURFACE_BYTES.to_string()),
        "{error}"
    );
    assert_eq!(
        emit::finish_document("update", "surface-1", oversized),
        None,
        "the emitter drops the over-byte-cap update"
    );
}

/// SURFACE-CAPS.4.2 — an over-cap `updateDataModel` and a `deleteSurface` document are refused.
#[test]
fn operation_cap_and_delete_surface_are_refused() {
    // Conveyor has no operations list: the cap that applies to updateDataModel is the
    // 64 KiB serialized document cap.
    let oversized = catalog::update_data_model(
        "surface-1",
        "/large",
        Value::String("z".repeat(MAX_SURFACE_BYTES + 1024)),
    );
    let error = validate(&oversized).expect_err("over 64 KiB updateDataModel is refused");
    assert!(
        matches!(&error, ValidationError::DocumentTooLarge { .. }),
        "typed byte-cap error, got {error:?}"
    );
    assert!(
        error.to_string().contains(&MAX_SURFACE_BYTES.to_string()),
        "the refusal names the byte cap: {error}"
    );
    assert_eq!(
        emit::finish_document("update-model", "surface-1", oversized),
        None,
        "the emitter drops the over-cap updateDataModel"
    );

    let delete = catalog::delete_surface("surface-1");
    let error = validate(&delete).expect_err("deleteSurface is not admitted");
    assert_eq!(
        error,
        ValidationError::ForbiddenDocumentKind("deleteSurface")
    );
    assert!(
        error.to_string().contains("deleteSurface"),
        "the refusal names the forbidden document kind: {error}"
    );
    assert_eq!(
        emit::finish_document("delete", "surface-1", delete),
        None,
        "the emitter drops a deleteSurface document"
    );
}

/// SURFACE-CAPS.4.3 — a cyclic or unrooted component graph is refused.
#[test]
fn unrooted_or_cyclic_component_graph_is_refused() {
    let cyclic = catalog::create_surface(
        "surface-1",
        "en",
        Direction::Ltr,
        vec![
            catalog::column("root", &["a"]),
            catalog::column("a", &["root"]),
        ],
        catalog::data_model(&[]),
    );
    let error = validate(&cyclic).expect_err("a cycle is refused");
    assert!(
        matches!(&error, ValidationError::Cycle(_)),
        "typed cycle error, got {error:?}"
    );
    assert!(error.to_string().contains("cycle"), "{error}");

    let unrooted = catalog::create_surface(
        "surface-1",
        "en",
        Direction::Ltr,
        vec![
            catalog::column("root", &["title"]),
            catalog::text("title", "Visible"),
            catalog::text("orphan", "Unreachable"),
        ],
        catalog::data_model(&[]),
    );
    let error = validate(&unrooted).expect_err("an unrooted component is refused");
    assert_eq!(
        error,
        ValidationError::UnreachableComponent("orphan".to_owned())
    );
    assert!(
        error.to_string().contains("reachable") && error.to_string().contains("orphan"),
        "the refusal names the graph defect: {error}"
    );
}
