#!/usr/bin/env python3
"""conveyor#1921 P4 — the agent-layer wiring report and its repository gate.

AGWIRE.4.1: this check is red on each forbidden state and green on the unit's tree. The rules
are the issue's four plus the two invariants the P1 decision recorded:

  R1 dispositions — every `status: active` job in `seed/organisation.json` and every programme
     governance job in `seed/programme-definition.json` carries exactly one disposition in
     `seed/role-dispositions.json`; every disposition names a seeded role; the recorded
     3 bound / 4 governance-only / 19 standby counts hold; `grant_subject` agrees with
     `seed/agent-grants.json`; and every bound role has a `bound_roles` entry.
  R2 grants — every agent that declares `tools.call` (an `agents[]` entry of
     `seed/role-agents.json`, or an agent line of `seed/processes/named.yaml`) has a grant in
     `seed/agent-grants.json`.
  R3 grant targets — every grant names a declared agent, a seeded toolkit whose `status` is
     `published`, a known effect ceiling, and expected tool keys that exist in that toolkit's
     manifest.
  R4 role text — every bound role's `bound_roles` agents carry `role_text` (ADR 0028).
  R5 models — every declared agent names a non-empty model/model_ref and not the alias #1704
     proved the router does not serve (`claude-sonnet-5-5`). This is an offline check: it cannot
     enumerate the router's served set, and it states that limit rather than pretending.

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
RECORDED_COUNTS = {"bound": 3, "governance-only": 4, "standby": 19}
UNSERVED_MODELS = {
    # #1704: the router does not serve this alias.
    "claude-sonnet-5-5",
    # Measured 2026-12-09 on #1921 P3: the first router/medium call was refused
    # `404 configuration`; the router's providers.yaml serves local-llm (and the tier-* aliases
    # that map to it) and has no `router/medium` alias.
    "router/medium",
}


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
    return declared


def check(root: Path) -> list[str]:
    errors: list[str] = []
    organisation = load_json(root / "seed" / "organisation.json")
    programme = load_json(root / "seed" / "programme-definition.json")
    role_agents = load_json(root / "seed" / "role-agents.json")
    grants_doc = load_json(root / "seed" / "agent-grants.json")
    dispositions = load_json(root / "seed" / "role-dispositions.json")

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

    # R2 — every tools.call declaration has a grant.
    for key, agent in declared.items():
        if agent.get("tools_call") and key not in grants:
            errors.append(
                f"R2 grant: {key} declares tools.call ({agent.get('source')}) "
                "with no seed/agent-grants.json grant"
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
        if manifest.get("status") != "published":
            errors.append(
                f"R3 grant: {key} names toolkit {toolkit}, whose manifest is "
                f"{manifest.get('status')!r}, not published"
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
        elif model in UNSERVED_MODELS:
            errors.append(
                f"R5 model: {key} names {model}, which #1704 proved the router does not serve"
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
    ):
        shutil.copyfile(ROOT / "seed" / name, copy / name)
    shutil.copyfile(ROOT / "seed" / "processes" / "named.yaml", copy / "processes" / "named.yaml")
    for path in sorted((ROOT / "seed" / "toolkits").glob("*.json")):
        shutil.copyfile(path, copy / "toolkits" / path.name)
    return root


def self_test() -> int:
    cases = [
        (
            "R1 disposition",
            "role-dispositions.json",
            lambda doc: doc["roles"].pop("pm"),
        ),
        (
            "R2 grant",
            "role-agents.json",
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
            "R3 grant",
            "toolkits/ops.json",
            lambda doc: doc.update({"status": "draft"}),
        ),
        (
            "R4 role text",
            "role-agents.json",
            lambda doc: doc["role_text"].pop("cap.kanban_coach.handle_error.v2"),
        ),
        (
            "R5 model",
            "role-agents.json",
            lambda doc: doc["agents"][0].update({"model_ref": "claude-sonnet-5-5"}),
        ),
    ]
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="agent-wiring-selftest.") as tmp:
        base = fixture(Path(tmp) / "green")
        green = check(base)
        if green:
            failures.append(f"self-test: the fixture tree is red: {green}")
        for rule, name, mutate in cases:
            case_root = Path(tmp) / f"case-{rule.split()[0].lower()}"
            shutil.copytree(base, case_root)
            path = case_root / "seed" / name
            doc = load_json(path)
            mutate(doc)
            path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
            red = check(case_root)
            if not any(error.startswith(rule) for error in red):
                failures.append(f"self-test: {rule} stayed green on its forbidden fixture: {red}")
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"OK: self-test — {len(cases)} rules red on their fixtures, the tree green")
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
