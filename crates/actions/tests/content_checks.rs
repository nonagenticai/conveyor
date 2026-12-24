//! CONTENT WP2 (conveyor#2943) — deterministic copy, evidence and SEO/a11y checks.
//!
//! `@verify=contentwp2.4` `copy_evidence_seo_link`: public-unsafe copy (API routes, port literals,
//! commit hashes, internal-suffix hostnames, private IPs, localhost, tenant ids, environment
//! prefixes, private repository paths, design-mock-as-product claims and developer diary) fails
//! with a stable rule and block id; a superseded/retracted claim, a benchmark table missing its
//! caveat, mixed committed/branch labels, a broken internal link and an en_only page carrying
//! data-tr markers fail; every finding carries rule, block id, severity and checklist_version,
//! deterministic failures block and warnings do not.
//! `@verify=contentwp2.5` `clean_content_passes_with_checklist_version`: clean public-safe copy
//! with current claims, required caveats and allowlisted public repository links passes all three
//! checks with findings empty, records the pinned checklist_version and the recorded exemption,
//! and an exemption applies only to its named rule and block id.
//!
//! Run with `conveyor-actions --test content_checks`.

use crate::support;

use conveyor_actions::content::checks::CHECKLIST_VERSION;
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn has_finding(out: &Value, rule: &str, block_id: &str, code: Option<&str>) -> bool {
    out["findings"]
        .as_array()
        .map(|findings| {
            findings.iter().any(|finding| {
                finding["rule"] == json!(rule)
                    && finding["block_id"] == json!(block_id)
                    && code.is_none_or(|code| finding["code"] == json!(code))
            })
        })
        .unwrap_or(false)
}

fn assert_finding_shape(out: &Value) {
    let findings = out["findings"].as_array().expect("findings array");
    for finding in findings {
        assert!(
            finding["rule"]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "finding has no rule: {finding}"
        );
        assert!(
            finding["block_id"]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "finding has no block id: {finding}"
        );
        assert!(
            matches!(
                finding["severity"].as_str(),
                Some("error") | Some("warning")
            ),
            "finding has no severity: {finding}"
        );
        assert_eq!(
            finding["checklist_version"],
            json!(CHECKLIST_VERSION),
            "finding checklist_version: {finding}"
        );
    }
}

async fn compose_ledger(running: &support::Running, ledger: Value) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Evidence ledger",
                "body": "# Evidence ledger\n",
                "meta": {"evidence_ledger": ledger}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose ledger: {response}");
    output(&response)["id"]
        .as_str()
        .expect("ledger id")
        .to_owned()
}

fn clean_plan() -> Value {
    json!({
        "schema": "content.rendered_plan/1",
        "title": "A clear, public-safe explanation",
        "description": "How the public queue behaves in the replicated study.",
        "route": "/",
        "routes": ["/", "/docs"],
        "locale": "en-GB",
        "i18n": "en_only",
        "audience": "public",
        "claims": ["claim-current"],
        "caveats": ["Benchmarks are not official ranks; reference only."],
        "blocks": [
            {
                "id": "hero",
                "kind": "hero",
                "title": "Clear explanation",
                "body": "Public-safe copy that explains the finding."
            },
            {
                "id": "table",
                "kind": "table",
                "benchmark": true,
                "title": "Benchmark results",
                "headers": ["Study", "Result"],
                "rows": [["study-a", "12 percent"]],
                "caveat": "Benchmarks are not official ranks; reference only."
            },
            {
                "id": "figure",
                "kind": "figure",
                "alt": "A bar chart of the study result",
                "caption": "Result by study",
                "width": 640,
                "height": 360
            },
            {
                "id": "links",
                "kind": "links",
                "links": [
                    {"kind": "internal", "label": "Home", "href": "/"},
                    {"kind": "internal", "label": "Docs", "href": "/docs"},
                    {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"}
                ]
            }
        ],
        "links": [
            {"kind": "internal", "label": "Home", "href": "/"},
            {"kind": "internal", "label": "Docs", "href": "/docs"},
            {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"}
        ]
    })
}

// @verify=contentwp2.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn copy_evidence_seo_link() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let registry = conveyor_actions::registry::registry();
    for action in [
        "content.copy_check",
        "content.evidence_check",
        "content.seo_a11y_check",
    ] {
        let spec = registry
            .get(action)
            .unwrap_or_else(|| panic!("{action} is registered"));
        assert_eq!(spec.effect.as_str(), "read", "{action}");
        assert_eq!(spec.scope_names(), vec!["documents:read"], "{action}");
    }

    // Public-unsafe copy fails with stable rules and block ids.
    let unsafe_copy_plan = json!({
        "schema": "content.rendered_plan/1",
        "title": "Unsafe draft",
        "blocks": [
            {"id": "api", "kind": "prose", "body": "Call /api/actions/list for details."},
            {"id": "port", "kind": "prose", "body": "The service listens on :8080 today."},
            {"id": "commit", "kind": "prose", "body": "Pinned at deadbeef1234 in the branch."},
            {"id": "host", "kind": "prose", "body": "Reach db.internal for the dataset."},
            {"id": "localhost", "kind": "prose", "body": "Open http://localhost:3000/demo in a browser."},
            {"id": "tenant", "kind": "prose", "body": "Tenant 11111111-2222-4333-8444-555555555555 owns it."},
            {"id": "env", "kind": "prose", "body": "The prod-eu workspace is separate."},
            {"id": "path", "kind": "prose", "body": "See crates/actions/src/lib.rs for the source."},
            {"id": "diary", "kind": "prose", "body": "TODO: finish this section later."},
            {
                "id": "mock",
                "kind": "image",
                "body": "Product screenshot of the portal",
                "source_note": "design mock",
                "provenance": {"origin": "design_mock"}
            },
            {
                "id": "bench",
                "kind": "table",
                "benchmark": true,
                "title": "Benchmark results",
                "headers": ["System", "Score"],
                "rows": [["baseline", "70"]]
            },
            {"id": "warn", "kind": "prose", "body": "This is very simple."}
        ]
    });
    let (status, copy) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({"content_plan": unsafe_copy_plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.copy_check: {copy}");
    let copy_out = output(&copy);
    assert_eq!(copy_out["ok"], json!(false), "{copy_out}");
    assert_finding_shape(copy_out);
    for (rule, block_id) in [
        ("copy.api_route", "api"),
        ("copy.port_literal", "port"),
        ("copy.commit_hash", "commit"),
        ("copy.internal_hostname", "host"),
        ("copy.localhost", "localhost"),
        ("copy.tenant_id", "tenant"),
        ("copy.environment_prefix", "env"),
        ("copy.private_path", "path"),
        ("copy.developer_diary", "diary"),
        ("copy.design_mock_as_product", "mock"),
        ("copy.benchmark_caveat", "bench"),
    ] {
        assert!(
            has_finding(copy_out, rule, block_id, None),
            "missing {rule} on {block_id}: {copy_out}"
        );
    }
    assert_eq!(
        copy_out["checklist_version"],
        json!(CHECKLIST_VERSION),
        "{copy_out}"
    );
    let warning = copy_out["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|finding| finding["block_id"] == json!("warn"))
        .expect("warning finding");
    assert_eq!(warning["severity"], json!("warning"), "{warning}");
    assert_eq!(warning["rule"], json!("copy.tone"), "{warning}");

    // A warning does not block.
    let (status, warning_only) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({"content_plan": {
                "blocks": [{"id": "warn", "kind": "prose", "body": "This is very clear."}]
            }}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{warning_only}");
    let warning_out = output(&warning_only);
    assert_eq!(warning_out["ok"], json!(true), "{warning_out}");
    assert_eq!(
        warning_out["findings"].as_array().map(Vec::len),
        Some(1),
        "{warning_out}"
    );
    assert_eq!(warning_out["findings"][0]["severity"], json!("warning"));

    // Evidence: superseded and retracted claims, a benchmark table missing its caveat and mixed
    // committed/branch labels fail.
    let ledger_id = compose_ledger(
        &running,
        json!({
            "schema": "content.evidence_ledger/1",
            "sources": [],
            "claims": [
                {"id": "claim-current", "text": "Throughput rose 12 percent.", "status": "verified", "evidence": []},
                {"id": "claim-old", "text": "Old throughput number.", "status": "superseded", "evidence": []},
                {"id": "claim-retracted", "text": "Withdrawn claim.", "status": "retracted", "evidence": []}
            ]
        }),
    )
    .await;
    let evidence_plan = json!({
        "claims": ["claim-current", "claim-old", "claim-retracted"],
        "blocks": [
            {
                "id": "bench-no-caveat",
                "kind": "table",
                "benchmark": true,
                "headers": ["System", "Score"],
                "rows": [["baseline", "70"]]
            },
            {
                "id": "mixed-labels",
                "kind": "table",
                "rows": [
                    {"label": "committed run", "ref_kind": "committed"},
                    {"label": "branch rerun", "ref_kind": "branch"}
                ]
            }
        ]
    });
    let (status, evidence) = running
        .invoke(
            "content.evidence_check",
            TOKEN,
            json!({
                "content_plan": evidence_plan,
                "ledger_document_id": ledger_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.evidence_check: {evidence}");
    let evidence_out = output(&evidence);
    assert_eq!(evidence_out["ok"], json!(false), "{evidence_out}");
    assert_finding_shape(evidence_out);
    assert!(
        evidence_out["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["rule"] == json!("evidence.claim_status")
                && finding["code"] == json!("claim_superseded")
                && finding["block_id"] == json!("document")),
        "{evidence_out}"
    );
    assert!(
        evidence_out["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["rule"] == json!("evidence.claim_status")
                && finding["code"] == json!("claim_retracted")),
        "{evidence_out}"
    );
    assert!(
        has_finding(
            evidence_out,
            "evidence.benchmark_caveat",
            "bench-no-caveat",
            Some("benchmark_caveat_missing")
        ),
        "{evidence_out}"
    );
    assert!(
        has_finding(
            evidence_out,
            "evidence.ref_kind",
            "mixed-labels",
            Some("mixed_ref_kinds")
        ),
        "{evidence_out}"
    );

    // SEO/a11y: broken internal link, en_only data-tr markers, missing image alt and duplicate id.
    let seo_plan = json!({
        "title": "Page",
        "route": "/",
        "routes": ["/", "/docs"],
        "locale": "en-GB",
        "i18n": "en_only",
        "blocks": [
            {"id": "intro", "kind": "prose", "body": "Welcome", "data_tr": true},
            {"id": "missing-alt", "kind": "image", "caption": "No alt here", "width": 100, "height": 100},
            {"id": "dup", "kind": "prose", "body": "One"},
            {"id": "dup", "kind": "prose", "body": "Two"}
        ],
        "links": [
            {"kind": "internal", "label": "Missing", "href": "/missing"},
            {"kind": "internal", "label": "Docs", "href": "/docs"},
            {"kind": "internal", "label": "Bad anchor", "href": "#nope"},
            {"kind": "internal", "label": "Good anchor", "href": "#intro"}
        ]
    });
    let (status, seo) = running
        .invoke(
            "content.seo_a11y_check",
            TOKEN,
            json!({"content_plan": seo_plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.seo_a11y_check: {seo}");
    let seo_out = output(&seo);
    assert_eq!(seo_out["ok"], json!(false), "{seo_out}");
    assert_finding_shape(seo_out);
    let seo_findings = seo_out["findings"].as_array().expect("findings");
    assert!(
        seo_findings
            .iter()
            .filter(|finding| {
                finding["rule"] == json!("seo_a11y.internal_link")
                    && finding["code"] == json!("broken_internal_link")
            })
            .count()
            >= 2,
        "{seo_out}"
    );
    assert!(
        seo_findings.iter().any(|finding| {
            finding["rule"] == json!("seo_a11y.i18n") && finding["code"] == json!("data_tr_markers")
        }),
        "{seo_out}"
    );
    assert!(
        has_finding(
            seo_out,
            "seo_a11y.image_alt",
            "missing-alt",
            Some("image_alt_missing")
        ),
        "{seo_out}"
    );
    assert!(
        has_finding(
            seo_out,
            "seo_a11y.duplicate_id",
            "dup",
            Some("duplicate_block_id")
        ),
        "{seo_out}"
    );
    running.shutdown().await;
}

// @verify=contentwp2.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clean_content_passes_with_checklist_version() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let ledger_id = compose_ledger(
        &running,
        json!({
            "schema": "content.evidence_ledger/1",
            "sources": [],
            "claims": [
                {"id": "claim-current", "text": "Throughput rose 12 percent in the replicated study.", "status": "verified", "evidence": []}
            ]
        }),
    )
    .await;
    let plan = clean_plan();
    let exemption = json!({
        "rule": "copy.tone",
        "block_id": "hero",
        "reason": "editorial review 2026-12-22",
        "adapter": "homepage_manifest_v1",
        "audience": "public"
    });
    for action in [
        "content.copy_check",
        "content.evidence_check",
        "content.seo_a11y_check",
    ] {
        let mut input = json!({
            "content_plan": plan,
            "adapter": "homepage_manifest_v1",
            "audience": "public",
            "allowlist": [exemption]
        });
        if action == "content.evidence_check" {
            input["ledger_document_id"] = json!(ledger_id);
        }
        let (status, response) = running.invoke(action, TOKEN, input, None, None, None).await;
        assert_eq!(status, 200, "{action}: {response}");
        let out = output(&response);
        assert_eq!(out["ok"], json!(true), "{action}: {out}");
        assert_eq!(out["findings"], json!([]), "{action}: {out}");
        assert_eq!(
            out["checklist_version"],
            json!(CHECKLIST_VERSION),
            "{action}: {out}"
        );
        let exemptions = out["exemptions"].as_array().expect("exemptions");
        assert_eq!(exemptions.len(), 1, "{action}: {out}");
        assert_eq!(exemptions[0]["rule"], json!("copy.tone"), "{out}");
        assert_eq!(exemptions[0]["block_id"], json!("hero"), "{out}");
        assert_eq!(
            exemptions[0]["reason"],
            json!("editorial review 2026-12-22"),
            "{out}"
        );
    }

    // Allowlisted public repository link metadata passes the public-link check.
    let (status, links) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            json!({
                "links": [
                    {"kind": "internal", "label": "Home", "href": "/"},
                    {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"}
                ],
                "repository_chips": ["nonagenticai/conveyor"],
                "repository_metadata": [
                    {"repository": "nonagenticai/conveyor", "private": false, "fork": false, "license": "Apache-2.0"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.public_link_check: {links}");
    assert_eq!(output(&links)["ok"], json!(true), "{links}");
    assert_eq!(output(&links)["findings"], json!([]));

    // An exemption applies only to its named rule and block id and never weakens another finding.
    let offending = json!({
        "blocks": [{
            "id": "notes",
            "kind": "prose",
            "body": "See crates/actions/src/lib.rs for details."
        }]
    });
    let (status, unhidden) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({"content_plan": offending}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(output(&unhidden)["ok"], json!(false));
    assert!(has_finding(
        output(&unhidden),
        "copy.private_path",
        "notes",
        Some("private_path")
    ));

    // A wrong-rule exemption does not weaken the private-path finding.
    let (status, wrong_rule) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({
                "content_plan": offending,
                "allowlist": [{"rule": "copy.api_route", "block_id": "notes"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(output(&wrong_rule)["ok"], json!(false), "{wrong_rule}");
    assert!(has_finding(
        output(&wrong_rule),
        "copy.private_path",
        "notes",
        Some("private_path")
    ));
    assert_eq!(
        output(&wrong_rule)["exemptions"][0]["applied"],
        json!(false)
    );

    // The right-rule, right-block exemption suppresses only that finding.
    let (status, exempted) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({
                "content_plan": offending,
                "allowlist": [{"rule": "copy.private_path", "block_id": "notes", "reason": "recorded"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{exempted}");
    let exempted_out = output(&exempted);
    assert_eq!(exempted_out["ok"], json!(true), "{exempted_out}");
    assert_eq!(exempted_out["findings"], json!([]));
    assert_eq!(exempted_out["exemptions"][0]["applied"], json!(true));

    // The same rule on another block is not exempted.
    let two_blocks = json!({
        "blocks": [
            {"id": "notes", "kind": "prose", "body": "See crates/actions/src/lib.rs for details."},
            {"id": "other", "kind": "prose", "body": "Call /api/items for the list."}
        ]
    });
    let (status, other_block) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({
                "content_plan": two_blocks,
                "allowlist": [{"rule": "copy.private_path", "block_id": "notes"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    let other_out = output(&other_block);
    assert_eq!(other_out["ok"], json!(false), "{other_out}");
    assert!(has_finding(
        other_out,
        "copy.api_route",
        "other",
        Some("api_route")
    ));
    assert!(!has_finding(
        other_out,
        "copy.private_path",
        "notes",
        Some("private_path")
    ));

    // An adapter-scoped exemption does not apply to another adapter.
    let (status, other_adapter) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({
                "content_plan": offending,
                "adapter": "homepage_manifest_v1",
                "audience": "public",
                "allowlist": [{
                    "rule": "copy.private_path",
                    "block_id": "notes",
                    "adapter": "newsletter",
                    "audience": "public"
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(
        output(&other_adapter)["ok"],
        json!(false),
        "{other_adapter}"
    );
    assert!(has_finding(
        output(&other_adapter),
        "copy.private_path",
        "notes",
        Some("private_path")
    ));
    running.shutdown().await;
}
