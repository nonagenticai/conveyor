#!/usr/bin/env bash
# conveyor#2193 — the image job's pandoc install is pinned and retried at every site.
#
# @verify=PANDOC.1 — the three design-pack install sites pin pandoc 3.7.0.2 from its release
#   tarball, each download retries a transient github.com failure, and no site falls back to the
#   runner's apt index (which no longer carries pandoc).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
workflow=.github/workflows/ci-public.yml
test "$(grep -c 'PANDOC_VERSION=3.7.0.2' "$workflow")" -eq 3
test "$(grep -c 'pandoc-${PANDOC_VERSION}-linux-amd64.tar.gz' "$workflow")" -eq 3
test "$(grep -c 'curl -fsSL --retry 5 --retry-all-errors .*pandoc-${PANDOC_VERSION}-linux-amd64.tar.gz' "$workflow")" -eq 3
! grep -q 'apt-get install -y -qq pandoc' "$workflow"
echo "ok: pandoc is pinned and retried at all three install sites"
