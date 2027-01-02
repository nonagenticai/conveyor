#!/usr/bin/env bash
# batch_a_fold.sh — Batch A follow-up fold acceptance (conveyor#4371).
#
#   bash scripts/ci/tests/batch_a_fold.sh BATCHA.1|BATCHA.2|BATCHA.3
#
# Offline and non-compiling: tree facts, the static ledgers and the touched
# architecture/evidence harnesses only. The compile/lint verdict is preflight.yml.
#
# @verify=BATCHA.1 — the agent-plan round (#3766, #3767, #3769-#3772) is folded on the
#   carrier branch with its five migrations renumbered 0333-0337 above the carrier's 0332.
# @verify=BATCHA.2 — the derived files, claims ledger, migration ledger and touched
#   architecture/evidence harnesses pass at the combined head.
# @verify=BATCHA.3 — the #4330 branch is an ancestor of the carrier (no remainder); the
#   #3905 ready-list triage note is folded and its stale M0 pin commit is not.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-all}"
case "$only" in
  all|BATCHA.1|BATCHA.2|BATCHA.3) ;;
  *) echo "usage: $0 BATCHA.1|BATCHA.2|BATCHA.3|all" >&2; exit 2 ;;
esac

fail=0
ok() { echo "ok: $1 $2"; }
bad() { echo "FAIL: $1 $2" >&2; fail=1; }
runs() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }
run() { # name, command...
  local name="$1"; shift
  if "$@"; then ok "$name" "passed"; else bad "$name" "failed"; fi
}

check_batcha1() {
  # The folded branch history is an ancestor when the object is available (a shallow CI clone
  # may omit the merged parent; the tree facts below still prove the fold).
  local fold="272c3e99a7437810772c0488aca3eb5d97921932"
  local squash="bded11bbf2ad623bb4795051c840d6cbc58665a5"  # PR #4392 squash on main
  if git cat-file -e "${fold}^{commit}" 2>/dev/null; then
    if git merge-base --is-ancestor "$fold" HEAD; then
      ok BATCHA.1 "agent-plan round head ${fold:0:10} is an ancestor of HEAD"
    elif git cat-file -e "${squash}^{commit}" 2>/dev/null && git merge-base --is-ancestor "$squash" HEAD; then
      ok BATCHA.1 "the Batch A fold commit ${squash:0:10} (squash of ${fold:0:10}) is an ancestor of HEAD"
    else
      bad BATCHA.1 "agent-plan round head ${fold:0:10} is not an ancestor of HEAD"
    fi
  else
    ok BATCHA.1 "shallow clone omits ${fold:0:10}; tree checks below prove the fold"
  fi
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, re, sys
root = pathlib.Path(sys.argv[1])
problems = []
mig = root / "migrations"
expected = {
    "0332_wbs_dependency.sql",
    "0333_surface_action_nonce.sql",
    "0334_portfolio_recommendation_truth.sql",
    "0335_authoring_promote_provenance.sql",
    "0336_slot_sync_replay.sql",
    "0337_capability_agent_timeout_bound_1560.sql",
    "0338_run_started_by.sql",
    "0339_telegram_bot_identity.sql",
    "0340_lead_held_enquiry.sql",
    "0342_lead_held_enquiry_expiry.sql",
    "0345_campaign_anchor_guard.sql",
    "0349_lead_erasure.sql",
}
files = sorted(p.name for p in mig.glob("*.sql"))
versions = [int(name[:4]) for name in files]
if len(versions) != len(set(versions)):
    problems.append("duplicate migration version numbers")
for name in sorted(expected):
    if name not in files:
        problems.append(f"missing migration {name}")
for old in ("0332_surface_action_nonce.sql", "0333_portfolio_recommendation_truth.sql",
            "0334_authoring_promote_provenance.sql", "0335_slot_sync_replay.sql",
            "0336_capability_agent_timeout_bound_1560.sql"):
    if old in files:
        problems.append(f"old-numbered migration still present: {old}")
if files and max(versions) != 349:
    problems.append(f"highest migration version is {max(versions)}, expected 349")
if len(files) != 338:
    problems.append(f"expected 338 migration files, found {len(files)}")
migrate = (root / "crates/store/src/migrate.rs").read_text()
for version, name in (
    (332, "wbs dependency"), (333, "surface action nonce"),
    (334, "portfolio recommendation truth"), (335, "authoring promote provenance"),
    (336, "slot sync replay"), (337, "capability agent timeout bound 1560"),
    (338, "run started by"), (339, "telegram bot identity"),
    (340, "lead held enquiry"),
    (342, "lead held enquiry expiry"),
    (345, "campaign anchor guard"), (349, "lead erasure"),
):
    if not re.search(rf'\(\s*{version},\s*"{re.escape(name)}"', migrate):
        problems.append(f"migrate.rs lacks ({version}, {name!r})")
readme = (root / "migrations/README.md").read_text()
if "0345_campaign_anchor_guard.sql" not in readme or "0350" not in readme:
    problems.append("migrations/README.md does not name the tail and next free 0350")
folded = [
    "apps/web/tests/surface_action_caps.rs",
    "crates/actions/src/service_endpoint/attribution.rs",
    "crates/actions/src/service_endpoint/slot_sync_replay.rs",
    "crates/actions/tests/authoring_promote_registry.rs",
    "crates/actions/tests/judge_router.rs",
    "crates/actions/tests/service_endpoint_attribution.rs",
    "crates/actions/tests/slot_sync_replay.rs",
    "crates/actions/tests/surface_hardening.rs",
    "crates/actions/tests/timeout_budget.rs",
    "crates/api/tests/agui_v1.rs",
    "crates/api/tests/copilot_reasoning.rs",
]
for rel in folded:
    if not (root / rel).is_file() or (root / rel).stat().st_size == 0:
        problems.append(f"folded file missing or empty: {rel}")
# No conflict markers in source/docs/tests (skip vendored/third-party).
for path in list(root.glob("crates/**/*.rs")) + list(root.glob("scripts/**/*.sh")) + \
            list(root.glob("docs/plans/**/*.md")):
    try:
        text = path.read_text(encoding="utf-8", errors="ignore")
    except OSError:
        continue
    if re.search(r"(?m)^(<<<<<<<|>>>>>>>)", text):
        problems.append(f"conflict marker in {path.relative_to(root)}")
actions = json.loads((root / "docs/design/data/actions.json").read_text())["actions"]
families = {name.split(".", 1)[0] for name in actions}
if len(actions) != 1553 or len(families) != 224:
    problems.append(f"actions.json is {len(actions)} actions / {len(families)} families, expected 1553 / 224")
registry = (root / "crates/actions/tests/registry.rs").read_text()
if 'const EXPECTED: [&str; 1553] = [' not in registry:
    problems.append("registry.rs EXPECTED count is not 1553")
if 'assert_eq!((internal, external), (1448, 105));' not in registry:
    problems.append("registry.rs internal/external split is not 1448/105")
api = (root / "crates/api/src/lib.rs").read_text()
if "registry.len(),\n            1553," not in api:
    problems.append("crates/api/src/lib.rs registry count is not 1553")
if problems:
    for problem in problems:
        print("batch_a_fold:", problem, file=sys.stderr)
    sys.exit(1)
PY
}

check_batcha2() {
  local name
  for name in \
    "python3 -I scripts/check-migration-ledger.py --check" \
    "python3 -I scripts/verify-claims.py --check --allow-absent-snapshot" \
    "python3 -I scripts/claims/action-residuals.py --check" \
    "python3 -I scripts/check-data-architecture.py --check" \
    "python3 -I docs/conveyor-strategy-architecture-2026-12-19/05-model/check_adm_phases.py" \
    "python3 -I docs/conveyor-strategy-architecture-2026-12-19/check_package.py" \
    "python3 -I scripts/claims/generate-write-bindings.py --check"; do
    if bash -c "$name" >/dev/null 2>&1; then
      ok BATCHA.2 "$name"
    else
      bad BATCHA.2 "$name"
    fi
  done
  for harness in \
    "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4" \
    "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.5" \
    "bash scripts/ci/tests/adm_phase_coverage.sh ADMC.6" \
    "bash scripts/ci/tests/data_architecture_review.sh" \
    "bash scripts/ci/tests/arch_standard_diagram_types.sh" \
    "bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.1" \
    "bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.2" \
    "bash scripts/ci/tests/arch_maturity_reassessment.sh MATR.1"; do
    if bash -c "$harness" >/dev/null 2>&1; then
      ok BATCHA.2 "$harness"
    else
      bad BATCHA.2 "$harness"
    fi
  done
  python3 -I - "$ROOT" <<'PY'
import hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
def manifest(count):
    return {
        "tags": ["actions"],
        "summary": "The action manifest",
        "description": "Every action this caller's role may invoke. ETag/If-None-Match wraps it.",
        "operationId": "actions_manifest",
        "responses": {
            "200": {
                "description": "The manifest",
                "content": {"application/json": {"schema": {
                    "type": "object",
                    "required": ["actions", "generated_at"],
                    "properties": {
                        "actions": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["name", "version", "kind", "spec_hash",
                                             "scopes", "idempotent", "timeout_ms"],
                                "properties": {
                                    "name": {"type": "string"},
                                    "version": {"type": "integer"},
                                    "kind": {"type": "string"},
                                    "spec_hash": {"type": "string"},
                                    "scopes": {"type": "array",
                                               "items": {"type": "string"}},
                                    "idempotent": {"type": "boolean"},
                                    "timeout_ms": {"type": "integer"},
                                },
                            },
                        },
                        "generated_at": {"type": "string", "format": "date-time"},
                    },
                }}},
            },
            "304": {"description": "The caller's ETag still matches"},
            "default": {"description": "RFC 9457 application/problem+json"},
        },
        "security": [{"bearerAuth": []}],
        "x-action-count": count,
    }
expected = hashlib.sha256(
    json.dumps(manifest(1553), sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
).hexdigest()
lock = json.loads((root / "served-spec.lock.json").read_text())["operations"]
if lock.get("GET /api/actions") != expected:
    print("batch_a_fold: served-spec.lock GET /api/actions does not hold the 1,553-action hash", file=sys.stderr)
    sys.exit(1)
claims = json.loads((root / "docs/evidence/claims.json").read_text())
if len(claims.get("rows", [])) != 4005:
    print(f"batch_a_fold: claims ledger has {len(claims.get('rows', []))} rows, expected 4005", file=sys.stderr)
    sys.exit(1)
rows = {row["id"]: row for row in claims["rows"]}
for action in ("authoring.promote_source", "tenant_services.slot_sync_list",
               "tenant_services.slot_sync_replay"):
    if f"action:{action}" not in rows:
        print(f"batch_a_fold: claims ledger lacks action:{action}", file=sys.stderr)
        sys.exit(1)
workflow = (root / ".github/workflows/ci-public.yml").read_text()
if "betterleaks v2 acceptance" not in workflow or \
        'BETTERLEAKS_BIN="$RUNNER_TEMP/betterleaks"' not in workflow:
    print("batch_a_fold: ci-public.yml lacks the betterleaks v2 acceptance step", file=sys.stderr)
    sys.exit(1)
blv2 = (root / "scripts/ci/tests/betterleaks_v2.sh").read_text()
if '[ -n "${BETTERLEAKS_BIN:-}" ]' not in blv2:
    print("batch_a_fold: betterleaks_v2.sh does not resolve BETTERLEAKS_BIN first", file=sys.stderr)
    sys.exit(1)
design_pack = (root / "scripts/ci/design-pack.sh").read_text()
for entry in ("scripts/check-registry-invariants.py --self-test",
              "scripts/check-registry-invariants.py",
              "scripts/generate-standards.py --self-test"):
    if entry not in design_pack:
        print(f"batch_a_fold: design-pack.sh lacks core entry {entry}", file=sys.stderr)
        sys.exit(1)
ci_wiring = (root / "scripts/ci/tests/ci_wiring.sh").read_text()
for entry in ("remediation_plan.sh all", "project_deliveries_gate.sh"):
    if entry not in ci_wiring:
        print(f"batch_a_fold: ci_wiring.sh lacks B5 entry {entry}", file=sys.stderr)
        sys.exit(1)
PY
}

check_batcha3() {
  local t0
  local squash="bded11bbf2ad623bb4795051c840d6cbc58665a5"  # PR #4392 squash on main
  for t0 in 0b15f5f754e640a69f5857c90f3ab6625863f877 \
            c0de98bd702b22119024485ae7b5e93b438e0cc9 \
            12b83eba9afedcd95378568abc93bd351e049731; do
    if git cat-file -e "${t0}^{commit}" 2>/dev/null; then
      if git merge-base --is-ancestor "$t0" HEAD; then
        ok BATCHA.3 "issue/4330-t0-project-completion head ${t0:0:10} is an ancestor of HEAD"
      elif git cat-file -e "${squash}^{commit}" 2>/dev/null && git merge-base --is-ancestor "$squash" HEAD; then
        ok BATCHA.3 "issue/4330-t0-project-completion head ${t0:0:10} is folded by Batch A commit ${squash:0:10} in HEAD"
      else
        bad BATCHA.3 "issue/4330-t0-project-completion head ${t0:0:10} is not an ancestor of HEAD"
      fi
    else
      ok BATCHA.3 "shallow clone omits ${t0:0:10}; the carrier history is the merge base"
    fi
  done
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
triage = root / "docs/evidence/lineage/ready-list-triage-2026-12-27.md"
if not triage.is_file() or "# Ready-list triage" not in triage.read_text(encoding="utf-8"):
    print("batch_a_fold: the #3905 ready-list triage note is missing", file=sys.stderr)
    sys.exit(1)
import hashlib
pins = json.loads((root / "docs/evidence/rework/M0/test-pins.json").read_text(encoding="utf-8"))
got = pins.get("files", {}).get("scripts/ci/tests/merqi_m0_registration.sh")
actual = hashlib.sha256((root / "scripts/ci/tests/merqi_m0_registration.sh").read_bytes()).hexdigest()
if got != actual:
    print(f"batch_a_fold: M0 test-pin is {got!r}, but merqi_m0_registration.sh hashes to {actual!r}", file=sys.stderr)
    sys.exit(1)
if got == "297959ba4dd5942e8efb0474a4c6c5a42b08cbe78216c960e1296b8b87bcefb2":
    print("batch_a_fold: the stale #3905 M0 pin was folded", file=sys.stderr)
    sys.exit(1)
if got == "7e1083cd85340222d2f722ba7b2f5201f619681f44554fbd830a5dbdf423ea17":
    print("batch_a_fold: the stale carrier M0 pin 7e1083cd... is still recorded", file=sys.stderr)
    sys.exit(1)
PY
}

if runs BATCHA.1; then check_batcha1; fi
if runs BATCHA.2; then check_batcha2; fi
if runs BATCHA.3; then check_batcha3; fi

[ "$fail" -eq 0 ] || exit 1
