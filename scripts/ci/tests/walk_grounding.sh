#!/usr/bin/env bash
# Fixture matrix for scripts/ci/walk-grounding-check.py, plus the real corpus contract.
# No server, database, network or clock: the census is the population and the feature directory
# is the claim.
#
# The issue scenarios bind here (the acceptance commands are the checker runs themselves):
#   @verify=walk-grounding.1 — every route maps to a grounded scenario, and no route is left without a key
#   @verify=P1.2.1 — every served action reaches a scenario step or an approved exclusion
#   @verify=P1.2.2 — an app-only action with no approved exclusion is named and fails the check
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

C="python3 -I scripts/ci/walk-grounding-check.py"
ROOT="$(git rev-parse --show-toplevel)"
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

# 1. The committed corpus grounds the whole census. This is the real-population case. The expected
#    figure is the record's own route population, so a PR that grounds new record routes does not
#    turn this red; an unmapped route (exit 1) or an unreadable record (exit 2) still fails.
routes=$(python3 -I -c 'import json, sys; print(len(json.load(open(sys.argv[1]))["routes"]))' \
  docs/evidence/walk-census.json)
expect_pass "the corpus grounds the census" "$routes routes grounded" \
  $C --routes --record docs/evidence/walk-census.json

# 1b. The committed action map grounds every served action. This is the real-population case.
# The expected count is derived from the census record the checker reads, never a literal, so a new
# action moves the census rather than this assertion (mirrors the census job's --routes check).
census_actions=$(python3 -I -c 'import json,sys; print(len(json.load(open(sys.argv[1]))["actions"]))' docs/evidence/walk-census.json)
expect_pass "the action map grounds the served spec" "$census_actions actions grounded" \
  $C --actions --served served-spec.lock.json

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

# ---------------------------------------------------------------------------------------------------
# The --actions matrix (conveyor#1922 P1.2). A fixture directory carries a served spec, a census,
# an action map, an exclusions file and one feature; the map's scenario key is relative to the
# fixture, so each case runs the checker from inside it.
run_actions() { # dir, extra args...
  local dir="$1"
  shift
  ( cd "$dir" && python3 -I "$ROOT/scripts/ci/walk-grounding-check.py" --actions \
      --served served.json --census census.json --map map.json \
      --exemptions exemptions.json --features features "$@" )
}

action_fixture() { # dir
  local dir="$1"
  mkdir -p "$dir/features"
  cat > "$dir/features/one.feature" <<'FEAT'
Feature: one destination
  Scenario: the entrance opens
    Given I open "{{WALK_ORIGIN}}/"
    Then I expect the page to have a "h1" element
    And I expect no ".problem" element
FEAT
  cat > "$dir/served.json" <<'JSON'
{"version": 1, "operations": {
  "GET /api/actions": "sha",
  "POST /api/actions/a.one/invocations": "sha",
  "POST /api/actions/a.two/invocations": "sha"
}}
JSON
  cat > "$dir/census.json" <<'JSON'
{"actions": [{"name": "a.one"}, {"name": "a.two"}]}
JSON
  cat > "$dir/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one", "a.two"]}]}
JSON
  cat > "$dir/exemptions.json" <<'JSON'
{"exemptions": []}
JSON
}

# 10. The map grounds the whole served population.
d="$base/actions-pass"
action_fixture "$d"
expect_pass "the action map grounds every served action" "2 actions grounded" \
  run_actions "$d"

# 11. An app-only action with no approved exclusion is named and fails.
d="$base/actions-app-only"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one"]}]}
JSON
expect_fail "an app-only action with no exclusion is named" "app-only action a.two" \
  run_actions "$d"

# 12. A signed, unexpired exclusion grounds the action instead.
d="$base/actions-excluded"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one"]}]}
JSON
cat > "$d/exemptions.json" <<'JSON'
{"exemptions": [{"surface": "a.two", "disposition": "plan",
                 "reason": "the destination lands in a later unit",
                 "signer": "walk client owner", "expires": "2999-12-31"}]}
JSON
expect_pass "an approved exclusion grounds the action" "1 by approved exclusion" \
  run_actions "$d"

# 13. An expired exclusion is not approved; the action is app-only.
d="$base/actions-expired"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one"]}]}
JSON
cat > "$d/exemptions.json" <<'JSON'
{"exemptions": [{"surface": "a.two", "disposition": "plan",
                 "reason": "the destination lands in a later unit",
                 "signer": "walk client owner", "expires": "2000-01-01"}]}
JSON
expect_fail "an expired exclusion is not approved" "expired on 2000-01-01" \
  run_actions "$d"

# 14. An unsigned exclusion is not approved; a session never signs.
d="$base/actions-unsigned"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one"]}]}
JSON
cat > "$d/exemptions.json" <<'JSON'
{"exemptions": [{"surface": "a.two", "disposition": "plan",
                 "reason": "the destination lands in a later unit",
                 "signer": "", "expires": "2999-12-31"}]}
JSON
expect_fail "an unsigned exclusion is not approved" "no signer" \
  run_actions "$d"

# 15. A grant to a scenario the corpus does not carry is named.
d="$base/actions-noscenario"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/nope.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one", "a.two"]}]}
JSON
expect_fail "a grant to a missing scenario is named" "is not in the corpus" \
  run_actions "$d"

# 16. A grant whose step is not in the scenario is named: the pointer must be a committed step.
d="$base/actions-nostep"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I click \"#nope\"",
             "actions": ["a.one", "a.two"]}]}
JSON
expect_fail "a grant step that is not committed is named" "carries no step" \
  run_actions "$d"

# 17. A grant naming an action the served spec does not carry is an orphan.
d="$base/actions-orphan-grant"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [{"scenario": "features/one.feature::the entrance opens",
             "step": "I open \"{{WALK_ORIGIN}}/\"",
             "actions": ["a.one", "a.two", "a.three"]}]}
JSON
expect_fail "a grant outside the served spec is an orphan" "orphan grant a.three" \
  run_actions "$d"

# 18. Two grants for one action are a duplicate.
d="$base/actions-duplicate"
action_fixture "$d"
cat > "$d/map.json" <<'JSON'
{"grants": [
  {"scenario": "features/one.feature::the entrance opens",
   "step": "I open \"{{WALK_ORIGIN}}/\"", "actions": ["a.one", "a.two"]},
  {"scenario": "features/one.feature::the entrance opens",
   "step": "I expect the page to have a \"h1\" element", "actions": ["a.one"]}
]}
JSON
expect_fail "a duplicate grant is named" "duplicate grant for a.one" \
  run_actions "$d"

# 19. A served spec with no operations fails closed as unreadable (exit 2).
d="$base/actions-noops"
action_fixture "$d"
cat > "$d/served.json" <<'JSON'
{"version": 1}
JSON
expect_fail "a served spec with no operations fails closed" "has no operations" \
  run_actions "$d"

# 20. A served spec with no action invocations fails closed (exit 2).
d="$base/actions-noinvocations"
action_fixture "$d"
cat > "$d/served.json" <<'JSON'
{"version": 1, "operations": {"GET /api/actions": "sha"}}
JSON
expect_fail "a served spec with no invocations fails closed" "carries no action invocations" \
  run_actions "$d"

# 21. The served spec and the census are the two populations; a divergence is a finding.
d="$base/actions-census"
action_fixture "$d"
cat > "$d/census.json" <<'JSON'
{"actions": [{"name": "a.one"}]}
JSON
expect_fail "a served action outside the census is named" "is not in the census" \
  run_actions "$d"

if [ "$fail" -ne 0 ]; then
  echo "walk_grounding: failures above"
  exit 1
fi
echo "walk_grounding: all cases passed"
