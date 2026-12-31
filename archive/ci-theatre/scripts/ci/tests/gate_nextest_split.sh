#!/usr/bin/env bash
# offline self-test for scripts/ci/gate-nextest-split.sh (issue #3332).
#
# Uses a fake `nextest` executable (python3 stub in a temp dir) — no cargo, no compile, no
# network. Covers:
#   (a)/(b) NDJSON list with one 400-test binary and one 50-test binary: the heavy binary is run
#           as 4 count partitions and the light binary runs once; helper exits 0.
#   (c) one partition exits 1 (stub exit 100, nextest's test-failure code) -> helper exits 1.
#   (d) stub sleeps 5 s, --timeout 1 -> helper exits 124 and prints the TIMEOUT line.
#   (e) `nextest list` fails -> helper prints the list output and exits 1.
#   (f) cargo-nextest 0.9.x single-document kebab-case list JSON (rust-suites / binary-id /
#       testcases) drives the same partitioning.
#   (g) several light binaries are split into K=4 weighted groups and heavy binaries get
#       size-weighted partition counts (3/2/1).
#   (h) measured runtime weights from shard_packages.py drive the heavy partition count and
#       the greedy light-group balance.
#   (i) no light binary exists: the merged package heavy binary (conveyor-actions::integration)
#       is split across all 4 partitions and every other binary still runs exactly once.
#   (j) a measured heavy binary whose estimated runtime exceeds the 2400 s per-attempt budget
#       is split to fit the budget even when the relative formula gives it one partition.
#
# @verify=GATEFIX.2.1 — heavy nextest binaries are partitioned into bounded parallel shards
# @verify=GATEFIX.2.2 — a per-attempt timeout is reported as TIMEOUT, not a test failure
# @verify=GATEFIX.2.3 — a real test failure stays a test failure
#
# Usage: bash scripts/ci/tests/gate_nextest_split.sh [GATEFIX.2.1|GATEFIX.2.2|GATEFIX.2.3]
set -eo pipefail

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.2.1|GATEFIX.2.2|GATEFIX.2.3) ;;
  *) echo "gate_nextest_split: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
helper="$root/scripts/ci/gate-nextest-split.sh"
[ -f "$helper" ] || { echo "FAIL: missing helper $helper"; exit 1; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/gate-nextest-split-test.XXXXXX")"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

stub="$tmp/fake-nextest"
cat >"$stub" <<'PY'
#!/usr/bin/env python3
import json
import os
import sys
import time

log = os.environ.get("FAKE_NEXTEST_LOG", "")
mode = os.environ.get("FAKE_NEXTEST_MODE", "ok")
args = sys.argv[1:]

if log:
    with open(log, "a", encoding="utf-8") as fh:
        fh.write(" ".join(args) + "\n")

if len(args) < 2 or args[0] != "nextest":
    sys.stderr.write("fake-nextest: expected 'nextest <cmd>', got %r\n" % (args,))
    sys.exit(2)

cmd = args[1]

if cmd == "list":
    if mode == "list-fail":
        sys.stderr.write("error: fake nextest list failed (synthetic)\n")
        sys.exit(101)
    if mode == "doc":
        def cases(n):
            return {
                ("test_%03d" % i): {
                    "kind": "test",
                    "ignored": False,
                    "filter-match": {"status": "matches"},
                }
                for i in range(n)
            }
        doc = {
            "rust-build-meta": {
                "target-directory": "/tmp/fake-target",
                "base-output-directories": ["debug"],
            },
            "test-count": 450,
            "rust-suites": {
                "fake::heavy": {
                    "package-name": "fake",
                    "binary-id": "fake::heavy",
                    "binary-name": "heavy",
                    "package-id": "path+file:///tmp/fake#0.1.0",
                    "kind": "test",
                    "binary-path": "/tmp/fake-target/debug/heavy",
                    "build-platform": "target",
                    "cwd": "/tmp/fake",
                    "status": "listed",
                    "testcases": cases(400),
                },
                "fake::light": {
                    "package-name": "fake",
                    "binary-id": "fake::light",
                    "binary-name": "light",
                    "package-id": "path+file:///tmp/fake#0.1.0",
                    "kind": "test",
                    "binary-path": "/tmp/fake-target/debug/light",
                    "build-platform": "target",
                    "cwd": "/tmp/fake",
                    "status": "listed",
                    "testcases": cases(50),
                },
            },
        }
        sys.stdout.write(json.dumps(doc, separators=(",", ":")) + "\n")
        sys.exit(0)
    if mode in ("weighted", "measured", "heavy-only", "budget"):
        rows = []
        if mode == "weighted":
            rows += [
                ("fake::heavy_big", 800),
                ("fake::heavy_mid", 300),
                ("fake::heavy_small", 201),
            ]
            for i in range(367):
                rows.append(("fake::light_%03d" % (i + 1), 2 if i == 366 else 3))
        elif mode == "heavy-only":
            # No light binary: every binary has >= partitions tests, so all are heavy.
            # conveyor-actions::integration carries 1000 of the package's 1025 tests, so its
            # proportional share of the 8365 s package weight is ~8161 s and it must be split.
            rows += [
                ("conveyor-actions::integration", 1000),
                ("conveyor-actions::small_1", 5),
                ("conveyor-actions::small_2", 5),
                ("conveyor-actions::small_3", 5),
                ("conveyor-actions::small_4", 5),
                ("conveyor-actions::small_5", 5),
                ("conveyor-actions::lib", 582),
                ("conveyor-api::integration", 1200),
                ("conveyor-api::lib", 77),
                ("conveyor-produce::integration", 300),
                ("conveyor-server::integration", 700),
                ("conveyor-server::lib", 69),
            ]
        elif mode == "budget":
            # conveyor-actions::integration is ~3001 s of measured time (1000/2788 of the
            # 8365 s package) but only ~0.93 of one 4-way share of the 12852 s heavy total, so
            # the relative formula gives it one partition; the 2400 s timeout floor splits it
            # in two. No light binary exists, so the relative branch divides by the heavy total.
            rows += [
                ("conveyor-actions::integration", 1000),
                ("conveyor-actions::a", 894),
                ("conveyor-actions::b", 894),
                ("conveyor-api::integration", 600),
                ("conveyor-store::integration", 600),
                ("conveyor-media::integration", 600),
                ("conveyor-inference-router::integration", 600),
                ("conveyor-licenses::integration", 600),
                ("conveyor-server::integration", 600),
            ]
        else:
            rows += [
                ("conveyor-actions::agent_run_resolved", 600),
                ("conveyor-inference-router::router", 1),
                ("conveyor-media::media", 3),
                ("conveyor-domain::dom", 2),
                ("conveyor-actions::agent_run", 1),
            ]
        for bid, n in rows:
            sys.stdout.write(json.dumps({
                "type": "suite",
                "binary_id": bid,
                "kind": "test",
                "binary": bid.split("::")[-1],
                "test_count": n,
                "tests": [],
            }) + "\n")
        sys.exit(0)

    # NDJSON listing with binary_id/test_count (the shape named in #3332).
    heavy = {
        "type": "suite",
        "package_id": "path+file:///tmp/fake#0.1.0",
        "binary_id": "fake::heavy",
        "kind": "test",
        "binary": "heavy",
        "test_count": 400,
        "tests": [],
    }
    light = {
        "type": "suite",
        "package_id": "path+file:///tmp/fake#0.1.0",
        "binary_id": "fake::light",
        "kind": "test",
        "binary": "light",
        "test_count": 50,
        "tests": [],
    }
    sys.stdout.write(json.dumps(heavy) + "\n" + json.dumps(light) + "\n")
    sys.exit(0)

if cmd == "run":
    partition = ""
    expr = ""
    i = 2
    while i < len(args):
        a = args[i]
        if a == "--partition" and i + 1 < len(args):
            partition = args[i + 1]
            i += 2
            continue
        if a.startswith("--partition="):
            partition = a.split("=", 1)[1]
            i += 1
            continue
        if a in ("-E", "--filterset") and i + 1 < len(args):
            expr = args[i + 1]
            i += 2
            continue
        if a.startswith("--filterset="):
            expr = a.split("=", 1)[1]
            i += 1
            continue
        i += 1

    if mode == "sleep":
        time.sleep(5)
        sys.exit(0)
    if mode == "fail-partition":
        if partition == "count:2/4":
            sys.stdout.write("FAIL [0.01s] fake::heavy test_that_fails\n")
            sys.exit(100)
        # The sibling partitions block; the helper must kill them instead of waiting them out.
        time.sleep(5)
        sys.exit(0)
    sys.stdout.write("PASS [0.01s] %s %s\n" % (expr, partition if partition else "no-partition"))
    sys.exit(0)

sys.stderr.write("fake-nextest: unsupported command %r\n" % cmd)
sys.exit(2)
PY
chmod +x "$stub"

assert_split() {
  local name="$1" log="$2" out="$3"
  local list_line heavy=0 light=0 k line
  list_line="$(grep -m1 '^nextest list ' "$log" || true)"
  [ -n "$list_line" ] || fail "$name: no nextest list invocation recorded"
  case "$list_line" in
    *"--message-format json"*) ;;
    *) fail "$name: list missing --message-format json: $list_line" ;;
  esac
  case "$list_line" in
    *--no-tests*) fail "$name: run-only flag leaked into list: $list_line" ;;
  esac
  for k in 1 2 3 4; do
    grep -F -q -- "-E binary_id(=fake::heavy) --partition count:$k/4" "$log" \
      || fail "$name: heavy binary partition $k/4 was not invoked"
  done
  while IFS= read -r line; do
    case "$line" in
      "nextest run "*) ;;
      *) continue ;;
    esac
    case "$line" in
      *"-E binary_id(=fake::heavy)"*) heavy=$((heavy + 1)) ;;
    esac
    case "$line" in
      *"-E binary_id(=fake::light)"*) light=$((light + 1)) ;;
    esac
  done < "$log"
  [ "$heavy" -eq 4 ] || fail "$name: heavy binary ran $heavy times, expected 4"
  [ "$light" -eq 1 ] || fail "$name: light binary ran $light times, expected 1"
  grep -F -q "[partition 1/4] PASS" "$out" || fail "$name: missing [partition 1/4] prefixed output"
  grep -F -q "[partition light] PASS" "$out" || fail "$name: missing [partition light] prefixed output"
}

if want GATEFIX.2.1; then
# ── (a)/(b) happy path: heavy binary partitioned 4 ways, light binary once ───────────────────
log1="$tmp/case1.log"; : > "$log1"
out1="$tmp/case1.out"
rc=0
FAKE_NEXTEST_LOG="$log1" FAKE_NEXTEST_MODE=ok \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail --color never --locked >"$out1" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out1"
  fail "case1 (ok): expected exit 0, got $rc"
fi
assert_split "case1 (NDJSON list)" "$log1" "$out1"
echo "ok: NDJSON list splits the heavy binary 4 ways and runs the light binary once"

# ── (f) real nextest 0.9.x single-document kebab-case list format ───────────────────────────
log5="$tmp/case5.log"; : > "$log5"
out5="$tmp/case5.out"
rc=0
FAKE_NEXTEST_LOG="$log5" FAKE_NEXTEST_MODE=doc \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail --color never --locked >"$out5" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out5"
  fail "case5 (doc list): expected exit 0, got $rc"
fi
assert_split "case5 (document list)" "$log5" "$out5"
echo "ok: single-document list JSON (rust-suites/binary-id/testcases) splits the same way"

# ── (g) several light binaries split into 4 weighted groups; heavy partitions size-weighted ──
log7="$tmp/case7.log"; : > "$log7"
out7="$tmp/case7.out"
rc=0
FAKE_NEXTEST_LOG="$log7" FAKE_NEXTEST_MODE=weighted \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail >"$out7" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out7"
  fail "case7 (weighted): expected exit 0, got $rc"
fi
for k in 1 2 3; do
  grep -F -q -- "-E binary_id(=fake::heavy_big) --partition count:$k/3" "$log7" \
    || fail "case7: heavy_big partition $k/3 missing"
done
if grep -F -q -- "-E binary_id(=fake::heavy_big) --partition count:1/4" "$log7"; then
  fail "case7: heavy_big was split 4 ways; expected 3 weighted partitions"
fi
for k in 1 2; do
  grep -F -q -- "-E binary_id(=fake::heavy_mid) --partition count:$k/2" "$log7" \
    || fail "case7: heavy_mid partition $k/2 missing"
done
grep -F -q -- "-E binary_id(=fake::heavy_small) --partition count:1/1" "$log7" \
  || fail "case7: heavy_small should get one weighted partition (count:1/1)"
light_lines="$(grep -c '^nextest run .*binary_id(=fake::light_' "$log7" || true)"
[ "$light_lines" -eq 4 ] || fail "case7: expected 4 light group attempts, got $light_lines"
light_ids="$(grep -o 'binary_id(=fake::light_[0-9]*' "$log7" || true)"
light_total="$(printf '%s\n' "$light_ids" | grep -c 'binary_id' || true)"
light_unique="$(printf '%s\n' "$light_ids" | sort -u | wc -l | tr -d ' ')"
[ "$light_total" -eq 367 ] || fail "case7: light binaries appeared $light_total times across groups, expected 367 (each once)"
[ "$light_unique" -eq 367 ] || fail "case7: expected 367 distinct light binaries, got $light_unique"
while IFS= read -r ln; do
  n="$(printf '%s' "$ln" | grep -o 'binary_id(=fake::light_[0-9]*' | wc -l | tr -d ' ')"
  [ "$n" -ge 90 ] && [ "$n" -le 93 ] || fail "case7: light group unbalanced ($n binaries)"
done < <(grep '^nextest run .*binary_id(=fake::light_' "$log7")
for k in 1 2 3 4; do
  grep -F -q "[partition light $k/4] PASS" "$out7" || fail "case7: missing [partition light $k/4] prefixed output"
done
echo "ok: several light binaries are split into 4 weighted groups and heavy partitions are size-weighted (3/2/1)"

# ── (h) measured runtime weights from shard_packages.py drive partitions and light groups ────
log8="$tmp/case8.log"; : > "$log8"
out8="$tmp/case8.out"
rc=0
FAKE_NEXTEST_LOG="$log8" FAKE_NEXTEST_MODE=measured \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 1 --timeout 30 -- \
  -p fake --no-tests=fail >"$out8" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out8"
  fail "case8 (measured): expected exit 0, got $rc"
fi
grep -F -q -- "-E binary_id(=conveyor-actions::agent_run_resolved) --partition count:1/1" "$log8" \
  || fail "case8: measured weight 72s vs light target 282.5s should give count:1/1 (test-count weighting gives 4)"
if grep -F -q -- "-E binary_id(=conveyor-actions::agent_run_resolved) --partition count:1/4" "$log8"; then
  fail "case8: test-count weighting was used instead of measured weights"
fi
router_line="$(grep -F -- 'binary_id(=conveyor-inference-router::router)' "$log8" || true)"
[ -n "$router_line" ] || fail "case8: router light group missing"
case "$router_line" in
  *"binary_id(=conveyor-media::media)"*|*"binary_id(=conveyor-domain::dom)"*|*"binary_id(=conveyor-actions::agent_run)"*)
    fail "case8: measured-weight greedy put router (339s) in a group with another binary" ;;
esac
other_line="$(grep -F -- 'binary_id(=conveyor-media::media)' "$log8" || true)"
[ -n "$other_line" ] || fail "case8: media light group missing"
case "$other_line" in
  *"binary_id(=conveyor-inference-router::router)"*)
    fail "case8: router shared a group with media" ;;
esac
for id in conveyor-media::media conveyor-domain::dom conveyor-actions::agent_run; do
  case "$other_line" in
    *"binary_id(=$id)"*) ;;
    *) fail "case8: $id missing from the balanced light group" ;;
  esac
done
grep -F -q "[partition light 1/2] PASS" "$out8" || fail "case8: missing [partition light 1/2] output"
grep -F -q "[partition light 2/2] PASS" "$out8" || fail "case8: missing [partition light 2/2] output"
grep -F -q "[partition 1/1] PASS" "$out8" || fail "case8: missing [partition 1/1] output"
echo "ok: measured weights from shard_packages.py drive size-weighted heavy partitions and balanced light groups"

# ── (i) no light binary: the merged heavy binary is split, every binary still runs ───────────
log9="$tmp/case9.log"; : > "$log9"
out9="$tmp/case9.out"
rc=0
FAKE_NEXTEST_LOG="$log9" FAKE_NEXTEST_MODE=heavy-only \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail >"$out9" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out9"
  fail "case9 (heavy-only): expected exit 0, got $rc"
fi
for k in 1 2 3 4; do
  grep -F -q -- "-E binary_id(=conveyor-actions::integration) --partition count:$k/4" "$log9" \
    || fail "case9: conveyor-actions::integration partition $k/4 was not invoked"
done
heavy_runs="$(grep -c '^nextest run .*binary_id(=conveyor-actions::integration)' "$log9" || true)"
[ "$heavy_runs" -eq 4 ] || fail "case9: integration ran $heavy_runs times, expected 4 (count:1/4..4/4 covers every test)"
# Every other binary in the list still runs exactly once (each with count:1/1).
for bid in conveyor-actions::small_1 conveyor-actions::small_2 conveyor-actions::small_3 \
           conveyor-actions::small_4 conveyor-actions::small_5 conveyor-actions::lib \
           conveyor-api::integration conveyor-api::lib conveyor-produce::integration \
           conveyor-server::integration conveyor-server::lib; do
  n="$(grep -c "^nextest run .*binary_id(=$bid)" "$log9" || true)"
  [ "$n" -eq 1 ] || fail "case9: $bid ran $n times, expected 1"
  grep -F -q -- "-E binary_id(=$bid) --partition count:1/1" "$log9" \
    || fail "case9: $bid should run as count:1/1"
done
grep -F -q "12 heavy bin(s), 0 light bin(s) in 0 group(s)" "$out9" \
  || fail "case9: expected no light groups (12 heavy, 0 light)"
if grep -F -q "[partition light" "$out9"; then
  fail "case9: a light group ran despite there being no light binary"
fi
echo "ok: with no light binary the merged heavy binary is split 4 ways and every other binary still runs once"

# ── (j) timeout floor: a measured heavy binary over the 2400 s budget is split even when the
#        relative formula would leave it at one partition ───────────────────────────────────
log10="$tmp/case10.log"; : > "$log10"
out10="$tmp/case10.out"
rc=0
FAKE_NEXTEST_LOG="$log10" FAKE_NEXTEST_MODE=budget \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 1 --timeout 2400 -- \
  -p fake --no-tests=fail >"$out10" 2>&1 || rc=$?
if [ "$rc" -ne 0 ]; then
  cat "$out10"
  fail "case10 (budget floor): expected exit 0, got $rc"
fi
for k in 1 2; do
  grep -F -q -- "-E binary_id(=conveyor-actions::integration) --partition count:$k/2" "$log10" \
    || fail "case10: conveyor-actions::integration partition $k/2 missing"
done
if grep -F -q -- "-E binary_id(=conveyor-actions::integration) --partition count:1/4" "$log10"; then
  fail "case10: conveyor-actions::integration was split to the relative maximum instead of the 2-partition floor"
fi
grep -F -q -- "-E binary_id(=conveyor-api::integration) --partition count:1/1" "$log10" \
  || fail "case10: conveyor-api::integration (below the 2400 s budget) should stay count:1/1"
echo "ok: a measured heavy binary over the 2400 s timeout budget is split enough to fit it"

echo "ok: GATEFIX.2.1 heavy nextest binaries are partitioned into bounded parallel shards; every selected test runs in one shard and the run exits 0"
fi

if want GATEFIX.2.3; then
# ── (c) one partition exits non-zero -> helper kills the rest and exits 1 ───────────────────
log2="$tmp/case2.log"; : > "$log2"
out2="$tmp/case2.out"
start=$(date +%s)
rc=0
FAKE_NEXTEST_LOG="$log2" FAKE_NEXTEST_MODE=fail-partition \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail >"$out2" 2>&1 || rc=$?
end=$(date +%s)
elapsed=$((end - start))
if [ "$rc" -ne 1 ]; then
  cat "$out2"
  fail "case2 (fail-partition): expected exit 1, got $rc"
fi
grep -F -q "[partition 2/4] FAIL" "$out2" || fail "case2: failing partition output/tail prefix missing"
grep -F -q "gate-nextest-split: FAILED on fake::heavy partition 2/4" "$out2" \
  || fail "case2: FAILED line for partition 2/4 missing"
if grep -F -q "TIMEOUT" "$out2"; then
  fail "case2: a real test failure must not print a TIMEOUT line"
fi
[ "$elapsed" -lt 4 ] || fail "case2: helper waited for the sleeping sibling partition (elapsed ${elapsed}s)"
echo "ok: a failing partition makes the helper kill the rest and exit 1"
echo "ok: GATEFIX.2.3 a real test failure stays a test failure: exit 1 with the failing output and no TIMEOUT line"
fi

if want GATEFIX.2.2; then
# ── (d) timeout: stub sleeps 5s, --timeout 1 -> exit 124 + TIMEOUT line ─────────────────────
log3="$tmp/case3.log"; : > "$log3"
out3="$tmp/case3.out"
start=$(date +%s)
rc=0
FAKE_NEXTEST_LOG="$log3" FAKE_NEXTEST_MODE=sleep \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 1 -- \
  -p fake --no-tests=fail >"$out3" 2>&1 || rc=$?
end=$(date +%s)
elapsed=$((end - start))
if [ "$rc" -ne 124 ]; then
  cat "$out3"
  fail "case3 (timeout): expected exit 124, got $rc"
fi
grep -F -q "gate-nextest-split: TIMEOUT after 1s on " "$out3" || fail "case3: TIMEOUT line missing"
grep -F -q "(not a test verdict)" "$out3" || fail "case3: timeout not labelled as a non-verdict"
[ "$elapsed" -lt 4 ] || fail "case3: timeout did not cut the 5s stub short (elapsed ${elapsed}s)"
echo "ok: --timeout returns 124 and prints TIMEOUT"

# gate-affected.sh check 2b: the split helper's 124 is reported as TIMEOUT (not a test verdict)
# and propagated as 124; the extracted function is the edited script's own code.
ga="$root/scripts/ci/gate-affected.sh"
fn="$tmp/run_package_tests.sh"
sed -n '/^run_package_tests() {/,/^}/p' "$ga" > "$fn"
[ -s "$fn" ] || fail "case6: could not extract run_package_tests from gate-affected.sh"
log6="$tmp/case6.log"; : > "$log6"
out6="$tmp/case6.out"
start=$(date +%s)
rc=0
env -u MERGE_GATE_NEXTEST ROOT="$root" NEXTEST_BIN="$stub" GATE_LOCAL_NEXTEST=1 \
  GATE_2B_PARTITIONS=4 GATE_2B_JOBS=2 GATE_2B_TIMEOUT=1 \
  FAKE_NEXTEST_MODE=sleep FAKE_NEXTEST_LOG="$log6" \
  bash -c '. "$1"; run_package_tests fake' _ "$fn" >"$out6" 2>&1 || rc=$?
end=$(date +%s)
elapsed=$((end - start))
if [ "$rc" -ne 124 ]; then
  cat "$out6"
  fail "case6 (gate-affected check 2b timeout): expected exit 124, got $rc"
fi
grep -F -q "gate-affected: check 2b TIMEOUT (not a test verdict) after 1s" "$out6" \
  || fail "case6: gate-affected did not print its TIMEOUT (not a test verdict) line"
grep -F -q "(not a test verdict)" "$out6" || fail "case6: output not labelled as a non-verdict"
if grep -F -q "gate-nextest-split: FAILED on" "$out6"; then
  fail "case6: gate-affected classified a timeout as a test failure"
fi
[ "$elapsed" -lt 4 ] || fail "case6: gate-affected check 2b did not cut the 5s stub short (elapsed ${elapsed}s)"
echo "ok: gate-affected check 2b reports a split timeout as TIMEOUT and returns 124"
echo "ok: GATEFIX.2.2 a per-attempt timeout exits 124 and reports TIMEOUT (not a test verdict) with the timeout value; gate-affected.sh does not classify it as a test failure"
fi

if [ -z "$WANT" ]; then
# ── (e) list failure -> print list output and exit 1 ────────────────────────────────────────
log4="$tmp/case4.log"; : > "$log4"
out4="$tmp/case4.out"
rc=0
FAKE_NEXTEST_LOG="$log4" FAKE_NEXTEST_MODE=list-fail \
  bash "$helper" --nextest "$stub" --partitions 4 --jobs 2 --timeout 30 -- \
  -p fake --no-tests=fail >"$out4" 2>&1 || rc=$?
if [ "$rc" -ne 1 ]; then
  cat "$out4"
  fail "case4 (list-fail): expected exit 1, got $rc"
fi
grep -F -q "error: fake nextest list failed (synthetic)" "$out4" || fail "case4: list output not printed"
runs4="$(grep -c '^nextest run ' "$log4" || true)"
[ "$runs4" -eq 0 ] || fail "case4: nextest run was invoked despite list failure ($runs4)"
echo "ok: nextest list failure prints its output and exits 1"
fi

echo "gate_nextest_split: OK"
