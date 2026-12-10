#!/usr/bin/env bash
# web_bindings.sh — the T9/T10 web bindings gate (package C, UI.14/UI.15).
#
# @verify=UI.14 bash scripts/ci/tests/web_bindings.sh governance_body
# @verify=UI.15 bash scripts/ci/tests/web_bindings.sh programme_cadence
#
# The two bindings live in the server test suites: the T9 board-sitting / governance-body
# binding in crates/api/tests/meetings_binding.rs and the T10 cadence binding in
# crates/store/tests/programme_cadence.rs. A selector names one crate + test target + name
# filter; the default mode runs `cargo test -p <crate> --test <target> <filter>` and exits with
# the test's status. `--check` asserts the selector resolves in this tree WITHOUT compiling —
# the local host blocks a compiling cargo, so this offline mode is the local gate and the
# compile verdict comes from CI/preflight.
#
#   bash scripts/ci/tests/web_bindings.sh --check [binding...]   # resolve in the tree
#   bash scripts/ci/tests/web_bindings.sh --list                 # the selector table
#   bash scripts/ci/tests/web_bindings.sh <binding>              # run the binding tests
set -euo pipefail

ROOT="${WEB_BINDINGS_ROOT:-$(git rev-parse --show-toplevel)}"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

# selector:dir:crate:target:filter
# The filter is a substring of the real test names:
#   governance_body -> board_sitting_uses_close_item, the_direct_board_decide_path_still_works
#   programme_cadence -> the cadence tests in the store target
SELECTORS=(
  "governance_body:crates/api:conveyor-api:meetings_binding:board"
  "programme_cadence:crates/store:conveyor-store:programme_cadence:cadence"
)

entry_for() {
  local name="$1" row
  for row in "${SELECTORS[@]}"; do
    if [ "${row%%:*}" = "$name" ]; then printf '%s\n' "$row"; return 0; fi
  done
  return 1
}

list_selectors() {
  local row name dir crate target filter
  for row in "${SELECTORS[@]}"; do
    IFS=: read -r name dir crate target filter <<< "$row"
    echo "$name -> cargo test -p $crate --test $target $filter ($dir/tests/$target.rs)"
  done
}

check_selector() {
  local name="$1" row dir crate target filter file
  row="$(entry_for "$name")" || fail "unknown binding: $name (known: governance_body, programme_cadence)"
  IFS=: read -r name dir crate target filter <<< "$row"
  file="$dir/tests/$target.rs"
  [ -f "$file" ] || fail "$name: missing test target $file"
  grep -Eq "fn [a-z0-9_]*${filter}[a-z0-9_]*" "$file" \
    || fail "$name: filter '$filter' matches no test function in $file"
  echo "OK: $name -> $crate --test $target $filter"
}

run_selector() {
  local name="$1" row dir crate target filter
  row="$(entry_for "$name")" || fail "unknown binding: $name (known: governance_body, programme_cadence)"
  IFS=: read -r name dir crate target filter <<< "$row"
  [ -f "$dir/tests/$target.rs" ] || fail "$name: missing test target $dir/tests/$target.rs"
  command -v cargo >/dev/null 2>&1 || fail "cargo not found; run --check offline, cargo runs in CI"
  echo "== cargo test -p $crate --test $target $filter"
  exec cargo test -p "$crate" --test "$target" "$filter"
}

mode=run
names=()
for arg in "$@"; do
  case "$arg" in
    --check) mode=check ;;
    --list)  mode=list ;;
    -h|--help)
      echo "usage: web_bindings.sh [--check|--list] [governance_body|programme_cadence]" >&2
      exit 0 ;;
    -*) fail "unknown option: $arg" ;;
    *) names+=("$arg") ;;
  esac
done

[ "${#names[@]}" -gt 0 ] || names=(governance_body programme_cadence)

case "$mode" in
  list)
    list_selectors
    for name in "${names[@]}"; do check_selector "$name"; done
    ;;
  check)
    for name in "${names[@]}"; do check_selector "$name"; done
    ;;
  run)
    [ "${#names[@]}" -eq 1 ] || fail "run mode takes exactly one binding (got: ${names[*]})"
    run_selector "${names[0]}"
    ;;
esac
