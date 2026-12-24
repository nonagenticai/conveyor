#!/usr/bin/env bash
# gate_remediation.sh — consolidated acceptance harness for the gate/drift remediation unit.
#
# The nine scenarios of the umbrella issue (#3267), each executed from the checked-out tree
# and reported as `ok: remediation.<id>` (or `FAIL: remediation.<id>`, exit 1). The scenario
# attestation runs `bash scripts/ci/tests/gate_remediation.sh <id>` and reads that line; with
# no argument every scenario runs. No Rust compile, no repository mutation.
#
# @verify=remediation.gate the commit-time gate is green and names every check
# @verify=remediation.dor the DoR suite passes at the merged head
# @verify=remediation.pushrange the push-range suite passes
# @verify=remediation.pushcheck the push-check fixture passes against the hardened script
# @verify=remediation.installer the installer suites pass
# @verify=remediation.hooklib the hook-library regression suite passes
# @verify=remediation.ignores the committed .gitignore covers the installer byproducts
# @verify=remediation.topology the docs state the required-check topology
# @verify=remediation.one-pr one PR, closing exactly the mapped issues
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

# A hook-injected GIT_DIR would redirect the throwaway fixtures into the real checkout.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX \
      GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES

target="${1:-all}"
fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }
wants() { [ "$target" = "all" ] || [ "$target" = "$1" ]; }
has() {
  case "$1" in
    *"$2"*) return 0 ;;
    *) return 1 ;;
  esac
}

# ---- remediation.gate ---------------------------------------------------------------------
if wants remediation.gate; then
  rc=0
  out="$(bash scripts/ci/early-gate.sh 2>&1)" || rc=$?
  missing=""
  if [ "$rc" -ne 0 ]; then
    missing="early-gate exited $rc"
  else
    for needle in \
      "shell syntax" "python syntax" \
      "fixture merge_proven" "fixture commit_msg_signoff" "fixture board" \
      "fixture install_hooks" "fixture hook_lib_link" "fixture install_hooks_libs" \
      "fixture push_check" "fixture unfinished_push_range"; do
      has "$out" "ok: $needle" || missing="$missing '$needle'"
    done
    if ! has "$out" "ok: workflow lint" && ! has "$out" "SKIP: workflow lint"; then
      missing="$missing 'workflow lint'"
    fi
  fi
  if [ -z "$missing" ]; then
    ok "remediation.gate early-gate exits 0 and names every check"
  else
    bad "remediation.gate missing:$missing"
  fi
fi

# ---- remediation.dor ----------------------------------------------------------------------
if wants remediation.dor; then
  rc=0
  out="$(python3 -I .claude/hooks/tests/test-guards.py 2>&1)" || rc=$?
  # The case count is deliberately NOT pinned. The suite grows with every unit that adds a
  # guard case, so a hardcoded `N/N` is a false red the moment one lands — measured stale at
  # 153/153 while the suite reported 157/157 (conveyor#3318). Exit 0 already means zero
  # failures (`return 1 if failures else 0`); the summary line is checked for shape only.
  summary="$(printf '%s\n' "$out" | tail -1)"
  if [ "$rc" -eq 0 ] && printf '%s\n' "$summary" | grep -Eq '^[0-9]+/[0-9]+ cases passed$'; then
    ok "remediation.dor test-guards.py $summary"
  else
    bad "remediation.dor rc=$rc $summary"
  fi
fi

# ---- remediation.pushrange ----------------------------------------------------------------
if wants remediation.pushrange; then
  rc=0
  out="$(python3 -I .claude/hooks/tests/test-unfinished-push-range.py 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && has "$out" "16/16 cases passed"; then
    ok "remediation.pushrange test-unfinished-push-range.py 16/16 cases passed"
  else
    bad "remediation.pushrange rc=$rc $(printf '%s\n' "$out" | tail -1)"
  fi
fi

# ---- remediation.pushcheck ----------------------------------------------------------------
if wants remediation.pushcheck; then
  rc=0
  out="$(bash scripts/ci/tests/push_check.sh 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && has "$out" "ok: @verify=push.1" && has "$out" "ok: @verify=push.4"; then
    ok "remediation.pushcheck push.1 and push.4 ok"
  else
    bad "remediation.pushcheck rc=$rc $(printf '%s\n' "$out" | tail -1)"
  fi
fi

# ---- remediation.installer ----------------------------------------------------------------
if wants remediation.installer; then
  rc1=0
  out1="$(bash scripts/ci/tests/install_hooks.sh 2>&1)" || rc1=$?
  rc2=0
  out2="$(bash scripts/ci/tests/install_hooks_libs.sh 2>&1)" || rc2=$?
  if [ "$rc1" -eq 0 ] && has "$out1" "install_hooks fixture matrix passed" \
     && [ "$rc2" -eq 0 ] && has "$out2" "ok: HOOKLIB.1" && has "$out2" "ok: HOOKLIB.2"; then
    ok "remediation.installer install_hooks (HOOKS.1-8) and install_hooks_libs (HOOKLIB.1-2) passed"
  else
    bad "remediation.installer install_hooks rc=$rc1, install_hooks_libs rc=$rc2"
  fi
fi

# ---- remediation.hooklib ------------------------------------------------------------------
if wants remediation.hooklib; then
  rc=0
  out="$(bash scripts/ci/tests/hook_lib_link.sh 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && has "$out" "21 passed, 0 failed"; then
    ok "remediation.hooklib hook_lib_link.sh 21 passed, 0 failed"
  else
    bad "remediation.hooklib rc=$rc $(printf '%s\n' "$out" | tail -1)"
  fi
fi

# ---- remediation.ignores ------------------------------------------------------------------
if wants remediation.ignores; then
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/gate-remediation-ignores.XXXXXX")"
  ignore_ok=1
  git -C "$tmp" init -q
  cp "$ROOT/.gitignore" "$tmp/.gitignore"
  git -C "$tmp" -c user.email=test@example.invalid -c user.name=Test add .gitignore
  git -C "$tmp" -c user.email=test@example.invalid -c user.name=Test commit -q -m base
  mkdir -p "$tmp/.githooks"
  for path in \
    .local-ci-12345.txt \
    .local-ci-push.txt \
    .githooks/lib-secret-scan.sh \
    .githooks/lib-rust-gate.sh \
    .githooks/prepush-remote-runner.sh \
    .githooks/.local-ci-install-stamp; do
    mkdir -p "$tmp/$(dirname "$path")"
    : > "$tmp/$path"
    if ! git -C "$tmp" check-ignore -q --no-index "$path"; then
      ignore_ok=0
    fi
  done
  rm -rf "$tmp"
  if [ "$ignore_ok" -eq 1 ]; then
    ok "remediation.ignores committed .gitignore resolves every installer byproduct"
  else
    bad "remediation.ignores a byproduct path is not ignored by the committed .gitignore"
  fi
fi

# ---- remediation.topology -----------------------------------------------------------------
if wants remediation.topology; then
  skill=".claude/skills/conveyor-ci-flow/SKILL.md"
  topo_ok=1
  for needle in \
    '`no-private-refs`' '`image`' '`secret-scan`' '`service-image`' '`walk-gate`' \
    '`web-gate`' '`design-pack`' '`checks-fast`' '`checks`' \
    'DESIGNED_SKIP' '`image` and `service-image` are designed skips' \
    'queue-effective set on the ci run is five' \
    'Image builds still gate on `pull_request` refs' 'push-to-`main`'; do
    has "$(cat "$skill")" "$needle" || topo_ok=0
  done
  if [ "$topo_ok" -eq 1 ]; then
    ok "remediation.topology SKILL.md names the nine required, two designed skips, five queue-effective and image gating"
  else
    bad "remediation.topology SKILL.md is missing a required topology statement"
  fi
fi

# ---- remediation.one-pr -------------------------------------------------------------------
if wants remediation.one-pr; then
  if python3 - <<'PY'
import json
import re
import sys
import urllib.error
import urllib.request

url = (
    "https://api.github.com/repos/nonagenticai/conveyor/pulls"
    "?state=open&head=nonagenticai:issue/3267-conveyor-gate-remediation"
)
request = urllib.request.Request(
    url,
    headers={
        "User-Agent": "conveyor-gate-remediation-harness",
        "Accept": "application/vnd.github+json",
    },
)
try:
    with urllib.request.urlopen(request, timeout=30) as response:
        pulls = json.load(response)
except (OSError, ValueError, urllib.error.URLError) as error:
    print(f"one-pr: GitHub API lookup failed: {error}", file=sys.stderr)
    sys.exit(1)
if not isinstance(pulls, list) or len(pulls) != 1:
    print(f"one-pr: expected 1 open PR for the branch, got {pulls!r}", file=sys.stderr)
    sys.exit(1)
pull = pulls[0]
if pull.get("draft"):
    print("one-pr: the PR is a draft", file=sys.stderr)
    sys.exit(1)
body = pull.get("body") or ""
missing = [
    number
    for number in (3267, 3252, 3253, 3259)
    if not re.search(rf"(?i)\bCloses\s+#{number}\b", body)
]
if missing:
    print(f"one-pr: PR body missing Closes for {missing}", file=sys.stderr)
    sys.exit(1)
PY
  then
    ok "remediation.one-pr one non-draft PR closes #3267, #3252, #3253 and #3259"
  else
    bad "remediation.one-pr the open PR shape or closing references are wrong"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
