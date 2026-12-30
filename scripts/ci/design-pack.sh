#!/usr/bin/env bash
# design-pack.sh — the design pack's core invariants and build entry point (conveyor#4578).
#
#   bash scripts/ci/design-pack.sh --core        # the core invariants, offline on the checkout
#   bash scripts/ci/design-pack.sh --list --core # print the commands; run nothing
#   bash scripts/ci/design-pack.sh --self-test   # every listed script exists; the runner reports elapsed time
#   DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --core   # collect every failure
#   DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; build_pack'  # materialise the pack
#
# The PR-path data gates (design-precheck/design-data/design-pack and the 525-command DATA list)
# were removed in conveyor#4578. What stays here:
#   * CORE — the core invariants run offline on the checked-out tree: the coverage schema
#     (docs/design/scripts/check-coverage.cjs, which rebuilds docs/design/data/coverage.json from
#     the tracked sources when absent and validates it), standards generation
#     (scripts/generate-standards.py --self-test, docs/design/scripts/check-standards.cjs
#     --self-test) and action registry consistency (scripts/check-registry-invariants.py);
#   * build_pack — the ONE materialisation used by the image build, release.yml and
#     scripts/ci/build-design-pack.sh (fetch + pin install + build-design-pack).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# The CI step's report directory; $RUNNER_TEMP exists only on a runner.
export RUNNER_TEMP="${RUNNER_TEMP:-$(mktemp -d "${TMPDIR:-/tmp}/design-pack.XXXXXX")}"

# CORE — the invariants that stay on the PR path after conveyor#4578: coverage schema,
# standards generation and action registry consistency. Every command runs offline against the
# checked-out tree (the coverage validator derives coverage.json from the tracked sources when
# the build output is absent).
CORE=(
  "node docs/design/scripts/check-coverage.cjs --self-test"
  "python3 scripts/generate-standards.py --self-test"
  "bash scripts/ci/tests/generate_standards.sh"
  "node docs/design/scripts/check-standards.cjs --self-test"
  "python3 scripts/check-registry-invariants.py --self-test"
  "python3 scripts/check-registry-invariants.py"
)

MODE=""
LIST=0
NO_FETCH=0
while [ "$#" -gt 0 ]; do
  arg="$1"
  shift
  case "$arg" in
    --core) MODE="--core" ;;
    --list) LIST=1 ;;
    --self-test) MODE="self-test" ;;
    --no-fetch) NO_FETCH=1 ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "design-pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

list_for() {
  case "$1" in
    --core) printf '%s\n' "${CORE[@]}" ;;
  esac
}

timed() {
  local cmd="$1" start=$SECONDS rc=0 elapsed
  echo "==> $cmd"
  bash -c "$cmd" || rc=$?
  elapsed=$((SECONDS - start))
  if [ "$rc" -eq 0 ]; then
    echo "==> [${elapsed}s] $cmd"
  else
    echo "==> [${elapsed}s] $cmd (FAILED)" >&2
  fi
  return "$rc"
}

run_list() {
  local label="$1"; shift
  local cmd start=$SECONDS failures=() failed
  for cmd in "$@"; do
    if ! timed "$cmd"; then
      echo "design-pack: FAILED ($label) — $cmd" >&2
      # #1675: with DESIGN_PACK_REPORT_ALL=1 the rest of the list still runs, every failure is
      # reported, and the exit is 1 at the end. The default stays the fail-fast behaviour.
      if [ "${DESIGN_PACK_REPORT_ALL:-0}" = "1" ]; then
        failures+=("$cmd")
        continue
      fi
      exit 1
    fi
  done
  if [ "${#failures[@]}" -ne 0 ]; then
    # Recycle the format per failure: passing the whole array to one printf consumes two
    # arguments per cycle, so with two failures the second line lost its label and the third
    # its command (audit finding 5, #1675).
    for failed in "${failures[@]}"; do
      printf 'design-pack: FAILED (%s) — %s\n' "$label" "$failed" >&2
    done
    echo "design-pack: ${#failures[@]} ${label} check(s) failed (REPORT-ALL)" >&2
    exit 1
  fi
  # The list's own elapsed time, so a job killed between checks still names the phase (#1415).
  echo "==> [$((SECONDS - start))s] $label list complete ($# command(s))"
}

# materialise_design_pack_data — install the database-derived bundle onto the carried ref.
#   PACK_DATA_REF names one explicitly (#2285): the publisher dispatch's `data_ref`, or the
#     current refs/heads/design-pack-data staging ref on the publisher's push/schedule (#2964).
#   PACK_DATA_PIN=1 is the PR-gate mode (#3463, #3590): resolve the snapshot-refresh pin at
#     docs/evidence/design-pack-snapshot-pin.json when the branch carries one (the exact immutable
#     bundle commit its records were generated from, manifest sha verified), else the immutable
#     refs/tags/design-pack-data-at/<sha> tag at or below the base ($PACK_BASE_SHA, or the
#     merge-base with origin/main), and install that commit. A tag or pin commit never moves, so a
#     concurrent publish cannot change the snapshot this checkout is validated against. With no
#     pin and no tag yet at or below the base (bootstrap before the first publisher run), resolve
#     the staging bundle refs/heads/design-pack-data to its tip commit and install that commit
#     through the same pin-mode installer (a commit, never a branch ref), so the branch's
#     regenerated evidence and the snapshot describe the same live record; the first publish tags
#     its main sha and ends the bootstrap.
# A no-op returns 0: the caller's fetch already carried the published ref's data half.
materialise_design_pack_data() {
  if [ -n "${PACK_DATA_REF:-}" ]; then
    bash scripts/ci/install-design-pack-data.sh "$PACK_DATA_REF"
    return 0
  fi
  if [ "${PACK_DATA_PIN:-0}" = "1" ]; then
    local sha="" rc=0
    sha="$(bash scripts/ci/resolve-design-pack-data.sh)" || rc=$?
    if [ "$rc" -eq 0 ] && [ -n "$sha" ]; then
      bash scripts/ci/install-design-pack-data.sh "$sha"
      return 0
    fi
    if [ "$rc" -ne 3 ]; then
      echo "design-pack: resolve-design-pack-data.sh failed (exit $rc)" >&2
      return "$rc"
    fi
    # #3479 bootstrap: no immutable tag exists yet. Resolve the staging bundle tip to its commit
    # now and install that commit through the same pin-mode installer (a commit, never a branch
    # ref, so install-design-pack-data.sh's pin-mode branch-ref refusal stays in force). The
    # first successful publish on main tags its sha and this window closes.
    echo "design-pack: no design-pack-data-at tag at or before the base — installing the staging bundle tip as bootstrap" >&2
    local staging=""
    if git fetch -q origin "+refs/heads/design-pack-data:refs/remotes/origin/design-pack-data" 2>/dev/null; then
      staging="$(git rev-parse --verify --quiet 'refs/remotes/origin/design-pack-data^{commit}' 2>/dev/null || true)"
    else
      # No reachable origin (e.g. the remote gate host): use the local refs/heads staging tip
      # the gate wrapper pushed, never a stale remote-tracking ref.
      staging="$(git rev-parse --verify --quiet 'refs/heads/design-pack-data^{commit}' 2>/dev/null || true)"
    fi
    if [ -z "$staging" ]; then
      echo "design-pack: bootstrap needs refs/heads/design-pack-data on origin or this checkout; neither resolved" >&2
      return 1
    fi
    bash scripts/ci/install-design-pack-data.sh "$staging"
    return $?
  fi
  return 0
}

# materialise_snapshot — the database-derived half only: fetch the carried ref and, when
# PACK_DATA_REF names a bundle or PACK_DATA_PIN=1 resolves one, install its data and docs
# halves. This is the ~20 s half of build_pack; the source-derived regeneration below it is
# the ~2m15s half the precheck skips.
materialise_snapshot() {
  bash scripts/ci/fetch-design-pack.sh
  materialise_design_pack_data
}

build_pack() {
  # DESIGN_PACK_PREBUILT=1 is a workflow-step signal for this file's own modes: the CI data /
  # jobs unpack the artifact built once by design-pack-build. A harness that sources
  # this file with DESIGN_PACK_LIB_ONLY=1 calls build_pack explicitly to observe its calls, so
  # a job-wide PREBUILT env must never turn that call into a silent no-op (#3332 design-data
  # group 2: SNAPDATA.3 and DPPIN.3 failed only in CI because DESIGN_PACK_PREBUILT=1 leaked
  # into the nested harnesses).
  if [ "${DESIGN_PACK_PREBUILT:-0}" = "1" ] && [ "${DESIGN_PACK_LIB_ONLY:-0}" != "1" ]; then
    return 0
  fi
  # --no-fetch (the remote full gate on a host with no origin) materialises the pack from a
  # local ref only — fetch-design-pack.sh --offline reads refs/heads/design-pack-live or an
  # existing main/HEAD — and rebuilds from source without touching the network.
  if [ "${NO_FETCH:-0}" = "1" ]; then
    bash scripts/ci/fetch-design-pack.sh --offline
    bash scripts/ci/build-design-pack.sh --no-fetch
    return 0
  fi
  # PACK_DATA_REF or PACK_DATA_PIN installs the database-derived bundle between the carried
  # ref's fetch and the source-derived build. The fetch runs here (rather than inside
  # build-design-pack.sh) so the installer layers the bundle on exactly the ref it read;
  # --no-fetch then builds without a second network read. With neither set (a dispatch with
  # empty data_ref, or a local --no-fetch run) the single-build path carries the observed ref's
  # data half unchanged (SNAPDATA.3).
  if [ -n "${PACK_DATA_REF:-}" ] || [ "${PACK_DATA_PIN:-0}" = "1" ]; then
    bash scripts/ci/fetch-design-pack.sh
    materialise_design_pack_data
    bash scripts/ci/build-design-pack.sh --no-fetch
    return 0
  fi
  bash scripts/ci/build-design-pack.sh
}



# DESIGN_PACK_LIB_ONLY=1: definitions only. Library callers (the image build and release pipeline)
# source this file to call build_pack without running a mode; sourcing returns, executing exits.
if [ "${DESIGN_PACK_LIB_ONLY:-0}" = "1" ]; then
  return 0 2>/dev/null || exit 0
fi

case "$MODE" in
  --core)
    [ "$LIST" = 1 ] && { list_for --core; exit 0; }
    run_list core "${CORE[@]}"
    echo "design-pack: core OK"
    ;;
  self-test)
    pass=0; failed=0
    check() { if [ "$2" = "$3" ]; then pass=$((pass+1)); else failed=$((failed+1)); echo "FAIL [$1] want='$3' got='$2'"; fi; }
    check "core list is non-empty" "$([ "${#CORE[@]}" -gt 0 ] && echo yes)" "yes"
    missing=no
    for cmd in "${CORE[@]}"; do
      script=""
      for tok in $cmd; do
        case "$tok" in */*) script="${tok//\"/}"; break ;; esac
      done
      [ -n "$script" ] || { echo "FAIL [no script in command] $cmd"; missing=yes; continue; }
      [ -e "$script" ] || { echo "FAIL [listed script is absent] $script"; missing=yes; }
    done
    check "every listed script exists" "$missing" "no"
    check "no newline in a command" "$(printf '%s\n' "${CORE[@]}" | grep -c '^$' || true)" "0"
    # The core list names the three invariant families and no removed design-data job list.
    core_text="$(printf '%s\n' "${CORE[@]}")"
    for needle in 'check-coverage.cjs' 'generate-standards.py' 'check-standards.cjs' 'check-registry-invariants.py'; do
      check "core names $needle" "$([ "$(grep -cF -- "$needle" <<<"$core_text" || true)" -ge 1 ] && echo yes)" "yes"
    done
    check "no DATA list remains" "$(grep -c '^DATA=(' "$0" || true)" "0"
    check "build_pack is still defined" "$(grep -c '^build_pack() {' "$0" || true)" "1"
    probe="$(run_list probe "true" 2>&1 || true)"
    check "a listed command reports its elapsed seconds" "$(printf '%s\n' "$probe" | grep -cE '^==> \[[0-9]+s\] true$' || true)" "1"
    check "the list reports its own elapsed total" "$(printf '%s\n' "$probe" | grep -cE '^==> \[[0-9]+s\] probe list complete' || true)" "1"
    echo "design-pack self-test: passed=$pass failed=$failed"
    [ "$failed" -eq 0 ]
    ;;
  *)
    echo "design-pack: choose --core or --self-test (--list prints without running)" >&2
    exit 2
    ;;
esac
