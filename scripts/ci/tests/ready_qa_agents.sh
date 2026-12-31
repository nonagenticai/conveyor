#!/usr/bin/env bash
# ready_qa_agents.sh — the programme-board Ready-queue worker and QA-verifier contract.
#
# Verifies the two dedicated agents and their queue skills created by issue #4210:
#   @verify=readyqa.1  .claude/skills/conveyor-ready-queue/SKILL.md + .claude/agents/conveyor-ready-worker.md
#   @verify=readyqa.2  .claude/skills/conveyor-qa-queue/SKILL.md   + .claude/agents/conveyor-qa-verifier.md
#   @verify=readyqa.3  CLAUDE.md indexes both skills and both agents; check-skills.py --check exits 0
#
# No network, no compilation: committed files plus the pure Python checker.
# Usage: bash scripts/ci/tests/ready_qa_agents.sh [readyqa.1|readyqa.2|readyqa.3|all]
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

FILTER="${1:-all}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { [ "$FILTER" = "all" ] || [ "$FILTER" = "$1" ]; }
has() { grep -qF -- "$2" "$1"; }

# ---- readyqa.1: ready-queue skill and ready-worker agent --------------------------------
readyqa_1_gaps() { # skill, agent
  local skill="$1" agent="$2" gaps=""
  if [ ! -f "$skill" ]; then echo "missing $skill"; return; fi
  if [ ! -f "$agent" ]; then echo "missing $agent"; return; fi
  local needle
  for needle in \
    'gh project item-list 2 --owner nonagenticai' \
    'status:Ready' \
    'scripts/ci/sequencing.py' \
    'needs' \
    'git worktree add' \
    'issue-pickup' \
    'conveyor-refusals' \
    'NEEDS-SPLIT' \
    'dispatch conveyor-ready-worker'; do
    has "$skill" "$needle" || gaps="$gaps [skill: $needle]"
  done
  for needle in \
    'name: conveyor-ready-worker' \
    'description:' \
    'tools:' \
    '## Verdicts' \
    'NEEDS-SPLIT' \
    'DONE' \
    'RESUME' \
    'BLOCKED'; do
    has "$agent" "$needle" || gaps="$gaps [agent: $needle]"
  done
  echo "$gaps"
}

scenario_readyqa_1() {
  local skill=".claude/skills/conveyor-ready-queue/SKILL.md"
  local agent=".claude/agents/conveyor-ready-worker.md"
  local gaps mut tmp
  gaps="$(readyqa_1_gaps "$skill" "$agent")"
  if [ -f "$skill" ]; then
    tmp="$(mktemp)"
    sed 's/gh project item-list 2 --owner nonagenticai/gh project item-list/' "$skill" > "$tmp"
    mut="$(readyqa_1_gaps "$tmp" "$agent")"
    rm -f "$tmp"
    [ -n "$mut" ] || gaps="$gaps [negative fixture: a skill without the board listing command passed]"
  fi
  if [ -z "$gaps" ]; then
    ok "readyqa.1 the ready-queue skill and ready-worker agent declare the queue procedure"
  else
    bad "readyqa.1 missing$gaps"
  fi
}

# ---- readyqa.2: qa-queue skill and qa-verifier agent ------------------------------------
readyqa_2_gaps() { # skill, agent
  local skill="$1" agent="$2" gaps=""
  if [ ! -f "$skill" ]; then echo "missing $skill"; return; fi
  if [ ! -f "$agent" ]; then echo "missing $agent"; return; fi
  local needle
  for needle in \
    'gh project item-list 2 --owner nonagenticai' \
    'status:QA' \
    'separation of duties' \
    'fresh' \
    'scripts/verify-project.py' \
    'scripts/check-tranche-exit.py' \
    'scripts/ci/scenario_attest.py' \
    'scripts/ci/pr_contract.py' \
    'scripts/ci/issue_contract.py' \
    'PASS' \
    'FAIL' \
    'approved_by' \
    'dispatch conveyor-qa-verifier'; do
    has "$skill" "$needle" || gaps="$gaps [skill: $needle]"
  done
  for needle in \
    'name: conveyor-qa-verifier' \
    'description:' \
    'tools:' \
    '## Verdicts' \
    'NEEDS-SPLIT' \
    'PASS' \
    'FAIL' \
    'BLOCKED'; do
    has "$agent" "$needle" || gaps="$gaps [agent: $needle]"
  done
  echo "$gaps"
}

scenario_readyqa_2() {
  local skill=".claude/skills/conveyor-qa-queue/SKILL.md"
  local agent=".claude/agents/conveyor-qa-verifier.md"
  local gaps mut tmp
  gaps="$(readyqa_2_gaps "$skill" "$agent")"
  if [ -f "$skill" ]; then
    tmp="$(mktemp)"
    sed 's/separation of duties/separation/g; s/approved_by/approved/' "$skill" > "$tmp"
    mut="$(readyqa_2_gaps "$tmp" "$agent")"
    rm -f "$tmp"
    [ -n "$mut" ] || gaps="$gaps [negative fixture: a skill without the separation-of-duties rule passed]"
  fi
  if [ -z "$gaps" ]; then
    ok "readyqa.2 the qa-queue skill and qa-verifier agent declare the verification procedure"
  else
    bad "readyqa.2 missing$gaps"
  fi
}

# ---- readyqa.3: CLAUDE.md index rows and the skill/agent contract ------------------------
scenario_readyqa_3() {
  local gaps="" out roles agents
  if ! out="$(python3 -I scripts/check-skills.py --check 2>&1)"; then
    gaps="$gaps [check-skills.py --check exited non-zero]"
  fi
  case "$out" in
    *"0 failures"*) ;;
    *) gaps="$gaps [check-skills.py --check did not report 0 failures]" ;;
  esac
  python3 -I scripts/check-skills.py --self-test >/dev/null 2>&1 || gaps="$gaps [check-skills.py --self-test failed]"
  roles="$(sed -n '/^## Roles/,/^## /p' CLAUDE.md)"
  agents="$(sed -n '/^## Agents/,/^## /p' CLAUDE.md)"
  local s a
  for s in conveyor-ready-queue conveyor-qa-queue; do
    case "$roles" in *"\`$s\`"*) ;; *) gaps="$gaps [CLAUDE.md Roles: $s]" ;; esac
  done
  for a in conveyor-ready-worker conveyor-qa-verifier; do
    case "$agents" in *"\`$a\`"*) ;; *) gaps="$gaps [CLAUDE.md Agents: $a]" ;; esac
  done
  grep -qF 'dispatch conveyor-ready-worker' .claude/skills/conveyor-ready-queue/SKILL.md \
    || gaps="$gaps [dispatch conveyor-ready-worker]"
  grep -qF 'dispatch conveyor-qa-verifier' .claude/skills/conveyor-qa-queue/SKILL.md \
    || gaps="$gaps [dispatch conveyor-qa-verifier]"
  if [ -z "$gaps" ]; then
    ok "readyqa.3 CLAUDE.md indexes both skills and both agents and check-skills exits zero"
  else
    bad "readyqa.3 missing$gaps"
  fi
}

if want readyqa.1; then scenario_readyqa_1; fi
if want readyqa.2; then scenario_readyqa_2; fi
if want readyqa.3; then scenario_readyqa_3; fi

if [ "$fail" -ne 0 ]; then
  echo "ready_qa_agents: FAILED"
  exit 1
fi
echo "ready_qa_agents: OK"
