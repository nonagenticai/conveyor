#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1907 (2026-12-25): the checks-shard disk account runs
# before the suite and on failure, and shard-disk.1 is bound to an executed test.
#
# @verify=R1907.P1 the checks-shard job prints the disk account before the suite and on failure
# @verify=R1907.P2 shard-disk.1 is a literal @verify tag bound to an executed passing test
#
# Offline: workflow, harness sources and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/shard_disk_reaudit_1907.sh [R1907.P1|R1907.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1907.P1|R1907.P2) ;;
  *) echo "shard_disk_reaudit_1907.sh: unknown scenario $only (want R1907.P1|R1907.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

WF=".github/workflows/ci-public.yml"
TEST="crates/actions/tests/keybind_gap_ci.rs"
HARNESS="scripts/ci/tests/keybind_gap_ci.sh"
README="docs/evidence/shard-disk-reaudit/2026-12-25/README.md"

if wants R1907.P1; then
  if python3 -I - "$WF" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
missing = []
for needle in [
    "DISK_ACCOUNT:",
    'echo "=== disk account: ${PHASE}"',
    "df -h / /tmp || true",
    "docker system df || true",
    "du -sh /var/lib/postgresql/data /var/lib/postgresql/data/pg_wal || true",
    "select count(*)",
    "pg_database_size(datname)",
    'du -x -h -d 1 "$GITHUB_WORKSPACE"',
    "head -10",
    "free_kb=$(df -Pk / | awk 'NR==2 {print $4}')",
    "::warning title=Low runner disk",
    "8388608",
    "threshold 8 GB",
    "disk account (before the suite)",
    "disk account (on failure)",
    "if: failure()",
]:
    if needle not in text:
        missing.append(needle)
if missing:
    print("missing: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
PY
  then
    ok "R1907.P1 the checks-shard job carries the disk account probes, the pre-suite step and the failure-time step"
  else
    bad "R1907.P1 the checks-shard disk account wiring is incomplete in $WF"
  fi
fi

if wants R1907.P2; then
  missing=""
  grep -qF '@verify=shard-disk.1' "$TEST" || missing="$missing literal-tag"
  grep -qF 'fn shard_disk_account_probes_before_suite_and_again_on_failure()' "$TEST" || missing="$missing test-fn"
  grep -qF 'KBR.CI.1907' "$HARNESS" || missing="$missing harness-KBR.CI.1907"
  if [ -s "$README" ] \
      && grep -qF 'PASS [   0.099s] ( 268/1172) conveyor-actions::integration keybind_gap_ci::shard_disk_account_probes_before_suite_and_again_on_failure' "$README" \
      && grep -qF 'run 51706624323' "$README" \
      && grep -qF 'b9b96f9849' "$README"; then
    :
  else
    missing="$missing executed-receipt"
  fi
  if [ -z "$missing" ]; then
    ok "R1907.P2 shard-disk.1 is a literal @verify tag bound to the executed keybind_gap_ci test and its recorded CI receipt"
  else
    bad "R1907.P2 shard-disk.1 binding missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
