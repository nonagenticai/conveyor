#!/usr/bin/env bash
# Fixture matrix for the merge verdict (conveyor#1475, extended #2635). Three claims, offline:
#   1. a red `checks-shard` job at the merge SHA makes the verdict red and names the shard + run;
#   2. an aggregate `checks` that is green because the test job was skipped is not green;
#   3. every shard `success` is green.
# #4845: a push that no merge-queue run proved runs the suite and is judged on it (MAINPUSH.4).
# #2635: a proven push to main skips `checks-shard`; with `--push-main-skip` the verdict verifies the
# `merge_group` `ci` run at the same head SHA — its eight shards (or the generated-only skip) and
# its `checks-merge` aggregate — and is red when that queue verdict is missing or red.
# The flattening and shard selection live in scripts/ci/gh_shards.py; its `--self-test` case table
# is run here, so the verdict and this harness read the same rules (#1656 P4 re-delivery).
# No network, no clock: the live half is the `merge-verdict` job on the push to main.
#
# @verify=redo-1475 — both contract harnesses are re-run at the package head (#1656 P4).
# @verify=ci-flow.affected-shards.6 — the full eight-shard plan is green only with all eight;
#                                      missing/red/extra/partial-skipped shards, fewer than eight,
#                                      and missing/unknown markers are red.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 scripts/ci/merge_verdict.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The shared helper's case table: red/skipped/missing shard, the API page wrapper, docs-only.
if out=$(python3 -I scripts/ci/gh_shards.py --self-test 2>&1); then
  ok "the shared shard helper's case table passes"
else
  bad "the shared shard helper's case table drifted: $out"
fi

write_run() {
  local out="$1" id="$2"
  shift 2
  local aggregate="${!#}"
  local statuses=("${@:1:$(($# - 1))}")
  local shards="" i status
  for i in $(seq 1 8); do
    status="${statuses[$((i - 1))]:-success}"
    printf -v shards '%s    {"name": "checks-shard (%d)", "conclusion": "%s"}' "$shards" "$i" "$status"
    if [ "$i" -lt 8 ]; then shards+=$',\n'; fi
  done
  cat >"$out" <<EOF
{
  "id": $id,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks", "conclusion": "$aggregate"},
    {"name": "shard-plan (full)", "conclusion": "success"},
$shards
  ]
}
EOF
}

# PC.5 — a red shard at the merge SHA is red, naming the shard and its run.
# @verify=PC.5
run="$tmp/red-shard.json"
write_run "$run" 9001 failure success success success success success success success failure
rc=0
out=$($P --run-json "$run" --label 1475 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (1)"* ]] && [[ "$out" == *"9001"* ]] \
    && [[ "$out" == *"RED"* ]]; then
  ok "PC.5 a red shard is red and names the shard and its run"
else
  bad "PC.5 expected exit 1 naming checks-shard (1) and 9001, got exit $rc: $out"
fi

# PC.6 — an aggregate green because the test job was skipped is not green.
# @verify=PC.6
run="$tmp/skipped-shard.json"
write_run "$run" 9002 success skipped success success success success success success success
rc=0
out=$($P --run-json "$run" --label 1475 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (2)"* ]] && [[ "$out" == *"skipped"* ]]; then
  ok "PC.6 a skipped test job is not green and is named"
else
  bad "PC.6 expected exit 1 naming checks-shard (2) skipped, got exit $rc: $out"
fi

# Green — every shard success (the aggregate is not the verdict).
run="$tmp/green.json"
write_run "$run" 9003 success success success success success success success success success
if out=$($P --run-json "$run" --label 1475 2>&1); then
  ok "every shard success is green"
else
  bad "an all-success run was refused: $out"
fi

# No shard at all — the test job did not run, so the verdict is not green.
run="$tmp/no-shard.json"
cat >"$run" <<'EOF'
{
  "id": 9004,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"}
  ]
}
EOF
rc=0
out=$($P --run-json "$run" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"did not run"* ]]; then
  ok "a run with no checks-shard job is not green"
else
  bad "expected exit 1 stating the test job did not run, got exit $rc: $out"
fi

# The live jobs API wraps every page as {"total_count": N, "jobs": [...]}; the first live run
# of the verdict returned RED on an all-green run because only plain lists were flattened.
run="$tmp/api-pages.json"
cat >"$run" <<'EOF'
{
  "id": 9005,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"total_count": 5, "jobs": [
      {"name": "shard-plan (full)", "conclusion": "success"},
      {"name": "checks-shard (1)", "conclusion": "success"},
      {"name": "checks-shard (2)", "conclusion": "success"},
      {"name": "checks-shard (3)", "conclusion": "success"},
      {"name": "checks-shard (4)", "conclusion": "success"},
      {"name": "checks-shard (5)", "conclusion": "success"},
      {"name": "checks-shard (6)", "conclusion": "success"},
      {"name": "checks-shard (7)", "conclusion": "success"},
      {"name": "checks-shard (8)", "conclusion": "success"}
    ]}
  ]
}
EOF
if out=$($P --run-json "$run" 2>&1); then
  ok "the jobs API's page wrapper is flattened (the first live run's defect)"
else
  bad "the jobs API page shape was not flattened: $out"
fi

# The wrapper is not a green shortcut: a red shard inside the API page shape is still red.
run="$tmp/api-pages-red.json"
cat >"$run" <<'EOF'
{
  "id": 9006,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"total_count": 5, "jobs": [
      {"name": "shard-plan (full)", "conclusion": "success"},
      {"name": "checks-shard (1)", "conclusion": "success"},
      {"name": "checks-shard (2)", "conclusion": "failure"},
      {"name": "checks-shard (3)", "conclusion": "success"},
      {"name": "checks-shard (4)", "conclusion": "success"},
      {"name": "checks-shard (5)", "conclusion": "success"},
      {"name": "checks-shard (6)", "conclusion": "success"},
      {"name": "checks-shard (7)", "conclusion": "success"},
      {"name": "checks-shard (8)", "conclusion": "success"}
    ]}
  ]
}
EOF
rc=0
out=$($P --run-json "$run" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (2)"* ]] && [[ "$out" == *"9006"* ]]; then
  ok "a red shard inside the jobs API page wrapper is red and named"
else
  bad "expected exit 1 naming checks-shard (2) in 9006, got exit $rc: $out"
fi

# A docs-only push legitimately runs no test job; the verdict says so instead of reddening main.
rc=0
out=$($P --run-json "$tmp/no-shard.json" --docs-only true 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"GREEN"* ]]; then
  ok "a docs-only run with no test job is green, stated as docs-only"
else
  bad "a docs-only run expected exit 0 green, got exit $rc: $out"
fi

# A docs-only run whose shard job is recorded as skipped is still green.
rc=0
out=$($P --run-json "$tmp/skipped-shard.json" --docs-only true 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"GREEN"* ]]; then
  ok "a docs-only run with a skipped shard job is green"
else
  bad "a docs-only skipped shard expected exit 0 green, got exit $rc: $out"
fi

# ── #2635 P2: push-main skip verifies the merge-queue verdict at the same head SHA ──────────────
write_mq() {
  local out="$1" id="$2"
  shift 2
  local merge="${!#}"
  local statuses=("${@:1:$(($# - 1))}")
  local shards="" i status
  for i in $(seq 1 8); do
    status="${statuses[$((i - 1))]:-success}"
    printf -v shards '%s    {"name": "checks-shard (%d)", "conclusion": "%s"}' "$shards" "$i" "$status"
    if [ "$i" -lt 8 ]; then shards+=$',\n'; fi
  done
  cat >"$out" <<EOF
{
  "id": $id,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "$merge"},
    {"name": "shard-plan (full)", "conclusion": "success"},
$shards
  ]
}
EOF
}

push_skip="$tmp/push-skip.json"
write_run "$push_skip" 9007 skipped skipped skipped skipped skipped skipped skipped skipped success
mq_green="$tmp/mq-green.json"
write_mq "$mq_green" 8001 success success success success success success success success success
mq_red="$tmp/mq-red.json"
write_mq "$mq_red" 8002 success failure success success success success success success failure
mq_merge_red="$tmp/mq-merge-red.json"
write_mq "$mq_merge_red" 8003 success success success success success success success success failure
mq_generated="$tmp/mq-generated.json"
write_mq "$mq_generated" 8004 skipped skipped skipped skipped skipped skipped skipped skipped success

rc=0
out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_green" 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"GREEN"* ]] && [[ "$out" == *"8001"* ]]; then
  ok "#2635 a push-main skip is green when the merge-queue shards and checks-merge passed"
else
  bad "#2635 push-main skip + green merge queue expected exit 0 GREEN via 8001, got exit $rc: $out"
fi

rc=0
out=$($P --run-json "$push_skip" --push-main-skip 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"no merge-queue verdict"* ]]; then
  ok "#2635 a push-main skip with no merge-queue verdict is red and names the gap"
else
  bad "#2635 push-main skip without a merge queue expected exit 1 naming no merge-queue verdict, got exit $rc: $out"
fi

rc=0
out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_red" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (2)"* ]] && [[ "$out" == *"8002"* ]]; then
  ok "#2635 a red merge-queue shard is red and names the shard and merge-queue run"
else
  bad "#2635 red merge queue expected exit 1 naming checks-shard (2) and 8002, got exit $rc: $out"
fi

rc=0
out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_merge_red" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-merge"* ]] && [[ "$out" == *"8003"* ]]; then
  ok "#2635 a merge-queue checks-merge failure is red and names it"
else
  bad "#2635 merge-queue checks-merge failure expected exit 1 naming checks-merge and 8003, got exit $rc: $out"
fi

rc=0
out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_generated" 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"GREEN"* ]]; then
  ok "#2635 a generated-only merge-queue run (skipped shards, checks-merge green) is green"
else
  bad "#2635 generated-only merge queue expected exit 0 GREEN, got exit $rc: $out"
fi

# ── #3229: generated-only queue run skipped before matrix expansion ─────────────────────────────
# On a generated-only merge-queue run `checks-shard` is skipped before matrix expansion, so
# GitHub reports ONE unnumbered `checks-shard` job instead of four numbered ones (live run
# 50708893319). @verify=merge-verdict.generated-only.1 (green collapsed shape) and
# @verify=merge-verdict.generated-only.2 (partial/malformed shapes stay red).
mq_collapsed="$tmp/mq-collapsed.json"
cat >"$mq_collapsed" <<'EOF'
{
  "id": 8005,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
rc=0
out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_collapsed" 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *"GREEN"* ]] && [[ "$out" == *"8005"* ]]; then
  ok "merge-verdict.generated-only.1 a generated-only merge-queue run with one unnumbered skipped checks-shard is green"
else
  bad "merge-verdict.generated-only.1 collapsed generated-only merge queue expected exit 0 GREEN via 8005, got exit $rc: $out"
fi

mq_red() {
  local id="$1" file="$2" pattern="$3" name="$4"
  local rc=0 out
  out=$($P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$file" 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"$pattern"* ]]; then
    ok "$id $name"
  else
    bad "$id $name: expected exit 1 naming '$pattern', got exit $rc: $out"
  fi
}

# A partial numbered skip in the merge queue is still red.
mq_partial="$tmp/mq-partial.json"
write_mq "$mq_partial" 8006 success skipped success skipped success
mq_red "merge-verdict.generated-only.2" "$mq_partial" "checks-shard (2)" \
  "a partial skipped merge-queue shard set stays red"

# One unnumbered skipped job plus a numbered shard is not the generated-only collapsed shape.
mq_collapsed_mixed="$tmp/mq-collapsed-mixed.json"
cat >"$mq_collapsed_mixed" <<'EOF'
{
  "id": 8007,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"},
    {"name": "checks-shard (2)", "conclusion": "success"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_mixed" "missing planned checks-shard (3)" \
  "an unnumbered skipped shard plus a numbered shard stays red"

# A failed collapsed shard is red.
mq_collapsed_failed="$tmp/mq-collapsed-failed.json"
cat >"$mq_collapsed_failed" <<'EOF'
{
  "id": 8015,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "failure"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_failed" "checks-shard finished 'failure'" \
  "a failed collapsed checks-shard stays red"

# A missing or failed checks-merge stays red.
mq_collapsed_no_merge="$tmp/mq-collapsed-no-merge.json"
cat >"$mq_collapsed_no_merge" <<'EOF'
{
  "id": 8008,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_no_merge" "no checks-merge job" \
  "a collapsed run with no checks-merge stays red"
mq_collapsed_merge_red="$tmp/mq-collapsed-merge-red.json"
cat >"$mq_collapsed_merge_red" <<'EOF'
{
  "id": 8009,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "failure"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_merge_red" "checks-merge finished 'failure'" \
  "a collapsed run with a failed checks-merge stays red"

# An unplanned extra shard, a duplicate collapsed shard and a duplicate collapsed job stay red.
mq_collapsed_extra="$tmp/mq-collapsed-extra.json"
cat >"$mq_collapsed_extra" <<'EOF'
{
  "id": 8010,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"},
    {"name": "checks-shard (9)", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_extra" "unplanned checks-shard (9)" \
  "an unplanned extra collapsed shard stays red"
mq_collapsed_dup_shard="$tmp/mq-collapsed-dup-shard.json"
cat >"$mq_collapsed_dup_shard" <<'EOF'
{
  "id": 8014,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_dup_shard" "appears more than once" \
  "a duplicate collapsed checks-shard stays red"

# A missing, unknown or duplicate plan marker stays red on the collapsed shape.
mq_collapsed_no_marker="$tmp/mq-collapsed-no-marker.json"
cat >"$mq_collapsed_no_marker" <<'EOF'
{
  "id": 8011,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_no_marker" "no shard-plan marker" \
  "a collapsed run with no plan marker stays red"
mq_collapsed_unknown="$tmp/mq-collapsed-unknown-marker.json"
cat >"$mq_collapsed_unknown" <<'EOF'
{
  "id": 8012,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (affected:9)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_unknown" "unknown shard-plan marker" \
  "a collapsed run with an unknown plan marker stays red"
mq_collapsed_dup_marker="$tmp/mq-collapsed-dup-marker.json"
cat >"$mq_collapsed_dup_marker" <<'EOF'
{
  "id": 8013,
  "head_sha": "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
  "jobs": [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    {"name": "checks-shard", "conclusion": "skipped"}
  ]
}
EOF
mq_red "merge-verdict.generated-only.2" "$mq_collapsed_dup_marker" "multiple shard-plan marker" \
  "a collapsed run with duplicate plan markers stays red"

# A failed shard in the push run is still red even when a merge-queue run passed.
push_red="$tmp/push-red.json"
write_run "$push_red" 9008 failure success success success success success success success failure
rc=0
out=$($P --run-json "$push_red" --push-main-skip --merge-group-run-json "$mq_green" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (1)"* ]] && [[ "$out" == *"9008"* ]]; then
  ok "#2635 a red shard in the push run is not masked by a green merge queue"
else
  bad "#2635 push shard failure expected exit 1 naming checks-shard (1) and 9008, got exit $rc: $out"
fi

# A partial skip in the push run is not the push-main skip path and stays red.
push_partial="$tmp/push-partial.json"
write_run "$push_partial" 9009 success skipped success success success success success success success
rc=0
out=$($P --run-json "$push_partial" --push-main-skip --merge-group-run-json "$mq_green" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"checks-shard (2)"* ]] && [[ "$out" == *"skipped"* ]]; then
  ok "#2635 a partial shard skip in the push run is still red"
else
  bad "#2635 partial push skip expected exit 1 naming checks-shard (2) skipped, got exit $rc: $out"
fi

# The JSON verdict record names the merge-queue source and its run.
mq_json="$tmp/mq-verdict.json"
if $P --run-json "$push_skip" --push-main-skip --merge-group-run-json "$mq_green" \
    --json-out "$mq_json" >/dev/null 2>&1 \
  && python3 - "$mq_json" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
assert record["verdict"] == "green", record
assert record["source"] == "merge_queue", record
assert record["merge_queue"]["run"] == 8001, record["merge_queue"]
assert len(record["shards"]) == 8, record["shards"]
PY
then
  ok "#2635 the verdict record names the merge-queue source and run"
else
  bad "#2635 the merge-queue verdict record is missing its source, run or file"
fi

# The JSON verdict record is written when asked.
run="$tmp/green.json"
json="$tmp/verdict.json"
if $P --run-json "$run" --json-out "$json" >/dev/null 2>&1 \
  && python3 - "$json" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
assert record["verdict"] == "green", record
assert len(record["shards"]) == 8, record["shards"]
assert record["schema"] == "conveyor.merge-verdict/1", record["schema"]
PY
then
  ok "the verdict record names every shard and the run"
else
  bad "the verdict record is missing a shard or the schema"
fi

# @verify=CISCRIPT.4
# Unreadable, missing or malformed run input is an instrument failure (exit 2), never RED (1).
missing="$tmp/does-not-exist.json"
rc=0
out=$($P --run-json "$missing" 2>&1) || rc=$?
if [ "$rc" -eq 2 ] && [[ "$out" == *"does-not-exist.json"* ]]; then
  ok "CISCRIPT.4 a missing run JSON exits 2 and names the input"
else
  bad "CISCRIPT.4 missing run JSON expected exit 2 naming the input, got exit $rc: $out"
fi
malformed="$tmp/malformed.json"
printf '{not json' > "$malformed"
rc=0
out=$($P --run-json "$malformed" 2>&1) || rc=$?
if [ "$rc" -eq 2 ] && [[ "$out" == *"malformed.json"* ]]; then
  ok "CISCRIPT.4 malformed run JSON exits 2"
else
  bad "CISCRIPT.4 malformed run JSON expected exit 2, got exit $rc: $out"
fi
nonobject="$tmp/nonobject.json"
printf '[]' > "$nonobject"
rc=0
out=$($P --run-json "$nonobject" 2>&1) || rc=$?
if [ "$rc" -eq 2 ] && [[ "$out" == *"JSON object"* ]]; then
  ok "CISCRIPT.4 non-object run JSON exits 2"
else
  bad "CISCRIPT.4 non-object run JSON expected exit 2, got exit $rc: $out"
fi
mkdir -p "$tmp/bin"
printf '#!/usr/bin/env bash\necho "gh: simulated outage" >&2\nexit 1\n' > "$tmp/bin/gh"
chmod +x "$tmp/bin/gh"
rc=0
out=$(PATH="$tmp/bin:$PATH" $P --run-id 1 2>&1) || rc=$?
if [ "$rc" -eq 2 ] && [[ "$out" == *"simulated outage"* ]]; then
  ok "CISCRIPT.4 a gh failure exits 2 and names the error"
else
  bad "CISCRIPT.4 gh failure expected exit 2 naming the error, got exit $rc: $out"
fi

# ── #2805 plan-bound verdicts ────────────────────────────────────────────────────────────────
# @verify=ci-flow.affected-shards.6
python3 - "$tmp" <<'PY'
import json
import subprocess
import sys
from pathlib import Path

tmp = Path(sys.argv[1])
sha = "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432"
failures = []


def ok(name):
    print(f"ok: ci-flow.affected-shards.6 {name}")


def bad(name, detail):
    failures.append(name)
    print(f"FAIL: {name}: {detail}")


def write(name, jobs):
    path = tmp / name
    path.write_text(json.dumps({"id": 9100 + len(list(tmp.glob("plan-*.json"))),
                                "head_sha": sha, "jobs": jobs}))
    return path


def run(path, *extra):
    cp = subprocess.run(
        [sys.executable, "scripts/ci/merge_verdict.py", "--run-json", str(path), *extra],
        capture_output=True, text=True, check=False,
    )
    return cp.returncode, cp.stdout + cp.stderr


def case(name, jobs, rc_want, needles):
    path = write("plan-" + name.replace(" ", "-") + ".json", jobs)
    rc, out = run(path)
    if rc == rc_want and all(needle in out for needle in needles):
        ok(name)
    else:
        bad(name, f"rc={rc} want={rc_want} out={out.strip()[:400]}")


def jobs(plan, shards, extra=()):
    result = [
        {"name": "classify", "conclusion": "success"},
        {"name": "checks", "conclusion": "success"},
    ]
    if plan is not None:
        result.append({"name": f"shard-plan ({plan})", "conclusion": "success"})
    for n, conclusion in enumerate(shards, 1):
        result.append({"name": f"checks-shard ({n})", "conclusion": conclusion})
    result.extend(extra)
    return result


EIGHT = ["success"] * 8
case("full eight-shard plan is green", jobs("full", EIGHT), 0, ("GREEN",))
case("full plan missing a planned shard is red and named",
     jobs("full", ["success"] * 7), 1, ("checks-shard (8)", "missing planned"))
case("full plan with an extra shard is red and named",
     jobs("full", EIGHT + ["success"]), 1, ("checks-shard (9)", "unplanned"))
case("full plan with a red shard is red and named",
     jobs("full", ["success", "failure"] + ["success"] * 6), 1,
     ("checks-shard (2)", "failure"))
case("full plan with a partial skip is red and named",
     jobs("full", ["success", "skipped"] + ["success"] * 6), 1,
     ("checks-shard (2)", "skipped"))
case("full plan with fewer than eight shards is red and named",
     jobs("full", ["success", "success"]), 1,
     ("missing planned checks-shard (3)", "missing planned checks-shard (8)"))
case("a missing plan marker is red and named",
     jobs(None, EIGHT), 1, ("no shard-plan marker",))
case("an unknown plan marker is red and named",
     [{"name": "shard-plan (affected:9)", "conclusion": "success"}]
     + jobs(None, EIGHT), 1, ("unknown shard-plan marker",))
case("the retired affected plan marker is unknown and red",
     [{"name": "shard-plan (affected:2)", "conclusion": "success"}]
     + jobs(None, EIGHT), 1, ("unknown shard-plan marker",))

# A push-main skip validates the merge-queue run's marker and planned set.
push_skip = tmp / "push-skip.json"
mq_full = write("plan-mq-full.json", [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "shard-plan (full)", "conclusion": "success"},
    *({"name": f"checks-shard ({i})", "conclusion": "success"} for i in range(1, 9)),
])
rc, out = run(push_skip, "--push-main-skip", "--merge-group-run-json", str(mq_full))
if rc == 0 and "GREEN" in out:
    ok("push-main skip accepts a marked full eight-shard merge-queue plan")
else:
    bad("push-main skip accepts a marked full eight-shard merge-queue plan", f"rc={rc} {out[:300]}")
mq_no_marker = write("plan-mq-no-marker.json", [
    {"name": "classify", "conclusion": "success"},
    {"name": "checks-merge", "conclusion": "success"},
    {"name": "checks-shard (1)", "conclusion": "success"},
])
rc, out = run(push_skip, "--push-main-skip", "--merge-group-run-json", str(mq_no_marker))
if rc == 1 and "shard-plan" in out:
    ok("push-main skip rejects a merge-queue run with no plan marker")
else:
    bad("push-main skip rejects a merge-queue run with no plan marker", f"rc={rc} {out[:300]}")
# #4845 @verify=MAINPUSH.4: a push that ran the suite is judged on it: shards, build and doctests.
def suite(build="success", doc="success"):
    return ([{"name": "checks-build", "conclusion": build}] if build else []) + (
        [{"name": "checks-doc", "conclusion": doc}] if doc else [])


def push_case(name, payload, want_rc, *needles):
    path = write("push-suite.json", payload)
    for label, extra in (("no queue run", ()), ("a green queue run", ("--merge-group-run-json", str(mq_full)))):
        got, text = run(path, "--push-main-skip", *extra)
        title = f"MAINPUSH.4 {name}, with {label}"
        if got == want_rc and all(needle in text for needle in needles):
            ok(title)
        else:
            bad(title, f"rc={got} {text[:300]}")


push_case("a push whose own suite passed is green", jobs("full", EIGHT, suite()), 0, "GREEN")
for result in ("failure", "cancelled", "skipped"):
    push_case(f"a {result} build is red", jobs("full", EIGHT, suite(build=result)), 1, "checks-build finished", result)
    push_case(f"a {result} doctest job is red", jobs("full", EIGHT, suite(doc=result)), 1, "checks-doc finished", result)
    push_case(f"a {result} shard is red", jobs("full", [result] + ["success"] * 7, suite()), 1, "checks-shard (1)", result)
push_case("an absent build job is red", jobs("full", EIGHT, suite(build=None)), 1, "no checks-build job")
push_case("an absent doctest job is red", jobs("full", EIGHT, suite(doc=None)), 1, "no checks-doc job")
# The build fails, so every shard is skipped: a queue run at this commit must not hide the failure.
for result in ("failure", "cancelled"):
    push_case(f"a {result} build that skipped every shard is red",
              jobs("full", ["skipped"] * 8, suite(build=result)), 1, "checks-build finished", result)
push_subset = write("plan-push-subset.json", jobs("full", ["success"]))
rc, out = run(push_subset, "--push-main-skip", "--merge-group-run-json", str(mq_full))
if rc == 1 and "checks-shard (2)" in out:
    ok("a push run carrying only a subset of planned shards is red")
else:
    bad("a push run carrying only a subset of planned shards is red", f"rc={rc} {out[:300]}")

if failures:
    sys.exit(1)
PY
rc=$?
if [ "$rc" -ne 0 ]; then fail=1; fi

if [ "$fail" -ne 0 ]; then
  echo "merge_verdict: FAILED"
  exit 1
fi
echo "merge_verdict: all fixtures passed"
