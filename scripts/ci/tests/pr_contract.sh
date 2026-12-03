#!/usr/bin/env bash
# Fixture matrix for the PR-body delivery contract (#1233 P1): a complete body passes; a DoD
# table missing one issue `@verify` row fails and names it; a linked issue created before the
# contract is skipped, not reddened; a PR that names no unit issue is not applicable.
# No network, no git, no clock: the workflow's live half is the run on the pull request.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 scripts/ci/pr_contract.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The linked unit issue: one story, two @verify-tagged scenarios, the DoD table the issue carries.
write_issue() {
  local out="$1"
  cat >"$out" <<'EOF'
## Goal
The PR carries the issue's four artefacts.

## User story
As a delivery session, I want the PR contract checked, so that the standard is evidenced in the work product.

## Parts and acceptance criteria

### P1 — the parser and the check

@verify=P1.1
Scenario: a complete PR body passes
  Given an issue with two @verify ids
  When the check runs
  Then it exits 0

@verify=P1.2
Scenario: a missing scenario row fails
  Given the same issue
  When the check runs
  Then it exits 1 and names P1.2

## Definition of ready
- [x] **Independent** — one new file
- [x] **Negotiable** — the parser shape is settled at delivery
- [x] **Valuable** — removes the self-attestation gap
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue, one PR
- [x] **Testable** — P1.1 runs the fixture matrix

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| P1.1 | to fill | `true` |
| P1.2 | to fill | `true` |
EOF
}

# A complete PR body: story, both scenarios, six INVEST rows, two evidenced DoD rows.
write_pr() {
  local out="$1"
  cat >"$out" <<'EOF'
Closes #1233

## What
The PR body carries the unit's four artefacts.

## User story
As a delivery session, I want the PR contract checked, so that the standard is evidenced in the work product.

## Acceptance criteria

```gherkin
@verify=P1.1
Scenario: a complete PR body passes
  Given an issue with two @verify ids
  When the check runs
  Then it exits 0

@verify=P1.2
Scenario: a missing scenario row fails
  Given the same issue
  When the check runs
  Then it exits 1 and names P1.2
```

## Definition of ready
- [x] **Independent** — one new file, no blocked-by
- [x] **Negotiable** — the outcome is fixed; the parser shape was settled at delivery
- [x] **Valuable** — the story's so that: the standard is evidenced
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue, one PR
- [x] **Testable** — both scenarios ran through the fixture matrix

## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| P1.1 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |
| P1.2 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |
EOF
}

issue="$tmp/issue.md"
write_issue "$issue"

# P1.1 — a complete PR body passes.
pr="$tmp/complete.md"
write_pr "$pr"
if out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1); then
  ok "P1.1 a complete PR body passes"
else
  bad "P1.1 a complete PR body was refused: $out"
fi

# P1.2 — a DoD table with only P1.1 fails, and the report names P1.2.
pr="$tmp/missing-row.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace(
    "| P1.2 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |\n", ""
)
open(path, "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"P1.2"* ]]; then
  ok "P1.2 a missing scenario row fails and names P1.2"
else
  bad "P1.2 expected exit 1 naming P1.2, got exit $rc: $out"
fi

# P1.3 — a linked issue created before 2026-12-02 with no @verify id is skipped, not red.
legacy_issue="$tmp/legacy-issue.md"
cat >"$legacy_issue" <<'EOF'
## Goal
An issue created under the old body shape.

## User story
As a maintainer, I want old issues not re-shaped, so that in-flight work is not reddened.
EOF
legacy_pr="$tmp/legacy-pr.md"
cat >"$legacy_pr" <<'EOF'
Closes #930

## What
A one-line fix of an old unit.
EOF
rc=0
out=$($P --pr-body "$legacy_pr" --issue-body "$legacy_issue" --issue-number 930 --issue-created 2026-11-30 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"before the PR contract"* ]]; then
  ok "P1.3 a legacy issue is skipped and stated"
else
  bad "P1.3 expected exit 0 stating the legacy date, got exit $rc: $out"
fi

# B1 — the exact template headings pass (the PR template's shape).
pr="$tmp/b1-exact.md"
write_pr "$pr"
if out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1); then
  ok "B1 the exact template headings pass"
else
  bad "B1 the exact headings were refused: $out"
fi

# B2 — the natural suffixes name the same sections and parse separately.
pr="$tmp/b2-suffixed.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace("## Acceptance criteria\n", "## Acceptance criteria (Gherkin)\n")
text = text.replace("## Definition of ready\n", "## Definition of Ready — INVEST\n")
text = text.replace("## Definition of done\n", "## Definition of Done — one row per scenario\n")
open(path, "w", encoding="utf-8").write(text)
PY
if out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1); then
  ok "B2 the suffixed headings pass"
else
  bad "B2 the suffixed headings were refused: $out"
fi

# B3 — a shared prefix is not the section.
pr="$tmp/b3-donegal.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace("## Definition of done\n", "## Definition of donegal\n")
open(path, "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"Definition of done"* ]]; then
  ok "B3 a shared prefix is not the DoD section"
else
  bad "B3 expected exit 1 naming the DoD section, got exit $rc: $out"
fi

# B4 — an unfilled DoD evidence cell is still refused.
pr="$tmp/b4-unfilled.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace(
    "| P1.1 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |",
    "| P1.1 | to fill | pass | abc1234 |",
)
open(path, "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"P1.1"* ]]; then
  ok "B4 an unfilled DoD evidence cell is refused"
else
  bad "B4 expected exit 1 naming P1.1, got exit $rc: $out"
fi

# B5 — a suffixed DoR still names a missing INVEST criterion.
pr="$tmp/b5-missing-invest.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace("## Definition of ready\n", "## Definition of Ready — INVEST\n")
text = text.replace("- [x] **Small** — one issue, one PR\n", "")
open(path, "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"Small"* ]]; then
  ok "B5 a suffixed DoR still names the missing Small criterion"
else
  bad "B5 expected exit 1 naming Small, got exit $rc: $out"
fi

# B6 — a later Scenario-evidence table cannot fill a missing DoD row.
pr="$tmp/b6-scenario-evidence.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
text = text.replace("## Definition of done\n", "## Definition of Done — one row per scenario\n")
text = text.replace("| P1.2 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |\n", "")
text += (
    "\n## Scenario evidence\n\n"
    "| Scenario | Command / test | Result | SHA |\n"
    "|---|---|---|---|\n"
    "| P1.1 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |\n"
    "| P1.2 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 |\n"
)
open(path, "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"P1.2"* ]]; then
  ok "B6 a Scenario-evidence row does not fill a missing DoD row"
else
  bad "B6 expected exit 1 naming P1.2, got exit $rc: $out"
fi

# B7 — the PR template's DoR table is read as the six criteria.
pr="$tmp/b7-table-dor.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
old = """## Definition of ready
- [x] **Independent** — one new file, no blocked-by
- [x] **Negotiable** — the outcome is fixed; the parser shape was settled at delivery
- [x] **Valuable** — the story's so that: the standard is evidenced
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue, one PR
- [x] **Testable** — both scenarios ran through the fixture matrix
"""
new = """## Definition of ready
| Criterion | Evidence |
|---|---|
| Independent | one new file, no blocked-by |
| Negotiable | the outcome is fixed; the parser shape was settled at delivery |
| Valuable | the story's so that: the standard is evidenced |
| Estimable | baseline main@abc1234 and four files |
| Small | one issue, one PR |
| Testable | both scenarios ran through the fixture matrix |
"""
if old not in text:
    raise SystemExit("B7 fixture: the DoR block was not found")
open(path, "w", encoding="utf-8").write(text.replace(old, new))
PY
if out=$($P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 --issue-created 2026-12-02 2>&1); then
  ok "B7 the PR DoR table is read as the six criteria"
else
  bad "B7 the PR DoR table was refused: $out"
fi

# A PR naming no issue (a small fix) is not applicable, not red.
small_pr="$tmp/small-fix.md"
cat >"$small_pr" <<'EOF'
## What
Fix a typo in a runbook.
EOF
rc=0
out=$($P --pr-body "$small_pr" --issue-body "$issue" --issue-created 2026-12-02 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"not applicable"* ]]; then
  ok "a PR with no linked issue is not applicable"
else
  bad "a PR with no linked issue expected exit 0 not applicable, got exit $rc: $out"
fi

if [ "$fail" -ne 0 ]; then
  echo "pr_contract: FAILED"
  exit 1
fi
echo "pr_contract: all fixtures passed"
