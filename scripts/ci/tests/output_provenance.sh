#!/usr/bin/env bash
# conveyor#2918 — the strict output-provenance contract of check-outputs.cjs.
# @verify=PROV.3
#
# Builds a fixture pack in a temp directory (docs/outputs.js + docs/output-out-1.html) and
# drives `check-outputs.cjs --require-provenance --pack <dir>`:
#   - a complete pack (gate + commit in the index and the page) exits 0;
#   - a missing gate, a missing commit, an `unrecorded` value in the index or page, an
#     `unknown` commit and a page/index disagreement each exit non-zero and name the missing
#     field and output;
#   - the default run is strict on the index; --allow-unrecorded-commit tolerates a legacy
#     commit for the data-only precheck snapshot while still refusing a missing gate.
#
# Usage: bash scripts/ci/tests/output_provenance.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

check="docs/design/scripts/check-outputs.cjs"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

write_pack() {
  local dir="$1" gate="$2" commit="$3" page_gate="$4" page_commit="$5"
  mkdir -p "$dir/docs"
  printf '<dl data-provenance-kind="evidence" data-provenance-gate="%s" data-provenance-commit="%s"></dl>\n' \
    "$page_gate" "$page_commit" > "$dir/docs/output-out-1.html"
  node - "$dir" "$gate" "$commit" <<'NODE'
const fs = require("node:fs");
const [dir, gate, commit] = process.argv.slice(2);
const provenance = {};
if (gate !== "") provenance.gate = gate;
if (commit !== "") provenance.commit = commit;
const value = {
  schema: "design-outputs/v1",
  outputs: [{ id: "out-1", path: "docs/output-out-1.html", provenance }],
};
fs.writeFileSync(`${dir}/docs/outputs.js`, `window.CONVEYOR_OUTPUTS = ${JSON.stringify(value)};\n`);
NODE
}

expect_pass() {
  local label="$1" dir="$2"
  shift 2
  local out
  if ! out="$(node "$check" "$@" --pack "$dir" 2>&1)"; then
    echo "FAIL $label: expected exit 0, got:" >&2
    echo "$out" >&2
    exit 1
  fi
}

expect_fail() {
  local label="$1" dir="$2" want="$3"
  shift 3
  local out status=0
  out="$(node "$check" "$@" --pack "$dir" 2>&1)" || status=$?
  if [ "$status" -eq 0 ]; then
    echo "FAIL $label: expected a non-zero exit, got 0" >&2
    exit 1
  fi
  case "$out" in
    *"$want"*) ;;
    *)
      echo "FAIL $label: output does not name '$want':" >&2
      echo "$out" >&2
      exit 1
      ;;
  esac
}

complete="$work/complete"
write_pack "$complete" gate-1 abc1234 gate-1 abc1234
expect_pass "complete strict pack" "$complete" --require-provenance

no_gate="$work/no-gate"
write_pack "$no_gate" "" abc1234 gate-1 abc1234
expect_fail "missing gate" "$no_gate" "provenance.gate" --require-provenance

no_commit="$work/no-commit"
write_pack "$no_commit" gate-1 "" gate-1 abc1234
expect_fail "missing commit" "$no_commit" "provenance.commit" --require-provenance

unrecorded_page="$work/unrecorded-page"
write_pack "$unrecorded_page" gate-1 abc1234 gate-1 unrecorded
expect_fail "page unrecorded" "$unrecorded_page" "page has no recorded provenance commit" --require-provenance

disagree="$work/disagree"
write_pack "$disagree" gate-1 abc1234 gate-other abc1234
expect_fail "page disagrees" "$disagree" "disagrees with the index" --require-provenance

unrecorded_gate="$work/unrecorded-gate"
write_pack "$unrecorded_gate" unrecorded abc1234 gate-1 abc1234
expect_fail "index gate unrecorded" "$unrecorded_gate" "provenance.gate" --require-provenance

unrecorded_commit="$work/unrecorded-commit"
write_pack "$unrecorded_commit" gate-1 unrecorded gate-1 unrecorded
expect_fail "index commit unrecorded" "$unrecorded_commit" "provenance.commit" --require-provenance

unknown_commit="$work/unknown-commit"
write_pack "$unknown_commit" gate-1 unknown gate-1 unknown
expect_fail "unknown commit" "$unknown_commit" "provenance.commit" --require-provenance

unknown_page="$work/unknown-page"
write_pack "$unknown_page" gate-1 abc1234 gate-1 unknown
expect_fail "page commit unknown" "$unknown_page" "page has no recorded provenance commit" --require-provenance

legacy_commit="$work/legacy-commit"
write_pack "$legacy_commit" gate-1 "" gate-1 unrecorded
expect_fail "default run refuses a missing commit" "$legacy_commit" "provenance.commit"
expect_pass "legacy commit tolerated under --allow-unrecorded-commit" "$legacy_commit" --allow-unrecorded-commit
expect_fail "legacy pack without a gate is refused under --allow-unrecorded-commit" "$no_gate" "provenance.gate" --allow-unrecorded-commit

node "$check" --self-test >/dev/null

echo "ok: PROV.3 check-outputs --require-provenance refuses a pack whose index or page omits gate or commit and accepts a complete pack"
