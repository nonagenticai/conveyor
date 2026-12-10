#!/usr/bin/env bash
# @verify=ciwire.1 checks-fast runs the skill contract and the guard fixtures
# @verify=ciwire2.1 checks-fast runs the extended fixtures (the bounded wait and the review)
#
# Before #2032 both controls ran only inside a local gate a session can skip: no workflow
# referenced `check-skills.py` or `test-guards.py`. This fixture asserts the workflow carries both
# commands AND that the same two commands exit 0 in this checkout -- the pair is the point.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
grep -q 'python3 -I scripts/check-skills.py --check' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run check-skills in a CI step"; fail=1; }
grep -q 'python3 -I .claude/hooks/tests/test-guards.py' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the guard fixtures in a CI step"; fail=1; }
# #2048: the bounded wait and the command review are extended fixtures too. Their own checks-fast
# steps run them (so a green fast path is their exit 0); this asserts the workflow still carries
# both, beside the two controls above.
grep -q 'bash scripts/ci/tests/pr_state.sh' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the pr_state fixtures in a CI step"; fail=1; }
grep -q 'bash scripts/ci/tests/session_review.sh' .github/workflows/ci-public.yml \
  || { echo "FAIL: ci-public.yml does not run the session-review fixtures in a CI step"; fail=1; }
[ "$fail" -eq 0 ] || exit 1

python3 -I scripts/check-skills.py --check || fail=1
python3 -I .claude/hooks/tests/test-guards.py > /tmp/ci-wiring-guards.out 2>&1 \
  || { cat /tmp/ci-wiring-guards.out; fail=1; }
tail -1 /tmp/ci-wiring-guards.out
rm -f /tmp/ci-wiring-guards.out

[ "$fail" -eq 0 ] || exit 1
echo "ci_wiring: OK"
