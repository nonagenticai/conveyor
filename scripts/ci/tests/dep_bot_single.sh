#!/usr/bin/env bash
# @verify=depbot.1 conveyor has one dependency bot: renovate.json is absent, dependabot.yml keeps cargo, github-actions and docker
#
# Owner decision 2026-12-29: keep Dependabot (the org dependabot-automerge sweeper merges its
# PRs) and drop renovate.json, whose public preset groups the same github-actions ecosystem.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
if [ -n "$only" ] && [ "$only" != "depbot.1" ]; then
  echo "dep_bot_single: unknown scenario [$only]" >&2
  exit 2
fi
fail=0
if [ -e renovate.json ]; then
  echo "FAIL: renovate.json still present (two dependency bots)" >&2
  fail=1
fi
for eco in cargo github-actions docker; do
  if ! grep -q "package-ecosystem: ${eco}" .github/dependabot.yml; then
    echo "FAIL: .github/dependabot.yml lost the ${eco} ecosystem" >&2
    fail=1
  fi
done
if [ "$fail" = 0 ]; then
  echo "ok: depbot.1 renovate.json is absent and dependabot.yml keeps cargo, github-actions and docker"
else
  echo "FAIL: depbot.1 one dependency bot check failed" >&2
fi
exit "$fail"
