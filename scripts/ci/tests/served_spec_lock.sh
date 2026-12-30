#!/usr/bin/env bash
# served_spec_lock.sh — the fixture for the served-spec lock writer (#2201).
#
#   bash scripts/ci/tests/served_spec_lock.sh
#
# @verify=LOCKW.1  a stale lock is refused and the changed/added/removed operation is named
#                  (delegated to `served-spec-lock.sh --self-test`, which drives a stub binary).
# @verify=LOCKW.2  `checks-lint` calls the shared script and carries no inline lock command; the
#                  stale-lock artifact is uploaded; both local gates call the same script; the
#                  fixture is in the design-pack list (one source, CI and local).
# @verify=LOCKW.3  the command writes from a provided binary and invokes no compiler.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

pass=0
fail=0
ok() { pass=$((pass + 1)); }
bad() { fail=$((fail + 1)); echo "FAIL [$1]"; }

# LOCKW.1 / LOCKW.3: the command's own fixture proves the refusal, the write and the no-compile.
if bash scripts/ci/served-spec-lock.sh --self-test; then
  ok
else
  bad "the script self-test did not pass (a current lock must pass and a stale one must be refused)"
fi

# LOCKW.2: the lint job (read by the required `checks`) calls the shared script, not an inline command.
# The end sentinel is the next job's header, not the old standalone `dco:` job: #2470 (the CI
# consolidation) moved dco into the `policy` job, and a missing sentinel captures to EOF — a path
# whose size makes `printf … | grep -q` take SIGPIPE under `pipefail` and read as a false miss.
job="$(awk '/^  checks-lint:/{f=1; next} f && /^  [A-Za-z0-9_-]+:$/ {exit} f' .github/workflows/ci-public.yml)"
if [ -n "$job" ]; then ok; else bad "the checks-lint job was not found in ci-public.yml"; fi

if printf '%s\n' "$job" | grep -q 'scripts/ci/served-spec-lock.sh'; then
  ok
else
  bad "checks-lint does not call the shared script"
fi

code="$(printf '%s\n' "$job" | grep -vE '^[[:space:]]*#')"
case "$code" in
  *--check-lock* | *--write-lock*) bad "checks-lint carries an inline lock command, not the shared script" ;;
  *) ok ;;
esac

if printf '%s\n' "$job" | grep -q 'name: served-spec-lock'; then
  ok
else
  bad "checks-lint does not upload the regenerated lock as the served-spec-lock artifact"
fi
if printf '%s\n' "$job" | grep -q 'upload-artifact'; then
  ok
else
  bad "checks-lint has no upload-artifact step"
fi

# LOCKW.2: one source — the full gate calls the same file, and the fixture is in the list. The
# diff-scoped gate compiles nothing, so it says the lock is not proved there.
if grep -q 'scripts/ci/served-spec-lock.sh' scripts/ci/gate.sh; then
  ok
else
  bad "scripts/ci/gate.sh does not call the shared script"
fi
if grep -q "check 1c: NOT PROVED HERE" scripts/ci/gate-affected.sh; then
  ok
else
  bad "gate-affected.sh does not say the lock is not proved there"
fi
if grep -q 'scripts/ci/tests/served_spec_lock.sh' scripts/ci/design-pack.sh; then
  ok
else
  bad "this fixture is not in the design-pack list"
fi

# LOCKW.3: no compiler invocation on any non-comment line of the command itself.
if grep -vE '^[[:space:]]*#' scripts/ci/served-spec-lock.sh \
    | grep -qE '(^|[^[:alnum:]_])cargo[[:space:]]+(build|run|test|clippy)'; then
  bad "the shared command invokes a compiler"
else
  ok
fi

echo "served_spec_lock test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
