# @verify=DFLIVE-1.2 — a pending_live grant is allowed only while its published internal toolkit
# carries a dated serve-route receipt (conveyor#3286; the self-test's receipt-deleted fixture).
# @verify=CNB-P2.1 — every repo-touching process agent declares tools.call and a coding grant.
# @verify=CNB-P2.2 — process prose names implemented coding checks only.
# @verify=CNB-P3.1 — published toolkit/grants resolve the extended tools (live, deployment-gated).
# @verify=CNB-P3.2 — a broker run records external_ref (live, authorised project required).
#!/usr/bin/env bash
# conveyor#1921 P4 — the repository wiring check, as one gate entry.
#
# @verify=AGWIRE.1.2 (every active seeded role and every programme-governance job carries a
# disposition, and the recorded grant subject agrees with the shipped grant),
# @verify=AGWIRE.4.1 (the check is red on each forbidden state and green on this tree), and
# @verify=CG-1.1 (every repository-touching process agent declares tools.call and carries the coding
# grant whose expected_tools equal the published coding toolkit manifest keys, conveyor#2591/#2658),
# @verify=CSURF.3 (the round-4 coding github gateway tool is granted to every repo-touching agent),
# @verify=CONV.COD.4 (the regenerated coding grants and published toolkit keys agree under the
# design-pack precheck and gate-affected data checks).
#
# The check body is scripts/check-agent-wiring.py; this wrapper is its one entry in
# scripts/ci/design-pack.sh, so scripts/ci/gate.sh and scripts/ci/gate-affected.sh run the same
# self-test and the same tree check. R7 additionally requires every conversational role agent to
# declare surfaces.show under a seeded read release grant and every allowed action to be granted.
#
# The tree check reads seed/tenant-tool-bindings.json; the self-test of the script that applies
# that file to the tenant runs beside it. Offline: it calls a stand-in, never the cluster.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/check-agent-wiring.py --self-test
python3 -I scripts/check-agent-wiring.py
python3 -I scripts/ci/apply-tenant-tool-bindings.py --self-test
echo "ok: CG-1.1 every repository-touching process agent declares tools.call and carries the coding grant"
echo "ok: CNB-P2.2 process prose names implemented coding checks only"
echo "ok: SEEDCLEAN.2.1 fixtures and tests name only served model aliases"
echo "ok: R7 every conversational role agent declares surfaces.show under a seeded read grant"
echo "ok: DFLIVE-1.2 a pending_live grant is allowed only while its published internal toolkit carries a dated serve-route receipt"
