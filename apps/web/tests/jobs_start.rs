//! The Jobs screen's Start run path, exercised host-side through the same [`start_run`]
//! entry point the wasm screen calls, with a mock invoker in place of the API client.

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;

use conveyor_web::jobs_start::start_run;
use futures_util::FutureExt;
use serde_json::{Value, json};

type Calls = Rc<RefCell<Vec<(String, Value)>>>;

fn resolve<F: Future>(future: F) -> F::Output {
    future
        .now_or_never()
        .expect("the mock invoker resolves without awaiting")
}

/// @verify=JB3.1 — a procedure binding starts through `process_runs.start` carrying the card,
/// the binding's process and the release hash; the success notice names the returned run id.
#[test]
fn start_run_uses_process_runs_start() {
    let calls: Calls = Rc::default();
    let seen = calls.clone();
    let binding = json!({
        "id": "11111111-1111-1111-1111-111111111111",
        "executor_kind": "procedure",
        "process_id": "22222222-2222-2222-2222-222222222222",
        "release_hash": "a".repeat(64),
    });
    let outcome = resolve(start_run(
        move |action, input| {
            seen.borrow_mut().push((action.to_owned(), input));
            std::future::ready(Ok::<Value, String>(json!({ "id": "run-77" })))
        },
        "card-1",
        &binding,
        "",
    ));
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "process_runs.start");
    assert_eq!(
        calls[0].1,
        json!({
            "card_id": "card-1",
            "job_binding_id": "11111111-1111-1111-1111-111111111111",
            "process_id": "22222222-2222-2222-2222-222222222222",
            "release_hash": "a".repeat(64),
        })
    );
    assert_eq!(outcome, Ok("Run run-77 started.".to_owned()));
}

/// @verify=JB3.2 — a non-procedure binding still starts through `runs.create` with the
/// card and binding id.
#[test]
fn start_run_keeps_runs_create_for_plain_binding() {
    let calls: Calls = Rc::default();
    let seen = calls.clone();
    let binding = json!({
        "id": "33333333-3333-3333-3333-333333333333",
        "executor_kind": "internal_agent",
        "capability_agent_id": "44444444-4444-4444-4444-444444444444",
        "release_hash": "b".repeat(64),
    });
    let outcome = resolve(start_run(
        move |action, input| {
            seen.borrow_mut().push((action.to_owned(), input));
            std::future::ready(Ok::<Value, String>(json!({ "id": "run-88" })))
        },
        "card-2",
        &binding,
        "",
    ));
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "runs.create");
    assert_eq!(
        calls[0].1,
        json!({
            "card_id": "card-2",
            "job_binding_id": "33333333-3333-3333-3333-333333333333",
        })
    );
    assert_eq!(outcome, Ok("Run run-88 started.".to_owned()));
}

/// @verify=JB3.3 — a 409 refusal from `process_runs.start` returns the server's exact detail
/// and never produces a started notice.
#[test]
fn start_run_shows_refusal() {
    let calls: Calls = Rc::default();
    let seen = calls.clone();
    let binding = json!({
        "id": "55555555-5555-5555-5555-555555555555",
        "executor_kind": "procedure",
        "process_id": "66666666-6666-6666-6666-666666666666",
        "release_hash": "c".repeat(64),
    });
    let refusal = "conflict: the binding pins another release [job_binding_stale]";
    let outcome = resolve(start_run(
        move |action, input| {
            seen.borrow_mut().push((action.to_owned(), input));
            std::future::ready(Err::<Value, String>(refusal.to_owned()))
        },
        "card-3",
        &binding,
        "",
    ));
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "process_runs.start");
    let notice = outcome.expect_err("a 409 refusal is not a success");
    assert_eq!(notice, refusal);
    assert!(!notice.contains("started"), "{notice}");
}
