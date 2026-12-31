#!/usr/bin/env bash
# Fetch the GitHub issue registry the design site publishes.
#
# The conveyor never calls GitHub at runtime. This script is run before a snapshot/publish and
# its output is committed beside the snapshot; `conveyor snapshot` reads it and never touches
# the network. The `issue-registry` workflow (.github/workflows/issue-registry.yml) runs it on a
# schedule and on issue changes (never on push to main: a merged refresh PR would spawn the next
# refresh, #3344), and lands the result through one auto-merged refresh pull request (#3041); run
# it by hand only to reproduce a failure or to refresh before a publish.
#
# ⛔ PUBLIC-SAFE BY CONSTRUCTION. The registry is published on a public site, so it carries only
# public GitHub facts:
#   - number, a redacted title, the state, state_reason / stateReason, the URL, createdAt and
#     updatedAt, and the labels;
#   - merged / mergedAt derived from the issue's linked pull requests and `prs`: every pull
#     request that names the issue, with number, state (OPEN/CLOSED/MERGED), merged, mergedAt,
#     url, createdAt and updatedAt — never a PR title, body, branch name or author;
#   - for a `unit` issue only, a fixed-vocabulary readiness summary derived by
#     `scripts/ci/issue_contract.py` and the readiness verdict.
# Issue BODIES and AUTHOR LOGINS are never written; titles pass the same redaction as the
# snapshot (home paths, emails, credential-shaped strings, IPs).
#
# Linked pull requests follow the live registry's mapping (crates/api/src/issues.rs): a pull
# names an issue when its lane branch is `issue/<n>-<slug>` or its body matches GitHub's closing
# grammar (`Closes|Fixes|Resolves #n`, case-insensitive, optional colon). PRs are read in one
# bounded sweep; their bodies are requested solely to derive those links and are dropped before
# the registry is written.
#
# `state_reason` is GitHub's lowercase REST value (completed / not_planned / reopened) matching
# the live `/api/issues` row; `stateReason` is the same fact in `gh`'s uppercase spelling
# (COMPLETED / NOT_PLANNED / REOPENED), published alongside it for consumers of either shape.
# Both are null when GitHub carries no reason.
#
# The `body` field of each issue is requested from `gh issue list` solely to derive the
# readiness counts and verdict and is dropped before the registry is written.
#
# Usage: scripts/fetch-issues.sh [out]
#   out defaults to docs/design/data/issues.json
#   CONVEYOR_TENANT names the tenant the registry belongs to (default: nonagentic) and is
#   written to the file's `provenance` block, so a snapshot can never relabel another tenant's
#   registry by carrying a wrong image.
#   FETCH_ISSUES_ISSUES_JSON and FETCH_ISSUES_PRS_JSON (tests only) point at pre-fetched
#   `gh issue list` / `gh pr list` JSON fixtures instead of calling GitHub.
#   FETCH_ISSUES_LIMIT and FETCH_ISSUES_PRS_LIMIT (tests only) override the issue and pull sweep
#   caps (default 10000) so the offline cap-guard harness can exercise the refusal with small
#   fixtures.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:-$root/docs/design/data/issues.json}"
mkdir -p "$(dirname "$out")"

tmp_issues="$(mktemp)"
tmp_prs="$(mktemp)"
trap 'rm -f "$tmp_issues" "$tmp_prs"' EXIT

fixture_issues="${FETCH_ISSUES_ISSUES_JSON:-}"
fixture_prs="${FETCH_ISSUES_PRS_JSON:-}"
if [ -n "$fixture_issues" ] || [ -n "$fixture_prs" ]; then
  if [ -z "$fixture_issues" ] || [ -z "$fixture_prs" ]; then
    echo "fetch-issues: set both FETCH_ISSUES_ISSUES_JSON and FETCH_ISSUES_PRS_JSON" >&2
    exit 2
  fi
  issues_src="$fixture_issues"
  prs_src="$fixture_prs"
else
  # Every issue, not the newest page: the design pack's coverage record and the linked-issues view
  # name old closed units (S02's #2 among them), and a bounded page silently drops them once the
  # repository passes the cap — measured 2026-11-30 at 500 rows (#2), and again 2026-12-27 at the
  # 2,000 cap (2,239 issues: the 239 oldest rows, #32 among them, vanished and reddened
  # check-coverage.cjs with "DESIGN-PUBLISH unit #32 is not in issues.json"). The cap sits far
  # above the current total, and a sweep that reaches it refuses instead of publishing a
  # truncated registry.
  issue_limit="${FETCH_ISSUES_LIMIT:-10000}"
  gh issue list \
    --state all \
    --limit "$issue_limit" \
    --json number,title,state,stateReason,createdAt,updatedAt,labels,url,body \
    > "$tmp_issues"
  issue_count="$(jq 'length' "$tmp_issues")"
  if [ "$issue_count" -ge "$issue_limit" ]; then
    echo "fetch-issues: gh issue list returned $issue_count issues at the $issue_limit cap; raise FETCH_ISSUES_LIMIT" >&2
    exit 1
  fi
  # Every pull, merged or open: the tree needs "in review" as much as "merged". The repository
  # is past 1,900 pulls, so one bounded sweep with headroom; a page limit that truncates would
  # silently drop links, so the cap sits above the current total and refuses when reached.
  # Bodies are read only for the closing grammar and never published.
  pr_limit="${FETCH_ISSUES_PRS_LIMIT:-10000}"
  gh pr list \
    --state all \
    --limit "$pr_limit" \
    --json number,state,mergedAt,url,createdAt,updatedAt,body,headRefName \
    > "$tmp_prs"
  pr_count="$(jq 'length' "$tmp_prs")"
  if [ "$pr_count" -ge "$pr_limit" ]; then
    echo "fetch-issues: gh pr list returned $pr_count pulls at the $pr_limit cap; raise FETCH_ISSUES_PRS_LIMIT" >&2
    exit 1
  fi
  issues_src="$tmp_issues"
  prs_src="$tmp_prs"
fi

python3 - "$issues_src" "$prs_src" "$out" "$root" <<'PY'
import datetime
import json
import os
import re
import sys

issues_path, prs_path, dst, root = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
sys.path.insert(0, os.path.join(root, "scripts"))
from private_refs import redact  # noqa: E402
sys.path.insert(0, os.path.join(root, "scripts", "ci"))
import issue_contract  # noqa: E402
tenant = os.environ.get("CONVEYOR_TENANT") or "nonagentic"
HOME_PATH = re.compile(r"(?:/Users/[A-Za-z0-9._-]+|/home/[A-Za-z0-9._-]+|~/)[^\s\"']*")
EMAIL = re.compile(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}")
TOKEN = re.compile(
    r"(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9]{20,}"
    r"|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9\-]{10,}|-----BEGIN [A-Z ]*PRIVATE KEY-----)"
)
IP = re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")
IPV6ish = re.compile(r"\b(?:[0-9a-fA-F]{1,4}:){2,}[0-9a-fA-F]{0,4}\b")

# Same mapping as the live registry (crates/api/src/issues.rs CLOSES / BRANCH).
CLOSES = re.compile(r"(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s*#(\d+)")
BRANCH = re.compile(r"^issue/(\d+)-")


def clean(text):
    text = HOME_PATH.sub("[redacted-path]", text or "")
    text = EMAIL.sub("***@redacted", text)
    text = TOKEN.sub("[redacted-token]", text)
    text = IP.sub("[redacted-ip]", text)
    return redact(IPV6ish.sub("[redacted-ip]", text))


def clean_detail(value):
    """Every published string passes the same redaction as a title, at any depth."""
    if isinstance(value, str):
        return clean(value)
    if isinstance(value, list):
        return [clean_detail(item) for item in value]
    if isinstance(value, dict):
        return {key: clean_detail(item) for key, item in value.items()}
    return value


def referenced_issues(pull):
    """The issue numbers one pull names: its lane branch and its body's closing keywords."""
    numbers = []
    head = pull.get("headRefName") or ""
    match = BRANCH.match(head)
    if match:
        try:
            numbers.append(int(match.group(1)))
        except ValueError:
            pass
    body = pull.get("body") or ""
    for match in CLOSES.finditer(body):
        try:
            number = int(match.group(1))
        except ValueError:
            continue
        if number not in numbers:
            numbers.append(number)
    return numbers


# PR -> issue map: only public facts enter the published row; title, body, branch and author
# never leave this process.
prs_by_issue = {}
for pull in json.load(open(prs_path, encoding="utf-8")):
    number = pull.get("number")
    if not isinstance(number, int):
        continue
    entry = {
        "number": number,
        "url": pull.get("url"),
        "state": pull.get("state"),
        "merged": bool(pull.get("mergedAt")),
        "mergedAt": pull.get("mergedAt"),
        "createdAt": pull.get("createdAt"),
        "updatedAt": pull.get("updatedAt"),
    }
    for issue_number in referenced_issues(pull):
        prs_by_issue.setdefault(issue_number, []).append(entry)
for prs in prs_by_issue.values():
    prs.sort(key=lambda pr: pr.get("number") or 0)

rows = []
for issue in json.load(open(issues_path, encoding="utf-8")):
    labels = [
        {"name": label["name"], "color": label.get("color", "")}
        for label in issue.get("labels", [])
    ]
    raw_reason = issue.get("stateReason") or None
    state_reason = raw_reason.lower() if isinstance(raw_reason, str) else None
    state_reason_gh = raw_reason.upper() if isinstance(raw_reason, str) else None
    number = issue["number"]
    prs = prs_by_issue.get(number, [])
    merged_at = next((pr["mergedAt"] for pr in prs if pr["merged"]), None)
    row = {
        "number": number,
        "title": clean(issue["title"]),
        "state": issue["state"],
        "state_reason": state_reason,
        "stateReason": state_reason_gh,
        "url": issue["url"],
        "createdAt": issue.get("createdAt"),
        "updatedAt": issue.get("updatedAt"),
        "labels": labels,
        "merged": merged_at is not None,
        "mergedAt": merged_at,
        "prs": prs,
    }
    # SPEC_V2 §5.8 (D69): a unit row publishes its four typed artefacts — the story, the Gherkin
    # scenarios with @verify, the six INVEST rows and the DoD rows — derived by the one parser
    # the live registry also ports. The raw body, its author and the identity-bearing fields never
    # enter the row, and every published string passes the title's redaction.
    if any(label["name"] == "unit" for label in labels):
        body = issue.get("body") or ""
        row["readiness"] = clean_detail(issue_contract.readiness_detail(body))
        # The readiness verdict (#2472): the same contract the claim and merge gates read, so the
        # studio shows why a unit is not ready instead of a count that says it is incomplete.
        gaps = issue_contract.contract_gaps(
            body, require_invest=True, require_story=True, require_evidence=True
        )
        row["verdict"] = {"ready": not gaps, "gaps": [clean(gap) for gap in gaps]}
    rows.append(row)

registry = {
    "schema": "issue-registry/v1",
    "provenance": {
        "tenant": tenant,
        "source": "github:nonagenticai/conveyor",
        # #992: the registry says when it was fetched, so a stale snapshot is visible as one.
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    },
    "issues": rows,
}

with open(dst, "w", encoding="utf-8") as handle:
    json.dump(registry, handle, indent=2)
    handle.write("\n")
PY

echo "fetch-issues: wrote $out ($(jq '.issues | length' "$out") issues, no bodies or authors)"
