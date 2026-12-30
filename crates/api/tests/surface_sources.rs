//! Source check, not proof: three texts that say which surfaces the build should have, compared
//! with exact lists. Nothing here runs the server or builds the image, so it carries no scenario
//! id; `surface_inventory.rs` inspects the built router, registry and configuration.
//!
//! The texts are the SPEC_V2 §0.3 table, the `HOST` and `ORIGIN` names in the sources of `crates/`
//! and `apps/server`, and the Dockerfile commands that touch the served site.
//!
//! What it does not see:
//!
//! - In the Dockerfile: the files inside a directory it copies, a `RUN` whose path is held in a
//!   variable (`cp x "$ROOT"`), a path a script writes, what the web UI's own build emits,
//!   a `RUN` that unpacks an archive at a path without a site marker, and a runtime `FROM` image
//!   that already carries site files.
//! - In the sources: a name that is not one whole upper-case string literal, a setting named
//!   otherwise (`BIND_ADDR`, `*_URL`), and a host written in the code.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::surface_inventory::{assert_reported, differences};

const SPEC: &str = include_str!("../../../docs/SPEC_V2.md");
const SPEC_V1: &str = include_str!("../../../docs/SPEC.md");
const DOCKERFILE: &str = include_str!("../../../Dockerfile");

/// The three surfaces, as the §0.3 table names them.
const SURFACES: [&str; 3] = ["Leptos web UI", "Bevy game UI", "MCP"];

/// Every host or origin name in the sources of `crates/` and `apps/server`.
const HOST_NAMES: [&str; 9] = [
    // The two the API configuration asks for; `surface_inventory.rs` checks those.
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

/// Text that marks a Dockerfile command as touching the served site: the web UI's build output,
/// the image build's output directory, the runtime image's served root, and the override of it.
const SITE_MARKERS: [&str; 4] = ["site", "/out", "/srv", "web_root"];

/// The record worker's repository copy, which is not served.
const UNSERVED_ROOT: &str = "/srv/repo/";

/// Every Dockerfile command [`site_commands`] reads, whole and once per copy: the static fallback
/// serves whatever these put in the image.
const SITE_COMMANDS: [&str; 28] = [
    // Into the build directory of the two build stages, which is not served.
    "COPY Cargo.toml Cargo.lock rust-toolchain.toml ./",
    "COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml \
     apps/*/Cargo.toml ./",
    "COPY . .",
    "COPY Cargo.toml Cargo.lock rust-toolchain.toml ./",
    "COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml \
     apps/*/Cargo.toml ./",
    "COPY . .",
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
    "if [ -d docs/design/docs/standards ]; \
     then cp -a docs/design/docs/standards /out/site/design/docs/; fi",
    "for f in docs/design/docs/outputs.js docs/design/docs/control.json; \
     do if [ -f \"$$f\" ]; then cp \"$$f\" /out/site/design/docs/; fi; done",
    "for f in docs/design/docs/output-*.html; \
     do if [ -f \"$$f\" ]; then cp \"$$f\" /out/site/design/docs/; fi; done",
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

/// The specification text the lists here and in `surface_inventory.rs` rest on, quoted because line
/// numbers move.
const CITATIONS: [(&str, &str, &str); 10] = [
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
        "D83, the telegram exception",
        SPEC,
        "Telegram stays as an extra way to approve work",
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

/// Whether a command can write to the served site: it carries a [`SITE_MARKERS`] text, or it is a
/// `COPY`, `ADD` or `WORKDIR` whose target is relative, is the root, or holds `..` or a variable,
/// so that its text does not say where the files land.
fn touches_the_site(command: &str) -> bool {
    let command = command.to_lowercase();
    let served = command.replace(UNSERVED_ROOT, "");
    if SITE_MARKERS.iter().any(|marker| served.contains(marker)) {
        return true;
    }
    let instruction = command.strip_prefix("onbuild ").unwrap_or(&command);
    let mut words = instruction.split(' ');
    let places_files = matches!(words.next(), Some("copy" | "add" | "workdir"));
    let target = words.next_back().unwrap_or_default();
    places_files
        && (!target.starts_with('/')
            || target.trim_matches(['/', '.']).is_empty()
            || target.contains("..")
            || target.contains('$'))
}

/// The Dockerfile commands that can write to the served site, one entry per copy. Comment lines
/// are dropped, continued lines are joined, spaces are collapsed, and an instruction is cut at
/// `&&` only, so a loop or a condition stays whole. Nothing tries to understand the command: any
/// new, repeated or changed one is reported.
fn site_commands(dockerfile: &str) -> Vec<String> {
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
    text.lines()
        .flat_map(|instruction| instruction.split("&&"))
        .map(|command| command.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|command| touches_the_site(command))
        .collect()
}

fn site_command_problems(dockerfile: &str) -> Vec<String> {
    differences("site command", &SITE_COMMANDS, site_commands(dockerfile))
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

fn host_name_problems(roots: &[PathBuf]) -> Vec<String> {
    differences("host or origin name", &HOST_NAMES, host_names(roots))
}

fn surface_problems(spec: &str) -> Vec<String> {
    differences("surface", &SURFACES, specified_surfaces(spec))
}

#[test]
fn the_surface_sources_match_their_lists() {
    for (name, document, quote) in CITATIONS {
        assert!(
            document.contains(quote),
            "{name}: the specification no longer says {quote:?}"
        );
    }
    let mut problems = surface_problems(SPEC);
    problems.extend(host_name_problems(&[
        repository().join("crates"),
        repository().join("apps/server"),
    ]));
    problems.extend(site_command_problems(DOCKERFILE));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_planted_or_missing_specified_surface_is_reported() {
    assert_reported(
        &surface_problems(&SPEC.replace("| **MCP**", "| **Kiosk UI** | planted |\n| **MCP**")),
        &["surface `Kiosk UI`"],
    );
    assert_eq!(
        surface_problems(&SPEC.replace("| **MCP**", "| MCP")),
        ["surface `MCP` is listed but was not found"]
    );
}

/// Each way to put a tree in the served site is reported when it is added to the real Dockerfile.
#[test]
fn a_planted_site_command_is_reported() {
    for planted in [
        "RUN cp -a apps/kiosk /out/site/",
        "COPY apps/kiosk /srv/site/kiosk",
        "RUN mkdir -p /out/site/kiosk.v2",
        "RUN cp -a apps/kiosk \"/out/site/kiosk\"",
        "RUN cp -a apps/kiosk target/site/",
        "WORKDIR /srv",
        "WORKDIR $ROOT",
        "ENV CONVEYOR_WEB_ROOT=/opt/kiosk",
        "ADD apps/kiosk $ROOT/kiosk",
        "ADD apps/kiosk /$ROOT/kiosk",
        "COPY apps/kiosk ./kiosk",
        "COPY rootfs/ /",
        "ADD kiosk.tar /",
        "COPY rootfs/ /var/..",
        "ADD kiosk.tar /var/..",
        "copy [\"apps/kiosk\", \"kiosk\"]",
        // A second copy of a listed command.
        "COPY . .",
    ] {
        let expected = format!("site command `{planted}`");
        assert_reported(
            &site_command_problems(&format!("{DOCKERFILE}\n{planted}\n")),
            &[expected.as_str()],
        );
    }

    // Inside the real build instruction: a loop whose copy line is already in a listed loop, a
    // second copy of a listed command, and a comment between continued lines.
    let anchor = "    && mkdir -p /out/site/walk \\\n";
    assert_eq!(DOCKERFILE.matches(anchor).count(), 1);
    for (planted, command) in [
        (
            "    && for f in apps/kiosk/*; do \\\n         \
             if [ -f \"$$f\" ]; then cp \"$$f\" /out/site/design/docs/; fi; \\\n       done \\\n",
            "for f in apps/kiosk/*; \
             do if [ -f \"$$f\" ]; then cp \"$$f\" /out/site/design/docs/; fi; done",
        ),
        (anchor, "mkdir -p /out/site/walk"),
        (
            "    && cp -a apps/kiosk \\\n    # a comment\n         /out/site/ \\\n",
            "cp -a apps/kiosk /out/site/",
        ),
    ] {
        let dockerfile = DOCKERFILE.replace(anchor, &format!("{planted}{anchor}"));
        let expected = format!("site command `{command}`");
        assert_reported(&site_command_problems(&dockerfile), &[expected.as_str()]);
    }

    assert_eq!(
        site_command_problems(&DOCKERFILE.replace(anchor, "")),
        ["site command `mkdir -p /out/site/walk` is listed but was not found"]
    );
}

/// A host name read straight from the environment is reported when a source file is added beside
/// the real ones; one in a `tests` directory is not.
#[test]
fn a_planted_or_missing_host_name_is_reported() {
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
    let problems = host_name_problems(&[
        repository().join("crates"),
        repository().join("apps/server"),
        root.clone(),
    ]);
    std::fs::remove_dir_all(&root).expect("remove the planted sources");
    assert_reported(
        &problems,
        &[
            "host or origin name `CONVEYOR_KIOSK_HOSTS`",
            "host or origin name `CONVEYOR_KIOSK_ORIGIN`",
        ],
    );

    let problems = host_name_problems(&[repository().join("apps/server")]);
    let missing = "host or origin name `CONVEYOR_MCP_ALLOWED_HOSTS` is listed but was not found";
    assert!(
        problems.iter().any(|problem| problem == missing),
        "{problems:?}"
    );
}
