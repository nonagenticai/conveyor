#!/usr/bin/env bash
# conveyor#4779 — the issue list screens: the walk and web console read the honest not-loaded,
# missing-repository and numeric-row states.
#
# Scenario ISSCOLD.9  — the walk shows a heading and a neutral notice for issue-registry-not-loaded,
#                       never an error panel or a "no issues" message; any other failure is still an error.
# Scenario ISSCOLD.10 — the web console (Issues screen and Contribute tab) says the list is not
#                       loaded yet and shows no zero-count group; a missing repository is named instead.
# Scenario ISSCOLD.12 — the walk shows the issue number as `#7` when the API sends a number.
# Scenario ISSCOLD.13 — the Contribute tab lists open issues when the API sends `open`/`closed`.
#
# The walk screen tests run with `node --test` against apps/walk/src/destinations/issues.test.js.
# The web screens are Rust/wasm; this offline, non-compiling harness checks the source seams and
# the Playwright spec bindings (web.yml runs the browser specs), with negative fixtures so every
# check is shown to bite. No network, no clock, no database, no cargo compile.
#
# Usage: bash scripts/ci/tests/issue_list_screens.sh [ISSCOLD.9|ISSCOLD.10|ISSCOLD.12|ISSCOLD.13]
# Exit codes: 0 pass, 1 check failed, 2 usage.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 1

scenario="${1:-}"
case "$scenario" in
  ""|ISSCOLD.9|ISSCOLD.10|ISSCOLD.12|ISSCOLD.13) ;;
  *) echo "issue_list_screens: unknown scenario: $scenario" >&2; exit 2 ;;
esac

run_walk() {
  local id="$1" page="$2"
  local out
  if out=$(node --test --test-reporter=tap --test-name-pattern="^${id//./\\.} " "$page" 2>&1) \
    && grep -qE "^ok [0-9]+ - ${id//./\\.} " <<<"$out"; then
    echo "ok: $id"
    return 0
  fi
  echo "FAIL: $id"
  printf '%s\n' "$out"
  return 1
}

run_web() {
  local id="$1"
  if python3 -I - "$ROOT" "$id" <<'PY'
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
WANT = sys.argv[2]
TAG = "@" + "verify=" + WANT
FAILS = []


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        FAILS.append(f"{rel} is unreadable: {exc}")
        return ""


ISSUES_RS = "apps/web/src/screens/issues.rs"
PACK_RS = "apps/web/src/screens/pack.rs"
ISSUES_SPEC = "apps/web/e2e/issues.spec.ts"
PLAN_SPEC = "apps/web/e2e/plan.spec.ts"


def problems(files, which):
    errs = []
    issues = files.get(ISSUES_RS, "")
    pack = files.get(PACK_RS, "")
    issues_spec = files.get(ISSUES_SPEC, "")
    plan_spec = files.get(PLAN_SPEC, "")

    if which == "ISSCOLD.10":
        for needle in (
            "is_issue_registry_not_loaded",
            "issues-not-loaded",
            "The issue list is not loaded yet",
        ):
            if needle not in issues:
                errs.append(f"{ISSUES_RS}: lacks {needle!r}")
        for forbidden in ("committed-file fallback", "issues.json"):
            if forbidden in issues:
                errs.append(f"{ISSUES_RS}: still carries {forbidden!r}")
        for needle in (
            "IssueRegistryNotLoaded",
            "IssueRegistryUnconfigured",
            "issue-registry-not-loaded",
            "issue-registry-unconfigured",
            "contribute-not-loaded",
            "contribute-unconfigured",
            "The issue list is not loaded yet",
            "No usable repository is set up",
        ):
            if needle not in pack:
                errs.append(f"{PACK_RS}: lacks {needle!r}")
        if "committed-file fallback" in pack:
            errs.append(f"{PACK_RS}: still carries 'committed-file fallback'")
        if "Some((Err(error), _)) => pack_error(&error)" in pack:
            errs.append(f"{PACK_RS}: renders the issue-list error as the generic pack error")
        for needle in (
            TAG,
            "not-loaded issue list shows a neutral notice",
            "issues-not-loaded",
            'toHaveCount(0)',
            "No issue is reported by the live registry.",
        ):
            if needle not in issues_spec:
                errs.append(f"{ISSUES_SPEC}: lacks {needle!r}")
        for needle in (
            "contribute-not-loaded",
            "contribute-unconfigured",
            "No usable repository is set up",
            "Ready to claim \\(0\\)",
        ):
            if needle not in plan_spec:
                errs.append(f"{PLAN_SPEC}: lacks {needle!r}")
    elif which == "ISSCOLD.13":
        if 'eq_ignore_ascii_case("open")' not in pack:
            errs.append(f"{PACK_RS}: does not compare the issue state as the API sends it")
        if '== "OPEN"' in pack:
            errs.append(f"{PACK_RS}: still compares state with the uppercase OPEN")
        for needle in (
            TAG,
            "lists the open issues from the API's open and closed states",
            'state: "open"',
            'state: "closed"',
            "#71",
            "#73",
        ):
            if needle not in plan_spec:
                errs.append(f"{PLAN_SPEC}: lacks {needle!r}")
    else:
        errs.append(f"unknown scenario {which}")
    return errs


rels = [ISSUES_RS, PACK_RS, ISSUES_SPEC, PLAN_SPEC]
files = {rel: read(rel) for rel in rels}
errs = problems(files, WANT)
if errs:
    FAILS.extend(errs)
else:
    # Negative fixtures: removing each required seam (or adding each forbidden phrase) must be
    # refused, so a passing check cannot be vacuous.
    required = {
        "ISSCOLD.10": [
            (ISSUES_RS, "is_issue_registry_not_loaded"),
            (ISSUES_RS, "issues-not-loaded"),
            (ISSUES_RS, "The issue list is not loaded yet"),
            (PACK_RS, "IssueRegistryNotLoaded"),
            (PACK_RS, "IssueRegistryUnconfigured"),
            (PACK_RS, "contribute-not-loaded"),
            (PACK_RS, "contribute-unconfigured"),
            (PACK_RS, "The issue list is not loaded yet"),
            (PACK_RS, "No usable repository is set up"),
            (ISSUES_SPEC, TAG),
            (ISSUES_SPEC, "not-loaded issue list shows a neutral notice"),
            (ISSUES_SPEC, "issues-not-loaded"),
            (PLAN_SPEC, "contribute-not-loaded"),
            (PLAN_SPEC, "contribute-unconfigured"),
            (PLAN_SPEC, "No usable repository is set up"),
        ],
        "ISSCOLD.13": [
            (PACK_RS, 'eq_ignore_ascii_case("open")'),
            (PLAN_SPEC, TAG),
            (PLAN_SPEC, "lists the open issues from the API's open and closed states"),
            (PLAN_SPEC, 'state: "open"'),
            (PLAN_SPEC, 'state: "closed"'),
        ],
    }[WANT]
    for rel, needle in required:
        copy = dict(files)
        if needle not in copy[rel]:
            FAILS.append(f"negative fixture sanity: {rel} lacks {needle!r}")
            continue
        copy[rel] = copy[rel].replace(needle, "")
        if not problems(copy, WANT):
            FAILS.append(f"negative fixture: dropping {needle!r} from {rel} passed")
    forbidden = {
        "ISSCOLD.10": [
            (ISSUES_RS, "committed-file fallback"),
            (PACK_RS, "committed-file fallback"),
            (PACK_RS, "Some((Err(error), _)) => pack_error(&error)"),
        ],
        "ISSCOLD.13": [(PACK_RS, '== "OPEN"')],
    }[WANT]
    for rel, needle in forbidden:
        copy = dict(files)
        copy[rel] = copy[rel] + "\n" + needle + "\n"
        if not problems(copy, WANT):
            FAILS.append(f"negative fixture: adding {needle!r} to {rel} passed")

if FAILS:
    for line in FAILS:
        print(f"FAIL: {WANT} {line}")
    raise SystemExit(1)
print(f"ok: {WANT}")
PY
  then
    return 0
  fi
  return 1
}

fail=0
check() {
  local id="$1"
  if [ -n "$scenario" ] && [ "$scenario" != "$id" ]; then
    return 0
  fi
  case "$id" in
    ISSCOLD.9|ISSCOLD.12) run_walk "$id" apps/walk/src/destinations/issues.test.js || fail=1 ;;
    ISSCOLD.10|ISSCOLD.13) run_web "$id" || fail=1 ;;
  esac
}

check ISSCOLD.9
check ISSCOLD.10
check ISSCOLD.12
check ISSCOLD.13
exit "$fail"
