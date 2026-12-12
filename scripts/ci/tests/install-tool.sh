#!/usr/bin/env bash
# Acceptance (#2101): @verify=RIVER.1
# Fixture for scripts/ci/install-tool.sh (conveyor#2101).
#
# The merge queue's only test job must not depend on a package mirror. This fixture proves the
# installer's contract without touching the runner's system:
#   - it exits 0 on a cold cache and actually produces a runnable pinned pandoc;
#   - a second run is a no-op — it must not call the network at all (a stub curl that records a
#     call and exits 1 sits ahead of the real one);
#   - the installer contains no distro-package-manager invocation.
#
# Everything is under a temp directory: HOME and RUNNER_TOOL_CACHE both point into it, so the
# test never reads or writes the real tool cache. No GitHub context, no sudo.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

installer=scripts/ci/install-tool.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "PASS $1"; }
bad() { echo "FAIL $1"; fail=1; }

[ -f "$installer" ] || bad "$installer is missing"

# ── the installer must not shell out to a distro package manager ────────────────────────────
# @verify=install-tool.4
if grep -q 'apt-get' "$installer"; then
  bad "installer mentions apt-get; a gate dependency must be a pinned asset"
else
  ok "installer contains no apt-get"
fi

export HOME="$tmp/home"
export RUNNER_TOOL_CACHE="$tmp/tools"
export GITHUB_PATH="$tmp/github-path"
mkdir -p "$HOME"
: >"$GITHUB_PATH"

# Hermetic PATH: a dev box may carry a pandoc in a package manager's bin dir (this one does),
# which would shadow the cold-cache branch and make the test pass without proving the download.
export PATH="/usr/bin:/bin:/usr/sbin:/sbin"

# ── first run: cold cache, real download, pinned version on disk ────────────────────────────
# @verify=install-tool.1
if bindir="$(bash "$installer" pandoc 2>"$tmp/run1.err")" && [ -n "$bindir" ]; then
  ok "first run exits 0 and prints the bin dir"
else
  bad "first run failed; stderr:"
  sed 's/^/    /' "$tmp/run1.err" >&2 || true
  bindir=""
fi

if [ -n "$bindir" ] && [ -x "$bindir/pandoc" ]; then
  ok "pandoc binary cached at $bindir/pandoc"
else
  bad "no runnable pandoc at \$bindir/pandoc (bindir='${bindir}')"
fi

if [ -n "$bindir" ] && grep -qxF "$bindir" "$GITHUB_PATH"; then
  ok "bin dir appended to \$GITHUB_PATH"
else
  bad "\$GITHUB_PATH does not contain the bin dir"
fi

# @verify=install-tool.2
if [ -n "$bindir" ] && first="$("$bindir/pandoc" --version | sed -n '1p')" &&
  [ "$first" = "pandoc 3.14" ]; then
  ok "pandoc --version runs: $first"
else
  bad "pandoc --version did not run or is not 3.14"
fi

# ── second run: pinned pandoc already on PATH, so no network ────────────────────────────────
# A stub curl first on PATH makes an accidental fetch a recorded failure rather than a sliver
# of extra download time.
mkdir -p "$tmp/stub"
cat >"$tmp/stub/curl" <<'STUB'
#!/usr/bin/env bash
: >"${CURL_CALLED:?}"
exit 1
STUB
chmod +x "$tmp/stub/curl"
export CURL_CALLED="$tmp/curl-called"
export PATH="$bindir:$tmp/stub:$PATH"

# @verify=install-tool.3
if out2="$(bash "$installer" pandoc 2>"$tmp/run2.err")"; then
  ok "second run exits 0"
else
  bad "second run failed"
  sed 's/^/    /' "$tmp/run2.err" >&2 || true
fi

if [ ! -e "$CURL_CALLED" ]; then
  ok "second run made no download (no-op)"
else
  bad "second run called curl; it must reuse the pinned binary on PATH"
fi

if grep -q 'already on PATH' "$tmp/run2.err"; then
  ok "second run reports the binary already on PATH"
else
  bad "second run did not take the already-on-PATH branch"
fi

[ "$fail" -eq 0 ] && echo "PASS install-tool fixture" || echo "FAIL install-tool fixture"
exit "$fail"
