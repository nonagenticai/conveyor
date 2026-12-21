#!/usr/bin/env bash
# T18 (#3141) — the L1–L4 delivery view: the Gantt, the work-package route, the work package's
# architecture artefacts and the server-derived work.progress.
#
# @verify=VIEWP1.1 — the L1 portfolio Gantt draws one actuals bar per programme/standalone
#   initiative from observed activity, and an undated row says "no dated activity".
# @verify=VIEWP1.2 — the L3 project Gantt draws one actuals bar per root work package, a dashed
#   planned track only when the project records both plan dates, and an undated project says so.
# @verify=VIEWP1.3 — the updated portfolio spec asserts the rendered Gantt region and the
#   "no dated activity" row copy and contains no assertion that a Gantt count is 0.
# @verify=VIEWP2.1 — /projects/:project_id/wp/:card_id renders the L4 board from the tenant's own
#   reads and refuses a card id not on the named project's boards.
# @verify=VIEWP2.2 — the delivery view's L4 row links to the work-package route; a missing or
#   non-work-package card shows an honest state, never a fixture.
# @verify=VIEWP2.3 — the new route is grounded in the route census, the walk corpus and the
#   coverage checks.
# @verify=VIEWP3.1 — the work-package panel reads architecture.artifacts_* and renders the type
#   card, the entry-drawn diagram and its caption, the unrecorded notation/document lines and
#   the non-diagram-key honest line.
# @verify=VIEWP3.2 — the Artefact repository counts the standard's diagram types including the
#   untyped count, names the three notations and shows the honest empty state.
# @verify=VIEWP4.1 — the app displays the server-derived work.progress counts at portfolio,
#   programme, tranche, project and card levels with no client-authored percentage.
# @verify=VIEWP4.2 — empty, done_unproven, inconsistent and execution-only counts are named
#   honestly and never counted as completion.
# @verify=VIEWP4.3 — the portfolio spec asserts the displayed work.progress counts and the
#   "no work packages" empty copy, with no assertion that a Gantt count is 0.
#
# The behavioural half of each UI scenario is the Playwright test at the head
# (apps/web/e2e/portfolio.spec.ts, @verify=VIEWP*). This harness checks the source seams and the
# committed receipt written by the real full-suite Playwright run:
#   bash scripts/ci/tests/t18_delivery_view.sh --record <playwright-report.json> [<out>]
# writes docs/evidence/t18/delivery-view.json from the run's JSON report, recording the full
# suite's passed/failed counts and portfolio.spec.ts's failure count (0) honestly; a scenario
# passes when its own portfolio.spec.ts test passed. No browser, database, network or cargo runs
# here; VIEWP2.3 runs the offline coverage and walk-grounding checks.
#
# Usage: bash scripts/ci/tests/t18_delivery_view.sh [VIEWP1.1|…|VIEWP4.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

have() { # file literal
  if ! grep -Fq -- "$2" "$1"; then
    bad "missing $2 in $1"
    return 1
  fi
  return 0
}

have_re() { # file regex
  if ! grep -Eq -- "$2" "$1"; then
    bad "missing pattern $2 in $1"
    return 1
  fi
  return 0
}

absent() { # file literal
  if grep -Fq -- "$2" "$1"; then
    bad "unexpected $2 in $1"
    return 1
  fi
  return 0
}

RECEIPT=docs/evidence/t18/delivery-view.json

# --record <playwright-json-report> [out]: write the committed receipt from a real run.
if [ "${1:-}" = "--record" ]; then
  report="${2:-}"
  if [ -z "$report" ]; then
    echo "t18_delivery_view: --record needs a Playwright JSON report path" >&2
    exit 2
  fi
  out="${3:-$RECEIPT}"
  python3 -I - "$report" "$out" <<'PY'
import datetime
import json
import pathlib
import re
import subprocess
import sys

report_path, out_path = sys.argv[1], sys.argv[2]
data = json.loads(pathlib.Path(report_path).read_text())
tests: dict[str, dict[str, str]] = {}
portfolio_failed = 0


def walk(suite: dict, file: str | None = None) -> None:
    global portfolio_failed
    file = suite.get("file") or file
    for spec in suite.get("specs", []) or []:
        title = spec.get("title", "")
        if file == "portfolio.spec.ts" and not spec.get("ok"):
            portfolio_failed += 1
        match = re.search(r"@verify=(VIEWP\d\.\d)", title)
        if not match:
            continue
        tests[match.group(1)] = {
            "title": title,
            "file": file or "",
            "status": "passed" if spec.get("ok") else "failed",
        }
    for child in suite.get("suites", []) or []:
        walk(child, file)


for suite in data.get("suites", []) or []:
    walk(suite)
stats = data.get("stats", {}) or {}
head = subprocess.run(
    ["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False
).stdout.strip()
receipt = {
    "schema": 1,
    "head": head,
    "recorded_at": datetime.datetime.now(datetime.timezone.utc).strftime(
        "%Y-%m-%dT%H:%M:%SZ"
    ),
    "command": "cd apps/web && npx playwright test --reporter=list,json",
    "report": pathlib.Path(report_path).name,
    "suite": {
        "passed": int(stats.get("expected", 0)),
        "failed": int(stats.get("unexpected", 0)),
        "skipped": int(stats.get("skipped", 0)),
        "flaky": int(stats.get("flaky", 0)),
        "portfolio_failed": portfolio_failed,
    },
    "tests": dict(sorted(tests.items())),
}
pathlib.Path(out_path).parent.mkdir(parents=True, exist_ok=True)
pathlib.Path(out_path).write_text(json.dumps(receipt, indent=2) + "\n")
print(f"t18 receipt: {len(tests)} VIEW tests recorded; suite {receipt['suite']}")
PY
  exit $?
fi

receipt_passed() { # scenario id
  python3 -I - "$RECEIPT" "$1" <<'PY'
import json
import pathlib
import sys

path, sid = sys.argv[1], sys.argv[2]
if not pathlib.Path(path).is_file():
    print(f"missing receipt {path}", file=sys.stderr)
    sys.exit(1)
data = json.loads(pathlib.Path(path).read_text())
suite = data.get("suite") or {}
if int(suite.get("portfolio_failed", 1)) != 0 or int(suite.get("passed", 0)) < 1:
    print(f"portfolio.spec.ts or the recorded suite is not green: {suite}", file=sys.stderr)
    sys.exit(1)
row = (data.get("tests") or {}).get(sid)
if not row or row.get("status") != "passed" or row.get("file") != "portfolio.spec.ts":
    print(f"no passed portfolio.spec.ts test for {sid}: {row}", file=sys.stderr)
    sys.exit(1)
PY
}

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

case "$only" in
  "" | VIEWP1.1 | VIEWP1.2 | VIEWP1.3 | VIEWP2.1 | VIEWP2.2 | VIEWP2.3 | \
    VIEWP3.1 | VIEWP3.2 | VIEWP4.1 | VIEWP4.2 | VIEWP4.3) ;;
  *) echo "t18_delivery_view: unknown scenario: $only" >&2; exit 2 ;;
esac

V2=apps/web/src/screens/v2.rs
WP=apps/web/src/screens/work_package.rs
SPEC=apps/web/e2e/portfolio.spec.ts

if runs VIEWP1.1; then
  before=$fail
  have "$V2" 'data-testid="l1-gantt"' || true
  have "$V2" 'data-gantt="l1"' || true
  have "$V2" 'data-testid="gantt-actual"' || true
  have "$V2" 'data-testid="gantt-nodate"' || true
  have "$V2" '"no dated activity"' || true
  have "$V2" 'fn gantt_domain' || true
  have "$V2" 'project_activity' || true
  have "$SPEC" '@verify=VIEWP1.1' || true
  have "$SPEC" 'the L1 portfolio Gantt draws actuals bars and names undated rows' || true
  if ! receipt_passed VIEWP1.1; then bad "VIEWP1.1 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP1.1 the L1 portfolio Gantt seam and passing Playwright receipt are present"
  fi
fi

if runs VIEWP1.2; then
  before=$fail
  have "$V2" 'data-testid="l3-gantt"' || true
  have "$V2" 'data-testid="gantt-plan"' || true
  have "$V2" 'data-testid="l3-gantt-empty"' || true
  have "$V2" 'fn plan_window' || true
  have "$V2" '"plan_start"' || true
  have "$V2" '"plan_end"' || true
  have "$SPEC" '@verify=VIEWP1.2' || true
  have "$SPEC" 'the L3 project Gantt draws root work packages and planned tracks only with both dates' || true
  if ! receipt_passed VIEWP1.2; then bad "VIEWP1.2 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP1.2 the L3 project Gantt seam (actuals, dashed planned track, undated row) and receipt are present"
  fi
fi

if runs VIEWP1.3; then
  before=$fail
  absent "$SPEC" '[data-testid*="gantt"]' || true
  have "$SPEC" 'getByTestId("l1-gantt")' || true
  have "$SPEC" 'gantt-nodate' || true
  have "$SPEC" '"no dated activity"' || true
  have "$SPEC" '@verify=VIEWP1.3' || true
  if ! receipt_passed VIEWP1.3; then bad "VIEWP1.3 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP1.3 the portfolio spec asserts the rendered Gantt and no dated activity, with no Gantt count of 0"
  fi
fi

if runs VIEWP2.1; then
  before=$fail
  have apps/web/src/app.rs '<Route path=path!("/projects/:project_id/wp/:card_id") view=WorkPackageBoardScreen/>' || true
  have "$V2" 'fn load_work_package_board' || true
  have "$V2" 'BoardState::Refused' || true
  have "$V2" 'data-testid="wp-refused"' || true
  have "$V2" 'data-testid="wp-children"' || true
  have "$V2" 'data-testid="wp-execution"' || true
  have "$V2" '<WorkPackagePanel' || true
  have "$SPEC" '@verify=VIEWP2.1' || true
  if ! receipt_passed VIEWP2.1; then bad "VIEWP2.1 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP2.1 the work-package route renders the L4 board from tenant reads and refuses off-project cards"
  fi
fi

if runs VIEWP2.2; then
  before=$fail
  have "$V2" '"/projects/{}/wp/{}"' || true
  have "$V2" '"Open work package"' || true
  have "$V2" 'data-testid="wp-not-work-package"' || true
  have "$V2" 'data-testid="wp-missing"' || true
  have "$SPEC" '@verify=VIEWP2.2' || true
  have "$SPEC" 'wp-not-work-package' || true
  have "$SPEC" 'wp-refused' || true
  if ! receipt_passed VIEWP2.2; then bad "VIEWP2.2 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP2.2 the L4 row links to the work-package route and missing/non-work-package states are honest"
  fi
fi

if runs VIEWP2.3; then
  before=$fail
  have scripts/build-walk-coverage.py '"/projects/:project_id/wp/:card_id"' || true
  have apps/walk/features/portfolio.feature '@route=/projects/:project_id/wp/:card_id' || true
  have apps/walk/src/router/routes/portfolio-organisation.js 'walk: "/projects/:project_id/wp/:card_id"' || true
  have docs/evidence/walk-census.json '"pattern": "/projects/:project_id/wp/:card_id"' || true
  if ! python3 scripts/build-walk-coverage.py --check --game >/dev/null 2>&1; then
    bad "build-walk-coverage.py --check --game failed"
  fi
  if ! python3 -I scripts/ci/walk-grounding-check.py --routes \
      --record docs/evidence/walk-census.json >/dev/null 2>&1; then
    bad "walk-grounding-check.py --routes failed"
  fi
  if ! python3 scripts/build-web-coverage.py --check >/dev/null 2>&1; then
    bad "build-web-coverage.py --check failed"
  fi
  if ! python3 scripts/build-v2-coverage.py --check >/dev/null 2>&1; then
    bad "build-v2-coverage.py --check failed"
  fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP2.3 the work-package route is grounded in the route census, walk corpus and coverage checks"
  fi
fi

if runs VIEWP3.1; then
  before=$fail
  have "$WP" 'architecture.profile_get' || true
  have "$WP" 'architecture.artifacts_list' || true
  have "$WP" 'architecture.artifacts_entries' || true
  have "$WP" 'data-testid="diagram-package-card"' || true
  have "$WP" 'data-testid="diagram-artefact"' || true
  have "$WP" 'data-testid="diagram-caption"' || true
  have "$WP" 'notation not recorded' || true
  have "$WP" 'no document linked' || true
  have "$WP" 'not a standard diagram type' || true
  have "$SPEC" '@verify=VIEWP3.1' || true
  if ! receipt_passed VIEWP3.1; then bad "VIEWP3.1 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP3.1 the work-package panel renders architecture artefacts by type from architecture.artifacts_*"
  fi
fi

if runs VIEWP3.2; then
  before=$fail
  have "$WP" 'data-testid="wp-artefact-repository"' || true
  have "$WP" 'data-testid="diagram-type-untyped"' || true
  have "$WP" 'ArchiMate 3.2' || true
  have "$WP" 'UML 2.5.1' || true
  have "$WP" 'BPMN 2.0' || true
  have "$WP" 'No diagram artefact exists' || true
  have "$SPEC" '@verify=VIEWP3.2' || true
  if ! receipt_passed VIEWP3.2; then bad "VIEWP3.2 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP3.2 the Artefact repository counts diagram types including untyped, the three notations and the empty state"
  fi
fi

if runs VIEWP4.1; then
  before=$fail
  have crates/store/src/progress.rs 'pub async fn work_progress_tenant_tx' || true
  have crates/store/src/progress.rs 'pub async fn project_activity_tx' || true
  have crates/actions/src/spine/mod.rs 'pub progress: Value' || true
  have crates/actions/src/spine/mod.rs 'pub project_activity: Value' || true
  have crates/actions/src/spine/mod.rs 'work_progress_tenant_tx' || true
  have "$V2" 'fn WorkProgressLine' || true
  have "$V2" '"progress-portfolio"' || true
  have "$V2" '"progress-programme-' || true
  have "$V2" '"progress-tranche-' || true
  have "$V2" '"progress-project-' || true
  have "$V2" '"progress-card-' || true
  have apps/web/src/screens/v2_data.rs 'pub fn progress_text' || true
  have "$SPEC" '@verify=VIEWP4.1' || true
  if ! receipt_passed VIEWP4.1; then bad "VIEWP4.1 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP4.1 the server-derived work.progress is displayed at every level with no client percentage"
  fi
fi

if runs VIEWP4.2; then
  before=$fail
  have apps/web/src/screens/v2_data.rs 'no work packages' || true
  have apps/web/src/screens/v2_data.rs 'done_unproven' || true
  have apps/web/src/screens/v2_data.rs 'inconsistent' || true
  have crates/store/src/progress.rs 'unproven' || true
  have "$SPEC" '@verify=VIEWP4.2' || true
  have "$SPEC" 'done_unproven' || true
  have "$SPEC" 'no work packages' || true
  if ! receipt_passed VIEWP4.2; then bad "VIEWP4.2 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP4.2 empty, done_unproven, inconsistent and execution-only counts are named honestly"
  fi
fi

if runs VIEWP4.3; then
  before=$fail
  absent "$SPEC" '[data-testid*="gantt"]' || true
  have "$SPEC" 'assertProgress' || true
  have "$SPEC" 'no work packages' || true
  have "$SPEC" '@verify=VIEWP4.3' || true
  if ! receipt_passed VIEWP4.3; then bad "VIEWP4.3 has no passing Playwright receipt"; fi
  if [ "$fail" -eq "$before" ]; then
    ok "VIEWP4.3 the portfolio spec asserts the displayed work.progress counts and the empty copy, no Gantt count of 0"
  fi
fi

exit "$fail"
