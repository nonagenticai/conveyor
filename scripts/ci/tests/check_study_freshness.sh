#!/usr/bin/env bash
# Fixture for scripts/ci/check-study-freshness.py (#1708): a parity snapshot passes, a drift
# snapshot fails naming the figure, both values, the evidence directory and the re-measure
# procedure, and an absent evidence set refuses. No network, no database.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

TMPBASE="${TMPDIR:-/tmp}"; TMPBASE="${TMPBASE%/}"   # TMPDIR may end in '/'; the checker prints a normalised path
TMP="$(mktemp -d "$TMPBASE/study-freshness.XXXXXX")"
SERVER_PID=""
cleanup() { [ -n "$SERVER_PID" ] && kill "$SERVER_PID" 2>/dev/null; rm -rf "$TMP"; }
trap cleanup EXIT
EVIDENCE="$TMP/evidence"
mkdir -p "$EVIDENCE"
CHECKER="scripts/ci/check-study-freshness.py"

# One small snapshot carrying every derived section (two projects, one P0 with two declared
# outputs, one live contract with a review, one strategy asset, one realization plan).
cat > "$TMP/snapshot.json" <<'EOF'
{
  "tenant": "fixture",
  "generated_at": "2026-12-06T05:00:00Z",
  "git_sha": "0123456789abcdef0123456789abcdef01234567",
  "programme": {"projects": [
    {"id": "p0", "key": "P0", "status": "active", "programme_stage": "definition",
     "meta": {"adm_phase": "Preliminary", "expected_outputs": ["vision", "blueprint"],
              "closure_outputs": ["evidence"]}},
    {"id": "p1", "key": "S01", "status": "closed", "programme_stage": null, "meta": {}}
  ]},
  "msp": {
    "tranches": [{"number": 0, "state": "closed"}, {"number": 1, "state": "planned"}],
    "tranche_reviews": [{"decision": "continue"}],
    "benefit_profiles": [{"status": "active"}, {"status": "draft"}],
    "benefit_links": [{}], "benefit_measurements": [{}, {}], "benefit_transitions": [{}],
    "benefit_dependencies": [{"profile": "b1", "depends_on": "b2"}], "plan_bindings": [{"profile": "b1"}],
    "benefit_realisation": [{"state": "realised"}],
    "register_items": [{"kind": "risk", "status": "open"}, {"kind": "risk", "status": "mitigated"}],
    "stream_matrix": {"streams": [], "cells": [], "tranches": [{}], "unassigned": [{}, {}]}
  },
  "architecture": {
    "contracts": [
      {"id": "c1", "status": "live", "kind": "delivery_contract", "project_id": "p1"},
      {"id": "c2", "status": "superseded", "kind": "statement_of_architecture_work", "project_id": "p0"}
    ],
    "compliance_reviews": [{"contract_id": "c1", "level": "compliant"}],
    "iterations": [{"key": "I1", "focus": ["stream-a/cell-1"]}]
  },
  "artefacts": {
    "governed_assets": [
      {"key": "risk_strategy", "kind": "risk_strategy", "status": "approved"},
      {"key": "benefits_realization_plan_x", "kind": "benefits_realization_plan", "status": "approved"}
    ],
    "documents": [
      {"project_id": "p0", "category": "vision", "published_at": "2026-12-01T00:00:00Z"},
      {"project_id": "p0", "category": "blueprint", "published_at": "2026-12-01T00:00:00Z"},
      {"project_id": "p0", "category": "evidence", "published_at": "2026-12-01T00:00:00Z"},
      {"project_id": "p0", "category": "information-plan", "published_at": "2026-12-02T00:00:00Z"},
      {"project_id": "p0", "category": "communications-plan", "published_at": "2026-12-02T00:00:00Z"},
      {"project_id": "p0", "category": "quality-plan", "published_at": "2026-12-02T00:00:00Z"},
      {"project_id": "p0", "category": "resource-plan", "published_at": "2026-12-02T00:00:00Z"},
      {"project_id": "p1", "category": "vision", "published_at": null}
    ]
  }
}
EOF

# The evidence figures for that snapshot — every count a leaf, hand-derived from the fixture.
cat > "$EVIDENCE/figures.json" <<'EOF'
{
  "schema": "study-snapshot/v1",
  "measured_at": "2026-12-06T05:00:00Z",
  "figures": {
    "projects": {"total": 2, "status": {"active": 1, "closed": 1},
                 "adm_phase": {"Preliminary": 1, "unset": 1},
                 "programme_stage": {"definition": 1, "unset": 1},
                 "legacy_meta_plateau": {}},
    "tranches": {"total": 2, "numbers": [0, 1], "states": {"closed": 1, "planned": 1},
                 "reviews": {"total": 1, "continue": 1}},
    "benefits": {"profiles": 2, "status": {"active": 1, "draft": 1}, "links": 1,
                 "measurements": 2, "transitions": 1, "realisation": {"realised": 1}},
    "contracts": {"total": 2, "live": 1, "superseded": 1,
                  "kinds": {"delivery_contract": 1, "statement_of_architecture_work": 1},
                  "compliance_reviews": 1, "levels": {"compliant": 1},
                  "live_without_compliance_review": 0,
                  "projects_with_live_contract": 1, "projects_without_live_contract": 1,
                  "projects_without_live_contract_keys": ["P0"]},
    "registers": {"risk": {"mitigated": 1, "open": 1}},
    "artefacts": {"governed_assets": 2, "documents": 8, "documents_published": 7,
                  "strategies_approved": 1,
                  "realization_plans": [{"key": "benefits_realization_plan_x", "status": "approved"}],
                  "plans_approved": ["benefits_realization_plan"],
                  "plan_documents": {"communications-plan": 1, "information-plan": 1,
                                     "quality-plan": 1, "resource-plan": 1}},
    "p0_definition_set": {"declared_outputs": 2, "published_outputs": 2, "missing_outputs": [],
                          "closure_outputs": ["evidence"],
                          "closure_outputs_published": {"evidence": true}},
    "streams": {"streams": 0, "cells": 0, "tranches": 1, "unassigned": 2},
    "iterations": {"total": 1, "focus_cells": 1},
    "benefit_dependencies": {"total": 1},
    "plan_bindings": {"total": 1}
  }
}
EOF

# 1. parity: the raw snapshot equals its evidence.
# @verify=study-freshness-parity
if python3 "$CHECKER" --snapshot "$TMP/snapshot.json" --evidence "$EVIDENCE" > "$TMP/parity.log" 2>&1; then
  ok "a matching record passes"
else
  bad "a matching record must pass"; cat "$TMP/parity.log"
fi
grep -q 'parity' "$TMP/parity.log" && ok "the parity run names its verdict" || bad "parity line missing"

# 2. the served wrapper form parses to the same document.
{ printf 'window.CONVEYOR_SNAPSHOT = '; tr -d '\n' < "$TMP/snapshot.json"; printf ';\n'; } > "$TMP/snapshot.js"
if python3 "$CHECKER" --snapshot "$TMP/snapshot.js" --evidence "$EVIDENCE" > /dev/null 2>&1; then
  ok "the served window wrapper is accepted"
else
  bad "the served window wrapper must be accepted"
fi

# 2b. the live path: an HTTP fetch of the served wrapper through the same code the schedule runs.
# @verify=study-freshness-live
SERVE="$TMP/serve"; mkdir -p "$SERVE"; cp "$TMP/snapshot.js" "$SERVE/snapshot.js"
cat > "$TMP/server.py" <<'PY'
import functools, http.server, socketserver, sys
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=sys.argv[1])
with socketserver.TCPServer(("127.0.0.1", 0), handler) as httpd:
    with open(sys.argv[2], "w") as port_file:
        port_file.write(str(httpd.server_address[1]))
    httpd.serve_forever()
PY
python3 "$TMP/server.py" "$SERVE" "$TMP/port" > "$TMP/server.log" 2>&1 &
SERVER_PID=$!
PORT=""
for _ in $(seq 1 100); do
  [ -s "$TMP/port" ] && PORT="$(cat "$TMP/port")" && break
  sleep 0.05
done
if [ -n "$PORT" ] && python3 "$CHECKER" --live --live-url "http://127.0.0.1:$PORT/snapshot.js" \
    --evidence "$EVIDENCE" > "$TMP/live.log" 2>&1; then
  ok "the live fetch path compares over HTTP"
else
  bad "the live fetch path must compare over HTTP"; cat "$TMP/live.log" 2>/dev/null || true
fi
kill "$SERVER_PID" 2>/dev/null || true; SERVER_PID=""

# 3. drift: one more project moves projects.total and projects.status.active; a second iteration
# with two focus cells, one benefit dependency and one plan binding move those three sections.
# @verify=study-freshness-drift
python3 - "$TMP/snapshot.json" "$TMP/snapshot-drift.json" <<'PY'
import json, sys
snapshot = json.load(open(sys.argv[1]))
snapshot["programme"]["projects"].append(
    {"id": "p2", "key": "NEW", "status": "active", "programme_stage": "delivery",
     "meta": {"adm_phase": "G"}})
snapshot["architecture"]["iterations"].append({"key": "I2", "focus": ["stream-a/cell-1", "stream-a/cell-2"]})
snapshot["msp"]["benefit_dependencies"].append({})
snapshot["msp"]["plan_bindings"].append({})
json.dump(snapshot, open(sys.argv[2], "w"))
PY
status=0
python3 "$CHECKER" --snapshot "$TMP/snapshot-drift.json" --evidence "$EVIDENCE" > "$TMP/drift.log" 2>&1 || status=$?
[ "$status" -eq 1 ] && ok "a drifted record exits 1" || bad "a drifted record must exit 1 (got $status)"
grep -q 'projects.total: live 3, evidence 2' "$TMP/drift.log" \
  && ok "the drift names the figure and both values" || bad "the drift must name the figure and both values"
grep -q 'projects.status.active: live 2, evidence 1' "$TMP/drift.log" \
  && ok "the drift names the changed bucket" || bad "the drift must name the changed bucket"
grep -q 'projects.adm_phase.G: live 1, absent from the evidence' "$TMP/drift.log" \
  && ok "the drift names a category the evidence does not carry" \
  || bad "the drift must name a new category, not only changed numbers"
grep -q 'iterations.total: live 2, evidence 1' "$TMP/drift.log" \
  && ok "the drift compares the iteration total" || bad "the drift must compare iterations.total"
grep -q 'iterations.focus_cells: live 3, evidence 1' "$TMP/drift.log" \
  && ok "the drift compares the iteration focus cells" || bad "the drift must compare iterations.focus_cells"
grep -q 'benefit_dependencies.total: live 2, evidence 1' "$TMP/drift.log" \
  && ok "the drift compares the benefit dependency total" || bad "the drift must compare benefit_dependencies.total"
grep -q 'plan_bindings.total: live 2, evidence 1' "$TMP/drift.log" \
  && ok "the drift compares the plan binding total" || bad "the drift must compare plan_bindings.total"
grep -qF "contracts.projects_without_live_contract_keys: live ['NEW', 'P0'], evidence ['P0']" "$TMP/drift.log" \
  && ok "the drift compares the projects without a live contract" \
  || bad "the drift must compare contracts.projects_without_live_contract_keys"
if grep -qF "$EVIDENCE" "$TMP/drift.log"; then
  ok "the drift names the evidence directory"
else
  bad "the drift must name the evidence directory"; grep 'evidence:' "$TMP/drift.log" || true
fi
grep -q 're-measure' "$TMP/drift.log" \
  && ok "the drift names the re-measure procedure" || bad "the drift must name the re-measure procedure"

# 4. the scheduled acceptance run invokes the checker.
# @verify=study-freshness-scheduled
if grep -q 'check-study-freshness.py --live' "$(git rev-parse --show-toplevel)/.github/workflows/acceptance.yml"; then
  ok "the scheduled acceptance run invokes the checker"
else
  bad "the acceptance workflow must invoke the checker"
fi

# 5. an absent evidence set refuses.
mkdir -p "$TMP/empty"
status=0
python3 "$CHECKER" --snapshot "$TMP/snapshot.json" --evidence "$TMP/empty" > "$TMP/absent.log" 2>&1 || status=$?
[ "$status" -eq 2 ] && ok "an absent evidence set refuses (exit 2)" || bad "an absent evidence set must exit 2 (got $status)"

exit "$fail"
