#!/usr/bin/env bash
# @verify=ARCBIND.1 — a manifest's processes list names the binding JSON, never the .bpmn source;
#   a direct .bpmn entry is refused by the self-test fixture with the rule named.
# @verify=ARCBIND.2 — the T9 plan states the manifest -> binding JSON -> xml BPMN chain.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/model-artefacts.py --self-test
grep -q "binding JSON" docs/plans/T9-architecture-capability.md
echo "model-artefacts binding rule: the self-test refuses a direct .bpmn entry; the T9 plan states the rule"
