#!/usr/bin/env bash
# Fixture matrix for gate-affected.sh check 1d (the walk coverage step).
#
# @verify=CIGUARD.5 an unrelated diff skips check 1d and starts no walk command
# @verify=CIGUARD.6 a route-touching diff runs both offline walk commands, and a failure refuses
#
# It drives `gate-affected.sh --walk-check` in a throwaway repository whose history carries one
# unrelated commit and one route-touching commit. A PATH shim stands in for python3, so the real
# coverage/grounding commands need no cargo, no server and no checkout of the app.
set -euo pipefail

REPO="$(git rev-parse --show-toplevel)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/gate-walk.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
check() { # name expected actual
  if [ "$2" = "$3" ]; then
    printf 'PASS %s\n' "$1"
    pass=$((pass + 1))
  else
    printf 'FAIL %s expected=%s got=%s\n' "$1" "$2" "$3"
    fail=$((fail + 1))
  fi
}

g() { git -C "$tmp" "$@"; }

shim="$tmp/bin"
mkdir -p "$shim"
cat >"$shim/python3" <<'SHIM'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"${WALK_SHIM_LOG:?}"
needle="${WALK_SHIM_FAIL:-}"
if [ -n "$needle" ]; then
  case "$*" in
    *"$needle"*) exit 1 ;;
  esac
fi
exit 0
SHIM
chmod +x "$shim/python3"

g init -q
g config user.email test@example.invalid
g config user.name test
g config commit.gpgsign false
printf 'base\n' >"$tmp/README.md"
g add README.md
g commit -q -m base
base="$(g rev-parse HEAD)"
mkdir -p "$tmp/docs"
printf 'plan\n' >"$tmp/docs/plan.md"
g add docs/plan.md
g commit -q -m unrelated
unrelated="$(g rev-parse HEAD)"
mkdir -p "$tmp/apps/web/src"
printf 'routes\n' >"$tmp/apps/web/src/app.rs"
g add apps/web/src/app.rs
g commit -q -m walk
walk="$(g rev-parse HEAD)"

run_gate() { # base head log [fail-needle]
  (
    cd "$tmp" &&
      PATH="$shim:$PATH" \
        BASE="$1" HEAD="$2" WALK_SHIM_LOG="$3" WALK_SHIM_FAIL="${4:-}" \
        bash "$REPO/scripts/ci/gate-affected.sh" --no-fetch --walk-check
  )
}

# ---- CIGUARD.5: an unrelated diff skips cleanly and starts no python ------------------------
skip_log="$tmp/skip.log"
if skip_out="$(run_gate "$base" "$unrelated" "$skip_log" 2>&1)"; then
  check "CIGUARD.5 unrelated diff exits 0" "yes" "yes"
else
  check "CIGUARD.5 unrelated diff exits 0" "yes" "no"
fi
case "$skip_out" in
  *"check 1d: skipped"*) check "CIGUARD.5 prints the skip" "yes" "yes" ;;
  *) check "CIGUARD.5 prints the skip" "yes" "no" ;;
esac
if [ -s "$skip_log" ]; then
  check "CIGUARD.5 starts no walk command" "no" "yes"
else
  check "CIGUARD.5 starts no walk command" "no" "no"
fi

# ---- CIGUARD.6: a route-touching diff runs both commands -----------------------------------
run_log="$tmp/run.log"
if run_out="$(run_gate "$base" "$walk" "$run_log" 2>&1)"; then
  check "CIGUARD.6 route diff exits 0" "yes" "yes"
else
  check "CIGUARD.6 route diff exits 0" "yes" "no"
fi
if grep -q "build-walk-coverage.py --check --game" "$run_log"; then
  check "CIGUARD.6 runs the census/coverage check" "yes" "yes"
else
  check "CIGUARD.6 runs the census/coverage check" "yes" "no"
fi
if grep -q "walk-grounding-check.py --routes --record docs/evidence/walk-census.json" "$run_log"; then
  check "CIGUARD.6 runs the route grounding check" "yes" "yes"
else
  check "CIGUARD.6 runs the route grounding check" "yes" "no"
fi

# ---- CIGUARD.6: either command's failure refuses the gate ----------------------------------
fail_log="$tmp/fail.log"
if run_gate "$base" "$walk" "$fail_log" "walk-grounding-check.py" >/dev/null 2>&1; then
  check "CIGUARD.6 grounding failure refuses" "yes" "no"
else
  check "CIGUARD.6 grounding failure refuses" "yes" "yes"
fi

echo "gate_affected_walk: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
