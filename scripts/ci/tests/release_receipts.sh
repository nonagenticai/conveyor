#!/usr/bin/env bash
# release_receipts.sh — a V4 release receipt names one deployed revision and carries all eight
# probe receipts (#2115, absorbing #2094).
#
# @verify=REL.2 — a complete receipt at the expected revision passes; a receipt naming another
#   revision, missing a probe, or reporting a rollback over 15 minutes exits 1 naming it.
#
# Usage:
#   bash scripts/ci/tests/release_receipts.sh [--self-test] [--revision SHA] [RECEIPT]
#
# RECEIPT defaults to the newest docs/evidence/release-*.md. The expected revision is
# $CONVEYOR_GIT_SHA, overridable with --revision; without either, the receipt is checked for
# internal consistency only (exactly one deployed revision, all eight probes, rollback <= 15).
#
# Fields read (see docs/evidence/V4-RELEASE-RECEIPT-TEMPLATE.md):
#   * exactly one line carrying `deployed_revision` (the earlier receipt's `CONVEYOR_GIT_SHA`
#     field name is accepted as an alias) and exactly one 12- or 40-character hex sha;
#   * one line per probe id (`probe:<id>`) with a non-placeholder `receipt:` value (the value is
#     everything after the last `receipt:` on that line);
#   * `duration_min: <integer>` for the rollback drill, at most 15.
#
# --self-test runs the built-in fixtures only: a complete receipt passes; a wrong-revision, a
# missing-probe and a >15-minute-rollback receipt are refused by name. The default run performs
# the self-tests first, then checks the target receipt.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)"
EVIDENCE_DIR="$ROOT/docs/evidence"
MAX_ROLLBACK_MIN=15

PROBE_IDS=(
  live-native-acceptance
  health-auth
  andon
  coexistence
  rollback-drill
  search-eval
  per-revision-self-test
  agent-app-importer
)
PROBE_LABELS=(
  "live native acceptance run receipt"
  "health and auth probe receipts"
  "andon action probe receipts"
  "coexistence verification"
  "rollback drill with a measured duration"
  "ignored search_eval run receipt"
  "per-revision acceptance self-test receipt"
  "deployed agent-app task and agent importer check"
)

MODE=check
EXPECTED="${CONVEYOR_GIT_SHA:-}"
RECEIPT=""
EXPLICIT=""

fail() {
  echo "FAIL: $*" >&2
}

usage() {
  cat <<'EOF'
usage: bash scripts/ci/tests/release_receipts.sh [--self-test] [--revision SHA] [RECEIPT]

RECEIPT defaults to the newest docs/evidence/release-*.md.
The expected revision is $CONVEYOR_GIT_SHA unless --revision is given; without either the
receipt is checked for internal consistency only.

The receipt must name exactly one deployed revision on a `deployed_revision` line (the earlier
receipt's `CONVEYOR_GIT_SHA` alias is accepted), carry all eight `probe:<id>` lines with a
non-placeholder `receipt:` value, and measure the rollback drill at `duration_min: <= 15`.
EOF
}

valid_sha() {
  [[ "$1" =~ ^[0-9a-fA-F]{12}$ || "$1" =~ ^[0-9a-fA-F]{40}$ ]]
}

same_revision() {
  local a b
  a="$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')"
  b="$(printf '%s' "$2" | tr '[:upper:]' '[:lower:]')"
  if [ "${#a}" -lt 12 ] || [ "${#b}" -lt 12 ]; then
    return 1
  fi
  case "$a" in "$b"*) return 0 ;; esac
  case "$b" in "$a"*) return 0 ;; esac
  return 1
}

# Every distinct 12/40-hex token on a line that names a deployed revision field.
declared_revisions() {
  grep -Ei '(deployed_revision|conveyor_git_sha)' "$1" \
    | grep -Eo '[0-9a-fA-F]{12,40}' \
    | awk 'length($0) == 12 || length($0) == 40' \
    | tr '[:upper:]' '[:lower:]' \
    | sort -u || true
}

probe_line() {
  grep -F -- "probe:$1" "$2" | head -n 1 || true
}

receipt_value() {
  printf '%s' "$1" | sed -nE 's/.*[Rr]eceipt:[[:space:]]*//p' | head -n 1 || true
}

check_receipt() {
  local file=$1 expected=$2
  local problems=0 revisions count revision durations n
  local i id label line value clean upper

  if [ ! -f "$file" ]; then
    fail "receipt not found: $file"
    return 1
  fi
  if [ ! -s "$file" ]; then
    fail "receipt is empty: $file"
    return 1
  fi

  revisions="$(declared_revisions "$file")"
  if [ -z "$revisions" ]; then
    fail "receipt names no deployed revision (expected one deployed_revision line with a 12- or 40-character sha): $file"
    problems=1
  else
    count="$(printf '%s\n' "$revisions" | wc -l | tr -d ' ')"
    if [ "$count" -ne 1 ]; then
      fail "receipt names multiple deployed revisions, expected exactly one: $(printf '%s' "$revisions" | tr '\n' ' ')"
      problems=1
    else
      revision="$revisions"
      if [ -n "$expected" ] && ! same_revision "$revision" "$expected"; then
        fail "revision mismatch: receipt names $revision, expected $expected"
        problems=1
      fi
    fi
  fi

  for i in "${!PROBE_IDS[@]}"; do
    id="${PROBE_IDS[$i]}"
    label="${PROBE_LABELS[$i]}"
    line="$(probe_line "$id" "$file")"
    if [ -z "$line" ]; then
      fail "missing probe: probe:$id ($label)"
      problems=1
      continue
    fi
    value="$(receipt_value "$line")"
    clean="$(printf '%s' "$value" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' -e 's/^`//' -e 's/`$//')"
    upper="$(printf '%s' "$clean" | tr '[:lower:]' '[:upper:]')"
    case "$upper" in
      ''|TBD|TODO|PENDING)
        fail "probe:$id carries no receipt value"
        problems=1
        ;;
      *)
        case "$clean" in
          '<'*'>')
            fail "probe:$id carries only a placeholder receipt"
            problems=1
            ;;
        esac
        ;;
    esac
  done

  durations="$(grep -Eo 'duration_min:[[:space:]]*[0-9]+' "$file" | grep -Eo '[0-9]+' || true)"
  if [ -z "$durations" ]; then
    fail "rollback drill has no duration_min: <minutes> field"
    problems=1
  else
    while IFS= read -r n; do
      [ -n "$n" ] || continue
      if [ "$n" -gt "$MAX_ROLLBACK_MIN" ]; then
        fail "rollback drill measured ${n} min, exceeds ${MAX_ROLLBACK_MIN} min"
        problems=1
      fi
    done <<< "$durations"
  fi

  if [ "$problems" -ne 0 ]; then
    return 1
  fi
  echo "release_receipts: ok — $file names $revision and carries all ${#PROBE_IDS[@]} probe receipts (rollback duration within ${MAX_ROLLBACK_MIN} min)"
  return 0
}

write_fixture() {
  local file=$1 sha=$2 drop=${3:-} duration=${4:-12}
  local i id
  {
    printf '# V4 release receipt — fixture\n\n'
    printf '| Field | Value |\n|---|---|\n'
    # shellcheck disable=SC2016 # the backticks are literal Markdown, not a command
    printf '| `deployed_revision` | `%s` |\n\n' "$sha"
    printf '## Probe receipts\n\n'
    for i in "${!PROBE_IDS[@]}"; do
      id="${PROBE_IDS[$i]}"
      if [ "$id" = "$drop" ]; then
        continue
      fi
      if [ "$id" = "rollback-drill" ]; then
        # shellcheck disable=SC2016 # the backticks are literal Markdown, not a command
        printf -- '- [x] `probe:%s` — result: PASS — duration_min: %s — receipt: `ops/drills/rollback.txt`\n' "$id" "$duration"
      else
        # shellcheck disable=SC2016 # the backticks are literal Markdown, not a command
        printf -- '- [x] `probe:%s` — result: PASS — receipt: `receipts/%s.txt`\n' "$id" "$id"
      fi
    done
  } > "$file"
}

run_self_tests() {
  local tmp sha40 sha12 wrong40 out
  tmp="$(mktemp -d)"
  # shellcheck disable=SC2064
  trap "rm -rf '$tmp'" EXIT

  sha40="1111111111111111111111111111111111111111"
  sha12="${sha40:0:12}"
  wrong40="2222222222222222222222222222222222222222"

  write_fixture "$tmp/complete.md" "$sha40"
  if ! out="$(check_receipt "$tmp/complete.md" "$sha12" 2>&1)"; then
    fail "self-test: the complete fixture was refused: $out"
    return 1
  fi
  if ! grep -qF "carries all 8 probe receipts" <<< "$out"; then
    fail "self-test: the complete fixture did not report all eight probes: $out"
    return 1
  fi

  write_fixture "$tmp/wrong-revision.md" "$wrong40"
  if out="$(check_receipt "$tmp/wrong-revision.md" "$sha12" 2>&1)"; then
    fail "self-test: a receipt naming another revision was accepted"
    return 1
  fi
  if ! grep -qF "$wrong40" <<< "$out" || ! grep -qF "$sha12" <<< "$out"; then
    fail "self-test: the revision mismatch did not name both revisions: $out"
    return 1
  fi

  write_fixture "$tmp/missing-probe.md" "$sha40" search-eval
  if out="$(check_receipt "$tmp/missing-probe.md" "$sha12" 2>&1)"; then
    fail "self-test: a receipt missing search-eval was accepted"
    return 1
  fi
  if ! grep -qF "missing probe: probe:search-eval" <<< "$out"; then
    fail "self-test: the missing probe was not named: $out"
    return 1
  fi

  write_fixture "$tmp/slow-rollback.md" "$sha40" "" 16
  if out="$(check_receipt "$tmp/slow-rollback.md" "$sha12" 2>&1)"; then
    fail "self-test: a 16-minute rollback was accepted"
    return 1
  fi
  if ! grep -qF "16 min, exceeds 15 min" <<< "$out"; then
    fail "self-test: the over-15-minute rollback was not named: $out"
    return 1
  fi

  echo "release_receipts: self-test ok — a complete receipt passes; a wrong revision, a missing probe and a 16-minute rollback are refused by name"
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --self-test)
      MODE=self-test
      shift
      ;;
    --revision)
      if [ "$#" -lt 2 ]; then
        fail "--revision needs a sha"
        exit 2
      fi
      EXPECTED="$2"
      shift 2
      ;;
    --revision=*)
      EXPECTED="${1#--revision=}"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    --*)
      fail "unknown option: $1"
      usage >&2
      exit 2
      ;;
    *)
      if [ -n "$RECEIPT" ]; then
        fail "more than one receipt path given: $RECEIPT and $1"
        exit 2
      fi
      RECEIPT="$1"
      EXPLICIT=1
      shift
      ;;
  esac
done

if [ -n "$EXPECTED" ] && ! valid_sha "$EXPECTED"; then
  fail "expected revision must be a 12- or 40-character hex sha, got: $EXPECTED"
  exit 2
fi

case "$MODE" in
  self-test)
    run_self_tests
    ;;
  check)
    run_self_tests
    if [ -z "$RECEIPT" ]; then
      candidates=()
      shopt -s nullglob
      candidates=("$EVIDENCE_DIR"/[Rr][Ee][Ll][Ee][Aa][Ss][Ee]-*.md)
      shopt -u nullglob
      if [ "${#candidates[@]}" -eq 0 ]; then
        fail "no release receipt found in $EVIDENCE_DIR (pass a receipt path)"
        exit 1
      fi
      if ! listing="$(ls -1t "${candidates[@]}")"; then
        fail "cannot list the release receipts in $EVIDENCE_DIR"
        exit 1
      fi
      RECEIPT="${listing%%$'\n'*}"
      # Forward-only: the V4 template (docs/evidence/V4-RELEASE-RECEIPT-TEMPLATE.md) governs a
      # receipt that declares itself V4. A pre-V4 receipt from an earlier release (measured
      # 2026-12-10: docs/evidence/release-a58a34898f8f.md, #1467) is history, not a V4 defect —
      # judging it by fields it predates would red main forever and invite invented probes.
      if ! head -n 5 "$RECEIPT" | grep -qi 'V4 release receipt'; then
        echo "release_receipts: $RECEIPT predates the V4 template and is not judged by it; no V4 receipt exists yet (the template is docs/evidence/V4-RELEASE-RECEIPT-TEMPLATE.md) — pass a receipt path to check one explicitly"
        exit 0
      fi
    fi
    if [ -n "$EXPECTED" ]; then
      echo "release_receipts: checking $RECEIPT against expected revision $EXPECTED"
    else
      echo "release_receipts: checking $RECEIPT (no expected revision given)"
    fi
    if ! check_receipt "$RECEIPT" "$EXPECTED"; then
      echo "release_receipts: refusing the receipt — see the named failures above" >&2
      exit 1
    fi
    ;;
esac
