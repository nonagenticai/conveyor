#!/usr/bin/env bash
# gate_remediation_wiring.sh — static wiring fixture for the remediation acceptance harness.
#
# `scripts/ci/tests/gate_remediation.sh` is the consolidated acceptance harness for the nine
# scenarios of umbrella issue #3267 (closed). It shipped with ZERO references outside itself:
# no fixture ran it, no workflow called it, and `early-gate.sh` wired eight fixtures and not
# this one. Dead evidence is worse than no evidence, because the umbrella PR was accepted on
# it. This fixture keeps the wiring honest.
#
# It is STATIC by design. `early-gate.sh`'s contract is "never compiles, touches the network
# or starts a browser", and the harness's `remediation.one-pr` scenario queries the live
# GitHub API — so the harness itself is never executed here. What is asserted is that the
# harness exists at its declared path, parses, still declares exactly the nine scenarios
# #3267 declared, still runs with no argument, and is wired into the commit-time gate.
#
# The nine ids are pinned here rather than read from GitHub: #3267 is closed, its body is
# fixed, and a network read is forbidden in this fixture. If the umbrella's scenario set ever
# changes, the pin and the harness change together — that is the point of the pin.
#
# @verify=remedwire.1 the harness is present, parses and keeps its nine scenarios
# @verify=remedwire.2 the fixture goes red when the harness is renamed or an id disappears
# @verify=remedwire.3 the commit-time gate runs the fixture
set -euo pipefail

ROOT="${1:-}"
if [ -z "$ROOT" ]; then
  ROOT="$(git rev-parse --show-toplevel)"
fi

HARNESS="scripts/ci/tests/gate_remediation.sh"
WIRING_FIXTURE="scripts/ci/tests/gate_remediation_wiring.sh"
EARLYGATE="scripts/ci/early-gate.sh"
SELFTEST="${WIRING_SELFTEST:-1}"

# The nine scenarios umbrella #3267 declared, in the order the harness declares them.
EXPECTED_IDS="remediation.gate remediation.dor remediation.pushrange remediation.pushcheck \
remediation.installer remediation.hooklib remediation.ignores remediation.topology \
remediation.one-pr"

fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }

# ---- remedwire.1: present, parses, keeps its nine scenarios -------------------------------
wire_problems=""

if [ ! -f "$ROOT/$HARNESS" ]; then
  wire_problems="$wire_problems harness missing at $HARNESS;"
else
  if ! bash -n "$ROOT/$HARNESS" 2>/dev/null; then
    wire_problems="$wire_problems harness does not parse (bash -n);"
  fi
  head -1 "$ROOT/$HARNESS" | grep -q '^#!.*bash' \
    || wire_problems="$wire_problems harness has no bash shebang;"
  # No argument must still run every scenario: the harness defaults its target to `all`.
  grep -q 'target="${1:-all}"' "$ROOT/$HARNESS" \
    || wire_problems="$wire_problems harness does not default to `all` with no argument;"

  declared="$(grep -o '@verify=remediation\.[A-Za-z0-9_.-]*' "$ROOT/$HARNESS" \
    | sed 's/@verify=//' | sort -u)"
  want="$(printf '%s\n' $EXPECTED_IDS | sort -u)"
  if [ "$declared" != "$want" ]; then
    missing="$(comm -23 <(printf '%s\n' "$want") <(printf '%s\n' "$declared") | tr '\n' ' ')"
    extra="$(comm -13 <(printf '%s\n' "$want") <(printf '%s\n' "$declared") | tr '\n' ' ')"
    wire_problems="$wire_problems scenario ids differ (missing: ${missing:-none} extra: ${extra:-none});"
  fi
fi

if [ -z "$wire_problems" ]; then
  ok "remedwire.1 the harness is present, parses and keeps its nine scenarios"
else
  bad "remedwire.1 $wire_problems"
fi

# ---- remedwire.2: the fixture goes red when the wiring breaks ------------------------------
# A green fixture that cannot fail is not a fixture. Both mutations are run against a throwaway
# tree with the self-test disabled, so this does not recurse.
if [ "$SELFTEST" = "1" ]; then
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/wiring-selftest.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT

  seed() {
    mkdir -p "$tmp/scripts/ci/tests"
    cp "$ROOT/$HARNESS" "$tmp/$HARNESS"
    cp "$ROOT/$EARLYGATE" "$tmp/$EARLYGATE"
  }

  run_child() {
    WIRING_SELFTEST=0 bash "$0" "$tmp" 2>&1
  }

  # (a) the harness is renamed
  seed
  mv "$tmp/$HARNESS" "$tmp/scripts/ci/tests/gate_remediation_renamed.sh"
  if out="$(run_child)"; then
    bad "remedwire.2 a renamed harness exited 0"
  elif printf '%s\n' "$out" | grep -q '^FAIL:'; then
    ok "remedwire.2 a renamed harness is caught"
  else
    bad "remedwire.2 a renamed harness failed without naming a defect"
  fi

  # (b) one @verify id disappears
  seed
  sed '/@verify=remediation\.ignores/d' "$tmp/$HARNESS" > "$tmp/h" && mv "$tmp/h" "$tmp/$HARNESS"
  if out="$(run_child)"; then
    bad "remedwire.2 a missing scenario id exited 0"
  elif printf '%s\n' "$out" | grep -q '^FAIL:'; then
    ok "remedwire.2 a missing scenario id is caught"
  else
    bad "remedwire.2 a missing scenario id failed without naming a defect"
  fi

  rm -rf "$tmp"
  trap - EXIT
fi

# ---- remedwire.3: the commit-time gate runs the fixture ------------------------------------
if [ ! -f "$ROOT/$EARLYGATE" ]; then
  bad "remedwire.3 $EARLYGATE is missing"
elif grep -q "check_fixture gate_remediation_wiring $WIRING_FIXTURE" "$ROOT/$EARLYGATE"; then
  ok "remedwire.3 early-gate wires the fixture"
else
  bad "remedwire.3 early-gate does not wire check_fixture gate_remediation_wiring"
fi

if [ "$fail" -ne 0 ]; then
  printf 'gate_remediation_wiring fixture FAILED\n'
  exit 1
fi
printf 'gate_remediation_wiring fixture passed\n'
exit 0