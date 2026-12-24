#!/usr/bin/env bash
# Fetch the GitHub issue registry the design site publishes.
#
# The conveyor never calls GitHub at runtime. This script is run before a snapshot/publish and
# its output is committed beside the snapshot; `conveyor snapshot` reads it and never touches
# the network. The `issue-registry` workflow (.github/workflows/issue-registry.yml) runs it on a
# schedule, on every push to `main` and on issue changes, and lands the result through one
# auto-merged refresh pull request (#3041); run it by hand only to reproduce a failure or to
# refresh before a publish.
#
# ⛔ PUBLIC-SAFE BY CONSTRUCTION. The registry is published on a public site, so it carries the
# number, a redacted title, the state, the labels, the URL and — for a `unit` issue only — a
# fixed-vocabulary readiness summary derived by `scripts/ci/issue_contract.py`. Issue BODIES and
# AUTHOR LOGINS are never written; titles pass the same redaction as the snapshot (home paths,
# emails, credential-shaped strings, IPs).
#
# The `body` field is requested from `gh issue list` solely to derive the readiness counts and is
# dropped before the registry is written.
#
# Usage: scripts/fetch-issues.sh [out]
#   out defaults to docs/design/data/issues.json
#   CONVEYOR_TENANT names the tenant the registry belongs to (default: nonagentic) and is
#   written to the file's `provenance` block, so a snapshot can never relabel another tenant's
#   registry by carrying a wrong image.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:-$root/docs/design/data/issues.json}"
mkdir -p "$(dirname "$out")"

tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT
# Every issue, not the newest page: the design pack's coverage record and the linked-issues view
# name old closed units (S02's #2 among them), and a 500-row page silently dropped them once the
# repository passed 500 issues — measured 2026-11-30, when the live publish reddened
# `check-coverage.cjs --self-test` with "S02 unit #2 is not in issues.json".
gh issue list \
  --state all \
  --limit 2000 \
  --json number,title,state,labels,url,updatedAt,body \
  > "$tmp"

python3 - "$tmp" "$out" "$root" <<'PY'
import datetime
import json
import os
import re
import sys

src, dst, root = sys.argv[1], sys.argv[2], sys.argv[3]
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


rows = []
for issue in json.load(open(src, encoding="utf-8")):
    labels = [
        {"name": label["name"], "color": label.get("color", "")}
        for label in issue.get("labels", [])
    ]
    row = {
        "number": issue["number"],
        "title": clean(issue["title"]),
        "state": issue["state"],
        "url": issue["url"],
        "updatedAt": issue.get("updatedAt"),
        "labels": labels,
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
