#!/usr/bin/env python3
"""conveyor#1921 P4 — the agent-layer wiring report and its repository gate.

AGWIRE.4.1: this check is red on each forbidden state and green on the unit's tree. The rules
are the issue's four plus the wiring invariants the P1 and #2591 decisions recorded:

  R1 dispositions — every `status: active` job in `seed/organisation.json` and every programme
     governance job in `seed/programme-definition.json` carries exactly one disposition in
     `seed/role-dispositions.json`; every disposition names a seeded role; the recorded
     21 bound / 6 governance-only / 30 standby counts hold; `grant_subject` agrees with
     `seed/agent-grants.json`; and every bound role has a `bound_roles` entry.
  R2 grants — every agent that declares `tools.call` (an `agents[]` entry of
     `seed/role-agents.json`, an agent line of `seed/processes/named.yaml`, or the top-level
     `agent:` block of a `seed/processes/types/*.yaml` file) has a grant in
     `seed/agent-grants.json` or a seeded tenant tool binding in
     `seed/tenant-tool-bindings.json`.
  R3 grant targets — every grant names a declared agent, a seeded toolkit whose `status` is
     `published`, a known effect ceiling, and expected tool keys that exist in that toolkit's
     manifest. A grant marked `pending_live: true` is the one explicit exception: it names a
     `draft` internal toolkit (e.g. `media_production`, #2935) whose live serve-route receipt can
     only follow deployment; the binding refuses it until the toolkit publishes, and the flag
     must be removed once the manifest is `published`. While the published internal toolkit
     carries its dated serve-route receipt (#3286) the flag may stay on until the live binding
     is recorded (`media_production` was armed by #3436, receipt 2026-12-21); a published
     toolkit without that receipt still refuses the flag.
  R4 role text — every bound role's `bound_roles` agents carry `role_text` (ADR 0028).
  R5 models — every declared agent names a non-empty model/model_ref drawn from the served
     alias list in `seed/model-aliases.json`. This is an offline check: the document mirrors the
     router's registry, and updating the registry means updating the document together.
  R6 coding grant — the repository-touching process agents (development, testing, refactoring, bdd_tdd and
     code-reading analysis types) each declare `tools.call` and carry a `coding` grant at
     ceiling `write`
     whose `expected_tools` equal the published coding toolkit manifest's tool keys
     (`seed/toolkits/coding.json`, status `published`) (CG-1.1, conveyor#2591). The
     `code_duplication_analysis` writer is the least-privilege exception (#3061): it is a
     report-only agent that declares no `tools.call` and its coding grant omits `jobs_get` and
     `jobs_artifacts` so the full report artifact cannot enter its context.
  R7 conversational grants — every active job in `seed/organisation.json` whose role agent in
     `seed/role-agents.json` declares `allowed_actions` (whatever its
     `definition.executor_kind` — `internal_agent` or `delivery`) declares `surfaces.show` in
     that allowlist, carries a seeded release grant for `surfaces.show` at ceiling `read`, and
     grants every other allowed action (except the broker-only `tools.call`) at a known effect
     ceiling.
  R8 convener declarations — the manager role agents declare the meeting types they convene
     (`seed/role-agents.json` `convener_meeting_types`: `programme_manager` →
     `programme_definition`, `project_manager` → `project_definition`), and every declared key
     is one of `seed/definition-panel.json`'s `meeting_types`.

`--self-test` proves each rule red on its own fixture and the real tree green.
Exit 0 = wired; 1 = a rule failed (each line names the rule and the subject).

The one-source rule: `scripts/ci/design-pack.sh` runs this check (its `--self-test` and the tree
run) for both `scripts/ci/gate.sh` and `scripts/ci/gate-affected.sh`.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EFFECTS = ("read", "write", "spend", "destructive")
DISPOSITIONS = ("bound", "governance-only", "standby")
RECORDED_COUNTS = {"bound": 21, "governance-only": 6, "standby": 30}
CODING_AGENTS = (
    "architecture_refactoring",
    "bdd_test_development",
    "bdd_test_evaluation",
    "bdd_test_improvement",
    "bug_analysis",
    "change_impact_analysis",
    "code_quality_analysis",
    "code_smell_refactoring",
    "consistency_analysis",
    "decoupling_refactoring",
    "dependency_refactoring",
    "development_bug_fix",
    "development_chore",
    "development_feature_new",
    "development_feature_update",
    "development_iac_security_patch",
    "development_poc",
    "development_security_patch",
    "development_source_security_patch",
    "function_class_reallocation",
    "library_refactoring",
    "optimization_refactoring",
    "re_engineering",
    "rewrite_cutover_readiness",
    "rewrite_parity_qa",
    "rewrite_plan",
    "rewrite_slice",
    "security_analysis",
    "structure_analysis",
    "tdd_test_development",
    "tdd_test_evaluation",
    "tdd_test_improvement",
    "test_development",
    "test_process_evaluation",
    "testing_evaluation",
    "testing_execution",
    "testing_plan",
    "testing_strategy",
)
def served_models(root: Path) -> set[str]:
    document = load_json(root / "seed" / "model-aliases.json")
    served = {str(alias).strip() for alias in document.get("served", []) if str(alias).strip()}
    if not served:
        raise ValueError("seed/model-aliases.json names no served aliases")
    return served


def load_json(path: Path) -> dict:
    with path.open(encoding="utf-8") as handle:
        return json.load(handle)


def named_agents(root: Path) -> list[dict]:
    """The `agents:` block of seed/processes/named.yaml, as declarations."""
    path = root / "seed" / "processes" / "named.yaml"
    agents: list[dict] = []
    inside = False
    for raw in path.read_text(encoding="utf-8").splitlines():
        if raw.startswith("agents:"):
            inside = True
            continue
        if inside and raw and not raw.startswith((" ", "\t")):
            inside = False
        if not inside:
            continue
        line = raw.strip()
        if not line.startswith("-"):
            continue
        key = re.search(r"\bkey:\s*([^\s,}]+)", line)
        model = re.search(r"\bmodel:\s*([^\s,}]+)", line)
        if key is None or model is None:
            continue
        agents.append(
            {
                "key": key.group(1),
                "model": model.group(1),
                "tools_call": "tools.call" in line,
                "source": "seed/processes/named.yaml",
            }
        )
    return agents


def _parse_scalar(value: str) -> str:
    return value.strip().strip("'\"")


def _parse_flow_list(value: str) -> list[str]:
    value = value.strip()
    if not (value.startswith("[") and value.endswith("]")):
        return []
    inner = value[1:-1].strip()
    if not inner:
        return []
    return [
        item.strip().strip("'\"")
        for item in inner.split(",")
        if item.strip().strip("'\"")
    ]


def process_agents(root: Path) -> list[dict]:
    """The top-level `agent:` block of each seed/processes/types/*.yaml, as declarations."""
    agents: list[dict] = []
    for path in sorted((root / "seed" / "processes" / "types").glob("*.yaml")):
        inside = False
        key = None
        model = None
        allowed: list[str] = []
        for raw in path.read_text(encoding="utf-8").splitlines():
            if not inside:
                if raw.strip() == "agent:" and not raw[:1].isspace():
                    inside = True
                continue
            stripped = raw.strip()
            if not stripped or stripped.startswith("#"):
                continue
            if not raw[:1].isspace():
                inside = False
                continue
            name, _, value = stripped.partition(":")
            if name == "key":
                key = _parse_scalar(value)
            elif name == "model":
                model = _parse_scalar(value)
            elif name == "allowed_actions":
                allowed = _parse_flow_list(value)
        if key is None:
            continue
        agents.append(
            {
                "key": key,
                "model": model,
                "allowed_actions": allowed,
                "tools_call": "tools.call" in allowed,
                "source": f"seed/processes/types/{path.name}",
            }
        )
    return agents


def declared_agents(root: Path) -> dict[str, dict]:
    declared: dict[str, dict] = {}
    roles = load_json(root / "seed" / "role-agents.json")
    for agent in roles.get("agents", []):
        declared[agent["key"]] = {
            "model": agent.get("model_ref"),
            "tools_call": "tools.call" in (agent.get("allowed_actions") or []),
            "source": "seed/role-agents.json",
        }
    for agent in named_agents(root):
        declared.setdefault(agent["key"], agent)
    for agent in process_agents(root):
        declared.setdefault(agent["key"], agent)
    return declared


def serve_route_receipt(root: Path, toolkit: str, manifest: dict) -> bool:
    """Whether a dated internal serve-route receipt exists for `toolkit` (#3286).

    The pair is the T14 live gate's shape: the served route's own `tools.call` answer (route
    serve, an engine request id, a duration and a non-empty output) and the request carrying a
    run id and a tool of the toolkit (its action or its canonical `<toolkit>.<tool_key>` name).
    """
    live = root / "docs" / "evidence" / "t14" / "live"
    if not live.is_dir():
        return False
    tools = [tool for tool in manifest.get("tools") or [] if isinstance(tool, dict)]
    allowed = {str(tool.get("action")) for tool in tools if tool.get("action")}
    allowed |= {f"{toolkit}.{tool.get('key')}" for tool in tools if tool.get("key")}
    for day in sorted(live.iterdir()):
        if not day.is_dir():
            continue
        receipt_path = day / f"14-call-{toolkit}.json"
        input_path = day / f"14-call-{toolkit}-input.json"
        if not receipt_path.is_file() or not input_path.is_file():
            continue
        try:
            receipt = load_json(receipt_path)
            request = load_json(input_path)
        except (OSError, json.JSONDecodeError):
            continue
        if not isinstance(receipt, dict) or not isinstance(request, dict):
            continue
        envelope = (
            receipt.get("route") == "serve"
            and receipt.get("action") == "tools.call"
            and isinstance(receipt.get("request_id"), str)
            and bool(receipt.get("request_id"))
            and isinstance(receipt.get("duration_ms"), int)
            and isinstance(receipt.get("output"), dict)
            and bool(receipt.get("output"))
        )
        asked = (
            isinstance(request.get("input"), dict)
            and str(request["input"].get("tool")) in allowed
            and isinstance(request["input"].get("run_id"), str)
            and bool(request["input"].get("run_id"))
        )
        if envelope and asked:
            return True
    return False


def check(root: Path) -> list[str]:
    errors: list[str] = []
    organisation = load_json(root / "seed" / "organisation.json")
    programme = load_json(root / "seed" / "programme-definition.json")
    role_agents = load_json(root / "seed" / "role-agents.json")
    grants_doc = load_json(root / "seed" / "agent-grants.json")
    dispositions = load_json(root / "seed" / "role-dispositions.json")
    served = served_models(root)
    tenant_bindings_path = root / "seed" / "tenant-tool-bindings.json"
    tenant_bindings = (
        load_json(tenant_bindings_path) if tenant_bindings_path.exists() else {}
    )

    jobs = {job["key"]: job.get("status", "") for job in organisation.get("jobs", [])}
    governance = {job["key"] for job in programme.get("jobs", [])}
    roles = dispositions.get("roles", {})
    bound_roles = dispositions.get("bound_roles", {})
    role_text = role_agents.get("role_text", {})
    grants = {grant["agent_key"]: grant for grant in grants_doc.get("grants", [])}
    declared = declared_agents(root)

    # R1 — dispositions.
    for key, status in jobs.items():
        if status == "active" and key not in roles:
            errors.append(f"R1 disposition: active role {key} has no disposition")
    for key in sorted(governance):
        if key not in roles:
            errors.append(f"R1 disposition: governance role {key} has no disposition")
    for key, row in roles.items():
        if key not in jobs and key not in governance:
            errors.append(f"R1 disposition: {key} is not a seeded role")
        if row.get("disposition") not in DISPOSITIONS:
            errors.append(
                f"R1 disposition: {key} has {row.get('disposition')!r}, "
                f"not one of {DISPOSITIONS}"
            )
        if not (row.get("reason") or "").strip():
            errors.append(f"R1 disposition: {key} has no reason")
        if row.get("disposition") == "bound" and key not in bound_roles:
            errors.append(f"R1 disposition: bound role {key} has no bound_roles entry")
    counts = Counter(row.get("disposition") for row in roles.values())
    for disposition, expected in RECORDED_COUNTS.items():
        if counts.get(disposition, 0) != expected:
            errors.append(
                f"R1 disposition: {counts.get(disposition, 0)} {disposition} roles, "
                f"the record says {expected}"
            )
    if sum(counts.values()) != sum(RECORDED_COUNTS.values()):
        errors.append(
            f"R1 disposition: {sum(counts.values())} roles, "
            f"the record says {sum(RECORDED_COUNTS.values())}"
        )

    # R2 — every tools.call declaration has a grant either in seed/agent-grants.json or in the
    # conveyor tenant's seeded tool_binding declaration (seed/tenant-tool-bindings.json).
    bound_agents = {
        agent_key
        for binding in tenant_bindings.get("bindings", [])
        for agent_key in (binding.get("agent_keys") or [])
        if isinstance(agent_key, str)
    }
    for key, agent in declared.items():
        if agent.get("tools_call") and key not in grants and key not in bound_agents:
            errors.append(
                f"R2 grant: {key} declares tools.call ({agent.get('source')}) "
                "with no seed/agent-grants.json grant or tenant tool binding"
            )

    # R3 — every grant names a declared agent, a published toolkit and existing tools.
    toolkits = {}
    for path in sorted((root / "seed" / "toolkits").glob("*.json")):
        toolkits[path.stem] = load_json(path)
    for key, grant in grants.items():
        if key not in declared:
            errors.append(f"R3 grant: {key} is not a declared agent")
        toolkit = grant.get("toolkit_key")
        ceiling = grant.get("effect_ceiling", "read")
        if ceiling not in EFFECTS:
            errors.append(f"R3 grant: {key} has unknown effect ceiling {ceiling!r}")
        manifest = toolkits.get(toolkit)
        if manifest is None:
            errors.append(f"R3 grant: {key} names toolkit {toolkit!r} with no seed manifest")
            continue
        status = manifest.get("status")
        pending_flag = grant.get("pending_live") is True
        if status != "published":
            pending_live = (
                pending_flag
                and status == "draft"
                and manifest.get("destination") == "internal"
            )
            if not pending_live:
                errors.append(
                    f"R3 grant: {key} names toolkit {toolkit}, whose manifest is "
                    f"{status!r}, not published"
                )
        elif pending_flag:
            # #3286: a published internal toolkit may still carry a pending_live grant only
            # while its dated serve-route receipt is committed and the live binding is not yet
            # recorded; the flag is removed once the live binding exists.
            transitional = manifest.get("destination") == "internal" and serve_route_receipt(
                root, toolkit, manifest
            )
            if not transitional:
                errors.append(
                    f"R3 grant: {key} is marked pending_live but toolkit {toolkit} is "
                    "published without a dated serve-route receipt"
                )
        tools = {tool.get("key") for tool in manifest.get("tools", [])}
        expected = grant.get("expected_tools") or []
        if not expected:
            errors.append(f"R3 grant: {key} declares no expected_tools")
        for tool in expected:
            if tool not in tools:
                errors.append(f"R3 grant: {key} expects {tool!r}, absent from toolkit {toolkit}")

    # The grant subject the P1 decision recorded must be the grant the repo ships.
    subject = dispositions.get("grant_subject", {})
    shipped = grants.get(subject.get("agent_key"))
    if shipped is None:
        errors.append("R1/R3 grant_subject: the decision names no shipped grant")
    else:
        if subject.get("toolkit") != shipped.get("toolkit_key"):
            errors.append(
                f"R1/R3 grant_subject: the decision names {subject.get('toolkit')!r}, "
                f"the declaration ships {shipped.get('toolkit_key')!r}"
            )
        if sorted(subject.get("tools") or []) != sorted(shipped.get("expected_tools") or []):
            errors.append("R1/R3 grant_subject: the decision's tools differ from the declaration")

    # R4 — every bound role's agents carry role text.
    for role, agents in bound_roles.items():
        if roles.get(role, {}).get("disposition") != "bound":
            errors.append(f"R4 role text: {role} has a bound_roles entry but is not bound")
        for key in agents:
            if key not in role_text:
                errors.append(f"R4 role text: bound role {role}'s agent {key} carries none")

    # R5 — declared models.
    for key, agent in declared.items():
        model = (agent.get("model") or "").strip()
        if not model:
            errors.append(f"R5 model: {key} names none ({agent.get('source')})")
        elif model not in served:
            errors.append(
                f"R5 model: {key} names {model}, which is not in seed/model-aliases.json's served set"
            )

    # R6 — the engineering process agents hold the published coding toolkit.
    coding = toolkits.get("coding")
    coding_keys: list[str] = []
    if coding is None:
        errors.append("R6 coding grant: seed/toolkits/coding.json is missing")
    else:
        if coding.get("status") != "published":
            errors.append(
                f"R6 coding grant: coding toolkit manifest is {coding.get('status')!r}, "
                "not published"
            )
        coding_keys = sorted(
            tool["key"] for tool in coding.get("tools", []) if tool.get("key")
        )
    for key in CODING_AGENTS:
        agent = declared.get(key)
        if agent is None:
            errors.append(f"R6 coding grant: process agent {key} is not declared")
            continue
        if not agent.get("tools_call"):
            errors.append(
                f"R6 coding grant: {key} does not declare tools.call ({agent.get('source')})"
            )
        grant = grants.get(key)
        if grant is None:
            errors.append(f"R6 coding grant: {key} has no seed/agent-grants.json grant")
            continue
        if grant.get("toolkit_key") != "coding":
            errors.append(
                f"R6 coding grant: {key} grant names toolkit "
                f"{grant.get('toolkit_key')!r}, not coding"
            )
        if grant.get("effect_ceiling") != "write":
            errors.append(
                f"R6 coding grant: {key} grant ceiling is "
                f"{grant.get('effect_ceiling')!r}, not write"
            )
        if coding is not None:
            declared_tools = sorted(grant.get("expected_tools") or [])
            if declared_tools != coding_keys:
                errors.append(
                    f"R6 coding grant: {key} expects {declared_tools}, the coding manifest "
                    f"publishes {coding_keys}"
                )

    # R7 — every conversational role offers surfaces.show under a seeded read grant and grants
    # every allowed action (except the broker-only tools.call) at a known ceiling.
    role_agents_by_key = {
        agent["key"]: agent for agent in role_agents.get("agents", []) if agent.get("key")
    }
    conversational_checked = 0
    for job in organisation.get("jobs", []):
        definition = job.get("definition") or {}
        if job.get("status") != "active":
            continue
        key = job.get("key")
        role_agent = role_agents_by_key.get(key)
        allowed = (role_agent or {}).get("allowed_actions") or []
        if not allowed:
            continue
        conversational_checked += 1
        if "surfaces.show" not in allowed:
            errors.append(
                f"R7 conversational grants: {key} role agent does not declare surfaces.show "
                "in allowed_actions"
            )
        job_grants = definition.get("grants") or []
        enabled: dict[str, str] = {}
        for grant in job_grants:
            op = grant.get("op") if isinstance(grant, dict) else None
            ceiling = grant.get("max_side_effect") if isinstance(grant, dict) else None
            if not isinstance(op, str) or "." not in op:
                errors.append(
                    f"R7 conversational grants: {key} has a grant without an <op> name: {grant}"
                )
                continue
            if ceiling not in EFFECTS:
                errors.append(
                    f"R7 conversational grants: {key} grant {op} has unknown ceiling "
                    f"{ceiling!r}"
                )
                continue
            if grant.get("enabled") is not False:
                enabled.setdefault(op, ceiling)
        surface_ceiling = enabled.get("surfaces.show")
        if surface_ceiling is None:
            errors.append(
                f"R7 conversational grants: {key} has no enabled seeded grant covering "
                "surfaces.show"
            )
        elif surface_ceiling != "read":
            errors.append(
                f"R7 conversational grants: {key} surfaces.show grant ceiling is "
                f"{surface_ceiling!r}, not read"
            )
        for action in allowed:
            if action == "tools.call":
                continue
            if action not in enabled:
                errors.append(
                    f"R7 conversational grants: {key} allowed action {action} has no enabled "
                    "seeded grant"
                )
    if conversational_checked == 0:
        errors.append(
            "R7 conversational grants: no active role agent with allowed_actions was checked"
        )

    # R8 — the manager role agents declare the definition meeting types they convene, drawn
    # from seed/definition-panel.json's meeting-type vocabulary.
    panel = load_json(root / "seed" / "definition-panel.json")
    meeting_types = set((panel.get("meeting_types") or {}).keys())
    if not meeting_types:
        errors.append("R8 convener: seed/definition-panel.json declares no meeting_types")
    declared_agents_map = {
        agent["key"]: agent for agent in role_agents.get("agents", []) if agent.get("key")
    }
    for role, meeting_type in sorted(
        {"programme_manager": "programme_definition", "project_manager": "project_definition"}.items()
    ):
        agent = declared_agents_map.get(role)
        if agent is None:
            errors.append(f"R8 convener: role agent {role} is not declared")
            continue
        raw = agent.get("convener_meeting_types")
        types = [raw] if isinstance(raw, str) else raw
        if not isinstance(types, list) or not types or not all(
            isinstance(kind, str) and kind.strip() for kind in types
        ):
            errors.append(
                f"R8 convener: {role} declares no non-empty convener_meeting_types list"
            )
            continue
        if meeting_type not in [kind.strip() for kind in types]:
            errors.append(
                f"R8 convener: {role} does not declare the convener right {meeting_type!r}"
            )
    for role, agent in sorted(declared_agents_map.items()):
        raw = agent.get("convener_meeting_types")
        if raw is None:
            continue
        types = [raw] if isinstance(raw, str) else raw
        if not isinstance(types, list):
            errors.append(f"R8 convener: {role} convener_meeting_types is not a list")
            continue
        if not types:
            errors.append(f"R8 convener: {role} declares an empty convener_meeting_types")
        for kind in types:
            if not isinstance(kind, str) or kind.strip() not in meeting_types:
                errors.append(
                    f"R8 convener: {role} names {kind!r}, not a definition meeting type "
                    f"({sorted(meeting_types)})"
                )

    # #3061: the duplication report writer is report-only: it never calls coding tools, and its
    # grant must not reach the full terminal result (jobs_get) or report artifact (jobs_artifacts).
    writer = declared.get("code_duplication_analysis")
    if writer is not None and writer.get("tools_call"):
        errors.append(
            "R6 coding grant: code_duplication_analysis is a report-only writer and must not "
            "declare tools.call"
        )
    writer_grant = grants.get("code_duplication_analysis")
    if writer_grant is not None:
        forbidden = sorted(
            {"jobs_get", "jobs_artifacts"}
            & set(writer_grant.get("expected_tools") or [])
        )
        if forbidden:
            errors.append(
                "R6 coding grant: code_duplication_analysis grant must not reach "
                f"{forbidden}"
            )

    return errors


def fixture(root: Path) -> Path:
    """A minimal copy of the seed surface the rules read, in a fresh directory."""
    copy = root / "seed"
    (copy / "processes").mkdir(parents=True)
    (copy / "toolkits").mkdir()
    for name in (
        "organisation.json",
        "programme-definition.json",
        "role-agents.json",
        "agent-grants.json",
        "role-dispositions.json",
        "model-aliases.json",
        "definition-panel.json",
        "tenant-tool-bindings.json",
    ):
        shutil.copyfile(ROOT / "seed" / name, copy / name)
    shutil.copyfile(ROOT / "seed" / "processes" / "named.yaml", copy / "processes" / "named.yaml")
    shutil.copytree(ROOT / "seed" / "processes" / "types", copy / "processes" / "types")
    for path in sorted((ROOT / "seed" / "toolkits").glob("*.json")):
        shutil.copyfile(path, copy / "toolkits" / path.name)
    live = ROOT / "docs" / "evidence" / "t14" / "live"
    if live.is_dir():
        shutil.copytree(live, root / "docs" / "evidence" / "t14" / "live")
    return root


def self_test() -> int:
    plain = (
        "allowed_actions: [documents.compose, documents.get, documents.list, "
        "cards.get, cards.comment]"
    )
    with_tools = plain[:-1] + ", verify.command, tools.call]"

    def conversational_grants(doc: dict) -> list[dict]:
        job = next(
            job
            for job in doc["jobs"]
            if job["key"] == "programme_manager" and job.get("status") == "active"
        )
        return job["definition"]["grants"]

    def drop_surface_grant(doc: dict) -> None:
        grants = conversational_grants(doc)
        grants[:] = [grant for grant in grants if grant.get("op") != "surfaces.show"]

    def widen_surface_grant(doc: dict) -> None:
        grant = next(
            grant for grant in conversational_grants(doc) if grant.get("op") == "surfaces.show"
        )
        grant["max_side_effect"] = "write"

    def drop_surface_action(doc: dict) -> None:
        agent = next(agent for agent in doc["agents"] if agent["key"] == "programme_manager")
        agent["allowed_actions"][:] = [
            action for action in agent["allowed_actions"] if action != "surfaces.show"
        ]

    def drop_delivery_grant(doc: dict) -> None:
        job = next(
            job
            for job in doc["jobs"]
            if job["key"] == "backend_engineer" and job.get("status") == "active"
        )
        job["definition"]["executor_kind"] = "delivery"
        grants = job["definition"]["grants"]
        grants[:] = [grant for grant in grants if grant.get("op") != "cards.comment"]

    cases = [
        (
            "R1 disposition",
            "role-dispositions.json",
            "json",
            lambda doc: doc["roles"].pop("pm"),
        ),
        (
            "R2 grant",
            "role-agents.json",
            "json",
            lambda doc: doc["agents"].append(
                {
                    "key": "pm_agent",
                    "capability": "project_management",
                    "model_ref": "router/medium",
                    "allowed_actions": ["tools.call"],
                }
            ),
        ),
        (
            "R2 grant",
            "processes/types/architecture_baseline_harvest.yaml",
            "text",
            lambda text: text.replace(plain, with_tools, 1),
        ),
        (
            "R3 grant",
            "toolkits/ops.json",
            "json",
            lambda doc: doc.update({"status": "draft"}),
        ),
        (
            "R3 grant",
            "agent-grants.json",
            "json",
            lambda doc: next(
                grant for grant in doc["grants"] if grant["agent_key"] == "sre"
            ).update({"pending_live": True, "toolkit_key": "coding"}),
        ),
        (
            "R4 role text",
            "role-agents.json",
            "json",
            lambda doc: doc["role_text"].pop("cap.kanban_coach.handle_error.v2"),
        ),
        (
            "R5 model",
            "role-agents.json",
            "json",
            lambda doc: doc["agents"][0].update({"model_ref": "unserved-alias"}),
        ),
        (
            "R6 coding grant",
            "processes/types/development_bug_fix.yaml",
            "text",
            lambda text: text.replace(with_tools, plain, 1),
        ),
        (
            "R6 coding grant",
            "agent-grants.json",
            "json",
            lambda doc: next(
                grant for grant in doc["grants"] if grant["agent_key"] == "rewrite_slice"
            ).update({"effect_ceiling": "read"}),
        ),
        (
            "R6 coding grant",
            "agent-grants.json",
            "json",
            lambda doc: next(
                grant for grant in doc["grants"] if grant["agent_key"] == "rewrite_slice"
            ).update({"expected_tools": ["jobs_create"]}),
        ),
        (
            "R7 conversational grants",
            "organisation.json",
            "json",
            drop_surface_grant,
        ),
        (
            "R7 conversational grants",
            "organisation.json",
            "json",
            widen_surface_grant,
        ),
        (
            "R7 conversational grants",
            "role-agents.json",
            "json",
            drop_surface_action,
        ),
        (
            "R7 conversational grants",
            "organisation.json",
            "json",
            drop_delivery_grant,
        ),
        (
            "R8 convener",
            "role-agents.json",
            "json",
            lambda doc: next(
                agent for agent in doc["agents"] if agent["key"] == "project_manager"
            ).pop("convener_meeting_types"),
        ),
        (
            "R8 convener",
            "role-agents.json",
            "json",
            lambda doc: next(
                agent for agent in doc["agents"] if agent["key"] == "programme_manager"
            )["convener_meeting_types"].append("invented_meeting"),
        ),
    ]
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="agent-wiring-selftest.") as tmp:
        base = fixture(Path(tmp) / "green")
        green = check(base)
        if green:
            failures.append(f"self-test: the fixture tree is red: {green}")
        for index, (rule, name, kind, mutate) in enumerate(cases):
            case_root = Path(tmp) / f"case-{index}-{rule.split()[0].lower()}"
            shutil.copytree(base, case_root)
            path = case_root / "seed" / name
            if kind == "delete":
                if not path.is_file():
                    failures.append(f"self-test: {rule} fixture cannot delete missing {name}")
                    continue
                path.unlink()
            elif kind == "json":
                doc = load_json(path)
                mutate(doc)
                path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
            else:
                original = path.read_text(encoding="utf-8")
                changed = mutate(original)
                if changed == original:
                    failures.append(
                        f"self-test: {rule} fixture mutation changed nothing in {name}"
                    )
                    continue
                path.write_text(changed, encoding="utf-8")
            red = check(case_root)
            if not any(error.startswith(rule) for error in red):
                failures.append(f"self-test: {rule} stayed green on its forbidden fixture: {red}")
        # #3286/#3436: a pending_live grant on a published internal toolkit is allowed only
        # while its dated serve-route receipt is committed. The armed tree carries no
        # pending_live grant, so the receipt-deleted fixture marks media_producer pending_live
        # in the copy and removes the receipt; the check must refuse it.
        transitional = Path(tmp) / "case-r3-receipt-deleted"
        shutil.copytree(base, transitional)
        grants_path = transitional / "seed" / "agent-grants.json"
        grants_doc = load_json(grants_path)
        next(
            grant
            for grant in grants_doc["grants"]
            if grant["agent_key"] == "media_producer"
        )["pending_live"] = True
        grants_path.write_text(json.dumps(grants_doc, indent=2) + "\n", encoding="utf-8")
        receipt = (
            transitional
            / "docs"
            / "evidence"
            / "t14"
            / "live"
            / "2026-12-21"
            / "14-call-media_production.json"
        )
        if not receipt.is_file():
            failures.append(
                "self-test: R3 grant fixture cannot delete the missing media_production receipt"
            )
        else:
            receipt.unlink()
            red = check(transitional)
            if not any(error.startswith("R3 grant") for error in red):
                failures.append(
                    "self-test: R3 grant stayed green on its receipt-deleted pending_live "
                    f"fixture: {red}"
                )
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"OK: self-test — {len(cases) + 1} forbidden fixtures red, the tree green")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return self_test()
    errors = check(ROOT)
    if errors:
        for error in errors:
            print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print("OK: the agent wiring is decided, granted and prompted")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
