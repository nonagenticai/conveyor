# syntax=mirror.gcr.io/docker/dockerfile:1
#
# conveyor-proof: one reproducible toolchain pin for Rust -> Lean extraction.
#
# Charon is a rustc driver, so the Rust nightly must carry rustc-dev. Aeneas is
# OCaml (opam/dune) and its Lean backend needs the Lean toolchain named in its
# own `backends/lean/lean-toolchain`. All six pieces below are pinned to one
# mutually-compatible commit set (provenance in proof/README.md):
#
#   Aeneas  b89ab1eb38812ae8d668fae9974bbb92ca3eb37f
#   Charon  f981ec142c425fd41aa6b1087112af0cb55c9409   (Aeneas `charon-pin`)
#   Lean    leanprover/lean4:v4.36.0                   (Aeneas `backends/lean/lean-toolchain`)
#   Rust    nightly-2026-11-25                         (Charon `charon/rust-toolchain`)
#   OCaml   5.3.0                                      (Aeneas README build instructions)
#
# Build from the repo root:
#   docker build -t conveyor-proof:local -f proof/Dockerfile .

# Ubuntu base through mirror.gcr.io (#2449), pinned to the same ubuntu:24.04 index digest as
# Docker Hub's, so a runner-pool Docker Hub quota failure cannot red the build at `FROM`.
FROM mirror.gcr.io/library/ubuntu:24.04@sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18

ARG DEBIAN_FRONTEND=noninteractive
ARG AENEAS_COMMIT=b89ab1eb38812ae8d668fae9974bbb92ca3eb37f
ARG CHARON_COMMIT=f981ec142c425fd41aa6b1087112af0cb55c9409
ARG RUST_NIGHTLY=nightly-2026-11-25
ARG OCAML_VERSION=5.3.0
ARG LEAN_TOOLCHAIN=leanprover/lean4:v4.36.0

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    ELAN_HOME=/usr/local/elan \
    OPAMROOT=/root/.opam

# rustup installs into CARGO_HOME/bin; put it on PATH before the first use.
ENV PATH=${CARGO_HOME}/bin:$PATH

# System packages: C/C++ toolchain, git/curl, OCaml build deps, Lean libgmp.
# The archive mirror occasionally serves a half-synced index ("File has unexpected size ...
# Mirror sync in progress?"); retry the index fetch boundedly before installing.
RUN for attempt in 1 2 3 4 5; do \
      apt-get update && break; \
      [ "$attempt" = 5 ] && exit 1; \
      sleep $((attempt * 5)); \
    done \
 && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl git unzip xz-utils bzip2 \
      pkg-config m4 file python3 rsync \
      opam libgmp-dev zlib1g-dev libssl-dev \
 && rm -rf /var/lib/apt/lists/*

# Rust: the pinned nightly with the components a rustc driver needs. rustfmt is
# required because Charon's documented `make` formats before building.
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal \
      --default-toolchain "${RUST_NIGHTLY}" \
      --component rustc-dev --component llvm-tools --component rust-src --component rustfmt \
 && /usr/local/cargo/bin/rustup default "${RUST_NIGHTLY}" \
 && rm -rf "${RUSTUP_HOME}/downloads" "${RUSTUP_HOME}/tmp"

# OCaml/opam: the switch named by the Aeneas build instructions.
RUN opam init --disable-sandboxing --bare -y \
 && opam switch create "${OCAML_VERSION}" "ocaml-base-compiler.${OCAML_VERSION}" -y

# Lean: elan pinned to the toolchain Aeneas' Lean backend declares.
RUN curl -sSf https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh \
      | sh -s -- -y --default-toolchain "${LEAN_TOOLCHAIN}" \
 && rm -rf "${ELAN_HOME}/downloads" "${ELAN_HOME}/tmp"

# Charon at the exact commit named by Aeneas' `charon-pin`, with its submodule.
RUN git clone https://github.com/AeneasVerif/charon /opt/charon \
 && git -C /opt/charon checkout "${CHARON_COMMIT}" \
 && git -C /opt/charon submodule update --init --recursive

# Aeneas at the exact upstream commit. Its documented layout expects a Charon
# checkout at `./charon`; a symlink to the pinned build above satisfies both the
# `check-charon-install.sh` check and dune's `(vendored_dirs charon)`.
RUN git clone https://github.com/AeneasVerif/aeneas /opt/aeneas \
 && git -C /opt/aeneas checkout "${AENEAS_COMMIT}" \
 && ln -s /opt/charon /opt/aeneas/charon

# OCaml dependencies of both projects (documented: `opam install . --deps-only`).
RUN eval "$(opam env --switch=${OCAML_VERSION} --set-switch)" \
 && opam install /opt/charon --deps-only --with-test -y \
 && opam install /opt/aeneas/src --deps-only --with-test -y \
 && rm -rf /root/.opam/download-cache

# Charon's Rust build. Upstream's `make build-charon-rust` sets
# CARGO_PROFILE_RELEASE_DEBUG=true; with full debuginfo rustc for charon_lib is
# SIGKILLed by the 8 GiB Docker VM. Same crate, same pinned commit, same
# `cargo build --release`, debuginfo off and jobs capped so it fits.
RUN cd /opt/charon/charon \
 && git submodule update --init --recursive \
 && CARGO_BUILD_JOBS=2 CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --release \
 && mkdir -p /opt/charon/bin \
 && cp -f target/release/charon target/release/charon-driver /opt/charon/bin/ \
 && rm -rf target /usr/local/cargo/registry

# Charon's OCaml library (charon-ml), built from source in the switch.
RUN eval "$(opam env --switch=${OCAML_VERSION} --set-switch)" \
 && cd /opt/charon && dune build \
 && rm -rf /opt/charon/_build

# Aeneas' OCaml build: the library and the `aeneas` executable.
RUN eval "$(opam env --switch=${OCAML_VERSION} --set-switch)" \
 && cd /opt/aeneas && make build-lib \
 && cd src && dune build \
 && mkdir -p ../bin && cp -f _build/default/main.exe ../bin/aeneas \
 && rm -rf /opt/aeneas/src/_build

# Lean boundary, deliberate: NO mathlib cache is downloaded and NO Lean library
# is built in the image. mathlib's cache is ~9,117 files and the Docker Desktop
# VM is 36.6 GB with ~9 GB free; decompressing it here exhausts the disk
# (`No space left on device`, 4,631 failures). Instead the image carries the
# Aeneas Lean backend SOURCES only, and proof/scripts/check.sh bind-mounts the
# host's proof/ dir so the mathlib checkout, cache and build artifacts all live
# on the host disk (hundreds of GB free). The sources below are what gets copied
# into that host workspace.
RUN test -f /opt/aeneas/backends/lean/lakefile.lean \
 && test -f /opt/aeneas/backends/lean/lake-manifest.json \
 && test ! -e /opt/aeneas/backends/lean/.lake

# Expose the tools on PATH. Upstream spells the version subcommands
# `charon version` and `aeneas -version`; these thin wrappers additionally accept
# the conventional `--version` and otherwise delegate untouched to the real
# binary. No version information is fabricated.
RUN printf '%s\n' \
      '#!/usr/bin/env bash' \
      'if [ "${1:-}" = "--version" ]; then shift; exec /opt/charon/bin/charon version "$@"; fi' \
      'exec /opt/charon/bin/charon "$@"' > /usr/local/bin/charon \
 && printf '%s\n' \
      '#!/usr/bin/env bash' \
      'if [ "${1:-}" = "--version" ]; then shift; exec /opt/aeneas/bin/aeneas -version "$@"; fi' \
      'exec /opt/aeneas/bin/aeneas "$@"' > /usr/local/bin/aeneas \
 && chmod +x /usr/local/bin/charon /usr/local/bin/aeneas

ENV PATH=/usr/local/bin:/opt/aeneas/bin:/opt/charon/bin:/usr/local/elan/bin:/usr/local/cargo/bin:/root/.opam/5.3.0/bin:$PATH

# `bash -l` must see the same PATH; also make rustc's private libs linkable at
# runtime (rustc-dev dylibs live in the toolchain lib dir).
RUN printf '%s\n' \
      'export PATH=/usr/local/bin:/opt/aeneas/bin:/opt/charon/bin:/usr/local/elan/bin:/usr/local/cargo/bin:/root/.opam/5.3.0/bin:$PATH' \
      'export LD_LIBRARY_PATH="$(rustc --print sysroot)/lib:${LD_LIBRARY_PATH:-}"' \
      > /etc/profile.d/99-proof-toolchain.sh

WORKDIR /proof
CMD ["bash"]
