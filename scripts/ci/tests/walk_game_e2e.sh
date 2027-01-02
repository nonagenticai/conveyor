#!/usr/bin/env bash
# #1482's acceptance: the game e2e suite runs in a workflow and its report is recorded.
#
#   bash scripts/ci/tests/walk_game_e2e.sh        # every case
#   bash scripts/ci/tests/walk_game_e2e.sh GE.1   # the suite is executed and its report uploaded
#   bash scripts/ci/tests/walk_game_e2e.sh GE.2   # a failing spec fails the job by name
#   bash scripts/ci/tests/walk_game_e2e.sh E2E.1  # the software-render measurement is wired
#   bash scripts/ci/tests/walk_game_e2e.sh E2E.2  # the test-only profile is wired
#   bash scripts/ci/tests/walk_game_e2e.sh E2E.3  # the dispatch composes the measured profiles
#
# Offline: the workflow file and the suite's config are the subject — no browser, no server, no
# network. GE.1's live half (the suite actually executing) and GE.2's live half (a failing spec
# turning the job red and naming the spec) are proved by the bevy workflow run recorded on the
# issue; this harness is the contract that run must keep passing. E2E.1–E2E.3's live halves are
# the measurement and acceptance dispatch run ids recorded on #1581.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/bevy.yml
CFG=crates/walk-game/e2e/playwright.config.ts
PERF=crates/walk-game/e2e/perf.mjs
SERVER=crates/walk-game/e2e/server.mjs
LOOK=crates/walk-game/e2e/look.spec.ts
BOOT=web/boot.js

case "${1:-all}" in
  all|GE.1|GE.2|E2E.1|E2E.2|E2E.3) ;;
  *) echo "usage: $0 [GE.1|GE.2|E2E.1|E2E.2|E2E.3]" >&2; exit 2 ;;
esac
CASE="${1:-all}"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The body of a job at the workflow's job indent: from `  <name>:` to the next `  <job>:` line.
job_block() {
  awk -v want="  $1:" '
    $0 == want { inside = 1; next }
    inside && /^  [A-Za-z0-9_-]+:$/ { inside = 0 }
    inside { print }
  ' "$WF"
}

# The body of one step inside a job block: from `      - name: <name>` to the next `      - `.
step_block() {
  awk -v want="      - name: $1" '
    $0 == want { inside = 1; print; next }
    inside && /^      - / { inside = 0 }
    inside { print }
  '
}

has() { # description, block, fixed string
  # A here-string, not `printf | grep -q`: under `set -o pipefail`, grep -q exits on the first
  # match and printf dies of SIGPIPE (141), which the large workflow file can hit and turn a
  # matching line into a false failure (measured in bevy run 51714923821).
  if grep -qF -- "$3" <<< "$2"; then ok "$1"; else bad "$1 (missing: $3)"; fi
}
has_not() { # description, block, extended regex
  if grep -Eq -- "$3" <<< "$2"; then bad "$1 (found: $3)"; else ok "$1"; fi
}

job="$(job_block e2e)"
if [ -z "$job" ]; then
  bad "the bevy workflow has an e2e job"
fi

if [ "$CASE" = "all" ] || [ "$CASE" = "GE.1" ]; then
  # A walk-game change must reach the suite: every push to main is judged, and the crate is a source
  # of the suite (scripts/ci/suite_scope.py, #4848).
  if grep -qF 'scripts/ci/suite_scope.py --suite bevy' "$WF" && python3 -I -c '
import sys
sys.path.insert(0, "scripts/ci")
import suite_scope
sys.exit(not suite_scope.is_source(suite_scope.SUITES["bevy"], "crates/walk-game/src/main.rs"))'; then
    ok "a walk-game change on main runs the workflow (crates/walk-game/)"
  else
    bad "the workflow does not run for a change of crates/walk-game/"
  fi
  has_not "the e2e job runs unconditionally (no job-level if:)" "$job" '^    if:'
  has "the e2e job consumes the wasm artefact (needs: wasm)" "$job" "needs: wasm"
  has "the suite serves the wasm job's artefact (walk-game-wasm)" "$job" "name: walk-game-wasm"
  has "the artefact extracts into web/pkg" "$job" "path: web/pkg"
  # The suite is not a fixture suite: board, destinations and platform drive the real server.
  has "the real server is built" "$job" "cargo build --locked -p conveyor-server"
  has "the dev tenants are seeded" "$job" "migrate --dev-seed"
  has "the server is started" "$job" "conveyor serve"
  has "the suite's dependencies are installed (npm ci)" "$job" "npm ci"
  has "the suite runs (npm run e2e)" "$job" "npm run e2e"
  has "the suite targets the chromium channel" "$job" "PLAYWRIGHT_CHANNEL=chromium"
  has "the suite proxies to the started server" "$job" "WALK_API=http://127.0.0.1:8930"
  # The measured profile split (#1482): a push is the render/boot smoke; a dispatch is the full
  # suite. The runner has no GPU, and the interaction specs need 2.5-4 h plus three timeouts.
  has "a dispatch picks the profile and a push runs the smoke set" "$job" \
    "inputs.e2e_profile || 'smoke'"
  if grep -qF -- '(look|building|profile)\.spec\.ts' "$CFG"; then
    ok "the smoke profile is the render specs (look, building, profile)"
  else
    bad "the config has no smoke profile testMatch"
  fi
  has "the report is uploaded" "$job" "name: walk-game-e2e-report"
  has "the report is collected even when the suite fails" "$job" "if: always()"
  # The config is what writes the uploaded report; a CLI --reporter would replace it.
  if grep -qF -- '["json"' "$CFG" && grep -qF -- 'test-results/report.json' "$CFG"; then
    ok "the config writes the JSON report the job uploads"
  else
    bad "the config does not write test-results/report.json"
  fi
  # The harness itself runs in the workflow, or a regression in this wiring would be silent.
  native="$(job_block native)"
  has "the harness runs in the native job" "$native" "bash scripts/ci/tests/walk_game_e2e.sh"
fi

if [ "$CASE" = "all" ] || [ "$CASE" = "GE.2" ]; then
  suite="$(printf '%s\n' "$job" | step_block "the game e2e suite")"
  if [ -z "$suite" ]; then
    bad "the e2e job has a step named 'the game e2e suite'"
  fi
  # Nothing may swallow the suite's exit status: a failing spec must fail the step and the job.
  has_not "no continue-on-error in the e2e job" "$job" 'continue-on-error'
  has_not "the suite step does not swallow failures (|| true / || :)" "$suite" '\|\|[[:space:]]*(true|:)'
  has_not "the suite step does not disable errexit" "$suite" 'set \+e'
  has "the suite step propagates non-zero exits (set -euo pipefail)" "$suite" "set -euo pipefail"
  # The suite command is the step's last command, so its status IS the step's status.
  last="$(printf '%s\n' "$suite" | sed '/^[[:space:]]*$/d' | tail -1 | sed 's/^[[:space:]]*//')"
  if [ "$last" = "npm run e2e" ]; then
    ok "the suite command is the step's last command"
  else
    bad "the suite step's last command is not 'npm run e2e' (got: $last)"
  fi
  # The suite is the whole directory: no exclusion may shrink it below the eleven specs.
  has_not "the config does not exclude specs (testIgnore)" "$(cat "$CFG")" 'testIgnore'
  missing=""
  for spec in board building destinations look platform storyboard studio ui verify world tenant; do
    grep -qF -- "$spec" "$CFG" || missing="$missing $spec"
  done
  if [ -z "$missing" ]; then
    ok "the config's projects cover all eleven specs"
  else
    bad "the config's projects are missing:$missing"
  fi
fi

if [ "$CASE" = "all" ] || [ "$CASE" = "E2E.1" ]; then
  # #1581 P1: the measurement is a dispatch step that runs the harness against this runner.
  has "the workflow declares the e2e_measure input" "$(cat "$WF")" "e2e_measure"
  measure="$(printf '%s\n' "$job" | step_block "the software-render measurement")"
  if [ -z "$measure" ]; then
    bad "the e2e job has a step named 'the software-render measurement'"
  else
    ok "the e2e job has the measurement step"
  fi
  has "the measurement runs only on a dispatch request" "$measure" "inputs.e2e_measure"
  has "the measurement serves the page itself" "$measure" "node server.mjs"
  has "the measurement runs the harness" "$measure" "node perf.mjs"
  if [ -f "$PERF" ]; then
    ok "the measurement harness exists (crates/walk-game/e2e/perf.mjs)"
  else
    bad "crates/walk-game/e2e/perf.mjs is missing"
  fi
  has "the harness measures the profile arms" "$(cat "$PERF")" 'x-walk-profile'
  has "the harness reads app frames, not only rAF" "$(cat "$PERF")" 'state().frame'
  has "the harness records the CDP protocol cost" "$(cat "$PERF")" 'page.evaluate'
  has "the report upload covers the measurement artefact" "$job" "path: crates/walk-game/e2e/test-results/"
fi

if [ "$CASE" = "all" ] || [ "$CASE" = "E2E.2" ]; then
  # #1581 P2: the profile is per project, injected by the page server, never proxied upstream.
  has "the config defines an interaction project" "$(cat "$CFG")" 'name: "interaction"'
  has "the interaction project sends the profile header" "$(cat "$CFG")" 'x-walk-profile'
  has "the config defines a render project" "$(cat "$CFG")" 'name: "render"'
  has "the page server reads the profile header" "$(cat "$SERVER")" 'x-walk-profile'
  has "the page server injects the profile global" "$(cat "$SERVER")" '__walkGameProfile'
  has "the page server drops the header before proxying" "$(cat "$SERVER")" 'delete headers["x-walk-profile"]'
  has "the bridge passes the profile to the app" "$(cat "$BOOT")" 'run(window.__walkGameProfile'
  has "the app echoes the booted profile" "$(cat "$BOOT")" 'profile: () => JSON.parse(profile_json())'
  has_not "the look spec never asks for the low profile" "$(cat "$LOOK")" 'x-walk-profile'
  # The intent is that the interaction project collects the whole suite and never the look specs;
  # the action-name list inside the regex is free to grow, the `look` exclusion is not.
  interaction="$(grep -F 'const INTERACTION = /' "$CFG" || true)"
  if printf '%s' "$interaction" | grep -qF '\.spec\.ts/' && ! printf '%s' "$interaction" | grep -q 'look'; then
    ok "the interaction project excludes the look specs"
  else
    bad "the interaction project's testMatch changed; re-verify it excludes the look specs"
  fi
fi

if [ "$CASE" = "all" ] || [ "$CASE" = "E2E.3" ]; then
  # #1581 P3: a dispatch runs both projects under the measured profile and records the report.
  has "the dispatch offers the full profile by default" "$(cat "$WF")" "options: [full, smoke]"
  has "a push keeps the smoke set and a dispatch picks the profile" "$job" \
    "inputs.e2e_profile || 'smoke'"
  has "the dispatch job is bounded for the full suite" "$job" "240"
  if grep -qF -- 'projects: SMOKE' "$CFG"; then
    ok "the full profile composes the interaction and render projects"
  else
    bad "the config does not compose projects under the full profile"
  fi
  has_not "the suite step masks no failure (|| true / || :)" \
    "$(printf '%s\n' "$job" | step_block "the game e2e suite")" '\|\|[[:space:]]*(true|:)'
  # The long dispatch must keep its entitlement fresh: the licence row ages out after 3600 s
  # (crates/auth/src/licence.rs), which reddened verify P7.1 in run 47428364105.
  keeper="$(printf '%s\n' "$job" | step_block "keep the dev entitlement fresh")"
  if [ -z "$keeper" ]; then
    bad "the e2e job has the licence-keeper step"
  else
    ok "the e2e job keeps the dev entitlement fresh"
  fi
  has "the keeper refreshes the app licence row" "$keeper" "UPDATE app_licence SET checked_at = now()"
  has "the keeper repeats while the suite runs" "$keeper" "while sleep"
  # The frame-bound set (look movement, the demo scenarios, the keyboard traversal) is named
  # with its budgets, stays runnable by project, and the CI device scale must not re-enter the
  # doubled coordinate space the traces measured.
  has "the config names the frame-bound set" "$(cat "$CFG")" "const FRAME_BOUND"
  has "the projects do not collect the frame-bound set" "$(cat "$CFG")" "grepInvert: FRAME_BOUND"
  has "the frame-bound project is off unless selected" "$(cat "$CFG")" "default: false"
  has "the frame-bound evidence is recorded" "$(cat "$CFG")" "47495091196"
  has "the frame-bound set names the demo scenarios" "$(cat "$CFG")" \
    "the published game walks down the stairwell"
  has "the frame-bound set names the keyboard traversal" "$(cat "$CFG")" \
    "every floor and room is reachable by keyboard"
  has_not "the suite does not sub-scale the CI device" "$(cat "$CFG")" 'process\.env\.CI \? 0\.5'
  # The suite costs ~6 h together (run 47495091196 ran 21 of 40 tests in 236 min), so a dispatch
  # selects one project at a time through an env constant — never a CLI flag on the pinned
  # suite command, and never a raised job bound.
  has "the dispatch selects one project at a time" "$(cat "$WF")" "e2e_project"
  has "the project reaches the suite as an env constant" "$job" 'E2E_PROJECT: ${{ inputs.e2e_project }}'
  has "the config reads the project selector" "$(cat "$CFG")" "process.env.E2E_PROJECT"
fi

exit "$fail"
