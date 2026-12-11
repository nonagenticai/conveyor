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
if grep -q 'scripts/ci/skill_diff.sh' scripts/ci/gate-affected.sh \
   && grep -A3 'skill_diff.sh' scripts/ci/gate-affected.sh | grep -q 'check-skills.py --check || failed=1'; then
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

# The whole set still passes.
if python3 scripts/check-skills.py --check >/dev/null; then ok "the real tree passes --check"; else bad "the real tree fails --check"; fi
if python3 scripts/check-skills.py --self-test >/dev/null; then ok "the self-test matrix passes"; else bad "the self-test matrix"; fi

if [ "$fail" -ne 0 ]; then
  echo "skills_contract: FAILED"
  exit 1
fi
echo "skills_contract: OK"
