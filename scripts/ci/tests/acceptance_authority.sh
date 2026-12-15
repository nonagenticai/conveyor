#!/usr/bin/env bash
# Fixture matrix for the acceptance authority unit (conveyor#2686).
#
# @verify=ACC.AUTH.1 the authority read uses the scoped token when the default token is refused
# @verify=ACC.AUTH.2 the workflow mints the ci-bot App token and passes it only as the authority token
# @verify=ACC.AUTH.3 the harness self-test and the acceptance harnesses pass
#
# The live failure (2026-12-15, run 49442792667): the job's github.token answers 403 on the
# rulesets and classic branch-protection reads, so the daily release alarm failed with "no
# required-check authority is readable" every day since the 2026-12-14 move of the required
# contexts into classic protection. The stub below answers 403 for the job token and the
# protection contexts only for the scoped authority token, exactly the live behaviour.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

# ---------------------------------------------------------------- ACC.AUTH.1
if runs ACC.AUTH.1; then
  stub="$(mktemp -d)"
  trap 'rm -rf "$stub"' EXIT
  cat >"$stub/gh" <<'SH'
#!/usr/bin/env bash
# Stub gh: the job token is refused on every authority endpoint; the scoped authority token
# reads the classic branch protection (the rulesets carry no required_status_checks).
if [ "${1:-}" = "api" ]; then
  case "${2:-}" in
    repos/*/rulesets)
      if [ "${GH_TOKEN:-}" = "authority-token" ]; then echo '[]'; exit 0; fi
      ;;
    repos/*/branches/*/protection)
      if [ "${GH_TOKEN:-}" = "authority-token" ]; then
        echo '{"required_status_checks":{"contexts":["checks","design-pack"]}}'
        exit 0
      fi
      ;;
  esac
  echo "gh: Resource not accessible by integration (HTTP 403)" >&2
  exit 1
fi
echo "gh stub: unexpected invocation: $*" >&2
exit 2
SH
  chmod +x "$stub/gh"
  cat >"$stub/read.py" <<'PY'
import importlib.util
import sys

spec = importlib.util.spec_from_file_location("acceptance_under_test", "scripts/acceptance.py")
module = importlib.util.module_from_spec(spec)
sys.modules["acceptance_under_test"] = module
spec.loader.exec_module(module)
try:
    print(" ".join(sorted(module.required_contexts("nonagenticai/conveyor", "main"))))
except RuntimeError as error:
    print(f"ERROR: {error}")
    sys.exit(1)
PY

  with_token="$(GH_TOKEN=job-token ACCEPTANCE_AUTHORITY_TOKEN=authority-token PATH="$stub:$PATH" python3 -I "$stub/read.py" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ] && [ "$with_token" = "checks design-pack" ]; then
    without="$(env -u ACCEPTANCE_AUTHORITY_TOKEN GH_TOKEN=job-token PATH="$stub:$PATH" python3 -I "$stub/read.py" 2>&1)"
    rc2=$?
    if [ "$rc2" -ne 0 ] && grep -qF "no required-check authority is readable" <<<"$without" \
      && grep -qF "ACCEPTANCE_AUTHORITY_TOKEN" <<<"$without"; then
      ok "ACC.AUTH.1 the authority read uses the scoped token and the refusal without it names the authority and the variable"
    else
      bad "ACC.AUTH.1 the default token path did not refuse with the authority error: $without"
    fi
  else
    bad "ACC.AUTH.1 the authority token read returned '$with_token' (rc=$rc), want 'checks design-pack'"
  fi
fi

# ---------------------------------------------------------------- ACC.AUTH.2
if runs ACC.AUTH.2; then
  workflow=".github/workflows/acceptance.yml"
  missing=""
  grep -qF "actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc" "$workflow" \
    || missing="$missing pinned-create-github-app-token"
  grep -qF "permission-administration: read" "$workflow" || missing="$missing permission-administration"
  grep -qF 'ACCEPTANCE_AUTHORITY_TOKEN: ${{ steps.app-token.outputs.token }}' "$workflow" \
    || missing="$missing authority-token-env"
  grep -qF 'GH_TOKEN: ${{ github.token }}' "$workflow" || missing="$missing job-token-env"
  if grep -qF 'GH_TOKEN: ${{ steps.app-token.outputs.token }}' "$workflow"; then
    missing="$missing app-token-as-GH_TOKEN"
  fi
  if [ -z "$missing" ]; then
    ok "ACC.AUTH.2 the workflow mints the scoped ci-bot App token and passes it only as ACCEPTANCE_AUTHORITY_TOKEN"
  else
    bad "ACC.AUTH.2 the workflow is missing:$missing"
  fi
fi

# ---------------------------------------------------------------- ACC.AUTH.3
if runs ACC.AUTH.3; then
  failed=""
  for command in \
    "python3 -I scripts/acceptance.py --self-test" \
    "bash scripts/ci/tests/acceptance_contexts.sh" \
    "bash scripts/ci/tests/acceptance_probes.sh" \
    "bash scripts/ci/tests/acceptance_pages.sh"; do
    if bash -c "$command" >/tmp/acceptance-authority-gate 2>&1; then
      :
    else
      failed="$failed '$command' (exit $?)"
    fi
  done
  if [ -z "$failed" ]; then
    ok "ACC.AUTH.3 the harness self-test and the acceptance context, probe and page harnesses exit 0"
  else
    bad "ACC.AUTH.3 failed:$failed"
  fi
fi

exit "$fail"
