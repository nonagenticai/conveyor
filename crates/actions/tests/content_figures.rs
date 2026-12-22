//! CONTENT WP2 (conveyor#2943) — chart-from-ledger, the figure plan and figure check.
//!
//! `@verify=contentwp2.2` `chart_from_ledger_records_plan`: a bar, grouped-bar and scorecard
//! figure renders from a `content.evidence_ledger/1` and records a `content.figure_plan/1` entry
//! with source/render document ids and sha256, renderer name/version, data refs, alt, caption,
//! width and height; a field absent from the ledger is refused typed with no figure rendered.
//! `@verify=contentwp2.3` `provenance_freshness_svg_safety`: a changed ledger value, a source sha
//! mismatch or a render sha mismatch fails with the stale-figure rule; missing alt/caption/
//! dimensions fails; an SVG with script or external references fails; and a `data_dashboard`
//! figure captioned as live product UI or a design mock labelled as a product screenshot fails.
//!
//! Run with `conveyor-actions --test content_figures`.

use crate::support;

use conveyor_actions::content::figures::{
    FIGURE_CHECK_CHECKLIST_VERSION, FIGURE_PLAN_SCHEMA, FIGURE_RENDER_SCHEMA,
};
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn sha256(text: &str) -> String {
    conveyor_actions::spec::sha256_hex(text.as_bytes())
}

fn ledger_payload(pass_rate: f64) -> Value {
    json!({
        "schema": "content.evidence_ledger/1",
        "sources": [],
        "claims": [
            {"id": "claim-current", "text": "Pass rate is 0.82", "status": "verified", "evidence": []}
        ],
        "data": {
            "metrics": {"pass_rate": pass_rate, "baseline": 0.70, "latency_ms": 120},
            "scorecard": {"adoption": "seventy percent", "n": 42}
        }
    })
}

async fn compose(
    running: &support::Running,
    title: &str,
    body: &str,
    meta: Value,
) -> (String, i64) {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    let out = output(&response);
    (
        out["id"].as_str().expect("composed document id").to_owned(),
        out["version"].as_i64().expect("composed version"),
    )
}

async fn document(running: &support::Running, id: &str) -> Value {
    let (status, response) = running
        .invoke("documents.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "documents.get {id}: {response}");
    output(&response).clone()
}

async fn chart_fixture(running: &support::Running) -> (String, Value) {
    let (ledger_id, _) = compose(
        running,
        "Evidence ledger",
        "# Evidence ledger\n",
        json!({"evidence_ledger": ledger_payload(0.82)}),
    )
    .await;
    let (status, body) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-bar",
                "ledger_document_id": ledger_id,
                "chart_type": "bar",
                "title": "Pass rate",
                "series": [{
                    "name": "study",
                    "points": [
                        {"label": "Pass", "field": "metrics.pass_rate"},
                        {"label": "Baseline", "field": "metrics.baseline"}
                    ]
                }],
                "alt": "Bar chart comparing the pass rate with the baseline",
                "caption": "Pass rate against the baseline",
                "section_id": "results",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.render_chart: {body}");
    (ledger_id, output(&body).clone())
}

// @verify=contentwp2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chart_from_ledger_records_plan() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (ledger_id, _) = compose(
        &running,
        "Evidence ledger",
        "# Evidence ledger\n",
        json!({"evidence_ledger": ledger_payload(0.82)}),
    )
    .await;
    let ledger_doc = document(&running, &ledger_id).await;
    let ledger_hash = ledger_doc["content_hash"]
        .as_str()
        .expect("ledger content hash")
        .to_owned();

    let (status, body) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-bar",
                "ledger_document_id": ledger_id,
                "chart_type": "bar",
                "title": "Pass rate",
                "series": [{
                    "name": "study",
                    "points": [
                        {"label": "Pass", "field": "metrics.pass_rate"},
                        {"label": "Baseline", "field": "metrics.baseline"}
                    ]
                }],
                "alt": "Bar chart comparing the pass rate with the baseline",
                "caption": "Pass rate against the baseline",
                "section_id": "results",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.render_chart: {body}");
    let out = output(&body);
    let plan_id = out["figure_plan_document_id"]
        .as_str()
        .expect("figure plan document id")
        .to_owned();
    assert_eq!(out["chart_type"], json!("bar"));
    assert_eq!(out["width"], json!(640));
    assert_eq!(out["height"], json!(360));
    assert_eq!(out["renderer"]["name"], json!("conveyor-render"));
    assert!(
        out["renderer"]["version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );

    let figure = &out["figure"];
    assert_eq!(figure["id"], json!("chart-bar"));
    assert_eq!(figure["kind"], json!("chart"));
    assert_eq!(figure["source_document_id"], json!(ledger_id));
    assert_eq!(figure["source_sha256"], json!(ledger_hash));
    assert_eq!(
        figure["alt"],
        json!("Bar chart comparing the pass rate with the baseline")
    );
    assert_eq!(figure["caption"], json!("Pass rate against the baseline"));
    assert_eq!(figure["width"], json!(640));
    assert_eq!(figure["height"], json!(360));
    assert_eq!(figure["renderer"]["name"], json!("conveyor-render"));
    assert!(
        figure["renderer"]["version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    assert_eq!(figure["render_sha256"].as_str().map(str::len), Some(64));
    let render_id = figure["render_document_id"]
        .as_str()
        .expect("render document id")
        .to_owned();
    let data_refs = figure["data_refs"].as_array().expect("data_refs");
    assert_eq!(data_refs.len(), 1, "{figure}");
    assert_eq!(data_refs[0]["ledger_document_id"], json!(ledger_id));
    let fields = data_refs[0]["fields"].as_array().expect("fields");
    assert!(fields.iter().any(|field| field == "metrics.pass_rate"));
    assert!(fields.iter().any(|field| field == "metrics.baseline"));
    assert_eq!(data_refs[0]["values"]["metrics.pass_rate"], json!(0.82));
    assert_eq!(figure["provenance"]["origin"], json!("chart_data"));

    let plan = &out["figure_plan"];
    assert_eq!(plan["schema"], json!(FIGURE_PLAN_SCHEMA));
    assert_eq!(plan["figures"].as_array().map(Vec::len), Some(1));

    let render_doc = document(&running, &render_id).await;
    assert_eq!(render_doc["meta"]["schema"], json!(FIGURE_RENDER_SCHEMA));
    assert_eq!(render_doc["meta"]["content_type"], json!("image/svg+xml"));
    assert_eq!(render_doc["content_hash"], figure["render_sha256"]);
    let svg = render_doc["body"]
        .as_str()
        .expect("the render body is SVG text");
    assert!(svg.contains("<svg"), "{svg}");
    assert!(svg.contains("http://www.w3.org/2000/svg"));
    assert!(!svg.contains("<script"), "{svg}");

    // Grouped bars update the same plan document.
    let (status, grouped) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-grouped",
                "figure_plan_document_id": plan_id,
                "ledger_document_id": ledger_id,
                "chart_type": "grouped_bar",
                "series": [
                    {"name": "arm-a", "points": [
                        {"label": "Pass", "field": "metrics.pass_rate"},
                        {"label": "Latency", "field": "metrics.latency_ms"}
                    ]},
                    {"name": "arm-b", "points": [
                        {"label": "Pass", "field": "metrics.baseline"},
                        {"label": "Latency", "field": "metrics.latency_ms"}
                    ]}
                ],
                "alt": "Grouped bar chart by arm",
                "caption": "Arm comparison",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "grouped bar: {grouped}");
    let grouped_out = output(&grouped);
    assert_eq!(grouped_out["figure_plan_document_id"], json!(plan_id));
    assert_eq!(grouped_out["figure_plan_version"], json!(2));
    assert_eq!(grouped_out["chart_type"], json!("grouped_bar"));
    assert_eq!(
        grouped_out["figure_plan"]["figures"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );

    // A scorecard updates the same plan document.
    let (status, scorecard) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-scorecard",
                "figure_plan_document_id": plan_id,
                "ledger_document_id": ledger_id,
                "chart_type": "scorecard",
                "items": [
                    {"label": "Adoption", "field": "scorecard.adoption"},
                    {"label": "N", "field": "scorecard.n"}
                ],
                "alt": "Scorecard of adoption and sample size",
                "caption": "Adoption scorecard"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "scorecard: {scorecard}");
    let scorecard_out = output(&scorecard);
    assert_eq!(scorecard_out["chart_type"], json!("scorecard"));
    assert_eq!(
        scorecard_out["figure_plan"]["figures"]
            .as_array()
            .map(Vec::len),
        Some(3)
    );
    let scorecard_render = document(
        &running,
        scorecard_out["render_document_id"]
            .as_str()
            .expect("scorecard render id"),
    )
    .await;
    assert!(
        scorecard_render["body"]
            .as_str()
            .unwrap_or_default()
            .contains("seventy percent"),
        "{scorecard_render}"
    );

    // A field absent from the ledger is refused typed and leaves the plan untouched.
    let stored_plan = document(&running, &plan_id).await;
    let stored_version = stored_plan["version"].as_i64().expect("plan version");
    let (status, missing) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-missing",
                "figure_plan_document_id": plan_id,
                "ledger_document_id": ledger_id,
                "chart_type": "bar",
                "series": [{"name": "study", "points": [
                    {"label": "Absent", "field": "metrics.absent"}
                ]}],
                "alt": "Missing field chart",
                "caption": "Should not render"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing field: {missing}");
    let errors = missing["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|entry| entry["code"] == json!("ledger_field_missing")),
        "{missing}"
    );
    let after = document(&running, &plan_id).await;
    assert_eq!(after["version"].as_i64(), Some(stored_version));
    assert_eq!(
        after["meta"]["figure_plan"]["figures"]
            .as_array()
            .map(Vec::len),
        Some(3)
    );
    running.shutdown().await;
}

// @verify=contentwp2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn provenance_freshness_svg_safety() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (ledger_id, chart_out) = chart_fixture(&running).await;
    let plan_id = chart_out["figure_plan_document_id"]
        .as_str()
        .expect("plan id")
        .to_owned();

    let (status, check) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "figure_check: {check}");
    let checked = output(&check);
    assert_eq!(checked["ok"], json!(true), "{checked}");
    assert_eq!(checked["findings"], json!([]));
    assert_eq!(
        checked["checklist_version"],
        json!(FIGURE_CHECK_CHECKLIST_VERSION)
    );
    assert_eq!(checked["checked"], json!(1));

    // A changed ledger value without a re-render is stale.
    let ledger_doc = document(&running, &ledger_id).await;
    let ledger_version = ledger_doc["version"].as_i64().expect("ledger version");
    let (status, updated_ledger) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({
                "id": ledger_id,
                "meta": {"evidence_ledger": ledger_payload(0.91)}
            }),
            Some(&format!("\"{ledger_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "update ledger: {updated_ledger}");
    let (status, stale) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "stale check: {stale}");
    let stale_out = output(&stale);
    assert_eq!(stale_out["ok"], json!(false), "{stale_out}");
    let stale_findings = stale_out["findings"].as_array().expect("findings");
    assert!(
        stale_findings.iter().any(|finding| {
            finding["rule"] == json!("figure.stale")
                && finding["code"] == json!("stale_figure")
                && finding["block_id"] == json!("chart-bar")
        }),
        "{stale_out}"
    );

    // Re-rendering the same figure refreshes the plan and the snapshot.
    let (status, rerendered) = running
        .invoke(
            "content.render_chart",
            TOKEN,
            json!({
                "id": "chart-bar",
                "figure_plan_document_id": plan_id,
                "ledger_document_id": ledger_id,
                "chart_type": "bar",
                "title": "Pass rate",
                "series": [{"name": "study", "points": [
                    {"label": "Pass", "field": "metrics.pass_rate"},
                    {"label": "Baseline", "field": "metrics.baseline"}
                ]}],
                "alt": "Bar chart comparing the pass rate with the baseline",
                "caption": "Pass rate against the baseline",
                "width": 640,
                "height": 360
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "re-render: {rerendered}");
    let render_id = output(&rerendered)["render_document_id"]
        .as_str()
        .expect("render id")
        .to_owned();
    let (status, clean) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(output(&clean)["ok"], json!(true), "{clean}");

    // A render sha mismatch fails with the stale-figure rule.
    let render_doc = document(&running, &render_id).await;
    let render_version = render_doc["version"].as_i64().expect("render version");
    let (status, tampered) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({
                "id": render_id,
                "body": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"360\"><rect width=\"10\" height=\"10\"/></svg>"
            }),
            Some(&format!("\"{render_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "tamper render: {tampered}");
    let (status, mismatch) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{mismatch}");
    let mismatch_out = output(&mismatch);
    assert_eq!(mismatch_out["ok"], json!(false), "{mismatch_out}");
    assert!(
        mismatch_out["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| {
                finding["rule"] == json!("figure.stale")
                    && finding["code"] == json!("stale_figure")
                    && finding["detail"]
                        .as_str()
                        .is_some_and(|detail| detail.contains("render sha256"))
            }),
        "{mismatch_out}"
    );

    // Missing metadata: alt, caption and dimensions.
    let (status, metadata) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan": {
                "schema": "content.figure_plan/1",
                "figures": [{
                    "id": "bad-meta",
                    "kind": "image",
                    "renderer": {"name": "produce.still", "version": "1"},
                    "provenance": {"origin": "own_page"}
                }]
            }}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{metadata}");
    let metadata_out = output(&metadata);
    assert_eq!(metadata_out["ok"], json!(false));
    let metadata_codes: Vec<&str> = metadata_out["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|finding| finding["code"].as_str())
        .collect();
    assert!(metadata_codes.contains(&"alt_missing"), "{metadata_out}");
    assert!(
        metadata_codes.contains(&"caption_missing"),
        "{metadata_out}"
    );
    assert!(
        metadata_codes.contains(&"dimensions_missing"),
        "{metadata_out}"
    );

    // Unsafe SVG: script and external references both fail the svg-safety rule.
    let ledger_doc = document(&running, &ledger_id).await;
    let source_sha = ledger_doc["content_hash"]
        .as_str()
        .expect("ledger hash")
        .to_owned();
    for (figure_id, svg_body, expected_detail) in [
        (
            "unsafe-script",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>",
            "svg_script",
        ),
        (
            "unsafe-external",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><image href=\"https://evil.example/x.png\"/></svg>",
            "svg_external_reference",
        ),
    ] {
        let (render_id, _) = compose(&running, "Unsafe SVG", svg_body, json!({})).await;
        let (status, unsafe_check) = running
            .invoke(
                "content.figure_check",
                TOKEN,
                json!({"figure_plan": {
                    "schema": "content.figure_plan/1",
                    "figures": [{
                        "id": figure_id,
                        "kind": "svg",
                        "source_document_id": ledger_id,
                        "source_sha256": source_sha,
                        "render_document_id": render_id,
                        "render_sha256": sha256(svg_body),
                        "alt": "Unsafe diagram",
                        "caption": "Unsafe diagram",
                        "width": 320,
                        "height": 200,
                        "renderer": {"name": "media.render_mermaid", "version": "11.4.2"},
                        "provenance": {"origin": "diagram_source"}
                    }]
                }}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{unsafe_check}");
        let unsafe_out = output(&unsafe_check);
        assert_eq!(unsafe_out["ok"], json!(false), "{unsafe_out}");
        assert!(
            unsafe_out["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| {
                    finding["rule"] == json!("figure.svg_safety")
                        && finding["code"] == json!("unsafe_svg")
                        && finding["detail"]
                            .as_str()
                            .is_some_and(|detail| detail.contains(expected_detail))
                }),
            "{unsafe_out}"
        );
    }

    // Provenance mislabelling: data_dashboard as live product UI; design mock as product screenshot.
    let good_render_body = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"360\"><rect width=\"640\" height=\"360\" fill=\"#ffffff\"/></svg>";
    let (good_render_id, _) = compose(&running, "Good render", good_render_body, json!({})).await;
    let (status, mislabel) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan": {
                "schema": "content.figure_plan/1",
                "figures": [
                    {
                        "id": "live-ui",
                        "kind": "screenshot",
                        "source_document_id": ledger_id,
                        "source_sha256": source_sha,
                        "render_document_id": good_render_id,
                        "render_sha256": sha256(good_render_body),
                        "alt": "Dashboard view",
                        "caption": "Live product UI of the dashboard",
                        "width": 640,
                        "height": 360,
                        "renderer": {"name": "media.inspect_app", "version": "1"},
                        "provenance": {"origin": "data_dashboard"}
                    },
                    {
                        "id": "mock-screenshot",
                        "kind": "image",
                        "source_document_id": ledger_id,
                        "source_sha256": source_sha,
                        "render_document_id": good_render_id,
                        "render_sha256": sha256(good_render_body),
                        "alt": "Portal view",
                        "caption": "Product screenshot of the portal",
                        "width": 640,
                        "height": 360,
                        "renderer": {"name": "decks.render", "version": "1"},
                        "provenance": {"origin": "design_mock", "source_note": "design mock"}
                    }
                ]
            }}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "mislabel: {mislabel}");
    let mislabel_out = output(&mislabel);
    assert_eq!(mislabel_out["ok"], json!(false), "{mislabel_out}");
    let mislabel_findings = mislabel_out["findings"].as_array().expect("findings");
    assert!(
        mislabel_findings.iter().any(|finding| {
            finding["rule"] == json!("figure.provenance")
                && finding["code"] == json!("provenance_mislabeled")
                && finding["block_id"] == json!("live-ui")
                && finding["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("data_dashboard"))
        }),
        "{mislabel_out}"
    );
    assert!(
        mislabel_findings.iter().any(|finding| {
            finding["rule"] == json!("figure.provenance")
                && finding["code"] == json!("provenance_mislabeled")
                && finding["block_id"] == json!("mock-screenshot")
                && finding["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("design mock"))
        }),
        "{mislabel_out}"
    );
    running.shutdown().await;
}
