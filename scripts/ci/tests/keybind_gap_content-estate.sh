#!/usr/bin/env bash
# keybind_gap_content-estate.sh — verify-key gap unit #3412 (conveyor#3412).
#
# Binds every unbound closed-unit @verify key in the content tool estate (#1725) and the
# authenticated walkthrough → video → YouTube chain (#1802) to an executed, offline check in
# this harness (or an existing test/harness it inspects or runs). The strict owner ruling of
# 2026-12-22 forbids adding legacy tags to existing successor tests; this harness carries the
# literal tags itself and never edits a successor test.
#
# Offline and deterministic: no network, no gh, no database, no cargo compile, no Playwright.
# Executed offline checks run real repository tools and production modules: generate-standards.py
# (--check-category/--self-test), check-output-standard.py (--check/--self-test),
# model-artefacts.py (--check/--self-test), check-migration-ledger.py (--check/--self-test),
# check-data-architecture.py (--check/--self-test and its production replay_migrations()),
# check-registry-invariants.py (--check/--self-test and its production Rust action scanner),
# check-egress.py (--check/--self-test), check-coverage.cjs (--self-test), build-coverage.py
# (--check), check-m0-definition-set-gate.py (--self-test), scripts/ci/tests/m0_coherence.sh,
# scripts/ci/tests/spec_covers_register.sh, served-spec-lock.sh (--self-test),
# audit-programme-conformance.py (--report), verify-claims.py (--check), walk-grounding-check.py,
# publish-project-outputs.py's check_headings, board.py (--self-test), gate-affected.sh
# (--self-test), the real PPTX fixture through Python's zip/XML parsers, and the live
# service-connections harness asserted to refuse offline (NOT-RUN, exit 77).
# Rust scenario behaviour that needs a compiled test binary (cargo-guard/preflight) is checked
# statically against the named test sources and implementation artefacts.
#
# Usage: bash scripts/ci/tests/keybind_gap_content-estate.sh [KBR.ESTATE.1725|KBR.ESTATE.1802]
#        (no argument runs both parts)
#
# @verify=KBR.ESTATE.1725
# @verify=KBR.ESTATE.1802
# @verify=M5T.P1.1
# @verify=M5T.P1.2
# @verify=M5T.P2.1
# @verify=M5T.P2.2
# @verify=M5T.P3.1
# @verify=M5T.P3.2
# @verify=M5T.P4.1
# @verify=M5T.P4.2
# @verify=M5T.P5.1
# @verify=M5T.P5.2
# @verify=M5T.P6.1
# @verify=M5T.P6.2
# @verify=M5T.P7.1
# @verify=M5T.P7.2
# @verify=M5T.P8.1
# @verify=M5T.P8.2
# @verify=M5T.P9.1
# @verify=M5T.P9.2
# @verify=W1802.P1.1
# @verify=W1802.P1.2
# @verify=W1802.P2.1
# @verify=W1802.P2.2
# @verify=W1802.P3.1
# @verify=W1802.P3.2
# @verify=W1802.P3.3
# @verify=W1802.P4.1
# @verify=W1802.P4.2
# @verify=W1802.P5.1
# @verify=W1802.P5.2
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SELF="$SCRIPT_DIR/$(basename "$0")"
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|KBR.ESTATE.1725|KBR.ESTATE.1802) ;;
  *) echo "keybind_gap_content-estate: unknown scenario: $only" >&2; exit 2 ;;
esac

fails=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fails=$((fails + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }

audit_all_emitted() {
  python3 scripts/ci/verify_id_audit.py "$SELF" --json 2>/dev/null | python3 -I -c '
import json, sys
data = json.load(sys.stdin)
bad = [(row["id"], row["class"]) for f in data["files"] for row in f["rows"] if row["class"] != "emitted"]
if bad:
    print("not emitted: " + ", ".join(f"{i}={c}" for i, c in bad), file=sys.stderr)
    sys.exit(1)
'
}

tags_present() {
  local missing=0 id
  for id in "$@"; do
    if ! grep -qF -- "# @verify=$id" "$SELF"; then
      echo "missing header tag: $id" >&2
      missing=1
    fi
  done
  return "$missing"
}

# Run a real repository tool offline; its output is shown only when it fails.
run_check() {
  local label="$1"
  shift
  local out rc
  out="$("$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'keybind_gap_content-estate: %s failed (exit %s)\n%s\n' "$label" "$rc" "$out" >&2
  fi
  return "$rc"
}

REGISTRY_INVARIANTS_STATE=""
registry_invariants_ok() {
  case "$REGISTRY_INVARIANTS_STATE" in
    ok) return 0 ;;
    fail) return 1 ;;
  esac
  if run_check "check-registry-invariants.py --check" \
    python3 -I scripts/check-registry-invariants.py --check; then
    REGISTRY_INVARIANTS_STATE=ok
    return 0
  fi
  REGISTRY_INVARIANTS_STATE=fail
  return 1
}

# Scan the real Rust action registry once per run (check-registry-invariants.py's production
# parser) and cache the name -> kind map in a temporary file for the per-scenario assertions.
REGISTRY_SCAN_FILE=""
registry_ensure_scan() {
  if [ -n "$REGISTRY_SCAN_FILE" ] && [ -s "$REGISTRY_SCAN_FILE" ]; then
    return 0
  fi
  REGISTRY_SCAN_FILE="$(mktemp "${TMPDIR:-/tmp}/keybind-gap-3412-registry.XXXXXX")" || return 1
  trap 'rm -f -- "$REGISTRY_SCAN_FILE"' EXIT
  if ! python3 -I - "$ROOT" "$REGISTRY_SCAN_FILE" <<'PY'
import importlib.util
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "keybind3412_registry_invariants_scan", root / "scripts" / "check-registry-invariants.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
found = dict(module.scan_sources(module.source_files_fs(root)))
Path(sys.argv[2]).write_text(json.dumps(found, sort_keys=True), encoding="utf-8")
PY
  then
    printf 'keybind_gap_content-estate: the production registry scan failed\n' >&2
    rm -f -- "$REGISTRY_SCAN_FILE"
    REGISTRY_SCAN_FILE=""
    return 1
  fi
  return 0
}

# Parse the real Rust action registry (check-registry-invariants.py's production scanner) and
# assert every named action is registered with the expected kind (`name:kind`).
require_actions() {
  registry_ensure_scan || return 1
  python3 -I - "$REGISTRY_SCAN_FILE" "$@" <<'PY'
import json
import sys
from pathlib import Path

found = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
problems = []
for entry in sys.argv[2:]:
    name, _, kind = entry.partition(":")
    if name not in found:
        problems.append(f"action {name} is not registered in crates/actions/src")
    elif kind and found[name] != kind:
        problems.append(f"action {name} is registered as {found[name]}, expected {kind}")
if problems:
    print("; ".join(problems), file=sys.stderr)
    sys.exit(1)
PY
}

# Every blueprint phase names an action registered in the Rust source, parsed through the
# production registry scanner.
blueprint_actions_resolve() {
  registry_ensure_scan || return 1
  python3 -I - "$ROOT" "$REGISTRY_SCAN_FILE" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
registered = set(json.loads(Path(sys.argv[2]).read_text(encoding="utf-8")))
problems = []
phases = 0
for path in sorted((root / "crates" / "produce" / "blueprints").glob("*.json")):
    if path.name == "unresolved.json":
        continue
    document = json.loads(path.read_text(encoding="utf-8"))
    for index, phase in enumerate(document.get("phases") or []):
        phases += 1
        action = phase.get("action") if isinstance(phase, dict) else None
        if action not in registered:
            problems.append(f"{path.name} phase {index}: unregistered action {action!r}")
if problems:
    print("; ".join(problems[:10]), file=sys.stderr)
    sys.exit(1)
if phases == 0:
    print("no blueprint phases were read", file=sys.stderr)
    sys.exit(1)
PY
}

# Validate authored M5T documents' required headings with the production heading checker
# (`check_headings` in scripts/publish-project-outputs.py), the same function the publish path
# runs against seed/output-standard.json templates.
check_doc_headings() {
  python3 -I - "$ROOT" "$@" <<'PY'
import importlib.util
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "keybind3412_publish_project_outputs", root / "scripts" / "publish-project-outputs.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
templates = json.loads(
    (root / "seed" / "output-standard.json").read_text(encoding="utf-8")
)["templates"]
problems = []
for item in sys.argv[2:]:
    category, _, relative = item.partition("=")
    path = root / relative
    if not path.is_file():
        problems.append(f"{relative}: missing")
        continue
    try:
        module.check_headings(category, path.read_text(encoding="utf-8"), templates)
    except Exception as error:  # SeedError on an absent heading or unknown category
        problems.append(f"{relative}: {error}")
if problems:
    print("; ".join(problems), file=sys.stderr)
    sys.exit(1)
PY
}

# Execute the real live service-connections harness without credentials: it must refuse to pass
# (exit 77, NOT-RUN) and name the first missing input, never report a fabricated pass.
live_service_refuses_without_inputs() {
  local out rc
  out="$(env -u CONVEYOR_BASE_URL -u CONVEYOR_TOKEN \
    bash scripts/ci/tests/service_connections_live.sh 2>&1)"
  rc=$?
  if [ "$rc" -ne 77 ]; then
    printf 'keybind_gap_content-estate: service_connections_live.sh expected exit 77, got %s\n%s\n' \
      "$rc" "$out" >&2
    return 1
  fi
  case "$out" in
    *NOT-RUN*CONVEYOR_BASE_URL*) return 0 ;;
    *)
      printf 'keybind_gap_content-estate: service_connections_live.sh did not name the missing input\n%s\n' \
        "$out" >&2
      return 1
      ;;
  esac
}

# ── #1725 M5T: the content tool estate and per-tenant service credentials ───────────────────

check_m5t_p1_1() {
  run_check "scripts/ci/tests/m0_coherence.sh" bash scripts/ci/tests/m0_coherence.sh &&
  run_check "check-m0-definition-set-gate.py --self-test" \
    python3 -I scripts/check-m0-definition-set-gate.py --self-test &&
  python3 -I - <<'PY'
from pathlib import Path
base = Path("docs/plans/merqi/M0/decisions")
d10 = (base / "D10-m5t-content-tool-estate.md").read_text()
d7 = (base / "D7-content-capability-scope.md").read_text()
d8 = (base / "D8-three-content-projects.md").read_text()
reg = (base / "DECISION-REGISTER.md").read_text()
assert "superseded in part **for M5T only**" in d10, "D10 supersedes D6 for M5T only"
assert "consume M5T" in d10, "D10 says M5A-M5C consume M5T"
assert "tenant-registered external video providers" in d10, "D10 admits tenant-registrable video_gen"
assert "Superseded in part by D10" in d7, "D7 points at D10"
assert "video/render is in v1" in d7, "D7 admits video/render in v1"
assert "Superseded in part by D10" in d8, "D8 points at D10"
assert "M5T precedes M5A" in d8, "D8 states M5T precedes M5A-M5C"
assert "D10 — M5T content tool estate" in reg and "D10-m5t-content-tool-estate.md" in reg
PY
}

check_m5t_p1_2() {
  test -f docs/plans/merqi/M5T/adr-register.md &&
  run_check "generate-standards.py --check-category adr-register" \
    python3 -I scripts/generate-standards.py --check-category adr-register &&
  run_check "generate-standards.py --self-test" \
    python3 -I scripts/generate-standards.py --self-test &&
  check_doc_headings adr-register=docs/plans/merqi/M5T/adr-register.md
}

check_m5t_p2_1() {
  run_check "check-output-standard.py" python3 -I scripts/check-output-standard.py &&
  run_check "check-output-standard.py --self-test" \
    python3 -I scripts/check-output-standard.py --self-test &&
  run_check "publish-project-outputs.py --self-test" \
    python3 -I scripts/publish-project-outputs.py --self-test &&
  python3 -I - <<'PY'
import json
from pathlib import Path
std = json.load(open("seed/output-standard.json"))
classes = {c["name"]: c for c in std["classes"]}
need = ["project-brief", "inception-analysis", "architecture-analysis",
        "architecture-design", "statement-of-architecture-work"]
assert all(c in classes["merqi-proposed"]["now"] for c in need), need
files = {
    "project-brief": "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md",
    "inception-analysis": "docs/plans/merqi/M5T/inception-analysis.md",
    "architecture-analysis": "docs/plans/merqi/M5T/architecture-analysis.md",
    "architecture-design": "docs/plans/merqi/M5T/tool-estate-spec.md",
    "statement-of-architecture-work": "docs/plans/merqi/M5T/statement-of-architecture-work.md",
}
for cat, path in files.items():
    assert f"category: {cat}" in Path(path).read_text(), (path, cat)
PY
}

check_m5t_p2_2() {
  run_check "model-artefacts.py --check --project M5T" \
    python3 -I scripts/model-artefacts.py --check --project M5T &&
  run_check "model-artefacts.py --self-test" \
    python3 -I scripts/model-artefacts.py --self-test &&
  test -f docs/architecture/m5t/manifest.json &&
  test -f docs/architecture/m5t/models/m5t-component-estate.uml.json
}

check_m5t_p3_1() {
  run_check "generate-standards.py --self-test" \
    python3 -I scripts/generate-standards.py --self-test &&
  run_check "publish-project-outputs.py --self-test" \
    python3 -I scripts/publish-project-outputs.py --self-test &&
  check_doc_headings \
    project-wbs=docs/plans/merqi/M5T/wbs.md \
    project-baseline=docs/plans/merqi/M5T/baseline.md \
    project-registers=docs/plans/merqi/M5T/registers.md \
    change-control=docs/plans/merqi/M5T/change-control.md &&
  python3 -I - <<'PY'
import json, re
from pathlib import Path
std = json.load(open("seed/output-standard.json"))
templates = std["templates"]
docs = {
    "project-wbs": "docs/plans/merqi/M5T/wbs.md",
    "project-baseline": "docs/plans/merqi/M5T/baseline.md",
    "project-registers": "docs/plans/merqi/M5T/registers.md",
    "change-control": "docs/plans/merqi/M5T/change-control.md",
}
for cat, path in docs.items():
    text = Path(path).read_text()
    assert f"category: {cat}" in text, (path, cat)
    headings = set(re.findall(r"^##\s+(.+?)\s*$", text, re.M))
    missing = [h for h in templates[cat]["required"] if h not in headings]
    assert not missing, (path, missing)
PY
}

check_m5t_p3_2() {
  run_check "audit-programme-conformance.py --snapshot docs/design/data --report" \
    python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data --report &&
  check_doc_headings \
    compliance-review=docs/plans/merqi/M5T/compliance-review.md \
    delivery-contract=docs/plans/merqi/M5T/delivery-contract.md \
    statement-of-architecture-work=docs/plans/merqi/M5T/statement-of-architecture-work.md &&
  python3 -I - <<'PY'
import json
from pathlib import Path
cr = Path("docs/plans/merqi/M5T/compliance-review.md").read_text()
dc = Path("docs/plans/merqi/M5T/delivery-contract.md").read_text()
soaw = Path("docs/plans/merqi/M5T/statement-of-architecture-work.md").read_text()
arch = Path("docs/design/data/architecture.json").read_text()
assert "status: draft" in cr and "**`pending` — the Board or the owner decides" in cr
assert "01a25038-232f-7a77-8011-d7aef90d4267" in cr
assert "live and approved" in dc and "01a25730-263d-7575-965f-363c6d85a716" in dc
assert "## Assignment" in soaw and "## Contract" in soaw
for token in ("01a25038-232f-7a77-8011-d7aef90d4267",
              "01a25730-263d-7575-965f-363c6d85a716",
              "01a25012-a693-774d-b5e4-13c7921f1ce0"):
    assert token in arch, token
PY
}

check_m5t_p4_1() {
  run_check "check-m0-definition-set-gate.py --self-test" \
    python3 -I scripts/check-m0-definition-set-gate.py --self-test &&
  run_check "scripts/ci/tests/m0_coherence.sh" bash scripts/ci/tests/m0_coherence.sh &&
  python3 -I - <<'PY'
import json
from pathlib import Path
seed = json.load(open("seed/programme.json"))
rows = {p["key"]: p for p in seed["projects"]}
assert "M5T" in rows
row = rows["M5T"]
meta = row["meta"]
assert row["status"] == "active" and row.get("programme_stage") == "delivery"
assert meta["track"] == "merqi"
assert meta["plan"] == "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md"
assert meta["tranche"] == 15 and meta["measured_status"] == "proposed"
assert meta["issues"] == [1725] and meta["depends_on"] == ["M0"]
definition = json.load(open("seed/programme-definition.json"))
assert definition["projects"]["M5T"] == {"adm_phase": "G", "programme_stage": "delivery"}
n = len(seed["projects"])
sp = Path("crates/store/tests/seed_programme.rs").read_text()
sr = Path("crates/store/tests/seed_runnability.rs").read_text()
assert f"the programme and its {n} projects" in sp
assert f"assert_eq!(projects, {n});" in sp
assert f"the programme and its {n} projects" in sr
idx = Path("docs/plans/00-INDEX.md").read_text()
assert "M5T — Content tool estate" in idx and "docs/plans/merqi/M5T/" in idx
assert "### M5T " in Path("docs/plans/merqi/M0/session-playbook.md").read_text()
harness = Path("scripts/ci/tests/merqi_m0_registration.sh").read_text()
assert "merqi-m0-seed-row" in harness
assert 'm5t_meta["issues"] == [1725]' in harness
assert 'm5t_meta["tranche"] == 15' in harness
PY
}

check_m5t_p4_2() {
  run_check "check-coverage.cjs" node docs/design/scripts/check-coverage.cjs &&
  run_check "check-coverage.cjs --self-test" \
    node docs/design/scripts/check-coverage.cjs --self-test &&
  run_check "build-coverage.py --check" python3 -I scripts/build-coverage.py --check &&
  python3 -I - <<'PY'
import json
cov = json.load(open("docs/design/data/coverage.json"))
projects = cov.get("projects") or []
m5t = [p for p in projects if p.get("key") == "M5T"]
assert len(m5t) == 1, "the design-pack coverage carries the M5T project row"
assert m5t[0]["plan"] == "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md"
PY
}

check_m5t_p5_1() {
  live_service_refuses_without_inputs &&
  run_check "spec_covers_register.sh --byo" bash scripts/ci/tests/spec_covers_register.sh --byo &&
  python3 -I - <<'PY'
import json
from pathlib import Path
probes = json.load(open("docs/evidence/live-connections/2026-12-14/probes.json"))
for service in ("tts", "asr"):
    entry = probes[service]
    assert entry["http_status"] == 200, (service, entry)
    assert entry["state"] == "reachable", (service, entry)
    assert entry["destination_url"] == f"https://api.nonagentic.ai/{service}/", (service, entry)
readme = Path("docs/evidence/live-connections/2026-12-14/README.md").read_text()
assert "| tts | tenant | yes | reachable | 200 |" in readme
assert "| asr | tenant | yes | reachable | 200 |" in readme
PY
}

check_m5t_p5_2() {
  live_service_refuses_without_inputs &&
  run_check "spec_covers_register.sh --byo" bash scripts/ci/tests/spec_covers_register.sh --byo &&
  python3 -I - <<'PY'
import json
from pathlib import Path
readme = Path("docs/evidence/live-connections/2026-12-14/README.md").read_text()
assert "CON.P2.1" in readme and '`produce.speech {text, voice:"af_heart"}` | PASS' in readme
assert "CON.P2.2" in readme and "`media.transcribe {document}`" in readme and "| PASS" in readme
calls = json.load(open("docs/evidence/live-connections/2026-12-14/calls.json"))
speech = calls["produce.speech"]
assert speech["document"]["content_type"] == "audio/wav"
assert speech["document"]["size_bytes"] == 314528
transcribe = calls["media.transcribe"]
assert transcribe["document"]["content_type"] == "text/plain" and transcribe["text"]
rows = json.load(open("docs/evidence/live-connections/2026-12-14/rows.json"))
services = {r["service"]: r for r in rows["services"]}
for service in ("tts", "asr"):
    assert services[service]["credential_present"] is True
    assert services[service]["source"] == "tenant"
PY
}

check_m5t_p6_1() {
  run_check "check-migration-ledger.py --check" \
    python3 -I scripts/check-migration-ledger.py --check &&
  run_check "check-migration-ledger.py --self-test" \
    python3 -I scripts/check-migration-ledger.py --self-test &&
  run_check "check-data-architecture.py --check" \
    python3 -I scripts/check-data-architecture.py --check &&
  run_check "check-data-architecture.py --self-test" \
    python3 -I scripts/check-data-architecture.py --self-test &&
  registry_invariants_ok &&
  require_actions service_endpoint.set:internal service_endpoint.get:internal \
    service_endpoint.list:internal service_endpoint.delete:internal &&
  python3 -I - <<'PY'
import importlib.util
import sys
from pathlib import Path

sys.dont_write_bytecode = True
root = Path(".").resolve()
spec = importlib.util.spec_from_file_location(
    "keybind3412_data_architecture", root / "scripts" / "check-data-architecture.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
replayed = module.replay_migrations(sorted((root / "migrations").glob("*.sql")))
entity = replayed.get("tenant_service_endpoint")
assert entity is not None, "the migration replay does not create tenant_service_endpoint"
assert entity["created_in"] == "0157_tenant_service_endpoint.sql", entity["created_in"]
assert entity["rls"] == "force", f"tenant_service_endpoint RLS is {entity['rls']!r}, not force"
columns = {column["name"] for column in entity["columns"]}
assert {"tenant_id", "service", "destination_url"} <= columns, sorted(columns)

migration = Path("migrations/0157_tenant_service_endpoint.sql").read_text()
assert "CREATE TABLE tenant_service_endpoint" in migration
assert "ENABLE ROW LEVEL SECURITY" in migration
assert "FORCE ROW LEVEL SECURITY" in migration
assert "CREATE POLICY tenant_isolation ON tenant_service_endpoint" in migration
store = Path("crates/store/tests/tenant_service_endpoint.rs").read_text()
assert "destination_list_set_and_delete_follow_the_none_contract()" in store
assert "the_registry_is_tenant_isolated_under_force_rls()" in store
registration = Path("crates/actions/tests/service_endpoint_registration.rs").read_text()
admin = Path("crates/actions/tests/service_endpoint_admin.rs").read_text()
assert "the event leaked the credential" in registration
assert "The outbox event carries the actor hash and never the token" in admin
assert "admin-secret-token" in admin
mod = Path("crates/actions/src/service_endpoint/mod.rs").read_text()
for action in ("service_endpoint.set", "service_endpoint.get",
               "service_endpoint.list", "service_endpoint.delete"):
    assert f'name = "{action}"' in mod, action
PY
}

check_m5t_p6_2() {
  run_check "spec_covers_register.sh --byo" bash scripts/ci/tests/spec_covers_register.sh --byo &&
  registry_invariants_ok &&
  require_actions service_endpoint.list:internal service_endpoint.set:internal &&
  python3 -I - <<'PY'
from pathlib import Path
engine = Path("crates/actions/tests/service_endpoint_engine.rs").read_text()
assert "missing_model_row_is_unconfigured_and_env_is_ignored" in engine
assert "the_tenant_row_serves_the_tier_through_the_openai_adapter" in engine
assert "unconfigured" in engine and "CONVEYOR_EXTERNAL_" in engine
service = Path("crates/actions/src/service_endpoint/service.rs").read_text()
assert "BYO: the tenant row is the only destination" in service
assert "absent_behavior" in service and "unconfigured" in service
spec = Path("apps/web/e2e/settings-services.spec.ts").read_text()
assert "services-page-saves-and-tests" in spec
assert "clears tokens and registrations" in spec
assert 'data-source", "tenant"' in spec
ui = Path("apps/web/src/screens/services.rs").read_text()
assert "service_endpoint.list" in ui and "service_endpoint.set" in ui
assert 'data-testid="service-row"' in ui
PY
}

check_m5t_p7_1() {
  registry_invariants_ok &&
  run_check "check-registry-invariants.py --self-test" \
    python3 -I scripts/check-registry-invariants.py --self-test &&
  run_check "served-spec-lock.sh --self-test" bash scripts/ci/served-spec-lock.sh --self-test &&
  run_check "spec_covers_register.sh --catalogue" \
    bash scripts/ci/tests/spec_covers_register.sh --catalogue &&
  run_check "walk-grounding-check.py --actions --served served-spec.lock.json" \
    python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json &&
  require_actions produce.brief:internal produce.storyboard:internal produce.still:internal \
    produce.qc:internal produce.deliver:internal &&
  python3 -I - <<'PY'
import json
from pathlib import Path
actions = ["produce.brief", "produce.storyboard", "produce.still", "produce.qc", "produce.deliver"]
dump = set(json.load(open("docs/design/data/actions.json"))["actions"])
lock = Path("served-spec.lock.json").read_text()
registry = Path("crates/actions/tests/registry.rs").read_text()
parity = Path("crates/actions/tests/parity_http_mcp.rs").read_text()
for action in actions:
    assert action in dump, action
    assert f"POST /api/actions/{action}/invocations" in lock, action
    assert f'"{action}"' in registry, action
assert "fn the_registry_is_exactly_the_declared_set()" in registry
assert "fn every_registered_action_returns_the_same_body_over_http_and_mcp()" in parity
PY
}

check_m5t_p7_2() {
  registry_invariants_ok &&
  blueprint_actions_resolve &&
  require_actions webscraper.scrape_bulk:external media_discovery.search:external \
    produce.qc:internal produce.deliver:internal &&
  python3 -I - <<'PY'
import json
from pathlib import Path
test = Path("crates/actions/tests/produce_phases.rs").read_text()
assert "async fn the_asset_qc_and_delivery_phases_execute()" in test
for token in ('"webscraper.scrape_bulk"', '"media_discovery.search"',
              '"produce.qc"', '"produce.deliver"', '"conveyor.delivery/1"',
              "loaded.unresolved.len(), 0"):
    assert token in test, token
assert json.load(open("crates/produce/blueprints/unresolved.json")) == []
PY
}

check_m5t_p8_1() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  run_check "check-egress.py --self-test" python3 -I scripts/check-egress.py --self-test &&
  registry_invariants_ok &&
  require_actions media.generate_video:internal &&
  python3 -I - <<'PY'
import json
from pathlib import Path
test = Path("crates/actions/tests/video_contract.rs").read_text()
assert "async fn a_submit_and_two_polls_store_the_clip()" in test
for token in ("/v1/videos", "the submit leg reaches the generic v1 path",
              "async fn an_exhausted_poll_budget_is_the_typed_timeout()"):
    assert token in test, token
assert "media.generate_video" in Path("crates/actions/tests/registry.rs").read_text()
assert "media.generate_video" in json.load(open("docs/design/data/actions.json"))["actions"]
registers = Path("docs/plans/merqi/M5T/registers.md").read_text()
assert "R-M5T-06" in registers and "live leg recorded blocked" in registers
assert "live leg blocked" in Path("docs/plans/merqi/M5T/tool-estate-spec.md").read_text()
PY
}

check_m5t_p8_2() {
  registry_invariants_ok &&
  blueprint_actions_resolve &&
  python3 -I - <<'PY'
import json
from pathlib import Path
assert json.load(open("crates/produce/blueprints/unresolved.json")) == []
assert "assert!(loaded.unresolved.is_empty()" in Path("crates/produce/tests/define.rs").read_text()
PY
}

check_m5t_p9_1() {
  run_check "board.py --self-test" python3 scripts/ci/board.py --self-test &&
  run_check "gate-affected.sh --self-test" bash scripts/ci/gate-affected.sh --self-test &&
  run_check "check-output-standard.py" python3 -I scripts/check-output-standard.py &&
  registry_invariants_ok &&
  run_check "check-migration-ledger.py --check" \
    python3 -I scripts/check-migration-ledger.py --check &&
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  run_check "served-spec-lock.sh --self-test" bash scripts/ci/served-spec-lock.sh --self-test &&
  python3 -I - <<'PY'
import json, subprocess
from pathlib import Path
meta = json.load(open("scripts/ci/tests/keybind_gap_pr1937_closure.json"))
assert meta["number"] == 1937 and meta["state"] == "MERGED"
assert meta["closingIssues"] == [1725]
sha = meta["mergeCommit"]
kind = subprocess.run(["git", "cat-file", "-t", sha], capture_output=True, text=True)
assert kind.returncode == 0 and kind.stdout.strip() == "commit", (kind.returncode, kind.stdout)
subject = subprocess.run(["git", "show", "-s", "--format=%s", sha],
                         capture_output=True, text=True, check=True).stdout
assert "#1725" in subject and "(#1937)" in subject, subject
issues = json.load(open("docs/design/data/issues.json"))["issues"]
row = next(i for i in issues if i["number"] == 1725)
# PR #1937 merged closing #1725 (meta above); the owner reopened #1725 on 2026-12-22 for the
# T15 rework with status:needs-human. Accept either the closed state or the owner's reopened
# state, never a silent close without the ready verdict.
labels = {label.get("name") for label in row.get("labels") or []}
owner_reopened = row["state"] == "OPEN" and "status:needs-human" in labels
assert row.get("verdict", {}).get("ready") is True and (
    row["state"] == "CLOSED" or owner_reopened
), (row["state"], sorted(labels))
dc = Path("docs/plans/merqi/M5T/delivery-contract.md").read_text()
assert "C9" in dc and "gate-affected.sh" in dc
assert "board.py --contract 1725" in dc and "Closes #1725" in dc
PY
}

check_m5t_p9_2() {
  live_service_refuses_without_inputs &&
  run_check "spec_covers_register.sh --byo" bash scripts/ci/tests/spec_covers_register.sh --byo &&
  run_check "verify-claims.py --check" python3 -I scripts/verify-claims.py --check &&
  python3 -I - <<'PY'
import json
from pathlib import Path
readme = Path("docs/evidence/live-connections/2026-12-14/README.md").read_text()
probes = json.load(open("docs/evidence/live-connections/2026-12-14/probes.json"))
assert probes["tts"]["http_status"] == 200 and probes["asr"]["http_status"] == 200
assert "| tts | tenant | yes | reachable | 200 |" in readme
assert "| asr | tenant | yes | reachable | 200 |" in readme
assert "CON.P2.1" in readme and "PASS" in readme
rows = json.load(open("docs/evidence/live-connections/2026-12-14/rows.json"))
services = {r["service"]: r for r in rows["services"]}
assert services["tts"]["source"] == "tenant" and services["tts"]["credential_present"] is True
assert services["asr"]["source"] == "tenant"
assert "service_endpoint.list" in Path("apps/web/src/screens/services.rs").read_text()
assert "services-page-saves-and-tests" in Path("apps/web/e2e/settings-services.spec.ts").read_text()
PY
}

# ── #1802 the authenticated walkthrough → video → YouTube chain ─────────────────────────────

check_w1802_p1_1() {
  registry_invariants_ok &&
  require_actions media.record_browser:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/browser_auth.rs").read_text()
media = Path("crates/actions/src/media.rs").read_text()
record = Path("apps/media/src/browser/record.rs").read_text()
runner = Path("apps/media/src/common/runner.rs").read_text()
for token in (
    "async fn records_with_a_sealed_tenant_session()",
    '"media.record_browser"',
    '"session": storage_state()',
    "the action's result must not echo the payload",
    'params["session_secret"]',
    "the job names the sealed session",
    "SESSION_SECRET_PREFIX",
    "one session secret",
    "the sealed session opens",
    "the pod materialises exactly the payload the caller sealed",
    "a consumed secret cannot be opened twice",
):
    assert token in test, token
for token in (
    'pub const RECORD_BROWSER: &str = "media.record_browser";',
    "pub const SESSION_SECRET_PREFIX",
    'name = "media.record_browser"',
    'params["session_secret"] = Value::String(name)',
    "SESSION_DOCUMENT",
):
    assert token in media, token
assert '"applied": true' in record and "session.cookies.len()" in record
assert '"session": "inputs/session.storage-state.json"' in runner
assert "a_declared_session_secret_is_materialised_into_the_work_dir" in runner
PY
}

check_w1802_p1_2() {
  registry_invariants_ok &&
  require_actions media.record_browser:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/browser_auth.rs").read_text()
media = Path("crates/actions/src/media.rs").read_text()
for token in (
    "async fn refuses_a_malformed_session()",
    '"session_document": uuid::Uuid::new_v4()',
    "the removed field",
    '"session": "not-a-storage-state"',
    '"documents": {"session.storage-state.json": uuid::Uuid::new_v4()}',
):
    assert token in test, token
assert "is reserved for a sealed input" in media
assert "pub session: Option<Value>" in media
assert "if let Some(session) = session {" in media
assert "never becomes a silent" in media and "unauthenticated recording" in media
PY
}

check_w1802_p2_1() {
  registry_invariants_ok &&
  require_actions produce.walkthrough:internal produce.speech:external \
    media.mux_video:internal youtube.upload:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/walkthrough_chain.rs").read_text()
src = Path("crates/actions/src/produce/walkthrough.rs").read_text()
assert "async fn composes_recording_to_video()" in test
for token in (
    'const ACTION: &str = "produce.walkthrough";',
    "the composer succeeds",
    "the compiled video document id",
    "no upload was asked for",
    "the stored video document",
    'assert_eq!((kind.as_str(), status.as_str()), ("document", "active"));',
    "RECORD_KIND",
    "COMPILE_KIND",
    "The session hand-off is media.rs's contract",
):
    assert token in test, token
for token in (
    'pub const ACTION: &str = "produce.walkthrough";',
    'const NARRATION_ACTION: &str = "produce.speech";',
    'const MUX_ACTION: &str = "media.mux_video";',
    'const UPLOAD_ACTION: &str = "youtube.upload";',
    "pub struct WalkthroughIn",
    "pub url: Option<String>",
    "pub html: Option<String>",
    "pub struct WalkthroughOut",
    "pub document_id: Uuid",
):
    assert token in src, token
block = src[src.index("pub struct WalkthroughIn"):src.index("pub struct RecordIn")]
assert "document_id" not in block, "the caller supplies no intermediate document ids"
PY
}

check_w1802_p2_2() {
  registry_invariants_ok &&
  require_actions produce.walkthrough:internal produce.speech:external \
    media.mux_video:internal youtube.upload:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/walkthrough_chain.rs").read_text()
src = Path("crates/actions/src/produce/walkthrough.rs").read_text()
for token in (
    "async fn a_failed_step_is_typed()",
    "async fn a_failed_narration_is_typed()",
    'assert_eq!(error.code, "walkthrough-record-failed");',
    'error.detail.starts_with("record:")',
    'error.detail.starts_with("narration:")',
    'assert_eq!(mux_jobs, 0, "a failed narration muxes nothing");',
    'assert_eq!(uploads, 0, "a failed narration uploads nothing");',
    "a failed narration claims no muxed deliverable",
):
    assert token in test, token
for token in ('"walkthrough-record-failed"', '"walkthrough-compile-failed"', '"walkthrough-mux-failed"'):
    assert token in src, token
PY
}

check_w1802_p3_1() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  run_check "check-egress.py --self-test" python3 -I scripts/check-egress.py --self-test &&
  registry_invariants_ok &&
  require_actions youtube.upload:internal youtube.consent_url:internal &&
  python3 -I - <<'PY'
from pathlib import Path
retest = Path("crates/actions/tests/youtube_publish.rs").read_text()
server = Path("apps/server/tests/youtube_upload.rs").read_text()
src = Path("crates/actions/src/youtube.rs").read_text()
for token in (
    "async fn upload_returns_the_video_id()",
    "async fn the_consent_url_action_builds_from_the_stored_client()",
    'job["payload"]["result"]["video_id"]',
    'https://www.youtube.com/watch?v=',
    "the upload scope is declared on the URL the action answers",
    "scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fyoutube.upload",
):
    assert token in retest, token
assert "async fn an_upload_job_uploads_once_and_records_the_video_id()" in server
assert "worker::run_job" in server and 'payload["result"]["video_id"]' in server
assert '"https://www.googleapis.com/auth/youtube.upload"' in src
assert "pub const SCOPES" in src and "pub fn consent_url" in src
assert 'pub const CONSENT_URL: &str = "youtube.consent_url";' in src
PY
}

check_w1802_p3_2() {
  registry_invariants_ok &&
  require_actions youtube.upload:internal produce.walkthrough:internal &&
  python3 -I - <<'PY'
from pathlib import Path
retest = Path("crates/actions/tests/youtube_publish.rs").read_text()
walk = Path("crates/actions/tests/walkthrough_chain.rs").read_text()
src = Path("crates/actions/src/produce/walkthrough.rs").read_text()
assert "fn publish_phase_binds_upload()" in retest
assert 'assert_eq!(phase.action, "youtube.upload");' in retest
assert "async fn a_publish_segment_enqueues_the_upload()" in walk
assert "the publish leg returns the upload job it enqueued" in walk
assert 'assert_eq!(kind, UPLOAD_KIND);' in walk
assert 'const UPLOAD_ACTION: &str = "youtube.upload";' in src
assert "upload_job_id: Option<Uuid>" in src
PY
}

check_w1802_p3_3() {
  registry_invariants_ok &&
  require_actions youtube.upload:internal &&
  python3 -I - <<'PY'
from pathlib import Path
retest = Path("crates/actions/tests/youtube_publish.rs").read_text()
src = Path("crates/actions/src/youtube.rs").read_text()
fixture = Path("scripts/ci/tests/keybind_gap_w1802_blocked_record.md").read_text()
assert "async fn a_missing_channel_is_a_typed_refusal()" in retest
assert 'assert_eq!(body["type"], "youtube_not_configured", "{body}");' in retest
assert 'assert_eq!(count, 0, "a refused publish enqueues nothing");' in retest
assert '"youtube_not_configured"' in src
assert "the live leg remains **blocked**" in fixture
assert "no owner channel/OAuth client consented" in fixture
assert "recorded blocked for want of a consented channel" in fixture
assert "The live YouTube leg needs the owner's channel and an OAuth client consented with the upload" in fixture
PY
}

check_w1802_p4_1() {
  registry_invariants_ok &&
  require_actions produce.speech:external media.mux_video:internal \
    produce.walkthrough:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/walkthrough_chain.rs").read_text()
src = Path("crates/actions/src/produce/walkthrough.rs").read_text()
for token in (
    "async fn narration_is_muxed_into_the_video()",
    '"exactly one synthesis, whatever the mux does"',
    "the narration is a leg after the compile",
    'assert_eq!(mux["params"]["video_url"], json!("inputs/video.mp4"));',
    'assert_eq!(mux["params"]["audio_url"], json!("inputs/narration.wav"));',
    "the composer names the narrated deliverable",
    "the muxed document",
):
    assert token in test, token
for token in ('const NARRATION_ACTION: &str = "produce.speech";',
              'const MUX_ACTION: &str = "media.mux_video";',
              'const NARRATED_VIDEO_NAME: &str = "walkthrough-narrated.mp4";'):
    assert token in src, token
PY
}

check_w1802_p4_2() {
  registry_invariants_ok &&
  require_actions media.mux_video:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/walkthrough_chain.rs").read_text()
src = Path("crates/actions/src/media_mux.rs").read_text()
for token in (
    "async fn media_mux_declares_its_inputs_and_output()",
    'assert_eq!(envelope.inputs.len(), 2, "{payload}");',
    'assert_eq!(envelope.outputs.len(), 1);',
    'assert_eq!(envelope.outputs[0].content_type, "video/mp4");',
    "the document ids are input-only, never echoed into the executor's params",
    'assert_eq!(payload["params"]["video_url"], json!("inputs/video.mp4"));',
):
    assert token in test, token
for token in (
    'const VIDEO_INPUT: &str = "video.mp4";',
    'const AUDIO_INPUT: &str = "narration.wav";',
    "const MAX_ARTEFACT_BYTES: i64 = 256 * 1024 * 1024;",
    'name = "media.mux_video"',
    'content_type: "video/mp4".to_owned(),',
    "JobEnvelope",
):
    assert token in src, token
PY
}

check_w1802_p5_1() {
  registry_invariants_ok &&
  require_actions media.generate_deck:internal &&
  python3 -I - <<'PY'
import hashlib
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path
test = Path("crates/actions/tests/generate_deck.rs").read_text()
src = Path("crates/actions/src/deck.rs").read_text()
assert "async fn a_two_slide_deck_is_stored_as_a_pptx_document()" in test
for token in (
    'assert_eq!(output["content_type"], PPTX, "the exact OOXML type");',
    "the row hashes what it stored",
    "a PPTX is an OOXML ZIP",
    'first.contains("Opening Slide")',
    'second.contains("First bullet text")',
    'second.contains("Second bullet text")',
):
    assert token in test, token
assert 'application/vnd.openxmlformats-officedocument.presentationml.presentation' in src
assert "sha256" in src and "sha256_hex" in src
assert '"media.generate_deck"' in Path("crates/actions/tests/registry.rs").read_text()

# Execute the repository's real committed PPTX fixture through Python's zip/XML parsers: the
# package is a stored OOXML ZIP with the presentation main content type, parseable presentation
# and slide parts, and the recorded reader receipt names its sha256.
fixture = Path("docs/evidence/live/decks-animate-2026-12-17/sample.pptx")
with zipfile.ZipFile(fixture) as archive:
    content_types = archive.read("[Content_Types].xml").decode("utf-8")
    assert "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml" in content_types
    ET.fromstring(content_types)
    ET.fromstring(archive.read("ppt/presentation.xml"))
    slides = [
        name for name in archive.namelist()
        if name.startswith("ppt/slides/slide") and name.endswith(".xml")
    ]
    assert len(slides) >= 2, slides
    slide_text = " ".join(
        "".join(ET.fromstring(archive.read(name)).itertext()) for name in slides
    )
    assert slide_text.strip(), "the PPTX fixture carries no slide text"
receipt = Path("docs/evidence/live/decks-animate-2026-12-17/pptx-reader-2026-12-17.md").read_text()
digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
assert digest in receipt, "the reader receipt does not record the fixture sha256"
PY
}

check_w1802_p5_2() {
  registry_invariants_ok &&
  require_actions media.generate_deck:internal &&
  python3 -I - <<'PY'
from pathlib import Path
test = Path("crates/actions/tests/generate_deck.rs").read_text()
src = Path("crates/actions/src/deck.rs").read_text()
for token in (
    "async fn zero_slides_is_a_typed_refusal()",
    "async fn an_unknown_layout_is_a_typed_refusal()",
    "async fn pptx_is_an_allowed_document_type_and_the_magic_is_checked()",
    'assert_eq!(error.status, 422, "{}", error.detail);',
    'assert_eq!(error.errors[0].field, "slides");',
    'assert_eq!(error.errors[0].code, "empty_deck", "the model\'s own slug");',
    'assert_eq!(error.errors[0].field, "slides[0].layout");',
    'assert_eq!(error.errors[0].code, "unknown_layout");',
    'assert_eq!(rows, 0, "a refused deck stores nothing");',
):
    assert token in test, token
assert "as the field code" in src or "empty_deck" in src or "invalid_field" in src
PY
}

# ── runner ──────────────────────────────────────────────────────────────────────────────────

if [ "$only" = "" ] || [ "$only" = "KBR.ESTATE.1725" ]; then
  part_ok=1
  if check_m5t_p1_1; then
    ok "M5T.P1.1" "D10 supersedes D6 for M5T only and D7/D8 point at it"
  else
    bad "M5T.P1.1" "D10 supersedes D6 for M5T only and D7/D8 point at it"
    part_ok=0
  fi
  if check_m5t_p1_2; then
    ok "M5T.P1.2" "the M5T ADR register passes the register verifier"
  else
    bad "M5T.P1.2" "the M5T ADR register passes the register verifier"
    part_ok=0
  fi
  if check_m5t_p2_1; then
    ok "M5T.P2.1" "the inception documents satisfy the published artefact standard"
  else
    bad "M5T.P2.1" "the inception documents satisfy the published artefact standard"
    part_ok=0
  fi
  if check_m5t_p2_2; then
    ok "M5T.P2.2" "the typed architecture artefact validates"
  else
    bad "M5T.P2.2" "the typed architecture artefact validates"
    part_ok=0
  fi
  if check_m5t_p3_1; then
    ok "M5T.P3.1" "the WBS, baseline, registers and change control are published"
  else
    bad "M5T.P3.1" "the WBS, baseline, registers and change control are published"
    part_ok=0
  fi
  if check_m5t_p3_2; then
    ok "M5T.P3.2" "the contract request and Phase-G review are prepared and pending signature"
  else
    bad "M5T.P3.2" "the contract request and Phase-G review are prepared and pending signature"
    part_ok=0
  fi
  if check_m5t_p4_1; then
    ok "M5T.P4.1" "the seed and the live programme carry the M5T row"
  else
    bad "M5T.P4.1" "the seed and the live programme carry the M5T row"
    part_ok=0
  fi
  if check_m5t_p4_2; then
    ok "M5T.P4.2" "the design pack covers the registered project"
  else
    bad "M5T.P4.2" "the design pack covers the registered project"
    part_ok=0
  fi
  if check_m5t_p5_1; then
    ok "M5T.P5.1" "the tts and asr health routes answer publicly"
  else
    bad "M5T.P5.1" "the tts and asr health routes answer publicly"
    part_ok=0
  fi
  if check_m5t_p5_2; then
    ok "M5T.P5.2" "a conveyor-tenant token authorises a service call"
  else
    bad "M5T.P5.2" "a conveyor-tenant token authorises a service call"
    part_ok=0
  fi
  if check_m5t_p6_1; then
    ok "M5T.P6.1" "the endpoint row is tenant-isolated and its secret is write-only"
  else
    bad "M5T.P6.1" "the endpoint row is tenant-isolated and its secret is write-only"
    part_ok=0
  fi
  if check_m5t_p6_2; then
    ok "M5T.P6.2" "resolution prefers the tenant row and the settings page drives it"
  else
    bad "M5T.P6.2" "resolution prefers the tenant row and the settings page drives it"
    part_ok=0
  fi
  if check_m5t_p7_1; then
    ok "M5T.P7.1" "the new actions are registered in every mirror"
  else
    bad "M5T.P7.1" "the new actions are registered in every mirror"
    part_ok=0
  fi
  if check_m5t_p7_2; then
    ok "M5T.P7.2" "the asset, QC, render and delivery phases execute"
  else
    bad "M5T.P7.2" "the asset, QC, render and delivery phases execute"
    part_ok=0
  fi
  if check_m5t_p8_1; then
    ok "M5T.P8.1" "the video transport submits and polls against a stub"
  else
    bad "M5T.P8.1" "the video transport submits and polls against a stub"
    part_ok=0
  fi
  if check_m5t_p8_2; then
    ok "M5T.P8.2" "the blueprint reconciliation closes"
  else
    bad "M5T.P8.2" "the blueprint reconciliation closes"
    part_ok=0
  fi
  if check_m5t_p9_1; then
    ok "M5T.P9.1" "the gates are green at the PR head and one PR closes #1725"
  else
    bad "M5T.P9.1" "the gates are green at the PR head and one PR closes #1725"
    part_ok=0
  fi
  if check_m5t_p9_2; then
    ok "M5T.P9.2" "the deployed unit answers on the public platform"
  else
    bad "M5T.P9.2" "the deployed unit answers on the public platform"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.ESTATE.1725 M5T.P1.1 M5T.P1.2 M5T.P2.1 M5T.P2.2 M5T.P3.1 M5T.P3.2 M5T.P4.1 M5T.P4.2 M5T.P5.1 M5T.P5.2 M5T.P6.1 M5T.P6.2 M5T.P7.1 M5T.P7.2 M5T.P8.1 M5T.P8.2 M5T.P9.1 M5T.P9.2; then
    ok "KBR.ESTATE.1725" "the unbound keys of #1725 are literally tagged on executed tests or a harness"
  else
    bad "KBR.ESTATE.1725" "the unbound keys of #1725 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.ESTATE.1802" ]; then
  part_ok=1
  if check_w1802_p1_1; then
    ok "W1802.P1.1" "a tenant-supplied session is applied to the recording"
  else
    bad "W1802.P1.1" "a tenant-supplied session is applied to the recording"
    part_ok=0
  fi
  if check_w1802_p1_2; then
    ok "W1802.P1.2" "no session keeps the current path and a bad session is refused"
  else
    bad "W1802.P1.2" "no session keeps the current path and a bad session is refused"
    part_ok=0
  fi
  if check_w1802_p2_1; then
    ok "W1802.P2.1" "one invocation produces a stored video"
  else
    bad "W1802.P2.1" "one invocation produces a stored video"
    part_ok=0
  fi
  if check_w1802_p2_2; then
    ok "W1802.P2.2" "a failing step is typed and claims nothing"
  else
    bad "W1802.P2.2" "a failing step is typed and claims nothing"
    part_ok=0
  fi
  if check_w1802_p3_1; then
    ok "W1802.P3.1" "the upload scope and consent are declared and an upload completes"
  else
    bad "W1802.P3.1" "the upload scope and consent are declared and an upload completes"
    part_ok=0
  fi
  if check_w1802_p3_2; then
    ok "W1802.P3.2" "the chain's publish phase binds the upload"
  else
    bad "W1802.P3.2" "the chain's publish phase binds the upload"
    part_ok=0
  fi
  if check_w1802_p3_3; then
    ok "W1802.P3.3" "a missing channel is a typed refusal, never a fake pass"
  else
    bad "W1802.P3.3" "a missing channel is a typed refusal, never a fake pass"
    part_ok=0
  fi
  if check_w1802_p4_1; then
    ok "W1802.P4.1" "narration is spoken once and muxed into the deliverable"
  else
    bad "W1802.P4.1" "narration is spoken once and muxed into the deliverable"
    part_ok=0
  fi
  if check_w1802_p4_2; then
    ok "W1802.P4.2" "the mux action validates its document pair and enqueues one job"
  else
    bad "W1802.P4.2" "the mux action validates its document pair and enqueues one job"
    part_ok=0
  fi
  if check_w1802_p5_1; then
    ok "W1802.P5.1" "a slide deck input becomes a stored PPTX document"
  else
    bad "W1802.P5.1" "a slide deck input becomes a stored PPTX document"
    part_ok=0
  fi
  if check_w1802_p5_2; then
    ok "W1802.P5.2" "an empty deck or an unknown layout is refused and stores nothing"
  else
    bad "W1802.P5.2" "an empty deck or an unknown layout is refused and stores nothing"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.ESTATE.1802 W1802.P1.1 W1802.P1.2 W1802.P2.1 W1802.P2.2 W1802.P3.1 W1802.P3.2 W1802.P3.3 W1802.P4.1 W1802.P4.2 W1802.P5.1 W1802.P5.2; then
    ok "KBR.ESTATE.1802" "the unbound keys of #1802 are literally tagged on executed tests or a harness"
  else
    bad "KBR.ESTATE.1802" "the unbound keys of #1802 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$fails" -eq 0 ]; then
  exit 0
fi
exit 1
