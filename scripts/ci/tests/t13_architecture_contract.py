#!/usr/bin/env python3
"""T13 WP0 (conveyor#4073, wp:f3bca681) — the tool platform's architecture contract and baseline.

@verify=T13.WP0.1 — AS-25 and AS-27 declare exactly the registered actions, each with its effect
@verify=T13.WP0.2 — the live record approves a contract and a scope baseline for T13's work packages

T13.WP0.1 is offline and proves itself on two mutations. T13.WP0.2 judges the live record, so no
offline run includes it. Save three reads with the operator CLI (input {"project_id": "<T13>"}):

    t13_architecture_contract.py T13.WP0.2 <baselines.list> <architecture.contracts_list> <wbs.list>
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SERVICES = ROOT / "docs/plans/architecture/services"
CONTRACTS = {
    "AS-25-tool-estate-and-broker.md": ("tools", "toolkits", "tool_bindings", "tool_calls"),
    "AS-27-credentials-and-endpoints.md": ("secrets", "service_endpoint"),
}
REQUIREMENTS = ("CON-07", "CON-08", "RQ-07")
ATTRIBUTE = re.compile(r"#\[(?:crate::)?action\((.*?)\n\s*\)\]", re.S)
#: The three calls that act for a bound tool are registered by hand, without the attribute: their
#: effect is the bound tool's, checked against the binding's ceiling at call time.
FORWARDED = "the bound tool's own"
TABLE = "| Effect | Actions |"


def declared(text: str) -> dict[str, str]:
    family: dict[str, str] = {}
    assert text.count(TABLE) == 1, "the contract must carry exactly one effect table"
    for line in text.split(TABLE, 1)[1].splitlines()[2:]:
        if not line.startswith("|"):
            break
        effect, actions = (cell.strip().strip("`") for cell in line.strip("|").split("|"))
        for name in re.findall(r"`([^`]+)`", "`" + actions + "`"):
            assert name not in family, f"{name} is listed twice"
            family[name] = effect
    return family


def registered(source: str, served: list[str], prefixes: tuple[str, ...]) -> dict[str, str]:
    effects = {}
    for body in ATTRIBUTE.findall(source):
        name = re.search(r'name\s*=\s*"([^"]+)"', body)
        effect = re.search(r'effect\s*=\s*"([^"]+)"', body)
        if name and effect:
            effects[name[1]] = effect[1]
    return {n: effects.get(n, FORWARDED) for n in served if n.split(".")[0] in prefixes}


def differences(contract: dict[str, str], real: dict[str, str]) -> list[str]:
    return [
        f"{name}: the contract says {contract.get(name, 'nothing')}, the source says {real.get(name, 'nothing')}"
        for name in sorted(contract.keys() | real.keys())
        if contract.get(name) != real.get(name)
    ]


def offline() -> list[str]:
    source = "\n".join(p.read_text(encoding="utf-8") for p in sorted((ROOT / "crates/actions/src").rglob("*.rs")))
    served = json.loads((ROOT / "docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"]
    errors = []
    for name, prefixes in CONTRACTS.items():
        contract = declared((SERVICES / name).read_text(encoding="utf-8"))
        real = registered(source, served, prefixes)
        first = next(iter(contract))
        dropped = {k: v for k, v in contract.items() if k != first}
        assert differences(dropped, real), f"{name}: a dropped action was not noticed"
        assert differences({**contract, first: "none"}, real), f"{name}: a wrong effect was not noticed"
        errors += [f"{name}: {line}" for line in differences(contract, real)]
    return errors


def live(paths: list[str]) -> list[str]:
    baselines, contracts, wbs = (json.loads(Path(p).read_text(encoding="utf-8"))["items"] for p in paths)
    errors = []
    packages = {row["id"]: row["title"] for row in wbs if row["kind"] == "work_package"}
    if not packages:
        errors.append("the WBS carries no work package")
    scope = [b for b in baselines if b["kind"] == "scope" and b.get("approved_by")]
    if scope:
        latest = max(scope, key=lambda row: row["taken_at"])
        frozen = json.dumps(latest["snapshot"])
        errors += [
            f"scope baseline {latest['id']} of {latest['taken_at'][:10]} lacks {title}"
            for key, title in sorted(packages.items())
            if key not in frozen
        ]
    else:
        errors.append("no approved scope baseline")
    approved = [c for c in contracts if c["status"] == "live" and c.get("approved_at")]
    # An older contract's body is prose and a newer one's an object, so both are read as text.
    if not any(all(name in json.dumps(c.get("body")) for name in REQUIREMENTS) for c in approved):
        errors.append(f"no approved contract names {', '.join(REQUIREMENTS)}")
    return errors


def main(argv: list[str]) -> int:
    if argv in ([], ["T13.WP0.1"]):
        scenario, errors = "T13.WP0.1", offline()
    elif argv[:1] == ["T13.WP0.2"] and len(argv) == 4:
        scenario, errors = "T13.WP0.2", live(argv[1:])
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for error in errors:
        print(f"FAIL: {scenario} {error}")
    if not errors:
        print(f"ok: {scenario}")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
