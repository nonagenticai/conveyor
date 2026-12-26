#!/usr/bin/env bash
# issue_registry_fresh.sh — the registry refresh's acceptance harness (conveyor#3041).
#
#   # @verify=REG.1 — a scheduled refresh exists and the committed registry is fresh.
#   #                  REG.1a: .github/workflows/issue-registry.yml regenerates
#                  docs/design/data/issues.json on a schedule and on issue changes (opened,
#                  edited, closed, reopened), and on an age-gated push: main (#3775) — the
#                  push trigger must pass the committed registry age and the 21600 s threshold
#                  so a merged fresh refresh never spawns the next (#3344); no label churn
#                  (#3332); it lands the result through one auto-merged PR.
#                  REG.1b: the committed registry's provenance.generated_at is within 24 h.
#   # @verify=regage.3 — the refresh age threshold is 6 h (not 12 h), REG.1a accepts only the
#                  age-gated push: main and refuses an un-age-gated push trigger.
#   # @verify=regage.5 — the throttle step feeds the open refresh PR's failing-check state to
#                  registry-throttle.sh, and the 7200 s supersede and claims refresh remain.
#   # @verify=REG.2 — every open issue that existed when the registry was generated is an OPEN
#                  row of the registry (issues opened after its stamp are the next refresh's).
#   # @verify=REG.3 — every workflow named in fetch-issues.sh / delivery.yml headers exists.
#   # @verify=REG.4 — the refresh mints only the App permissions it was granted (contents write,
#   #                  issues read, pull-requests write) and no broader installation scope.
#   # @verify=REG.5 — the refresh PR is created with the ci-bot App token, so its pull_request
#   #                  runs are not parked at action_required and need no approval polling.
#   # @verify=REGC.1 — the refresh workflow runs verify-claims.py --projects and stages
#   #                  docs/evidence/claims.json with the registry in one commit (#3125).
#   # @verify=REGC.2 — a workflow copy without the claims refresh is refused (#3125).
#   # @verify=REG.FETCH.1 — the registry transform requests stateReason and the pull sweep
#   #                  and publishes state_reason/stateReason, merged/mergedAt and linked `prs`
#   #                  (exercised offline by scripts/ci/tests/fetch_issues_transform.sh).
#
# Run: bash scripts/ci/tests/issue_registry_fresh.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $*"; }
bad() { fail=$((fail + 1)); echo "FAIL: $*" >&2; }

age_check() { # <registry.json> <max-hours>
  python3 -I - "$1" "$2" <<'PY'
import datetime
import json
import sys

path, max_hours = sys.argv[1], float(sys.argv[2])
try:
    document = json.load(open(path, encoding="utf-8"))
    raw = (document.get("provenance") or {}).get("generated_at")
    at = datetime.datetime.fromisoformat(str(raw).replace("Z", "+00:00"))
    if at.tzinfo is None:
        at = at.replace(tzinfo=datetime.timezone.utc)
except (OSError, TypeError, ValueError) as error:
    print(f"no parseable provenance.generated_at: {error}")
    sys.exit(1)
age = (datetime.datetime.now(datetime.timezone.utc) - at).total_seconds() / 3600
if age > max_hours:
    print(f"generated_at {at.isoformat()} is {age:.1f}h old (> {max_hours:g}h)")
    sys.exit(1)
print(f"generated_at {at.isoformat()} is {age:.1f}h old (<= {max_hours:g}h)")
PY
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/issue-registry-fresh.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# @verify=ciflow.registry.2
claims_wf_ok() { # <workflow file> — the #3125 claims refresh is in the refresh step
  grep -qF 'verify-claims.py --projects' "$1" &&
    grep -qF -- '--claimed-status-only' "$1" &&
    grep -qF 'docs/evidence/claims.json' "$1"
}

# ── REG.1a — the scheduled refresh exists ───────────────────────────────────────────────────
age_gated_push_ok() { # <workflow file>: push: main exists only with the 6 h age gate wired
  python3 -I - "$1" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8") if path.is_file() else ""
on = re.search(r"(?ms)^on:\n(.*?)(?=^[a-z])", text)
block = on.group(1) if on else ""
errors = []
push = re.search(r"(?m)^  push:\n((?:    .*\n)*)", block)
if not push:
    errors.append("no push: main trigger")
elif not re.search(r"(?m)^    branches:\s*\[.*main.*\]", push.group(1)):
    errors.append("push trigger is not branches: [main]")
if "registry_age" not in text or "21600" not in text:
    errors.append("push trigger is not age-gated (registry age / 21600 s threshold missing)")
if "registry-throttle.sh" not in text or "docs/design/data/issues.json" not in text:
    errors.append("age gate is not wired to registry-throttle.sh")
if errors:
    print("; ".join(errors))
    sys.exit(1)
PY
}
wf=".github/workflows/issue-registry.yml"
if [ ! -f "$wf" ]; then
  bad "REG.1 the scheduled refresh $wf does not exist"
else
  missing=""
  grep -qE '^  schedule:' "$wf" || missing="$missing schedule"
  grep -qE '^  issues:' "$wf" || missing="$missing issues"
  grep -qE 'types:.*\bedited\b' "$wf" || missing="$missing issues-edited"
  grep -qF 'scripts/fetch-issues.sh' "$wf" || missing="$missing fetch-issues"
  grep -qF 'docs/design/data/issues.json' "$wf" || missing="$missing issues-json"
  grep -qF 'gh pr create' "$wf" || missing="$missing pr-create"
  grep -qF -- '--auto' "$wf" || missing="$missing auto-merge"
  threshold_6h=0
  if grep -qF 'age >= 6' "$wf" && ! grep -qF 'age >= 12' "$wf"; then
    threshold_6h=1
  fi
  if [ -z "$missing" ] && age_gated_push_ok "$wf" && [ "$threshold_6h" -eq 1 ]; then
    ok "REG.1a $wf refreshes the registry on schedule + issue events + age-gated push: main and arms auto-merge"
    ok "regage.3 $wf uses the 6 h refresh threshold and only an age-gated push: main trigger"
  else
    [ -z "$missing" ] || bad "REG.1a $wf is missing:$missing"
    age_gated_push_ok "$wf" || bad "REG.1a $wf push: main trigger is not age-gated"
    [ "$threshold_6h" -eq 1 ] || bad "regage.3 $wf refresh age threshold is not 6 h (or still 12 h)"
  fi
  no_age_fixture="$tmp/workflow-push-no-age.yml"
  sed 's/21600//g' "$wf" > "$no_age_fixture"
  if age_gated_push_ok "$no_age_fixture"; then
    bad "REG.1a the harness accepted push: main without the 21600 s age gate"
  else
    ok "REG.1a the harness refuses push: main without the age gate"
  fi
  if claims_wf_ok "$wf"; then
    ok "REGC.1 $wf runs verify-claims.py --projects and stages docs/evidence/claims.json"
    ok "ciflow.registry.2 $wf runs the non-probing claims refresh and stages docs/evidence/claims.json"
  else
    bad "REGC.1 $wf does not refresh docs/evidence/claims.json with the registry"
  fi
  # REGC.2: a copy with the claims refresh removed must be refused by the same check.
  fixture="$tmp/workflow-no-claims.yml"
  grep -vF 'verify-claims.py --projects' "$wf" > "$fixture" || true
  if claims_wf_ok "$fixture"; then
    bad "REGC.2 the harness accepted a workflow with the claims refresh removed"
  else
    ok "REGC.2 the harness refuses a workflow without the claims refresh"
  fi
fi

# ── REG.1b — the committed registry is fresh (and a stale fixture is refused) ───────────────
if out="$(age_check docs/design/data/issues.json 24)"; then
  ok "REG.1b committed registry is fresh: $out"
else
  bad "REG.1b committed registry is stale: $out"
fi

for case in stale fresh; do
  python3 -I - "$tmp/$case.json" "$case" <<'PY'
import datetime
import json
import sys

path, kind = sys.argv[1], sys.argv[2]
hours = 48 if kind == "stale" else 1
stamp = (datetime.datetime.now(datetime.timezone.utc)
         - datetime.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")
json.dump({"provenance": {"generated_at": stamp}}, open(path, "w", encoding="utf-8"))
PY
done
if age_check "$tmp/stale.json" 24 >/dev/null; then
  bad "REG.1b the freshness check accepted a 48 h old registry"
else
  ok "REG.1b the freshness check refuses a 48 h old registry"
fi
if age_check "$tmp/fresh.json" 24 >/dev/null; then
  ok "REG.1b the freshness check accepts a 1 h old registry"
else
  bad "REG.1b the freshness check refused a 1 h old registry"
fi

# ── REG.2 — every open issue as of the registry's stamp is an OPEN row of the registry ───────
# The comparison is scoped to the registry's own generated_at: an issue opened while this runs
# belongs to the next refresh (a live-only comparison would red every PR whenever an issue is
# opened during CI). An old issue that was CLOSED at the stamp and reopened later is also the
# next refresh's, never a missing row; its updated_at proves the state changed after the stamp.
# The public GitHub API is read directly (all pages) so the harness runs both in CI with
# GH_TOKEN and in the scenario-attestation sandbox where no token is passed (unauthenticated
# requests are rate-limited but answer for a public repository).
open_json="$(mktemp "${TMPDIR:-/tmp}/issue-registry-open.XXXXXX")"
page_json="$(mktemp "${TMPDIR:-/tmp}/issue-registry-page.XXXXXX")"
trap 'rm -f "$open_json" "$page_json"; rm -rf "$tmp"' EXIT
auth=()
token="${GH_TOKEN:-${GITHUB_TOKEN:-}}"
if [ -n "$token" ]; then
  auth=(-H "Authorization: Bearer ${token}")
fi
echo '[]' > "$open_json"
fetch_rc=1
page=1
while [ "$page" -le 20 ]; do
  if ! curl -fsSL --retry 2 --retry-delay 2 --connect-timeout 10 \
    -H "Accept: application/vnd.github+json" "${auth[@]}" \
    "https://api.github.com/repos/nonagenticai/conveyor/issues?state=open&per_page=100&page=${page}" \
    -o "$page_json" 2>/dev/null; then
    fetch_rc=1
    break
  fi
  if ! page_count="$(python3 -I - "$open_json" "$page_json" <<'PY'
import json
import sys

try:
    accumulated = json.load(open(sys.argv[1], encoding="utf-8"))
    page = json.load(open(sys.argv[2], encoding="utf-8"))
except (OSError, ValueError):
    sys.exit(2)
if not isinstance(accumulated, list) or not isinstance(page, list):
    sys.exit(2)
accumulated.extend(page)
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    json.dump(accumulated, handle)
print(len(page))
PY
  )"; then
    fetch_rc=1
    break
  fi
  fetch_rc=0
  if [ "$page_count" -lt 100 ]; then
    break
  fi
  page=$((page + 1))
done
if [ "$fetch_rc" -eq 0 ] && [ "$page" -gt 20 ] && [ "${page_count:-0}" -ge 100 ]; then
  echo "more than 2000 open issues: pagination limit reached" >&2
  fetch_rc=1
fi
if [ "$fetch_rc" -eq 0 ]; then
  if verdict="$(python3 -I - docs/design/data/issues.json "$open_json" <<'PY'
import datetime
import json
import sys

registry = json.load(open(sys.argv[1], encoding="utf-8"))
rows = {row["number"]: row for row in registry["issues"] if "number" in row}
raw = (registry.get("provenance") or {}).get("generated_at")
try:
    stamp = datetime.datetime.fromisoformat(str(raw).replace("Z", "+00:00"))
    if stamp.tzinfo is None:
        stamp = stamp.replace(tzinfo=datetime.timezone.utc)
except (TypeError, ValueError):
    print(f"no parseable generated_at ({raw!r})")
    sys.exit(1)
live = {}
for issue in json.load(open(sys.argv[2], encoding="utf-8")):
    if not isinstance(issue, dict) or "pull_request" in issue:
        continue
    created = datetime.datetime.fromisoformat(issue["created_at"].replace("Z", "+00:00"))
    updated = datetime.datetime.fromisoformat(
        (issue.get("updated_at") or issue["created_at"]).replace("Z", "+00:00")
    )
    live[int(issue["number"])] = (created, updated)
as_of = {number for number, (created, _) in live.items() if created <= stamp}
later = len(live) - len(as_of)
missing = []
reopened_later = 0
for number in sorted(as_of):
    row = rows.get(number)
    if row is not None and row.get("state") == "OPEN":
        continue
    if row is not None and row.get("state") == "CLOSED" and live[number][1] > stamp:
        reopened_later += 1
        continue
    missing.append(number)
if missing:
    print("missing from the registry: " + ", ".join(f"#{n}" for n in missing))
    sys.exit(1)
print(f"{len(as_of)} open issue(s) as of {stamp.isoformat()}, all present as OPEN rows"
      f" ({later} opened later, {reopened_later} reopened or changed later)")
PY
  )"; then
    ok "REG.2 $verdict"
  else
    bad "REG.2 $verdict"
  fi
else
  bad "REG.2 could not list open issues from the GitHub API"
fi

# ── REG.3 — every workflow named in the two headers exists ───────────────────────────────────
found=0
for file in scripts/fetch-issues.sh .github/workflows/delivery.yml; do
  while IFS= read -r ref; do
    [ -n "$ref" ] || continue
    found=$((found + 1))
    if [ -f "$ref" ]; then
      ok "REG.3 $file names $ref, which exists"
    else
      bad "REG.3 $file names $ref, which does not exist"
    fi
  done < <(grep -oE '\.github/workflows/[A-Za-z0-9_.-]+\.yml' "$file" 2>/dev/null | sort -u)
done
if [ "$found" -eq 0 ]; then
  bad "REG.3 no workflow reference was read from the headers"
fi

# @verify=ciflow.refresh.2
# ── REG.6 — a stale-red open refresh PR is superseded, not blocking forever (#3674) ──────────
stuck_guard_ok() { # <workflow file> — the hard-age throttle input and the supersede path exist
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8") if path.is_file() else ""
errors = []
if "created_epoch" not in text or "7200" not in text:
    errors.append("the throttle lacks the hard-age created epoch or the 7200 s cap")
if "gh pr close" not in text:
    errors.append("the open-PR guard never supersedes a stale-red refresh PR")
if "statusCheckRollup" not in text:
    errors.append("the open-PR guard does not read the PR's check conclusions")
if "a fresh refresh PR is already open; nothing to do" not in text:
    errors.append("the guard lost its leave-a-healthy-PR branch")
if errors:
    print("; ".join(errors), file=sys.stderr)
    sys.exit(1)
PY
}
# @verify=regage.5
throttle_red_ok() { # <workflow file>: the throttle step reads failing checks and passes them on
  python3 -I - "$1" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8") if path.is_file() else ""
step = re.search(
    r"(?ms)^\s*- name: throttle burst triggers.*?(?=^\s*- name:|\Z)", text
)
step_text = step.group(0) if step else ""
errors = []
if not step_text:
    errors.append("throttle step missing")
if "statusCheckRollup" not in step_text:
    errors.append("throttle step does not read statusCheckRollup")
if "checks_failing" not in step_text:
    errors.append("throttle step does not pass checks_failing")
if "registry-throttle.sh" not in step_text or "1800" not in step_text:
    errors.append("throttle step lost registry-throttle.sh or the 1800 s window")
if "registry_age" not in step_text or "21600" not in step_text:
    errors.append("throttle step lost the push age gate")
if "7200" not in text or "gh pr close" not in text:
    errors.append("workflow lost the 7200 s supersede")
if "verify-claims.py --projects" not in text or "--claimed-status-only" not in text:
    errors.append("workflow lost the claims refresh")
if errors:
    print("; ".join(errors))
    sys.exit(1)
PY
}
if [ -f "$wf" ]; then
  if stuck_guard_ok "$wf"; then
    ok "REG.6 $wf supersedes a stale-red refresh PR and leaves a fresh healthy one"
    ok "ciflow.refresh.2 $wf supersedes a stale-red refresh PR and leaves a fresh healthy one"
  else
    bad "REG.6 $wf still lets a stale-red refresh PR block later refreshes"
  fi
  if throttle_red_ok "$wf"; then
    ok "regage.5 $wf passes failing-check state into registry-throttle.sh and keeps supersede/claims"
  else
    bad "regage.5 $wf throttle step is not red-aware or lost the supersede/claims invariants"
  fi
  no_close_fixture="$tmp/workflow-no-close.yml"
  grep -vF 'gh pr close' "$wf" > "$no_close_fixture" || true
  if stuck_guard_ok "$no_close_fixture"; then
    bad "REG.6 the harness accepted a workflow that never supersedes a stale-red refresh PR"
  else
    ok "REG.6 the harness refuses a workflow that never supersedes a stale-red refresh PR"
  fi
  no_age_fixture="$tmp/workflow-no-age.yml"
  sed 's/7200/999999/g' "$wf" > "$no_age_fixture"
  if stuck_guard_ok "$no_age_fixture"; then
    bad "REG.6 the harness accepted a workflow with the hard-age cap changed"
  else
    ok "REG.6 the harness refuses a workflow whose hard-age cap drifted"
  fi
  no_red_fixture="$tmp/workflow-no-red.yml"
  sed 's/checks_failing//g' "$wf" > "$no_red_fixture"
  if throttle_red_ok "$no_red_fixture"; then
    bad "regage.5 the harness accepted a workflow whose throttle step ignores failing checks"
  else
    ok "regage.5 the harness refuses a workflow whose throttle step ignores failing checks"
  fi
fi

# ── REG.FETCH.1 — the transform carries stateReason and linked PR facts ───────────────────────────
if python3 -I - scripts/fetch-issues.sh <<'PY'
import sys

script = open(sys.argv[1], encoding="utf-8").read()
needed = [
    "stateReason",
    '"state_reason"',
    '"stateReason"',
    "mergedAt",
    "headRefName",
    '"prs"',
    "gh pr list",
    "gh issue list",
]
missing = [token for token in needed if token not in script]
if missing:
    print("fetch-issues.sh does not carry: " + ", ".join(missing))
    sys.exit(1)
PY
then
  ok "REG.FETCH.1 fetch-issues.sh requests stateReason and PR links and publishes both key shapes"
else
  bad "REG.FETCH.1 fetch-issues.sh drops stateReason or linked PR facts"
fi
if transform_out="$(bash scripts/ci/tests/fetch_issues_transform.sh 2>&1)"; then
  ok "REG.FETCH.1 the offline transform fixtures pass (stateReason, prs, mergedAt, merged)"
else
  bad "REG.FETCH.1 the offline transform fixtures fail: $transform_out"
fi

# ── REG.4 / REG.5 — least-privilege App token and unparked refresh PR ────────────────────────
# The 2026-12-19 failure was HTTP 422 from create-github-app-token asking for permissions the
# installation did not grant. The resolution on main (run 51328922722) grants the App exactly the
# scoped permissions the workflow requests, and the PR is opened with that App token so its
# pull_request runs are not parked at action_required. These checks pin that resolution with
# negative fixtures; they do not pretend a different workflow-token design exists.
registry_token_ok() { # <workflow file> <scoped|app-pr>
  python3 -I - "$1" "$2" <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
mode = sys.argv[2]
text = path.read_text(encoding="utf-8") if path.is_file() else ""
errors = []

expected = {
    "permission-contents": "write",
    "permission-issues": "read",
    "permission-pull-requests": "write",
}
if mode == "scoped":
    found = dict(re.findall(r"(?m)^\s*#?\s*(permission-[a-z-]+):\s*([a-z]+)\s*$", text))
    # Only the create-github-app-token step's permission-* inputs count.
    step = re.search(
        r"(?ms)^\s*- name: mint the ci-bot App token.*?(?=^\s*- name:|\Z)", text
    )
    step_text = step.group(0) if step else ""
    step_found = dict(
        re.findall(r"(?m)^\s*(permission-[a-z-]+):\s*([a-z]+)\s*$", step_text)
    )
    if "actions/create-github-app-token" not in step_text:
        errors.append("the ci-bot App token step is missing")
    if step_found != expected:
        errors.append(
            f"App token permissions are {step_found!r}, expected exactly {expected!r}"
        )
    for key in found:
        if key not in expected:
            errors.append(f"unexpected permission input {key!r}")
        elif found[key] != expected[key]:
            errors.append(f"{key} is {found[key]!r}, expected {expected[key]!r}")
elif mode == "app-pr":
    # Only the step that pushes the branch, opens the PR and arms its merge needs the App token.
    # A read-only helper step (e.g. the #3332 burst throttle listing open refresh PRs) may carry
    # `github.token`; that is checked nowhere here, so scope the parked-run rule to this step.
    refresh = re.search(
        r"(?ms)^\s*- name: regenerate the registry.*?(?=^\s*- name:|\Z)", text
    )
    refresh_text = refresh.group(0) if refresh else ""
    if not refresh_text:
        errors.append("the registry refresh step is missing")
    elif "${{ steps.app-token.outputs.token }}" not in refresh_text:
        errors.append("the App token output is not wired into the refresh step")
    if re.search(
        r"\b(?:GH_TOKEN|GITHUB_TOKEN):\s*\$\{\{\s*github\.token\s*\}\}", refresh_text
    ):
        errors.append(
            "the refresh step's token uses github.token; a workflow-token PR is parked at action_required"
        )
    if "x-access-token:${GITHUB_TOKEN}" not in refresh_text:
        errors.append("branch push does not use the App token URL form")
    if "gh pr create" not in refresh_text:
        errors.append("the refresh does not open its pull request")
    if "gh run approve" in text or re.search(r"(?m)^\s*actions:\s*write\s*$", text):
        errors.append("the App path should not require run-approval polling")
else:
    errors.append(f"unknown mode {mode!r}")
if errors:
    print("; ".join(errors), file=sys.stderr)
    sys.exit(1)
PY
}

if [ -f "$wf" ]; then
  if registry_token_ok "$wf" scoped; then
    ok "REG.4 $wf mints only contents:write, issues:read and pull-requests:write"
  else
    bad "REG.4 $wf does not mint only the granted App permissions"
  fi
  if registry_token_ok "$wf" app-pr; then
    ok "REG.5 $wf opens its PR with the App token, so pull_request runs are not parked"
  else
    bad "REG.5 $wf does not use the App token path that avoids parked PR runs"
  fi

  scope_fixture="$tmp/workflow-broad-scope.yml"
  sed -e '/permission-pull-requests: write/a\
          permission-administration: write' "$wf" > "$scope_fixture"
  if registry_token_ok "$scope_fixture" scoped; then
    bad "REG.4 the harness accepted a workflow requesting administration:write"
  else
    ok "REG.4 the harness refuses an App token with an ungranted administration scope"
  fi
  issue_write_fixture="$tmp/workflow-issue-write.yml"
  sed -e 's/permission-issues: read/permission-issues: write/' "$wf" > "$issue_write_fixture"
  if registry_token_ok "$issue_write_fixture" scoped; then
    bad "REG.4 the harness accepted issues:write when only issues:read was granted"
  else
    ok "REG.4 the harness refuses issues:write beyond the granted scope"
  fi
  parked_fixture="$tmp/workflow-parked.yml"
  sed -e 's/GH_TOKEN: \${{ steps.app-token.outputs.token }}/GH_TOKEN: ${{ github.token }}/' \
    "$wf" > "$parked_fixture"
  if registry_token_ok "$parked_fixture" app-pr; then
    bad "REG.5 the harness accepted github.token as the PR token (parked-run path)"
  else
    ok "REG.5 the harness refuses a github.token refresh PR that would park its runs"
  fi
else
  bad "REG.4 $wf is missing"
  bad "REG.5 $wf is missing"
fi
echo "issue_registry_fresh: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
