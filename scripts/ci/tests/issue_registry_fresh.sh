#!/usr/bin/env bash
# issue_registry_fresh.sh — the registry refresh's acceptance harness (conveyor#3041).
#
#   # @verify=REG.1 — a scheduled refresh exists and the committed registry is fresh.
#   #                  REG.1a: .github/workflows/issue-registry.yml regenerates
#                  docs/design/data/issues.json on a schedule and on push to main, and lands
#                  the result through one auto-merged PR.
#                  REG.1b: the committed registry's provenance.generated_at is within 24 h.
#   # @verify=REG.2 — every open issue that existed when the registry was generated is an OPEN
#                  row of the registry (issues opened after its stamp are the next refresh's).
#   # @verify=REG.3 — every workflow named in fetch-issues.sh / delivery.yml headers exists.
#   # @verify=REG.4 — the refresh workflow uses the workflow token and asks the ci-bot App only
#                    for granted permissions (never permission-issues / permission-pull-requests).
#   # @verify=REG.5 — the refresh workflow approves the parked action_required pull_request
#                    run(s) on its generated head so the PR's required checks associate.
#
# Run: bash scripts/ci/tests/issue_registry_fresh.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $*"; }
bad() { fail=$((fail + 1)); echo "FAIL: $*" >&2; }

workflow_auth_check() { # <workflow>
  python3 -I - "$1" <<'PY'
import re
import sys

path = sys.argv[1]
try:
    text = open(path, encoding="utf-8").read()
except OSError as error:
    print(f"unreadable workflow: {error}")
    sys.exit(1)
problems = []
if re.search(r"^\s*permission-issues\s*:", text, re.M):
    problems.append("requests ungranted App permission permission-issues")
if re.search(r"^\s*permission-pull-requests\s*:", text, re.M):
    problems.append("requests ungranted App permission permission-pull-requests")
if "${{ github.token }}" not in text and "secrets.GITHUB_TOKEN" not in text:
    problems.append("does not authenticate with the automatic workflow token")
for grant in ("contents: write", "issues: read", "pull-requests: write", "actions: write"):
    if not re.search(rf"^\s+{re.escape(grant)}\s*$", text, re.M):
        problems.append(f"job does not grant {grant}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("uses the workflow token with contents/issues/pull-requests/actions grants and no ungranted App permission")
PY
}

parked_run_check() { # <workflow>
  python3 -I - "$1" <<'PY'
import re
import sys

path = sys.argv[1]
try:
    text = open(path, encoding="utf-8").read()
except OSError as error:
    print(f"unreadable workflow: {error}")
    sys.exit(1)
problems = []
if not re.search(r"actions/runs\?", text):
    problems.append("does not query Actions runs")
if not re.search(r"event=pull_request", text):
    problems.append("does not filter runs to event=pull_request")
if not re.search(r'conclusion\s*==\s*"action_required"', text):
    problems.append("does not select runs concluded action_required")
if not re.search(r"actions/runs/[^\s]*approve", text):
    problems.append("does not POST approve for the parked run")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("approves the parked action_required pull_request runs on the generated head")
PY
}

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

# ── REG.1a — the scheduled refresh exists ───────────────────────────────────────────────────
wf=".github/workflows/issue-registry.yml"
if [ ! -f "$wf" ]; then
  bad "REG.1 the scheduled refresh $wf does not exist"
else
  missing=""
  grep -qE '^  schedule:' "$wf" || missing="$missing schedule"
  grep -qE '^  push:' "$wf" || missing="$missing push"
  grep -qE 'branches: \[main\]' "$wf" || missing="$missing push-main"
  grep -qF 'scripts/fetch-issues.sh' "$wf" || missing="$missing fetch-issues"
  grep -qF 'docs/design/data/issues.json' "$wf" || missing="$missing issues-json"
  grep -qF 'gh pr create' "$wf" || missing="$missing pr-create"
  grep -qF -- '--auto' "$wf" || missing="$missing auto-merge"
  if [ -z "$missing" ]; then
    ok "REG.1a $wf refreshes the registry on schedule + push to main and arms auto-merge"
  else
    bad "REG.1a $wf is missing:$missing"
  fi
fi

# ── REG.1b — the committed registry is fresh (and a stale fixture is refused) ───────────────
if out="$(age_check docs/design/data/issues.json 24)"; then
  ok "REG.1b committed registry is fresh: $out"
else
  bad "REG.1b committed registry is stale: $out"
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/issue-registry-fresh.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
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
# opened during CI). The public GitHub API is read directly so the harness runs both in CI with
# GH_TOKEN and in the scenario-attestation sandbox where no token is passed (unauthenticated
# requests are rate-limited but answer for a public repository).
open_json="$(mktemp "${TMPDIR:-/tmp}/issue-registry-open.XXXXXX")"
trap 'rm -f "$open_json"' EXIT
auth=()
token="${GH_TOKEN:-${GITHUB_TOKEN:-}}"
if [ -n "$token" ]; then
  auth=(-H "Authorization: Bearer ${token}")
fi
fetch_rc=0
if curl -fsSL --retry 2 --retry-delay 2 --connect-timeout 10 \
  -H "Accept: application/vnd.github+json" "${auth[@]}" \
  "https://api.github.com/repos/nonagenticai/conveyor/issues?state=open&per_page=100" \
  -o "$open_json" 2>/dev/null; then
  if verdict="$(python3 -I - docs/design/data/issues.json "$open_json" <<'PY'
import datetime
import json
import sys

registry = json.load(open(sys.argv[1], encoding="utf-8"))
open_rows = {row["number"] for row in registry["issues"] if row.get("state") == "OPEN"}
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
    live[int(issue["number"])] = created
as_of = {number for number, created in live.items() if created <= stamp}
later = len(live) - len(as_of)
missing = sorted(as_of - open_rows)
if missing:
    print("missing from the registry: " + ", ".join(f"#{n}" for n in missing))
    sys.exit(1)
print(f"{len(as_of)} open issue(s) as of {stamp.isoformat()}, all present as OPEN rows"
      f" ({later} opened later)")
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

# ── REG.4 — the refresh uses the workflow token and only granted App permissions ─────────────
if out="$(workflow_auth_check "$wf")"; then
  ok "REG.4 $out"
else
  bad "REG.4 $out"
fi
cat >"$tmp/ungranted.yml" <<'YML'
jobs:
  refresh:
    steps:
      - uses: actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc # v3.4.0
        with:
          permission-contents: write
          permission-issues: read
          permission-pull-requests: write
YML
if workflow_auth_check "$tmp/ungranted.yml" >/dev/null; then
  bad "REG.4 the auth check accepted an ungranted App permission request"
else
  ok "REG.4 the auth check refuses an ungranted App permission request"
fi

# ── REG.5 — the job approves the parked pull_request run so the PR's checks associate ────────
if out="$(parked_run_check "$wf")"; then
  ok "REG.5 $out"
else
  bad "REG.5 $out"
fi
cat >"$tmp/no-approve.yml" <<'YML'
jobs:
  refresh:
    steps:
      - run: gh pr merge "$NUMBER" --auto
YML
if parked_run_check "$tmp/no-approve.yml" >/dev/null; then
  bad "REG.5 the parked-run check accepted a workflow that never approves"
else
  ok "REG.5 the parked-run check refuses a workflow that never approves"
fi

echo "issue_registry_fresh: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
