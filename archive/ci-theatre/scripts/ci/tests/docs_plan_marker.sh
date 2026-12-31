#!/usr/bin/env bash
# docs_plan_marker.sh — per-scenario proof for the docs-only merge-queue shard-plan marker (#3531).
#
# Usage:
#   bash scripts/ci/tests/docs_plan_marker.sh DOCSPLAN.1
#   bash scripts/ci/tests/docs_plan_marker.sh DOCSPLAN.2
#
# Offline only: no gh, no network, no cargo. Prints `ok: <ID>` on pass and exits 0 only when the
# requested scenario passed.
#
# @verify=DOCSPLAN.1
# @verify=DOCSPLAN.2
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

WORKFLOW=.github/workflows/ci-public.yml
id="${1:-}"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/docs-plan-marker.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

fail() {
  echo "FAIL: ${id:-<none>} — $1"
  exit 1
}

# The named job's block: from `  <job>:` to the next two-space top-level job key.
job_block() {
  awk -v job="$1" '
    $0 ~ "^  " job ":$" { f = 1; next }
    f && /^  [A-Za-z0-9_-]+:$/ { exit }
    f { print }
  ' "$2"
}

# A merge_group run whose shard-plan marker job carries <marker> with <conclusion>, all eight
# shards skipped (the docs-only fast path).
write_run() { # <file> <marker-name> <marker-conclusion>
  python3 -I - "$1" "$2" "$3" <<'PY'
import json
import sys

path, marker, marker_conclusion = sys.argv[1:4]
jobs = [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "checks", "conclusion": "success"},
    {"name": marker, "conclusion": marker_conclusion},
    *({"name": f"checks-shard ({i})", "conclusion": "skipped"} for i in range(1, 9)),
]
with open(path, "w", encoding="utf-8") as handle:
    json.dump(
        {"id": 9001, "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432", "jobs": jobs},
        handle,
    )
PY
}

# The docs-only merge_group must get an expanded matrix and a marker job that is not skipped:
# a skipped matrix job reports the literal `shard-plan (${{ matrix.label }})`, which verdict.py
# refuses. Returns 1 and prints the reason when the workflow would produce the unexpanded name.
condition_gaps() { # <workflow-path>
  local wf="$1" classify block cond out=""
  classify="$(job_block classify "$wf")"
  block="$(job_block shard-plan "$wf")"
  if [ -z "$classify" ]; then
    echo "no classify job"
    return 1
  fi
  if [ -z "$block" ]; then
    echo "no shard-plan job"
    return 1
  fi
  grep -qF 'shard_plan=docs-only' <<<"$classify" \
    || out+="classify does not emit shard_plan=docs-only; "
  grep -qF 'shard_plan_matrix={"include":[{"label":"docs-only"}]}' <<<"$classify" \
    || out+="classify does not emit the docs-only matrix label; "
  cond="$(grep -m1 '^    if:' <<<"$block" || true)"
  if [ -z "$cond" ]; then
    out+="shard-plan has no if condition; "
  else
    if grep -qE 'docs_only|docs-only|merge_group' <<<"$cond"; then
      out+="shard-plan condition skips a docs-only merge_group: $cond; "
    fi
    grep -qF "needs.classify.result == 'success'" <<<"$cond" \
      || out+="shard-plan condition lost the classify-success gate; "
  fi
  grep -qF 'name: shard-plan (${{ matrix.label }})' <<<"$block" \
    || out+="shard-plan job name is not the matrix label; "
  grep -qF 'matrix: ${{ fromJSON(needs.classify.outputs.shard_plan_matrix) }}' <<<"$block" \
    || out+="shard-plan matrix is not classify's shard_plan_matrix; "
  if [ -n "$out" ]; then
    printf '%s' "$out"
    return 1
  fi
  return 0
}

scenario_1() {
  local reason
  reason="$(condition_gaps "$WORKFLOW")" || fail "DOCSPLAN.1 workflow: $reason"
  write_run "$WORK/good.json" "shard-plan (docs-only)" success
  if ! python3 scripts/ci/merge_verdict.py --run-json "$WORK/good.json" --label 3531 \
      --docs-only true >"$WORK/good.out" 2>&1; then
    fail "DOCSPLAN.1 verdict did not accept the expanded docs-only marker: $(tail -2 "$WORK/good.out" | tr '\n' ' ')"
  fi
  grep -q 'GREEN' "$WORK/good.out" || fail "DOCSPLAN.1 verdict did not report GREEN"
  # Mutation control: restoring the old docs-only merge_group skip must be refused.
  python3 -I - "$WORKFLOW" "$WORK/mutated.yml" <<'PY'
import sys

src, dst = sys.argv[1:3]
text = open(src, encoding="utf-8").read()
needle = "needs.classify.result == 'success' && !github.event.repository.private && github.event_name != 'push' }}"
old = (
    "needs.classify.result == 'success' && !github.event.repository.private "
    "&& github.event_name != 'push' && !(github.event_name == 'merge_group' "
    "&& needs.classify.outputs.docs_only == 'true') }}"
)
if needle not in text:
    raise SystemExit("shard-plan condition shape changed; update the mutation control")
open(dst, "w", encoding="utf-8").write(text.replace(needle, old, 1))
PY
  if reason="$(condition_gaps "$WORK/mutated.yml")"; then
    fail "DOCSPLAN.1 mutation control accepted the old docs-only skip clause"
  fi
}

scenario_2() {
  local rc
  write_run "$WORK/unexpanded.json" 'shard-plan (${{ matrix.label }})' skipped
  rc=0
  python3 scripts/ci/merge_verdict.py --run-json "$WORK/unexpanded.json" --label 3531 \
    --docs-only true >"$WORK/unexpanded.out" 2>&1 || rc=$?
  [ "$rc" -eq 1 ] \
    || fail "DOCSPLAN.2 expected exit 1 for the unexpanded marker, got $rc: $(tail -2 "$WORK/unexpanded.out" | tr '\n' ' ')"
  grep -qF "unknown shard-plan marker 'shard-plan (\${{ matrix.label }})'" "$WORK/unexpanded.out" \
    || fail "DOCSPLAN.2 did not name the unexpanded marker: $(tail -2 "$WORK/unexpanded.out" | tr '\n' ' ')"
  write_run "$WORK/unknown.json" 'shard-plan (affected:9)' success
  rc=0
  python3 scripts/ci/merge_verdict.py --run-json "$WORK/unknown.json" --label 3531 \
    --docs-only true >"$WORK/unknown.out" 2>&1 || rc=$?
  [ "$rc" -eq 1 ] || fail "DOCSPLAN.2 expected exit 1 for an unknown marker, got $rc"
  grep -qF 'unknown shard-plan marker' "$WORK/unknown.out" \
    || fail "DOCSPLAN.2 unknown marker did not name the marker"
}

case "$id" in
  DOCSPLAN.1)
    scenario_1
    echo "ok: DOCSPLAN.1"
    ;;
  DOCSPLAN.2)
    scenario_2
    echo "ok: DOCSPLAN.2"
    ;;
  "")
    scenario_1
    echo "ok: DOCSPLAN.1"
    scenario_2
    echo "ok: DOCSPLAN.2"
    ;;
  *)
    echo "FAIL: $id — unknown scenario (expected DOCSPLAN.1 or DOCSPLAN.2)"
    exit 1
    ;;
esac
