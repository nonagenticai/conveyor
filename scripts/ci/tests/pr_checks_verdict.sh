#!/usr/bin/env bash
# pr_checks_verdict.sh — offline fixtures for the pull-request half of the required `checks`
# context (#4353): an `edited` run may be green only on a commit whose real suite passed, and a
# contract broken by a body edit blocks whichever run reports last.
#
# Each case runs the step's own `run:` block, extracted from ci-public.yml, against a stub `gh`
# that serves a small run/job table. No network.
set -euo pipefail
cd "$(dirname "$0")/../../.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail=0
mkdir -p "$tmp/bin"

python3 - "$tmp/step.sh" <<'PY'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
checks = text.split("\n  checks:\n", 1)[1].split("\n  merge-verdict:\n", 1)[0]


def step(name: str) -> str:
    assert checks.count(f"      - name: {name}\n") == 1, f"expected one step: {name}"
    return re.split(r"\n      - ", checks.split(f"      - name: {name}\n", 1)[1])[0]


suite = step("the gates for this event passed")
verdict = step("the PR contract holds, and a body edit stands on a passed suite")
want = {
    "the suite step must be skipped on a body edit":
        "if: ${{ !(github.event_name == 'pull_request' && github.event.action == 'edited') }}" in suite,
    "the verdict step must run on every pull_request, even after a red suite":
        "if: ${{ always() && github.event_name == 'pull_request' }}" in verdict,
    "the verdict step must not be allowed to fail": "continue-on-error" not in checks,
    "the verdict must be read on the PR head":
        "HEAD_SHA: ${{ github.event.pull_request.head.sha }}" in verdict,
}
needs = re.search(r"^    needs: \[(.*)\]$", checks, re.M).group(1).split(", ")
for name in ("secret-scan", "image", "service-image", "checks-fast", "no-private-refs"):
    want[f"checks must need the required context {name}"] = name in needs
# #4626: branch-model is no required context, so `checks` must carry its verdict.
want["checks must need branch-model"] = "branch-model" in needs
job_if = re.search(r"(?ms)^  branch-model:\n.*?^    if: (.*?)$", text).group(1)
for side, prefixes in (("base", ("project/", "tranche/")), ("head", ("wp/", "project/", "tranche/"))):
    for prefix in prefixes:
        want[f"branch-model must run for {side} {prefix}"] = (
            f"startsWith(github.event.pull_request.{side}.ref, '{prefix}')" in job_if)
bad = [k for k, v in want.items() if not v]
if bad:
    sys.exit("FAIL: " + "; ".join(bad))
block = []
for line in verdict.split("        run: |\n", 1)[1].splitlines():
    if line.strip() and not line.startswith("          "):
        break
    block.append(line[10:])
Path(sys.argv[1]).write_text("\n".join(block) + "\n", encoding="utf-8")
print("ok: the checks job wires the suite step and the pull-request verdict step")
PY

# The stub applies the caller's real --jq filter, so a wrong field name fails here too.
cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
[ "$1 $2" = "api --paginate" ] && [ "$4" = "--jq" ] || { echo "stub gh: $*" >&2; exit 2; }
if [ -n "${STUB_DOWN:-}" ]; then echo "HTTP 502" >&2; exit 1; fi
state="$FIX"
# A second listing of the runs reads the later snapshot, when the case has one.
case "$3" in
  *"/workflows/ci-public.yml/runs?head_sha=headsha&event=pull_request&"*)
    n=$(cat "$FIX.calls" 2>/dev/null || echo 0); echo $((n + 1)) > "$FIX.calls"
    if [ "$n" -gt 0 ] && [ -f "$FIX.later" ]; then cp "$FIX.later" "$FIX"; fi
    jq '{workflow_runs: .}' "$state" | jq -c "$5" ;;
  */actions/runs/*/jobs*)
    id="${3#*/actions/runs/}"; id="${id%%/*}"
    jq --argjson id "$id" '{jobs: (.[] | select(.id == $id) | .jobs)}' "$state" | jq -c "$5" ;;
  *) echo "stub gh: unhandled $3" >&2; exit 2 ;;
esac
STUB
chmod +x "$tmp/bin/gh"

# table <file> <run>... where <run> is a python expression over the helpers below.
table() {
  python3 - "$@" <<'PY'
import json
import sys

STEP = "the gates for this event passed"


def j(name, conclusion, at="10:00", steps=None):
    done = conclusion is not None
    return {"name": name, "status": "completed" if done else "in_progress", "conclusion": conclusion,
            "created_at": f"2026-12-28T{at}:00Z", "started_at": f"2026-12-28T{at}:00Z",
            "steps": steps or []}


def run(id, jobs, conclusion="success"):
    return {"id": id, "status": "completed" if conclusion else "in_progress",
            "conclusion": conclusion, "jobs": jobs}


def suite(id=1, contract="success", at="10:00", gates="success", shard="success", image="success",
          conclusion="success", model="skipped"):
    jobs = [j("classify", "success"), j("policy", "success"), j("pr-contract", contract, at),
            j("checks-shard (1)", shard), j("image", image), j("lean-model", "skipped"),
            j("branch-model", model)]
    if gates != "absent":
        jobs.append(j("checks", None if conclusion is None else conclusion, "10:40",
                      [{"name": STEP, "status": "completed" if gates else "in_progress",
                        "conclusion": gates}]))
    return run(id, jobs, conclusion)


def edit(id, contract="success", at="11:00", conclusion="success"):
    return run(id, [j("classify", "success"), j("pr-contract", contract, at), j("policy", "skipped"),
                    j("checks-shard", "skipped"), j("image", "skipped"),
                    j("checks", conclusion, at, [{"name": STEP, "status": "completed",
                                                  "conclusion": "skipped"}])], conclusion)


json.dump([eval(expr) for expr in sys.argv[2:]], open(sys.argv[1], "w"))
PY
}

# expect <rc> <name> <text> <action> <run id> <own contract result> <run>...
expect() {
  local want=$1 name=$2 text=$3 action=$4 id=$5 contract=$6 out rc=0
  shift 6
  rm -f "$tmp/fix.calls"
  table "$tmp/fix" "$@"
  out=$(PATH="$tmp/bin:$PATH" FIX="$tmp/fix" REPO=o/r HEAD_SHA=headsha RUN_ID="$id" \
    PR_CONTRACT_RESULT="$contract" EVENT_ACTION="$action" PR_CHECKS_RETRY_DELAY=0 \
    HEAD_REF="${HEAD:-issue/1-x}" BASE_REF="${BASE:-main}" BRANCH_MODEL_RESULT="${MODEL:-skipped}" \
    bash "$tmp/step-fast.sh" 2>&1) || rc=$?
  if [ "$rc" -ne "$want" ] || [[ "$out" != *"$text"* ]]; then
    echo "FAIL: $name: exit $rc (want $want), text '$text' in: $out"
    fail=1
  else
    echo "ok: $name"
  fi
  rm -f "$tmp/fix.later"
}
# The production wait is bounded in minutes; the fixture keeps the block and shortens the wait.
grep -q -- '--wait 150$' "$tmp/step.sh" || { echo "FAIL: the verdict step lost its bounded wait"; exit 1; }
sed 's/--wait 150$/--wait 0.3 --interval 0.05/' "$tmp/step.sh" > "$tmp/step-fast.sh"

# ── an edited run against each state of the suite ────────────────────────────────────────────
expect 0 "edited: suite passed is green" "suite run 1" edited 9 success "suite()" "edit(9, conclusion=None)"
expect 1 "edited: a failed shard is red" "checks-shard (1)=failure" edited 9 success \
  "suite(shard='failure', gates='failure', conclusion='failure')" "edit(9, conclusion=None)"
expect 1 "edited: a failed gate step is red" "finished failure" edited 9 success \
  "suite(gates='failure', conclusion='failure')" "edit(9, conclusion=None)"
expect 1 "edited: a failed required image is red though the gates passed" "image=failure" edited 9 success \
  "suite(image='failure', conclusion='failure')" "edit(9, conclusion=None)"
expect 1 "edited: a running suite is red and names the suite" "still running: checks-shard (1)" edited 9 success \
  "suite(shard=None, gates='absent', conclusion=None)" "edit(9, conclusion=None)"
expect 1 "edited: a missing suite is red" "no suite run exists" edited 9 success "edit(9, conclusion=None)"
expect 1 "edited: a cancelled job is red" "checks-shard (1)=cancelled" edited 9 success \
  "suite(shard='cancelled', conclusion='cancelled')" "edit(9, conclusion=None)"
expect 1 "edited: a run cancelled before any job is red" "finished cancelled" edited 9 success \
  "run(1, [], 'cancelled')" "edit(9, conclusion=None)"
expect 1 "edited: a suite whose classify failed is red, not taken for an edit" "classify=failure" edited 9 success \
  "suite()" "run(2, [j('classify','failure'), j('policy','skipped')], 'failure')" "edit(9, conclusion=None)"
expect 1 "edited: an earlier green edit is not a suite" "no suite run exists" edited 9 success \
  "edit(5)" "edit(9, conclusion=None)"
expect 1 "edited: the newest suite decides, not an older green one" "suite run 2" edited 9 success \
  "suite(1)" "suite(2, shard='failure', gates='failure', conclusion='failure')" "edit(9, conclusion=None)"

# A suite with only its own `checks` outstanding is waited for, briefly.
table "$tmp/fix.later" "suite()" "edit(9, conclusion=None)"
expect 0 "edited: a suite that settles during the wait is green" "passed" edited 9 success \
  "suite(gates='absent', conclusion=None)" "edit(9, conclusion=None)"
expect 1 "edited: a suite that never settles is red after the wait" "has not reported its verdict" edited 9 success \
  "suite(gates='absent', conclusion=None)" "edit(9, conclusion=None)"

# ── the contract after an edit ───────────────────────────────────────────────────────────────
expect 1 "edited: a bad contract blocks after a green suite" "pr-contract finished 'failure'" edited 9 failure \
  "suite()" "edit(9, 'failure', conclusion=None)"
expect 0 "edited: repairing the body after that is green without a new suite" "holds" edited 10 success \
  "suite()" "edit(9, 'failure', '11:00', 'failure')" "edit(10, at='11:10', conclusion=None)"
expect 0 "edited: a suite red only for its contract heals with the body" "holds" edited 9 success \
  "suite(contract='failure', conclusion='failure')" "edit(9, conclusion=None)"
expect 1 "edited: a skipped or cancelled contract is no verdict" "pr-contract finished 'cancelled'" edited 9 cancelled \
  "suite()" "edit(9, 'cancelled', conclusion=None)"
expect 0 "suite: an unedited PR is green" "holds" synchronize 1 success "suite(conclusion=None)"
expect 1 "suite: its own bad contract is red" "pr-contract finished 'failure'" synchronize 1 failure \
  "suite(contract='failure', conclusion=None)"
expect 1 "suite: a body broken while it ran is red" "newer body edit (run 9)" synchronize 1 success \
  "suite(conclusion=None)" "edit(9, 'failure', '10:20', 'failure')"
expect 0 "suite: a body repaired while it ran is green" "holds" synchronize 1 failure \
  "suite(contract='failure', conclusion=None)" "edit(9, at='10:20', conclusion='failure')"
expect 1 "suite: an edit still being judged is not green" "still judging a newer body edit" synchronize 1 success \
  "suite(conclusion=None)" "edit(9, None, '10:20', None)"
expect 0 "suite: a rerun that read the body after the edit uses its own verdict" "holds" synchronize 1 success \
  "suite(at='12:00', conclusion=None)" "edit(9, 'failure', '10:20', 'failure')"

# ── a project or tranche PR needs a branch-model that ran and passed (#4626) ─────────────────────
HEAD=project/T1 BASE=tranche/1-x MODEL=success \
  expect 0 "project PR: a passed branch-model is green" "holds" synchronize 1 success "suite(model='success', conclusion=None)"
for model in skipped failure cancelled; do
  for way in "project/T1 tranche/1-x" "tranche/1-x main" "wp/T1-11111111-x project/T1" "issue/1-x tranche/1-x"; do
    HEAD="${way% *}" BASE="${way#* }" MODEL="$model" \
      expect 1 "$way: branch-model '$model' is red" "branch-model finished '$model'" synchronize 1 success "suite(conclusion=None)"
  done
done
MODEL=failure expect 1 "ordinary PR: a branch-model that ran and failed is red" "branch-model finished 'failure'" \
  synchronize 1 success "suite(conclusion=None)"
HEAD=project/T1 BASE=tranche/1-x expect 0 "edited project PR: the suite's own branch-model passed" "holds" edited 9 success \
  "suite(model='success')" "edit(9, conclusion=None)"
HEAD=project/T1 BASE=tranche/1-x expect 1 "edited into the hierarchy: the suite never ran branch-model" "branch-model finished 'skipped'" \
  edited 9 success "suite()" "edit(9, conclusion=None)"

# ── an unreadable API is red in both modes ───────────────────────────────────────────────────
export STUB_DOWN=1
expect 2 "edited: an unreadable API is red" "HTTP 502" edited 9 success "suite()"
expect 2 "suite: an unreadable API is red" "HTTP 502" synchronize 1 success "suite()"
unset STUB_DOWN

if [ "$fail" -ne 0 ]; then
  echo "pr_checks_verdict: FAILED"
  exit 1
fi
echo "pr_checks_verdict: all fixtures passed"
