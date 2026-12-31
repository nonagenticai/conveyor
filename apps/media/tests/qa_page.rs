//! CONTENT WP3 (conveyor#2942) — `media.qa_page` real-browser QA across a viewport matrix.
//!
//! The real-browser half of `contentwp3.1` (the tagged scenario lives in
//! `crates/actions/tests/content_qa.rs::qa_page_runner_viewport_matrix`): a clean page served over
//! loopback passes across desktop and mobile with deterministic `report.json` and a
//! `screenshots.zip` artifact sha256, a stored dist document runs through the same runner, and
//! each blocking defect (horizontal overflow, console error, broken anchor/internal link and
//! legibility) fails the report. Remote URLs without `allow_network` and over-cap requests are
//! refused by name.
//!
//! A host without Chrome skips the real-browser half (recorded, never reported as a pass); the
//! pure refusal checks run on every host.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use conveyor_media::browser::qa_page::{
    DEFAULT_MIN_BODY_FONT_PX, KIND, MAX_CLICK_THROUGHS, MAX_PAGES, MAX_VIEWPORTS, qa_page,
};
use conveyor_media::browser::{KINDS, NATIVE_KINDS};
use conveyor_media::common::Config;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const STYLE: &str = r#"
 html, body { margin: 0; padding: 0; background: #ffffff; color: #000000; font-family: Arial, sans-serif; font-size: 16px; }
 h1 { font-size: 24px; }
 h2 { font-size: 24px; }
 p, a, button, div { font-size: 16px; color: #000000; }
 button { background: #ffffff; border: 1px solid #000000; }
"#;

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
        "conveyor-media-qa-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work/inputs")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

fn hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn clean_html() -> String {
    format!(
        r##"<!doctype html>
<html><head><meta charset="utf-8"><title>Content QA fixture</title>
<style>{STYLE}</style></head>
<body>
<h1>Content QA fixture</h1>
<p>A clean page with readable body text.</p>
<a id="docs-link" href="/docs">Docs</a>
<a id="section-link" href="#section">Jump</a>
<h2 id="section">Section</h2>
<button id="reveal" type="button" onclick="document.getElementById('revealed').textContent='Clicked'">Reveal</button>
<div id="revealed"></div>
</body></html>
"##
    )
}

fn defect_html(extra: &str) -> String {
    format!(
        r##"<!doctype html>
<html><head><meta charset="utf-8"><title>Content QA defect fixture</title>
<style>{STYLE}</style></head>
<body>
<h1>Content QA defect fixture</h1>
<p>A readable body paragraph for the defect check.</p>
{extra}
</body></html>
"##
    )
}

/// A single-threaded loopback server on its own port; every test binds one.
fn spawn_site(pages: HashMap<String, String>) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut request = [0u8; 2048];
            let read = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..read]);
            let target = request
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let path = target.split(['?', '#']).next().unwrap_or("/");
            let normalized = if path == "/" {
                "/".to_string()
            } else {
                path.trim_end_matches('/').to_string()
            };
            if normalized == "/favicon.ico" {
                let response =
                    "HTTP/1.1 204 No Content\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
                let _ = stream.write_all(response.as_bytes());
                continue;
            }
            let (status, body) = match pages.get(&normalized) {
                Some(body) => ("200 OK", body.clone()),
                None => (
                    "404 Not Found",
                    "<!doctype html><title>Not found</title>".to_string(),
                ),
            };
            let response = format!(
                "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

fn check_ok(result: &Value, id: &str) -> bool {
    result["checks"]
        .as_array()
        .map(|checks| {
            checks
                .iter()
                .any(|check| check["id"] == json!(id) && check["ok"] == json!(true))
        })
        .unwrap_or(false)
}

async fn run_html(html: String, pages: Vec<&str>, viewports: Option<Value>) -> Value {
    let mut map = HashMap::new();
    for page in &pages {
        map.insert((*page).to_string(), html.clone());
    }
    let port = spawn_site(map);
    let config = scratch("defect");
    let mut params = json!({
        "base_url": format!("http://127.0.0.1:{port}"),
        "pages": pages,
        "allow_network": false,
        "min_body_font_px": DEFAULT_MIN_BODY_FONT_PX,
    });
    if let Some(viewports) = viewports {
        params["viewports"] = viewports;
    }
    qa_page(&params, &config).await.expect("qa_page defect run")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn viewport_matrix_report() {
    // The runner kind is registered in the browser image.
    assert_eq!(KIND, "media.qa_page");
    assert!(KINDS.contains(&KIND));
    assert!(NATIVE_KINDS.contains(&KIND));

    // Pure refusals and caps run on every host, before any browser starts.
    let config = scratch("refusals");
    let error = qa_page(
        &json!({"base_url": "https://example.com/", "pages": ["/"]}),
        &config,
    )
    .await
    .expect_err("remote URL without allow_network refused");
    assert!(
        error.to_string().contains("remote_url_not_allowed"),
        "{error}"
    );
    assert!(error.to_string().contains("allow_network"), "{error}");

    let pages: Vec<String> = (0..=MAX_PAGES).map(|index| format!("/p{index}")).collect();
    let error = qa_page(&json!({"dist_html": "<p>ok</p>", "pages": pages}), &config)
        .await
        .expect_err("page cap refused");
    assert!(error.to_string().contains("page_cap_exceeded"), "{error}");

    let viewports: Vec<Value> = (0..=MAX_VIEWPORTS)
        .map(|index| json!({"name": format!("v{index}"), "width": 800, "height": 600}))
        .collect();
    let error = qa_page(
        &json!({"dist_html": "<p>ok</p>", "viewports": viewports}),
        &config,
    )
    .await
    .expect_err("viewport cap refused");
    assert!(
        error.to_string().contains("viewport_cap_exceeded"),
        "{error}"
    );

    let clicks: Vec<Value> = (0..=MAX_CLICK_THROUGHS)
        .map(|_| {
            json!({
                "page": "/",
                "selector": "a",
                "expect_url": "/"
            })
        })
        .collect();
    let error = qa_page(
        &json!({"dist_html": "<p>ok</p>", "click_through": clicks}),
        &config,
    )
    .await
    .expect_err("click-through cap refused");
    assert!(
        error.to_string().contains("click_through_cap_exceeded"),
        "{error}"
    );

    if chrome().is_none() {
        eprintln!("no Chrome/Chromium binary; skipping the real-browser QA viewport run");
        return;
    }

    // A clean page across the viewport matrix passes with deterministic report hashes and a
    // screenshots.zip artifact sha256.
    let mut clean_pages = HashMap::new();
    let clean = clean_html();
    clean_pages.insert("/".to_string(), clean.clone());
    clean_pages.insert("/docs".to_string(), clean);
    let port = spawn_site(clean_pages);
    let config = scratch("clean");
    let params = json!({
        "base_url": format!("http://127.0.0.1:{port}"),
        "pages": ["/", "/docs"],
        "viewports": [
            {"name": "desktop", "width": 1440, "height": 900},
            {"name": "mobile", "width": 390, "height": 844}
        ],
        "click_through": [
            {
                "page": "/",
                "selector": "#docs-link",
                "viewport": "desktop",
                "expect_url": "/docs"
            },
            {
                "page": "/",
                "selector": "#reveal",
                "viewport": "desktop",
                "expect_text": "Clicked",
                "expect_selector": "#revealed"
            }
        ],
        "allow_network": false,
        "min_body_font_px": 16.0
    });
    let result = qa_page(&params, &config).await.expect("clean qa_page run");
    assert_eq!(result["status"], json!("pass"), "{result}");
    assert_eq!(result["kind"], json!("media.qa_page"));
    assert_eq!(result["min_body_font_px"], json!(16.0));
    assert_eq!(result["source"]["kind"], json!("base_url"));
    let pages_json = result["pages"].as_array().expect("pages");
    assert_eq!(pages_json.len(), 2, "{result}");
    for page in pages_json {
        let views = page["viewports"].as_array().expect("viewports");
        assert_eq!(views.len(), 2, "viewport matrix applied: {page}");
        for view in views {
            assert_eq!(view["http_status"], json!(200), "{view}");
            assert_eq!(view["console_errors"], json!([]), "{view}");
            assert_eq!(view["page_errors"], json!([]), "{view}");
            assert_eq!(view["failed_requests"], json!([]), "{view}");
            assert_eq!(view["failed_assets"], json!([]), "{view}");
            assert_eq!(
                view["horizontal_overflow"]["overflow"],
                json!(false),
                "{view}"
            );
            assert_eq!(view["anchors"]["ok"], json!(true), "{view}");
            assert_eq!(view["internal_links"]["ok"], json!(true), "{view}");
            assert_eq!(view["legibility"]["ok"], json!(true), "{view}");
            assert_eq!(
                view["legibility"]["min_body_font_px"],
                json!(16.0),
                "{view}"
            );
            let screenshot = &view["screenshot"];
            assert_eq!(
                screenshot["sha256"].as_str().map(str::len),
                Some(64),
                "{view}"
            );
            assert!(
                screenshot["bytes"].as_u64().is_some_and(|bytes| bytes > 0),
                "{view}"
            );
        }
    }
    let checks = result["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 10, "{result}");
    assert!(
        checks
            .iter()
            .all(|check| check["ok"] == json!(true) && check["blocking"] == json!(true)),
        "{result}"
    );
    assert_eq!(result["summary"]["screenshots"], json!(4));
    assert_eq!(result["summary"]["blocking_failures"], json!(0));
    let click_through = result["click_through"].as_array().expect("click-through");
    assert_eq!(click_through.len(), 2);
    assert!(
        click_through.iter().all(|entry| entry["ok"] == json!(true)),
        "{click_through:?}"
    );

    let artifacts = result["artifacts"].as_array().expect("artifacts");
    let report_artifact = artifacts
        .iter()
        .find(|artifact| artifact["name"] == json!("report.json"))
        .expect("report.json artifact");
    let zip_artifact = artifacts
        .iter()
        .find(|artifact| artifact["name"] == json!("screenshots.zip"))
        .expect("screenshots.zip artifact");
    let report_bytes = std::fs::read(config.out_dir.join("report.json")).expect("read report.json");
    let zip_bytes =
        std::fs::read(config.out_dir.join("screenshots.zip")).expect("read screenshots.zip");
    assert_eq!(report_artifact["sha256"], json!(hex(&report_bytes)));
    assert_eq!(report_artifact["bytes"], json!(report_bytes.len()));
    assert_eq!(zip_artifact["sha256"], json!(hex(&zip_bytes)));
    assert_eq!(zip_artifact["bytes"], json!(zip_bytes.len()));
    let report_json: Value = serde_json::from_slice(&report_bytes).expect("report.json parses");
    assert_eq!(report_json["status"], json!("pass"));
    assert_eq!(report_json["schema"], json!("content.qa_page_report/1"));
    let zip_text = String::from_utf8_lossy(&zip_bytes);
    for entry in [
        "screenshots/index-desktop.png",
        "screenshots/index-mobile.png",
        "screenshots/docs-desktop.png",
        "screenshots/docs-mobile.png",
    ] {
        assert!(
            zip_text.contains(entry),
            "screenshots.zip carries {entry}: {zip_text}"
        );
    }

    // A click that navigates tears down the execution context while the post-click settle frame
    // is still pending; the click-through must survive that teardown and report the destination
    // (measured on run 52584157418 shard 5: -32000 "Inspected target navigated or closed"). The
    // slow rAF override widens the settle window so the navigation commits while it is pending.
    let slow_settle = clean_html().replace(
        "</body>",
        r##"<script>window.requestAnimationFrame = (callback) => setTimeout(() => callback(performance.now()), 250);</script>
</body>"##,
    );
    let mut navigating_pages = HashMap::new();
    navigating_pages.insert("/".to_string(), slow_settle);
    navigating_pages.insert("/docs".to_string(), clean_html());
    let port = spawn_site(navigating_pages);
    let config = scratch("slow-navigation");
    let params = json!({
        "base_url": format!("http://127.0.0.1:{port}"),
        // The fixture page links same-origin to /docs; it must be a declared page or the
        // blocking internal_links check correctly reports /docs as target_not_in_pages.
        "pages": ["/", "/docs"],
        "click_through": [{
            "page": "/",
            "selector": "#docs-link",
            "viewport": "desktop",
            "expect_url": "/docs"
        }],
        "allow_network": false,
        "min_body_font_px": 16.0
    });
    let result = qa_page(&params, &config)
        .await
        .expect("slow-settle navigation run");
    let clicks = result["click_through"].as_array().expect("click-through");
    assert_eq!(clicks.len(), 1, "{result}");
    assert_eq!(clicks[0]["ok"], json!(true), "{clicks:?}");
    assert_eq!(clicks[0]["observed_path"], json!("/docs"), "{clicks:?}");
    assert_eq!(result["status"], json!("pass"), "{result}");

    // A stored dist document runs through the same runner.
    let dist_config = scratch("dist");
    let dist_html = clean_html();
    std::fs::write(
        dist_config.work_dir.join("inputs/dist.html"),
        dist_html.as_bytes(),
    )
    .expect("write dist document");
    let dist_result = qa_page(
        &json!({
            "dist": "inputs/dist.html",
            "pages": ["/", "/docs"],
            "viewports": [{"name": "desktop", "width": 1024, "height": 768}],
            "allow_network": false
        }),
        &dist_config,
    )
    .await
    .expect("dist qa_page run");
    assert_eq!(dist_result["status"], json!("pass"), "{dist_result}");
    assert_eq!(dist_result["source"]["kind"], json!("dist"));
    assert_eq!(
        dist_result["source"]["dist_sha256"].as_str().map(str::len),
        Some(64)
    );
    assert!(dist_config.out_dir.join("report.json").is_file());
    assert!(dist_config.out_dir.join("screenshots.zip").is_file());

    // Horizontal overflow fails.
    let overflow = run_html(
        defect_html(r#"<div style="width:2000px;height:8px;">wide</div>"#),
        vec!["/"],
        Some(json!([{"name": "mobile", "width": 390, "height": 844}])),
    )
    .await;
    assert_eq!(overflow["status"], json!("fail"), "{overflow}");
    assert!(!check_ok(&overflow, "horizontal_overflow"), "{overflow}");
    let view = overflow["pages"][0]["viewports"][0].clone();
    assert_eq!(
        view["horizontal_overflow"]["overflow"],
        json!(true),
        "{view}"
    );
    assert!(
        view["horizontal_overflow"]["overflow_px"]
            .as_f64()
            .is_some_and(|px| px > 0.0),
        "{view}"
    );

    // Console errors fail.
    let console = run_html(
        defect_html("<script>console.error('qa boom')</script>"),
        vec!["/"],
        None,
    )
    .await;
    assert_eq!(console["status"], json!("fail"), "{console}");
    assert!(!check_ok(&console, "console_errors"), "{console}");
    let errors = console["pages"][0]["viewports"][0]["console_errors"]
        .as_array()
        .expect("console errors");
    assert!(
        errors
            .iter()
            .any(|entry| entry.as_str().is_some_and(|text| text.contains("qa boom"))),
        "{errors:?}"
    );

    // Broken anchors and internal links fail.
    let links = run_html(
        defect_html(r##"<a href="#missing">missing anchor</a><a href="/nope">missing page</a>"##),
        vec!["/"],
        None,
    )
    .await;
    assert_eq!(links["status"], json!("fail"), "{links}");
    assert!(!check_ok(&links, "anchors"), "{links}");
    assert!(!check_ok(&links, "internal_links"), "{links}");
    let link_view = links["pages"][0]["viewports"][0].clone();
    assert!(
        link_view["anchors"]["broken"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0)
            > 0,
        "{link_view}"
    );
    assert!(
        link_view["internal_links"]["broken"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0)
            > 0,
        "{link_view}"
    );

    // Small body text fails the legibility check with the configured 16px minimum.
    let small = run_html(
        defect_html(r#"<p style="font-size:12px;">tiny text</p>"#),
        vec!["/"],
        None,
    )
    .await;
    assert_eq!(small["status"], json!("fail"), "{small}");
    assert!(!check_ok(&small, "legibility"), "{small}");
    let findings = small["pages"][0]["viewports"][0]["legibility"]["findings"]
        .as_array()
        .expect("legibility findings");
    assert!(
        findings.iter().any(|finding| {
            finding["rule"] == json!("legibility.font_size") && finding["font_px"] == json!(12.0)
        }),
        "{findings:?}"
    );
}
