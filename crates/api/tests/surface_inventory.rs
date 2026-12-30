//! The router, the connector registry and the API configuration, compared with exact lists
//! (SPEC_V2 §0.3, D83).
//!
//! A new route family, connector kind or host setting fails here until it is put on a list, and
//! so does a listed one that disappears. A new user surface needs a decision first (D83).
//! Everything compared is built and inspected: the router [`conveyor_api::app`] returns for the
//! test configuration, the connector registry, and the `HOST` and `ORIGIN` names
//! [`conveyor_api::Config`] asks for under development auth (today it asks for no `ORIGIN` name).
//! No request is sent. axum has no public route listing, so the paths come from the router's
//! `Debug` output; the test then requires every OpenAPI path, every action route and `/mcp` in
//! what it read, so a change of that format fails instead of passing on an empty list.
//!
//! This does not show that no fourth surface exists. It does not see:
//!
//! - a UI under a route family that is already listed (a family is the first segment, or
//!   `/api/<x>`);
//! - a path answered in the fallback or a layer (`/config.json`, `/walk/*`, `/design/*`), or a
//!   route mounted only under another configuration;
//! - a channel route outside the connector registry, when its family is listed;
//! - what a listed channel may do: only the names of the kinds are compared, not their actions;
//! - a file inside a directory the image copies;
//! - another `apps/*` server, or the hostnames a deployment routes here;
//! - a host setting read outside `Config`, or one named without `HOST` or `ORIGIN`;
//! - a setting `Config` asks for only when another setting is present, because only development
//!   auth is set.
//!
//! `surface_sources.rs` checks some of these in the source text; that is not proof.

use crate::support;

use std::cell::RefCell;
use std::collections::BTreeSet;

use conveyor_actions::channel::connectors::{self, ConnectorSpec};
use support::Pg;

/// Host settings that select what a request sees. With none set, the operator origin answers.
const CONFIGURED_HOSTS: [&str; 2] = [
    // D68: the Walk's own host.
    "CONVEYOR_GAME_HOSTS",
    // The same Walk client on a cluster-reachable origin (docs/design/GEMBA-WALK-SPEC.md).
    "CONVEYOR_WALK_HOSTS",
];

/// Every route family: `/api/<resource>`, or the first segment of any other path.
const ROUTE_FAMILIES: [&str; 25] = [
    // MCP.
    "/mcp",
    // The session and record API that the web UI and the Walk share.
    "/api/actions",
    "/api/authoring",
    "/api/boards",
    "/api/cards",
    "/api/copilot",
    "/api/documents",
    "/api/downloads",
    "/api/events",
    "/api/invocations",
    "/api/issues",
    "/api/me",
    "/api/meetings",
    "/api/models",
    "/api/platform",
    "/api/projects",
    "/api/tenants",
    // Approval channels: the connector callback, and signup's web queue and Telegram decision.
    "/api/channels",
    "/api/signup-approvals",
    // Machine callers and probes.
    "/__dev",
    "/api/admin",
    "/api/jobs",
    "/health",
    "/metrics",
    "/version",
];

/// Connectors that carry one of the three surfaces.
const SURFACE_CONNECTORS: [&str; 2] = ["web", "mcp"];

/// The channels approved beside the three surfaces.
///
/// - `telegram`: decided as a channel for approving work, by the owner decision
///   `TELEGRAM-APPROVALS` of 2026-12-30
///   (`docs/plans/architecture/owner-decisions-2026-12-30-telegram.md`), the exception in SPEC_V2
///   D83. Its wider use is not decided: by default it may run the 22 actions of
///   `CONNECTOR_DEFAULT_ACTIONS` (`crates/actions/src/channel/mod.rs`), among them
///   `projects.create` and `projects.close`.
/// - `webhook`: not part of that decision, which lists it as not decided. Only D31 in
///   `docs/SPEC.md` names it: "Adding a JSON gateway is a `webhook` binding and no code".
///
/// This test does not check what a channel may do.
const APPROVED_CHANNELS: [&str; 2] = ["telegram", "webhook"];

/// Every difference between a list and what was found, in either direction. Copies count: a name
/// found twice needs two entries.
pub fn differences(
    kind: &str,
    listed: &[&str],
    found: impl IntoIterator<Item = String>,
) -> Vec<String> {
    let mut missing = listed.to_vec();
    let mut problems = Vec::new();
    for name in found {
        match missing.iter().position(|entry| *entry == name) {
            Some(index) => {
                missing.remove(index);
            }
            None => problems.push(format!(
                "{kind} `{name}` is not on its list: a new surface needs a decision first (D83)"
            )),
        }
    }
    for name in missing {
        problems.push(format!("{kind} `{name}` is listed but was not found"));
    }
    problems
}

/// Exactly `expected` is reported, each as not on its list.
pub fn assert_reported(problems: &[String], expected: &[&str]) {
    assert_eq!(problems.len(), expected.len(), "{problems:?}");
    for name in expected {
        assert!(
            problems
                .iter()
                .any(|problem| problem.starts_with(name) && problem.contains("needs a decision")),
            "{name} was not reported: {problems:?}"
        );
    }
}

fn route_family_problems(paths: &BTreeSet<String>) -> Vec<String> {
    differences("route family", &ROUTE_FAMILIES, route_families(paths))
}

fn connector_problems<'a>(specs: impl IntoIterator<Item = &'a ConnectorSpec>) -> Vec<String> {
    differences(
        "connector",
        &[&SURFACE_CONNECTORS[..], &APPROVED_CHANNELS[..]].concat(),
        specs.into_iter().map(|spec| spec.kind.to_owned()),
    )
}

/// The host settings `read` asks its lookup for, compared with [`CONFIGURED_HOSTS`].
fn host_setting_problems(read: impl FnOnce(&dyn Fn(&str) -> Option<String>)) -> Vec<String> {
    let asked = RefCell::new(BTreeSet::new());
    read(&|key: &str| {
        asked.borrow_mut().insert(key.to_owned());
        (key == "CONVEYOR_DEV_AUTH").then(|| "1".to_owned())
    });
    differences(
        "host setting",
        &CONFIGURED_HOSTS,
        asked
            .into_inner()
            .into_iter()
            .filter(|key: &String| key.contains("HOST") || key.contains("ORIGIN")),
    )
}

/// The paths in a router's `Debug` output. A path entry is `RouteId(n): "<path>"`; the fallback
/// router repeats the shape for its own catch-all and is cut off first.
fn routed_paths(router: &axum::Router) -> BTreeSet<String> {
    let debug = format!("{router:?}");
    let (routes, _) = debug
        .split_once("fallback_router: ")
        .expect("axum's Router Debug names its fallback router");
    routes
        .split("RouteId(")
        .skip(1)
        .filter_map(|entry| {
            entry
                .trim_start_matches(|digit: char| digit.is_ascii_digit())
                .strip_prefix("): \"")?
                .split_once('"')
        })
        .map(|(path, _)| path.to_owned())
        .collect()
}

fn route_family(path: &str) -> String {
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());
    match (segments.next(), segments.next()) {
        (None, _) => "/".to_owned(),
        (Some("api"), Some(resource)) => format!("/api/{resource}"),
        (Some(first), _) => format!("/{first}"),
    }
}

fn route_families(paths: &BTreeSet<String>) -> BTreeSet<String> {
    paths.iter().map(|path| route_family(path)).collect()
}

// @verify=SF-3
#[tokio::test]
async fn the_built_surfaces_match_the_approved_lists() {
    let pg = Pg::fresh().await;
    let state = conveyor_api::AppState::connect(support::config(&pg))
        .await
        .expect("AppState");
    let paths = routed_paths(&conveyor_api::app(state));

    // Nothing was lost on the way out of `Debug`.
    let document = conveyor_api::openapi();
    let documented = document["paths"].as_object().expect("OpenAPI paths");
    assert!(!documented.is_empty(), "the OpenAPI document has no paths");
    for path in documented.keys() {
        assert!(paths.contains(path), "{path} is documented but not read");
    }
    for spec in conveyor_actions::registry().iter() {
        let path = spec.route_path();
        assert!(paths.contains(&path), "{path} is an action but not read");
    }
    assert!(paths.contains("/mcp"), "the MCP transport was not read");

    let mut problems = route_family_problems(&paths);
    problems.extend(connector_problems(connectors::all()));
    problems.extend(host_setting_problems(|lookup| {
        conveyor_api::Config::from_lookup(lookup).expect("a development configuration");
    }));
    assert!(
        problems.is_empty(),
        "{}\nRoutes are compared by family only (first segment, or /api/<x>). Not covered: UI paths \
         under a listed family, paths answered in the fallback or a layer, routes mounted only \
         under some configuration, and a bespoke channel route outside the registry.",
        problems.join("\n")
    );
}

/// The negative controls: every planted door goes in through the reader the bound test uses, and
/// each is reported by name.
#[test]
fn a_planted_route_connector_or_host_setting_is_reported() {
    let mut listed_and_planted = axum::Router::new()
        .route(
            "/kiosk/{screen}",
            axum::routing::get(|| async { "planted" }),
        )
        .route(
            "/api/slack/events",
            axum::routing::post(|| async { "planted" }),
        )
        .fallback(|| async { "fallback" });
    for family in ROUTE_FAMILIES {
        listed_and_planted = listed_and_planted.route(
            &format!("{family}/listed"),
            axum::routing::get(|| async { "listed" }),
        );
    }
    assert_reported(
        &route_family_problems(&routed_paths(&listed_and_planted)),
        &["route family `/api/slack`", "route family `/kiosk`"],
    );

    let slack = ConnectorSpec {
        kind: "slack",
        ..connectors::webhook::SPEC
    };
    assert_reported(
        &connector_problems(connectors::all().iter().chain([&slack])),
        &["connector `slack`"],
    );

    assert_reported(
        &host_setting_problems(|lookup| {
            conveyor_api::Config::from_lookup(lookup).expect("a development configuration");
            assert!(lookup("CONVEYOR_KIOSK_HOSTS").is_none());
            assert!(lookup("CONVEYOR_KIOSK_ORIGIN").is_none());
        }),
        &[
            "host setting `CONVEYOR_KIOSK_HOSTS`",
            "host setting `CONVEYOR_KIOSK_ORIGIN`",
        ],
    );
}

/// A listed route family, connector or host setting that disappears is reported too.
#[test]
fn a_missing_route_connector_or_host_setting_is_reported() {
    let only_mcp = axum::Router::new()
        .route("/mcp", axum::routing::get(|| async { "listed" }))
        .fallback(|| async { "fallback" });
    let families = route_family_problems(&routed_paths(&only_mcp));
    assert_eq!(families.len(), ROUTE_FAMILIES.len() - 1, "{families:?}");
    assert!(
        families
            .iter()
            .all(|problem| problem.ends_with("is listed but was not found")),
        "{families:?}"
    );
    assert_eq!(
        connector_problems(
            connectors::all()
                .iter()
                .filter(|connector| connector.kind != "telegram")
        ),
        ["connector `telegram` is listed but was not found"]
    );
    assert_eq!(
        host_setting_problems(|_| {}),
        [
            "host setting `CONVEYOR_GAME_HOSTS` is listed but was not found",
            "host setting `CONVEYOR_WALK_HOSTS` is listed but was not found",
        ]
    );
}
