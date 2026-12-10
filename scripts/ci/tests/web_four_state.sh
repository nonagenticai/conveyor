#!/usr/bin/env bash
# web_four_state.sh — UI.5: every T18 destination spec names its four states (#2115).
#
# CONVENTION (one definition, used here and in the specs): each Playwright test title carries
# exactly one state marker inside its double-quoted title string; the specs place it first:
#
#   (empty)    the destination against a tenant that holds no rows
#   (error)    the destination when its read fails
#   (happy)    the destination rendering the tenant's live rows
#   (refusal)  the server refusing the destination's one write or crossing
#
#   test("(empty) an empty tenant says so, never a fixture", async ({ page }) => {
#
# The marker must be inside the double-quoted title of a real `test(` call; its position is
# not enforced. A comment, a
# `test.skip(` or prose elsewhere does not count. A spec passes when at least one test title
# carries each of the four markers. This check does not run Playwright — the specs' own runs
# are the behaviour; this is the uniformity gate.
#
# Ten destinations, one spec each (T18 architecture plan). A missing spec, a spec with no
# marker for a state, or a marker that only appears in a comment/skip exits non-zero naming
# the spec and the missing state(s).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

SPECS=(
  apps/web/e2e/organisation.spec.ts
  apps/web/e2e/processes.spec.ts
  apps/web/e2e/authoring.spec.ts
  apps/web/e2e/portfolio.spec.ts
  apps/web/e2e/programme.spec.ts
  apps/web/e2e/system-architecture.spec.ts
  apps/web/e2e/plan.spec.ts
  apps/web/e2e/improve.spec.ts
  apps/web/e2e/operations.spec.ts
  apps/web/e2e/tools.spec.ts
)
STATES=(empty error happy refusal)

check_spec() { # $1 = spec path; 0 = all four states named, 1 = refused
  local spec="$1" state missing=()
  if [ ! -f "$spec" ]; then
    echo "FAIL: $spec does not exist (UI.5 needs all ten destination specs)"
    return 1
  fi
  for state in "${STATES[@]}"; do
    if ! grep -Eq "^[[:space:]]*test\(\"[^\"]*\(${state}\)" "$spec"; then
      missing+=("$state")
    fi
  done
  if [ "${#missing[@]}" -gt 0 ]; then
    echo "FAIL: $spec is missing the state marker(s): ${missing[*]}"
    return 1
  fi
  return 0
}

self_test() { # fixtures prove the check refuses a spec missing a state
  local tmp status=0 out rc
  tmp="$(mktemp -d)"
  mkdir -p "$tmp/good" "$tmp/bad-refusal" "$tmp/bad-empty-error" "$tmp/bad-unmarked"

  cat > "$tmp/good/spec.ts" <<'TS'
test("the destination renders the tenant's rows (happy)", async ({ page }) => {});
test("an empty tenant says so (empty)", async ({ page }) => {});
test("a failed read is the error panel (error)", async ({ page }) => {});
test("another tenant is refused (refusal)", async ({ page }) => {});
TS
  cat > "$tmp/bad-refusal/spec.ts" <<'TS'
test("the destination renders the tenant's rows (happy)", async ({ page }) => {});
test("an empty tenant says so (empty)", async ({ page }) => {});
test("a failed read is the error panel (error)", async ({ page }) => {});
TS
  cat > "$tmp/bad-empty-error/spec.ts" <<'TS'
test("the destination renders the tenant's rows (happy)", async ({ page }) => {});
test("another tenant is refused (refusal)", async ({ page }) => {});
TS
  # Markers in a comment and in test.skip() must not count: this spec names (empty) nowhere real.
  cat > "$tmp/bad-unmarked/spec.ts" <<'TS'
// test("an empty tenant says so (empty)", async ({ page }) => {});
test.skip("a skipped title that says (empty)", async ({ page }) => {});
test("the destination renders the tenant's rows (happy)", async ({ page }) => {});
test("a failed read is the error panel (error)", async ({ page }) => {});
test("another tenant is refused (refusal)", async ({ page }) => {});
TS

  if ! check_spec "$tmp/good/spec.ts" >/dev/null; then
    echo "FAIL: self-test — a spec naming all four states was refused"; status=1
  fi
  if out="$(check_spec "$tmp/bad-refusal/spec.ts")"; then
    echo "FAIL: self-test — a spec missing (refusal) passed"; status=1
  else
    printf '%s\n' "$out" | grep -qF "bad-refusal/spec.ts" || { echo "FAIL: self-test — the refusal did not name the spec"; status=1; }
    printf '%s\n' "$out" | grep -qF "refusal" || { echo "FAIL: self-test — the refusal did not name the state"; status=1; }
  fi
  if out="$(check_spec "$tmp/bad-empty-error/spec.ts")"; then
    echo "FAIL: self-test — a spec missing (empty) and (error) passed"; status=1
  else
    printf '%s\n' "$out" | grep -qF "empty" || { echo "FAIL: self-test — (empty) was not named"; status=1; }
    printf '%s\n' "$out" | grep -qF "error" || { echo "FAIL: self-test — (error) was not named"; status=1; }
  fi
  if check_spec "$tmp/bad-unmarked/spec.ts" >/dev/null; then
    echo "FAIL: self-test — markers in a comment/test.skip counted as a state"; status=1
  fi
  if check_spec "$tmp/does-not-exist.spec.ts" >/dev/null; then
    echo "FAIL: self-test — a missing spec file passed"; status=1
  fi

  rm -rf "$tmp"
  return "$status"
}

if ! self_test; then
  echo "web_four_state: self-test failed — the gate cannot be trusted" >&2
  exit 1
fi

status=0
for spec in "${SPECS[@]}"; do
  check_spec "$spec" || status=1
done
if [ "$status" -ne 0 ]; then
  echo "web_four_state: FAILED — add the missing state marker(s) to the titles above" >&2
  exit 1
fi
echo "web_four_state: ok — all ten destination specs name empty, error, happy and refusal"
