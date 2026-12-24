#!/usr/bin/env bash
# gate_override_scope.sh — acceptance harness for conveyor#3258 (GATE_OVERRIDE is prefix-scoped).
#
# Usage:
#   bash scripts/ci/tests/gate_override_scope.sh              # run GATEOVR.1..3
#   bash scripts/ci/tests/gate_override_scope.sh GATEOVR.1    # run one scenario
#
# GATEOVR.1 and GATEOVR.2 drive `.claude/hooks/block-ungated-pr.py` decide() in a throwaway
# linked worktree that carries no gate stamp (the deny path the override must pierce), with the
# audit log in a temp file. GATEOVR.3 runs the hook guard matrix. Offline: no network, no PR.
#
#   @verify=GATEOVR.1 a leading GATE_OVERRIDE assignment admits gh pr create
#   @verify=GATEOVR.2 a GATE_OVERRIDE mention in a comment, echo or heredoc does not admit the PR
#   @verify=GATEOVR.3 test-guards.py carries the prefix-scoped allow and mention deny cases
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|GATEOVR.1|GATEOVR.2|GATEOVR.3) ;;
  *) echo "gate_override_scope.sh: unknown scenario $only" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-override-scope.XXXXXX")"
WT=""
cleanup() {
  if [ -n "$WT" ] && [ -d "$WT" ]; then
    git -C "$ROOT" worktree remove --force "$WT" >/dev/null 2>&1 || true
  fi
  rm -rf "$TMP"
}
trap cleanup EXIT

cat > "$TMP/check.py" <<'PY'
import importlib.util
import os
import sys

root, wt, case = sys.argv[1], sys.argv[2], sys.argv[3]
audit = os.path.join(os.path.dirname(wt), "gate-override-audit.log")
os.environ["GATE_OVERRIDE_AUDIT_LOG"] = audit
hook_path = os.path.join(root, ".claude", "hooks", "block-ungated-pr.py")
spec = importlib.util.spec_from_file_location("block_ungated_pr", hook_path)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

PR = "gh pr create --head issue/1-x --title t"
REASON = "a reason long enough to count"


def decide(command):
    return mod.decide(command, wt)


def audit_lines():
    try:
        with open(audit, encoding="utf-8") as fh:
            return [line for line in fh if line.strip()]
    except OSError:
        return []


failures = []


def check(name, condition, detail=""):
    if not condition:
        failures.append(f"{name}: {detail}")


if case == "GATEOVR.1":
    allowed, reason = decide(PR)
    check("no-stamp control denies", not allowed, f"allowed={allowed} {reason}")
    allowed, reason = decide(f'GATE_OVERRIDE="{REASON}" {PR}')
    lines = audit_lines()
    check(
        "leading GATE_OVERRIDE admits",
        allowed and "audited" in reason,
        f"allowed={allowed} reason={reason}",
    )
    check(
        "leading GATE_OVERRIDE is audited",
        any(REASON in line for line in lines),
        f"audit_lines={len(lines)}",
    )
    allowed, reason = decide(f'env GATE_OVERRIDE="{REASON}" {PR}')
    check(
        "env-wrapped leading GATE_OVERRIDE admits",
        allowed,
        f"allowed={allowed} reason={reason}",
    )
    allowed, reason = decide(f'GATE_OVERRIDE="too short" {PR}')
    check(
        "short reason does not admit",
        not allowed,
        f"allowed={allowed} reason={reason}",
    )
elif case == "GATEOVR.2":
    before = len(audit_lines())
    commands = (
        ("comment mention", f'{PR} # GATE_OVERRIDE="{REASON}"'),
        ("comment line mention", f'# GATE_OVERRIDE="{REASON}"\n{PR}'),
        ("echo mention", f"""echo 'GATE_OVERRIDE="{REASON}"' && {PR}"""),
        ("heredoc mention", f'cat <<EOF\nGATE_OVERRIDE="{REASON}"\nEOF\n{PR}'),
    )
    for label, command in commands:
        allowed, reason = decide(command)
        first = (reason or "").splitlines()[0] if reason else ""
        check(label, not allowed, f"allowed={allowed} {first}")
    after = len(audit_lines())
    check("mention is not audited", after == before, f"audit {before}->{after}")
else:
    print(f"unknown case: {case}", file=sys.stderr)
    sys.exit(2)

if failures:
    print("; ".join(failures))
    sys.exit(1)
PY

run_case() {
  local id="$1" detail="$2"
  if out="$(python3 -I "$TMP/check.py" "$ROOT" "$WT" "$id" 2>&1)"; then
    ok "$id $detail"
  else
    bad "$id $detail ($out)"
  fi
}

if wants GATEOVR.1 || wants GATEOVR.2; then
  WT="$TMP/wt"
  if ! git -C "$ROOT" worktree add --detach --no-checkout "$WT" HEAD >/dev/null 2>&1; then
    bad "GATEOVR worktree fixture: git worktree add failed"
    WT=""
  fi
fi

# @verify=GATEOVR.1
if wants GATEOVR.1 && [ -n "$WT" ]; then
  run_case GATEOVR.1 "a leading GATE_OVERRIDE assignment with a 10+ char reason admits gh pr create; no-stamp control and a short reason deny"
fi

# @verify=GATEOVR.2
if wants GATEOVR.2 && [ -n "$WT" ]; then
  run_case GATEOVR.2 "a GATE_OVERRIDE mention inside a comment, echo or heredoc is denied and is not audited"
fi

# @verify=GATEOVR.3
if wants GATEOVR.3; then
  guards_out="$TMP/test-guards.out"
  if python3 .claude/hooks/tests/test-guards.py >"$guards_out" 2>&1; then
    rc=0
  else
    rc=$?
  fi
  missing=""
  for tag in \
    gateoverride.1-heredoc-mention-denied \
    gateoverride.2-prefix-admits-and-audits \
    gateoverride.3-comment-mention-denied \
    gateoverride.4-echo-mention-denied; do
    grep -Eq "^PASS[[:space:]]+$tag([[:space:]]|$)" "$guards_out" || missing="$missing $tag"
  done
  if [ "$rc" -eq 0 ] && [ -z "$missing" ]; then
    ok "GATEOVR.3 test-guards.py reports the GATE_OVERRIDE prefix allow and mention deny cases and exits 0"
  else
    bad "GATEOVR.3 test-guards.py rc=$rc missing=$missing"
    tail -20 "$guards_out"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "gate_override_scope: FAILED" >&2
  exit 1
fi
echo "gate_override_scope: OK"
