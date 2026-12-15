#!/usr/bin/env bash
# queue_batch.sh — acceptance for #2674 P1/P3: the merge-group resolver and the batch alarm.
# @verify=ci-flow.queue-batch.5
#
#   bash scripts/ci/tests/queue_batch.sh
#
# Fixture first: the recorded group shape (base-prefixed ref naming the LAST entry, one squash
# commit per entry, one cumulative run per entry under max_entries_to_build=2, one push whose
# head_sha equals the group head). Then a fake-gh end-to-end
# alarm on a two-PR batch: a red in the first entry labels that entry, not the ref entry; a
# two-implicated batch comments on both and labels neither.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

python3 -I - <<'QBPY'
import json, subprocess, sys
from pathlib import Path
ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import queue_alarm as qa

fix = ROOT / "scripts" / "ci" / "tests" / "fixtures" / "queue_batch"
run = json.loads((fix / "merge_group_run.json").read_text())
compare = json.loads((fix / "compare.json").read_text())
pushes = json.loads((fix / "push_runs.json").read_text())["workflow_runs"]
# The pilot was measured under HEADGREEN with max_entries_to_build=2: one cumulative run per
# entry (singleton then stack), and one ci push at the group head. Do not claim one run per group
# for that setting; max_entries_to_build=1 is the group-head-only measurement in the source note.
measured = run["measured_group_runs"]
assert [r["id"] for r in measured] == [49531861587, 49531875346], measured
assert [r["head_sha"] for r in measured] == [compare["commits"][0]["sha"], run["head_sha"]], measured

m = qa.REF_RE.search(run["head_branch"])
assert m, "the ref does not parse"
assert int(m.group("n")) == 2695, "the ref names the last entry"
assert m.group("sha") == run["base_sha"], "the ref suffix is the previous entry's commit"
assert m.group("sha") == compare["commits"][0]["sha"], "the ref suffix is entry 1's commit"
qa.sh = lambda *a, **k: subprocess.CompletedProcess(a, 0, json.dumps(compare), "")
group = qa.resolve_group("test/repo", 2695, run["base_sha"], run["head_sha"], base_branch="main")
assert [e.pr for e in group.entries] == [2677, 2695], group.entries
assert group.source == "compare+title", group.source
assert group.entries[0].commit == compare["commits"][0]["sha"]
assert group.entries[0].parent == compare["merge_base_commit"]["sha"]
assert group.entries[1].parent == compare["commits"][0]["sha"]
push_heads = [p["head_sha"] for p in pushes]
assert push_heads == [run["head_sha"]], f"expected one push at the group head: {push_heads}"
print("ok: ci-flow.queue-batch.5 the captured batch fixture resolves every member and one push at the group head")
QBPY

TMP="$(mktemp -d "${TMPDIR:-/tmp}/queue-batch.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
BASE=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
C1=1111111111111111111111111111111111111111
HEAD=cccccccccccccccccccccccccccccccccccccccc
FIX="$TMP/fixture"
STATE="$FIX/state"
mkdir -p "$FIX/crates/foo" "$STATE" "$FIX/bin"
printf '[package]\nname = "conveyor-foo"\nversion = "0.0.0"\n' > "$FIX/crates/foo/Cargo.toml"
cat > "$STATE/log.txt" <<'QBLOG'
checks-shard (2)	cargo nextest	2026-12-15T05:00:00Z         FAIL [   0.5s] (  7/100) conveyor-foo::bar the_test
checks-shard (2)	cargo nextest	2026-12-15T05:00:00Z     thread 'the_test' (1) panicked at crates/foo/src.rs:1:1:
QBLOG

cat > "$FIX/bin/gh" <<'QBGH'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$FAKE_STATE/calls.log"
case "${1:-}" in
  run) cat "$FAKE_STATE/run.json" ;;
  pr)
    case "${2:-}" in
      view)
        case "${3:-}" in
          100) cat "$FAKE_STATE/pr100.json" ;;
          101) cat "$FAKE_STATE/pr101.json" ;;
          *) exit 1 ;;
        esac ;;
      comment)
        if [ "${3:-}" = "100" ]; then cat > "$FAKE_STATE/c100.md"; else cat > "$FAKE_STATE/c101.md"; fi ;;
      edit) exit 0 ;;
      *) exit 1 ;;
    esac ;;
  issue)
    case "${2:-}" in
      view) echo '{"comments":[]}' ;;
      comment) cat > /dev/null ;;
      *) exit 1 ;;
    esac ;;
  api)
    case "${2:-}" in
      *compare/main...$FAKE_HEAD) cat "$FAKE_STATE/compare.json" ;;
      *compare/$FAKE_BASE...$FAKE_HEAD) cat "$FAKE_STATE/compare.json" ;;
      *compare/$FAKE_BASE...$FAKE_C1) cat "$FAKE_STATE/e100.json" ;;
      *compare/$FAKE_C1...$FAKE_HEAD) cat "$FAKE_STATE/e101.json" ;;
      *pulls/100/files) cat "$FAKE_STATE/f100.json" ;;
      *pulls/101/files) cat "$FAKE_STATE/f101.json" ;;
      *compare/*) printf '{"merge_base_commit":{"sha":"%s"},"files":[]}' "$FAKE_BASE" ;;
      *) echo "fake gh: unhandled api $*" >&2; exit 1 ;;
    esac ;;
  label) exit 0 ;;
  *) echo "fake gh: unhandled $*" >&2; exit 1 ;;
esac
QBGH
chmod +x "$FIX/bin/gh"

fail() { echo "FAIL: $*" >&2; exit 1; }
expect_has() { grep -q -- "$1" "$2" || fail "$3"; }
expect_not() { ! grep -q -- "$1" "$2" || fail "$3"; }

setup() {  # $1 = second PR file path
  local second="${1:-docs/x.md}"
  cat > "$STATE/run.json" <<EOF
{"databaseId":999,"event":"merge_group","conclusion":"failure",
 "headBranch":"gh-readonly-queue/main/pr-101-$BASE","headSha":"$HEAD",
 "url":"https://example.invalid/run/999",
 "jobs":[{"name":"checks-shard (2)","conclusion":"failure"}]}
EOF
  cat > "$STATE/compare.json" <<EOF
{"merge_base_commit":{"sha":"$BASE"},
 "commits":[{"sha":"$C1","parents":[{"sha":"$BASE"}],"commit":{"message":"first: entry (#100)"}},
            {"sha":"$HEAD","parents":[{"sha":"$C1"}],"commit":{"message":"second: entry (#101)"}}]}
EOF
  printf '{"files":[{"filename":"crates/foo/src.rs","sha":"blob1"}]}' > "$STATE/e100.json"
  printf '{"files":[{"filename":"%s","sha":"blob2"}]}' "$second" > "$STATE/e101.json"
  printf '[[{"filename":"crates/foo/src.rs","sha":"blob1"}]]' > "$STATE/f100.json"
  printf '[[{"filename":"%s","sha":"blob2"}]]' "$second" > "$STATE/f101.json"
  printf '%s' '{"headRefOid":"2222222222222222222222222222222222222222","labels":[],"body":"Closes #100","comments":[]}' > "$STATE/pr100.json"
  printf '%s' '{"headRefOid":"4444444444444444444444444444444444444444","labels":[],"body":"Closes #101","comments":[]}' > "$STATE/pr101.json"
  : > "$STATE/calls.log"
}

run_alarm() {
  ( cd "$FIX" && PATH="$FIX/bin:$PATH" FAKE_STATE="$STATE" FAKE_BASE="$BASE" \
      FAKE_C1="$C1" FAKE_HEAD="$HEAD" \
      python3 "$ROOT/scripts/ci/queue_alarm.py" --run 999 --repo test/repo \
        --log-file "$STATE/log.txt" "$@" )
}

# 1. First entry touches the failing crate; the ref names the second entry.
setup docs/x.md
run_alarm > /dev/null
expect_has '^pr edit 100 -R test/repo --add-label queue-red$' "$STATE/calls.log" "the first entry must be labelled"
expect_not '^pr edit 101 ' "$STATE/calls.log" "the ref entry must not be labelled"
expect_has '^pr comment 100 ' "$STATE/calls.log" "first entry gets a comment"
expect_has '^pr comment 101 ' "$STATE/calls.log" "second entry gets a comment"
expect_has '#100' "$STATE/c100.md" "the blame table names #100"
expect_has '#101' "$STATE/c101.md" "the blame table names #101"
echo "ok: ci-flow.queue-batch.1 a red in the first entry labels that entry, not the ref entry"

# 2. Both entries touch the failing crate: both commented, neither labelled.
setup crates/foo/other.rs
run_alarm > /dev/null
expect_not '--add-label' "$STATE/calls.log" "an ambiguous batch must label neither PR"
expect_has 'More than one entry' "$STATE/c100.md" "the first comment names the ambiguity"
expect_has 'More than one entry' "$STATE/c101.md" "the second comment names the ambiguity"
echo "ok: ci-flow.queue-batch.3 an ambiguous batch comments on both and labels neither"
