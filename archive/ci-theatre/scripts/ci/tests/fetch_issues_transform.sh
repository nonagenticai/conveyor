#!/usr/bin/env bash
# fetch_issues_transform.sh — offline fixture test for scripts/fetch-issues.sh's JSON transform.
#
#   FIX.1 — every row carries state_reason (GitHub REST lowercase) and stateReason (gh uppercase)
#           for COMPLETED / NOT_PLANNED / REOPENED, and both are null when GitHub carries none.
#   FIX.2 — linked pull requests follow the live registry's mapping (crates/api/src/issues.rs):
#           the `issue/<n>-` lane branch and the case-insensitive closing grammar in the body
#           (optional colon), deduplicated, sorted by number; state/merged/mergedAt/url/createdAt/
#           updatedAt are published and no PR title, body, branch or author ever is.
#   FIX.3 — the issue's merged/mergedAt is the first merged pull in number order (matching the
#           live API), and an issue with no linked pull carries an empty list, never a claim.
#   FIX.4 — readiness, verdict, title redaction and provenance are unchanged.
#
#   REGCAP.1 — a sweep below the issue cap publishes every issue, including the oldest.
#   REGCAP.2 — a sweep that reaches the issue cap refuses instead of publishing a truncated
#              registry (exit 1 naming the cap, no output file).
#   REGCAP.3 — a sweep that reaches the pull cap refuses the same way.
#
# @verify=REGCAP.1
# @verify=REGCAP.2
# @verify=REGCAP.3
#
# Run: bash scripts/ci/tests/fetch_issues_transform.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $*"; }
bad() { fail=$((fail + 1)); echo "FAIL: $*" >&2; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/fetch-issues-transform.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

cat > "$tmp/issues.json" <<'JSON'
[
  {
    "number": 2,
    "title": "Unit at /Users/georgedekker/secret and foo@example.com",
    "state": "CLOSED",
    "stateReason": "COMPLETED",
    "createdAt": "2026-01-01T00:00:00Z",
    "updatedAt": "2026-01-02T00:00:00Z",
    "labels": [{"name": "unit", "color": "ffffff"}],
    "url": "https://github.com/nonagenticai/conveyor/issues/2",
    "body": "SECRET-BODY-MARKER\n## User story\n\nAs a role, I want a thing, so that value.\n\n## Parts and acceptance criteria\n\n### P1 — redaction\n\n```gherkin\nFeature: redaction\n\n  @verify=fx.1\n  Scenario: placeholder host\n    Given a destination evil.<router>.internal and <router>.internal.evil.example\n    When headers are built\n    Then nothing leaks\n```\n"
  },
  {
    "number": 3,
    "title": "Open work",
    "state": "OPEN",
    "stateReason": "",
    "createdAt": "2026-01-03T00:00:00Z",
    "updatedAt": "2026-01-04T00:00:00Z",
    "labels": [],
    "url": "https://github.com/nonagenticai/conveyor/issues/3",
    "body": "SECRET-BODY-MARKER-3"
  },
  {
    "number": 4,
    "title": "Reopened work",
    "state": "OPEN",
    "stateReason": "REOPENED",
    "createdAt": "2026-01-05T00:00:00Z",
    "updatedAt": "2026-01-06T00:00:00Z",
    "labels": [],
    "url": "https://github.com/nonagenticai/conveyor/issues/4",
    "body": ""
  },
  {
    "number": 5,
    "title": "Not planned",
    "state": "CLOSED",
    "stateReason": "NOT_PLANNED",
    "createdAt": "2026-01-07T00:00:00Z",
    "updatedAt": "2026-01-08T00:00:00Z",
    "labels": [],
    "url": "https://github.com/nonagenticai/conveyor/issues/5",
    "body": ""
  },
  {
    "number": 6,
    "title": "No reason",
    "state": "OPEN",
    "createdAt": "2026-01-09T00:00:00Z",
    "updatedAt": "2026-01-10T00:00:00Z",
    "labels": [],
    "url": "https://github.com/nonagenticai/conveyor/issues/6",
    "body": ""
  }
]
JSON

cat > "$tmp/prs.json" <<'JSON'
[
  {
    "number": 12,
    "state": "OPEN",
    "mergedAt": null,
    "url": "https://github.com/nonagenticai/conveyor/pull/12",
    "createdAt": "2026-03-05T00:00:00Z",
    "updatedAt": "2026-03-06T00:00:00Z",
    "body": "Mentions #3 only, not a closing keyword",
    "headRefName": "secret/branch-name",
    "title": "PR TITLE SECRET",
    "author": {"login": "secret-user"}
  },
  {
    "number": 11,
    "state": "OPEN",
    "mergedAt": null,
    "url": "https://github.com/nonagenticai/conveyor/pull/11",
    "createdAt": "2026-03-03T00:00:00Z",
    "updatedAt": "2026-03-04T00:00:00Z",
    "body": "Closes #3",
    "headRefName": "issue/3-followup"
  },
  {
    "number": 10,
    "state": "MERGED",
    "mergedAt": "2026-01-02T00:00:00Z",
    "url": "https://github.com/nonagenticai/conveyor/pull/10",
    "createdAt": "2026-01-01T10:00:00Z",
    "updatedAt": "2026-01-02T00:00:00Z",
    "body": "RESOLVES: #2 and touches #3",
    "headRefName": "issue/2-unit"
  },
  {
    "number": 9,
    "state": "MERGED",
    "mergedAt": "2026-01-01T00:00:00Z",
    "url": "https://github.com/nonagenticai/conveyor/pull/9",
    "createdAt": "2025-12-31T00:00:00Z",
    "updatedAt": "2026-01-01T00:00:00Z",
    "body": "Fixes #3",
    "headRefName": "misc"
  },
  {
    "number": 8,
    "state": "MERGED",
    "mergedAt": "2026-03-01T00:00:00Z",
    "url": "https://github.com/nonagenticai/conveyor/pull/8",
    "createdAt": "2026-02-28T00:00:00Z",
    "updatedAt": "2026-03-01T00:00:00Z",
    "body": "close #3",
    "headRefName": "other"
  },
  {
    "number": 13,
    "state": "CLOSED",
    "mergedAt": null,
    "url": "https://github.com/nonagenticai/conveyor/pull/13",
    "createdAt": "2026-03-07T00:00:00Z",
    "updatedAt": "2026-03-07T01:00:00Z",
    "body": "Resolves #999",
    "headRefName": "issue/999-x"
  }
]
JSON

out="$tmp/out.json"
if FETCH_ISSUES_ISSUES_JSON="$tmp/issues.json" \
   FETCH_ISSUES_PRS_JSON="$tmp/prs.json" \
   CONVEYOR_TENANT="fixture-tenant" \
   bash scripts/fetch-issues.sh "$out" >/dev/null 2>"$tmp/err"; then
  ok "FIX.0 fetch-issues.sh transforms the fixtures without network access"
else
  bad "FIX.0 fetch-issues.sh failed on the fixtures: $(cat "$tmp/err")"
fi

if python3 -I - "$out" <<'PY'
import json
import sys

doc = json.load(open(sys.argv[1], encoding="utf-8"))
rows = {row["number"]: row for row in doc["issues"]}
missing = []

if (doc.get("provenance") or {}).get("tenant") != "fixture-tenant":
    missing.append("provenance.tenant was not carried from CONVEYOR_TENANT")

def expect(number, key, value):
    if rows[number].get(key) != value:
        missing.append(f"#{number} {key} = {rows[number].get(key)!r}, expected {value!r}")

expect(2, "state_reason", "completed")
expect(2, "stateReason", "COMPLETED")
expect(3, "state_reason", None)
expect(3, "stateReason", None)
expect(4, "state_reason", "reopened")
expect(4, "stateReason", "REOPENED")
expect(5, "state_reason", "not_planned")
expect(5, "stateReason", "NOT_PLANNED")
expect(6, "state_reason", None)
expect(6, "stateReason", None)

# FIX.2 mapping and public-safe PR shape.
pr_keys = {"number", "url", "state", "merged", "mergedAt", "createdAt", "updatedAt"}
for number in rows:
    for pr in rows[number]["prs"]:
        if set(pr) != pr_keys:
            missing.append(f"#{number} PR keys {sorted(pr)} != {sorted(pr_keys)}")

if [pr["number"] for pr in rows[3]["prs"]] != [8, 9, 11]:
    missing.append(f"#3 PR numbers = {[pr['number'] for pr in rows[3]['prs']]}, expected [8, 9, 11]")
pr11 = next((pr for pr in rows[3]["prs"] if pr["number"] == 11), {})
if pr11.get("state") != "OPEN" or pr11.get("merged") is not False or pr11.get("mergedAt") is not None:
    missing.append(f"#3 PR 11 = {pr11!r}")
pr10 = next((pr for pr in rows[2]["prs"] if pr["number"] == 10), None)
if pr10 is None:
    missing.append("#2 does not carry PR 10 (linked by branch and body, deduplicated)")
elif (pr10["state"], pr10["merged"], pr10["mergedAt"]) != ("MERGED", True, "2026-01-02T00:00:00Z"):
    missing.append(f"#2 PR 10 = {pr10!r}")
if len(rows[2]["prs"]) != 1:
    missing.append(f"#2 PRs = {rows[2]['prs']!r}, expected one deduplicated entry")
if any(pr["number"] == 12 for row in rows.values() for pr in row["prs"]):
    missing.append("PR 12 was linked although it only mentions #3 without a closing keyword")

# FIX.3 merged/mergedAt: first merged pull in number order, empty list when unlinked.
expect(2, "merged", True)
expect(2, "mergedAt", "2026-01-02T00:00:00Z")
expect(3, "merged", True)
expect(3, "mergedAt", "2026-03-01T00:00:00Z")
expect(4, "merged", False)
expect(4, "mergedAt", None)
if rows[4]["prs"] != []:
    missing.append(f"#4 prs = {rows[4]['prs']!r}, expected []")

# FIX.4 readiness, verdict and redaction.
if "readiness" not in rows[2] or "verdict" not in rows[2]:
    missing.append("#2 (unit) lost readiness/verdict")
if "readiness" in rows[3] or "verdict" in rows[3]:
    missing.append("#3 (non-unit) gained readiness/verdict")
title = rows[2]["title"]
if "georgedekker" in title or "foo@example.com" in title:
    missing.append(f"#2 title was not redacted: {title!r}")
readiness = json.dumps(rows[2].get("readiness") or {})
suffix = "." + "internal"
if "<router>.example.com" not in readiness or suffix in readiness:
    missing.append(f"#2 readiness detail did not rewrite the placeholder host: {readiness[:300]}")

raw = open(sys.argv[1], encoding="utf-8").read()
if suffix in raw:
    missing.append("a private host suffix leaked into the registry")
for secret in ("SECRET-BODY-MARKER", "PR TITLE SECRET", "secret-user", "secret/branch-name"):
    if secret in raw:
        missing.append(f"private value leaked into the registry: {secret!r}")

if missing:
    print("; ".join(missing), file=sys.stderr)
    sys.exit(1)
PY
then
  ok "FIX.1-4 state reasons, linked PRs, mergedAt, readiness and redaction are exact"
else
  bad "FIX.1-4 the transformed registry is wrong"
fi

# The fixture hook must refuse a half-configured run instead of silently calling GitHub.
if FETCH_ISSUES_ISSUES_JSON="$tmp/issues.json" bash scripts/fetch-issues.sh "$tmp/partial.json" \
  >/dev/null 2>&1; then
  bad "FIX.5 a half-configured fixture hook was accepted"
else
  status=$?
  if [ "$status" -eq 2 ] && [ ! -f "$tmp/partial.json" ]; then
    ok "FIX.5 a half-configured fixture hook is refused with exit 2"
  else
    bad "FIX.5 a half-configured fixture hook exited $status (expected 2) or wrote output"
  fi
fi

# REGCAP.1-3 — the sweep cap guard. A stub `gh` on PATH serves the fixture JSON so the live
# (non-fixture) branch of fetch-issues.sh runs offline: a sweep below the cap publishes every
# issue, and a sweep that reaches the issue or pull cap refuses with no output file.
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" <<'SH'
#!/usr/bin/env bash
case "$1 ${2:-}" in
  "issue list") cat "$STUB_ISSUES" ;;
  "pr list") cat "$STUB_PRS" ;;
  *) echo "stub gh: unexpected call: $*" >&2; exit 2 ;;
esac
SH
chmod +x "$tmp/bin/gh"

# REGCAP.1 — 5 fixture issues (oldest #2) with the issue cap at 6: every row is published.
if PATH="$tmp/bin:$PATH" STUB_ISSUES="$tmp/issues.json" STUB_PRS="$tmp/prs.json" \
   FETCH_ISSUES_LIMIT=6 FETCH_ISSUES_PRS_LIMIT=7 \
   bash scripts/fetch-issues.sh "$tmp/cap-ok.json" >/dev/null 2>"$tmp/cap-err"; then
  if python3 -I - "$tmp/cap-ok.json" <<'PY'
import json
import sys

rows = {row["number"] for row in json.load(open(sys.argv[1], encoding="utf-8"))["issues"]}
if rows != {2, 3, 4, 5, 6}:
    print(f"rows {sorted(rows)} != [2, 3, 4, 5, 6]", file=sys.stderr)
    sys.exit(1)
PY
  then
    ok "REGCAP.1 a sweep below the issue cap publishes every issue including the oldest (#2)"
  else
    bad "REGCAP.1 the registry did not carry every fixture issue"
  fi
else
  bad "REGCAP.1 fetch-issues.sh failed below the cap: $(cat "$tmp/cap-err")"
fi

# REGCAP.2 — a sweep returning exactly the issue cap refuses, names the cap and writes no file.
if PATH="$tmp/bin:$PATH" STUB_ISSUES="$tmp/issues.json" STUB_PRS="$tmp/prs.json" \
   FETCH_ISSUES_LIMIT=5 FETCH_ISSUES_PRS_LIMIT=7 \
   bash scripts/fetch-issues.sh "$tmp/cap-refuse.json" >/dev/null 2>"$tmp/cap-err"; then
  bad "REGCAP.2 a sweep at the issue cap was accepted"
else
  status=$?
  if [ "$status" -eq 1 ] && [ ! -f "$tmp/cap-refuse.json" ] \
     && grep -q "returned 5 issues at the 5 cap" "$tmp/cap-err"; then
    ok "REGCAP.2 a sweep at the issue cap refuses naming the cap and writes no registry"
  else
    bad "REGCAP.2 exit $status, err '$(cat "$tmp/cap-err")' or wrote output"
  fi
fi

# REGCAP.3 — the same guard on the pull sweep (6 fixture pulls, pull cap at 6).
if PATH="$tmp/bin:$PATH" STUB_ISSUES="$tmp/issues.json" STUB_PRS="$tmp/prs.json" \
   FETCH_ISSUES_LIMIT=6 FETCH_ISSUES_PRS_LIMIT=6 \
   bash scripts/fetch-issues.sh "$tmp/cap-pr-refuse.json" >/dev/null 2>"$tmp/cap-err"; then
  bad "REGCAP.3 a sweep at the pull cap was accepted"
else
  status=$?
  if [ "$status" -eq 1 ] && [ ! -f "$tmp/cap-pr-refuse.json" ] \
     && grep -q "returned 6 pulls at the 6 cap" "$tmp/cap-err"; then
    ok "REGCAP.3 a sweep at the pull cap refuses naming the cap and writes no registry"
  else
    bad "REGCAP.3 exit $status, err '$(cat "$tmp/cap-err")' or wrote output"
  fi
fi

echo "fetch_issues_transform: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
