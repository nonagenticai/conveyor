#!/usr/bin/env bash
# Guard for the walk job's browser install. The Microsoft apt mirror returns a 403 for this
# runner's noble InRelease (run 48750403967), aborting `playwright install --with-deps` at apt
# before any test runs. The step must drop that source before installing, and the suite step
# must still follow.
# @verify=WALKCI.1
# @verify=WALKCI.2
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
workflow="$root/.github/workflows/walk.yml"

# Command lines only: `#`-comments in the job also mention the install command.
rm_line="$(grep -m1 -nE '^[[:space:]]*sudo rm .*microsoft-prod\.list' "$workflow" | cut -d: -f1)"
install_line="$(grep -m1 -nE '^[[:space:]]*npx playwright install --with-deps chromium' "$workflow" | cut -d: -f1)"
suite_line="$(grep -m1 -nE '^[[:space:]]*npx playwright test' "$workflow" | cut -d: -f1)"

test -n "$rm_line" || { echo "missing the Microsoft apt source removal"; exit 1; }
test -n "$install_line" || { echo "missing the Playwright browser install"; exit 1; }
test -n "$suite_line" || { echo "the walk suite step is missing"; exit 1; }
test "$rm_line" -lt "$install_line" || { echo "the removal does not precede the install"; exit 1; }

echo "ok: the walk browser install drops the Microsoft apt source before installing Chromium"
