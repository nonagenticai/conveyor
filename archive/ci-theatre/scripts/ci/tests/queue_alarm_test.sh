#!/usr/bin/env bash
# queue_alarm_test.sh — the acceptance commands for #1275 and #1421.
#
#   bash scripts/ci/tests/queue_alarm_test.sh              # unit cases + fake-gh reconcile scenarios
#   bash scripts/ci/tests/queue_alarm_test.sh --run <id>   # plus a live dry-run replay of a
#                                                          # failed merge_group run (read-only)
#
# The fake-gh scenarios (#1421) serve a fixture PR and record every `gh` invocation: a run
# measured on an older head must never label and must clear a stale queue-red — in dry-run and
# in acting mode — while a run measured on the current head labels as before. No network and no
# repository state: the alarm runs from a throwaway fixture root.
# @verify=ci-followup.queue-alarm.2 — workflow_run covers ci completions for the restored sweep;
#                                      pull_request synchronize, workflow_dispatch and the alarm
#                                      job remain
# @verify=QATRIG.1.1 — workflow_run trigger is ci completions only (workflows [ci], types [completed])
# @verify=QATRIG.1.2 — the alarm job keeps the ci merge_group failure/success and ci pull_request failure conditions
# @verify=QATRIG.1.3 — widened workflow_run triggers (requested/in_progress types, web/walk workflows) are refused
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

python3 scripts/ci/tests/test_queue_alarm.py

if [ "${1:-}" = "--run" ]; then
  [ -n "${2:-}" ] || { echo "usage: $0 --run <run-id>" >&2; exit 2; }
  python3 scripts/ci/queue_alarm.py --run "$2" --dry-run
fi

# ── the fake-gh reconcile scenarios (#1421) ──────────────────────────────────────────────────
TMP="$(mktemp -d "${TMPDIR:-/tmp}/queue-alarm.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

BASE=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa   # the ref's trailing sha: the group base commit
M=3333333333333333333333333333333333333333      # the run's headSha: the synthetic group commit
B=2222222222222222222222222222222222222222      # the PR's current head

FIX="$TMP/fixture"
STATE="$FIX/state"
mkdir -p "$FIX/crates/foo" "$STATE" "$FIX/bin"
printf '[package]\nname = "conveyor-foo"\nversion = "0.0.0"\n' > "$FIX/crates/foo/Cargo.toml"
printf 'pub fn f() {}\n' > "$FIX/crates/foo/src.rs"
printf '{"comments":[]}\n' > "$STATE/issue.json"
cat > "$STATE/log.txt" <<EOF
checks-shard (2)\tcargo nextest\t2026-12-04T05:00:00Z         FAIL [   0.5s] (  7/100) conveyor-foo::bar the_test
checks-shard (2)\tcargo nextest\t2026-12-04T05:00:00Z     thread 'the_test' (1) panicked at crates/foo/src.rs:1:1:
EOF

cat > "$FIX/bin/gh" <<'SH'
#!/usr/bin/env bash
# The fake gh: serves the fixture state and records every invocation in calls.log.
set -euo pipefail
printf '%s\n' "$*" >> "$FAKE_STATE/calls.log"
case "${1:-}" in
  run)   cat "$FAKE_STATE/run.json" ;;
  pr)
    case "${2:-}" in
      view)    cat "$FAKE_STATE/pr.json" ;;
      comment) cat > "$FAKE_STATE/pr_comment.md" ;;
      edit)    exit 0 ;;
      *) echo "fake gh: unhandled pr $*" >&2; exit 1 ;;
    esac ;;
  issue)
    case "${2:-}" in
      view)    cat "$FAKE_STATE/issue.json" ;;
      comment) cat > "$FAKE_STATE/issue_comment.md" ;;
      *) echo "fake gh: unhandled issue $*" >&2; exit 1 ;;
    esac ;;
  api)
    case "${2:-}" in
      *compare/main...$FAKE_M) cat "$FAKE_STATE/compare.json" ;;
      *compare/$FAKE_BASE...$FAKE_M) cat "$FAKE_STATE/compare.json" ;;
      *compare/*) printf '{"merge_base_commit":{"sha":"%s"},"files":[]}' "$FAKE_BASE" ;;
      *pulls/*/files) cat "$FAKE_STATE/files.json" ;;
      graphql) printf '{"data":{"enqueuePullRequest":{"mergeQueueEntry":{"position":1,"state":"QUEUED"}}}}' ;;
      *) cat "$FAKE_STATE/files.json" ;;
    esac ;;
  label) exit 0 ;;
  *) echo "fake gh: unhandled $*" >&2; exit 1 ;;
esac
SH
chmod +x "$FIX/bin/gh"

fail() { echo "FAIL: $*" >&2; exit 1; }
expect_has() { grep -q -- "$1" "$2" || fail "$3"; }
expect_not() {
  local rc=0
  grep -q -- "$1" "$2" || rc=$?
  case "$rc" in
    0) fail "$3" ;;
    1) : ;;
    *) fail "grep could not read '$2' for '$1'" ;;
  esac
}

set_state() {  # $1 = PR head, $2 = labels JSON, $3 = comments JSON, $4 = blob sha, $5 = head branch
  local blob="${4:-blobA}"
  local head_ref="${5:-issue/2178-adr-sources-reaudit}"
  cat > "$STATE/run.json" <<EOF
{"databaseId":999,"event":"merge_group","conclusion":"failure",
 "headBranch":"gh-readonly-queue/main/pr-999-$BASE",
 "headSha":"$M","url":"https://example.invalid/run/999",
 "jobs":[{"name":"checks-shard (2)","conclusion":"failure"}]}
EOF
  cat > "$STATE/compare.json" <<EOF
{"merge_base_commit":{"sha":"$BASE"},
 "commits":[{"sha":"$M","parents":[{"sha":"$BASE"}],"commit":{"message":"fix: the failing thing (#999)"}}],
 "files":[{"filename":"crates/foo/src.rs","sha":"blobA"}]}
EOF
  printf '[[{"filename":"crates/foo/src.rs","sha":"%s"}]]' "$blob" > "$STATE/files.json"
  printf '%s' "{\"id\":\"PR_node_999\",\"state\":\"OPEN\",\"isCrossRepository\":false,\"headRefOid\":\"$1\",\"headRefName\":\"$head_ref\",\"labels\":$2,\"body\":\"Closes #999\",\"comments\":$3}" \
    > "$STATE/pr.json"
  : > "$STATE/calls.log"
}

set_success_state() {  # green re-run of the infra replay; $1..$5 as set_state
  set_state "$@"
  cat > "$STATE/run.json" <<EOF
{"databaseId":999,"event":"merge_group","conclusion":"success","attempt":2,
 "headBranch":"gh-readonly-queue/main/pr-999-$BASE",
 "headSha":"$M","url":"https://example.invalid/run/999","jobs":[]}
EOF
  : > "$STATE/calls.log"
}

run_alarm() {  # runs the alarm against the fixture; extra args pass through (e.g. --dry-run)
  ( cd "$FIX" && PATH="$FIX/bin:$PATH" FAKE_STATE="$STATE" FAKE_BASE="$BASE" \
      FAKE_M="$M" python3 "$ROOT/scripts/ci/queue_alarm.py" --run 999 --repo test/repo \
        --log-file "$STATE/log.txt" "$@" )
}

# 1. the PR head moved off the queued content: dry-run names the queued commit and current head.
set_state "$B" '[{"name":"queue-red"}]' '[]' blobB
run_alarm --dry-run > "$STATE/out.txt"
expect_has "$M" "$STATE/out.txt" "stale dry-run names the queued commit"
expect_has "$B" "$STATE/out.txt" "stale dry-run names the PR's current head"
expect_not '^pr edit' "$STATE/calls.log" "stale dry-run must not touch labels"
expect_not '^pr comment' "$STATE/calls.log" "stale dry-run must not post"
expect_not '^label create' "$STATE/calls.log" "stale dry-run must not create the label"
echo "ok - stale dry-run: names both heads, writes nothing"

# 2. the same run in acting mode: no label is applied and the stale queue-red is removed.
set_state "$B" '[{"name":"queue-red"}]' '[]' blobB
run_alarm > /dev/null
expect_has '^pr edit 999 -R test/repo --remove-label queue-red$' "$STATE/calls.log" \
  "stale acting must remove queue-red"
expect_not '--add-label' "$STATE/calls.log" "stale acting must never add queue-red"
expect_has '^pr comment 999 ' "$STATE/calls.log" "stale acting posts the alarm comment"
expect_has "$M" "$STATE/pr_comment.md" "the comment names the queued commit"
expect_has "$B" "$STATE/pr_comment.md" "the comment names the PR's current head"
echo "ok - stale acting: label refused, stale queue-red removed"

# 3. the queued content still matches the PR head: the implicated PR is labelled.
set_state "$B" '[]' '[]' blobA
run_alarm > /dev/null
expect_has '^pr edit 999 -R test/repo --add-label queue-red$' "$STATE/calls.log" \
  "a current-head culprit must be labelled"
expect_has '^label create queue-red ' "$STATE/calls.log" "the label is created if absent"
echo "ok - current head culprit: queue-red applied"

# 4. an already-alarmed run (comment deduped) still clears a stale label.
set_state "$B" '[{"name":"queue-red"}]' \
  "[{\"body\":\"<!-- queue-alarm $M -->\"}]" blobB
run_alarm > /dev/null
expect_not '^pr comment' "$STATE/calls.log" "a deduped comment must not re-post"
expect_has '^pr edit 999 -R test/repo --remove-label queue-red$' "$STATE/calls.log" \
  "a deduped alarm must still clear the stale label"
echo "ok - deduped stale alarm: comment suppressed, stale label removed"

# 5. infra re-run green on a real lane whose issue number differs from the PR number: PR #999
#    carries issue/2178-adr-sources-reaudit (measured shape: PR #3706 on issue/2178-*).
set_success_state "$B" '[{"name":"queue-infra"}]' \
  "[{\"body\":\"<!-- queue-infra-replay run=999 -->\"}]" blobA
run_alarm > "$STATE/out.txt"
expect_has '^api graphql' "$STATE/calls.log" "the green replay must enqueue the same head"
expect_has '^pr edit 999 -R test/repo --remove-label queue-infra$' "$STATE/calls.log" \
  "the green replay must clear queue-infra"
expect_has 're-enqueued once' "$STATE/pr_comment.md" "the green replay reports the enqueue"
expect_not 'not re-enqueued' "$STATE/pr_comment.md" "a cross-numbered lane must not be refused"
echo "ok - green replay re-enqueues a cross-numbered issue lane"

# 6. the same replay on a non-issue branch still refuses the enqueue.
set_success_state "$B" '[{"name":"queue-infra"}]' \
  "[{\"body\":\"<!-- queue-infra-replay run=999 -->\"}]" blobA feature/x
run_alarm > "$STATE/out.txt"
expect_not '^api graphql' "$STATE/calls.log" "a non-issue branch must never be enqueued"
expect_has 'not re-enqueued' "$STATE/pr_comment.md" "the refusal must be reported on the PR"
expect_has 'issue/<n>-\*' "$STATE/pr_comment.md" "the refusal names the lane shape"
echo "ok - green replay refuses a non-issue branch"

# ── #2917 P2: queue-alarm restores the merge_group sweep (supersedes #2964 P2.2) ───────────
python3 - <<'PY'
from pathlib import Path
import re
import sys

workflow = Path(".github/workflows/queue-alarm.yml").read_text(encoding="utf-8")
WANT_WORKFLOWS = ["ci"]
WANT_TYPES = ["completed"]


def job_text(text: str, name: str) -> str | None:
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {name}:":
            start = i
            break
    if start is None:
        return None
    end = len(lines)
    for j in range(start + 1, len(lines)):
        line = lines[j]
        if line.startswith("  ") and not line.startswith("    ") and line.rstrip().endswith(":"):
            end = j
            break
    return "\n".join(lines[start:end])


def gaps(text: str) -> list[str]:
    problems: list[str] = []
    lines = text.splitlines()
    try:
        on_start = next(i for i, line in enumerate(lines) if line.rstrip() == "on:")
    except StopIteration:
        return ["queue-alarm.yml has no on: block"]
    on_end = next(
        (i for i in range(on_start + 1, len(lines)) if re.match(r"^[A-Za-z]", lines[i])),
        len(lines),
    )
    on_block = "\n".join(lines[on_start:on_end])
    wr = re.search(r"^  workflow_run:\n((?:    .*\n?)*)", on_block, re.M)
    if not wr:
        problems.append("workflow_run trigger is missing")
    else:
        body = wr.group(1)
        workflows = re.search(r"^    workflows:\s*\[(.*)\]", body, re.M)
        types = re.search(r"^    types:\s*\[(.*)\]", body, re.M)
        got_workflows = (
            [item.strip().strip("'\"") for item in workflows.group(1).split(",")]
            if workflows else None
        )
        got_types = (
            [item.strip().strip("'\"") for item in types.group(1).split(",")]
            if types else None
        )
        if got_workflows != WANT_WORKFLOWS:
            problems.append(f"workflow_run.workflows is {got_workflows}, want {WANT_WORKFLOWS}")
        if got_types is None or sorted(got_types) != sorted(WANT_TYPES):
            problems.append(f"workflow_run.types is {got_types}, want {WANT_TYPES}")
    if not re.search(r"^  pull_request:\n    types:\s*\[synchronize\]", on_block, re.M):
        problems.append("pull_request synchronize trigger is not preserved")
    if not re.search(r"^  workflow_dispatch:", on_block, re.M):
        problems.append("workflow_dispatch trigger is not preserved")
    for line in lines:
        if line.strip() in ("merge_group:", "push:"):
            problems.append(f"queue-alarm.yml gained a direct trigger {line.strip()!r}")
    active = "\n".join(
        line for line in lines if not line.lstrip().startswith("#")
    )
    sweep = job_text(active, "sweep")
    if sweep is None:
        problems.append("the sweep job is missing")
    else:
        for token in (
            "runs-on: arc-small",
            "timeout-minutes: 10",
            "github.event_name == 'workflow_run'",
            "github.event.workflow_run.event == 'merge_group'",
            "github.event.workflow_run.name == 'ci'",
            "group: queue-sweep",
            "cancel-in-progress: false",
            "actions: write",
            "contents: read",
            "pull-requests: read",
            "TRIGGER_RUN_ID: ${{ github.event.workflow_run.id }}",
            "scripts/ci/queue_sweep.py --repo \"$GITHUB_REPOSITORY\"",
            "--run-id \"$TRIGGER_RUN_ID\" --apply",
            "persist-credentials: false",
        ):
            if token not in sweep:
                problems.append(f"sweep job missing {token!r}")
        if "workflow_run.name == 'web'" in sweep or "workflow_run.name == 'walk'" in sweep:
            problems.append(
                "sweep job still conditions on web/walk, which the ci-completed trigger never delivers"
            )
        if "contents: write" in sweep or "issues: write" in sweep or "pull-requests: write" in sweep:
            problems.append("sweep job carries a write permission beyond actions: write")
        if "queue-sweep-${{" in sweep:
            problems.append("sweep job concurrency is keyed per triggering run; use one global queue-sweep group")
        run_part = sweep.split("run: |", 1)[1] if "run: |" in sweep else ""
        if "${{" in run_part:
            problems.append("sweep run step interpolates a GitHub expression into the shell")
    alarm = job_text(active, "alarm")
    if alarm is None:
        problems.append("alarm job is missing")
    else:
        for token in (
            "github.event.workflow_run.name == 'ci'",
            "github.event.workflow_run.event == 'merge_group'",
            "github.event.workflow_run.conclusion == 'failure'",
            "github.event.workflow_run.conclusion == 'success'",
            "github.event.workflow_run.event == 'pull_request'",
            "github.event_name == 'workflow_dispatch'",
            "github.event.pull_request.head.repo.full_name == github.repository",
            "gh pr edit \"$n\" -R \"$GITHUB_REPOSITORY\" --remove-label queue-red",
        ):
            if token not in alarm:
                problems.append(f"alarm job lost behaviour: {token}")
    if re.search(r"\bgh run cancel\b", active):
        problems.append("queue-alarm.yml uses gh run cancel instead of queue_sweep.py")
    return problems


issues = gaps(workflow)
if issues:
    print("FAIL: " + "; ".join(issues), file=sys.stderr)
    raise SystemExit(1)


def drop_sweep_job(text: str) -> str:
    marker = "\n  sweep:"
    if marker not in text:
        return text
    return text.split(marker, 1)[0] + "\n"


def drop_sweep_merge_guard(text: str) -> str:
    marker = "\n  sweep:"
    if marker not in text:
        return text
    head, tail = text.split(marker, 1)
    tail = tail.replace(
        "github.event.workflow_run.event == 'merge_group'",
        "github.event.workflow_run.event == 'push'",
        1,
    )
    return head + marker + tail


# Mutation controls: widening the workflow_run trigger (web/walk workflows, non-completed
# activity types), removing the sweep job, dropping its merge_group guard, or adding a direct
# push trigger must each be refused.
mutants = {
    "widened workflow_run activity types": workflow.replace(
        "types: [completed]", "types: [requested, in_progress, completed]", 1
    ),
    "web/walk workflows restored": workflow.replace(
        'workflows: ["ci"]', 'workflows: ["ci", "web", "walk"]', 1
    ),
    "missing sweep job": drop_sweep_job(workflow),
    "sweep without merge_group guard": drop_sweep_merge_guard(workflow),
    "direct push trigger": workflow.replace(
        "name: queue-alarm\n\non:\n",
        "name: queue-alarm\n\non:\n  push:\n    branches: [main]\n",
        1,
    ),
}
for name, mutant in mutants.items():
    if mutant == workflow:
        print(f"FAIL: mutation anchor missing for {name}", file=sys.stderr)
        raise SystemExit(1)
    if not gaps(mutant):
        print(f"FAIL: mutation control did not refuse {name}", file=sys.stderr)
        raise SystemExit(1)
print("ok: QATRIG.1.1 workflow_run trigger is ci completions only; pull_request synchronize and workflow_dispatch remain")
print("ok: QATRIG.1.2 the alarm job keeps the ci merge_group failure/success and ci pull_request failure conditions")
print("ok: QATRIG.1.3 widened workflow_run triggers (requested/in_progress types, web/walk workflows) are refused")
print("ok: ci-followup.queue-alarm.2 workflow_run covers ci completions for the sweep; alarm job, synchronize and dispatch remain")
PY
