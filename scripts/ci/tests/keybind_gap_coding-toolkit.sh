#!/usr/bin/env bash
# keybind_gap_coding-toolkit.sh — gap unit #3419: closed-unit @verify keys for coding toolkit,
# agents, speech voices and duplication bound to executed offline checks by this harness and the
# dedicated keybind_gap_* tests.
#
# @verify=KBR.CODING.1921
# @verify=KBR.CODING.2092
# @verify=KBR.CODING.2124
# @verify=KBR.CODING.2345
# @verify=KBR.CODING.2379
# @verify=KBR.CODING.2410
# @verify=KBR.CODING.2453
# @verify=KBR.CODING.2715
# @verify=KBR.CODING.3031
# @verify=KBR.CODING.3050
# @verify=CR3-P2.2
#
# Usage: bash scripts/ci/tests/keybind_gap_coding-toolkit.sh [KBR.CODING.<issue>|AREA.KEY]
#        (no argument runs every check)
#
# Offline only: no network, no gh, no database, no Rust compile, no Playwright. The Python tests
# under scripts/ci/tests/keybind_gap_*.py execute the offline contracts/seeds and the existing
# offline Python gates; the Rust integration assertions they name run in the PR's CI shard.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|KBR.CODING.1921|KBR.CODING.2092|KBR.CODING.2124|KBR.CODING.2345|KBR.CODING.2379|KBR.CODING.2410|KBR.CODING.2453|KBR.CODING.2715|KBR.CODING.3031|KBR.CODING.3050|AGWIRE.1.1|TOOL.16|VOICES.1|VOICES.2|VOICES.3|CODET.4|CODET.5|CODET.8|M3-SALES-REFUSAL|M3-SALES-RUN|CR3-P2.2|COD-DUP4-CAPS|COD-DUP5-DIGEST|COD-DUP5-PROBE|COD-DUP5-PUBLISH) ;;
  *) echo "keybind_gap_coding-toolkit: unknown id: $only" >&2; exit 2 ;;
esac

fails=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fails=$((fails + 1)); }

run_part() {
  [ -z "$only" ] && return 0
  local id
  for id in "$@"; do
    [ "$only" = "$id" ] && return 0
  done
  return 1
}

run_py() {
  local script="$1" out rc
  out="$(PYTHONDONTWRITEBYTECODE=1 python3 -I "$script" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  return 0
}

run_py_args() {
  local script="$1"; shift
  local out rc
  out="$(PYTHONDONTWRITEBYTECODE=1 python3 -I "$script" "$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  return 0
}

# P1 — #1921 AGWIRE.1.1: the 2026-12-08 agent-layer state document records the counts, the
# divergences and the reproducing aggregate queries.
if run_part KBR.CODING.1921 AGWIRE.1.1; then
  if out="$(python3 -I scripts/ci/tests/keybind_gap_1921_state.py 2>&1)"; then
    ok "KBR.CODING.1921" "the 2026-12-08 agent-layer state document records the measured counts, divergences and reproducing queries"
    ok "AGWIRE.1.1" "the 2026-12-08 state reproduces from the stated queries (measurement document, offline)"
  else
    printf '%s\n' "$out" >&2
    bad "KBR.CODING.1921" "agent-layer state document check failed"
    bad "AGWIRE.1.1" "agent-layer state document check failed"
  fi
fi

# P2 — #2092 TOOL.16: the broker refuses an exhausted/absent spend budget and a per-minute rate
# burst 429 before dispatch; the T15 gate binds the spend test.
if run_part KBR.CODING.2092 TOOL.16; then
  if run_py scripts/ci/tests/keybind_gap_2092_tool_spend_budget.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2092; then
    ok "KBR.CODING.2092" "the toolkit catalogue spend and rate gates (TOOL.16) hold and are bound"
    ok "TOOL.16" "an exhausted/absent spend budget and a rate burst are refused 429 before the backend"
  else
    bad "KBR.CODING.2092" "spend budget check failed"
    bad "TOOL.16" "spend budget check failed"
  fi
fi

# P3 — #2124 TOOL.16: the packaged toolkit contracts carry the same spend and rate gate.
if run_part KBR.CODING.2124 TOOL.16; then
  if run_py scripts/ci/tests/keybind_gap_2092_tool_spend_budget.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2124; then
    ok "KBR.CODING.2124" "the packaged toolkit spend and rate gates (TOOL.16) hold and are bound"
    ok "TOOL.16" "the packaged toolkit carries the 429 spend-budget and rate-limit refusals"
  else
    bad "KBR.CODING.2124" "spend budget check failed"
    bad "TOOL.16" "spend budget check failed"
  fi
fi

# P4 — #2345 VOICES.1..3: speech.voices returns the catalogue with one default, explicit
# language/gender metadata and a closed empty input.
if run_part KBR.CODING.2345 VOICES.1 VOICES.2 VOICES.3; then
  if run_py scripts/ci/tests/keybind_gap_2345_speech_voices.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2345; then
    ok "KBR.CODING.2345" "the speech.voices catalogue contract (VOICES.1-3) holds"
    ok "VOICES.1" "the speech.voices catalogue is returned with exactly one default voice"
    ok "VOICES.2" "every speech.voices row carries its documented language and gender"
    ok "VOICES.3" "speech.voices refuses an input member it did not declare"
  else
    bad "KBR.CODING.2345" "speech.voices check failed"
    bad "VOICES.1" "speech.voices check failed"
    bad "VOICES.2" "speech.voices check failed"
    bad "VOICES.3" "speech.voices check failed"
  fi
fi

# P5 — #2379 CODET.4/CODET.5: the coding toolkit carries the typed create schema and the
# fresh-binding drill pins the latest version.
if run_part KBR.CODING.2379 CODET.4 CODET.5; then
  if run_py scripts/ci/tests/keybind_gap_2379_coding_toolkit.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2379; then
    ok "KBR.CODING.2379" "the coding toolkit typed create surface and fresh-binding drill hold"
    ok "CODET.4" "the coding toolkit publishes the typed create schema above v2 and the binding pins it"
    ok "CODET.5" "a fresh agent bound to the coding toolkit provisions a repository through the broker contract"
  else
    bad "KBR.CODING.2379" "coding toolkit check failed"
    bad "CODET.4" "coding toolkit check failed"
    bad "CODET.5" "coding toolkit check failed"
  fi
fi

# P6 — #2410 CODET.8: the create tool's input carries the closed repo_read contract and kinds.
if run_part KBR.CODING.2410 CODET.8; then
  if run_py scripts/ci/tests/keybind_gap_2410_coding_read.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2410; then
    ok "KBR.CODING.2410" "the coding create schema carries the repo_read contract and kinds"
    ok "CODET.8" "the repo_file read contract is served and reachable through the coding create/poll routes"
  else
    bad "KBR.CODING.2410" "coding read contract check failed"
    bad "CODET.8" "coding read contract check failed"
  fi
fi

# P7 — #2453 M3-SALES-RUN / M3-SALES-REFUSAL: the converted sales procedure parks on its gate
# and an ungated transition is refused.
if run_part KBR.CODING.2453 M3-SALES-RUN M3-SALES-REFUSAL; then
  if run_py scripts/ci/tests/keybind_gap_2453_sales.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 2453; then
    ok "KBR.CODING.2453" "the sales procedure and gate refusal contract hold"
    ok "M3-SALES-RUN" "the sales procedure runs a lead to its gate with per-step evidence"
    ok "M3-SALES-REFUSAL" "an ungated transition is refused with a typed 409 conflict"
  else
    bad "KBR.CODING.2453" "sales procedure check failed"
    bad "M3-SALES-RUN" "sales procedure check failed"
    bad "M3-SALES-REFUSAL" "sales procedure check failed"
  fi
fi

# P8 — #2715 CR3-P2.2: every repo-touching process agent carries tools.call and the full coding
# toolkit grant (executes scripts/check-agent-wiring.py's self-test and tree check).
if run_part KBR.CODING.2715 CR3-P2.2; then
  if out="$(bash scripts/ci/tests/agent_wiring_check.sh 2>&1)"; then
    ok "KBR.CODING.2715" "the agent wiring gate reports the repo-touching coding toolkit grants and prose"
    ok "CR3-P2.2" "every repo-touching process agent has tools.call and the full write-ceiling coding grant"
  else
    printf '%s\n' "$out" >&2
    bad "KBR.CODING.2715" "agent wiring check failed"
    bad "CR3-P2.2" "agent wiring check failed"
  fi
fi

# P9 — #3031 COD-DUP4-CAPS: the capabilities probe and spec carry analyze_blocks, the block
# thresholds and the duplication contract schemas.
if run_part KBR.CODING.3031 COD-DUP4-CAPS; then
  if run_py scripts/ci/tests/keybind_gap_3031_duplication_caps.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 3031; then
    ok "KBR.CODING.3031" "the coding capabilities probe and spec carry the duplication contract"
    ok "COD-DUP4-CAPS" "the probe checks analyze_blocks, the block thresholds and the duplication schemas"
  else
    bad "KBR.CODING.3031" "duplication capabilities check failed"
    bad "COD-DUP4-CAPS" "duplication capabilities check failed"
  fi
fi

# P10 — #3050 COD-DUP5-PROBE/DIGEST/PUBLISH: the probe assertions, the spec digest/lock/pin
# mechanism and the 29-tool toolkit with the embedded duplication type.
if run_part KBR.CODING.3050 COD-DUP5-PROBE COD-DUP5-DIGEST COD-DUP5-PUBLISH; then
  if run_py scripts/ci/tests/keybind_gap_3050_duplication_surface.py \
     && run_py_args scripts/ci/tests/keybind_gap_3419/execute_checks.py 3050; then
    ok "KBR.CODING.3050" "the duplication dispatch surface, spec digest and published toolkit hold"
    ok "COD-DUP5-PROBE" "the capabilities probe and presence harness assert the duplication contract and jobs_artifacts"
    ok "COD-DUP5-DIGEST" "the spec names the duplication contracts and the digest pin equals sha256(SPEC_V2.md)"
    ok "COD-DUP5-PUBLISH" "the coding toolkit declares 29 tools including jobs_artifacts and the catalogue embeds the duplication type"
  else
    bad "KBR.CODING.3050" "duplication surface check failed"
    bad "COD-DUP5-PROBE" "duplication surface check failed"
    bad "COD-DUP5-DIGEST" "duplication surface check failed"
    bad "COD-DUP5-PUBLISH" "duplication surface check failed"
  fi
fi

if [ "$fails" -ne 0 ]; then
  exit 1
fi
exit 0
