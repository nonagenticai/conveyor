#!/usr/bin/env bash
# Fixture matrix for the PR-body delivery contract: a complete body passes; a DoD table missing
# one issue `@verify` row fails and names it; a linked issue created before the contract is
# skipped, not reddened; a PR that names no unit issue is not applicable; and (#1475) every
# `@verify` id binds a test in the tree (or a cited successful run) while a DoD row carries a
# command, a passing result and a SHA the PR carries (its head or any commit on it).
# No network, no git, no clock: the workflow's live half is the run on the pull request.
#
# @verify=DORGATE.4 the PR contract refuses an unready linked unit (`unit_dor_unmet`) and
#   an unfilled PR DoD cell (`unit_dod_unfilled`), and grandfathers a pre-gate unit
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# Hermetic fixture: the checker reads the Actions event payload (GITHUB_EVENT_PATH) in CI for
# the live PR metadata and the open-PR list; a fixture run must not inherit the runner's event.
unset GITHUB_EVENT_PATH

P="python3 scripts/ci/pr_contract.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The fixture tree: a test file carrying the ids the PR fixtures cite, plus the head SHA they
# name. The tree is passed explicitly so the matrix never reads this checkout's own tests.
T="$tmp/tree"
mkdir -p "$T/scripts/ci/tests"
cat >"$T/scripts/ci/tests/fixture_ids.sh" <<'EOF'
#!/usr/bin/env bash
# The fixture ids the PR-body matrix binds.
# @verify=P1.1
# @verify=P1.2
EOF

C() {
  local pr="$1" issue="$2" num="${3:-1233}" created="${4:-2026-12-02}" tree="${5:-$T}"
  $P --pr-body "$pr" --issue-body "$issue" --issue-number "$num" \
    --issue-created "$created" --tree "$tree" --head-sha abc1234
}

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
if out=$(C "$pr" "$issue" 2>&1); then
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
out=$(C "$pr" "$issue" 2>&1) || rc=$?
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
out=$(C "$legacy_pr" "$legacy_issue" 930 2026-11-30 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"before the PR contract"* ]]; then
  ok "P1.3 a legacy issue is skipped and stated"
else
  bad "P1.3 expected exit 0 stating the legacy date, got exit $rc: $out"
fi

# B1 — the exact template headings pass (the PR template's shape).
pr="$tmp/b1-exact.md"
write_pr "$pr"
if out=$(C "$pr" "$issue" 2>&1); then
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
if out=$(C "$pr" "$issue" 2>&1); then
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
out=$(C "$pr" "$issue" 2>&1) || rc=$?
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
out=$(C "$pr" "$issue" 2>&1) || rc=$?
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
out=$(C "$pr" "$issue" 2>&1) || rc=$?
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
out=$(C "$pr" "$issue" 2>&1) || rc=$?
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
if out=$(C "$pr" "$issue" 2>&1); then
  ok "B7 the PR DoR table is read as the six criteria"
else
  bad "B7 the PR DoR table was refused: $out"
fi

# ── #1475 PC.1/PC.2 — the id binds a test in the tree, or the contract refuses it ──────────
pc_issue="$tmp/pc-issue.md"
cat >"$pc_issue" <<'EOF'
## Goal
The id binds an executed test.

## User story
As a delivery session, I want the id bound, so that the scenario names an executed test.

## Parts and acceptance criteria

### P1 — the resolver

@verify=CI-x1
Scenario: the id is bound
  Given a scenario tagged CI-x1 and no test in the tree carrying CI-x1
  When the PR contract reads the PR body
  Then the contract refuses and names CI-x1
EOF
pc_pr="$tmp/pc-pr.md"
cat >"$pc_pr" <<'EOF'
Closes #1233

## What
The id resolution.

## User story
As a delivery session, I want the id bound, so that the scenario names an executed test.

## Acceptance criteria

@verify=CI-x1
Scenario: the id is bound
  Given a scenario tagged CI-x1 and no test in the tree carrying CI-x1
  When the PR contract reads the PR body
  Then the contract refuses and names CI-x1

## Definition of ready
- [x] **Independent** — no blocked-by
- [x] **Negotiable** — the mechanism is settled at delivery
- [x] **Valuable** — the story's so that: the id names an executed test
- [x] **Estimable** — baseline main@abc1234 and one file
- [x] **Small** — one issue, one PR
- [x] **Testable** — the scenario is bound to its test

## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |
EOF

empty_tree="$tmp/empty-tree"
mkdir -p "$empty_tree/scripts/ci/tests"
: >"$empty_tree/scripts/ci/tests/other_test.sh"
rc=0
out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$empty_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"CI-x1"* ]]; then
  ok "PC.1 an unbound verify id is refused and named"
else
  bad "PC.1 expected exit 1 naming CI-x1, got exit $rc: $out"
fi

# PC.1b — a prose mention of the id is not a binding: only the `@verify` tag binds.
prose_tree="$tmp/prose-tree"
mkdir -p "$prose_tree/scripts/ci/tests"
printf '# CI-x1 is discussed here but no test tags it\n' >"$prose_tree/scripts/ci/tests/test_prose.sh"
rc=0
out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$prose_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"CI-x1"* ]]; then
  ok "PC.1b a prose mention without the @verify tag does not bind"
else
  bad "PC.1b expected exit 1 naming CI-x1, got exit $rc: $out"
fi

bound_tree="$tmp/bound-tree"
mkdir -p "$bound_tree/scripts/ci/tests"
printf '# @verify=CI-x1\n' >"$bound_tree/scripts/ci/tests/fixture_ids.sh"
if out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$bound_tree" 2>&1); then
  ok "PC.2 a bound verify id passes"
else
  bad "PC.2 a bound verify id was refused: $out"
fi

# PC.2a — the tag is the binding: a second file that only mentions the id in prose is not an
# ambiguous binding, so the tagged test alone resolves it.
tagged_tree="$tmp/tagged-tree"
mkdir -p "$tagged_tree/scripts/ci/tests"
printf '# @verify=CI-x1\n' >"$tagged_tree/scripts/ci/tests/test_tagged.sh"
printf '# CI-x1 is discussed here in prose\n' >"$tagged_tree/scripts/ci/tests/test_prose.sh"
if out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$tagged_tree" 2>&1); then
  ok "PC.2a the tagged test resolves the id; a prose mention elsewhere is not ambiguous"
else
  bad "PC.2a a tagged id was refused because prose mentioned it: $out"
fi

# The recorded-run escape hatch: a cited successful run satisfies an unbound id.
run_pr="$tmp/pc-run-pr.md"
python3 - "$pc_pr" "$run_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
citation = "Recorded run: https://github.com/nonagenticai/conveyor/actions/runs/123456\n\n"
text = text.replace("Closes #1233\n", "Closes #1233\n\n" + citation, 1)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
runs_fixture="$tmp/runs.json"
printf '{"123456": "success"}\n' >"$runs_fixture"
rc=0
out=$($P --pr-body "$run_pr" --issue-body "$pc_issue" --issue-number 1233 \
  --issue-created 2026-12-02 --tree "$empty_tree" --head-sha abc1234 \
  --runs "$runs_fixture" 2>&1) || rc=$?
if [ "$rc" -eq 0 ]; then
  ok "PC.2b a cited successful recorded run satisfies an unbound id"
else
  bad "PC.2b a successful recorded run was refused: $out"
fi

# An ambiguous id (two distinct test files) is refused.
ambiguous_tree="$tmp/ambiguous-tree"
mkdir -p "$ambiguous_tree/scripts/ci/tests"
printf '# @verify=CI-x1\n' >"$ambiguous_tree/scripts/ci/tests/one_test.sh"
printf '# @verify=CI-x1\n' >"$ambiguous_tree/scripts/ci/tests/two_test.sh"
rc=0
out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$ambiguous_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"CI-x1"* ]]; then
  ok "PC.2c an ambiguous id is refused and named"
else
  bad "PC.2c expected exit 1 naming CI-x1, got exit $rc: $out"
fi

# ── #1475 PC.3/PC.4 — a DoD row carries a resolvable result ───────────────────────────────
bare_pr="$tmp/pc-bare-pr.md"
python3 - "$pc_pr" "$bare_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
text = text.replace(
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |",
    "| CI-x1 | done | done | done |",
)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
rc=0
out=$(C "$bare_pr" "$pc_issue" 1233 2026-12-02 "$bound_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"CI-x1"* ]] \
    && [[ "$out" == *"a command"* ]] && [[ "$out" == *"a passing result"* ]] \
    && [[ "$out" == *"the PR head SHA"* ]]; then
  ok "PC.3 a bare DoD cell is refused and names every missing evidence part"
else
  bad "PC.3 expected exit 1 naming CI-x1 and the missing parts, got exit $rc: $out"
fi

resolvable_pr="$tmp/pc-resolvable-pr.md"
python3 - "$pc_pr" "$resolvable_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
text = text.replace(
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |",
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` exit 0 abc1234 |",
)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
if out=$(C "$resolvable_pr" "$pc_issue" 1233 2026-12-02 "$bound_tree" 2>&1); then
  ok "PC.4 a row naming its command, result and the head SHA passes"
else
  bad "PC.4 a resolvable row was refused: $out"
fi

# PC.4b — command and result without the head SHA: the evidence rule table refuses the row and
# names the missing part, so a row can never pass on a result it did not record at this head.
no_sha_pr="$tmp/pc-no-sha-pr.md"
python3 - "$pc_pr" "$no_sha_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
text = text.replace(
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |",
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | deadbee |",
)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
rc=0
out=$(C "$no_sha_pr" "$pc_issue" 1233 2026-12-02 "$bound_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"the PR head SHA"* ]] && [[ "$out" == *"CI-x1"* ]]; then
  ok "PC.4b a row without the PR head SHA is refused and names it"
else
  bad "PC.4b expected exit 1 naming the head SHA and CI-x1, got exit $rc: $out"
fi

# PC.4c/PC.4d — a DoD row may name ANY commit the PR carries, not only its head.
# @verify=ci-throughput.1
# @verify=ci-throughput.2 The evidence
# records when it was produced; a later push that did not change the tested code must not
# invalidate it. A SHA outside the PR's commits still fails, so a foreign citation cannot pass.
C2() {
  local pr="$1" issue="$2" shas="$3"
  $P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 \
    --issue-created 2026-12-02 --tree "$bound_tree" --head-sha abc1234 \
    --commit-shas "$shas"
}

commits="$tmp/pc-commits.txt"
printf 'abc1234\nbeef00100\nc0ffee1\n' >"$commits"

earlier_pr="$tmp/pc-earlier-sha-pr.md"
python3 - "$pc_pr" "$earlier_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
text = text.replace(
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |",
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | beef0010 |",
)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
if out=$(C2 "$earlier_pr" "$pc_issue" "$commits" 2>&1); then
  ok "PC.4c a row naming an earlier commit on the PR passes"
else
  bad "PC.4c an earlier-commit row was refused: $out"
fi

foreign_pr="$tmp/pc-foreign-sha-pr.md"
python3 - "$pc_pr" "$foreign_pr" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
text = text.replace(
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | abc1234 |",
    "| CI-x1 | `bash scripts/ci/tests/fixture_ids.sh` | exit 0 | cafef00 |",
)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
rc=0
out=$(C2 "$foreign_pr" "$pc_issue" "$commits" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"the PR head SHA"* ]] && [[ "$out" == *"CI-x1"* ]]; then
  ok "PC.4d a row naming a SHA outside the PR's commits is refused"
else
  bad "PC.4d expected exit 1 naming the SHA gap and CI-x1, got exit $rc: $out"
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

# #1434: the job's body source is the API at job time, never the frozen event payload. The two
# ids below bind THIS file (exactly one test) for the delivery issue's two scenario ids, so the
# contract's binding rule is evidenced by a real assertion, not prose.
# @verify=PRLIVE.1
# @verify=PRLIVE.2
workflow=".github/workflows/ci-public.yml"
if grep -qF 'gh api "repos/${REPO}/pulls/${PR_NUMBER}" --jq .body' "$workflow" \
  && ! grep -qF 'github.event.pull_request.body' "$workflow"; then
  ok "the pr-contract job reads the live PR body from the API, not the event payload"
else
  bad "the pr-contract job does not read the live PR body from the API"
fi

# T1/T2 — a `.cjs` design-pack proof under docs/design/scripts binds its id; the same id in a
# non-test file does not (#1930, live case #1916).
# @verify=cjs-binding.1 the executed .cjs design proof binds its id
# @verify=cjs-binding.2 the prose mention in a non-test file is not a binding
design_issue="$tmp/design-issue.md"
cat >"$design_issue" <<'EOF'
## Goal
One design-pack scenario, bound by its executed proof.

## User story
As a maintainer, I want the browser proof checked, so that the gate is evidenced.

## Parts and acceptance criteria

### P1 — the surface

@verify=cjs-binding.1
Scenario: the proof binds
  Given a tree with an executed proof
  When the contract runs
  Then the id binds

## Definition of ready
- [x] **Independent** — one script under docs/design/scripts
- [x] **Negotiable** — the outcome is fixed; the tag placement is settled at delivery
- [x] **Valuable** — the gate is evidenced without a fabricated tag
- [x] **Estimable** — baseline main@28449e8e and one script
- [x] **Small** — one script, one PR
- [x] **Testable** — the fixture matrix runs the binding

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| cjs-binding.1 | to fill | `bash scripts/ci/tests/pr_contract.sh` |
EOF

design_pr="$tmp/design-pr.md"
cat >"$design_pr" <<'EOF'
Closes #1930

## User story
As a maintainer, I want the browser proof checked, so that the gate is evidenced.

## Acceptance criteria

```gherkin
@verify=cjs-binding.1
Scenario: the proof binds
  Given a tree with an executed proof
  When the contract runs
  Then the id binds
```

## Definition of ready
- [x] **Independent** — one script under docs/design/scripts, no blocked-by
- [x] **Negotiable** — the outcome is fixed; the tag placement is settled at delivery
- [x] **Valuable** — the gate is evidenced without a fabricated tag
- [x] **Estimable** — baseline main@28449e8e and one script
- [x] **Small** — one script, one PR
- [x] **Testable** — the fixture matrix runs the binding

## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| cjs-binding.1 | `node docs/design/scripts/check-foo.cjs` | pass | abc1234 |
EOF

tree="$tmp/tree"
mkdir -p "$tree/docs/design/scripts"
printf '%s\n' '// @verify=cjs-binding.1' >"$tree/docs/design/scripts/check-foo.cjs"
if out=$($P --pr-body "$design_pr" --issue-body "$design_issue" --issue-number 1930 \
        --issue-created 2026-12-02 --tree "$tree" --head-sha abc1234 2>&1); then
  ok "T1 an executed .cjs design proof binds its id"
else
  bad "T1 the executed .cjs proof was refused: $out"
fi

prose_tree="$tmp/prose-tree"
mkdir -p "$prose_tree/docs/design/scripts"
printf '%s\n' 'the proof mentions @verify=cjs-binding.1 in prose' >"$prose_tree/docs/design/scripts/notes.txt"
rc=0
out=$($P --pr-body "$design_pr" --issue-body "$design_issue" --issue-number 1930 \
        --issue-created 2026-12-02 --tree "$prose_tree" --head-sha abc1234 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"cjs-binding.1"* ]]; then
  ok "T2 a prose mention in a non-test file is still not a binding"
else
  bad "T2 expected exit 1 naming cjs-binding.1, got exit $rc: $out"
fi

# T3 — a tag inside a proof's fixture STRING is data, not a declaration: a checker carrying
# `@verify=SPEC.1` in its own fixtures would make SPEC.1 ambiguous with its real test file.
fixture_tree="$tmp/fixture-tree"
mkdir -p "$fixture_tree/docs/design/scripts"
printf '%s\n' 'const spec = "@verify=cjs-binding.1";' >"$fixture_tree/docs/design/scripts/check-bar.cjs"
rc=0
out=$($P --pr-body "$design_pr" --issue-body "$design_issue" --issue-number 1930 \
        --issue-created 2026-12-02 --tree "$fixture_tree" --head-sha abc1234 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"cjs-binding.1"* ]]; then
  ok "T3 a tag inside a proof's fixture string is not a declaration"
else
  bad "T3 expected exit 1 naming cjs-binding.1, got exit $rc: $out"
fi

# ── #1990 PCART.1/PCART.2 — a build artefact under a test directory never binds an id ────────
# @verify=PCART.1 a .pyc under tests/__pycache__ does not bind the id
# @verify=PCART.2 the verdict with the artefact equals the clean-tree verdict
# Measured 2026-12-09 on the #1942 lane (PR #1973): after a test run left
# tests/__pycache__/*.pyc beside the source, its compiled docstring bound RENDERKEY.1 a second
# time and the local check reported "the tag appears in 2" — an ambiguity CI (a clean checkout)
# cannot see. The source test binds the id; the artefact beside it must not.
artefact_tree="$tmp/artefact-tree"
mkdir -p "$artefact_tree/scripts/ci/tests/__pycache__"
printf '# @verify=CI-x1\n' >"$artefact_tree/scripts/ci/tests/fixture_ids.sh"
printf '# @verify=CI-x1\n' >"$artefact_tree/scripts/ci/tests/__pycache__/fixture_ids.cpython-315.pyc"
rc=0
out=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$artefact_tree" 2>&1) || rc=$?
if [ "$rc" -eq 0 ]; then
  ok "PCART.1 a .pyc artefact under tests/__pycache__ does not bind the id"
else
  bad "PCART.1 the artefact bound the id (a phantom ambiguity): $out"
fi

# The same tree with the artefact removed reports the same verdict, so the artefact changes none.
rm -rf "$artefact_tree/scripts/ci/tests/__pycache__"
rc=0
out_clean=$(C "$pc_pr" "$pc_issue" 1233 2026-12-02 "$artefact_tree" 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [ "$out_clean" = "$out" ]; then
  ok "PCART.2 the verdict with the artefact equals the clean-tree verdict"
else
  bad "PCART.2 the artefact changed the verdict (exit $rc): $out_clean"
fi

# ── #2054 PC.9 — the binding must come from this change ───────────────────────────────────
# The tree is `$T` (scripts/ci/tests/fixture_ids.sh tags P1.1 and P1.2). `CC` passes the pull
# request's changed files explicitly, the way the CI job does.
CC() {
  local pr="$1" issue="$2" changed="$3" tree="${4:-$T}"
  $P --pr-body "$pr" --issue-body "$issue" --issue-number 1233 \
    --issue-created 2026-12-02 --tree "$tree" --head-sha abc1234 \
    --changed-files "$changed"
}

# @verify=PRCB.1.2 — a unique binding inside the changed files passes.
changed="$tmp/changed-9a.txt"
printf 'scripts/ci/tests/fixture_ids.sh\n' >"$changed"
if out=$(CC "$pr" "$issue" "$changed" 2>&1); then
  ok "PC.9a an id tagged in a changed test binds"
else
  bad "PC.9a a changed-file binding was refused: $out"
fi

# @verify=PRCB.1.1 — a lone tag in a file the PR does not change is refused, naming the path.
changed="$tmp/changed-9b.txt"
printf 'apps/web/src/app.rs\n' >"$changed"
rc=0
out=$(CC "$pr" "$issue" "$changed" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"scripts/ci/tests/fixture_ids.sh"* ]] \
    && [[ "$out" == *"does not change"* ]] && [[ "$out" == *"P1.1"* ]] \
    && [[ "$out" == *"P1.2"* ]]; then
  ok "PC.9b a lone tag in a file this PR does not change is refused and named"
else
  bad "PC.9b expected exit 1 naming the unchanged path, got exit $rc: $out"
fi

# @verify=PRCB.1.3 — two changed files tagging the id are a tie, and both are named.
changed="$tmp/changed-9c.txt"
printf 'scripts/ci/tests/fixture_ids.sh\n' >"$changed"
tie_tree="$tmp/tie-tree"
mkdir -p "$tie_tree/scripts/ci/tests"
printf '# @verify=P1.1\n# @verify=P1.2\n' >"$tie_tree/scripts/ci/tests/one_test.sh"
printf '# @verify=P1.1\n# @verify=P1.2\n' >"$tie_tree/scripts/ci/tests/two_test.sh"
printf 'scripts/ci/tests/one_test.sh\nscripts/ci/tests/two_test.sh\n' >"$changed"
rc=0
out=$(CC "$pr" "$issue" "$changed" "$tie_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"among the files this pull request changes"* ]] \
    && [[ "$out" == *"one_test.sh"* ]] && [[ "$out" == *"two_test.sh"* ]]; then
  ok "PC.9c a tie inside the changed files is refused and names both"
else
  bad "PC.9c expected exit 1 naming both changed files, got exit $rc: $out"
fi

# @verify=PRCB.1.4 — a unique changed binding wins over a duplicate elsewhere in the tree.
changed="$tmp/changed-9d.txt"
printf 'scripts/ci/tests/fixture_ids.sh\n' >"$changed"
dup_tree="$tmp/dup-tree"
mkdir -p "$dup_tree/scripts/ci/tests"
printf '# @verify=P1.1\n# @verify=P1.2\n' >"$dup_tree/scripts/ci/tests/fixture_ids.sh"
printf '# @verify=P1.1\n# @verify=P1.2\n' >"$dup_tree/scripts/ci/tests/other_test.sh"
if out=$(CC "$pr" "$issue" "$changed" "$dup_tree" 2>&1); then
  ok "PC.9d a unique changed binding wins over a duplicate elsewhere"
else
  bad "PC.9d a changed binding was refused because another file also tags it: $out"
fi

# @verify=PRCB.1.5 — an unchanged binding passes on a cited successful recorded run.
changed="$tmp/changed-9e.txt"
printf 'apps/web/src/app.rs\n' >"$changed"
run_pr_2054="$tmp/pc9-run-pr.md"
python3 - "$pr" "$run_pr_2054" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
citation = "Recorded run: https://github.com/nonagenticai/conveyor/actions/runs/123456\n\n"
text = text.replace("Closes #1233\n", "Closes #1233\n\n" + citation, 1)
open(sys.argv[2], "w", encoding="utf-8").write(text)
PY
rc=0
out=$($P --pr-body "$run_pr_2054" --issue-body "$issue" --issue-number 1233 \
  --issue-created 2026-12-02 --tree "$T" --head-sha abc1234 \
  --changed-files "$changed" --runs "$runs_fixture" 2>&1) || rc=$?
if [ "$rc" -eq 0 ]; then
  ok "PC.9e an unchanged binding passes on a cited successful recorded run"
else
  bad "PC.9e a recorded-run proof was refused: $out"
fi

# ── #2054 PC.10 — the measured false pass: the #2034 shape is refused ─────────────────────
# @verify=PRCB.2.1 — no DoD row may bind to an unrelated, unchanged spec.
# Issue #2034's generic ids were tagged only in crates/walk-game/e2e/board.spec.ts, an
# unrelated file the PR changed nothing in; the gate certified two DoD rows (PR #2050).
replay_tree="$tmp/replay-tree"
mkdir -p "$replay_tree/crates/walk-game/e2e"
printf '// @verify=P1.1\n// @verify=P1.2\n' >"$replay_tree/crates/walk-game/e2e/board.spec.ts"
changed="$tmp/changed-10.txt"
printf 'apps/inference-router/src/router/messages.rs\n' >"$changed"
rc=0
out=$(CC "$pr" "$issue" "$changed" "$replay_tree" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"crates/walk-game/e2e/board.spec.ts"* ]] \
    && [[ "$out" == *"P1.1"* ]] && [[ "$out" == *"P1.2"* ]]; then
  ok "PC.10 the #2034 shape is refused: no DoD row bound to an unrelated unchanged spec"
else
  bad "PC.10 the measured false pass survived, exit $rc: $out"
fi

# ── #2054 PC.11 — the CI job hands the gate the PR's own file list ────────────────────────
# Without this the strict rule is dormant in exactly the environment that certifies merges.
# @verify=PRCB.2.2
job=$(sed -n '/^  pr-contract:/,/^  [a-z-]*:$/p' .github/workflows/ci-public.yml)
if [[ "$job" == *'scripts/ci/pr_facts.py --repo "$REPO" --pr "$PR_NUMBER"'* ]] \
    && [[ "$job" == *'pr_contract.py \
            --facts "$RUNNER_TEMP/pr-facts.json"'* ]] \
    && grep -q 'pulls/{number}/files' scripts/ci/pr_facts.py; then
  ok "PC.11 the pr-contract job passes the pull request's own file list"
else
  bad "PC.11 the pr-contract job does not pass the changed files: the strict rule is dormant in CI"
fi

# DORGATE.4 — the already-ready rule at the merge gate (#2472). Forward-only from 2026-12-14:
# the same fixture issue, which carries no `## Definition of ready`/`## Definition of done`, is
# refused on/after that date and passes before it.
pr="$tmp/complete.md"
write_pr "$pr"
rc=0
out=$(C "$pr" "$issue" 1233 2026-12-14 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_dor_unmet"* ]]; then
  ok "DORGATE.4a a unit created on/after the gate date is refused unit_dor_unmet"
else
  bad "DORGATE.4a expected exit 1 naming unit_dor_unmet, got exit $rc: $out"
fi
if out=$(C "$pr" "$issue" 1233 2026-12-13 2>&1); then
  ok "DORGATE.4b the same unit created before the gate date passes (forward-only)"
else
  bad "DORGATE.4b a pre-gate unit was refused: $out"
fi

# DORGATE.4c — an unfilled DoD evidence cell on the PR body is refused where it can be judged
# (`unit_dod_unfilled`); the issue body may still carry the placeholder at authoring time.
pr="$tmp/complete.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import re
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
out=$(C "$pr" "$issue" 1233 2026-12-14 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_dod_unfilled"* ]]; then
  ok "DORGATE.4c an unfilled PR DoD cell is refused unit_dod_unfilled"
else
  bad "DORGATE.4c expected exit 1 naming unit_dod_unfilled, got exit $rc: $out"
fi

# BIND.1 — #3008: LIVE.1 and LIVE.2 bind exactly one test file each in the real tree, so
# verify_resolution_gaps does not refuse them as ambiguous for #3001/#2785.
# @verify=BIND.1
rc=0
out=$(python3 - <<'PY'
import pathlib
import sys

sys.path.insert(0, "scripts/ci")
import pr_contract

bindings = pr_contract.verify_bindings(pathlib.Path("."))
want = {
    "LIVE.1": ("scripts/ci/tests/agent_wiring.sh",),
    "LIVE.2": ("scripts/ci/tests/coding_live_proof.sh",),
}
gaps = [f"{k} binds {bindings.get(k, ())} not {v}" for k, v in want.items() if bindings.get(k) != v]
if gaps:
    print("; ".join(gaps))
    sys.exit(1)
print(
    "ok: BIND.1 LIVE.1 binds only scripts/ci/tests/agent_wiring.sh "
    "and LIVE.2 only scripts/ci/tests/coding_live_proof.sh"
)
PY
) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == "ok: BIND.1"* ]]; then
  echo "$out"
else
  bad "BIND.1 live-proof verify ids are not uniquely bound: $out"
fi

# ── #3561 PRC.1.1 — a closing-reference line after the story is metadata, not story text ─────
# @verify=PRC.1.1
pr="$tmp/prc11-closes.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
story = "As a delivery session, I want the PR contract checked, so that the standard is evidenced in the work product.\n"
assert story in s
s = s.replace(story, story + "\nCloses #1233.\n", 1)
open(p, "w", encoding="utf-8").write(s)
PY
if out=$(C "$pr" "$issue" 2>&1); then
  ok "PRC.1.1 a Closes line placed after the story is not compared as story text"
else
  bad "PRC.1.1 the closing line after the story was compared as story text: $out"
fi
# Mutation control: a real story change still fails the comparison.
pr="$tmp/prc11-wrong-story.md"
write_pr "$pr"
python3 - "$pr" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
s = s.replace("As a delivery session, I want the PR contract checked,", "As a delivery session, I want something else checked,", 1)
open(p, "w", encoding="utf-8").write(s)
PY
rc=0
out=$(C "$pr" "$issue" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"the PR's \`User story\` does not match the issue's"* ]]; then
  ok "PRC.1.1 mutation: a changed story is still reported as a mismatch"
else
  bad "PRC.1.1 mutation: expected the story mismatch gap, got exit $rc: $out"
fi

# ── #3561 PRC.2.1/2.2 — template DoD Verify column and the Small row ─────────────────────────
# @verify=PRC.2.1
# @verify=PRC.2.2
# A full contract-valid issue at created 2026-12-15 (ROUTE_SINCE): the Verify comparison and
# the filled-evidence rule both apply.
prc_issue="$tmp/prc21-issue.md"
cat >"$prc_issue" <<'EOF'
## Goal
The PR body contract compares the Verify cell.

## Programme
| Field | Value |
|---|---|
| Tranche | pending #1290 — fixture |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — fixture |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Contract | `docs/plans/03-DELIVERY.md` § Issue content contract | main@abc1234 |

## Baseline
- Code: `main@abc1234` · measured 2026-12-24
- Docs: `docs/plans/03-DELIVERY.md`

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 the check | ABSENT | `bash scripts/ci/tests/pr_contract.sh` → not yet |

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

Verify: `bash scripts/ci/tests/pr_contract.sh` — P1.1
Verify: `bash scripts/ci/tests/pr_contract.sh` — P1.2

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3549 | disjoint files | open |

## Definition of ready
- [x] **Independent** — one new file, no blocked-by
- [x] **Negotiable** — the outcome is fixed; the parser shape was settled at delivery
- [x] **Valuable** — the story's so that: the standard is evidenced
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue, one PR
- [x] **Testable** — both scenarios ran through the fixture matrix

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| P1.1 | `bash scripts/ci/tests/pr_contract.sh` pass @ abc1234 | `bash scripts/ci/tests/pr_contract.sh` |
| P1.2 | `bash scripts/ci/tests/pr_contract.sh` pass @ abc1234 | `bash scripts/ci/tests/pr_contract.sh` |
EOF
prc_pr="$tmp/prc21-pr.md"
cat >"$prc_pr" <<'EOF'
Closes #4185

## What
The Verify comparison.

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
| Scenario | Command / test | Result | SHA | Verify |
|---|---|---|---|---|
| P1.1 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 | `bash scripts/ci/tests/pr_contract.sh` |
| P1.2 | `bash scripts/ci/tests/pr_contract.sh` | pass | abc1234 | `bash scripts/ci/tests/pr_contract.sh` |
EOF
if out=$(C "$prc_pr" "$prc_issue" 4185 2026-12-15 2>&1); then
  ok "PRC.2.1 a template-header DoD row compares against its Verify cell"
else
  bad "PRC.2.1 the template-header PR body was refused: $out"
fi
# Old 4-column header (no Verify column): the Result cell ("pass") must NOT be read as the
# Verify command, so no unit_scenario_rewritten gap is emitted.
prc_old="$tmp/prc21-old-header.md"
cat >"$prc_old" <<'EOF'
Closes #4185

## What
The Verify comparison.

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
rc=0
out=$(C "$prc_old" "$prc_issue" 4185 2026-12-15 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" != *"unit_scenario_rewritten"* ]]; then
  ok "PRC.2.1 a header with no Verify column is skipped, never compared against the Result cell"
else
  bad "PRC.2.1 the old-header fixture was compared against the Result cell: exit $rc: $out"
fi
# Mutation control: a wrong Verify cell is still refused as unit_scenario_rewritten.
prc_wrong="$tmp/prc21-wrong-verify.md"
sed 's/| `bash scripts\/ci\/tests\/pr_contract.sh` |$/| `true` |/' "$prc_pr" > "$prc_wrong"
rc=0
out=$(C "$prc_wrong" "$prc_issue" 4185 2026-12-15 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_scenario_rewritten"* ]]; then
  ok "PRC.2.1 a Verify cell that differs from the issue's declared command is refused"
else
  bad "PRC.2.1 a rewritten Verify cell was not refused: exit $rc: $out"
fi

# PRC.2.2 — a template-shaped filled Small row is evidence; the pure restatement is refused, and
# the PR template's own Small placeholder is not the banned restatement phrase.
rc=0
out=$(python3 - <<'PY'
import pathlib
import sys
sys.path.insert(0, "scripts/ci")
import issue_contract as contract

filled = """## Definition of ready
- [x] **Independent** — touches scripts/ci/pr_contract.py; no blocked-by
- [x] **Negotiable** — outcomes fixed; the workflow shape settles at delivery
- [x] **Valuable** — removes the PR-body contract red class on #3558
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue (#3561), one branch, one PR; four parts
- [x] **Testable** — six scenarios run through pr_contract.sh
"""
gaps = contract.invest_gaps(filled, table=True)
if gaps:
    print("filled template-shaped row refused: " + "; ".join(gaps))
    sys.exit(1)

restated = filled.replace(
    "- [x] **Small** — one issue (#3561), one branch, one PR; four parts",
    "- [x] **Small** — one issue, one branch, one PR.",
)
gaps = contract.invest_gaps(restated, table=True)
if not any("Small" in gap and "restatement" in gap for gap in gaps):
    print("pure Small restatement was not refused: " + "; ".join(gaps))
    sys.exit(1)

template = pathlib.Path(".github/pull_request_template.md").read_text(encoding="utf-8")
small = next((line for line in template.splitlines() if "**Small**" in line), "")
if not small:
    print("PR template has no Small row")
    sys.exit(1)
evidence = small.split("—", 1)[1] if "—" in small else small
normalised = contract._normalise_evidence(evidence)
for criterion, phrases in contract.TEMPLATE_DOR_PHRASES:
    if criterion == "Small" and normalised in {contract._normalise_evidence(p) for p in phrases}:
        print(f"the PR template Small placeholder is the banned restatement phrase: {small}")
        sys.exit(1)
print("ok: PRC.2.2 template-shaped Small row is evidence; restatement and banned placeholder refused")
PY
) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == "ok: PRC.2.2"* ]]; then
  echo "$out"
else
  bad "PRC.2.2 Small row / template placeholder check failed: $out"
fi

# ── #3561 PRC.3.1 — a PR body edit re-evaluates pr-contract without cancelling the suite ─────
# @verify=PRC.3.1
rc=0
out=$(python3 - <<'PY'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
lines = text.splitlines()
problems = []

pr_block = text.split("  pull_request:", 1)[1].split("  merge_group:", 1)[0]
m = re.search(r"^    types: (.*)$", pr_block, re.M)
if not m or "edited" not in [t.strip() for t in m.group(1).strip("[]").split(",")]:
    problems.append("pull_request.types does not include edited")

if "cancel-in-progress: ${{ github.event_name == 'pull_request' && github.event.action != 'edited' }}" not in text:
    problems.append("an edited run can still cancel (cancel-in-progress does not exclude edited)")
if "github.event.action == 'edited' && github.run_id || 'pr'" not in text:
    problems.append("an edited run has no separate per-run concurrency group")

jobs_start = next(i for i, line in enumerate(lines) if line.strip() == "jobs:")
job_idx = []
for i, line in enumerate(lines):
    if i > jobs_start:
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            job_idx.append((i, match.group(1)))
unguarded = []
for k, (i, name) in enumerate(job_idx):
    if name in {"classify", "pr-contract", "checks"}:
        continue
    end = job_idx[k + 1][0] if k + 1 < len(job_idx) else len(lines)
    block = lines[i:end]
    cond = next((line for line in block if line.startswith("    if:")), "")
    if "github.event.action != 'edited'" not in cond:
        unguarded.append(name)
if unguarded:
    problems.append("jobs not skipped on a body edit: " + ", ".join(unguarded))

checks_block = text.split("  checks:\n", 1)[1]
if 'EVENT_ACTION: ${{ github.event.action }}' not in checks_block:
    problems.append("the checks aggregate does not read github.event.action")
if "EVENT_ACTION:-" not in checks_block or '"edited"' not in checks_block:
    problems.append("the checks aggregate has no body-edit branch")
if "scripts/ci/pr_checks_verdict.py --mode" not in checks_block:
    problems.append("the checks aggregate does not hold a body edit to the real suite (#4353)")
if "PR_CONTRACT_RESULT" not in checks_block:
    problems.append("the checks aggregate does not read the pr-contract result")
pr_contract_block = text.split("  pr-contract:\n", 1)[1].split("  checks:\n", 1)[0]
if 'scripts/ci/pr_facts.py --repo "$REPO" --pr "$PR_NUMBER"' not in pr_contract_block:
    problems.append("pr-contract no longer reads the live PR body")

if problems:
    print("; ".join(problems))
    sys.exit(1)
print("ok: PRC.3.1 a PR body edit re-runs pr-contract without cancelling the suite and feeds checks")
PY
) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == "ok: PRC.3.1"* ]]; then
  echo "$out"
else
  bad "PRC.3.1 workflow body-edit shape check failed: $out"
fi

# ── #3561 PRC.4.1 — a failing pr-contract publishes its missing list ─────────────────────────
# @verify=PRC.4.1
job_text=$(sed -n '/^  pr-contract:/,/^  checks:/p' .github/workflows/ci-public.yml)
if [[ "$job_text" == *'GITHUB_STEP_SUMMARY'* ]] \
  && [[ "$job_text" == *'::error title=pr-contract::${msg}'* ]] \
  && [[ "$job_text" == *'exit "$rc"'* ]] \
  && [[ "$job_text" == *'out=$(python3 scripts/ci/pr_contract.py'* ]]; then
  ok "PRC.4.1 a failing pr-contract writes the gap list to the step summary and an error annotation"
else
  bad "PRC.4.1 the pr-contract job does not publish the gap list to the step summary + ::error::"
fi

# ── #3561 PRC.4.2 — the local wrapper reports the same gaps without a push ───────────────────
# @verify=PRC.4.2
rc=0
out=$(scripts/ci/pr_body_check.sh 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"ok: PRC.4.2 the local wrapper exits non-zero and prints the same missing list as the checker"* ]]; then
  ok "PRC.4.2 the local wrapper reports the same missing list as the checker (offline fixture)"
else
  bad "PRC.4.2 the wrapper self-test failed: exit $rc: $out"
fi

# ── ADR 0043 PRC.5.1 — a work-package anchor issue is not a unit issue ───────────────────────
# @verify=PRC.5.1
A="$tmp/anchor"
mkdir -p "$A"
cat >>"$T/scripts/ci/tests/fixture_ids.sh" <<'EOF'
# @verify=ANCH.1
EOF
cat >"$A/seq.json" <<'EOF'
{"tranches": [{"id": "tr0", "number": 0, "name": "Tranche 0", "state": "authorised"}],
 "projects": [{"id": "p-remed", "key": "REMED", "status": "active", "meta": {"tranche": 0}}],
 "wbs_nodes": [{"id": "aaaaaaaa-bbbb-5ccc-8ddd-eeeeeeeeeeee", "kind": "work_package", "project_id": "p-remed"}],
 "project_baselines": [{"id": "b1", "project_id": "p-remed", "kind": "scope", "approved_by": "approver", "taken_by": "taker", "snapshot": {"frozen": true, "wbs": [{"id": "aaaaaaaa-bbbb-5ccc-8ddd-eeeeeeeeeeee"}]}}]}
EOF
cat >"$A/issue.md" <<'EOF'
## Work-package anchor (ADR 0043)

This issue is the work-package anchor for wp:aaaaaaaa-bbbb-5ccc-8ddd-eeeeeeeeeeee.

## Programme

| Field | Value |
|---|---|
| Project | REMED |
| Tranche | 0 |
| Work package | wp:aaaaaaaa-bbbb-5ccc-8ddd-eeeeeeeeeeee |
EOF
cat >"$A/pr.md" <<'EOF'
Closes #4260

## User story
As a maintainer, I want the work-package PR contract checked on the PR body, so that the four artefacts live where the delivery is evidenced.

## Acceptance criteria

```gherkin
Feature: a work-package anchor PR carries its own four artefacts

  @verify=ANCH.1
  Scenario: the anchor PR passes on its own body
    Given a work-package anchor issue with no story or Gherkin
    When the PR contract runs on the PR body
    Then it exits 0 on the PR's own story, scenario, INVEST and DoD evidence
```

## Definition of ready

| INVEST | Evidence |
|---|---|
| Independent | one fixture |
| Negotiable | outcome fixed |
| Valuable | anchor PRs are not refused as unready units |
| Estimable | one fixture |
| Small | one fixture |
| Testable | this fixture |

## Definition of done

| Scenario | Command / test | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=ANCH.1` | `bash scripts/ci/tests/fixture_ids.sh ANCH.1` | pass | `abc1234` | `bash scripts/ci/tests/fixture_ids.sh ANCH.1` |
EOF
printf '%s\n' '["work-package", "REMED", "wp:aaaaaaaa-bbbb-5ccc-8ddd-eeeeeeeeeeee"]' >"$A/labels-anchor.json"
printf '%s\n' '["REMED"]' >"$A/labels-unit.json"
printf '%s\n' 'scripts/ci/tests/fixture_ids.sh' >"$A/changed.txt"
rc=0
out=$($P --pr-body "$A/pr.md" --issue-body "$A/issue.md" --issue-number 4260 \
  --issue-created 2026-12-27 --issue-labels "$A/labels-anchor.json" \
  --sequencing-table "$A/seq.json" --tree "$T" --head-sha abc1234 \
  --changed-files "$A/changed.txt" 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"the PR carries the delivery contract for issue #4260"* ]]; then
  ok "PRC.5.1 a work-package anchor issue is not refused as an unready unit; the PR body carries the four artefacts"
else
  bad "PRC.5.1 anchor PR contract: exit $rc: $out"
fi
rc=0
out=$($P --pr-body "$A/pr.md" --issue-body "$A/issue.md" --issue-number 4260 \
  --issue-created 2026-12-27 --issue-labels "$A/labels-unit.json" \
  --sequencing-table "$A/seq.json" --tree "$T" --head-sha abc1234 \
  --changed-files "$A/changed.txt" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_dor_unmet"* ]]; then
  ok "PRC.5.1 a linked issue without the work-package label still gets the issue-body DoR gate"
else
  bad "PRC.5.1 non-anchor issue should fail unit_dor_unmet: exit $rc: $out"
fi

if [ "$fail" -ne 0 ]; then
  echo "pr_contract: FAILED"
  exit 1
fi
echo "pr_contract: all fixtures passed"
