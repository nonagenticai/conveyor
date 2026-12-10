#!/usr/bin/env bash
# Fixture matrix for scripts/ci/walk-grounding-check.py, plus the real corpus contract.
# No server, database, network or clock: the census is the population and the feature directory
# is the claim.
#
# The issue scenario binds here (the acceptance commands are the checker runs themselves):
#   @verify=walk-grounding.1 — every route maps to a grounded scenario, and no route is left without a key
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

C="python3 -I scripts/ci/walk-grounding-check.py"
fail=0
base=$(mktemp -d "${TMPDIR:-/tmp}/walk-grounding.XXXXXX")
trap 'rm -rf "$base"' EXIT

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

expect_pass() { # name, expected substring, command...
  local name="$1" want="$2"
  shift 2
  local out
  if out=$("$@" 2>&1); then
    case "$out" in
      *"$want"*) ok "$name" ;;
      *) bad "$name: output lacks '$want': $out" ;;
    esac
  else
    bad "$name: exited non-zero: $out"
  fi
}

expect_fail() { # name, expected substring, command...
  local name="$1" want="$2"
  shift 2
  local out
  if out=$("$@" 2>&1); then
    bad "$name: exited 0"
    return
  fi
  case "$out" in
    *"$want"*) ok "$name" ;;
    *) bad "$name: output lacks '$want': $out" ;;
  esac
}

# 1. The committed corpus grounds the whole census. This is the real-population case.
expect_pass "the corpus grounds the census" "66 routes grounded" \
  $C --routes --record docs/evidence/walk-census.json

# 2. A record route with no scenario is named.
d="$base/missing"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}, {"pattern": "/b"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/a
  Scenario: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "a record route without a scenario is unmapped" "unmapped route /b" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 3. A scenario naming a route the record does not carry is an orphan.
d="$base/orphan"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/a
  Scenario: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element

  @route=/orphan
  Scenario: /orphan mounts its destination
    Given I open "{{WALK_ORIGIN}}/orphan"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "a scenario outside the record is an orphan" "orphan @route=/orphan" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 4. Two scenarios for one route are a duplicate.
d="$base/duplicate"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/a
  Scenario: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element

  @route=/a
  Scenario: /a mounts again
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "a second scenario for one route is a duplicate" "duplicate @route=/a" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 5. Assertions with no negative half are not an observable outcome.
d="$base/observable"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/a
  Scenario: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
FEAT
expect_fail "a scenario without a negative assertion is not observable" "no observable outcome" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 6. The navigation path must have the route's shape.
d="$base/shape"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/plan"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/plan
  Scenario: /plan mounts its destination
    Given I open "{{WALK_ORIGIN}}/board/x"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "the navigation path must match the route pattern" "does not match" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 7. A missing record ref fails closed with the fetch command.
expect_fail "a missing record ref names the fetch" "git fetch origin" \
  $C --routes --record refs/heads/nope:docs/evidence/walk-coverage.json --features apps/walk/features

# 8. The executor's refused constructs are refused here, with a line.
d="$base/background"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  Background:
    Given I open "{{WALK_ORIGIN}}/a"

  @route=/a
  Scenario: /a mounts its destination
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "Background is refused" "Background is refused" \
  $C --routes --record "$d/record.json" --features "$d/features"

d="$base/outline"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  @route=/a
  Scenario Outline: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/<path>"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element

    Examples:
      | path |
      | a    |
FEAT
expect_fail "Scenario Outline is refused" "Scenario Outline is refused" \
  $C --routes --record "$d/record.json" --features "$d/features"

# 9. A scenario with no route tag is named.
d="$base/notag"
mkdir -p "$d/features"
cat > "$d/record.json" <<'JSON'
{"routes": [{"pattern": "/a"}]}
JSON
cat > "$d/features/one.feature" <<'FEAT'
Feature: one route
  Scenario: /a mounts its destination
    Given I open "{{WALK_ORIGIN}}/a"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
expect_fail "a scenario without @route is named" "carries no @route" \
  $C --routes --record "$d/record.json" --features "$d/features"

if [ "$fail" -ne 0 ]; then
  echo "walk_grounding: failures above"
  exit 1
fi
echo "walk_grounding: all cases passed"
