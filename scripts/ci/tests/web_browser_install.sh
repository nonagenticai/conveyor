#!/usr/bin/env bash
# Guard for the web job's browser install. packages.microsoft.com returns a 403 for this
# runner image's InRelease (the walk suite measured it in run 48750403967), aborting
# `playwright install --with-deps` at apt before any test runs. The step must drop that
# source — in both its `.list` and deb822 `.sources` spellings — refresh, then install;
# the suite step must still follow.
# @verify=WEBCI.1
# @verify=WEBCI.2
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
workflow="$root/.github/workflows/web.yml"

# Command lines only: `#`-comments in the job also mention the install command.
rm_line="$(grep -m1 -nE '^[[:space:]]*sudo rm .*microsoft-prod\.list' "$workflow" | cut -d: -f1)"
sources_line="$(grep -m1 -nE '^[[:space:]]*/etc/apt/sources\.list\.d/microsoft\*\.sources' "$workflow" | cut -d: -f1)"
update_line="$(grep -m1 -nE '^[[:space:]]*sudo apt-get update' "$workflow" | cut -d: -f1)"
install_line="$(grep -m1 -nE '^[[:space:]]*npx playwright install --with-deps chromium' "$workflow" | cut -d: -f1)"
suite_line="$(grep -m1 -nE '^[[:space:]]*npx playwright test' "$workflow" | cut -d: -f1)"

test -n "$rm_line" || { echo "missing the Microsoft apt source removal"; exit 1; }
test -n "$sources_line" || { echo "the removal does not name the deb822 .sources file"; exit 1; }
test -n "$update_line" || { echo "missing the apt refresh after the removal"; exit 1; }
test -n "$install_line" || { echo "missing the Playwright browser install"; exit 1; }
test -n "$suite_line" || { echo "the web suite step is missing"; exit 1; }
test "$rm_line" -lt "$update_line" || { echo "the removal does not precede the apt refresh"; exit 1; }
test "$update_line" -lt "$install_line" || { echo "the refresh does not precede the install"; exit 1; }
test "$install_line" -lt "$suite_line" || { echo "the suite step does not follow the install"; exit 1; }

echo "ok: the web browser install drops the Microsoft apt source before installing Chromium"
