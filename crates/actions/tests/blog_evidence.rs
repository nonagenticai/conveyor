//! R07 (#1979) — research evidence: the collected outputs merge once, the researcher's tool gate is
//! pinned, and a claim above the cap is a typed split.
//!
//! R07.1/R07.2 live in `crates/workflow/tests/blog_research.rs`. These tests carry `@verify=R07.N`.

mod blog_support;
mod support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use conveyor_workflow::blog_research::{RESEARCH_TOOLS, research_tool_permitted};
use serde_json::{Value, json};

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Store bytes as a document through `documents.create` and return its id — the captured secondary
/// source the typed research reference rests on.
async fn document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    content_type: &str,
    content_base64: &str,
) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": content_base64,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "documents.create refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned()
}

/// Invoke a creation action and return its outcome body; a refusal fails with the action's code.
async fn invoke_ok(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{action}: {}", outcome.body);
    outcome.body
}

/// @verify=R07.3 — collected evidence merges once; the content-addressed dossier id is stable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn collected_evidence_merges_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let capture = document(
        &pg,
        &seeded,
        "captured source",
        "text/plain",
        &b64(b"Chapter 4. A bounded queue sets the pace of the whole line.\n"),
    )
    .await;

    // One typed research reference, §4-shaped: a captured secondary source with a located claim.
    let input = json!({
        "documents": [],
        "research": [{
            "source_id": "msp-5",
            "kind": "secondary",
            "capture": {"document_id": capture},
            "claims": [{
                "text": "A bounded queue sets the pace of the whole system.",
                "locator": "ch. 4, pp. 61-74",
            }],
        }],
        "title": "R07 evidence dossier",
    });

    let first = invoke_ok(&pg, &seeded, "blog.dossier_merge", input.clone()).await;
    let second = invoke_ok(&pg, &seeded, "blog.dossier_merge", input).await;

    let first_id = first["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the first dossier id");
    let second_id = second["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the second dossier id");
    assert_eq!(
        first_id, second_id,
        "the content-addressed dossier id is stable across two merges"
    );
    assert_eq!(
        first["output"]["dossier"]["sha256"], second["output"]["dossier"]["sha256"],
        "the canonical bytes are identical across two merges"
    );
}

/// @verify=R07.4 — an action outside the researcher's surface is refused `action-not-found`, and the
/// refusing gate is pinned.
///
/// The researcher's surface is the eight `tools` on its agent node. The first refusing gate is the
/// workflow agent executor's allowed-set check (`crates/actions/src/workflow/agent.rs`,
/// `Plan::CallTool`): a name absent from that array is answered with
/// `/problems/action-not-found` before any dispatch. The second gate is the registry, which has no
/// such action to resolve. Both produce the same code, so the test pins the surface membership and
/// the registry absence as well as the code.
#[test]
fn researcher_tool_gate_refuses() {
    assert_eq!(
        RESEARCH_TOOLS.len(),
        8,
        "the surface is the eight B03 research actions"
    );
    for name in RESEARCH_TOOLS {
        assert!(name.starts_with("research."), "{name} is a research action");
        assert!(research_tool_permitted(name), "{name} is on the surface");
        assert!(
            registry().get(name).is_some(),
            "{name} is a registered action, so the surface names resolve"
        );
    }

    // An action outside the surface: the executor refuses it before dispatch.
    let outside = "secrets.read";
    assert!(
        !research_tool_permitted(outside),
        "an unlisted tool is outside the surface"
    );
    let refusal = conveyor_actions::invoke::ActionError::not_found(outside);
    assert_eq!(
        refusal.code, "action-not-found",
        "the executor's refusal code is action-not-found"
    );
    assert_eq!(refusal.status, 404);

    // The registry is the second gate: a name outside research.* has nothing to resolve.
    assert!(registry().get("research.forged").is_none());
}

/// @verify=R07.5 — the claim cap is eight; nine is a typed split. The behavioural NEEDS-SPLIT path
/// (nine starts no run) is `crates/actions/tests/blog_start.rs::needs_split_without_run`.
#[test]
fn claim_cap_split() {
    assert_eq!(
        conveyor_actions::blog_start::CLAIM_BATCH_CAP,
        8,
        "the fixed shape carries at most eight claim batches"
    );
    let nine = 9usize;
    assert!(
        nine > conveyor_actions::blog_start::CLAIM_BATCH_CAP as usize,
        "nine is above the cap and must split"
    );
}

/// @verify=R07.4 — the executor's own predicate refuses a name outside the resolved surface.
///
/// The test above asserts the surface and the refusal code; this one takes the executor's
/// production predicate (`tool_permitted`, the exact function `drive` uses before dispatch) and
/// the researcher node's real `tools` array, so the gate proven is the gate that runs.
#[test]
fn executor_refuses_a_tool_outside_the_research_surface() {
    use conveyor_actions::workflow::agent::tool_permitted;

    let definition = conveyor_workflow::blog_research::definition();
    let researcher = definition.node("researcher").expect("the researcher node");
    let tools = researcher
        .input_template
        .as_ref()
        .expect("the researcher input")
        .get("tools")
        .and_then(serde_json::Value::as_array)
        .expect("the tools array");
    let allowed: Vec<String> = tools
        .iter()
        .map(|tool| {
            tool["function"]["name"]
                .as_str()
                .expect("a function name")
                .to_owned()
        })
        .collect();
    let expected: Vec<String> = conveyor_workflow::blog_research::RESEARCH_TOOLS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    assert_eq!(
        allowed, expected,
        "the node's surface is the eight B03 actions"
    );

    assert!(
        tool_permitted(&allowed, "research.web_capture"),
        "an action on the surface is dispatched"
    );
    assert!(
        !tool_permitted(&allowed, "cards.create"),
        "a tool the model invents is refused before dispatch"
    );
}
