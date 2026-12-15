//! `media.run_gherkin`'s closed step table refuses an unsupported step by name — the executor
//! never imitates or quietly skips it (SPEC_V2 §5.8; conveyor#1589 bdd-exec-unsupported-step).
//!
//! @verify=bdd-exec-unsupported-step

use conveyor_media::browser::gherkin;
use conveyor_media::common::config::Config;
use serde_json::json;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn chrome() -> Option<PathBuf> {
    std::env::var_os("CHROME_BIN")
        .map(PathBuf::from)
        .into_iter()
        .chain([
            PathBuf::from("/usr/bin/chromium"),
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
        ])
        .find(|candidate| candidate.is_file())
}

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

const LOCATOR_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Locator fixture</title></head>
  <body>
    <button type="button">Volgende oppakken</button>
    <p><span id="start">Start hier</span></p>
    <p id="out">idle</p>
    <label for="term">Zoekterm</label>
    <input id="term">
    <input data-testid="email">
    <script>
      const join = (...parts) => parts.join('');
      const out = document.getElementById('out');
      document.querySelector('button').addEventListener('click', () => {
        out.textContent = join('actie', '-', 'voltooid');
      });
      document.getElementById('start').addEventListener('click', () => {
        out.textContent = join('tekst', '-', 'geklikt');
      });
      document.getElementById('term').addEventListener('input', (event) => {
        out.textContent = join('label', '-', event.target.value);
      });
      document.querySelector('[data-testid=email]').addEventListener('input', (event) => {
        out.textContent = join('testid', '-', event.target.value);
      });
    </script>
  </body>
</html>
"#;

/// @verify=DF-U5.1 — role/text/label/testid locators resolve against the live page and click or
/// type labelled controls that carry no id or class.
#[tokio::test]
async fn role_and_text_locators_click_labelled_controls() {
    if chrome().is_none() {
        return;
    }
    let config = scratch("locators");
    let page = config.work_dir.join("locators.html");
    std::fs::write(&page, LOCATOR_PAGE).expect("write the locator fixture");
    let target = format!("file://{}", page.display());
    let feature = format!(
        "Feature: labelled controls\n  Scenario: resolve accessible locators\n    Given I open \
         \"{target}\"\n    When I click \"role=button[name=\"Volgende oppakken\"]\"\n    Then I \
         expect to see \"actie-voltooid\"\n    When I click \"text=\"Start hier\"\"\n    Then I \
         expect to see \"tekst-geklikt\"\n    When I type \"abc\" into \"label=\"Zoekterm\"\"\n    \
         Then I expect to see \"label-abc\"\n    When I type \"xyz\" into \"testid=email\"\n    Then \
         I expect to see \"testid-xyz\"\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": target,
        "timeout_per_test_ms": 60000,
    });
    let report = gherkin::run(&params, &config)
        .await
        .expect("the labelled controls are driven by accessible locators");
    assert_eq!(report["passed"], json!(1), "{report}");
    assert_eq!(report["failed"], json!(0), "{report}");
    assert_eq!(
        report["scenarios"][0]["status"],
        json!("passed"),
        "{report}"
    );
}

/// @verify=DF-U5.2 — compound and ambiguous selectors are refused with a stable code before any
/// browser starts.
#[tokio::test]
async fn ambiguous_and_compound_selectors_are_refused() {
    let config = scratch("ambiguous-selector");
    for (selector, code) in [
        ("#a .b", "selector_not_supported"),
        ("div#x", "selector_not_supported"),
        ("h1, h2", "selector_not_supported"),
        ("text=Hello", "selector_ambiguous"),
        ("label=Name", "selector_ambiguous"),
        ("role=button[name=Go]", "selector_ambiguous"),
    ] {
        let feature =
            format!("Feature: selectors\n  Scenario: one\n    When I click \"{selector}\"\n");
        let params = json!({
            "feature": feature,
            "target_url": "file:///tmp/page.html",
        });
        let error = gherkin::run(&params, &config)
            .await
            .expect_err("a compound or ambiguous selector is refused before any browser starts");
        assert!(
            error.to_string().contains(code),
            "{selector}: expected {code}: {error}"
        );
        assert!(error.to_string().contains(selector), "{selector}: {error}");
    }
}
