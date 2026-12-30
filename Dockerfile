# syntax=mirror.gcr.io/docker/dockerfile:1.19-labs@sha256:dce1c693ef318bca08c964ba3122ae6248e45a1b96d65c4563c8dc6fe80349a2
# conveyor server image (template-rust-service shape, pinned at 0c7396a).
#
# Base images are the public Docker Hub images, pulled through mirror.gcr.io (#2449), pinned by
# digest: Docker Hub's anonymous pull limit is shared across the GitHub-hosted runner pool's
# egress IP and returns 429; the mirror serves the same digests without that quota. An estate
# build may override the base with `--build-arg BASE_IMAGE=<mirror path>` without editing this
# file.
#
# The base is debian-slim rather than a Rust image (there is no glibc Rust image that fits),
# so the pinned toolchain is installed by rustup; builder, web and runtime share one glibc.
# RUST_TOOLCHAIN must equal rust-toolchain.toml.
ARG RUST_TOOLCHAIN=1.101.0
ARG BASE_IMAGE=mirror.gcr.io/library/debian:12-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc

FROM ${BASE_IMAGE} AS build
ARG RUST_TOOLCHAIN
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
# cmake/perl: aws-lc-sys (rustls' default crypto provider, via sqlx and reqwest).
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential ca-certificates cmake curl perl pkg-config \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" \
    && rustc --version

WORKDIR /src
# ⛔ A CACHE MOUNT DOES NOT SURVIVE BETWEEN GITHUB-HOSTED RUNS; a LAYER does. The workflow's
# `cache-to: type=gha` exports layers, so the third-party compile must be a layer taken BEFORE
# the first real `COPY . .`: the workspace manifests plus an empty target per member satisfy
# `cargo build -p conveyor-server` (every crates.io dependency compiles; the members are
# placeholders), and a source change then reuses it instead of re-paying the release compile
# (#915, measured 19–25 min on the image job).
# `-p conveyor-server` (not a bare workspace build): a broken sibling crate must not block
# the service image, and the binary needs no other member's artifacts beyond its deps.
# sqlx::migrate! embeds migrations/ into the binary, so the runtime image needs no SQL files.
# ⛔ Every cache mount below carries an EXPLICIT `id=`, and the two stages' ids are disjoint.
# BuildKit builds independent stages IN PARALLEL, and a cache mount's default id is its target
# path — so without distinct ids the `build` and `web` stages compiled into one registry/src and
# one /src/target at the same time. A warm ARC builder hid this; the first cold GitHub-hosted
# build failed deterministically: `failed to open …/tracing-subscriber-0.3.23/.cargo-ok:
# File exists (os error 17)` in the web stage while the build stage unpacked the same crate.
# Keep `/src/target` OUT of a cache mount here: a mount is excluded from the layer, so the
# compiled dependencies would be discarded at the end of the step.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml ./
RUN set -eu; \
    for manifest in crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml; do \
        dir="$(dirname "$manifest")"; \
        mkdir -p "$dir/src"; \
        printf '// dependency-layer placeholder\n' > "$dir/src/lib.rs"; \
        printf 'fn main() {}\n' > "$dir/src/main.rs"; \
    done
RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-build \
    cargo build --release --locked -p conveyor-server
COPY . .
# ⛔ The dependency layer compiled PLACEHOLDERS. The real sources arrive with their checkout
# mtimes, which cargo reads as OLDER than the placeholder artifacts, so it calls the members
# fresh and the final binary is the empty placeholder — measured on #941: the step below
# finished in 0.9 s and the image smoke ran a binary that printed nothing. Touch every source
# after the copy so the rebuild cannot be skipped, and assert the binary is not the placeholder
# before it can reach the runtime stage.
RUN find crates apps \( -name '*.rs' -o -name 'Cargo.toml' \) -print0 | xargs -0 -r touch \
    && touch Cargo.toml Cargo.lock
RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-build \
    cargo build --release --locked -p conveyor-server \
    && test -n "$(target/release/conveyor --version)" \
    && install -D -m 0755 target/release/conveyor /out/conveyor

# ── the static UI (one image, two hosts since ADR 0024: the operator origin and the game
# host, both served by this process; the Host decides which tree) ──────────────────────────
# cargo-leptos installs into its OWN root: a cache mount over /usr/local/cargo/bin would
# shadow the rustup cargo shim the base stage just installed.
FROM ${BASE_IMAGE} AS web
ARG RUST_TOOLCHAIN
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl pkg-config \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/opt/cargo-leptos/bin:/opt/wasm-bindgen/bin:/opt/binaryen/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" \
    && rustup target add wasm32-unknown-unknown

WORKDIR /src
# The two tool installs do not depend on the source, and a LAYER is what survives between
# GitHub-hosted runs, so they are a pre-`COPY . .` layer and paid once per cache generation
# (#915). The earlier one-step form existed because the install roots were cache MOUNTS, which
# a later step cannot see ("no such command: leptos", measured on PR #9); installing into the
# image's /opt removes that constraint. The registry mount only keeps the crate sources warm.
RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-web \
    cargo install cargo-leptos --version 0.3.11 --locked --root /opt/cargo-leptos \
    && cargo install wasm-bindgen-cli --version 0.2.130 --locked --root /opt/wasm-bindgen \
    # cargo-leptos uses a PATH binary before it downloads one (0.3.11 Executable::get), so
    # binaryen is installed here rather than fetched during the build. The whole archive is
    # extracted: bin/wasm-opt resolves lib/ beside it through RPATH.
    && curl -fsSL --proto '=https' --tlsv1.2 --retry 5 --retry-delay 5 --retry-all-errors --connect-timeout 20 \
         -o /tmp/binaryen.tar.gz \
         "https://github.com/WebAssembly/binaryen/releases/download/version_123/binaryen-version_123-x86_64-linux.tar.gz" \
    && echo "e959f2170af4c20c552e9de3a0253704d6a9d2766e8fdb88e4d6ac4bae9388fe  /tmp/binaryen.tar.gz" | sha256sum -c - \
    && mkdir -p /opt/binaryen \
    && tar -xzf /tmp/binaryen.tar.gz -C /opt/binaryen --strip-components=1 \
    && rm -f /tmp/binaryen.tar.gz \
    && wasm-bindgen --version \
    && wasm-opt --version
# ⛔ A CACHE MOUNT DOES NOT SURVIVE BETWEEN GITHUB-HOSTED RUNS; a LAYER does (#915, #2964).
# The registry-backed cache export carries layers, so the web stage's third-party compile
# must be a layer taken BEFORE the first real `COPY . .`: the workspace manifests plus
# placeholder sources satisfy both wasm builds, and a source-only change then reuses this
# layer instead of re-paying the release compile. The placeholder manifest set mirrors the
# build stage (including the non-member `crates/walk-world/traversal` path dependency).
# `cargo leptos build` invokes
#   cargo build --package=conveyor-web --lib --target-dir=/src/target/front
#       --target=wasm32-unknown-unknown --features=csr --release --locked
# with the Project::to_envs(wasm=true) variables below; the same values (and no watch-mode
# variable, which cargo-leptos only sets when watching) are required here so cargo reuses the
# dependency artifacts and `leptos`/`leptos_config` do not compile against a different
# `option_env!` value.
# Keep `/src/target` and `/src/target/front` OUT of cache mounts: a mount is excluded from the
# layer, so the compiled dependencies would be discarded at the end of the step. The registry
# cache id stays distinct from the build stage's `cargo-registry-build` because BuildKit builds
# independent stages in parallel.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml ./
RUN set -eu; \
    for manifest in crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml; do \
        dir="$(dirname "$manifest")"; \
        mkdir -p "$dir/src"; \
        printf '// dependency-layer placeholder\n' > "$dir/src/lib.rs"; \
        printf 'fn main() {}\n' > "$dir/src/main.rs"; \
    done
RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-web \
    LEPTOS_OUTPUT_NAME=conveyor-web \
    LEPTOS_SITE_ROOT=target/site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=127.0.0.1:3000 \
    LEPTOS_RELOAD_PORT=3001 \
    LEPTOS_LIB_DIR=apps/web \
    LEPTOS_BIN_DIR=apps/web \
    LEPTOS_JS_MINIFY=true \
    LEPTOS_HASH_FILES=false \
    cargo build --release --locked -p conveyor-web --lib \
        --target wasm32-unknown-unknown --features=csr --target-dir=/src/target/front \
    && cargo build --release --locked -p walk-world --features wasm \
        --target wasm32-unknown-unknown
COPY . .
# ⛔ The dependency layer compiled PLACEHOLDERS. The real sources arrive with their checkout
# mtimes, which cargo reads as OLDER than the placeholder artifacts, so it calls the members
# fresh and the site would ship the empty placeholder wasm (the #941 trap). Touch every source
# after the copy so the rebuild cannot be skipped, and assert the bundle is real before it
# reaches the site copy.
RUN find crates apps \( -name '*.rs' -o -name 'Cargo.toml' \) -print0 | xargs -0 -r touch \
    && touch Cargo.toml Cargo.lock
RUN --mount=type=cache,target=/usr/local/cargo/registry,id=cargo-registry-web \
    cargo leptos build --release --frontend-only --cargo-locked \
    # The Gemba Walk's wasm engine (ADR 0022/0023): built here, never committed. The CLI was
    # installed in the layer above, pinned to the crate's wasm-bindgen version; a mismatch is
    # a loader failure at runtime.
    && cargo build --release --locked -p walk-world --features wasm \
         --target wasm32-unknown-unknown \
    # The placeholder cdylib optimizes to a few hundred bytes; a real Leptos bundle is orders
    # of magnitude larger. Presence plus size catches a placeholder artifact that survived the
    # layer and would otherwise ship as the UI.
    && test -s target/site/pkg/conveyor-web.js \
    && test -s target/site/pkg/conveyor-web.wasm \
    && test "$(stat -c %s target/site/pkg/conveyor-web.wasm)" -gt 4096 \
    && test -s target/wasm32-unknown-unknown/release/walk_world.wasm \
    && /opt/wasm-bindgen/bin/wasm-bindgen --target web --no-typescript \
         --out-dir apps/walk/pkg --out-name walk_world \
         target/wasm32-unknown-unknown/release/walk_world.wasm \
    && mkdir -p /out/site \
    && cp -a target/site/. /out/site/ \
    # /config.json is generated by the server from the live configuration; a copied file could
    # only go stale (the development one says dev_auth: true).
    && rm -f /out/site/config.json \
    && cp apps/web/index.html apps/web/style.css /out/site/ \
    # The design data path, served at /design: the data directory (the placeholder snapshot and
    # the live issue/standards routes), the published standards pages and output pages, and the
    # assets/docs CSS they reference. The studio mock pages, scripts and Markdown stay out of the
    # image.
    # The pack is a build output (#1215): scripts/ci/build-design-pack.sh materialises
    # docs/design/{data,docs} before the build context is assembled (the CI image job runs it; a
    # local docker build must run it first). A checkout without the data tree fails the COPY
    # below by design.
    && mkdir -p /out/site/design/assets /out/site/design/data /out/site/design/docs \
    && cp -a docs/design/assets/. /out/site/design/assets/ \
    && cp -a docs/design/data/. /out/site/design/data/ \
    && if [ -d docs/design/docs/standards ]; then cp -a docs/design/docs/standards /out/site/design/docs/; fi \
    # control.json is served from here when the synced pack lacks it. The output pages are not
    # served (the live route reads the database): the record worker checks its citations in them.
    && for f in docs/design/docs/control.json docs/design/docs/output-*.html; do \
         if [ -f "$f" ]; then cp "$f" /out/site/design/docs/; fi; \
       done \
    # The Gemba Walk (2026-11-27, ADR 0024): the static tree is served at the game host's root
    # and under /walk/ on a no-host dev origin; pkg/ is the wasm build above.
    && mkdir -p /out/site/walk \
    && cp -a apps/walk/index.html apps/walk/style.css apps/walk/src apps/walk/data apps/walk/pkg \
         /out/site/walk/ \
    # The Bevy game (2026-12-03, ADR 0027): the game host's root serves this tree. web/pkg is
    # the wasm build output the CI image job produces in web/ before the build context is
    # assembled — it is never committed, so a local docker build must produce it first, exactly
    # like the design pack above.
    # web/assets carries the rigged character the game spawns; without it the deployed host
    # answers 404 for the glb and the avatar never appears (LOOK-2's P5).
    && mkdir -p /out/site/game \
    && cp -a web/index.html web/platform.js web/boot.js web/game.css web/assets web/pkg \
         /out/site/game/

# Preserve the identity representation for clients without gzip. The game
# host streams these sidecars without recompressing on every cold start.
RUN gzip -n -9 -k -f /out/site/game/pkg/walk_game_bg.wasm /out/site/game/pkg/walk_game.js \
        /out/site/game/boot.js /out/site/game/platform.js /out/site/game/game.css \
        /out/site/game/assets/models/*.glb

# The PATH binaries above are what cargo-leptos must use; it creates this directory only when
# it downloads a tool (0.3.11 Executable::get). Non-empty after the build means the
# build-time fetch has silently returned.
RUN for dir in "${HOME:-/root}/.cache/cargo-leptos" /root/.cache/cargo-leptos; do \
      if [ -d "$dir" ] && [ -n "$(ls -A "$dir")" ]; then \
        echo "cargo-leptos downloaded a tool instead of using the PATH binary: $dir"; \
        ls -la "$dir"; \
        exit 1; \
      fi; \
    done

FROM ${BASE_IMAGE} AS runtime
# The commit this image was built from; the live design snapshot carries it. The public CI
# passes GITHUB_SHA; a local `docker build` gets "unknown" and the snapshot says so.
ARG GIT_SHA=unknown
ENV CONVEYOR_GIT_SHA=${GIT_SHA}
# When this image was built (RFC 3339); the page marks its published data stale when it
# predates this stamp (#867). Public CI passes BUILD_TIME; a local build gets "unknown".
ARG BUILD_TIME=unknown
ENV CONVEYOR_BUILD_TIME=${BUILD_TIME}
# ca-certificates: outbound https (rustls platform roots, OIDC JWKS). curl: the HEALTHCHECK.
# openssh-client (#172): the `ops.host_*` family reaches a bare-metal host through its
# forced-command agent over ssh, and the client spawns the real binary rather than linking a
# second SSH implementation. The key and the pinned known_hosts come from a mounted emptyDir.
# python3 (#1212): the record worker runs the stdlib-only publish-record/generate-standards
# pipeline; the binary itself never links Python.
# ffmpeg (and its ffprobe companion): `media.verify_recording` probes a stored film when no
# probe_evidence is supplied and `produce.demo_film` measures clip/narration documents.
# fonts-dejavu-core: the burn-in/caption drawtext filters name DejaVu, which must exist in the
# runtime image or ffmpeg renders boxes/refuses the font.
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl openssh-client python3 \
        ffmpeg fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 65532 app \
    && useradd --system --uid 65532 --gid 65532 --home-dir /var/lib/app --create-home app
COPY --from=build /out/conveyor /usr/local/bin/conveyor
# The same-origin UI. The server serves it when /srv/site exists; no deployment change is
# needed beyond this copy (CONVEYOR_WEB_ROOT overrides the path for a local run).
COPY --from=web /out/site /srv/site
# The record worker's repo-shaped root (#1212). The worker validates these paths at start:
# the Python pipeline, the output standard and programme seed, the conformance gap register,
# and the issue registry the snapshot reads (the rework register is optional). The rest of
# `docs/design` is a build output (#1215), fetched by the checks, never copied here. It writes
# only to its own temp dir.
COPY scripts /srv/repo/scripts
COPY seed /srv/repo/seed
COPY docs/evidence /srv/repo/docs/evidence
# The reviewed lists scripts/ci/check-public-pack.py reads before a publish (#4599).
COPY crates/store/src/public_card_types.txt crates/store/src/public_approval_gates.txt \
    /srv/repo/crates/store/src/
COPY docs/design/data /srv/repo/docs/design/data
# The contract port is the image default so the HEALTHCHECK below has a real port even when
# BIND_ADDR is not supplied (`docker run conveyor-app` serves on 8930 and passes its own
# probe). An explicit BIND_ADDR still moves the probe with it; the DATABASE_* URLs are
# supplied at runtime (gitops onboarding in S14; compose.yaml locally).
ENV RUST_LOG=info \
    BIND_ADDR=0.0.0.0:8930
WORKDIR /var/lib/app
USER 65532:65532
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD ["sh", "-c", "curl -fsS -o /dev/null \"http://127.0.0.1:${BIND_ADDR##*:}/health\""]
ENTRYPOINT ["/usr/local/bin/conveyor"]
