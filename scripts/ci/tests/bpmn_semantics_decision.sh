#!/usr/bin/env bash
# The recorded BPMN semantics decision (conveyor#1577 bpmn-decision-recorded, bpmn-prose-not-taken). Offline:
#   1. the T9 plan records executable semantics and official validation, with the prose-only
#      declaration named as the path not taken;
#   2. the enforcement the decision names is in the tree (the vendored schema, the validator and
#      its committed baseline);
#   3. the procedure-lifecycle binding states the supersede outcomes the run routes on.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

PLAN="docs/plans/T9-architecture-capability.md"
BINDING="docs/architecture/t16/models/procedure_lifecycle.json"
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need() { # need <file> <literal> <claim>
  if grep -q -- "$2" "$1"; then ok "$3"; else bad "$3"; fi
}

# bpmn-decision-recorded — the owner's decision is recorded where the plan and the process standard read it.
need "$PLAN" 'BPMN semantics decision' "bpmn-decision-recorded the decision is recorded in the T9 plan"
need "$PLAN" 'executable' "bpmn-decision-recorded the decision names executable semantics"
need "$PLAN" 'official OMG BPMN 2.0 validation' "bpmn-decision-recorded the enforcement is official validation"
need "$PLAN" 'vendor/bpmn20/xsd/' "bpmn-decision-recorded the decision names the vendored schema"
need "$PLAN" 'scripts/ci/bpmn-validate.py' "bpmn-decision-recorded the decision names the semantic instrument"

# bpmn-prose-not-taken — the alternative is explicitly not the path taken; no surface claims prose-only.
need "$PLAN" 'prose-only declaration is the path not taken' "bpmn-prose-not-taken the prose-only path is recorded as not taken"

# The enforcement the decision names exists in the tree.
[ -f vendor/bpmn20/xsd/BPMN20.xsd ] \
  && ok "the official BPMN20.xsd is vendored" \
  || bad "the vendored BPMN20.xsd is missing"
[ -f scripts/ci/bpmn-validate.py ] \
  && ok "the semantic validator exists" \
  || bad "the semantic validator is missing"
[ -f docs/architecture/bpmn-validation-baseline.json ] \
  && ok "the finding baseline exists" \
  || bad "the finding baseline is missing"

# The lifecycle binding states the outcomes the run routes on.
if python3 -I - "$BINDING" <<'PY'
import json
import sys

binding = json.load(open(sys.argv[1], encoding="utf-8"))
note = binding.get("review_note", "")
assert "supersede" in note, note
assert "outcome" in note, note
PY
then
  ok "the lifecycle binding states the routed supersede outcomes"
else
  bad "the lifecycle binding does not state the routed supersede outcomes"
fi

if [ "$fail" -ne 0 ]; then
  echo "bpmn_semantics_decision: FAILED"
  exit 1
fi
echo "bpmn_semantics_decision: passed"
