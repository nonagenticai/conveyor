//! conveyor#1464 measure-truth.2 — the scan item carries the resolved recipe identity.
//!
//! `copilot:SYSTEM_PROMPT` alone names a surface, not the text that ran. The item now carries
//! `key@version` plus the compiled sha, the same identity the inference ledger records.

mod support;

use conveyor_actions::prompt::compile_for_audit;
use conveyor_actions::prompt_audit::scan;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_scan_names_the_resolved_prompt_identity() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let compiled = compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
        .await
        .expect("the seeded literal recipe compiles");
    assert_eq!(compiled.sha256.len(), 64, "a SHA-256, not a body");

    let identity = format!(
        "{}@{} sha256:{}",
        compiled.key, compiled.version, compiled.sha256
    );
    let items = scan::copilot_items(&compiled.text, &identity);
    assert_eq!(items.len(), 1, "one copilot surface item");
    assert_eq!(items[0].location, "copilot:SYSTEM_PROMPT");
    assert_eq!(items[0].text, compiled.text);
    assert_eq!(
        items[0].identity.as_deref(),
        Some(identity.as_str()),
        "the item names the resolved recipe and the compiled sha"
    );
}
