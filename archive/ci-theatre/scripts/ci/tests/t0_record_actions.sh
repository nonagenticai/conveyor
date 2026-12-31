#!/usr/bin/env bash
# #3143 P2 — the two §10.4 programme-record actions: `approvals.escalate` and `pm.baseline`.
#
# @verify=RECP2.1 — `approvals.escalate` is an internal ActionSpec (`approvals:write`) that opens
#   a linked pending escalation approval naming the source approval and reason, leaves the source
#   pending, records no decision, and refuses an unknown (404) or terminal (409) approval; the
#   registry mirror, parity sample, write-binding and Rust test name it.
# @verify=RECP2.2 — `pm.baseline` is an internal ActionSpec (`projects:write`) on the shared
#   charter-gated `plan_project` path: it requires an active PM job binding, refuses an
#   unauthorised caller (403) and an unapproved charter (409), and refuses a replacement without
#   an approved change request (409); the registry mirror, parity sample, write-binding and Rust
#   test name it.
# @verify=RECP2.3 — the registry mirrors (`registry.rs`, `crates/api/src/lib.rs`,
#   `parity_http_mcp.rs`, `docs/design/data/actions.json`), `served-spec.lock.json`, the design
#   pack index (when materialised), the v2 coverage and walk records, and the claims ledger agree
#   on both actions; the offline registry, coverage, walk and claims checks exit 0.
#
# Offline: reads the committed sources, mirrors and records only; no network, database, cargo
# compile or design-pack build. The design-pack manifest check is skipped on a clean checkout
# where the untracked snapshot data is absent.
#
# Usage: bash scripts/ci/tests/t0_record_actions.sh [RECP2.1|RECP2.2|RECP2.3]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run_scenario() { # id description
  local id="$1" desc="$2" out
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  if out="$(python3 -I - "$ROOT" "$id" <<'PY' 2>&1
import hashlib
import importlib.util
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
sid = sys.argv[2]
SPEC_KEY = "approvals.escalate"
PM_KEY = "pm.baseline"


def read(rel):
    path = root / rel
    assert path.is_file(), f"{rel} is missing"
    return path.read_text(encoding="utf-8")


def action_block(rel, name):
    """Return (attrs dict, fn name, body text) for `#[crate::action(name = ...)]`."""
    source = read(rel)
    pattern = re.compile(
        r'#\[crate::action\(\s*name\s*=\s*"([^"]+)"(.*?)\)\]\s*(?:pub\s+)?async fn\s+(\w+)',
        re.S,
    )
    for match in pattern.finditer(source):
        if match.group(1) != name:
            continue
        raw = f'name = "{match.group(1)}"' + match.group(2)
        attrs = {}
        for item in re.finditer(r'(\w+)\s*=\s*(\[[^\]]*\]|"[^"]*"|[^,\s)]+)', raw):
            value = item.group(2).strip()
            if value.startswith('"') and value.endswith('"'):
                value = value[1:-1]
            elif value.startswith('['):
                value = [part.strip().strip('"') for part in value[1:-1].split(",") if part.strip()]
            attrs[item.group(1)] = value
        start = match.end()
        end = source.find("\n}\n", start)
        body = source[start:end if end != -1 else len(source)]
        return attrs, match.group(3), body
    return None


def require_attrs(block, name, kind, scopes):
    assert block is not None, f"{name}: no #[crate::action] declaration"
    attrs, fn_name, body = block
    expected = {
        "name": name,
        "version": "1",
        "kind": kind,
        "scopes": scopes,
        "idempotent": "false",
        "timeout_ms": "30000",
        "effect": "write",
        "confirm": "none",
        "tenancy": "tenant",
    }
    for key, want in expected.items():
        assert attrs.get(key) == want, f"{name}: action attribute {key} is {attrs.get(key)!r}, expected {want!r}"
    assert attrs.get("metadata_complete") in (None, "true"), f"{name}: metadata_complete is {attrs.get('metadata_complete')!r}"
    return fn_name, body


def struct_body(rel, name):
    source = read(rel)
    marker = f"pub struct {name}"
    start = source.find(marker)
    assert start != -1, f"{rel}: pub struct {name} is missing"
    end = source.find("\n}\n", start)
    return source[start:end if end != -1 else len(source)]


def test_body(source, fn_name):
    start = source.find(f"async fn {fn_name}")
    assert start != -1, f"record_actions.rs: async fn {fn_name} is missing"
    end = source.find("\n}\n", start)
    assert end != -1, f"record_actions.rs: {fn_name} has no closing brace"
    return source[start:end]


def require_test(fn_name, action, literals, marker):
    source = read("crates/actions/tests/record_actions.rs")
    assert "#[ignore" not in source, "record_actions.rs contains #[ignore]"
    body = test_body(source, fn_name)
    head = source[max(0, source.find(f"async fn {fn_name}") - 500):source.find(f"async fn {fn_name}")]
    assert "#[tokio::test" in head, f"{fn_name}: no #[tokio::test] attribute"
    assert f"@verify={marker}" in head, f"{fn_name}: no @verify={marker} marker"
    for literal in (action, *literals):
        assert literal in body, f"{fn_name}: test does not assert {literal!r}"


def claims_rows():
    doc = json.loads(read("docs/evidence/claims.json"))
    return {str(r.get("id")): r for r in doc.get("rows", []) if isinstance(r, dict)}


def write_binding(name, expected_fn):
    verify_claims = importlib.util.spec_from_file_location(
        "verify_claims_3143_actions", root / "scripts" / "verify-claims.py"
    )
    module = importlib.util.module_from_spec(verify_claims)
    verify_claims.loader.exec_module(module)
    bindings = json.loads(read("scripts/claims/write-bindings.json")).get("bindings", {})
    binding = bindings.get(name)
    assert isinstance(binding, dict), f"write-bindings.json has no binding for {name}"
    assert binding.get("class") == "write", f"{name}: write-binding class is {binding.get('class')!r}"
    target = str(binding.get("target") or "")
    assert target == f"crates/actions/tests/record_actions.rs::{expected_fn}", f"{name}: write-binding target is {target!r}"
    resolves, detail = module.resolve_target(root, target, name)
    assert resolves, f"{name}: write-binding target does not resolve: {detail}"


def registry_mirrors():
    actions = json.loads(read("docs/design/data/actions.json"))["actions"]
    registry = read("crates/actions/tests/registry.rs")
    match = re.search(r"const\s+EXPECTED\s*:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\]\s*;", registry, re.S)
    assert match, "registry.rs: cannot parse EXPECTED"
    expected = re.findall(r'"([^"]+)"', match.group(2))
    assert int(match.group(1)) == len(expected) == len(actions), (
        f"registry lengths disagree: EXPECTED literal {match.group(1)}, entries {len(expected)}, actions.json {len(actions)}"
    )
    assert expected == actions, "registry.rs EXPECTED order differs from docs/design/data/actions.json"
    api = read("crates/api/src/lib.rs")
    assert re.search(rf"assert_eq!\(\s*registry\.len\(\)\s*,\s*{len(actions)}\b", api), (
        f"crates/api/src/lib.rs does not pin registry.len() == {len(actions)}"
    )
    for name in (SPEC_KEY, PM_KEY):
        assert name in expected, f"{name}: missing from registry.rs EXPECTED"
        assert name in actions, f"{name}: missing from docs/design/data/actions.json"
    return actions


def spec_mentions():
    spec = read("docs/SPEC_V2.md")
    approval_line = next((line for line in spec.splitlines() if "approvals.request" in line and "escalate" in line), "")
    assert approval_line, "docs/SPEC_V2.md §10.4 no longer names approvals.request|decide|escalate"
    pm_line = next((line for line in spec.splitlines() if "pm.baseline" in line and "pm.plan" in line), "")
    assert pm_line, "docs/SPEC_V2.md §10.4 no longer names pm.baseline beside pm.plan"


def check_p2_1():
    spec_mentions()
    block = action_block("crates/actions/src/control/approvals.rs", SPEC_KEY)
    fn_name, body = require_attrs(block, SPEC_KEY, "internal", ["approvals:write"])
    assert fn_name == "approvals_escalate", f"{SPEC_KEY}: handler is {fn_name}"
    assert "ApprovalEscalateIn" in body, f"{SPEC_KEY}: handler does not take ApprovalEscalateIn"
    for needle in (
        "store::approval::get_approval_tx",
        "ApprovalStatus::Pending",
        '"approval_not_found"',
        '"approval_not_pending"',
        '"source_approval_id"',
        '"source_gate"',
        '"reason"',
        "insert_approval_tx",
        'kind: "escalation"',
        'gate: format!("escalation:{}", source.approval.id)',
        "correlation_id: Some(source.approval.id)",
        "required_decisions: 1",
        "project_id: source.approval.project_id",
    ):
        assert needle in body, f"{SPEC_KEY}: handler lacks {needle}"
    for banned in ("record_decision_tx", "UPDATE approval", "source.approval.status ="):
        assert banned not in body, f"{SPEC_KEY}: handler must not decide or mutate the source ({banned})"
    view = struct_body("crates/actions/src/control/views.rs", "ApprovalEscalateIn")
    assert "pub approval_id: Uuid" in view and "pub reason: String" in view, "ApprovalEscalateIn fields drifted"

    actions = registry_mirrors()
    assert SPEC_KEY in actions
    parity = read("crates/actions/tests/parity_http_mcp.rs")
    assert 'plain("approvals.escalate"' in parity, "parity_http_mcp.rs has no approvals.escalate sample"
    assert '"approval_id": ctx.pop("approvals.escalate")' in parity, "parity sample does not bind the prepared approval id"
    assert '"reason": "parity escalation"' in parity, "parity sample does not send a reason"
    assert '"approvals.escalate" => {' in parity, "parity_http_mcp.rs has no approvals.escalate prepare arm"
    assert 'ctx.push("approvals.escalate"' in parity, "approvals.escalate prepare arm does not prepare its pending approval"
    require_test(
        "an_escalation_opens_a_linked_approval_and_leaves_the_source_pending",
        SPEC_KEY,
        [
            '"approval_not_found"',
            '"approval_not_pending"',
            '"source_approval_id"',
            '"source_gate"',
            '"reason"',
            '"pending"',
            '"escalation"',
            "approval_decision",
            "200",
            "404",
            "409",
            "422",
        ],
        "RECP2.1",
    )
    write_binding(SPEC_KEY, "an_escalation_opens_a_linked_approval_and_leaves_the_source_pending")
    row = claims_rows().get(f"action:{SPEC_KEY}")
    assert row is not None, f"claims ledger has no action:{SPEC_KEY} row"
    assert row.get("verdict") == "UNPROVEN" and row.get("remediation_issue") == "#2997", (
        f"action:{SPEC_KEY} ledger row is {row.get('verdict')!r} / {row.get('remediation_issue')!r}"
    )
    assert "record_actions.rs" in str(row.get("reason") or ""), f"action:{SPEC_KEY} reason does not name the branch test"
    # Negative arm: the declaration parser refuses an action name that is not registered.
    assert action_block("crates/actions/src/control/approvals.rs", "approvals.absent") is None
    print("RECP2.1: approvals.escalate is a registered internal ActionSpec with a parity sample and test")


def check_p2_2():
    spec_mentions()
    block = action_block("crates/actions/src/pm/mod.rs", PM_KEY)
    fn_name, body = require_attrs(block, PM_KEY, "internal", ["projects:write"])
    assert fn_name == "pm_baseline", f"{PM_KEY}: handler is {fn_name}"
    assert "input: PmPlanIn" in body, f"{PM_KEY}: handler does not take PmPlanIn"
    assert "Result<HandlerOutput<PmPlanOut>, ActionError>" in body, f"{PM_KEY}: handler output type drifted"
    for needle in (
        "assert_pm(&mut *tx, ctx.tenant, input.job_binding_id)",
        "plan_project(",
        "input.project_id",
        "input.wbs",
        "input.baseline_kind",
        "input.change_id",
    ):
        assert needle in body, f"{PM_KEY}: handler lacks {needle}"
    # The three routes share one charter-gated implementation; no second baseline writer.
    for sibling, sibling_fn in (("pm.plan", "pm_plan"), ("projects.baseline", "projects_baseline")):
        sibling_block = action_block("crates/actions/src/pm/mod.rs", sibling)
        assert sibling_block is not None and sibling_block[1] == sibling_fn, f"{sibling}: route declaration drifted"
        assert "plan_project(" in sibling_block[2], f"{sibling}: no longer shares plan_project"
    assert read("crates/actions/src/pm/mod.rs").count("async fn plan_project(") == 1, "second plan_project writer found"
    assert "charter_not_approved" in read("crates/actions/src/pm/mod.rs"), "charter gate refusal missing"
    assert "change_request_required" in read("crates/actions/src/spine/mod.rs"), "baseline change guard refusal missing"

    actions = registry_mirrors()
    assert PM_KEY in actions
    parity = read("crates/actions/tests/parity_http_mcp.rs")
    assert '"pm.get" | "pm.plan" | "pm.baseline" | "pm.route_gate" =>' in parity, (
        "parity_http_mcp.rs does not prepare a chartered project for pm.baseline"
    )
    assert 'plain("pm.baseline"' in parity, "parity_http_mcp.rs has no pm.baseline sample"
    assert '"project_id": ctx.pop("pm.baseline")' in parity, "parity sample does not bind the prepared project id"
    require_test(
        "pm_baseline_shares_the_charter_gated_path_and_refuses_without_change",
        PM_KEY,
        [
            '"not_pm_job"',
            '"charter_not_approved"',
            '"change_request_required"',
            '"baseline"',
            '"scope"',
            "403",
            "409",
            "201",
            "project_baseline",
            "wbs_node",
        ],
        "RECP2.2",
    )
    write_binding(PM_KEY, "pm_baseline_shares_the_charter_gated_path_and_refuses_without_change")
    row = claims_rows().get(f"action:{PM_KEY}")
    assert row is not None, f"claims ledger has no action:{PM_KEY} row"
    assert row.get("verdict") == "UNPROVEN" and row.get("remediation_issue") == "#2997", (
        f"action:{PM_KEY} ledger row is {row.get('verdict')!r} / {row.get('remediation_issue')!r}"
    )
    assert "record_actions.rs" in str(row.get("reason") or ""), f"action:{PM_KEY} reason does not name the branch test"
    assert action_block("crates/actions/src/pm/mod.rs", "pm.absent") is None
    print("RECP2.2: pm.baseline shares the charter-gated baseline path and is registered with a parity sample and test")


def run_check(argv, label):
    import subprocess
    proc = subprocess.run(argv, cwd=root, capture_output=True, text=True)
    assert proc.returncode == 0, f"{label} exited {proc.returncode}: {(proc.stderr or proc.stdout)[-500:]}"


def check_p2_3():
    registry_mirrors()
    run_check([sys.executable, str(root / "scripts" / "check-registry-invariants.py"), "--root", str(root), "--check"],
              "check-registry-invariants.py --check")
    run_check([sys.executable, str(root / "scripts" / "check-registry-invariants.py"), "--self-test"],
              "check-registry-invariants.py --self-test")
    run_check([sys.executable, str(root / "scripts" / "build-v2-coverage.py"), "--check"],
              "build-v2-coverage.py --check")
    run_check([sys.executable, "-I", str(root / "scripts" / "ci" / "walk-grounding-check.py"),
               "--actions", "--served", "served-spec.lock.json"], "walk grounding (actions)")
    run_check([sys.executable, "-I", str(root / "scripts" / "ci" / "walk-grounding-check.py"),
               "--routes", "--record", "docs/evidence/walk-census.json"], "walk grounding (routes)")
    run_check([sys.executable, "-I", str(root / "scripts" / "verify-claims.py"), "--check"],
              "verify-claims.py --check")

    # Served-spec lock: both action invocation operations exist with a 64-hex hash.
    lock = json.loads(read("served-spec.lock.json"))
    operations = lock.get("operations")
    assert isinstance(operations, dict) and operations, "served-spec.lock.json has no operations"
    assert "GET /api/actions" in operations, "served-spec.lock.json lacks GET /api/actions"
    for name in (SPEC_KEY, PM_KEY):
        key = f"POST /api/actions/{name}/invocations"
        digest = str(operations.get(key) or "")
        assert re.fullmatch(r"[0-9a-f]{64}", digest), f"served-spec.lock.json: {key} hash is {digest!r}"

    # Design-pack index: when the snapshot data is materialised, its manifest pins actions.json.
    manifest_path = root / "docs" / "design" / "data" / "manifest.json"
    if manifest_path.is_file():
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        entries = {e.get("path"): e for e in manifest.get("files", []) if isinstance(e, dict)}
        entry = entries.get("actions.json")
        assert entry is not None, "design-pack manifest has no actions.json entry; run docs/design/scripts/repin-manifest.py"
        raw = (root / "docs" / "design" / "data" / "actions.json").read_bytes()
        want_sha = hashlib.sha256(raw).hexdigest()
        assert entry.get("sha256") == want_sha, (
            "design-pack manifest is stale for actions.json; run docs/design/scripts/repin-manifest.py"
        )
        assert entry.get("bytes") == len(raw), "design-pack manifest bytes are stale for actions.json"
        note = "design-pack manifest pins actions.json"
    else:
        note = "design-pack manifest absent (clean checkout); index check skipped"
    assert (root / "docs" / "design" / "scripts" / "repin-manifest.py").is_file(), "repin-manifest.py is missing"
    publish = read("docs/design/scripts/publish-data.sh")
    assert 'cp "$data/actions.json"' in publish, "publish-data.sh no longer installs actions.json"

    # v2 coverage and walk records name both actions.
    coverage = json.loads(read("docs/evidence/v2-coverage.json"))
    rows = {str(r.get("id")): r for r in coverage.get("rows", []) if isinstance(r, dict)}
    for row_id, wanted in (("actions:approvals", SPEC_KEY), ("actions:PM", PM_KEY)):
        row = rows.get(row_id)
        assert row is not None, f"v2-coverage.json has no {row_id} row"
        assert row.get("verdict") == "exists", f"{row_id}: verdict is {row.get('verdict')!r}"
        evidence = " ".join(str(e) for e in row.get("evidence", []))
        assert wanted.split(".")[1] in evidence, f"{row_id}: evidence does not name {wanted}"
    grants = json.loads(read("docs/evidence/walk-action-map.json")).get("grants", [])
    granted = {a for g in grants if isinstance(g, dict) for a in g.get("actions", [])}
    for name in (SPEC_KEY, PM_KEY):
        assert name in granted, f"walk-action-map.json grants do not name {name}"
    census = json.loads(read("docs/evidence/walk-census.json"))
    names = {a.get("name") for a in census.get("actions", []) if isinstance(a, dict)}
    for name in (SPEC_KEY, PM_KEY):
        assert name in names, f"walk-census.json actions do not name {name}"
    print(f"RECP2.3: mirrors, served lock, v2 coverage, walk records and claims agree ({note})")


checks = {"RECP2.1": check_p2_1, "RECP2.2": check_p2_2, "RECP2.3": check_p2_3}
try:
    checks[sid]()
except AssertionError as error:
    print(error)
    sys.exit(1)
except (OSError, KeyError, ValueError, json.JSONDecodeError) as error:
    print(f"{type(error).__name__}: {error}")
    sys.exit(1)
PY
)"; then
    ok "$id $desc"
  else
    bad "$id $desc — $(printf '%s' "$out" | tail -1)"
  fi
}

case "$only" in
  ""|RECP2.1|RECP2.2|RECP2.3) ;;
  *) echo "t0_record_actions: unknown scenario: $only" >&2; exit 2 ;;
esac

run_scenario RECP2.1 "approvals.escalate opens a linked escalation approval and refuses unknown/terminal sources"
run_scenario RECP2.2 "pm.baseline shares the charter-gated path and refuses unauthorised or change-less replacement"
run_scenario RECP2.3 "registry mirrors, served lock, design-pack index, coverage, walk and claims agree"

exit "$fail"
