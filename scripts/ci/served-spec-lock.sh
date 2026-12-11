#!/usr/bin/env bash
# served-spec-lock.sh — ONE command to write or check served-spec.lock.json from a built binary.
#
#   bash scripts/ci/served-spec-lock.sh --binary <path> [--check]   # regenerate; fail when the committed lock differs
#   bash scripts/ci/served-spec-lock.sh --binary <path> --write     # regenerate the lock in place
#   bash scripts/ci/served-spec-lock.sh --self-test                 # the refusal fixture (a stub binary; no compile)
#   bash scripts/ci/served-spec-lock.sh --list                      # print the command; run nothing
#
# ⛔ ONE SOURCE. `ci-public.yml`'s `checks-fast` job, `scripts/ci/gate-affected.sh` and
# `scripts/ci/gate.sh` all call this file. Do not type `--print-openapi --write-lock` into a
# workflow: the 2026-11-30 red-wave was a CI check the local gate did not run.
#
# ⛔ THIS SCRIPT NEVER COMPILES. It runs an ALREADY-BUILT conveyor binary. A lane with no
# local compile regenerates the lock one of two ways:
#   * download the `served-spec-lock` artifact that `checks-fast` uploads when the lock is
#     stale (`gh run download <run-id> -n served-spec-lock --dir .`) and commit the file; or
#   * run `--write` against a conveyor binary CI built (a `cargo-guard build` is the owner's
#     sanctioned interactive route, never a gate).
#
# The binary flags live in `apps/server/src/main.rs` (`print_openapi_document`): with
# `--print-openapi --write-lock --lock-path <p>` it writes the lock from the served document.
set -euo pipefail

SELF="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"

usage() { sed -n '2,18p' "$SELF"; }
die() { echo "served-spec-lock: $*" >&2; exit 2; }

# The named diff between two lock files: changed / added / removed "<METHOD> <path>" keys.
# Prints to stderr; always exits 0 (the caller decides the status).
named_diff() {
  python3 -I - "$1" "$2" <<'PY'
import json
import sys

def operations(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle).get("operations", {})

old = operations(sys.argv[1])
new = operations(sys.argv[2])
changed = sorted(key for key in new if key in old and old[key] != new[key])
added = sorted(key for key in new if key not in old)
removed = sorted(key for key in old if key not in new)
if changed:
    print("changed: " + ", ".join(changed), file=sys.stderr)
if added:
    print("added: " + ", ".join(added), file=sys.stderr)
if removed:
    print("removed: " + ", ".join(removed), file=sys.stderr)
PY
}

self_test() {
  local tmp stub log out status pass=0 failed=0
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/served-spec-lock.XXXXXX")"
  # A global (not `local`): the EXIT trap runs after this function returns, where a local is gone.
  SELFTEST_TMP="$tmp"
  trap 'rm -rf "${SELFTEST_TMP:-}"' EXIT
  stub="$tmp/conveyor-stub"
  log="$tmp/argv.log"
  cat > "$stub" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "${STUB_LOG:?}"
lock="served-spec.lock.json"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --lock-path) lock="$2"; shift 2 ;;
    *) shift ;;
  esac
done
printf '%s\n' '{"version":1,"operations":{"GET /a":"hash-a","POST /b":"hash-b"}}' > "$lock"
SH
  chmod +x "$stub"
  export STUB_LOG="$log"
  check() { if [ "$2" = "$3" ]; then pass=$((pass + 1)); else failed=$((failed + 1)); echo "FAIL [$1] want='$3' got='$2'"; fi; }

  # 1. a current lock passes.
  printf '%s\n' '{"version":1,"operations":{"GET /a":"hash-a","POST /b":"hash-b"}}' > "$tmp/lock.json"
  set +e; bash "$SELF" --binary "$stub" --lock "$tmp/lock.json" --check >/dev/null 2>&1; status=$?; set -e
  check "a current lock passes" "$status" "0"

  # 2. a stale lock is refused and the changed/added/removed operations are named.
  printf '%s\n' '{"version":1,"operations":{"GET /a":"old-hash","POST /c":"hash-c"}}' > "$tmp/lock.json"
  set +e; out="$(bash "$SELF" --binary "$stub" --lock "$tmp/lock.json" --check 2>&1)"; status=$?; set -e
  check "a stale lock is refused" "$status" "1"
  case "$out" in *"GET /a"*) pass=$((pass + 1)) ;; *) failed=$((failed + 1)); echo "FAIL [the refusal names the changed operation] $out" ;; esac
  case "$out" in *"POST /b"*) pass=$((pass + 1)) ;; *) failed=$((failed + 1)); echo "FAIL [the refusal names the added operation] $out" ;; esac
  case "$out" in *"POST /c"*) pass=$((pass + 1)) ;; *) failed=$((failed + 1)); echo "FAIL [the refusal names the removed operation] $out" ;; esac

  # 3. --write regenerates from the built binary, then --check passes.
  bash "$SELF" --binary "$stub" --lock "$tmp/lock.json" --write >/dev/null 2>&1
  set +e; bash "$SELF" --binary "$stub" --lock "$tmp/lock.json" --check >/dev/null 2>&1; status=$?; set -e
  check "--write makes the lock current" "$status" "0"

  # 4. the built binary is the only tool run: it was called with --write-lock.
  case "$(cat "$log")" in *"--write-lock"*) pass=$((pass + 1)) ;; *) failed=$((failed + 1)); echo "FAIL [the binary was not called with --write-lock] $(cat "$log")" ;; esac

  echo "served-spec-lock self-test: passed=$pass failed=$failed"
  [ "$failed" -eq 0 ]
}

MODE=check
BINARY=""
LOCK="served-spec.lock.json"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --check) MODE=check; shift ;;
    --write) MODE=write; shift ;;
    --list) MODE=list; shift ;;
    --self-test) MODE=self-test; shift ;;
    --binary) [ "$#" -ge 2 ] || die "--binary needs a path"; BINARY="$2"; shift 2 ;;
    --lock) [ "$#" -ge 2 ] || die "--lock needs a path"; LOCK="$2"; shift 2 ;;
    --binary=*) BINARY="${1#--binary=}"; shift ;;
    --lock=*) LOCK="${1#--lock=}"; shift ;;
    -h | --help) usage; exit 0 ;;
    *) die "unknown argument: $1" ;;
  esac
done

if [ "$MODE" = "self-test" ]; then
  self_test
  exit $?
fi
if [ "$MODE" = "list" ]; then
  echo "bash scripts/ci/served-spec-lock.sh --binary <built-conveyor-binary> [--check|--write]"
  exit 0
fi

[ -n "$BINARY" ] || die "--binary <path> is required for --check/--write"
# Resolve the binary before the directory change, so a path relative to the caller still works.
case "$BINARY" in
  /*) ;;
  *) BINARY="$(cd "$(dirname "$BINARY")" && pwd)/$(basename "$BINARY")" ;;
esac
[ -x "$BINARY" ] || die "not executable: $BINARY"

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
case "$LOCK" in
  /*) ;;
  *) LOCK="$ROOT/$LOCK" ;;
esac
REL="${LOCK#"$ROOT"/}"

regen() { "$BINARY" --print-openapi --write-lock --lock-path "$LOCK" >/dev/null; }

case "$MODE" in
  write)
    regen
    echo "served-spec lock written: $REL"
    ;;
  check)
    [ -f "$LOCK" ] || die "$REL does not exist; run with --write against a built binary"
    snapshot="$(mktemp "${TMPDIR:-/tmp}/served-spec-lock.commit.XXXXXX")"
    trap 'rm -f "$snapshot"' EXIT
    # The committed lock is the baseline; outside a git checkout (the fixture) the file stands in.
    if ! git -C "$ROOT" show "HEAD:$REL" >"$snapshot" 2>/dev/null; then
      cp "$LOCK" "$snapshot"
    fi
    regen
    if cmp -s "$snapshot" "$LOCK"; then
      echo "served-spec lock OK: $REL matches the built document"
      exit 0
    fi
    echo "served-spec lock is STALE: the built document differs from $REL" >&2
    named_diff "$snapshot" "$LOCK"
    echo "the regenerated lock is now at $REL; commit it (or download the CI artifact) and re-run --check" >&2
    exit 1
    ;;
  *)
    die "choose --check, --write, --self-test or --list"
    ;;
esac
