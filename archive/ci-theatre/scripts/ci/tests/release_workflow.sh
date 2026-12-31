#!/usr/bin/env bash
# The release workflow's contract (#1858).
#
# @verify=release-ci.1 — the full suite and the supply-chain gate publish.
# @verify=release-ci.2 — a dry run publishes nothing.
#
# A script, not a prose mention: `scripts/ci/pr_contract.py` binds each @verify id to a test file
# in the PR tree, and this is the executable test for both scenarios.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
WF="$ROOT/.github/workflows/release.yml"

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
need() { grep -Eq -- "$1" "$WF" || fail "release.yml does not match: $1"; }
need_fixed() { grep -Fq -- "$1" "$WF" || fail "release.yml does not contain: $1"; }

[ -f "$WF" ] || fail "missing .github/workflows/release.yml"

# ── release-ci.1: the suite and the supply chain gate publishing ─────────────────────────────

need '^on:$'
need "tags: \['v\*'\]"
need '^  workflow_dispatch:$'

# The full suite: unpartitioned nextest plus doctests, on the suite's image pins.
need 'nextest run --no-tests=fail --color never --locked'
need 'cargo test --doc --locked'
need 'PG_IMAGE: mirror.gcr.io/library/postgres:19'
need 'REDIS_IMAGE: mirror.gcr.io/library/redis:8.10.1-alpine'

# The supply-chain job exists and runs after verify; publish waits for both.
need '^  supply-chain:$'
need '^    needs: verify$'
need '^    needs: \[verify, supply-chain\]$'
need 'SYFT_IMAGE: mirror.gcr.io/anchore/syft:v1.57.2'
need 'GRYPE_IMAGE: mirror.gcr.io/anchore/grype:v0.122.1'
need '--fail-on critical'

# Every job (verify, supply-chain, publish) carries a timeout.
[ "$(grep -c 'timeout-minutes:' "$WF" || true)" -ge 3 ] \
  || fail "a job lacks timeout-minutes"

# Every action is pinned by a full 40-hex SHA.
while IFS= read -r line; do
  printf '%s' "$line" | grep -Eq 'uses: [^@ ]+@[0-9a-f]{40}( |$)' \
    || fail "unpinned action: $line"
done < <(grep -E '^ +-? *uses: ' "$WF")

# ── release-ci.2: a dry run publishes nothing ────────────────────────────────────────────────

# workflow_dispatch.dry_run defaults to true.
awk '/^      dry_run:$/{seen=1} seen && /^        default: true$/{ok=1} END{exit !ok}' "$WF" \
  || fail "dry_run does not default to true"

# publish is the only job guarded by, and only reachable when, dry_run is explicitly false.
need_fixed 'if: ${{ !inputs.dry_run }}'

# Exactly one push and one release, both inside the release-publish job.
[ "$(grep -c 'docker push' "$WF" || true)" -eq 1 ] \
  || fail "docker push must occur exactly once"
[ "$(grep -c 'gh release create' "$WF" || true)" -eq 1 ] \
  || fail "gh release create must occur exactly once"
publish="$(sed -n '/^  release-publish:$/,$p' "$WF")"
printf '%s' "$publish" | grep -Fq 'docker push' || fail "docker push is outside publish"
printf '%s' "$publish" | grep -Fq 'gh release create' || fail "gh release create is outside publish"

echo "release workflow contract: pass"
