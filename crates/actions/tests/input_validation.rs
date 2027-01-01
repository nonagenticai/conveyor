//! What a request gets when the places for large validations are taken.

use conveyor_actions::ActionError;
use conveyor_actions::spec::{FieldError, LargeValidations, Place};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A schema, and an input with one error and more values than a validation checks on the thread
/// that asked for it.
fn large_input() -> (Value, Value) {
    let mut items = vec![json!("a"); 300_000];
    items.push(json!(1));
    (json!({"items": {"type": "string"}}), Value::Array(items))
}

/// Every place `tenant` can still get.
fn share_of(validations: &LargeValidations, tenant: TenantId) -> Vec<Place<'_>> {
    std::iter::from_fn(|| validations.hold_place(tenant)).collect()
}

fn assert_busy(answer: Result<Vec<FieldError>, ActionError>) {
    let error = answer.expect_err("there is no place");
    assert_eq!((error.status, error.code), (503, "validation_busy"));
    assert_eq!(error.retry_after_secs, Some(5));
}

async fn wait_for_places(validations: &LargeValidations, taken: usize) {
    let started = Instant::now();
    while validations.places_taken() != taken {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "{} places are taken, not {taken}",
            validations.places_taken()
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// @verify=REQMEM.19
#[test]
fn a_large_request_without_a_place_is_refused_for_a_retry() {
    let (schema, large) = large_input();
    let validations = LargeValidations::idle();
    let mut places = Vec::new();
    loop {
        let share = share_of(&validations, TenantId::new());
        if share.is_empty() {
            break;
        }
        places.extend(share);
    }

    let tenant = TenantId::new();
    assert_busy(validations.validate_request(tenant, &schema, &large));
    let small = validations.validate_request(tenant, &json!({"type": "string"}), &json!(1));
    assert_eq!(small.unwrap().len(), 1);

    drop(places);
    let checked = validations.validate_request(tenant, &schema, &large);
    assert_eq!(checked.unwrap().len(), 1);
    assert_eq!(validations.places_taken(), 0, "its place is free again");
}

#[test]
fn a_tenant_with_its_share_of_places_leaves_room_for_another() {
    let (schema, large) = large_input();
    let validations = LargeValidations::idle();
    let (first, second) = (TenantId::new(), TenantId::new());
    let mut share = share_of(&validations, first);
    assert_eq!(share.len(), 2);

    assert_busy(validations.validate_request(first, &schema, &large));
    let small = validations.validate_request(first, &json!({"type": "string"}), &json!(1));
    assert_eq!(small.unwrap().len(), 1);
    let other = validations.validate_request(second, &schema, &large);
    assert_eq!(other.unwrap().len(), 1);
    assert_eq!(validations.places_taken(), 2, "only the first tenant's");

    share.pop();
    let again = validations.validate_request(first, &schema, &large);
    assert_eq!(again.unwrap().len(), 1);
}

#[test]
fn a_place_is_free_again_after_a_panic() {
    let (schema, large) = large_input();
    let validations = LargeValidations::idle();
    let tenant = TenantId::new();
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _share = share_of(&validations, tenant);
        let _turn = validations.hold_turn();
        panic!("a validation that fails");
    }));
    assert!(ended.is_err());
    assert_eq!(validations.places_taken(), 0);
    let checked = validations.validate_request(tenant, &schema, &large);
    assert_eq!(checked.unwrap().len(), 1);
}

/// A validation never yields, so one whose request is cancelled ends first and then gives its
/// place back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_place_is_free_again_after_a_cancelled_request() {
    let (schema, large) = large_input();
    let validations = Arc::new(LargeValidations::idle());
    let tenant = TenantId::new();
    let (taken, turn_taken) = tokio::sync::oneshot::channel();
    let (free, freed) = std::sync::mpsc::channel::<()>();
    let holder = {
        let validations = Arc::clone(&validations);
        std::thread::spawn(move || {
            let _turn = validations.hold_turn();
            taken.send(()).expect("the test waits");
            let _ = freed.recv();
        })
    };
    turn_taken.await.expect("the turn is taken");

    let request = {
        let (validations, schema, large) =
            (Arc::clone(&validations), schema.clone(), large.clone());
        tokio::spawn(async move {
            let checked = validations.validate_request(tenant, &schema, &large);
            tokio::task::yield_now().await;
            checked.map(|errors| errors.len())
        })
    };
    wait_for_places(&validations, 1).await;
    request.abort();
    assert_eq!(validations.places_taken(), 1, "it still waits for its turn");

    drop(free);
    holder.join().expect("the turn is given back");
    let ended = request.await.expect_err("the request is cancelled");
    assert!(ended.is_cancelled());
    assert_eq!(validations.places_taken(), 0);
    let checked = validations.validate_request(tenant, &schema, &large);
    assert_eq!(checked.unwrap().len(), 1);
}
