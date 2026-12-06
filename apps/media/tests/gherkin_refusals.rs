//! `media.run_gherkin`'s closed step table refuses an unsupported step by name — the executor
//! never imitates or quietly skips it (SPEC_V2 §5.8; conveyor#1589 bdd-exec-unsupported-step).
//!
//! @verify=bdd-exec-unsupported-step

use conveyor_media::browser::gherkin;
use conveyor_media::common::config::Config;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-contract-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

#[tokio::test]
async fn an_unsupported_step_is_refused_by_name() {
    // The refusal happens before any browser starts: the step vocabulary is closed at parse.
    let feature =
        "Feature: interactions\n  Scenario: a drag\n    When I drag \"#card\" onto \"#done\"\n";
    let params = json!({
        "feature": feature,
        "target_url": "file:///tmp/page.html",
    });
    let error = gherkin::run(&params, &scratch("drag"))
        .await
        .expect_err("an unsupported step is not imitated");
    assert!(error.to_string().contains("step_not_supported"), "{error}");
    assert!(
        error
            .to_string()
            .contains("I drag \"#card\" onto \"#done\""),
        "{error}"
    );
}
