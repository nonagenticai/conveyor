//! Exactly three user surfaces, and every door this build opens is on a list (SPEC_V2 §0.3, D83).
//!
//! The lists below are the approval record: a new host, route family, site tree or channel
//! connector fails here until a decision puts it on a list, and so does a listed one that
//! disappears.
//!
//! Read from the running code: the router [`conveyor_api::app`] builds, the environment names
//! [`conveyor_api::Config`] asks for, and the connector registry. axum has no public route
//! listing, so the paths come from the router's `Debug` output; the test then requires every
//! OpenAPI path, every action route and `/mcp` in what it read, so a change of that format fails
//! instead of passing on an empty list. Read from text only: the trees the Dockerfile puts under
//! the site root, because the static fallback serves whatever the image carries.
//!
//! Not covered: a path the fallback answers itself (`/config.json`, `/walk/*`, `/design/*`), the
//! hostnames a deployment routes here (they live in the GitOps repository), and the servers of
//! the other `apps/*` binaries.

use crate::support;

use std::cell::RefCell;
use std::collections::BTreeSet;

use support::Pg;

const SPEC: &str = include_str!("../../../docs/SPEC_V2.md");
const SPEC_V1: &str = include_str!("../../../docs/SPEC.md");
const DOCKERFILE: &str = include_str!("../../../Dockerfile");

/// The three surfaces, as the §0.3 table names them.
const SURFACES: [&str; 3] = ["Leptos web UI", "Bevy game UI", "MCP"];

/// Host settings that select what a request sees. With none set, the operator origin answers.
const HOSTS: [&str; 2] = [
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

/// Trees the image serves beside the web UI's own files at the site root. `game` and `walk` are
/// the Walk; `design` is the public programme site: published pages, not a way to work the
/// conveyor (§10.5, D64).
const SITE_TREES: [&str; 3] = ["design", "game", "walk"];

/// Connectors that carry one of the three surfaces.
const SURFACE_CONNECTORS: [&str; 2] = ["web", "mcp"];

/// Approval channels the specification names beside the three surfaces.
const APPROVED_CHANNELS: [&str; 1] = ["telegram"];

/// Connectors this build serves that SPEC_V2 does not name as a channel. This is not an approval:
/// V1 D31 describes `webhook` as the JSON gateway binding, and the owner has not ruled on it
/// under D83. A ruling moves the entry to [`APPROVED_CHANNELS`] or removes the connector.
const CONNECTORS_AWAITING_A_RULING: [&str; 1] = ["webhook"];

/// The specification text each list rests on, quoted because line numbers move.
const CITATIONS: [(&str, &str, &str); 9] = [
    (
        "D83, three surfaces",
        SPEC,
        "no fourth surface is added without a decision",
    ),
    (
        "§0.3, the Walk",
        SPEC,
        "`apps/walk` — the Gemba Walk client",
    ),
    (
        "D68, the game host",
        SPEC,
        "The Gemba Walk has its own host and its own public client",
    ),
    (
        "§10.5, the design pack",
        SPEC,
        "the **public programme site** served at `/design/`",
    ),
    (
        "telegram, meeting decisions",
        SPEC,
        "answerable from the web UI, Telegram or the agent front end over MCP",
    ),
    (
        "telegram, channels",
        SPEC,
        "The conveyor's web/Telegram/MCP channels are the **work and approval** surfaces",
    ),
    (
        "telegram, the approval seam",
        SPEC,
        "from the web meeting room, Telegram, an MCP task input request",
    ),
    (
        "V1 D31, connector class",
        SPEC_V1,
        "Web, Telegram and MCP are three instances of one interaction-connector class",
    ),
    (
        "V1 D31, webhook",
        SPEC_V1,
        "Adding a JSON gateway is a `webhook` binding and no code",
    ),
];

/// The doors one build opens.
#[derive(Clone)]
struct Inventory {
    surfaces: BTreeSet<String>,
    hosts: BTreeSet<String>,
    route_families: BTreeSet<String>,
    site_trees: BTreeSet<String>,
    connectors: BTreeSet<String>,
}

fn names(listed: &[&str]) -> BTreeSet<String> {
    listed.iter().map(|name| (*name).to_owned()).collect()
}

impl Inventory {
    /// What the lists above allow.
    fn listed() -> Self {
        Self {
            surfaces: names(&SURFACES),
            hosts: names(&HOSTS),
            route_families: names(&ROUTE_FAMILIES),
            site_trees: names(&SITE_TREES),
            connectors: names(
                &[
                    &SURFACE_CONNECTORS[..],
                    &APPROVED_CHANNELS[..],
                    &CONNECTORS_AWAITING_A_RULING[..],
                ]
                .concat(),
            ),
        }
    }

    /// Every difference from the lists, in either direction.
    fn problems(&self) -> Vec<String> {
        let listed = Self::listed();
        let mut problems = Vec::new();
        for (kind, listed, served) in [
            ("surface", &listed.surfaces, &self.surfaces),
            ("host setting", &listed.hosts, &self.hosts),
            ("route family", &listed.route_families, &self.route_families),
            ("site tree", &listed.site_trees, &self.site_trees),
            ("connector", &listed.connectors, &self.connectors),
        ] {
            for name in served.difference(listed) {
                problems.push(format!(
                    "{kind} `{name}` is not on the approved list: D83 needs a decision first"
                ));
            }
            for name in listed.difference(served) {
                problems.push(format!("{kind} `{name}` is listed but no longer served"));
            }
        }
        problems
    }
}

/// The surfaces in the §0.3 table: the bold first cell of each row.
fn specified_surfaces(spec: &str) -> BTreeSet<String> {
    let (_, rest) = spec
        .split_once("### 0.3 Interaction surfaces")
        .expect("SPEC_V2 has a section 0.3");
    let (section, _) = rest.split_once("\n### ").expect("section 0.3 ends");
    section
        .lines()
        .filter_map(|line| line.strip_prefix("| **")?.split_once("**"))
        .map(|(name, _)| name.to_owned())
        .collect()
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

/// The directories the image build creates under `/out/site`, which it serves as `/srv/site`.
fn site_trees(dockerfile: &str) -> BTreeSet<String> {
    dockerfile
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("/out/site/")?.split(['/', ';']).next())
        .filter(|name| !name.is_empty() && !name.contains('.'))
        .map(str::to_owned)
        .collect()
}

/// Every host-related name the configuration asks the environment for.
fn host_settings() -> BTreeSet<String> {
    let asked = RefCell::new(BTreeSet::new());
    conveyor_api::Config::from_lookup(|key| {
        asked.borrow_mut().insert(key.to_owned());
        (key == "CONVEYOR_DEV_AUTH").then(|| "1".to_owned())
    })
    .expect("a development configuration");
    asked
        .into_inner()
        .into_iter()
        .filter(|key: &String| key.contains("HOST"))
        .collect()
}

// @verify=SF-3
#[tokio::test]
async fn a_fourth_surface_cannot_be_added_unnoticed() {
    for (name, document, quote) in CITATIONS {
        assert!(
            document.contains(quote),
            "{name}: the specification no longer says {quote:?}"
        );
    }
    let channels = SPEC
        .lines()
        .skip_while(|line| !line.starts_with("**Channels.**"))
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for kind in CONNECTORS_AWAITING_A_RULING {
        assert!(
            !channels.contains(kind),
            "SPEC_V2 now names `{kind}` as a channel: move it to APPROVED_CHANNELS"
        );
    }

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

    let served = Inventory {
        surfaces: specified_surfaces(SPEC),
        hosts: host_settings(),
        route_families: route_families(&paths),
        site_trees: site_trees(DOCKERFILE),
        connectors: conveyor_actions::channel::connectors::all()
            .iter()
            .map(|connector| connector.kind.to_owned())
            .collect(),
    };
    let problems = served.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The negative control: each kind of door, planted through the reader the real test uses where
/// that reader takes an input, is reported by name; so is each kind of door that disappears.
#[test]
fn a_planted_fourth_surface_is_reported() {
    let listed = Inventory::listed();
    assert!(listed.problems().is_empty(), "{:?}", listed.problems());

    let planted_router = axum::Router::new()
        .route(
            "/kiosk/{screen}",
            axum::routing::get(|| async { "planted" }),
        )
        .route(
            "/api/slack/events",
            axum::routing::post(|| async { "planted" }),
        )
        .fallback(|| async { "fallback" });
    let planted_paths = routed_paths(&planted_router);
    assert_eq!(
        planted_paths,
        names(&["/kiosk/{screen}", "/api/slack/events"])
    );

    let mut planted = listed.clone();
    planted
        .route_families
        .extend(route_families(&planted_paths));
    planted
        .site_trees
        .extend(site_trees("&& mkdir -p /out/site/kiosk/assets \\"));
    planted.surfaces.extend(specified_surfaces(
        "### 0.3 Interaction surfaces\n| **Kiosk UI** | planted |\n### 0.4 Next",
    ));
    planted.hosts.insert("CONVEYOR_KIOSK_HOSTS".to_owned());
    planted.connectors.insert("slack".to_owned());
    let problems = planted.problems();
    assert_eq!(problems.len(), 6, "{problems:?}");
    for name in [
        "surface `Kiosk UI`",
        "host setting `CONVEYOR_KIOSK_HOSTS`",
        "route family `/api/slack`",
        "route family `/kiosk`",
        "site tree `kiosk`",
        "connector `slack`",
    ] {
        assert!(
            problems
                .iter()
                .any(|problem| problem.starts_with(name) && problem.contains("needs a decision")),
            "{name} was not reported: {problems:?}"
        );
    }

    let mut missing = listed;
    missing.surfaces.remove("MCP");
    missing.hosts.remove("CONVEYOR_GAME_HOSTS");
    missing.route_families.remove("/mcp");
    missing.site_trees.remove("walk");
    missing.connectors.remove("telegram");
    let problems = missing.problems();
    assert_eq!(problems.len(), 5, "{problems:?}");
    assert!(
        problems
            .iter()
            .all(|problem| problem.ends_with("is listed but no longer served")),
        "{problems:?}"
    );
}
