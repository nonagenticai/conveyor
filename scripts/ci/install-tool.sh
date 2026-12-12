#!/usr/bin/env bash
# install-tool.sh <tool>...
#
# Install a pinned release tool from the upstream project's own GitHub release, verified against
# a hard-coded sha256 before it is extracted.
#
# WHY this exists: `checks-merge` is the only test job on the merge queue, and its pandoc
# dependency used to be a distro package install against the runner's Ubuntu mirror. On
# 2026-12-10 merge-queue run 48557610691 died at that step with
#   E: Unable to locate package pandoc
# and exited 100. A mirror flake in the ONLY queue test job dequeues a green PR, so the gate's
# dependencies are fetched by us, pinned and hashed — not resolved by a package manager whose
# index can be stale or absent.
#
# ⛔ Rule: this script never uses a distro package manager, sudo or pip. A tool that cannot be
# pinned to an immutable upstream release asset with a recorded sha256 does not belong on the
# merge queue's gate (conveyor#2101).
#
# Usage: install-tool.sh <tool>[...]
#   pandoc   pinned to 3.14 (all four release assets below)
#
# Idempotent: if the pinned version is already on PATH it prints its bin dir and exits 0 without
# a download. Otherwise the verified asset is cached under
# ${RUNNER_TOOL_CACHE:-$HOME/.cache/conveyor-tools}/<tool>/<version>/ and its bin dir is appended
# to $GITHUB_PATH when that is set (CI) and always printed on stdout (local callers and steps
# that must use the tool in the same shell). Progress goes to stderr; stdout is only the bindir.
#
# Release facts, fetched 2026-12-10 from https://github.com/jgm/pandoc/releases/tag/3.14 and
# hashed from the downloaded assets (not from memory; the 3.14 release publishes .zip for macOS,
# not .tar.gz, and the zip root carries the arch suffix — the bin dir is discovered, not assumed):
#   pandoc-3.14-linux-amd64.tar.gz   c5f4720cdefb3f7bdc5d07202ef579feef0d1370773c873804dd8fdaa8c4f1b8
#   pandoc-3.14-linux-arm64.tar.gz   c692f3d78a415741bbbac4cdbbbe26fa7edca1f43d2301b982fbf4009cc8cf7f
#   pandoc-3.14-x86_64-macOS.zip     891708579061e7b1c1a6ce0df30ebb3cb2b6d0ca045ed3c8554ab830c1e0c270
#   pandoc-3.14-arm64-macOS.zip      58d6593884fec9d4424b641b92503c316d9c36decb2891ff8d73ae74dd3b6304
set -euo pipefail

PANDOC_VERSION=3.14
TOOL_CACHE="${RUNNER_TOOL_CACHE:-$HOME/.cache/conveyor-tools}"

# Backoff between the three download attempts, overridable so a test need not sleep.
if [ -n "${INSTALL_TOOL_BACKOFF:-}" ]; then
  read -r -a BACKOFFS <<<"${INSTALL_TOOL_BACKOFF}"
else
  BACKOFFS=(5 10)
fi

die() {
  echo "install-tool: $*" >&2
  exit 1
}

[ "$#" -gt 0 ] || die "usage: install-tool.sh <tool>... (known tools: pandoc)"

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    # macOS has no sha256sum; shasum -a 256 prints the same digest.
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

# Print "<asset> <sha256>" for this host, or die on an unsupported platform.
pandoc_release() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}:${arch}" in
    Linux:x86_64 | Linux:amd64)
      echo "pandoc-${PANDOC_VERSION}-linux-amd64.tar.gz c5f4720cdefb3f7bdc5d07202ef579feef0d1370773c873804dd8fdaa8c4f1b8" ;;
    Linux:aarch64 | Linux:arm64)
      echo "pandoc-${PANDOC_VERSION}-linux-arm64.tar.gz c692f3d78a415741bbbac4cdbbbe26fa7edca1f43d2301b982fbf4009cc8cf7f" ;;
    Darwin:x86_64)
      echo "pandoc-${PANDOC_VERSION}-x86_64-macOS.zip 891708579061e7b1c1a6ce0df30ebb3cb2b6d0ca045ed3c8554ab830c1e0c270" ;;
    Darwin:arm64)
      echo "pandoc-${PANDOC_VERSION}-arm64-macOS.zip 58d6593884fec9d4424b641b92503c316d9c36decb2891ff8d73ae74dd3b6304" ;;
    *)
      die "unsupported platform ${os}/${arch} for pandoc ${PANDOC_VERSION}" ;;
  esac
}

# fetch <url> <out>: three attempts around curl's own five retries.
fetch() {
  local url="$1" out="$2" attempt delay
  mkdir -p "$(dirname "$out")"
  attempt=0
  while [ "$attempt" -lt 3 ]; do
    attempt=$((attempt + 1))
    if curl -fsSL --proto '=https' --retry 5 --retry-delay 5 --retry-all-errors \
      --connect-timeout 20 -o "$out" "$url"; then
      return 0
    fi
    if [ "$attempt" -lt 3 ]; then
      delay="${BACKOFFS[$((attempt - 1))]:-10}"
      echo "install-tool: download attempt ${attempt} failed; retrying in ${delay}s" >&2
      sleep "$delay"
    fi
  done
  die "could not download ${url} after 3 attempts"
}

install_pandoc() {
  local have asset sha root archive bindir stage
  if command -v pandoc >/dev/null 2>&1; then
    have="$(pandoc --version | sed -n '1s/^pandoc //p')"
    [ "$have" = "$PANDOC_VERSION" ] ||
      die "pandoc ${have} is on PATH; the gate pins ${PANDOC_VERSION} (remove it, or put the pinned bin dir first)"
    echo "install-tool: pandoc ${PANDOC_VERSION} already on PATH at $(command -v pandoc)" >&2
    printf '%s\n' "$(dirname "$(command -v pandoc)")"
    return 0
  fi

  read -r asset sha <<<"$(pandoc_release)"
  root="${TOOL_CACHE}/pandoc/${PANDOC_VERSION}"
  bindir="$(find "$root" -maxdepth 3 -type f -name pandoc -path '*/bin/*' 2>/dev/null | head -n 1 || true)"
  if [ -n "$bindir" ]; then
    bindir="$(dirname "$bindir")"
  else
    archive="${root}/${asset}"
    if [ ! -f "$archive" ] || [ "$(sha256_of "$archive")" != "$sha" ]; then
      rm -f "$archive"
      fetch "https://github.com/jgm/pandoc/releases/download/${PANDOC_VERSION}/${asset}" "${archive}.part"
      local got
      got="$(sha256_of "${archive}.part")"
      if [ "$got" != "$sha" ]; then
        rm -f "${archive}.part"
        die "sha256 mismatch for ${asset}: got ${got}, want ${sha}"
      fi
      mv "${archive}.part" "$archive"
    fi

    case "$asset" in
      *.tar.gz) tar -xzf "$archive" -C "$root" ;;
      *.zip)
        command -v unzip >/dev/null 2>&1 || die "unzip is required for the macOS asset"
        unzip -qo "$archive" -d "$root"
        ;;
      *) die "unknown archive type: ${asset}" ;;
    esac

    bindir="$(find "$root" -maxdepth 3 -type f -name pandoc -path '*/bin/*' | head -n 1 || true)"
    [ -n "$bindir" ] || die "no pandoc binary inside ${asset}"
    bindir="$(dirname "$bindir")"
  fi

  chmod +x "${bindir}/pandoc"

  if [ -n "${GITHUB_PATH:-}" ]; then
    printf '%s\n' "$bindir" >>"$GITHUB_PATH"
  fi
  echo "install-tool: pandoc ${PANDOC_VERSION} ready at ${bindir} ($("${bindir}/pandoc" --version | sed -n '1p'))" >&2
  printf '%s\n' "$bindir"
}

for tool in "$@"; do
  case "$tool" in
    pandoc) install_pandoc ;;
    *) die "unknown tool: ${tool} (known tools: pandoc)" ;;
  esac
done
