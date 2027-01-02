#!/usr/bin/env bash
# Fixture matrix for scripts/ci/pr_state.py. A fake `gh` on PATH serves recorded JSON, so this
# runs offline (no network, no auth, no clock) and proves the four measured refusal classes:
#   pr-state.1  every visible check green, the code-scanning rule's CodeQL still pending
#   pr-state.2  a ruleset-required context has no check run on the head (ABSENT)
#               plus an armed PR with no queue entry, and a queued PR (position/state)
#   pr-state.3  the head ref was deleted (compare 404, no ls-remote ref): every other section
#               still prints and the blocker names the deleted ref
#   CI-HK.1     classic branch protection's nine live required contexts are unioned with the
#               ruleset's, listed with latest state, and a failed context blocks the verdict
#   prwait.1    --wait is ONE bounded check: it returns 0 when a pending context clears, 1 on a
#               blocker waiting cannot clear, 124 at the deadline, and prints one report
# Shape follows scripts/ci/tests/pr_contract.sh: mktemp, ok/bad, one fixture per case.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 scripts/ci/pr_state.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

mkdir -p "$tmp/bin"
cat >"$tmp/bin/gh" <<'FAKE'
#!/usr/bin/env bash
# Recorded responses keyed by call shape. Anything else is a test defect, not a silent pass.
args="$*"
case "$args" in
  "pr view "*) cat "$FIXTURE_DIR/pr_view.json" ;;
  "api graphql "*) cat "$FIXTURE_DIR/graphql.json" ;;
  "api repos/"*"/branches/"*"/protection")
    if [ -f "$FIXTURE_DIR/protection_500" ]; then
      echo "gh: Server Error (HTTP 500)" >&2
      exit 1
    fi
    cat "$FIXTURE_DIR/protection.json" ;;
  "api repos/"*"/rulesets/"*) cat "$FIXTURE_DIR/ruleset.json" ;;
  "api repos/"*"/rulesets") cat "$FIXTURE_DIR/rulesets.json" ;;
  "api repos/"*"/commits/"*"/check-runs"*)
    n_file="$FIXTURE_DIR/.check_runs_calls"
    n=$(( $(cat "$n_file" 2>/dev/null || echo 0) + 1 ))
    echo "$n" >"$n_file"
    if [ -f "$FIXTURE_DIR/check_runs.$n.json" ]; then
      cat "$FIXTURE_DIR/check_runs.$n.json"
    else
      cat "$FIXTURE_DIR/check_runs.json"
    fi ;;
  "api repos/"*"/compare/"*)
    if [ -f "$FIXTURE_DIR/compare_404" ]; then
      echo "gh: Not Found (HTTP 404)" >&2
      exit 1
    fi
    cat "$FIXTURE_DIR/compare.json" ;;
  *) echo "fake gh: unsupported call: $args" >&2; exit 99 ;;
esac
FAKE
chmod +x "$tmp/bin/gh"
# Fake git: the deleted-ref fixture answers `ls-remote` with no ref, keeping the matrix offline.
# Any other git call falls through to the real binary.
cat >"$tmp/bin/git" <<'FAKEGIT'
#!/usr/bin/env bash
if [ "$1" = "ls-remote" ]; then
  if [ -f "${FIXTURE_DIR:-}/head_ref_deleted" ]; then exit 0; fi
  if [ -f "${FIXTURE_DIR:-}/head_ref_present" ]; then
    printf 'deadbeef\trefs/heads/head\n'; exit 0
  fi
fi
exec /usr/bin/git "$@"
FAKEGIT
chmod +x "$tmp/bin/git"
export PATH="$tmp/bin:$PATH"

# fixture DIR CODEQL_STATUS CODEQL_CONCLUSION INCLUDE_CHECKS GRAPHQL_PR AUTO_MERGE
# The required set is the live shape: `checks`, `lint`, `dco`, plus the CodeQL code-scanning rule.
fixture() {
  local dir="$1" cql_status="$2" cql_conclusion="$3" include_checks="$4" gql_pr="$5" auto="$6"
  mkdir -p "$dir"
  cat >"$dir/rulesets.json" <<'EOF'
[{"id":9001,"name":"main","target":"branch"},{"id":9002,"name":"machine refs","target":"branch"}]
EOF
  cat >"$dir/protection.json" <<'EOF'
{"required_status_checks":{"contexts":[],"checks":[]}}
EOF
  cat >"$dir/ruleset.json" <<'EOF'
{"id":9001,"name":"main","rules":[
 {"type":"non_fast_forward"},
 {"type":"required_status_checks","parameters":{"required_status_checks":[{"context":"checks"},{"context":"lint"},{"context":"dco"}]}},
 {"type":"code_scanning","parameters":{"code_scanning_tools":[{"tool":"CodeQL","alerts_threshold":"errors","security_alerts_threshold":"high_or_higher"}]}},
 {"type":"merge_queue","parameters":{}}
]}
EOF
  cat >"$dir/compare.json" <<'EOF'
{"status":"diverged","ahead_by":2,"behind_by":1}
EOF
  cat >"$dir/pr_view.json" <<EOF
{"number":42,"state":"OPEN","mergeStateStatus":"BLOCKED","mergeable":"MERGEABLE","headRefOid":"aaa111","headRefName":"issue/42-x","baseRefName":"main","url":"https://github.com/nonagenticai/conveyor/pull/42","title":"fixture PR","autoMergeRequest":$auto}
EOF
  cat >"$dir/graphql.json" <<EOF
{"data":{"repository":{"pullRequest":{"id":"PR_x","mergeQueueEntry":$gql_pr}}}}
EOF
  local extra=""
  if [ "$include_checks" = 1 ]; then
    extra='{"id":3,"name":"checks","status":"completed","conclusion":"success","html_url":""},'
  fi
  cat >"$dir/check_runs.json" <<EOF
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 $extra{"id":4,"name":"CodeQL","status":"$cql_status","conclusion":$cql_conclusion,"html_url":""}
]}
EOF
}

check() { # NAME FIXTURE EXPR  (EXPR is python over `r`)
  local name="$1" dir="$2" expr="$3" out rc=0
  out=$(FIXTURE_DIR="$dir" $P 42 --repo nonagenticai/conveyor --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then bad "$name: reporter exited $rc: $out"; return; fi
  if OUT="$out" python3 -c "
import json, os, sys
r = json.loads(os.environ['OUT'])
sys.exit(0 if ($expr) else 1)
" 2>/dev/null; then ok "$name"; else bad "$name (expr: $expr)"; fi
}

human() { # NAME FIXTURE GREP
  local name="$1" dir="$2" needle="$3" out
  if out=$(FIXTURE_DIR="$dir" $P 42 --repo nonagenticai/conveyor 2>&1) && grep -qF -- "$needle" <<<"$out"; then
    ok "$name"
  else
    bad "$name (no '$needle')"
  fi
}

# @verify=PRSTATE.3
# @verify=pr-state.1
# Every visible check green, CodeQL still pending (the invisible blocker).
d="$tmp/codeql-pending"
fixture "$d" "in_progress" "null" 1 'null' 'null'
check "pr-state.1 all required contexts PASS and CodeQL pending is the blocker" "$d" \
  'r["required_contexts"] and all(c["state"] == "PASS" for c in r["required_contexts"]) and r["code_scanning"]["state"] == "pending" and r["verdict"] == "blocked" and any("code scanning" in b and "CodeQL" in b for b in r["blockers"])'
human "pr-state.1 the human report names the code-scanning blocker" "$d" "code scanning: CodeQL — pending"

# @verify=pr-state.2
# The ruleset requires `checks` and the head has no such check run.
d="$tmp/missing-context"
fixture "$d" "completed" '"success"' 0 'null' 'null'
check "pr-state.2 a missing required context reads ABSENT and blocks" "$d" \
  'any(c["context"] == "checks" and c["state"] == "ABSENT" for c in r["required_contexts"]) and any("checks" in b and "ABSENT" in b for b in r["blockers"]) and r["verdict"] == "blocked"'
human "pr-state.2 the human report prints ABSENT checks" "$d" "ABSENT   checks"

# armed, no queue entry.
d="$tmp/armed-no-queue"
fixture "$d" "completed" '"success"' 1 'null' '{"enabledAt":"2026-12-08T07:38:02Z","enabledBy":{"login":"app/nonagenticai-claude"}}'
check "an armed PR with no queue entry reports armed and not queued" "$d" \
  'r["auto_merge"]["armed"] is True and r["merge_queue"]["queued"] is False and r["verdict"] == "ready"'
human "the human report warns that armed is not an entry" "$d" "NOT QUEUED"

# queued.
d="$tmp/queued"
fixture "$d" "completed" '"success"' 1 '{"position":2,"state":"AWAITING_CHECKS","enqueuedAt":"2026-12-08T00:00:00Z"}' 'null'
check "a queued PR reports position and state" "$d" \
  'r["merge_queue"]["queued"] is True and r["merge_queue"]["position"] == 2 and r["merge_queue"]["state"] == "AWAITING_CHECKS" and r["verdict"] == "queued"'
human "the human report shows the queue position" "$d" "merge queue: position 2"

# @verify=PRSTATE.1
# @verify=PRSTATE.2
# @verify=pr-state.3
# The head branch was deleted while the PR was open: compare 404s and ls-remote has no ref.
# Every other section still prints; the blocker names the deleted ref and the restore command.
d="$tmp/deleted-head-ref"
fixture "$d" "completed" '"success"' 1 'null' 'null'
: >"$d/compare_404"
: >"$d/head_ref_deleted"
check "pr-state.3 a deleted head ref is named and the rest of the report still prints" "$d" \
  'r["head_ref_deleted"] is True and r["verdict"] == "blocked" and len(r["required_contexts"]) == 3 and r["code_scanning"]["state"] == "success" and any("is deleted" in b and "issue/42-x" in b and "git push origin" in b for b in r["blockers"])'
human "pr-state.3 the human report names the deleted head ref and its restore command" "$d" "head ref issue/42-x is deleted"
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  bad "--gate exits 0 on a deleted head ref"
else
  ok "--gate exits 1 on a deleted head ref"
fi

# @verify=CI-HK.1
# The live shape measured 2026-12-14: classic protection on `main` requires the nine contexts
# and ruleset main (27178695) carries only the merge_queue rule. One required context failed.
d="$tmp/classic-live-nine"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/protection.json" <<'EOF'
{"required_status_checks":{"contexts":["no-private-refs","image","secret-scan","service-image","walk-gate","web-gate","design-pack","checks-fast","checks"],"checks":[{"context":"no-private-refs"},{"context":"image"},{"context":"secret-scan"},{"context":"service-image"},{"context":"walk-gate"},{"context":"web-gate"},{"context":"design-pack"},{"context":"checks-fast"},{"context":"checks"}]}}
EOF
cat >"$d/ruleset.json" <<'EOF'
{"id":9001,"name":"main","rules":[{"type":"non_fast_forward"},{"type":"merge_queue","parameters":{}}]}
EOF
cat >"$d/check_runs.json" <<'EOF'
{"total_count":9,"check_runs":[
 {"id":1,"name":"no-private-refs","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"image","status":"completed","conclusion":"success","html_url":""},
 {"id":3,"name":"secret-scan","status":"completed","conclusion":"success","html_url":""},
 {"id":4,"name":"service-image","status":"completed","conclusion":"success","html_url":""},
 {"id":5,"name":"walk-gate","status":"completed","conclusion":"success","html_url":""},
 {"id":6,"name":"web-gate","status":"completed","conclusion":"success","html_url":""},
 {"id":7,"name":"design-pack","status":"completed","conclusion":"failure","html_url":""},
 {"id":8,"name":"checks-fast","status":"completed","conclusion":"success","html_url":""},
 {"id":9,"name":"checks","status":"completed","conclusion":"success","html_url":""}
]}
EOF
nine='["no-private-refs","image","secret-scan","service-image","walk-gate","web-gate","design-pack","checks-fast","checks"]'
check "CI-HK.1 classic protection nine contexts are unioned, listed and a failed one blocks" "$d" \
  "r[\"classic_protection\"][\"required_contexts\"] == $nine and r[\"ruleset\"][\"required_contexts\"] == [] and [c[\"context\"] for c in r[\"required_contexts\"]] == $nine and len(r[\"required_contexts\"]) == 9 and any(c[\"context\"] == \"design-pack\" and c[\"state\"] == \"FAIL\" and c[\"conclusion\"] == \"failure\" for c in r[\"required_contexts\"]) and any(\"design-pack\" in b and \"FAIL\" in b for b in r[\"blockers\"]) and r[\"verdict\"] == \"blocked\""
human "CI-HK.1 the human report prints the failing required context" "$d" "FAIL     design-pack"
human "CI-HK.1 the human report counts classic protection contexts" "$d" "classic branch protection (main): required contexts (9)"
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  bad "CI-HK.1 --gate exits 0 on a failed classic required context"
else
  ok "CI-HK.1 --gate exits 1 on a failed classic required context"
fi

# Union: classic protection and a ruleset required_status_checks rule dedupe by name.
d="$tmp/classic-ruleset-union"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/protection.json" <<'EOF'
{"required_status_checks":{"contexts":["checks","image"]}}
EOF
cat >"$d/ruleset.json" <<'EOF'
{"id":9001,"name":"main","rules":[
 {"type":"required_status_checks","parameters":{"required_status_checks":[{"context":"checks"},{"context":"lint"}]}},
 {"type":"merge_queue","parameters":{}}
]}
EOF
cat >"$d/check_runs.json" <<'EOF'
{"total_count":3,"check_runs":[
 {"id":1,"name":"checks","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"image","status":"completed","conclusion":"success","html_url":""},
 {"id":3,"name":"lint","status":"completed","conclusion":"success","html_url":""}
]}
EOF
check "CI-HK.1 classic protection and ruleset required contexts are unioned without duplicates" "$d" \
  'r["classic_protection"]["required_contexts"] == ["checks","image"] and r["ruleset"]["required_contexts"] == ["checks","lint"] and [c["context"] for c in r["required_contexts"]] == ["checks","image","lint"] and r["verdict"] == "ready"'

# --gate is opt-in: non-zero only when a blocker is named.
d="$tmp/missing-context"
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  bad "--gate exits 0 on a blocked PR"
else
  ok "--gate exits 1 on a blocked PR"
fi
d="$tmp/queued"
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  ok "--gate exits 0 on a ready/queued PR"
else
  bad "--gate exits non-zero on a ready/queued PR"
fi
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor >/dev/null 2>&1; then
  ok "no --gate always exits 0"
else
  bad "the default mode exited non-zero"
fi

# @verify=prwait.1
# ONE bounded check, not a poll loop. PR_STATE_WAIT_INTERVAL=0 makes the fixture instant.
export PR_STATE_WAIT_INTERVAL=0

# (a) a pending context clears on a later check -> exit 0, one report.
d="$tmp/wait-clears"
fixture "$d" "completed" '"success"' 0 'null' 'null'
cat >"$d/check_runs.2.json" <<'EOF'
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 {"id":3,"name":"checks","status":"completed","conclusion":"success","html_url":""},
 {"id":4,"name":"CodeQL","status":"completed","conclusion":"success","html_url":""}
]}
EOF
out=$(FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 30 2>/dev/null); rc=$?
reports=$(grep -c '^  verdict:' <<<"$out" || true)
if [ "$rc" -eq 0 ] && [ "$reports" -eq 1 ] && grep -q '^  verdict: ready' <<<"$out"; then
  ok "prwait.1 a pending context that clears exits 0 with one report"
else
  bad "prwait.1 expected exit 0 and one ready report (rc=$rc, reports=$reports)"
fi

# (b) nothing ever clears -> the deadline, exit 124.
d="$tmp/wait-deadline"
fixture "$d" "completed" '"success"' 0 'null' 'null'
PR_STATE_WAIT_INTERVAL=0.2 FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 1 >/dev/null 2>&1 || rc=$?
rc=${rc:-0}
if [ "$rc" -eq 124 ]; then ok "prwait.1 an unclearable pending context exits 124 at the deadline"
else bad "prwait.1 expected 124 at the deadline, got $rc"; fi

# (c) a failed context is terminal: no waiting, exit 1.
d="$tmp/wait-terminal"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/check_runs.json" <<'EOF'
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"failure","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 {"id":3,"name":"checks","status":"completed","conclusion":"success","html_url":""},
 {"id":4,"name":"CodeQL","status":"completed","conclusion":"success","html_url":""}
]}
EOF
calls_before=$(cat "$d/.check_runs_calls" 2>/dev/null || echo 0)
rc=0; out=$(FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 30 2>&1) || rc=$?
calls_after=$(cat "$d/.check_runs_calls" 2>/dev/null || echo 0)
if [ "$rc" -eq 1 ] && [ $((calls_after - calls_before)) -eq 1 ] && grep -q 'is FAIL' <<<"$out"; then
  ok "prwait.1 a failed context exits 1 after one check, not after the bound"
else
  bad "prwait.1 expected exit 1 after one check (rc=$rc, calls=$((calls_after - calls_before)))"
fi

# (d) the bound is capped, not honoured blindly.
out=$(FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 99999 2>&1) || true
if grep -q 'capped at 600s' <<<"$out"; then
  ok "prwait.1 --wait above the cap is clamped to 600s"
else
  bad "prwait.1 --wait 99999 was not clamped"
fi
unset PR_STATE_WAIT_INTERVAL

# @verify=ciflow.readiness.1
# @verify=ciflow.readiness.3
# Classic protection requires a code-owner review on the paths CODEOWNERS owns
# (.github/workflows/**, scripts/ci/**); the enqueue returned HTTP 422 "Waiting on code owner
# review from nonagenticai/maintainers" while every visible check was green (#3674).
d="$tmp/code-owner-waiting"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/protection.json" <<'EOF'
{"required_status_checks":{"contexts":[],"checks":[]},"required_pull_request_reviews":{"require_code_owner_reviews":true,"required_approving_review_count":0}}
EOF
cat >"$d/pr_view.json" <<'EOF'
{"number":42,"state":"OPEN","mergeStateStatus":"BLOCKED","mergeable":"MERGEABLE","headRefOid":"aaa111","headRefName":"issue/42-x","baseRefName":"main","url":"https://github.com/nonagenticai/conveyor/pull/42","title":"fixture PR","autoMergeRequest":null,"author":{"login":"app/nonagenticai-claude"},"files":[{"path":".github/workflows/foo.yml"}],"reviews":[]}
EOF
check "ciflow.readiness.1 a sensitive-path PR awaiting code-owner approval is blocked and names the team" "$d" \
  'r["reviews"]["code_owner_required"] is True and r["reviews"]["satisfied"] is False and any("nonagenticai/maintainers" in b and "code owner review" in b for b in r["blockers"]) and r["verdict"] == "blocked"'
human "ciflow.readiness.1 the human report names the pending team" "$d" "WAITING on nonagenticai/maintainers"
rc=0
FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 30 >/dev/null 2>&1 || rc=$?
if [ "$rc" -eq 1 ]; then ok "ciflow.readiness.1 --wait treats a pending code-owner review as terminal (exit 1)"
else bad "ciflow.readiness.1 --wait did not exit 1 on a pending code-owner review (rc=$rc)"; fi

# @verify=ciflow.readiness.2
d="$tmp/code-owner-approved"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/protection.json" <<'EOF'
{"required_status_checks":{"contexts":[],"checks":[]},"required_pull_request_reviews":{"require_code_owner_reviews":true,"required_approving_review_count":0}}
EOF
cat >"$d/pr_view.json" <<'EOF'
{"number":42,"state":"OPEN","mergeStateStatus":"CLEAN","mergeable":"MERGEABLE","headRefOid":"aaa111","headRefName":"issue/42-x","baseRefName":"main","url":"https://github.com/nonagenticai/conveyor/pull/42","title":"fixture PR","autoMergeRequest":null,"author":{"login":"app/nonagenticai-claude"},"files":[{"path":".github/workflows/foo.yml"}],"reviews":[{"state":"APPROVED","author":{"login":"georgiedekker"}}]}
EOF
check "ciflow.readiness.2 an approved sensitive-path PR stays ready" "$d" \
  'r["reviews"]["satisfied"] is True and r["verdict"] == "ready" and r["blockers"] == []'

d="$tmp/code-owner-not-owned"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/protection.json" <<'EOF'
{"required_status_checks":{"contexts":[],"checks":[]},"required_pull_request_reviews":{"require_code_owner_reviews":true,"required_approving_review_count":0}}
EOF
cat >"$d/pr_view.json" <<'EOF'
{"number":42,"state":"OPEN","mergeStateStatus":"CLEAN","mergeable":"MERGEABLE","headRefOid":"aaa111","headRefName":"issue/42-x","baseRefName":"main","url":"https://github.com/nonagenticai/conveyor/pull/42","title":"fixture PR","autoMergeRequest":null,"author":{"login":"app/nonagenticai-claude"},"files":[{"path":"crates/api/src/lib.rs"}],"reviews":[]}
EOF
check "ciflow.readiness.2 a PR outside the CODEOWNERS paths stays ready" "$d" \
  'r["reviews"]["satisfied"] is True and r["verdict"] == "ready" and r["blockers"] == []'


# @verify=ciflow.readiness.3
# An unreadable classic protection response (HTTP 500) still fails closed.
d="$tmp/protection-500"
fixture "$d" "completed" '"success"' 1 'null' 'null'
: >"$d/protection_500"
check "ciflow.readiness.3 an HTTP 500 protection response blocks and names the read failure" "$d" \
  'r["classic_protection"]["read_failed"] is True and r["verdict"] == "blocked" and any("classic branch protection" in b for b in r["blockers"])'
rc=0
FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1 || rc=$?
if [ "$rc" -eq 1 ]; then ok "ciflow.readiness.3 --gate exits 1 on a protection HTTP 500"
else bad "ciflow.readiness.3 --gate exited $rc on a protection HTTP 500"; fi

# @verify=prstate-dup.1
# One head, two check runs of the same required context, disagreeing. Measured 2027-01-02 on
# #4793 head 175f8a7e: id 164680024564 success and id 164675640467 failure. GitHub refused the
# enqueue with `Required status check "checks" is failing` while the highest-id rule reported
# PASS and `verdict: ready`. A disagreement is reported, not resolved.
d="$tmp/duplicate-disagreeing"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/check_runs.json" <<'EOF'
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 {"id":164680024564,"name":"checks","status":"completed","conclusion":"success","html_url":"","started_at":"2027-01-01T18:19:58Z","check_suite":{"id":143821797849}},
 {"id":164675640467,"name":"checks","status":"completed","conclusion":"failure","html_url":"","started_at":"2027-01-01T18:08:54Z","check_suite":{"id":143834803693}},
 {"id":4,"name":"CodeQL","status":"completed","conclusion":"success","html_url":""}
]}
EOF
check "prstate-dup.1 a passing and a failing run of one context report AMBIGUOUS and block" "$d" \
  'any(c["context"] == "checks" and c["state"] == "AMBIGUOUS" for c in r["required_contexts"]) and r["verdict"] == "blocked" and any("AMBIGUOUS" in b and "164680024564" in b and "164675640467" in b for b in r["blockers"])'
check "prstate-dup.1 the AMBIGUOUS row carries both runs with their ids and conclusions" "$d" \
  'any(c["context"] == "checks" and len(c.get("runs", [])) == 2 and {x["id"] for x in c["runs"]} == {164680024564, 164675640467} and {x["conclusion"] for x in c["runs"]} == {"success", "failure"} and {x["check_suite_id"] for x in c["runs"]} == {143821797849, 143834803693} for c in r["required_contexts"])'
human "prstate-dup.1 the human report prints AMBIGUOUS and names both check runs" "$d" "check-run 164675640467 suite 143834803693 failure"
if FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  bad "prstate-dup.1 --gate exits 0 on an AMBIGUOUS context"
else
  ok "prstate-dup.1 --gate exits 1 on an AMBIGUOUS context"
fi

# @verify=prstate-dup.2
# The benign duplicate stays green. A passing run beside a skipped one is routine on this
# repository's heads (measured across the merged heads on 2027-01-02) and must not block.
d="$tmp/duplicate-benign"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/check_runs.json" <<'EOF'
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 {"id":164680024564,"name":"checks","status":"completed","conclusion":"success","html_url":"","started_at":"2027-01-01T18:19:58Z","check_suite":{"id":143821797849}},
 {"id":164680024600,"name":"checks","status":"completed","conclusion":"skipped","html_url":"","started_at":"2027-01-01T17:33:22Z","check_suite":{"id":143834803693}},
 {"id":4,"name":"CodeQL","status":"completed","conclusion":"success","html_url":""}
]}
EOF
check "prstate-dup.2 two runs of one context that both pass report PASS and stay ready" "$d" \
  'any(c["context"] == "checks" and c["state"] == "PASS" for c in r["required_contexts"]) and not any("AMBIGUOUS" in b for b in r["blockers"]) and r["verdict"] == "ready"'

# @verify=prstate-dup.3
# The disagreement is terminal for a bounded wait: pushing the head clears it, time does not.
export PR_STATE_WAIT_INTERVAL=0
d="$tmp/duplicate-wait"
fixture "$d" "completed" '"success"' 1 'null' 'null'
cat >"$d/check_runs.json" <<'EOF'
{"total_count":4,"check_runs":[
 {"id":1,"name":"lint","status":"completed","conclusion":"success","html_url":""},
 {"id":2,"name":"dco","status":"completed","conclusion":"success","html_url":""},
 {"id":164680024564,"name":"checks","status":"completed","conclusion":"success","html_url":"","started_at":"2027-01-01T18:19:58Z","check_suite":{"id":143821797849}},
 {"id":164675640467,"name":"checks","status":"completed","conclusion":"failure","html_url":"","started_at":"2027-01-01T18:08:54Z","check_suite":{"id":143834803693}},
 {"id":4,"name":"CodeQL","status":"completed","conclusion":"success","html_url":""}
]}
EOF
rc=0
out=$(FIXTURE_DIR="$d" $P 42 --repo nonagenticai/conveyor --wait 30 2>&1) || rc=$?
reports=$(grep -c '^  verdict:' <<<"$out" || true)
if [ "$rc" -eq 1 ] && [ "$reports" -eq 1 ] && grep -q 'AMBIGUOUS' <<<"$out"; then
  ok "prstate-dup.3 a same-named disagreement exits 1 after one check, not at the deadline"
else
  bad "prstate-dup.3 expected exit 1 with one report (rc=$rc, reports=$reports)"
fi
unset PR_STATE_WAIT_INTERVAL

if [ "$fail" -ne 0 ]; then echo "pr_state fixture matrix FAILED"; exit 1; fi
echo "ok: CI-HK.1 classic protection is read, unioned with the ruleset, listed with states and blocks on failure"
echo "pr_state fixture matrix passed"
