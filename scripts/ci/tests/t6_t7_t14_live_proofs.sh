#!/usr/bin/env bash
# conveyor#3136 — T6/T7/T14 live delivery and operations proofs (OPSP1.1–OPSP4.2).
#
# Offline/evidence verifier: every scenario asserts its proving test targets, gate clauses,
# committed receipts and bindings. The Rust proofs themselves run in preflight/ci-public; the live
# receipts (T14 scale logs, T6 production deploy/rollback receipt, T7 pod-failure receipt) are
# content-verified here and are regenerated in the serialised live window.
#
#   OPSP1.1  T14 scale-down/up/restore receipts record deployment, replicas before/after, command
#   OPSP1.2  the T14 test and gate refuse an empty/hollow one-line scale receipt naming the gaps
#   OPSP2.1  T6 production deploy + live verify record digest and migration generation, no stubs
#   OPSP2.2  T6 production rollback records both digests, generation, 200 health and read-back
#   OPSP3.1  T7 pod-failure live-proof receipt content-verified; hollow/label-only refused
#   OPSP3.2  ops.metrics is a concrete read and the operations family uses §10.4 ops.k8s_*/ops.git_*
#   OPSP4.1  programme deliveries are development_projects rows or covered by a recorded exemption
#   OPSP4.2  an exemption names class/list, reason and deciding approver; uncovered is reported
#
# Reconciled with the #3136 evidence on 2026-12-23 (issue #3479): the T14 deployed-engine
# scientific receipt, the T6 rollback read-back (rollback_exercise + ops.k8s_rollback check) and
# the T7 approval kind, destructive-write action and postmortem link are asserted here.
#
# Usage: bash scripts/ci/tests/t6_t7_t14_live_proofs.sh [OPSP1.1|...|OPSP4.2]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|OPSP1.1|OPSP1.2|OPSP2.1|OPSP2.2|OPSP3.1|OPSP3.2|OPSP4.1|OPSP4.2) ;;
  *) echo "t6_t7_t14_live_proofs: unknown scenario: $only" >&2; exit 2 ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

run_id() {
  local id="$1"
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  local out rc
  out="$(python3 -I - "$ROOT" "$id" <<'PY' 2>&1
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sid = sys.argv[2]


def module(name, rel):
    path = root / rel
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def text(rel):
    return (root / rel).read_text(encoding="utf-8")


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def require_defined(rel, name):
    source = text(rel)
    import re
    require(
        re.search(rf"(?m)^\s*(?:async\s+)?fn\s+{re.escape(name)}\s*\(", source) is not None,
        f"{rel}::{name} is not defined",
    )
    return source


def function_body(source, name):
    import re
    match = re.search(rf"(?m)^\s*(?:async\s+)?fn\s+{re.escape(name)}\s*\(", source)
    require(match is not None, f"{name} is not defined")
    open_brace = source.find("{", match.end())
    depth = 0
    for index in range(open_brace, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return source[open_brace : index + 1]
    raise AssertionError(f"{name} body is unclosed")


if sid == "OPSP1.1":
    t14 = module("gate_t14", "scripts/check-t14-toolkit-gate.py")
    source = require_defined(
        "crates/actions/tests/t14_live_receipts.rs",
        "the_scale_zero_use_and_outage_receipts_exist",
    )
    for field in ("replicas_before", "replicas_after", "command", "deployment"):
        require(field in source, f"the T14 scale test does not check {field}")
    require(
        "scale_receipt_problems" in source,
        "the T14 test has no structured scale receipt validator",
    )
    require(
        t14.mapping_problems() == [],
        f"T14 mapping problems: {t14.mapping_problems()}",
    )
    problems = []
    for name, direction in t14.SCALE_RECEIPTS:
        path = root / "docs" / "evidence" / "t14" / "live" / name
        require(path.is_file(), f"missing scale receipt {path}")
        _, receipt_problems = t14.parse_scale_receipt(path.read_text(encoding="utf-8"), direction)
        problems.extend(f"{name}: {p}" for p in receipt_problems)
    require(
        not problems,
        "scale receipts are not content-verified (NEEDS-LIVE regeneration): " + "; ".join(problems),
    )
    require(
        t14.scale_receipt_self_test() == [],
        f"T14 scale receipt fixture failed: {t14.scale_receipt_self_test()}",
    )
    deployed = json.loads(text("docs/evidence/t14/live/2026-12-11/scientific_processor.json"))
    deployed_probes = (deployed.get("probe") or {}).get("toolkits") or []
    require(
        any(
            isinstance(row, dict)
            and row.get("key") == "scientific"
            and row.get("probe") == "live"
            for row in deployed_probes
        ),
        "the 2026-12-11 deployed scientific receipt records no live scientific probe",
    )
    require(
        isinstance(deployed.get("call"), dict)
        and deployed["call"].get("pooled_effect") is not None,
        "the 2026-12-11 deployed scientific receipt records no live call answer",
    )

elif sid == "OPSP1.2":
    t14 = module("gate_t14", "scripts/check-t14-toolkit-gate.py")
    source = require_defined(
        "crates/actions/tests/t14_live_receipts.rs",
        "the_scale_receipt_checker_refuses_a_hollow_one_line_receipt",
    )
    body = function_body(source, "the_scale_receipt_checker_refuses_a_hollow_one_line_receipt")
    for needle in ("missing replicas_before", "missing replicas_after", "missing command"):
        require(needle in body, f"the Rust hollow-refusal test does not assert {needle}")
    require(
        "deployment.apps/scientific-processor scaled" in body,
        "the Rust test does not feed the hollow one-line receipt",
    )
    empty_problems = t14.parse_scale_receipt("", "scale-down")[1]
    require(
        any("missing replicas_before" in p for p in empty_problems),
        f"the gate accepted an empty receipt: {empty_problems}",
    )
    hollow_problems = t14.parse_scale_receipt(
        "deployment.apps/scientific-processor scaled\n", "scale-down"
    )[1]
    joined = "; ".join(hollow_problems)
    for needle in ("missing replicas_before", "missing replicas_after", "missing command"):
        require(needle in joined, f"the gate hollow refusal does not name {needle}: {joined}")
    require(
        t14.scale_receipt_self_test() == [],
        f"the gate fixture failed: {t14.scale_receipt_self_test()}",
    )
    require(
        "the_scale_receipt_checker_refuses_a_hollow_one_line_receipt"
        in [name for clause in t14.CLAUSES.values() for _, name in clause],
        "the T14 gate does not map the hollow-refusal test",
    )

elif sid == "OPSP2.1":
    gate = module("gate_t6", "scripts/check-t6-dev-gate.py")
    source = require_defined(
        "crates/actions/tests/development_project.rs",
        "a_production_deploy_and_live_verify_record_the_digest_and_migration_generation",
    )
    body = function_body(
        source, "a_production_deploy_and_live_verify_record_the_digest_and_migration_generation"
    )
    for stub in ("GitHubStub", "ops_rollback_stub", "close_with_github"):
        require(stub not in body, f"the production deploy test calls {stub}")
    for needle in (
        "development_projects.deploy",
        "development_projects.live_verify",
        "migration_generation",
        "serving_digest",
        "health_status",
    ):
        require(needle in body, f"the production deploy/live-verify test omits {needle}")
    mapped = [
        name for clause in gate.CLAUSES.values() for _, name in clause
    ]
    require(
        "a_production_deploy_and_live_verify_record_the_digest_and_migration_generation" in mapped,
        "the T6 gate does not map the production deploy/live-verify test",
    )
    deploy_source = text("crates/actions/src/development.rs")
    require(
        'name = "development_projects.deploy"' in deploy_source
        and 'name = "development_projects.live_verify"' in deploy_source,
        "the production deploy/live-verify actions are not registered in development.rs",
    )
    require(
        "probe_live_check" in function_body(deploy_source, "development_projects_live_verify"),
        "live_verify does not probe /health itself",
    )
    require(
        gate.stub_path_problems() == [],
        f"T6 acceptance stub-path problems: {gate.stub_path_problems()}",
    )
    problems = gate.live_receipt_problems()
    require(
        not problems,
        "T6 production deploy receipt is not content-verified (NEEDS-LIVE): " + "; ".join(problems),
    )

elif sid == "OPSP2.2":
    gate = module("gate_t6", "scripts/check-t6-dev-gate.py")
    source = require_defined(
        "crates/actions/tests/development_project.rs",
        "a_production_rollback_restores_the_prior_digest_and_observes_200",
    )
    body = function_body(
        source, "a_production_rollback_restores_the_prior_digest_and_observes_200"
    )
    for stub in ("GitHubStub", "ops_rollback_stub", "close_with_github"):
        require(stub not in body, f"the production rollback test calls {stub}")
    for needle in (
        "deployed_digest",
        "restored_digest",
        "migration_generation",
        "serving_digest",
        "health_status",
        "rollback_exercise",
        "development_projects.rollback",
    ):
        require(needle in body, f"the production rollback test omits {needle}")
    mapped = [name for clause in gate.CLAUSES.values() for _, name in clause]
    require(
        "a_production_rollback_restores_the_prior_digest_and_observes_200" in mapped,
        "the T6 gate does not map the production rollback test",
    )
    dev_source = text("crates/actions/src/development.rs")
    rollback = function_body(dev_source, "development_projects_rollback")
    health_wait = function_body(dev_source, "await_restored_health")
    require(
        ("probe_live_check" in rollback or "probe_live_check" in health_wait)
        and "health_observed" in rollback,
        "development_projects.rollback does not observe /health at the restored digest",
    )
    require(
        "ops_rollback" in rollback,
        "development_projects.rollback does not drive ops.k8s_rollback",
    )
    require(
        gate.receipt_self_test() == [],
        f"T6 receipt fixture failed: {gate.receipt_self_test()}",
    )
    problems = gate.live_receipt_problems()
    require(
        not problems,
        "T6 production rollback receipt is not content-verified (NEEDS-LIVE): " + "; ".join(problems),
    )
    receipt = json.loads(gate.LIVE_RECEIPT.read_text(encoding="utf-8"))
    rollback_record = receipt.get("rollback") or {}
    require(
        rollback_record.get("deployed_digest")
        and rollback_record.get("restored_digest")
        and rollback_record.get("deployed_digest") != rollback_record.get("restored_digest"),
        "the committed receipt lacks both distinct digests",
    )
    require(
        rollback_record.get("health_status") == 200
        and rollback_record.get("serving_digest") == rollback_record.get("restored_digest"),
        "the committed receipt lacks the 200 health at the restored digest",
    )
    require(
        isinstance(rollback_record.get("read_back"), dict) and rollback_record["read_back"],
        "the committed receipt lacks the rollback read-back",
    )
    read_back = rollback_record["read_back"]
    require(
        read_back.get("step") == "rollback_exercise",
        f"the committed receipt read-back step is {read_back.get('step')!r}, not rollback_exercise",
    )
    ops_rollback = read_back.get("ops_rollback")
    require(
        isinstance(ops_rollback, dict)
        and isinstance(ops_rollback.get("target"), str)
        and bool(ops_rollback.get("target"))
        and isinstance(ops_rollback.get("checks"), list)
        and any(
            isinstance(check, dict) and check.get("ok") is True
            for check in ops_rollback["checks"]
        ),
        "the committed receipt read-back lacks a passing ops.k8s_rollback target check",
    )

elif sid == "OPSP3.1":
    gate = module("gate_t7", "scripts/check-t7-ops-gate.py")
    require(
        gate.live_proof_self_test() == [],
        f"T7 live-proof fixture failed: {gate.live_proof_self_test()}",
    )
    require(
        "LIVE_RECEIPT" in dir(gate) and "live_proof_problems" in dir(gate),
        "the T7 gate does not verify a live-proof receipt",
    )
    require(
        any(step in gate.read_text(gate.LIVE_PROOF) for step in gate.LIVE_STEPS),
        "ops-live-proof.sh has lost its named steps",
    )
    problems = gate.live_proof_problems()
    require(
        not problems,
        "T7 live-proof receipt is not content-verified (NEEDS-LIVE): " + "; ".join(problems),
    )
    receipt = json.loads(gate.LIVE_RECEIPT.read_text(encoding="utf-8"))
    states = (receipt.get("incident") or {}).get("states") or []
    require(
        all(state in states for state in ("open", "triaged", "mitigated", "resolved")),
        f"the T7 receipt lacks the incident states: {states}",
    )
    approval = receipt.get("approval") or {}
    requester = approval.get("requester") or approval.get("requested_by")
    approver = approval.get("decided_by") or approval.get("approver")
    require(
        requester and approver and requester != approver,
        "the T7 receipt lacks a deciding approver distinct from the requester",
    )
    require(
        approval.get("decided_by_kind") in ("human", "rule"),
        f"the T7 receipt approval kind is {approval.get('decided_by_kind')!r}, not human/rule",
    )
    mitigation = receipt.get("mitigation") or {}
    require(
        mitigation.get("action")
        in ("ops.k8s_restart", "ops.k8s_scale", "ops.k8s_rollback", "ops.k8s_flag_flip"),
        f"the T7 receipt mitigation action is {mitigation.get('action')!r}, not a destructive write verb",
    )
    require(
        (receipt.get("postmortem") or {}).get("asset_id")
        == (receipt.get("incident") or {}).get("postmortem_asset_id"),
        "the T7 receipt incident postmortem_asset_id does not match the linked postmortem",
    )
    require(
        (receipt.get("postmortem") or {}).get("linked") is True,
        "the T7 receipt lacks the linked postmortem",
    )
    cleanup = receipt.get("cleanup") or {}
    require(
        cleanup.get("deleted") is True or cleanup.get("removed") is True or cleanup.get("cleaned_up") is True,
        "the T7 receipt lacks the fixture cleanup",
    )

elif sid == "OPSP3.2":
    require_defined(
        "crates/actions/tests/ops_metrics_action.rs",
        "ops_metrics_returns_concrete_metrics_and_family_names_match_spec",
    )
    metrics = text("crates/actions/src/ops/metrics.rs")
    require('name = "ops.metrics"' in metrics, "ops.metrics is not declared")
    require('effect = "read"' in metrics, "ops.metrics is not a read")
    require(
        'scopes = ["ops:read"]' in metrics, "ops.metrics does not require ops:read"
    )
    require(
        "list_cards_by_type_tx" in metrics and "list_approvals_tx" in metrics,
        "ops.metrics does not count concrete incident and approval rows",
    )
    require(
        "incidents.len() as i64" in metrics and "with_postmortem" in metrics,
        "ops.metrics does not return concrete incident counts",
    )
    reads = text("crates/actions/src/ops/reads.rs")
    writes = text("crates/actions/src/ops/writes.rs")
    incidents = text("crates/actions/src/ops/incidents.rs")
    for action in (
        "ops.k8s_pods",
        "ops.k8s_deployments",
        "ops.k8s_events",
        "ops.k8s_logs",
        "ops.k8s_flux_status",
        "ops.git_ci_status",
    ):
        require(f'name = "{action}"' in reads, f"{action} is not declared in reads.rs")
    for action in (
        "ops.k8s_restart",
        "ops.k8s_scale",
        "ops.k8s_rollback",
        "ops.k8s_flag_flip",
    ):
        require(f'name = "{action}"' in writes, f"{action} is not declared in writes.rs")
    for legacy in (
        "ops.pods",
        "ops.deployments",
        "ops.events",
        "ops.logs",
        "ops.flux_status",
        "ops.ci_status",
        "ops.restart",
        "ops.scale",
        "ops.rollback",
        "ops.flag_flip",
    ):
        for label, source in (("reads.rs", reads), ("writes.rs", writes), ("incidents.rs", incidents)):
            require(
                f'name = "{legacy}"' not in source and f'"{legacy}"' not in source,
                f"legacy action {legacy} remains in {label}",
            )
    mod = text("crates/actions/src/ops/mod.rs")
    for action in ("ops.k8s_pods", "ops.k8s_rollback", "ops.__none__"):
        if action == "ops.__none__":
            continue
        require(f'"{action}"' in mod, f"{action} is not a cluster destination in ops/mod.rs")
    require(
        "ops.git_ci_status" in mod and "cluster call" in mod,
        "ops/mod.rs does not document the git/CI split",
    )
    # The four registry mirrors are consistent with the registry source.
    import subprocess

    completed = subprocess.run(
        [sys.executable, "-I", str(root / "scripts/check-registry-invariants.py"), "--root", str(root), "--check"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    require(
        completed.returncode == 0,
        f"registry invariants are inconsistent: {completed.stdout}{completed.stderr}",
    )
    actions = json.loads(text("docs/design/data/actions.json"))["actions"]
    require("ops.metrics" in actions, "docs/design/data/actions.json lacks ops.metrics")
    for action in ("ops.k8s_pods", "ops.git_ci_status", "ops.k8s_rollback"):
        require(action in actions, f"actions.json lacks {action}")
    parity = text("crates/actions/tests/parity_http_mcp.rs")
    for action in ("ops.metrics", "ops.k8s_pods", "ops.git_ci_status"):
        require(f'"{action}"' in parity, f"parity_http_mcp.rs lacks a sample for {action}")
    registry = text("crates/actions/tests/registry.rs")
    for action in ("ops.metrics", "ops.k8s_pods", "ops.git_ci_status"):
        require(f'"{action}"' in registry, f"registry.rs EXPECTED lacks {action}")
    served_lock = text("served-spec.lock.json")
    require('"operations"' in served_lock or "openapi" in served_lock or "operations" in served_lock,
            "served-spec.lock.json is unreadable")
    # The generator commands are reported by the slice; the lock regenerates from a built binary.

elif sid == "OPSP4.1":
    deliveries = module("programme_deliveries", "scripts/check-development-project-deliveries.py")
    # Run the self-test in-process to assert the fixtures pass.
    import contextlib
    import io

    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        rc = deliveries.self_test()
    require(rc == 0, f"the delivery check self-test failed: {buffer.getvalue()}")
    units, merged, collected = deliveries.load_units(deliveries.DEFAULT_CORPUS)
    require(len(units) > 0, "the programme delivery corpus is empty")
    recorded = deliveries.load_recorded(deliveries.DEFAULT_SNAPSHOT if deliveries.DEFAULT_SNAPSHOT.is_file() else None)
    exemption = deliveries.read_json(deliveries.DEFAULT_EXEMPTION)
    problems, uncovered = deliveries.reconcile(units, merged, collected, recorded, exemption)
    require(
        not problems and not uncovered,
        "programme deliveries are neither recorded nor exempted: " + "; ".join(problems[:5]),
    )
    require(
        (root / "docs/evidence/development-project-exemption.json").is_file(),
        "the programme delivery exemption record is missing",
    )
    require(
        "development_projects.record_step" in text("crates/actions/src/development.rs"),
        "the development_projects delivery actions are not present",
    )

elif sid == "OPSP4.2":
    deliveries = module("programme_deliveries", "scripts/check-development-project-deliveries.py")
    exemption = deliveries.read_json(deliveries.DEFAULT_EXEMPTION)
    valid, problems = deliveries.parse_exemptions(exemption)
    require(not problems and valid, f"the exemption record is invalid: {problems}")
    record = valid[0]
    require(
        deliveries.non_empty(record.get("deciding_approver") or record.get("decided_by") or record.get("approver")),
        "the exemption names no deciding approver",
    )
    require(deliveries.non_empty(record.get("reason")), "the exemption names no reason")
    require(
        deliveries.iso_date(record.get("recorded_at") or record.get("date")) is not None,
        "the exemption is not dated",
    )
    exempt_class = record.get("exempt_class") or record.get("class")
    exempt_list = record.get("list") or record.get("deliveries")
    require(
        (isinstance(exempt_class, dict) and (exempt_class.get("key") or exempt_class.get("name")))
        or (isinstance(exempt_list, list) and exempt_list),
        "the exemption names neither an exempt class nor an exempt list",
    )
    # A delivery neither recorded nor exempted is reported by the check.
    units, merged, collected = deliveries.load_units(deliveries.DEFAULT_CORPUS)
    sample = units[0]
    sample = dict(sample)
    sample["merged_at"] = "2026-12-25T00:00:00Z"
    sample["key"] = "nonagenticai/conveyor#999999"
    sample["issue_ref"] = "nonagenticai/conveyor#999999"
    sample["lane"] = "issue/999999-uncovered"
    sample["pr_url"] = "https://github.com/nonagenticai/conveyor/pull/999999"
    problems, uncovered = deliveries.reconcile([sample], {}, collected, [], exemption)
    require(
        len(uncovered) == 1 and any("nonagenticai/conveyor#999999" in p for p in problems),
        f"an uncovered delivery was not reported: {problems}",
    )
    for field, needle in (
        ("deciding_approver", "deciding approver"),
        ("reason", "reason"),
        ("recorded_at", "ISO date"),
    ):
        broken = dict(record)
        broken.pop(field, None)
        _, broken_problems = deliveries.parse_exemptions(broken)
        require(
            any(needle in item for item in broken_problems),
            f"an exemption without {field} was accepted: {broken_problems}",
        )

print(f"OK {sid}")
PY
)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "$id"
  else
    printf '%s\n' "$out" | tail -n 8 >&2
    bad "$id"
  fi
}

if [ -n "$only" ]; then
  run_id "$only"
else
  for id in OPSP1.1 OPSP1.2 OPSP2.1 OPSP2.2 OPSP3.1 OPSP3.2 OPSP4.1 OPSP4.2; do
    run_id "$id"
  done
fi

if [ "$fail" -ne 0 ]; then
  echo "t6_t7_t14_live_proofs: FAILED" >&2
  exit 1
fi
echo "t6_t7_t14_live_proofs: OK"
