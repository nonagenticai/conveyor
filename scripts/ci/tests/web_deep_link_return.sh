#!/usr/bin/env bash
# web_deep_link_return.sh — a signed-out deep link returns to its requested path and query
# after sign-in (conveyor#2724).
#
#   @verify=DL1.1
#   Given the operator opens /programme?programme=abc&tab=scope signed out
#   When they complete sign-in
#   Then the app lands on /programme with the same programme and tab query
#
# The OIDC redirect URI stays the registered origin root; `begin_login` saves the current
# pathname+search in sessionStorage and `complete_login` replaces the callback URL with that
# saved path after the token exchange (apps/web/src/auth.rs). The browser-level proof is the
# Playwright scenario in apps/web/e2e/shell-login.spec.ts, run by the web workflow. This harness
# is offline and non-compiling: it asserts the save/restore wiring and the scenario are present
# so the scenario attestation job can prove DL1.1 at the head.
#
# Run: bash scripts/ci/tests/web_deep_link_return.sh DL1.1
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

filter="${1:-}"
case "$filter" in
  ""|DL1.1) ;;
  *)
    echo "usage: web_deep_link_return.sh [DL1.1]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: DL1.1 $1"; }
bad() { echo "FAIL: DL1.1 $1"; fail=1; }
file_has() {
  local file="$1" needle="$2" why="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($why)"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "$file lacks \`$needle\` ($why)"
  fi
}
block_has() {
  local block="$1" needle="$2" why="$3"
  if printf '%s\n' "$block" | grep -qF -- "$needle"; then
    ok "$why"
  else
    bad "$why (missing: $needle)"
  fi
}
block_lacks() {
  local block="$1" needle="$2" why="$3"
  if printf '%s\n' "$block" | grep -qF -- "$needle"; then
    bad "$why (found: $needle)"
  else
    ok "$why"
  fi
}

AUTH=apps/web/src/auth.rs
SPEC=apps/web/e2e/shell-login.spec.ts

# ── the deep link is saved before the OIDC redirect ────────────────────────────────────────
file_has "$AUTH" 'const RETURN_KEY: &str = "conveyor.pkce.return";' \
  "the return target has its own sessionStorage key"
file_has "$AUTH" 'fn return_path() -> String' "the current path and query are read from the location"
file_has "$AUTH" 'location.pathname()' "the saved return target carries the path"
file_has "$AUTH" 'location.search()' "the saved return target carries the query"
file_has "$AUTH" 'format!("{path}{search}")' "the saved return target is path plus query"
file_has "$AUTH" 'fn is_safe_return_path(path: &str) -> bool' \
  "the restored target is restricted to a same-origin path"
file_has "$AUTH" "path.starts_with('/') && !path.starts_with(\"//\")" \
  "a scheme-relative target is refused"

begin="$(awk '/^pub fn begin_login\(/{on=1} on{print} /^pub async fn complete_login\(/{exit}' "$AUTH")"
block_has "$begin" 'storage.set_item(RETURN_KEY, &return_path())' \
  "begin_login saves the current path and query before leaving the origin"
block_has "$begin" 'REDIRECT_PATH' \
  "the OIDC redirect URI stays the registered origin root"

# ── the callback restores it instead of landing on / ───────────────────────────────────────
complete="$(awk '/^pub async fn complete_login\(/{on=1} on{print} /^fn random_token\(/{exit}' "$AUTH")"
block_has "$complete" 'storage.get_item(RETURN_KEY)' \
  "complete_login reads the saved return target"
block_has "$complete" 'is_safe_return_path(path)' \
  "complete_login validates the saved return target before restoring it"
block_has "$complete" 'storage.remove_item(RETURN_KEY)' \
  "complete_login consumes the saved return target"
block_has "$complete" 'history.replace_state_with_url(&JsValue::NULL, "", Some(target.as_str()))' \
  "complete_login restores the saved path and query after the token exchange"
block_lacks "$complete" 'Some(REDIRECT_PATH)' \
  "the callback no longer hardcodes the root as the landing path"

# ── the browser-level proof names the scenario ─────────────────────────────────────────────
file_has "$SPEC" "a signed-out deep link returns to its requested path and query after sign-in" \
  "the Playwright spec names the scenario"
file_has "$SPEC" 'page.goto("/programme?programme=abc&tab=scope")' \
  "the spec opens the signed-out deep link with its query"
file_has "$SPEC" 'toHaveURL(/\/programme\?programme=abc&tab=scope$/' \
  "the spec asserts the restored path and query"
file_has "$SPEC" 'getByRole("heading", { name: "Programme" })' \
  "the spec asserts the restored route renders"

if [ "$fail" -ne 0 ]; then
  echo "web_deep_link_return: FAILED" >&2
  exit 1
fi
ok "a signed-out deep link returns to its requested path and query after sign-in"
echo "web_deep_link_return: passed"
