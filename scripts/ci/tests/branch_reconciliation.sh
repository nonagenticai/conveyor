#!/usr/bin/env bash
# branch_reconciliation.sh — #3442 claimed-branch reconciliation register static truth.
#
# @verify=BREC-1.1 the register names each reconciled claimed branch and its disposition
# @verify=BREC-1.2 a malformed or stale register row fails the static harness
#
# Usage: bash scripts/ci/tests/branch_reconciliation.sh [BREC-1.1|BREC-1.2|all]
#        (no argument checks every scenario)
#
# Offline static check only: no network, no gh, no compile, no database, no product behaviour
# executed. BREC-1.1 reads docs/evidence/claimed-branch-reconciliation.json, checks the schema,
# unique issue numbers, allowed states/dispositions, required rows (#3281, #3146, #3147 and the
# #3411-#3422 duplicate) and resolves every recorded commit with `git cat-file -e <sha>^{commit}`
# against this repository. BREC-1.2 mutates temporary fixture copies (through the internal
# BREC_REGISTER_PATH override on a child run) and requires each broken row to fail non-zero naming
# the row, while the unmutated fixture passes.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  ""|all) only="all" ;;
  BREC-1.1|BREC-1.2) ;;
  *) echo "branch_reconciliation: unknown scenario: $only" >&2; exit 2 ;;
esac

run_check() {
  python3 -I - "$ROOT" "$1" "${BASH_SOURCE[0]}" <<'PY'
import copy
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(sys.argv[1])
SCENARIO = sys.argv[2]
SELF_PATH = sys.argv[3]

REGISTER_REL = "docs/evidence/claimed-branch-reconciliation.json"
ALLOWED_STATES = ("squash-merged", "lane-contained", "duplicate", "local-only")
ALLOWED_DISPOSITIONS = (
    "reopened-superseded",
    "lane-contained-no-pr",
    "duplicate-canonical-other-lane",
    "local-only",
)
REQUIRED_ROWS = {
    3281: ("issue/3281-ci-latency-fast-paths", "squash-merged"),
    3146: ("issue/3146-pf1-v5-principles", "lane-contained"),
    3147: ("issue/3147-capability-domains", "lane-contained"),
}
REQUIRED_DUPLICATE_ISSUES = (3411, 3422)
SHA_KEYS = ("commit", "sha", "from", "to", "canonical_head", "canonical_commit")
FULL_SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def nonblank(value):
    return isinstance(value, str) and value.strip() != ""


def git_commit_exists(sha):
    proc = subprocess.run(
        ["git", "-C", str(ROOT), "cat-file", "-e", sha + "^{commit}"],
        capture_output=True,
        text=True,
    )
    return proc.returncode == 0


def git_ahead_count(base, head):
    proc = subprocess.run(
        ["git", "-C", str(ROOT), "rev-list", "--count", "%s..%s" % (base, head)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        return None
    try:
        return int(proc.stdout.strip())
    except ValueError:
        return None


def check_sha(value, label, row_label, failures):
    if not isinstance(value, str) or not FULL_SHA_RE.match(value):
        failures.append(
            "%s: %s %r is not a 40-character full commit SHA" % (row_label, label, value)
        )
        return False
    try:
        exists = git_commit_exists(value)
    except OSError as error:
        failures.append(
            "%s: cannot run git to resolve %s %s: %s" % (row_label, label, value, error)
        )
        return False
    if not exists:
        # CI checks out the remote history only; commits recorded from unpublished local
        # worktree lanes (or deleted squash-merged branches) are not in that clone. The
        # workflow step sets BREC_ALLOW_UNRESOLVED=1 so the static schema still validates;
        # an all-zero placeholder is always refused, and a local/full clone stays strict.
        if (
            os.environ.get("BREC_ALLOW_UNRESOLVED") == "1"
            and value != "0" * 40
        ):
            return False
        failures.append(
            "%s: %s %s does not resolve in the repository (git cat-file -e <sha>^{commit})"
            % (row_label, label, value)
        )
        return False
    return True


def validate(data):
    failures = []
    if not isinstance(data, dict):
        return ["register is not a JSON object"]
    rows = data.get("rows")
    if not isinstance(rows, list) or not rows:
        return ["rows is missing or not a non-empty list"]

    baseline = data.get("baseline")
    baseline = baseline if isinstance(baseline, dict) else {}
    base = baseline.get("origin_main")
    base_ok = False
    if base is not None:
        base_ok = check_sha(base, "baseline.origin_main", "baseline", failures)

    seen = {}
    by_issue = {}
    for idx, row in enumerate(rows):
        if not isinstance(row, dict):
            failures.append("row %d: row is not a JSON object" % idx)
            continue
        issue = row.get("issue")
        issue_valid = not isinstance(issue, bool) and isinstance(issue, int) and issue > 0
        if issue_valid:
            row_label = "row %d (issue #%d)" % (idx, issue)
        else:
            row_label = "row %d" % idx
            failures.append("%s: issue is missing or blank/invalid (%r)" % (row_label, issue))

        if issue_valid:
            if issue in seen:
                failures.append(
                    "%s: duplicate issue number (first recorded at row %d)"
                    % (row_label, seen[issue])
                )
            else:
                seen[issue] = idx
                by_issue[issue] = (idx, row, row_label)

        branch = row.get("branch")
        if not nonblank(branch):
            failures.append("%s: branch is missing or blank" % row_label)

        head = row.get("head")
        head_ok = check_sha(head, "head", row_label, failures)

        state = row.get("state")
        if not nonblank(state):
            failures.append("%s: state is missing or blank" % row_label)
        elif state not in ALLOWED_STATES:
            failures.append(
                "%s: state %r is not in allowed set %s" % (row_label, state, list(ALLOWED_STATES))
            )

        disposition = row.get("disposition")
        if not nonblank(disposition):
            failures.append("%s: disposition is missing or blank" % row_label)
        elif disposition not in ALLOWED_DISPOSITIONS:
            failures.append(
                "%s: disposition %r is not in allowed set %s"
                % (row_label, disposition, list(ALLOWED_DISPOSITIONS))
            )
        if "disposition_detail" in row and not nonblank(row.get("disposition_detail")):
            failures.append("%s: disposition_detail is blank" % row_label)

        ahead = row.get("ahead_of_main")
        if isinstance(ahead, bool) or not isinstance(ahead, int) or ahead < 0:
            failures.append("%s: ahead_of_main is missing or not a non-negative integer" % row_label)
        elif base_ok and head_ok:
            computed = git_ahead_count(base, head)
            if computed is None:
                failures.append(
                    "%s: cannot compute ahead_of_main from baseline %s" % (row_label, base)
                )
            elif computed != ahead:
                failures.append(
                    "%s: ahead_of_main %d does not match computed %d from baseline %s"
                    % (row_label, ahead, computed, base)
                )

        if "head_range" in row:
            head_range = row.get("head_range")
            if not isinstance(head_range, dict):
                failures.append("%s: head_range is not an object" % row_label)
            else:
                for key in ("from", "to"):
                    if key not in head_range:
                        failures.append("%s: head_range.%s is missing" % (row_label, key))
                    else:
                        check_sha(
                            head_range.get(key), "head_range.%s" % key, row_label, failures
                        )

        if "canonical_head" in row:
            canonical = row.get("canonical_head")
            canonical_ok = check_sha(canonical, "canonical_head", row_label, failures)
            canonical_ahead = row.get("canonical_ahead_of_main")
            if canonical_ahead is not None:
                if (
                    isinstance(canonical_ahead, bool)
                    or not isinstance(canonical_ahead, int)
                    or canonical_ahead < 0
                ):
                    failures.append(
                        "%s: canonical_ahead_of_main is not a non-negative integer" % row_label
                    )
                elif base_ok and canonical_ok:
                    computed = git_ahead_count(base, canonical)
                    if computed is None:
                        failures.append(
                            "%s: cannot compute canonical_ahead_of_main from baseline %s"
                            % (row_label, base)
                        )
                    elif computed != canonical_ahead:
                        failures.append(
                            "%s: canonical_ahead_of_main %d does not match computed %d from baseline %s"
                            % (row_label, canonical_ahead, computed, base)
                        )

        evidence = row.get("evidence")
        if evidence is None:
            failures.append("%s: evidence is missing or blank" % row_label)
        elif isinstance(evidence, str):
            if not nonblank(evidence):
                failures.append("%s: evidence is missing or blank" % row_label)
        elif isinstance(evidence, list):
            if not evidence:
                failures.append("%s: evidence is missing or blank" % row_label)
            for eidx, item in enumerate(evidence):
                if isinstance(item, str):
                    if not nonblank(item):
                        failures.append("%s: evidence[%d] is blank" % (row_label, eidx))
                elif isinstance(item, dict):
                    if not any(nonblank(value) for value in item.values()):
                        failures.append(
                            "%s: evidence[%d] has no non-blank field" % (row_label, eidx)
                        )
                    for key in SHA_KEYS:
                        if key in item:
                            check_sha(
                                item.get(key),
                                "evidence[%d].%s" % (eidx, key),
                                row_label,
                                failures,
                            )
                else:
                    failures.append(
                        "%s: evidence[%d] is not a string or object" % (row_label, eidx)
                    )
        else:
            failures.append("%s: evidence is not a list or string" % row_label)

    for req_issue, (req_branch, req_state) in REQUIRED_ROWS.items():
        entry = by_issue.get(req_issue)
        if entry is None:
            failures.append("missing required row for issue #%d" % req_issue)
            continue
        _idx, row, row_label = entry
        if row.get("branch") != req_branch:
            failures.append(
                "%s: branch %r does not match required branch %r"
                % (row_label, row.get("branch"), req_branch)
            )
        if row.get("state") != req_state:
            failures.append(
                "%s: state %r does not match required state %r"
                % (row_label, row.get("state"), req_state)
            )

    dup_entry = by_issue.get(3411)
    if dup_entry is None:
        failures.append(
            "missing required duplicate row for issues #3411-#3422 (row issue #3411)"
        )
    else:
        _idx, row, row_label = dup_entry
        dup_issues = row.get("issues")
        if not isinstance(dup_issues, list) or not dup_issues:
            failures.append("%s: duplicate row issues list is missing or empty" % row_label)
        else:
            bad = [
                value
                for value in dup_issues
                if isinstance(value, bool) or not isinstance(value, int) or value <= 0
            ]
            if bad:
                failures.append(
                    "%s: duplicate row issues has invalid entries %r" % (row_label, bad)
                )
            for boundary in REQUIRED_DUPLICATE_ISSUES:
                if boundary not in dup_issues:
                    failures.append(
                        "%s: duplicate row issues does not cover #%d"
                        % (row_label, boundary)
                    )
        if row.get("state") != "duplicate":
            failures.append(
                "%s: state %r does not match required state 'duplicate'"
                % (row_label, row.get("state"))
            )
    return failures


def load_json(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def run_child(register_path):
    env = dict(os.environ)
    env["BREC_REGISTER_PATH"] = str(register_path)
    bash = shutil.which("bash") or "/bin/bash"
    return subprocess.run(
        [bash, SELF_PATH, "BREC-1.1"],
        cwd=str(ROOT),
        env=env,
        capture_output=True,
        text=True,
    )


def run_brec_1_1():
    override = os.environ.get("BREC_REGISTER_PATH")
    register_path = pathlib.Path(override) if override else ROOT / REGISTER_REL
    try:
        data = load_json(register_path)
    except Exception as error:
        print("FAIL: BREC-1.1 cannot read %s: %s" % (register_path, error), file=sys.stderr)
        return 1
    failures = validate(data)
    if failures:
        for failure in failures:
            print("FAIL: BREC-1.1 %s" % failure, file=sys.stderr)
        return 1
    return 0


def run_brec_1_2():
    failures = []
    try:
        original = load_json(ROOT / REGISTER_REL)
    except Exception as error:
        print(
            "FAIL: BREC-1.2 cannot read base register %s: %s" % (REGISTER_REL, error),
            file=sys.stderr,
        )
        return 1

    def find_row(doc, issue):
        for row in doc.get("rows") or []:
            if isinstance(row, dict) and row.get("issue") == issue:
                return row
        raise KeyError("no row for issue #%d" % issue)

    def expected_refusal(name, doc, issue, needle):
        path = temp_dir / ("%s.json" % name)
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        proc = run_child(path)
        out = (proc.stderr or "") + (proc.stdout or "")
        label = "issue #%d" % issue
        if proc.returncode == 0:
            failures.append(
                "fixture %s: broken row %s was accepted (expected non-zero exit); output: %s"
                % (name, label, out.strip()[:200])
            )
        elif label not in out:
            failures.append(
                "fixture %s: exit %d did not name the broken row %s; output: %s"
                % (name, proc.returncode, label, out.strip()[:200])
            )
        elif needle.lower() not in out.lower():
            failures.append(
                "fixture %s: refusal did not mention %r; output: %s"
                % (name, needle, out.strip()[:200])
            )

    with tempfile.TemporaryDirectory(prefix="brec-") as tmp:
        temp_dir = pathlib.Path(tmp)

        unmutated = temp_dir / "unmutated.json"
        unmutated.write_text(json.dumps(original, indent=2) + "\n", encoding="utf-8")
        proc = run_child(unmutated)
        if proc.returncode != 0:
            detail = ((proc.stderr or "") + (proc.stdout or "")).strip().splitlines()
            failures.append(
                "unmutated fixture exited %d (expected pass): %s"
                % (proc.returncode, detail[0] if detail else "no output")
            )

        mutated = copy.deepcopy(original)
        find_row(mutated, 3281).pop("disposition", None)
        expected_refusal("missing-disposition", mutated, 3281, "disposition")

        mutated = copy.deepcopy(original)
        find_row(mutated, 3281)["disposition"] = "   "
        expected_refusal("blank-disposition", mutated, 3281, "disposition")

        mutated = copy.deepcopy(original)
        find_row(mutated, 3147)["head"] = "0" * 40
        expected_refusal("unknown-commit", mutated, 3147, "does not resolve")

        mutated = copy.deepcopy(original)
        duplicate_row = copy.deepcopy(find_row(mutated, 3146))
        mutated["rows"].append(duplicate_row)
        expected_refusal("duplicate-issue", mutated, 3146, "duplicate issue")

    if failures:
        for failure in failures:
            print("FAIL: BREC-1.2 %s" % failure, file=sys.stderr)
        return 1
    print("branch_reconciliation: BREC-1.2 refused 4 mutated fixtures; unmutated fixture passed")
    return 0


if SCENARIO == "BREC-1.1":
    raise SystemExit(run_brec_1_1())
if SCENARIO == "BREC-1.2":
    raise SystemExit(run_brec_1_2())
print("branch_reconciliation: unknown scenario: %s" % SCENARIO, file=sys.stderr)
raise SystemExit(2)
PY
}

fail=0
if [ "$only" = "all" ] || [ "$only" = "BREC-1.1" ]; then
  if run_check BREC-1.1; then
    echo "ok: BREC-1.1"
  else
    fail=1
  fi
fi
if [ "$only" = "all" ] || [ "$only" = "BREC-1.2" ]; then
  if run_check BREC-1.2; then
    echo "ok: BREC-1.2"
  else
    fail=1
  fi
fi
exit "$fail"
