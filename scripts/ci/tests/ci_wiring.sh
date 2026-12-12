#!/usr/bin/env bash
# @verify=ciwire.1 checks-fast runs the skill contract and the guard fixtures
# @verify=ciwire2.1 checks-fast runs the extended fixtures (the bounded wait and the review)
# @verify=pubconc.1 the publish job carries its own concurrency group, keyed on the sha
# @verify=pubconc.2 the edited workflow is still actionlint-clean
# @verify=pubconc.3 no other job carries a concurrency key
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

# #2086: the service-image publish must not be replaceable by a later push. The workflow-level
# group is one per ref, and `cancel-in-progress: false` only protects a RUNNING run -- a PENDING
# one in the same group is replaced by design (measured 2026-12-10: two main publishes cancelled,
# the commits' images never built). The publish job therefore owns a group keyed on the ref, the
# sha AND the row's image, so a later push can replace neither a running nor a pending publish
# of any single image. #2303: the row key is `matrix.image`, not `matrix.package` — three
# research rows and two media rows share a package (measured 2026-12-11, run 48864673091).
publish_block="$(awk '/^  publish-service-images:/{f=1;next} f&&/^  [A-Za-z0-9_-]+:$/{exit} f' \
  .github/workflows/ci-public.yml)"
grep -qx '    concurrency:' <<<"$publish_block" \
  || { echo "FAIL: publish-service-images carries no job-level concurrency"; fail=1; }
grep -qx '      group: publish-${{ github.ref }}-${{ github.sha }}-${{ matrix.image }}' <<<"$publish_block" \
  || { echo "FAIL: the publish group does not name github.sha and a unique row field"; fail=1; }
grep -qx '      cancel-in-progress: false' <<<"$publish_block" \
  || { echo "FAIL: the publish group does not disable cancelling"; fail=1; }
# Either the per-sha group exists, or a later edit reintroduced the replaceable shape somewhere else.
[ "$(grep -cE '^    concurrency:$' .github/workflows/ci-public.yml)" -eq 1 ] \
  || { echo "FAIL: more than one job declares a concurrency block"; fail=1; }
[ "$fail" -eq 0 ] || exit 1

if command -v actionlint >/dev/null 2>&1; then
  actionlint .github/workflows/ci-public.yml || fail=1
else
  echo "actionlint absent in this environment; the preflight workflow runs it"
fi

python3 -I scripts/check-skills.py --check || fail=1
python3 -I .claude/hooks/tests/test-guards.py > /tmp/ci-wiring-guards.out 2>&1 \
  || { cat /tmp/ci-wiring-guards.out; fail=1; }
tail -1 /tmp/ci-wiring-guards.out
rm -f /tmp/ci-wiring-guards.out

[ "$fail" -eq 0 ] || exit 1
echo "ci_wiring: OK"
