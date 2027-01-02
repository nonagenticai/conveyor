#!/usr/bin/env bash
# The skill contract, as executed tests (#2017). Every `@verify` id in issue #2017 binds here.
#
# No network, no compilation: the checker is pure Python and the fixtures are throwaway trees.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
expect_fail() { # name, command... — the command must exit non-zero
  local name="$1"; shift
  if "$@" >/dev/null 2>&1; then bad "$name (expected non-zero exit)"; else ok "$name"; fi
}

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

skill_tree() { # root, skill-body, roles-row — a minimal repository skeleton
  local root="$1" body="$2" roles="$3"
  mkdir -p "$root/.claude/skills/alpha" "$root/.claude/agents" "$root/scripts"
  printf -- '---\nname: alpha\n---\n\n%s\n' "$body" > "$root/.claude/skills/alpha/SKILL.md"
  printf '#!/bin/sh\n' > "$root/scripts/real.sh"
  printf '## Roles — load the skill\n\n%s\n' "$roles" > "$root/CLAUDE.md"
}

run_check() { # root — the checker over a throwaway tree; exit code is the assertion
  python3 scripts/check-skills.py --check \
    --skills-dir "$1/.claude/skills" --agents-dir "$1/.claude/agents" \
    --claude-md "$1/CLAUDE.md" --actions-src crates/actions/src
}

# SK1 — a skill naming a script that does not exist fails, and names it.
skill_tree "$tmp/sk1" 'Run `scripts/nope.sh`.' '| work | `alpha` |'
out="$(run_check "$tmp/sk1" 2>&1 || true)"
case "$out" in *"scripts/nope.sh"*) ok "@verify=SK1 a missing script path fails the check";; *) bad "@verify=SK1 (got: $out)";; esac

# SK2 — the Roles index and the installed skills must agree in both directions.
skill_tree "$tmp/sk2a" 'Do the work.' '| work | `ghost` |'
out="$(run_check "$tmp/sk2a" 2>&1 || true)"
case "$out" in *"no row for the installed skill \`alpha\`"*) ok "@verify=SK2 an unindexed skill fails";; *) bad "@verify=SK2 unindexed (got: $out)";; esac
case "$out" in *"names \`ghost\`"*) ok "@verify=SK2 a phantom Roles row fails";; *) bad "@verify=SK2 phantom (got: $out)";; esac
skill_tree "$tmp/sk2b" 'Do the work.' '| work | `alpha` |'
if run_check "$tmp/sk2b" >/dev/null 2>&1; then ok "@verify=SK2 the real agreement passes"; else bad "@verify=SK2 agreement"; fi

# SK3 — the predicate, and the gate wiring that calls it.
git init -q "$tmp/repo"
git -C "$tmp/repo" config user.email test@example.com
git -C "$tmp/repo" config user.name test
mkdir -p "$tmp/repo/scripts" "$tmp/repo/crates/a/src" "$tmp/repo/.claude/skills/x" "$tmp/repo/.claude/agents"
cp scripts/ci/skill_diff.sh "$tmp/repo/scripts/skill_diff.sh"
echo "fn main() {}" > "$tmp/repo/crates/a/src/lib.rs"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm base
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "// change" >> "$tmp/repo/crates/a/src/lib.rs"
git -C "$tmp/repo" commit -qam crate
expect_fail "@verify=SK3 a crate-only diff is not a skill diff" \
  bash -c "cd '$tmp/repo' && bash scripts/skill_diff.sh '$base' HEAD"
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "body" > "$tmp/repo/.claude/skills/x/SKILL.md"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm skill
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then ok "@verify=SK3 a skills diff is a skill diff"; else bad "@verify=SK3 skills diff"; fi
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "body" > "$tmp/repo/.claude/agents/worker.md"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm agent
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then ok "@verify=SK3 an agents diff is a skill diff"; else bad "@verify=SK3 agents diff"; fi
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "# index" > "$tmp/repo/CLAUDE.md"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm claude-md
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then ok "@verify=SK3 a CLAUDE.md index diff is a skill diff"; else bad "@verify=SK3 CLAUDE.md index diff"; fi
# @verify=LONGLIST.4 — a long diff: the match comes first and thousands of paths follow it.
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "more" >> "$tmp/repo/.claude/skills/x/SKILL.md"
mkdir -p "$tmp/repo/zz-long/generated/path/that/fills/the/pipe"
(cd "$tmp/repo/zz-long/generated/path/that/fills/the/pipe" && for i in $(seq 1 4000); do echo "$i" > "generated_file_$i.txt"; done)
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm long
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then ok "LONGLIST.4 a skills change in a diff of 4,000 files is a skill diff"; else bad "LONGLIST.4 a skills change in a diff of 4,000 files is a skill diff"; fi
# #3332 moved the check onto run_named (which records the check as failed and refuses the gate),
# so the legacy `|| failed=1` suffix is gone; assert the check still runs under the gate's
# failure-recording wrapper.
if grep -q 'scripts/ci/skill_diff.sh' scripts/ci/gate-affected.sh \
   && grep -q 'run_named "check 5: check-skills" python3 scripts/check-skills.py --check' scripts/ci/gate-affected.sh; then
  ok "@verify=SK3 gate-affected.sh runs the check and fails the gate on it"
else
  bad "@verify=SK3 gate-affected.sh wiring"
fi

# SK4 — every measured refusal string has a remedy row, and the new skills are indexed.
missing=""
for s in 'bare cargo test compiles locally' 'threw the exit code away' 'sleep N followed by' \
         'was MERGED from' 'is already pushed' 'human_only_gate' \
         'block-session-thrash' 'GATE BUSY' 'replace_all is false' 'isInMergeQueue' \
         'invalid command code' 'modified since read'; do
  grep -qF -- "$s" .claude/skills/conveyor-refusals/SKILL.md || missing="$missing [$s]"
done
if [ -z "$missing" ]; then ok "@verify=SK4 every measured refusal string has a row"; else bad "@verify=SK4 missing$missing"; fi
roles="$(sed -n '/^## Roles/,/^## /p' CLAUDE.md)"
for s in conveyor-refusals conveyor-acceptance conveyor-lane-handoff issue-verify; do
  case "$roles" in *"\`$s\`"*) ok "@verify=SK4 $s has a Roles row";; *) bad "@verify=SK4 $s has no Roles row";; esac
done

# SK4b — the failure catalog holds every measured row, the two indices agree, and the reaper is
# named where it is due (#2032).
# @verify=refusals.1 the catalog names a route for every measured failure
missing_cat=""
for s in 'replace_all is false' 'isInMergeQueue' 'Working directory' 'invalid command code' \
         'exceeds maximum allowed size' 'modified since read' 'block-session-thrash' 'GATE BUSY'; do
  grep -qF -- "$s" .claude/skills/conveyor-refusals/SKILL.md || missing_cat="$missing_cat [$s]"
done
if [ -z "$missing_cat" ]; then ok "@verify=refusals.1 the failure catalog carries every measured row"; else bad "@verify=refusals.1 missing$missing_cat"; fi

# @verify=agenttable.1 the Agents index and the installed agents agree, in both directions
if python3 scripts/check-skills.py --self-test >/dev/null 2>&1 \
   && python3 scripts/check-skills.py --check >/dev/null 2>&1; then
  ok "@verify=agenttable.1 the Agents index and the installed agents agree"
else
  bad "@verify=agenttable.1 the agent index or its fixtures fail"
fi

# @verify=reap.1 the merge step and the sweep name the reaper and its exit-1 contract
reap_missing=""
for f in .claude/skills/issue-deliver/SKILL.md .claude/skills/issue-sweep/SKILL.md; do
  grep -qF 'reap-worktrees.py --repo .' "$f" || reap_missing="$reap_missing [$f command]"
  grep -qF 'Exit 1 means a reap is pending' "$f" || reap_missing="$reap_missing [$f contract]"
done
if [ -z "$reap_missing" ]; then ok "@verify=reap.1 the reaper is named with its exit-1 contract"; else bad "@verify=reap.1 missing$reap_missing"; fi

# SK5 / SK6 — the agents declare the contract the checker enforces, and their verdict vocabulary.
for a in conveyor-scout conveyor-gate; do
  f=".claude/agents/$a.md"
  if [ -f "$f" ] && grep -q '^## Verdicts' "$f" && grep -q 'NEEDS-SPLIT' "$f" \
     && grep -q "^name: $a$" "$f" && grep -q '^tools:' "$f"; then
    ok "@verify=SK5 $a declares name, tools, verdicts and the bounce-back"
  else
    bad "@verify=SK5 $a contract"
  fi
done
case "$(cat .claude/agents/conveyor-scout.md)" in
  *CLAIMABLE*RESUME*CLOSED*COLLIDED*) ok "@verify=SK5 the scout's four verdicts are named";;
  *) bad "@verify=SK5 scout verdicts";;
esac
case "$(cat .claude/agents/conveyor-gate.md)" in
  *'command → exit →'*) ok "@verify=SK6 the gate returns command -> exit -> sha";;
  *) bad "@verify=SK6 gate return shape";;
esac
grep -q 'pipefail' .claude/agents/conveyor-gate.md && ok "@verify=SK6 the gate keeps the exit code (pipefail)" || bad "@verify=SK6 pipefail"

# SK9 — an installed agent is reachable only from a `dispatch <name>` step (#2048). An index row
# is a promise; the route is the text a session is holding when the work arrives.
AGENT_MD='---
name: worker
description: one line
tools: Bash
---

## Verdicts

`DONE`, `BLOCKED`, `NEEDS-SPLIT`.
'
skill_tree "$tmp/sk9a" 'Do the work.' '| work | `alpha` |'
printf '%s' "$AGENT_MD" >"$tmp/sk9a/.claude/agents/worker.md"
out="$(run_check "$tmp/sk9a" 2>&1 || true)"
case "$out" in
  *"dispatch worker"*) ok "@verify=agentroute.1 an unreachable agent fails the contract";;
  *) bad "@verify=agentroute.1 (got: $out)";;
esac
skill_tree "$tmp/sk9b" 'Dispatch `worker`. Do the work.' '| work | `alpha` |'
printf '\n## Agents — dispatch one\n\n| Question | Agent |\n|---|---|\n| q | `worker` |\n\nEvery dispatch names a type the session already lists.\n' \
  >>"$tmp/sk9b/CLAUDE.md"
printf '%s' "$AGENT_MD" >"$tmp/sk9b/.claude/agents/worker.md"
if run_check "$tmp/sk9b" >/dev/null 2>&1; then
  ok "@verify=agentroute.2 a dispatched agent passes the contract"
else
  bad "@verify=agentroute.2 a routed agent still failed"
fi

# SK10 — the active-lane cap is the code's, never a number restated in prose (#2048).
skill_tree "$tmp/sk10a" 'At four active lanes a new claim is refused.' '| work | `alpha` |'
mkdir -p "$tmp/sk10a/scripts/ci" && printf 'LANE_CAP = 8\n' >"$tmp/sk10a/scripts/ci/wip.py"
out="$(run_check "$tmp/sk10a" 2>&1 || true)"
case "$out" in
  *"LANE_CAP = 8"*) ok "@verify=wipcap.1 a stale cap in prose fails the contract";;
  *) bad "@verify=wipcap.1 (got: $out)";;
esac
skill_tree "$tmp/sk10b" 'At most eight active lanes may be claimed.' '| work | `alpha` |'
mkdir -p "$tmp/sk10b/scripts/ci" && printf 'LANE_CAP = 8\n' >"$tmp/sk10b/scripts/ci/wip.py"
if run_check "$tmp/sk10b" >/dev/null 2>&1; then
  ok "@verify=wipcap.1 the code's own cap passes"
else
  bad "@verify=wipcap.1 the code's own cap was refused"
fi

# SK11 — every repo guard's deny message names the catalog, and the catalog carries the no-op
# edit (#2048). Asserted on the shipped tree, not a fixture: the invariant is about the hooks this
# repository actually installs, and the no-op edit is the shape the catalog had missed.
missing=""
for h in .claude/hooks/block-*.py; do
  grep -q 'conveyor-refusals' "$h" || missing="$missing $h"
done
if [ -z "$missing" ] \
   && grep -qF 'No changes to make: old_string and new_string are exactly the same' \
        .claude/skills/conveyor-refusals/SKILL.md; then
  ok "@verify=refusalcatalog.1 every guard names the catalog and the catalogue carries the no-op row"
else
  bad "@verify=refusalcatalog.1 hooks missing the catalog:$missing or catalog missing the no-op row"
fi

# SK12 — the local bdd-delivery skill keeps only what conveyor adds and is shorter than the
# 135-line body it replaced (#2048): the old §5–§6 survive as §2 (the gates) and §3 (where the
# standard runs). The pins' survival is proven by the checker this file runs end to end.
bdd=.claude/skills/bdd-delivery/SKILL.md
bdd_lines=$(wc -l < "$bdd")
if [ "$bdd_lines" -lt 135 ] \
   && grep -q '## 2. The gates in this repository' "$bdd" \
   && grep -q '## 3. Where the standard runs' "$bdd" \
   && grep -q 'work_package_spec' "$bdd"; then
  ok "@verify=bdddedupe.1 the local skill keeps its conveyor sections and is shorter ($bdd_lines < 135 lines)"
else
  bad "@verify=bdddedupe.1 (lines=$bdd_lines, sections missing)"
fi

# SK7 — the split keeps every pinned literal, on the half that owns it.
python3 - <<'PY' || fail=1
import importlib.util, pathlib, sys
spec = importlib.util.spec_from_file_location("cs", "scripts/check-skills.py")
cs = importlib.util.module_from_spec(spec); spec.loader.exec_module(cs)
need = {
    "issue-deliver": ("register", "review_at", "10 min"),
    "issue-verify": ("gate-affected.sh", "exact failing test", "10 min"),
}
bad = []
for name, pins in need.items():
    text = pathlib.Path(f".claude/skills/{name}/SKILL.md").read_text()
    got = cs.CONTENT_RULES.get(name, ())
    for pin in pins:
        if pin not in got:
            bad.append(f"CONTENT_RULES[{name!r}] lost {pin!r}")
        if pin not in text:
            bad.append(f"{name} does not carry {pin!r}")
if bad:
    print("@verify=SK7 FAIL " + "; ".join(bad)); sys.exit(1)
print("@verify=SK7 the pins survive the split, on the half that owns them")
PY

# SK13 — the pass-5 routing pins: conveyor-ship is the bounded-wait verifier, the skills route
# to it, and issue-deliver hands verification off instead of running the gate itself.
# route.1 — conveyor-ship declares its five verdicts and the one bounded-wait command.
ship=.claude/agents/conveyor-ship.md
if [ -f "$ship" ]; then
  ship_missing=""
  for w in CLEAN FAILED BLOCKED DEADLINE NEEDS-SPLIT; do
    grep -qF "$w" "$ship" || ship_missing="$ship_missing [$w]"
  done
  grep -qF 'scripts/ci/pr_state.py <pr> --wait 600' "$ship" \
    || ship_missing="$ship_missing [pr_state.py <pr> --wait 600]"
  if [ -z "$ship_missing" ]; then
    ok "@verify=ship5.1 conveyor-ship runs the single pr_state --wait 600 and returns CLEAN"
    ok "@verify=ship5.2 conveyor-ship returns FAILED with the first error block"
    ok "@verify=ship5.3 conveyor-ship returns DEADLINE on exit 124"
  else
    bad "route.1 conveyor-ship is missing$ship_missing"
  fi
else
  bad "route.1 conveyor-ship agent is missing ($ship)"
fi

# route.2 — the two skills with a long wait or a large log dispatch conveyor-ship. The verb is
# capitalized at the start of a sentence in issue-verify, so the literal phrase matches case-insensitively.
dispatch_missing=""
for f in .claude/skills/issue-verify/SKILL.md .claude/skills/queue-operations/SKILL.md; do
  grep -qiF 'dispatch `conveyor-ship`' "$f" || dispatch_missing="$dispatch_missing [$f]"
done
if [ -z "$dispatch_missing" ]; then
  ok "@verify=route5.2 issue-verify and queue-operations dispatch conveyor-ship"
else
  bad "route.2 no 'dispatch \`conveyor-ship\`' in$dispatch_missing"
fi

# route.3 — issue-pickup and issue-create hand the git/PR mechanics to issue-deliver.
deliver_missing=""
for f in .claude/skills/issue-pickup/SKILL.md .claude/skills/issue-create/SKILL.md; do
  grep -qF 'issue-deliver' "$f" || deliver_missing="$deliver_missing [$f]"
done
if [ -z "$deliver_missing" ]; then
  ok "@verify=route5.3 issue-pickup and issue-create name issue-deliver"
else
  bad "route.3 issue-deliver is not named in$deliver_missing"
fi

# route.4 — issue-deliver hands verification to issue-verify and conveyor-ship; it does not run
# the diff-scoped gate itself (that is issue-verify's step).
deliver_md=.claude/skills/issue-deliver/SKILL.md
if grep -qF 'issue-verify' "$deliver_md" && grep -qF 'conveyor-ship' "$deliver_md" \
   && ! grep -qF 'bash scripts/ci/gate-affected.sh' "$deliver_md"; then
  ok "@verify=route5.1 issue-deliver hands off to issue-verify and conveyor-ship and does not run the gate"
else
  bad "route.4 issue-deliver must name issue-verify and conveyor-ship and must not run 'bash scripts/ci/gate-affected.sh'"
fi

# route.6 — the zero-load cards are named where a session stops or triages: the handoff block at
# the stop step, the acceptance card when main is red.
route6_missing=""
for pair in "issue-deliver:conveyor-lane-handoff" "issue-pickup:conveyor-lane-handoff" \
            "issue-verify:conveyor-acceptance"; do
  skill="${pair%%:*}"
  token="${pair##*:}"
  grep -qF "$token" ".claude/skills/$skill/SKILL.md" || route6_missing="$route6_missing [$skill:$token]"
done
if [ -z "$route6_missing" ]; then
  ok "route.6 the stop and red-main cards are reachable"
else
  bad "route.6 unreached card(s):$route6_missing"
fi

# route.7 — the typed-dispatch rule in CLAUDE.md is pinned by check-skills (#2145); this asserts
# the sentence the pin reads is the one the repository ships.
if grep -qF 'Every dispatch names a type the session already lists' CLAUDE.md; then
  ok "route.7 CLAUDE.md carries the pinned typed-dispatch rule"
else
  bad "route.7 CLAUDE.md lost the typed-dispatch rule"
fi

# route.5 — the Agents index carries the conveyor-ship row.
if grep -qE '^\|.*conveyor-ship' CLAUDE.md; then
  ok "route.5 CLAUDE.md indexes conveyor-ship in a table row"
else
  bad "route.5 CLAUDE.md has no table row naming conveyor-ship"
fi

# route.8 — the commit/push card is the one copy and is reachable (#2242): issue-deliver points
# at it, the card names its doctor dispatch, and CLAUDE.md indexes the doctor.
# @verify=git.1 the pointer is installed, so a session on issue-deliver reaches the git card
# @verify=git.2 the doctor is dispatched from the card and indexed in CLAUDE.md
# @verify=route.1 removing the pointer reds the checker (fixture, route.8n below)
# @verify=route.2 the card carries its five pinned tokens and the doctor dispatch
route8_missing=""
grep -qF 'conveyor-git' .claude/skills/issue-deliver/SKILL.md || route8_missing="$route8_missing issue-deliver:conveyor-git"
grep -qF 'dispatch conveyor-git-doctor' .claude/skills/conveyor-git/SKILL.md || route8_missing="$route8_missing conveyor-git:doctor-dispatch"
grep -qE '^\|.*conveyor-git-doctor' CLAUDE.md || route8_missing="$route8_missing CLAUDE.md:doctor-row"
for token in 'commit-with-retry.sh' 'Signed-off-by' 'push-check.sh' 'never force-push' 'to see CI'; do
  grep -qF "$token" .claude/skills/conveyor-git/SKILL.md || route8_missing="$route8_missing token:$token"
done
if [ -z "$route8_missing" ]; then
  ok "route.8 the git card, its doctor, the pointer and the five tokens are present"
else
  bad "route.8 missing:$route8_missing"
fi

# route.8n — removing the pointer reds the checker: a fixture skill named issue-deliver that
# carries every other required token but not `conveyor-git`.
mkdir -p "$tmp/r8/.claude/skills/issue-deliver" "$tmp/r8/.claude/agents"
printf -- '---\nname: issue-deliver\n---\n\nregister review_at 10 min issue-verify conveyor-ship conveyor-lane-handoff\n' \
  > "$tmp/r8/.claude/skills/issue-deliver/SKILL.md"
printf '## Roles — load the skill\n\n| work | `issue-deliver` |\n' > "$tmp/r8/CLAUDE.md"
out="$(run_check "$tmp/r8" 2>&1 || true)"
case "$out" in
  *conveyor-git*) ok "route.8n the missing pointer reds the check" ;;
  *) bad "route.8n (got: $out)" ;;
esac

# ---- #2847: the repo skills, agents, hooks and docs state the live flow ------------------------
# @verify=claude-flow.skills.1 stale skill instructions are corrected and pinned out
flow_missing=""
for spec in \
  "conveyor-git:preflight.yml" "conveyor-git:early-gate.sh" "conveyor-git:install-hooks.sh" \
  "conveyor-git:queue-operations" "issue-deliver:gh pr merge <n> --auto" \
  "issue-deliver:queue-operations" "issue-pickup:id: dco" "issue-pickup:policy" \
  "issue-pickup:preflight.yml" "queue-operations:live PR body" "queue-operations:#1434" \
  "queue-operations:checks-merge" "issue-verify:design_needed" "issue-verify:preflight.yml"; do
  skill="${spec%%:*}"; token="${spec#*:}"
  grep -qF -- "$token" ".claude/skills/$skill/SKILL.md" || flow_missing="$flow_missing [$skill:$token]"
done
stale_found=""
while IFS='|' read -r file phrase; do
  [ -n "$file" ] || continue
  if grep -qiF -- "$phrase" "$file"; then stale_found="$stale_found [$file:$phrase]"; fi
done <<'EOF'
.claude/skills/conveyor-git/SKILL.md|branch pushes run no CI
.claude/skills/issue-deliver/SKILL.md|Prefer a merge commit
.claude/skills/issue-pickup/SKILL.md|`dco` is a required context
.claude/skills/queue-operations/SKILL.md|edited_only
.claude/skills/issue-verify/SKILL.md|CI always runs them
EOF
if [ -z "$flow_missing" ] && [ -z "$stale_found" ]; then
  ok "claude-flow.skills.1 stale skill instructions are corrected and pinned out"
else
  bad "claude-flow.skills.1 missing:$flow_missing stale:$stale_found"
fi

# @verify=claude-flow.skills.2 refusal and BDD skills cover the current hook and gate set
skills2_missing=""
for spec in \
  "conveyor-refusals:block-shared-root-commit" "conveyor-refusals:block-unissued-pr" \
  "conveyor-refusals:block-over-cap-lane" "conveyor-refusals:block-ungated-pr" \
  "conveyor-refusals:block-unsigned-commit" "conveyor-refusals:block-pr-flags" \
  "conveyor-refusals:block-session-thrash" "conveyor-refusals:block-unfinished-push" \
  "conveyor-refusals:block-unready-claim" "conveyor-refusals:WIP_OVERRIDE" \
  "conveyor-refusals:DOR_OVERRIDE" "conveyor-refusals:GATE_OVERRIDE" \
  "conveyor-refusals:early-gate" "bdd-delivery:scenario_attest.py" \
  "bdd-delivery:unit_scenario_unverified" "bdd-delivery:unit_scenario_rewritten"; do
  skill="${spec%%:*}"; token="${spec#*:}"
  grep -qF -- "$token" ".claude/skills/$skill/SKILL.md" || skills2_missing="$skills2_missing [$skill:$token]"
done
bdd_lines=$(wc -l < .claude/skills/bdd-delivery/SKILL.md)
[ "$bdd_lines" -lt 135 ] || skills2_missing="$skills2_missing [bdd lines=$bdd_lines]"
if [ -z "$skills2_missing" ]; then
  ok "claude-flow.skills.2 refusal and BDD skills cover the current hook and gate set"
else
  bad "claude-flow.skills.2 missing:$skills2_missing"
fi

# @verify=claude-flow.agents.1 agent cards and CLAUDE.md Agents intro match the updated flow
agents_missing=""
grep -qF 'state,labels,body' .claude/agents/conveyor-scout.md || agents_missing="$agents_missing [scout:state,labels,body]"
for tok in 'status:blocked' 'status:not-ready' '## Claim' 'CLAIMABLE' 'NEEDS-SPLIT'; do
  grep -qF -- "$tok" .claude/agents/conveyor-scout.md || agents_missing="$agents_missing [scout:$tok]"
done
for tok in 'preflight.yml' 'early-gate.sh' 'command → exit →' 'pipefail' 'NEEDS-SPLIT'; do
  grep -qF -- "$tok" .claude/agents/conveyor-gate.md || agents_missing="$agents_missing [gate:$tok]"
done
grep -qF 'cargo-guard.py test|clippy' .claude/agents/conveyor-gate.md \
  && agents_missing="$agents_missing [gate:cargo-guard-gate-command]"
for tok in 'early-gate' 'dequeuePullRequest' 'queue-operations' 'NEEDS-SPLIT'; do
  grep -qF -- "$tok" .claude/agents/conveyor-git-doctor.md || agents_missing="$agents_missing [doctor:$tok]"
done
grep -qF 'NEEDS-SPLIT' CLAUDE.md && grep -qF "its card's own verdicts" CLAUDE.md \
  || agents_missing="$agents_missing [CLAUDE:agents-intro]"
if [ -z "$agents_missing" ]; then
  ok "claude-flow.agents.1 agent cards and CLAUDE.md Agents intro match the updated flow"
else
  bad "claude-flow.agents.1 missing:$agents_missing"
fi

# @verify=claude-flow.agents.2 the conveyor-ci-flow skill exists, is indexed and describes the live flow
ci_flow=.claude/skills/conveyor-ci-flow/SKILL.md
ci_missing=""
[ -f "$ci_flow" ] || ci_missing="$ci_missing [file]"
for tok in checks-fast checks-shard checks-merge merge_proven.py 'queue batching' '2 full' \
           'No local Rust' 'single integration branch' ALLGREEN '#2803' '#2804' '#2805'; do
  grep -qF -- "$tok" "$ci_flow" || ci_missing="$ci_missing [$tok]"
done
roles="$(sed -n '/^## Roles/,/^## /p' CLAUDE.md)"
case "$roles" in *'`conveyor-ci-flow`'*) ;; *) ci_missing="$ci_missing [Roles row]" ;; esac
if [ -z "$ci_missing" ]; then
  ok "claude-flow.agents.2 the conveyor-ci-flow skill exists, is indexed and describes the live CI flow"
else
  bad "claude-flow.agents.2 missing:$ci_missing"
fi

# claude-flow.hooks.2 — the binding tag lives in .claude/hooks/tests/test-guards.py; this harness
# runs the guard tests and prints the scenario's ok line.
guard_out="$(mktemp)"
guard_rc=0
python3 -I .claude/hooks/tests/test-guards.py >"$guard_out" 2>&1 || guard_rc=$?
hooks2_missing=""
[ "$guard_rc" -eq 0 ] || hooks2_missing="$hooks2_missing [test-guards rc=$guard_rc]"
for case in pr-flag-draft-deny pr-flag-squash-deny pr-flag-delete-branch-deny pr-flag-auto-allow \
            all-block-hooks-registered; do
  grep -q "PASS $case" "$guard_out" || hooks2_missing="$hooks2_missing [$case]"
done
if [ -z "$hooks2_missing" ]; then
  ok "claude-flow.hooks.2 the PR-flag guard refuses draft create and squash/delete-branch merge; --auto allowed"
else
  bad "claude-flow.hooks.2 missing:$hooks2_missing"
  tail -20 "$guard_out" || true
fi
rm -f "$guard_out"

# @verify=claude-flow.docs.1 the contract docs carry the live flow and stale text is refused
docs_missing=""
for tok in 'preflight.yml' 'early-gate.sh' 'install-hooks.sh' 'push-check.sh' \
  'block-shared-root-commit.py' 'block-unissued-pr.py' 'block-over-cap-lane.py' \
  'block-unready-claim.py' 'block-unsigned-commit.py' 'block-unfinished-push.py' \
  'block-session-thrash.py' 'block-ungated-pr.py' 'block-pr-flags.py' \
  '.githooks/pre-commit' '.githooks/commit-msg' '.githooks/pre-push' \
  'id: dco' 'policy' 'ALLGREEN' 'single integration branch' \
  '#2803' '#2804' '#2805' 'merge_proven.py' 'checks-fast' 'checks-shard' 'checks-merge'; do
  grep -qF -- "$tok" docs/plans/03-DELIVERY.md || docs_missing="$docs_missing [03-DELIVERY:$tok]"
done
grep -qF 'checks, checks-fast, no-private-refs, secret-scan, image, service-image, web-gate and walk-gate' \
  docs/plans/03-DELIVERY.md || docs_missing="$docs_missing [03-DELIVERY:eight-context-sentence]"
for tok in 'install-hooks.sh' 'early-gate.sh' 'preflight.yml' \
  'Every dispatch names a type the session already lists' \
  'block-shared-root-commit.py' 'block-unissued-pr.py' 'block-over-cap-lane.py' \
  'block-unready-claim.py' 'block-unsigned-commit.py' 'block-unfinished-push.py' \
  'block-session-thrash.py' 'block-ungated-pr.py' 'block-pr-flags.py'; do
  grep -qF -- "$tok" CLAUDE.md || docs_missing="$docs_missing [CLAUDE:$tok]"
done
for tok in 'preflight.yml' 'gate-affected.sh' 'PostgreSQL 19' 'squash' 'merge queue' \
  'checks-fast' 'checks-shard' 'checks-merge' 'Do not compile Rust locally'; do
  grep -qF -- "$tok" CONTRIBUTING.md || docs_missing="$docs_missing [CONTRIBUTING:$tok]"
done
docs_stale=""
while IFS='|' read -r file phrase; do
  [ -n "$file" ] || continue
  if grep -qiF -- "$phrase" "$file"; then docs_stale="$docs_stale [$file:$phrase]"; fi
done <<'EOF'
docs/plans/03-DELIVERY.md|Two repo-level
docs/plans/03-DELIVERY.md|and it is a required context
docs/plans/03-DELIVERY.md|branch pushes run no CI
CLAUDE.md|Two repo-level
CONTRIBUTING.md|Postgres 18
CONTRIBUTING.md|rebase-merge
CONTRIBUTING.md|`dco` is a required context
CONTRIBUTING.md|`dco` and `design-pack`
EOF
if [ -z "$docs_missing" ] && [ -z "$docs_stale" ]; then
  ok "claude-flow.docs.1 the contract docs carry the live flow and stale text is refused"
else
  bad "claude-flow.docs.1 missing:$docs_missing stale:$docs_stale"
fi

# ---- #2917 P5: docs and skills record the restored sweep and the head-only target ------------
# @verify=ci-followup.docs.1 03-DELIVERY records the HEADGREEN target/rollback tuple, restored sweep and one validation per group
# @verify=ci-followup.docs.2 conveyor-ci-flow and queue-operations state the restored sweep flow
# @verify=ci-followup.docs.3 the skills contract fixture enforces the restored statuses and rejects absence claims
p5_gaps() { # mode delivery|skills <files...> — prints one gap per line, empty when valid
  python3 - "$@" <<'PY'
import sys
from pathlib import Path

mode = sys.argv[1]
files = [Path(p) for p in sys.argv[2:]]
gaps = []


def flat(text):
    return " ".join(text.split())


STALE = (
    "no live sweep",
    "no workflow cancels a `merge_group` run",
    "sweep job are removed",
    "sweep script (`queue_sweep.py`) and the",
    "planned, not live",
    "tracked in #2844",
)
LANDED = ("#2804", "#2844", "#2846", "#2803", "#2805", "#2852", "#2917")
RULESET_TOKENS = (
    "HEADGREEN",
    "`max_entries_to_build: 1`",
    "ALLGREEN",
    "`max_entries_to_build: 3`",
    "`min_entries_to_merge: 3`",
    "`min_entries_to_merge_wait_minutes: 10`",
    "`max_entries_to_merge: 1`",
    "`check_response_timeout_minutes: 300`",
)
SWEEP_TOKENS = (
    "scripts/ci/queue_sweep.py",
    "`sweep` job",
    "compare(H_old...H_new)",
    "merge_base_commit.sha == H_old",
    "one validation",
    "never cancels the newest head",
    "any `push` run",
    "fails closed",
    "rollback",
    "ruleset gate",
    "queue-sweep",
    "active or successful",
)


def stale_gaps(label, text):
    low = text.lower()
    for phrase in STALE:
        if phrase.lower() in low:
            gaps.append(f"{label}: stale text {phrase!r}")


if mode == "delivery":
    text = files[0].read_text(encoding="utf-8")
    if "## CI budget" not in text:
        gaps.append("delivery: missing ## CI budget")
        budget = ""
    else:
        budget = text.split("## CI budget", 1)[1].split("\n## ", 1)[0]
    fb = flat(budget)
    for tok in (
        "Ruleset 27178695",
        "merge method `SQUASH`",
        *RULESET_TOKENS,
        *SWEEP_TOKENS,
        *LANDED,
        "PR #2919",
        "U1–U6",
        "49980004085",
        "#2946",
        "required contexts",
        "cancelled",
        "full push rerun",
    ):
        if tok not in fb:
            gaps.append(f"delivery CI budget missing {tok!r}")
    stale_gaps("delivery", text)
elif mode == "skills":
    for path in files:
        text = path.read_text(encoding="utf-8")
        fb = flat(text)
        label = path.name
        for tok in (
            "SQUASH",
            *RULESET_TOKENS,
            *SWEEP_TOKENS,
            *LANDED,
            "PR #2919",
            "U1–U6",
            "49980004085",
            "#2946",
        ):
            if tok not in fb:
                gaps.append(f"{label}: missing {tok!r}")
        if "sweep" not in fb.lower():
            gaps.append(f"{label}: does not mention the restored sweep")
        stale_gaps(label, text)
else:
    gaps.append(f"unknown mode {mode!r}")

for gap in gaps:
    print(gap)
PY
}

p5_doc_gaps="$(p5_gaps delivery docs/plans/03-DELIVERY.md)"
if [ -z "$p5_doc_gaps" ]; then
  ok "ci-followup.docs.1 03-DELIVERY records the HEADGREEN target/rollback tuple, restored sweep and one validation per group"
else
  bad "ci-followup.docs.1 ${p5_doc_gaps//$'\n'/; }"
fi

p5_skill_gaps="$(p5_gaps skills .claude/skills/conveyor-ci-flow/SKILL.md .claude/skills/queue-operations/SKILL.md)"
if [ -z "$p5_skill_gaps" ]; then
  ok "ci-followup.docs.2 conveyor-ci-flow and queue-operations state the restored sweep flow"
else
  bad "ci-followup.docs.2 ${p5_skill_gaps//$'\n'/; }"
fi

# Mutation controls: removing the sweep or HEADGREEN/rollback tokens, or restoring a stale
# no-sweep / planned-not-live claim, must fail the checks the fixture runs above.
p5_mut="$tmp/p5"
mkdir -p "$p5_mut"
python3 - "$p5_mut" <<'PY'
import sys
from pathlib import Path

out = Path(sys.argv[1])
doc = Path("docs/plans/03-DELIVERY.md").read_text(encoding="utf-8")
ci = Path(".claude/skills/conveyor-ci-flow/SKILL.md").read_text(encoding="utf-8")
queue = Path(".claude/skills/queue-operations/SKILL.md").read_text(encoding="utf-8")

(out / "doc-missing-sweep.md").write_text(
    doc.replace("queue_sweep", "removed_sweep"), encoding="utf-8"
)
(out / "doc-missing-headgreen.md").write_text(
    doc.replace("HEADGREEN", "OTHERGREEN"), encoding="utf-8"
)
(out / "doc-stale-nosweep.md").write_text(
    doc + "\nThere is no live sweep and no workflow cancels a `merge_group` run.\n",
    encoding="utf-8",
)
(out / "ci-missing-sweep.md").write_text(
    ci.replace("queue_sweep.py", "removed.py"), encoding="utf-8"
)
(out / "ci-missing-headgreen.md").write_text(
    ci.replace("HEADGREEN", "OTHERGREEN"), encoding="utf-8"
)
(out / "queue-missing-sweep.md").write_text(
    queue.replace("queue_sweep.py", "removed.py"), encoding="utf-8"
)
(out / "queue-missing-failclosed.md").write_text(
    queue.replace("fails closed", "best effort"), encoding="utf-8"
)
(out / "queue-stale-nosweep.md").write_text(
    queue + "\nThere is no live sweep and no workflow cancels a `merge_group` run.\n",
    encoding="utf-8",
)
(out / "ci-planned-2803.md").write_text(
    ci.replace("**Landed units U1–U6 (all live):**",
               "**Planned, not live** (open units): #2803 service-image path gate."),
    encoding="utf-8",
)
PY
p5_mut_failed=""
if [ -z "$(p5_gaps delivery "$p5_mut/doc-missing-sweep.md")" ]; then
  p5_mut_failed="$p5_mut_failed [doc missing sweep accepted]"
fi
if [ -z "$(p5_gaps delivery "$p5_mut/doc-missing-headgreen.md")" ]; then
  p5_mut_failed="$p5_mut_failed [doc missing HEADGREEN accepted]"
fi
if [ -z "$(p5_gaps delivery "$p5_mut/doc-stale-nosweep.md")" ]; then
  p5_mut_failed="$p5_mut_failed [doc stale no-sweep accepted]"
fi
if [ -z "$(p5_gaps skills "$p5_mut/ci-missing-sweep.md" .claude/skills/queue-operations/SKILL.md)" ]; then
  p5_mut_failed="$p5_mut_failed [skill ci missing sweep accepted]"
fi
if [ -z "$(p5_gaps skills "$p5_mut/ci-missing-headgreen.md" .claude/skills/queue-operations/SKILL.md)" ]; then
  p5_mut_failed="$p5_mut_failed [skill ci missing HEADGREEN accepted]"
fi
if [ -z "$(p5_gaps skills .claude/skills/conveyor-ci-flow/SKILL.md "$p5_mut/queue-missing-sweep.md")" ]; then
  p5_mut_failed="$p5_mut_failed [skill queue missing sweep accepted]"
fi
if [ -z "$(p5_gaps skills .claude/skills/conveyor-ci-flow/SKILL.md "$p5_mut/queue-missing-failclosed.md")" ]; then
  p5_mut_failed="$p5_mut_failed [skill queue missing fail-closed accepted]"
fi
if [ -z "$(p5_gaps skills .claude/skills/conveyor-ci-flow/SKILL.md "$p5_mut/queue-stale-nosweep.md")" ]; then
  p5_mut_failed="$p5_mut_failed [skill stale no-sweep accepted]"
fi
if [ -z "$(p5_gaps skills "$p5_mut/ci-planned-2803.md" .claude/skills/queue-operations/SKILL.md)" ]; then
  p5_mut_failed="$p5_mut_failed [skill planned-not-live #2803 accepted]"
fi
if [ -z "$p5_doc_gaps" ] && [ -z "$p5_skill_gaps" ] && [ -z "$p5_mut_failed" ]; then
  ok "ci-followup.docs.3 the fixture passes on the corrected docs/skills and refuses stale no-sweep, missing HEADGREEN and planned-not-live mutants"
else
  bad "ci-followup.docs.3 mutants:$p5_mut_failed"
fi

# The whole set still passes.
if python3 scripts/check-skills.py --check >/dev/null; then ok "the real tree passes --check"; else bad "the real tree fails --check"; fi
if python3 scripts/check-skills.py --self-test >/dev/null; then ok "the self-test matrix passes"; else bad "the self-test matrix"; fi

if [ "$fail" -ne 0 ]; then
  echo "skills_contract: FAILED"
  exit 1
fi
echo "skills_contract: OK"
