#!/usr/bin/env bash
# Evidence only, never merged: repeat the registry page-budget test through the named-test runner.
#   A  the repaired test, idle and under CPU load    -> every round must pass
#   B  the test as it is on main, under the same load -> counted, with the 502's own reason
#   C  145 + 19 pages against MAX_CALLS = 160         -> must fail
#   D  the same pages against MAX_CALLS = 400         -> must pass (so C fails on the budget)
set -uo pipefail
base=4e18afdec945511865b4c9ab80a0451359f92c56
file=crates/api/tests/issues.rs
src=crates/api/src/issues.rs
budget=conveyor-api/integration/issues::the_measured_registry_page_counts_fit_the_budget
cold=conveyor-api/lib/issues::tests::a_cold_reader_with_no_data_fails_quickly_while_the_refresh_keeps_running
trunc=conveyor-api/integration/issues::truncated_refresh_refuses_instead_of_serving_a_short_map
out="$RUNNER_TEMP/ipb"
mkdir -p "$out"
summary="$out/summary.txt"
: > "$summary"
bad=0
burners=()

load_on() {
  for _ in $(seq 1 "$1"); do
    (while :; do :; done) &
    burners+=("$!")
  done
}
load_off() {
  kill "${burners[@]}" 2>/dev/null
  wait "${burners[@]}" 2>/dev/null
  burners=()
}

# rounds <label> <count> <tests>: sets $passed and $failed
rounds() {
  passed=0
  failed=0
  for i in $(seq 1 "$2"); do
    if python3 -I scripts/ci/wp_test_evidence.py --tests "$3" --out "$out/$1-$i.json" > "$out/$1-$i.log" 2>&1; then
      passed=$((passed + 1))
    else
      failed=$((failed + 1))
    fi
    echo "$1 round $i: $(grep -hoE 'finished in [0-9.]+s' "$out/$1-$i.log" | tr '\n' ' ')$(grep -hE '^(ok|FAILED|absent|ignored|self-skipped): ' "$out/$1-$i.log" | tr '\n' ' ')$(grep -hE 'DIAG|fit MAX_CALLS|must|every read|no page' "$out/$1-$i.log" | sort -u | head -3 | cut -c1-300 | tr '\n' ' ')" | tee -a "$summary"
  done
  echo "== $1: passed=$passed failed=$failed" | tee -a "$summary"
}

echo "commit $(git rev-parse HEAD), $(nproc) CPUs" | tee -a "$summary"
heavy=$(($(nproc) * 3))

rounds A-idle 12 "$budget $cold"
[ "$failed" -eq 0 ] || bad=1
load_on "$heavy"
rounds A-loaded 12 "$budget $cold"
[ "$failed" -eq 0 ] || bad=1
load_off
cp "$file" "$out/repaired.rs"

git fetch --depth 1 origin "$base" && git show "$base:$file" > "$file" || bad=1
python3 - "$file" <<'PY' || bad=1
import sys
path = sys.argv[1]
text = open(path).read()
old = '''    assert_eq!(
        response.status(),
        200,
        "the measured 39 issue pages'''
assert text.count(old) == 1
text = text.replace(old, '''    if response.status() != 200 {
        panic!("DIAG {}", response.text().await.expect("text"));
    }
''' + old)
old = '    assert_eq!(body["type"], "issue-registry-unavailable");\n'
assert text.count(old) == 1
text = text.replace(old, '    println!("DIAG {body}");\n' + old)
open(path, "w").write(text)
PY
rounds B-main-idle 5 "$budget $trunc"
load_on "$heavy"
rounds B-main-loaded 12 "$budget"
load_off

cp "$out/repaired.rs" "$file"
python3 - "$file" <<'PY' || bad=1
import sys
path = sys.argv[1]
text = open(path).read()
for old, new in [
    ("for page in 1..=39 {", "for page in 1..=145 {"),
    ("if page == 39 { 41 }", "if page == 145 { 41 }"),
    ("        3_841,\n", "        14_441,\n"),
]:
    assert text.count(old) == 1, old
    text = text.replace(old, new)
open(path, "w").write(text)
PY
git diff --stat | tee -a "$summary"
rounds C-over-budget 2 "$budget"
[ "$passed" -eq 0 ] || bad=1
sed -i 's/^pub const MAX_CALLS: usize = 160;/pub const MAX_CALLS: usize = 400;/' "$src"
grep -n '^pub const MAX_CALLS' "$src" | tee -a "$summary"
rounds D-same-pages-larger-budget 3 "$budget"
[ "$failed" -eq 0 ] || bad=1

echo "expectations met: $([ "$bad" -eq 0 ] && echo yes || echo NO)" | tee -a "$summary"
cat "$summary" >> "$GITHUB_STEP_SUMMARY"
exit "$bad"
