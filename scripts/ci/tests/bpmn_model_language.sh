#!/usr/bin/env bash
# @verify=bpmn-spec-model-language
# The spec admits BPMN 2.0 as a model language while the procedure draft stays the executable
# home, and the spec's digest pin matches the file it names (conveyor#1692 bpmn-spec-model-language).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

SPEC="docs/SPEC_V2.md"
PIN="crates/actions/src/proof/programme.rs"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
need() { if grep -qF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }

need "$SPEC" 'BPMN 2.0 is also a **model language**' "D53 names BPMN as a model language"
need "$SPEC" 'the procedure draft stays the single executable home' "the procedure draft stays the executable home"
need "$SPEC" 'profile legality and flow legality' "the conformance claim is profile + flow legality"
need "$SPEC" 'no executable semantics' "a model row carries no executable semantics"

digest=$( { shasum -a 256 "$SPEC" 2>/dev/null || sha256sum "$SPEC"; } | awk '{print $1}')
pinned=$(grep -o 'SPEC_V2_SHA256: &str = "[0-9a-f]*"' "$PIN" | sed -E 's/.*"([0-9a-f]*)"/\1/')
if [ "$digest" = "$pinned" ]; then ok "the spec digest pin matches the file"; else bad "the pin $pinned does not match $digest"; fi

exit "$fail"
