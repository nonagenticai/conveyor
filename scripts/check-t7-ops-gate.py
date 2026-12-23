#!/usr/bin/env python3
"""The T7 Operations gate as an executable instrument.

`acceptance/programme/T7.toml` declares the gate:

    An injected pod failure is triaged, mitigated by an approved write, resolved and
    postmortemed; a destructive action without the tenant's configured approvals is refused;
    restart, scale, rollback and flag-flip are callable.

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the ops action registry carries the named lifecycle actions, the four destructive
write verbs and the live-proof procedure, content-verifies the committed injected pod-failure
live-proof receipt (`docs/evidence/t7/live-proof.json`: lifecycle states, distinct human/rule
approver, destructive-write mitigation with passing read-back, matching linked postmortem and
fixture cleanup), and can validate the recorded fresh-evidence receipt. Reconciled with the
#3136 evidence on 2026-12-23 (issue #3479).

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the registry declares the lifecycle actions and
               the four destructive verbs, the live-proof script carries its named steps and
               the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T7.json` records this
               check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T7.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T7.json"
CHECK_ID = "T7-ops-gate"
INCIDENTS = ROOT / "crates" / "actions" / "src" / "ops" / "incidents.rs"
READS = ROOT / "crates" / "actions" / "src" / "ops" / "reads.rs"
WRITES = ROOT / "crates" / "actions" / "src" / "ops" / "writes.rs"
METRICS = ROOT / "crates" / "actions" / "src" / "ops" / "metrics.rs"
LIVE_PROOF = ROOT / "scripts" / "ops-live-proof.sh"
LIVE_RECEIPT = ROOT / "docs" / "evidence" / "t7" / "live-proof.json"

LIFECYCLE_ACTIONS = (
    "ops.incident",
    "ops.triage",
    "ops.mitigate",
    "ops.postmortem",
    "ops.resolve",
)
WRITE_VERBS = (
    "ops.k8s_restart",
    "ops.k8s_scale",
    "ops.k8s_rollback",
    "ops.k8s_flag_flip",
)
#: the SPEC_V2 §10.4 cluster read names, and the git/CI read name.
CLUSTER_READS = (
    "ops.k8s_pods",
    "ops.k8s_deployments",
    "ops.k8s_events",
    "ops.k8s_logs",
    "ops.k8s_flux_status",
)
GIT_READS = ("ops.git_ci_status",)
LEGACY_ACTIONS = (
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
)
LIVE_STEPS = (
    "inject",
    "open",
    "triage",
    "request",
    "wait",
    "mitigate",
    "resolve",
    "assert",
    "cleanup",
)

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "an injected pod failure is triaged, mitigated by an approved write, resolved and "
        "postmortemed"
    ): (
        ("crates/actions/tests/ops.rs", "an_incident_is_triaged_with_no_write"),
        (
            "crates/actions/tests/ops.rs",
            "an_approved_mitigation_sets_mitigated_at_with_a_read_back",
        ),
        ("crates/actions/tests/ops.rs", "an_incident_resolves_with_a_linked_postmortem"),
        ("crates/api/tests/ops_incident.rs", "an_incident_resolves_with_a_linked_postmortem"),
    ),
    "a destructive action without the tenant's configured approvals is refused": (
        ("crates/actions/tests/ops_write.rs", "a_destructive_call_without_approval_is_refused"),
        (
            "crates/actions/tests/destructive_gate.rs",
            "every_destructive_action_refuses_without_an_approval",
        ),
        ("crates/actions/tests/ops_write.rs", "an_approval_for_another_target_is_refused"),
        ("crates/actions/tests/ops.rs", "the_tenant_policy_sets_the_quorum"),
    ),
    "restart, scale, rollback and flag-flip are callable": (
        ("crates/actions/tests/ops.rs", "the_four_write_verbs_are_callable_and_read_back"),
        ("crates/actions/tests/ops.rs", "an_undeclared_verb_is_refused"),
        ("crates/actions/tests/ops_host.rs", "the_restart_reads_back"),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t7-ops-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t7-ops-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def normalise(clause: str) -> str:
    return clause.strip().rstrip(".").strip().lower()


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into normalised clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [normalise(part) for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def declared_actions(source: str) -> dict[str, bool]:
    """Every `#[crate::action(...)]` block: action name -> whether it is destructive."""
    actions: dict[str, bool] = {}
    for block in source.split("#[crate::action(")[1:]:
        head = block.split(")]", 1)[0]
        name = re.search(r'name\s*=\s*"([^"]+)"', head)
        if name:
            actions[name.group(1)] = 'effect = "destructive"' in head
    return actions


def registry_problems() -> list[str]:
    """The registry declares the lifecycle actions, the four destructive verbs and the proof."""
    problems: list[str] = []
    if not INCIDENTS.is_file():
        problems.append(str(INCIDENTS.relative_to(ROOT)) + " is missing")
    else:
        incident_actions = declared_actions(read_text(INCIDENTS))
        for action in LIFECYCLE_ACTIONS:
            if action not in incident_actions:
                problems.append(f"{action} is not declared in {INCIDENTS.relative_to(ROOT)}")
    if not WRITES.is_file():
        problems.append(str(WRITES.relative_to(ROOT)) + " is missing")
    else:
        write_actions = declared_actions(read_text(WRITES))
        for action in WRITE_VERBS:
            if action not in write_actions:
                problems.append(f"{action} is not declared in {WRITES.relative_to(ROOT)}")
            elif not write_actions[action]:
                problems.append(
                    f"{action} is not declared `effect = \"destructive\"` in "
                    f"{WRITES.relative_to(ROOT)}"
                )
    if not LIVE_PROOF.is_file():
        problems.append(str(LIVE_PROOF.relative_to(ROOT)) + " is missing")
    else:
        proof = read_text(LIVE_PROOF)
        for step in LIVE_STEPS:
            if not re.search(rf"(?m)^\s*{step}\)", proof):
                problems.append(f"ops-live-proof.sh has no `{step}` step")
        if "--self-test)" not in proof:
            problems.append("ops-live-proof.sh has no `--self-test` mode")

    # OPSP3.2 — the operations family names match SPEC_V2 §10.4: cluster reads/writes under
    # ops.k8s_*, git/CI reads under ops.git_*, ops.metrics a registered read, and no legacy
    # cluster/git action name remains declared.
    declared: dict[str, str] = {}
    for path in (INCIDENTS, READS, WRITES, METRICS):
        if not path.is_file():
            problems.append(str(path.relative_to(ROOT)) + " is missing")
            continue
        source = read_text(path)
        for block in source.split("#[crate::action(")[1:]:
            head = block.split(")]", 1)[0]
            name = re.search(r'name\s*=\s*"([^"]+)"', head)
            effect = re.search(r'effect\s*=\s*"([^"]+)"', head)
            kind = re.search(r'kind\s*=\s*"([^"]+)"', head)
            if name:
                declared[name.group(1)] = (
                    (effect.group(1) if effect else "")
                    + ":"
                    + (kind.group(1) if kind else "")
                )
        for legacy in LEGACY_ACTIONS:
            if re.search(rf'name\s*=\s*"{re.escape(legacy)}"', source):
                problems.append(f"legacy action {legacy} is still declared in {path.relative_to(ROOT)}")
    for action in (*CLUSTER_READS, *GIT_READS):
        if action not in declared:
            problems.append(f"{action} is not declared in the operations read modules")
        elif not declared[action].startswith("read:internal"):
            problems.append(f"{action} is not declared an internal read action ({declared[action]})")
    if "ops.metrics" not in declared:
        problems.append("ops.metrics is not declared in crates/actions/src/ops/metrics.rs")
    elif not declared["ops.metrics"].startswith("read:internal"):
        problems.append(
            f"ops.metrics is not declared an internal read action ({declared['ops.metrics']})"
        )
    if not (METRICS.is_file() and re.search(
        r'name\s*=\s*"ops\.metrics"[\s\S]*?scopes\s*=\s*\[[^\]]*"ops:read"',
        read_text(METRICS),
    )):
        problems.append("ops.metrics does not require the ops:read scope")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if normalise(clause) not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                else:
                    sources[path] = defined_tests(read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
    problems.extend(registry_problems())
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-t7-ops-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t7-ops-gate.py --self-test")
    return problems


def _non_empty_string(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def live_proof_problems(path: Path | None = None) -> list[str]:
    """OPSP3.1 — content-verify the committed injected pod-failure live-proof receipt.

    The receipt must record the incident states, the triage runbook, the approval id with a
    deciding approver distinct from the requester, the mitigation read-back, the resolved
    incident with a linked postmortem and the fixture cleanup. A missing, empty, unparseable
    or step-label-only receipt is refused.
    """
    target = path or LIVE_RECEIPT
    problems: list[str] = []
    label = str(target)
    try:
        relative = target.resolve().relative_to(ROOT.resolve())
        label = str(relative)
    except ValueError:
        pass
    if not target.is_file():
        return [f"missing T7 live-proof receipt {label}"]
    try:
        raw = read_text(target)
    except OSError as error:
        return [f"T7 live-proof receipt {label} is unreadable: {error}"]
    if not raw.strip():
        return [f"T7 live-proof receipt {label} is empty"]
    try:
        receipt = json.loads(raw)
    except json.JSONDecodeError:
        return [
            f"T7 live-proof receipt {label} is not a JSON receipt; a step-label-only or prose "
            "file proves nothing"
        ]
    if not isinstance(receipt, dict):
        return [f"T7 live-proof receipt {label} is not a JSON object"]

    incident = receipt.get("incident")
    if not isinstance(incident, dict):
        problems.append(f"{label}: no incident record")
        incident = {}
    states = incident.get("states")
    expected_states = ["open", "triaged", "mitigated", "resolved"]
    if not isinstance(states, list) or not all(
        isinstance(state, str) for state in states
    ):
        problems.append(f"{label}: incident.states is not a list of states")
    else:
        missing_states = [state for state in expected_states if state not in states]
        if missing_states:
            problems.append(
                f"{label}: incident.states omits {missing_states}"
            )
        if states != expected_states and [
            state for state in states if state in expected_states
        ] != expected_states:
            problems.append(
                f"{label}: incident.states is not in lifecycle order {expected_states}"
            )
    for field in ("detected_at", "triaged_at", "mitigated_at", "resolved_at"):
        if not _non_empty_string(incident.get(field)):
            problems.append(f"{label}: incident.{field} is missing")
    if not _non_empty_string(incident.get("card_id")):
        problems.append(f"{label}: incident.card_id is missing")

    triage = receipt.get("triage")
    if not isinstance(triage, dict) or not _non_empty_string(
        triage.get("runbook_procedure_id")
    ):
        problems.append(f"{label}: triage.runbook_procedure_id is missing")

    approval = receipt.get("approval")
    if not isinstance(approval, dict):
        problems.append(f"{label}: no approval record")
        approval = {}
    if not _non_empty_string(approval.get("id")):
        problems.append(f"{label}: approval.id is missing")
    requester = approval.get("requester") or approval.get("requested_by")
    approver = approval.get("decided_by") or approval.get("approver")
    if not _non_empty_string(requester):
        problems.append(f"{label}: approval.requester is missing")
    if not _non_empty_string(approver):
        problems.append(f"{label}: approval.decided_by (the deciding approver) is missing")
    if _non_empty_string(requester) and _non_empty_string(approver) and requester == approver:
        problems.append(
            f"{label}: approval.decided_by equals approval.requester; the deciding approver "
            "must be distinct from the requester"
        )
    decided_by_kind = approval.get("decided_by_kind")
    if not _non_empty_string(decided_by_kind):
        problems.append(f"{label}: approval.decided_by_kind is missing")
    elif decided_by_kind not in ("human", "rule"):
        problems.append(
            f"{label}: approval.decided_by_kind is {decided_by_kind!r}; a service/agent "
            "self-approval cannot satisfy the T7 approval gate"
        )

    mitigation = receipt.get("mitigation")
    if not isinstance(mitigation, dict):
        problems.append(f"{label}: no mitigation record")
        mitigation = {}
    action = mitigation.get("action")
    if not _non_empty_string(action):
        problems.append(f"{label}: mitigation.action is missing")
    elif action not in WRITE_VERBS:
        problems.append(
            f"{label}: mitigation.action {action!r} is not one of the destructive write verbs "
            f"{list(WRITE_VERBS)}"
        )
    read_back = mitigation.get("read_back")
    checks = read_back.get("checks") if isinstance(read_back, dict) else None
    if not isinstance(checks, list) or not checks:
        problems.append(f"{label}: mitigation.read_back.checks is missing or empty")
    else:
        if not any(
            isinstance(check, dict) and check.get("ok") is True for check in checks
        ):
            problems.append(f"{label}: mitigation.read_back records no passing check")
        if any(
            isinstance(check, dict) and check.get("ok") is not True for check in checks
        ):
            problems.append(f"{label}: mitigation.read_back has a failed check")

    postmortem = receipt.get("postmortem")
    if not isinstance(postmortem, dict) or not _non_empty_string(postmortem.get("asset_id")):
        problems.append(f"{label}: postmortem.asset_id is missing")
    elif postmortem.get("linked") is not True:
        problems.append(f"{label}: postmortem.linked is not true")
    elif not _non_empty_string(incident.get("postmortem_asset_id")) and not _non_empty_string(
        postmortem.get("asset_id")
    ):
        problems.append(f"{label}: resolved incident carries no linked postmortem")
    elif (
        _non_empty_string(incident.get("postmortem_asset_id"))
        and _non_empty_string(postmortem.get("asset_id"))
        and incident.get("postmortem_asset_id") != postmortem.get("asset_id")
    ):
        problems.append(
            f"{label}: incident.postmortem_asset_id {incident.get('postmortem_asset_id')!r} "
            f"does not match postmortem.asset_id {postmortem.get('asset_id')!r}"
        )

    cleanup = receipt.get("cleanup")
    if not isinstance(cleanup, dict):
        problems.append(f"{label}: no fixture cleanup record")
    else:
        if cleanup.get("deleted") is not True and cleanup.get("removed") is not True and cleanup.get("cleaned_up") is not True:
            problems.append(f"{label}: fixture cleanup does not record the deployment removed")
        if not _non_empty_string(cleanup.get("read_back")):
            problems.append(f"{label}: fixture cleanup carries no read-back")
        if not _non_empty_string(cleanup.get("deployment")) and not _non_empty_string(
            cleanup.get("fixture")
        ):
            problems.append(f"{label}: fixture cleanup names no deployment")
    return problems


def live_proof_self_test() -> list[str]:
    """Fixture (OPSP3.1): missing, empty, label-only and hollow receipts are refused."""
    import tempfile

    problems: list[str] = []
    with tempfile.TemporaryDirectory(prefix="t7-live-proof-fixture.") as tmp:
        base = Path(tmp)
        missing = base / "missing.json"
        if not live_proof_problems(missing):
            problems.append("T7 live-proof fixture: a missing receipt was accepted")
        empty = base / "empty.json"
        empty.write_text("", encoding="utf-8")
        if not live_proof_problems(empty):
            problems.append("T7 live-proof fixture: an empty receipt was accepted")
        labels = base / "labels.txt"
        labels.write_text("inject\nopen\ntriage\nrequest\nwait\nmitigate\nresolve\nassert\ncleanup\n", encoding="utf-8")
        label_problems = live_proof_problems(labels)
        if not label_problems or "step-label-only" not in " ".join(label_problems):
            problems.append("T7 live-proof fixture: a step-label-only receipt was not refused by name")
        valid = base / "valid.json"
        valid.write_text(
            json.dumps(
                {
                    "schema": "conveyor-t7-live-proof/v1",
                    "executed_at": "2026-12-21T00:00:00Z",
                    "incident": {
                        "card_id": "c1",
                        "service": "ops-proof",
                        "states": ["open", "triaged", "mitigated", "resolved"],
                        "detected_at": "2026-12-21T00:00:00Z",
                        "triaged_at": "2026-12-21T00:01:00Z",
                        "mitigated_at": "2026-12-21T00:02:00Z",
                        "resolved_at": "2026-12-21T00:03:00Z",
                        "postmortem_asset_id": "p1",
                    },
                    "triage": {"runbook_procedure_id": "r1"},
                    "approval": {
                        "id": "a1",
                        "requester": "request-user",
                        "decided_by": "conveyor-approver",
                        "decided_by_kind": "human",
                    },
                    "mitigation": {
                        "action": "ops.k8s_restart",
                        "target": "incident/c1/conveyor/deployment/ops-proof/restart",
                        "read_back": {"checks": [{"name": "restarted_at_annotation", "ok": True}]},
                    },
                    "postmortem": {"asset_id": "p1", "linked": True},
                    "cleanup": {
                        "deployment": "ops-proof",
                        "namespace": "nonagentic-ops",
                        "deleted": True,
                        "read_back": "deployment not found",
                    },
                }
            ),
            encoding="utf-8",
        )
        valid_problems = live_proof_problems(valid)
        if valid_problems:
            problems.append(
                f"T7 live-proof fixture: a valid receipt was refused: {valid_problems}"
            )
        same = base / "same.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["approval"]["decided_by"] = payload["approval"]["requester"]
        same.write_text(json.dumps(payload), encoding="utf-8")
        if not live_proof_problems(same):
            problems.append(
                "T7 live-proof fixture: a receipt whose approver equals its requester was accepted"
            )
        agent = base / "agent-decided.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["approval"]["decided_by_kind"] = "agent"
        agent.write_text(json.dumps(payload), encoding="utf-8")
        if not live_proof_problems(agent):
            problems.append(
                "T7 live-proof fixture: a receipt decided by an agent was accepted as the approval"
            )
        wrong_action = base / "wrong-action.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["mitigation"]["action"] = "ops.k8s_pods"
        wrong_action.write_text(json.dumps(payload), encoding="utf-8")
        if not live_proof_problems(wrong_action):
            problems.append(
                "T7 live-proof fixture: a mitigation that is not a destructive write verb was accepted"
            )
        mismatched_postmortem = base / "mismatched-postmortem.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["incident"]["postmortem_asset_id"] = "p-other"
        mismatched_postmortem.write_text(json.dumps(payload), encoding="utf-8")
        if not live_proof_problems(mismatched_postmortem):
            problems.append(
                "T7 live-proof fixture: an incident linked to a different postmortem asset was accepted"
            )
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + binding_problems()
        + live_proof_self_test()
        + live_proof_problems()
    )
    if problems:
        for problem in problems:
            print(f"t7-ops-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t7-ops-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound")
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t7-ops-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T7",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t7-ops-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row
        for row in evidence.get("checks", [])
        if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t7-ops-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t7-ops-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

_gate_original_check = check


def check(*args, **kwargs):
    problems = list(
        gate_evidence.project_receipt_problems(
            globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
        )
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    return _gate_original_check(*args, **kwargs)

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    raise SystemExit(main())
