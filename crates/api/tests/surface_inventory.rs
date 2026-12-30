//! Exactly three user surfaces, and the doors listed below are the only ones of their kind
//! (SPEC_V2 §0.3, D83).
//!
//! The lists are the approval record: a new host setting, route family, channel connector or
//! Dockerfile command that touches the served site fails here until it is put on a list, and so
//! does a listed one that disappears.
//!
//! Read from the running code: the router [`conveyor_api::app`] builds, the environment names
//! [`conveyor_api::Config`] asks for, and the connector registry. axum has no public route
//! listing, so the paths come from the router's `Debug` output; the test then requires every
//! OpenAPI path, every action route and `/mcp` in what it read, so a change of that format fails
//! instead of passing on an empty list. Read from text: the Dockerfile, and the host and origin
//! names in the sources of `crates/` and `apps/server`.
//!
//! What it does not see:
//!
//! - Routes are compared by family only: the first segment, or `/api/<x>`. A UI path under a
//!   family that is already listed is not seen, nor is a path answered in the fallback or a layer
//!   (`/config.json`, `/walk/*`, `/design/*`), a route mounted only under some configuration, or
//!   a bespoke channel route outside the connector registry.
//! - A Dockerfile command is seen when its text carries one of [`SITE_MARKERS`]. The files inside
//!   a directory it copies are not seen, nor is a path held in a variable or written by a script.
//! - A host or origin name is seen when it is one whole upper-case string literal that contains
//!   `HOST` or `ORIGIN`. A name assembled at run time is not, nor is a setting named otherwise
//!   (`BIND_ADDR`, `*_URL`), nor a host written in the code.
//! - The hostnames a deployment routes here (they live in the GitOps repository) and the servers
//!   of the other `apps/*` binaries.

use crate::support;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use conveyor_actions::channel::connectors::{self, ConnectorSpec};
use support::Pg;

const SPEC: &str = include_str!("../../../docs/SPEC_V2.md");
const SPEC_V1: &str = include_str!("../../../docs/SPEC.md");
const DOCKERFILE: &str = include_str!("../../../Dockerfile");

/// The three surfaces, as the §0.3 table names them.
const SURFACES: [&str; 3] = ["Leptos web UI", "Bevy game UI", "MCP"];

/// Host settings that select what a request sees. With none set, the operator origin answers.
const CONFIGURED_HOSTS: [&str; 2] = [
    // D68: the Walk's own host.
    "CONVEYOR_GAME_HOSTS",
    // The same Walk client on a cluster-reachable origin (docs/design/GEMBA-WALK-SPEC.md).
    "CONVEYOR_WALK_HOSTS",
];

/// Every host or origin name in the sources of `crates/` and `apps/server`.
const HOST_NAMES: [&str; 9] = [
    // The two of CONFIGURED_HOSTS.
    "CONVEYOR_GAME_HOSTS",
    "CONVEYOR_WALK_HOSTS",
    // The Host values the MCP transport accepts; it is read straight from the environment.
    "CONVEYOR_MCP_ALLOWED_HOSTS",
    // Outbound: how `ops.host_*` reaches a bare-metal host over ssh.
    "CONVEYOR_HOST_AGENT_KEY",
    "CONVEYOR_HOST_AGENT_SSH_BIN",
    "CONVEYOR_HOST_AGENT_STATE_DIR",
    "CONVEYOR_HOST_AGENT_TIMEOUT_MS",
    // Outbound: the cluster API, and the pod's own name.
    "KUBERNETES_SERVICE_HOST",
    "HOSTNAME",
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

/// Text that marks a Dockerfile command as touching the served site: the web UI's build output,
/// the image build's output directory, the runtime image's served root, and the override of it.
const SITE_MARKERS: [&str; 4] = ["site", "/out", "/srv", "web_root"];

/// The record worker's repository copy, which is not served.
const UNSERVED_ROOT: &str = "/srv/repo/";

/// Every Dockerfile command that carries a [`SITE_MARKERS`] text, whole: the static fallback
/// serves whatever these put in the image.
const SITE_COMMANDS: [&str; 23] = [
    // The server binary shares the build output directory.
    "install -D -m 0755 target/release/conveyor /out/conveyor",
    "COPY --from=build /out/conveyor /usr/local/bin/conveyor",
    // The web UI.
    "RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-web \
     LEPTOS_OUTPUT_NAME=conveyor-web LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_PKG_DIR=pkg \
     LEPTOS_SITE_ADDR=127.0.0.1:3000 LEPTOS_RELOAD_PORT=3001 LEPTOS_LIB_DIR=apps/web \
     LEPTOS_BIN_DIR=apps/web LEPTOS_JS_MINIFY=true LEPTOS_HASH_FILES=false \
     cargo build --release --locked -p conveyor-web --lib --target wasm32-unknown-unknown \
     --features=csr --target-dir=/src/target/front",
    "test -s target/site/pkg/conveyor-web.js",
    "test -s target/site/pkg/conveyor-web.wasm",
    "test \"$(stat -c %s target/site/pkg/conveyor-web.wasm)\" -gt 4096",
    "mkdir -p /out/site",
    "cp -a target/site/. /out/site/",
    "rm -f /out/site/config.json",
    "cp apps/web/index.html apps/web/style.css /out/site/",
    // The public programme site: published pages, not a way to work the conveyor (§10.5, D64).
    "mkdir -p /out/site/design/assets /out/site/design/data /out/site/design/docs",
    "cp -a docs/design/assets/. /out/site/design/assets/",
    "cp -a docs/design/data/. /out/site/design/data/",
    "then cp -a docs/design/docs/standards /out/site/design/docs/",
    "for f in docs/design/docs/outputs.js docs/design/docs/control.json",
    "for f in docs/design/docs/output-*.html",
    "then cp \"$$f\" /out/site/design/docs/",
    // The Walk.
    "mkdir -p /out/site/walk",
    "cp -a apps/walk/index.html apps/walk/style.css apps/walk/src apps/walk/data apps/walk/pkg \
     /out/site/walk/",
    "mkdir -p /out/site/game",
    "cp -a web/index.html web/platform.js web/boot.js web/game.css web/assets web/pkg \
     /out/site/game/",
    "RUN gzip -n -9 -k -f /out/site/game/pkg/walk_game_bg.wasm /out/site/game/pkg/walk_game.js \
     /out/site/game/boot.js /out/site/game/platform.js /out/site/game/game.css \
     /out/site/game/assets/models/*.glb",
    // The whole tree, into the runtime image.
    "COPY --from=web /out/site /srv/site",
];

/// Connectors that carry one of the three surfaces.
const SURFACE_CONNECTORS: [&str; 2] = ["web", "mcp"];

/// Channels the specification names beside the three surfaces: `telegram` by name (§7), and
/// `webhook` by V1 D31, "Adding a JSON gateway is a `webhook` binding and no code".
const APPROVED_CHANNELS: [&str; 2] = ["telegram", "webhook"];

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
    configured_hosts: BTreeSet<String>,
    host_names: BTreeSet<String>,
    route_families: BTreeSet<String>,
    site_commands: BTreeSet<String>,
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
            configured_hosts: names(&CONFIGURED_HOSTS),
            host_names: names(&HOST_NAMES),
            route_families: names(&ROUTE_FAMILIES),
            site_commands: names(&SITE_COMMANDS),
            connectors: names(&[&SURFACE_CONNECTORS[..], &APPROVED_CHANNELS[..]].concat()),
        }
    }

    /// Every difference from the lists, in either direction.
    fn problems(&self) -> Vec<String> {
        let listed = Self::listed();
        let mut problems = Vec::new();
        for (kind, listed, served) in [
            ("surface", &listed.surfaces, &self.surfaces),
            (
                "host setting",
                &listed.configured_hosts,
                &self.configured_hosts,
            ),
            ("host or origin name", &listed.host_names, &self.host_names),
            ("route family", &listed.route_families, &self.route_families),
            ("site command", &listed.site_commands, &self.site_commands),
            ("connector", &listed.connectors, &self.connectors),
        ] {
            for name in served.difference(listed) {
                problems.push(format!(
                    "{kind} `{name}` is not on its list: a new surface needs a decision first (D83)"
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

/// The Dockerfile commands that carry a [`SITE_MARKERS`] text. Comment lines are dropped,
/// continued lines are joined, each line is cut at `;`, `&` and `|`, and spaces are collapsed.
/// Nothing tries to understand the command, so any new or changed one is reported.
fn site_commands(dockerfile: &str) -> BTreeSet<String> {
    let mut text = String::new();
    for line in dockerfile.lines() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        match line.trim_end().strip_suffix('\\') {
            Some(continued) => {
                text.push_str(continued);
                text.push(' ');
            }
            None => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    text.split(['\n', ';', '&', '|'])
        .map(|command| command.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|command| {
            let searched = command.replace(UNSERVED_ROOT, "").to_lowercase();
            SITE_MARKERS.iter().any(|marker| searched.contains(marker))
        })
        .collect()
}

/// Every host-related name `read` asks its lookup for.
fn asked_hosts(read: impl FnOnce(&dyn Fn(&str) -> Option<String>)) -> BTreeSet<String> {
    let asked = RefCell::new(BTreeSet::new());
    read(&|key: &str| {
        asked.borrow_mut().insert(key.to_owned());
        (key == "CONVEYOR_DEV_AUTH").then(|| "1".to_owned())
    });
    asked
        .into_inner()
        .into_iter()
        .filter(|key: &String| key.contains("HOST"))
        .collect()
}

/// Every whole string literal in `source` that is an upper-case name with `HOST` or `ORIGIN` in
/// it, however the code uses it.
fn host_names_in(source: &str) -> impl Iterator<Item = &str> {
    source.split('"').filter(|text| {
        (text.contains("HOST") || text.contains("ORIGIN"))
            && text
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    })
}

/// The host and origin names in every `.rs` file under `roots`, outside `tests` and `target`.
fn host_names(roots: &[PathBuf]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut files = 0;
    let mut pending = roots.to_vec();
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("read {}: {error}", directory.display()));
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                if !path.ends_with("tests") && !path.ends_with("target") {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let source = std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
                found.extend(host_names_in(&source).map(str::to_owned));
                files += 1;
            }
        }
    }
    assert!(files > 0, "no Rust source under {roots:?}");
    found
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn connector_kinds<'a>(specs: impl IntoIterator<Item = &'a ConnectorSpec>) -> BTreeSet<String> {
    specs.into_iter().map(|spec| spec.kind.to_owned()).collect()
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
        configured_hosts: asked_hosts(|lookup| {
            conveyor_api::Config::from_lookup(lookup).expect("a development configuration");
        }),
        host_names: host_names(&[
            repository().join("crates"),
            repository().join("apps/server"),
        ]),
        route_families: route_families(&paths),
        site_commands: site_commands(DOCKERFILE),
        connectors: connector_kinds(connectors::all()),
    };
    let problems = served.problems();
    assert!(
        problems.is_empty(),
        "{}\nRoutes are compared by family only (first segment, or /api/<x>). Not covered: UI paths \
         under a listed family, paths answered in the fallback or a layer, routes mounted only \
         under some configuration, and a bespoke channel route outside the registry.",
        problems.join("\n")
    );
}

/// Exactly `expected` is reported, each as not on its list.
fn assert_reported(inventory: &Inventory, expected: &[&str]) {
    let problems = inventory.problems();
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

/// The negative controls: every planted door goes in through the reader the real test uses, and
/// each is reported by name.
#[test]
fn a_planted_fourth_surface_is_reported() {
    let listed = Inventory::listed();
    assert!(listed.problems().is_empty(), "{:?}", listed.problems());

    let spec = SPEC.replace("| **MCP**", "| **Kiosk UI** | planted |\n| **MCP**");
    assert_reported(
        &Inventory {
            surfaces: specified_surfaces(&spec),
            ..listed.clone()
        },
        &["surface `Kiosk UI`"],
    );
    assert_reported(
        &Inventory {
            configured_hosts: asked_hosts(|lookup| {
                conveyor_api::Config::from_lookup(lookup).expect("a development configuration");
                assert!(lookup("CONVEYOR_KIOSK_HOSTS").is_none());
            }),
            ..listed.clone()
        },
        &["host setting `CONVEYOR_KIOSK_HOSTS`"],
    );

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
    assert_reported(
        &planted,
        &["route family `/api/slack`", "route family `/kiosk`"],
    );

    let slack = ConnectorSpec {
        kind: "slack",
        ..connectors::webhook::SPEC
    };
    assert_reported(
        &Inventory {
            connectors: connector_kinds(connectors::all().iter().chain([&slack])),
            ..listed
        },
        &["connector `slack`"],
    );
}

/// Each way to put a tree in the served site is reported when it is added to the real Dockerfile.
#[test]
fn a_planted_site_tree_is_reported() {
    for (planted, command) in [
        (
            "RUN cp -a apps/kiosk /out/site/",
            "RUN cp -a apps/kiosk /out/site/",
        ),
        (
            "COPY apps/kiosk /srv/site/kiosk",
            "COPY apps/kiosk /srv/site/kiosk",
        ),
        (
            "RUN mkdir -p /out/site/kiosk.v2",
            "RUN mkdir -p /out/site/kiosk.v2",
        ),
        (
            "RUN cp -a apps/kiosk \"/out/site/kiosk\"",
            "RUN cp -a apps/kiosk \"/out/site/kiosk\"",
        ),
        (
            "RUN true \\\n    # a comment inside\n    && cp -a apps/kiosk \\\n    target/site/",
            "cp -a apps/kiosk target/site/",
        ),
        ("WORKDIR /srv", "WORKDIR /srv"),
        (
            "ENV CONVEYOR_WEB_ROOT=/opt/kiosk",
            "ENV CONVEYOR_WEB_ROOT=/opt/kiosk",
        ),
    ] {
        let expected = format!("site command `{command}`");
        assert_reported(
            &Inventory {
                site_commands: site_commands(&format!("{DOCKERFILE}\n{planted}\n")),
                ..Inventory::listed()
            },
            &[expected.as_str()],
        );
    }
}

/// A host name read straight from the environment is reported when a source file is added beside
/// the real ones; one in a `tests` directory is not.
#[test]
fn a_planted_host_name_is_reported() {
    let root = std::env::temp_dir().join(format!("conveyor-surfaces-{}", uuid::Uuid::new_v4()));
    for (directory, source) in [
        (
            "kiosk/src",
            "fn hosts() { std::env::var(\"CONVEYOR_KIOSK_HOSTS\"); }\n\
             const FROM: &str = \"CONVEYOR_KIOSK_ORIGIN\";\n",
        ),
        (
            "kiosk/tests",
            "fn hosts() { std::env::var(\"ONLY_A_TEST_HOST\"); }\n",
        ),
    ] {
        std::fs::create_dir_all(root.join(directory)).expect("create the planted directory");
        std::fs::write(root.join(directory).join("planted.rs"), source)
            .expect("write the planted source");
    }
    let found = host_names(&[
        repository().join("crates"),
        repository().join("apps/server"),
        root.clone(),
    ]);
    std::fs::remove_dir_all(&root).expect("remove the planted sources");
    assert_reported(
        &Inventory {
            host_names: found,
            ..Inventory::listed()
        },
        &[
            "host or origin name `CONVEYOR_KIOSK_HOSTS`",
            "host or origin name `CONVEYOR_KIOSK_ORIGIN`",
        ],
    );
}

/// A listed door that disappears is reported too, again through the readers.
#[test]
fn a_door_that_disappears_is_reported() {
    let only_mcp = axum::Router::new()
        .route("/mcp", axum::routing::get(|| async { "planted" }))
        .fallback(|| async { "fallback" });
    let missing = Inventory {
        surfaces: specified_surfaces(&SPEC.replace("| **MCP**", "| MCP")),
        configured_hosts: asked_hosts(|_| {}),
        host_names: host_names(&[repository().join("apps/server")]),
        route_families: route_families(&routed_paths(&only_mcp)),
        site_commands: site_commands(&DOCKERFILE.replace("mkdir -p /out/site/walk", "true")),
        connectors: connector_kinds(
            connectors::all()
                .iter()
                .filter(|connector| connector.kind != "telegram"),
        ),
    };
    let problems = missing.problems();
    for name in [
        "surface `MCP`",
        "host setting `CONVEYOR_GAME_HOSTS`",
        "host or origin name `CONVEYOR_MCP_ALLOWED_HOSTS`",
        "route family `/health`",
        "site command `mkdir -p /out/site/walk`",
        "connector `telegram`",
    ] {
        assert!(
            problems.contains(&format!("{name} is listed but no longer served")),
            "{name} was not reported: {problems:?}"
        );
    }
    assert!(
        problems
            .iter()
            .all(|problem| problem.ends_with("is listed but no longer served")),
        "{problems:?}"
    );
}
