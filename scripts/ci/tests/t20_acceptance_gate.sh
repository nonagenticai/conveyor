#!/usr/bin/env bash
# The T20 acceptance scenarios' executable verifications.
#
#   @verify=T20M.1  the manifest parses and every gate check resolves
#   @verify=T20M.2  the chart-projections group is declared and its state recorded
#   @verify=T20M.3  the escalation group is declared and its state recorded
#   @verify=T20M.4  the one-accountable group is declared and its state recorded
#   @verify=T20M.5  the sole-holder group is declared and its state recorded
#   @verify=T20M.6  the benefit-accountable-seat group is declared and its state recorded
#   @verify=T20M.7  the generator writes the record from the manifest
#
# Each check asserts what this unit actually delivers: the manifest row exists with its
# runnable command, and the generator's record carries the group's state at the head — a
# measured pass, or the exact NOT-RUN with its reason. The behavioural green itself is the
# group command's result in the record (and, where a Rust toolchain is permitted, the PR's
# ci-public run), never a claim this script makes.
#
# Usage: bash scripts/ci/tests/t20_acceptance_gate.sh manifest|record|group <name>
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

mode="${1:-}"

case "$mode" in
  manifest)
    python3 -I - <<'PY'
import tomllib
d = tomllib.load(open("acceptance/programme/T20.toml", "rb"))
ids = {c["id"] for c in d["check"]}
missing = [g for g in d["project"]["gate_checks"] if g not in ids]
groups = {
    "T20-chart-projections", "T20-escalation", "T20-one-accountable",
    "T20-sole-holder", "T20-benefit-accountable-seat",
}
assert not missing, missing
assert groups <= ids, groups - ids
row = [c for c in d["check"] if c["id"] == "T20-project"][0]
assert row.get("status") == "active", row
print("PASS T20M.1: manifest parses, %d checks, every gate check resolves" % len(ids))
PY
    ;;
  group)
    group="${2:-}"
    case "$group" in
      chart-projections) check_id="T20-chart-projections"; tag="T20M.2" ;;
      escalation) check_id="T20-escalation"; tag="T20M.3" ;;
      one-accountable) check_id="T20-one-accountable"; tag="T20M.4" ;;
      sole-holder) check_id="T20-sole-holder"; tag="T20M.5" ;;
      benefit-accountable-seat) check_id="T20-benefit-accountable-seat"; tag="T20M.6" ;;
      *)
        echo "usage: $0 group chart-projections|escalation|one-accountable|sole-holder|benefit-accountable-seat" >&2
        exit 2
        ;;
    esac
    python3 -I - "$group" "$check_id" "$tag" <<'PY'
import json
import sys
import tomllib

group, check_id, tag = sys.argv[1:4]
d = tomllib.load(open("acceptance/programme/T20.toml", "rb"))
rows = [c for c in d["check"] if c["id"] == check_id]
assert len(rows) == 1, "manifest row missing for %s" % check_id
want = "bash scripts/ci/tests/t20_behavioural.sh %s" % group
assert rows[0].get("command") == want, rows[0].get("command")
evidence = json.load(open("docs/evidence/rework/T20.json"))
record = [c for c in evidence["checks"] if c["id"] == check_id]
assert len(record) == 1, "record row missing for %s" % check_id
row = record[0]
if row.get("result") == "pass":
    state = "pass (%s)" % row.get("detail", "exit 0")
else:
    detail = str(row.get("detail", ""))
    assert detail.startswith("exit 3:") and "NOT-RUN" in detail, detail
    state = "exact NOT-RUN (%s)" % detail
print("PASS %s: %s declared with its runnable command; recorded state=%s" % (tag, check_id, state))
PY
    ;;
  record)
    python3 -I - <<'PY'
import json
e = json.load(open("docs/evidence/rework/T20.json"))
assert e["schema"] == "project-acceptance/v1", e.get("schema")
assert e["manifest"] == "acceptance/programme/T20.toml", e.get("manifest")
want = {
    "T20-chart-projections", "T20-escalation", "T20-one-accountable",
    "T20-sole-holder", "T20-benefit-accountable-seat",
}
ids = {c["id"] for c in e["checks"]}
assert want <= ids, want - ids
not_run = 0
for c in e["checks"]:
    if c["id"] not in want:
        continue
    if c.get("result") == "pass":
        continue
    assert "NOT-RUN" in str(c.get("detail", "")), c
    not_run += 1
print(
    "PASS T20M.7: the generator's bytes name the manifest; %d pass, %d exact NOT-RUN, verdict %s"
    % (len(want) - not_run, not_run, e["verdict"])
)
PY
    ;;
  *)
    echo "usage: $0 manifest|record|group <name>" >&2
    exit 2
    ;;
esac
