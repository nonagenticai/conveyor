//! #2409 INSP.3–INSP.5 — a real-Chrome, same-origin crawl of a fixture site that screenshots
//! every visited screen and reports one evidence row per screen.
//!
//! @verify=INSP.3 — the crawl is capped at `max_pages` and never leaves the origin; the
//! navigation graph connects visited screens only.
//! @verify=INSP.4 — every visited screen carries a title, an accessibility score and a screenshot
//! that is also stored in `screenshots.zip`.
//! @verify=INSP.5 — a screen whose navigation fails is still reported, with a null score and no
//! screenshot, and the overall score is the rounded mean of the captured screens' scores.
//!
//! The fixture site is served from an ephemeral loopback listener on a thread of this test; the
//! browser is a child process, so it reaches the listener. A host without Chrome skips each case
//! (recorded, never reported as a pass).

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use conveyor_media::browser::inspect;
use conveyor_media::common::Config;
use serde_json::{Value, json};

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
        "conveyor-media-inspect-{tag}-{}-{nanos}",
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

/// Which fixture site the listener serves. `WithBroken` gives `/two` a link to a route that
/// accepts the connection and closes it without a response.
#[derive(Clone, Copy)]
enum Site {
    Standard,
    WithBroken,
}

fn home_page(port: u16, site: Site) -> String {
    let base = format!("http://127.0.0.1:{port}");
    let third = match site {
        Site::Standard => format!(r#"<a href="{base}/three">three</a>"#),
        Site::WithBroken => format!(r#"<a href="{base}/broken">broken</a>"#),
    };
    format!(
        r#"<!doctype html>
<html><head><title>Home</title></head>
<body>
<h1>Home</h1>
<form action="{base}/two" method="get"><input name="q" value="x"><button type="submit">Go</button></form>
<img src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7" alt="pixel">
<a href="{base}/two">two</a>
{third}
<a href="https://example.com/outside">outside</a>
</body></html>
"#
    )
}

fn two_page(port: u16, site: Site) -> String {
    let base = format!("http://127.0.0.1:{port}");
    let broken = match site {
        Site::Standard => String::new(),
        Site::WithBroken => format!(r#"<a href="{base}/broken">broken</a>"#),
    };
    format!(
        r#"<!doctype html>
<html><head><title>Two</title></head>
<body>
<h2>Two</h2>
<a href="{base}/">home</a>
{broken}
</body></html>
"#
    )
}

fn three_page(port: u16) -> String {
    let base = format!("http://127.0.0.1:{port}");
    format!(
        r#"<!doctype html>
<html><head><title>Three</title></head>
<body>
<h3>Three</h3>
<a href="{base}/two">two</a>
</body></html>
"#
    )
}

/// A single-threaded loopback server on its own port; every test binds one.
fn spawn_server(site: Site) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            // A speculative browser connection may send nothing; bound the wait so it cannot
            // stall the single-threaded listener.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut request = [0u8; 2048];
            let read = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..read]);
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            if path == "/broken" {
                // Accept the connection, then close it without a response.
                drop(stream);
                continue;
            }
            let page = match path {
                "/two" => two_page(port, site),
                "/three" => three_page(port),
                _ => home_page(port, site),
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{page}",
                page.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

fn inspect_params(port: u16, max_pages: u32) -> Value {
    json!({"url": format!("http://127.0.0.1:{port}"), "max_pages": max_pages})
}

/// `screen-<n>.png` — the entry form INSP.4 requires.
fn is_screen_png(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("screen-") else {
        return false;
    };
    let Some(number) = rest.strip_suffix(".png") else {
        return false;
    };
    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
}

/// The local-header filenames of a zip archive. Scans for the local header signature and accepts
/// a candidate only when its fixed fields frame a printable filename, which keeps a signature-like
/// byte sequence inside compressed data from being read as an entry.
fn local_header_names(bytes: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    for offset in 0..bytes.len().saturating_sub(29) {
        if bytes[offset..offset + 4] != [0x50, 0x4b, 0x03, 0x04] {
            continue;
        }
        let name_len = u16::from_le_bytes([bytes[offset + 26], bytes[offset + 27]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[offset + 28], bytes[offset + 29]]) as usize;
        let start = offset + 30;
        let Some(end) = start.checked_add(name_len) else {
            continue;
        };
        if name_len == 0 || name_len > 512 || end > bytes.len() {
            continue;
        }
        if extra_len > 4096 {
            continue;
        }
        let name = &bytes[start..end];
        if name
            .iter()
            .all(|byte| byte.is_ascii_graphic() || *byte == b' ')
        {
            names.push(String::from_utf8_lossy(name).into_owned());
        }
    }
    names
}

fn path_of(base: &str, screen: &Value) -> String {
    let url = screen["url"].as_str().unwrap_or_default();
    url.strip_prefix(base).unwrap_or(url).to_string()
}

/// @verify=INSP.3 — the crawl stays on the origin, is capped at `max_pages`, and reports a graph
/// over the screens it visited.
#[tokio::test]
async fn same_origin_crawl_is_capped() {
    if chrome().is_none() {
        eprintln!("no Chrome/Chromium binary; skipping the real-browser crawl (INSP.3)");
        return;
    }
    assert_eq!(inspect::KIND, "media.inspect_app", "the capability kind");

    let config = scratch("insp3");
    let port = spawn_server(Site::Standard);
    let base = format!("http://127.0.0.1:{port}");
    let result = inspect::inspect(&inspect_params(port, 2), &config)
        .await
        .unwrap_or_else(|error| panic!("the crawl failed: {error}"));

    assert_eq!(
        result["screens_discovered"],
        json!(2),
        "max_pages 2 discovers exactly two screens: {result}"
    );
    let screens = result["screens"].as_array().expect("a screens array");
    assert_eq!(screens.len(), 2, "two screen reports: {result}");

    let mut ids = BTreeSet::new();
    for screen in screens {
        let url = screen["url"].as_str().unwrap_or_default();
        assert!(
            !url.contains("example.com"),
            "the external link is never crawled, got {url}"
        );
        let screen_id = screen["screen_id"]
            .as_str()
            .unwrap_or_else(|| panic!("a screen id: {screen}"));
        ids.insert(screen_id.to_string());
    }

    let root = screens
        .iter()
        .find(|screen| matches!(path_of(&base, screen).as_str(), "" | "/"))
        .unwrap_or_else(|| panic!("the root screen is reported: {result}"));
    // The links are read in document order: `/two` is queued before `/three` and the external
    // link, so it is the second screen visited.
    let two = screens
        .iter()
        .find(|screen| path_of(&base, screen) == "/two")
        .unwrap_or_else(|| {
            panic!("the second visited screen is /two, by document order: {result}")
        });
    let root_id = root["screen_id"].as_str().expect("a root id");
    let two_id = two["screen_id"].as_str().expect("a /two id");

    let graph = result["navigation_graph"]
        .as_array()
        .expect("a navigation graph");
    assert!(
        graph.iter().any(|edge| {
            edge["from_screen"].as_str() == Some(root_id)
                && edge["to_screen"].as_str() == Some(two_id)
        }),
        "an edge from / to /two: {graph:?}"
    );
    for edge in graph {
        for end in ["from_screen", "to_screen"] {
            let id = edge[end].as_str().unwrap_or_default();
            assert!(
                ids.contains(id),
                "edge end {id} names a visited screen: {edge}"
            );
        }
    }
}

/// @verify=INSP.4 — every visited screen carries its title, score and a screenshot whose bytes
/// are also in `screenshots.zip`.
#[tokio::test]
async fn every_visited_screen_carries_its_evidence() {
    if chrome().is_none() {
        eprintln!("no Chrome/Chromium binary; skipping the real-browser crawl (INSP.4)");
        return;
    }
    let config = scratch("insp4");
    let port = spawn_server(Site::Standard);
    let result = inspect::inspect(&inspect_params(port, 3), &config)
        .await
        .unwrap_or_else(|error| panic!("the crawl failed: {error}"));

    assert_eq!(
        result["screens_discovered"],
        json!(3),
        "max_pages 3 discovers the three same-origin pages: {result}"
    );
    let screens = result["screens"].as_array().expect("a screens array");
    assert_eq!(screens.len(), 3, "three screen reports: {result}");
    assert_eq!(
        result["screenshots_captured"],
        json!(3),
        "every visited screen is captured: {result}"
    );

    let mut entries = Vec::new();
    for screen in screens {
        let title = screen["title"].as_str().expect("a string title");
        assert!(
            !title.trim().is_empty(),
            "the screen carries a non-empty title: {screen}"
        );

        let entry = screen["screenshot_entry"]
            .as_str()
            .unwrap_or_else(|| panic!("a screenshot entry: {screen}"));
        assert!(
            is_screen_png(entry),
            "the screenshot entry is screen-<n>.png, got {entry}"
        );

        let bytes = screen["screenshot_bytes"].as_u64().unwrap_or(0);
        assert!(bytes > 0, "the screenshot carries bytes: {screen}");

        let sha = screen["screenshot_sha256"]
            .as_str()
            .unwrap_or_else(|| panic!("a screenshot sha256: {screen}"));
        assert!(
            sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "the screenshot digest is 64 hex characters, got {sha}"
        );

        let score = &screen["accessibility_score"];
        assert!(
            score.is_i64() || score.is_u64(),
            "a captured screen carries an integer accessibility score: {screen}"
        );

        entries.push(entry.to_string());
    }

    let zip = std::fs::read(config.out_dir.join("screenshots.zip"))
        .expect("the job writes screenshots.zip into out_dir");
    assert!(
        zip.starts_with(&[0x50, 0x4b, 0x03, 0x04]),
        "screenshots.zip starts with PK\\x03\\x04"
    );
    let names = local_header_names(&zip);
    for entry in &entries {
        assert!(
            names.iter().any(|name| name == entry),
            "screenshots.zip lists {entry} in its local headers: {names:?}"
        );
    }
}

/// @verify=INSP.5 — a screen that cannot be loaded is reported as failed with a null score and
/// no screenshot, and the overall score ignores it.
#[tokio::test]
async fn an_uncaptured_screen_reports_null() {
    if chrome().is_none() {
        eprintln!("no Chrome/Chromium binary; skipping the real-browser crawl (INSP.5)");
        return;
    }
    let config = scratch("insp5");
    let port = spawn_server(Site::WithBroken);
    let base = format!("http://127.0.0.1:{port}");
    let result = inspect::inspect(&inspect_params(port, 3), &config)
        .await
        .unwrap_or_else(|error| panic!("the crawl failed: {error}"));

    let screens = result["screens"].as_array().expect("a screens array");
    let broken = screens
        .iter()
        .find(|screen| path_of(&base, screen) == "/broken")
        .unwrap_or_else(|| panic!("the unreachable /broken screen is still reported: {result}"));
    assert!(
        broken["accessibility_score"].is_null(),
        "an uncaptured screen has a null accessibility score: {broken}"
    );
    assert_eq!(
        broken["status"],
        json!("failed"),
        "the unreachable screen's status: {broken}"
    );
    assert!(
        broken["screenshot_entry"].is_null(),
        "an uncaptured screen has no screenshot entry: {broken}"
    );

    let mut scores = Vec::new();
    for screen in screens {
        if path_of(&base, screen) == "/broken" {
            continue;
        }
        let score = &screen["accessibility_score"];
        assert!(
            score.is_i64() || score.is_u64(),
            "a captured screen carries an integer score: {screen}"
        );
        scores.push(score.as_f64().expect("a numeric score"));
    }
    assert_eq!(
        scores.len(),
        2,
        "two captured screens beside the broken one: {result}"
    );

    let mean = (scores.iter().sum::<f64>() / scores.len() as f64).round();
    let overall = result["overall_accessibility_score"]
        .as_f64()
        .unwrap_or_else(|| panic!("an overall accessibility score: {result}"));
    assert_eq!(
        overall, mean,
        "the overall score is the rounded mean of {scores:?}"
    );
}
