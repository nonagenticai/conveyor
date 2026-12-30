#!/usr/bin/env bash
# T7 WP0 (conveyor#4125, wp:ee8087e1) — the Operations architecture contract and scope baseline.
#
# @verify=t7-wp0.3 — the live scope baseline is approved and contains every T7 work package, and a live delivery contract is approved
#
# Scenarios t7-wp0.1 and t7-wp0.2 are proved by running the engine, in crates/actions/tests/ops.rs:
#   the_running_registry_matches_the_operations_contract
#   the_incident_lifecycle_writes_only_the_contract_tables
# The two -text checks here only compare text (contract, source, actions.json, migrations). They
# are fast supporting guards, not proof: a docs-only change does not select the Rust tests.
#
# t7-wp0.3 judges the live record, so it is never part of the offline run. Save the three reads
# with the operator CLI, then run it:
#   baselines.list, architecture.contracts_list, wbs.list   (input {"project_id": "<T7 id>"})
#   bash scripts/ci/tests/t7_architecture_contract.sh t7-wp0.3 <baselines> <contracts> <wbs>
#
# Usage: bash scripts/ci/tests/t7_architecture_contract.sh [t7-wp0.1-text|t7-wp0.2-text]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - "$@" <<'PY'
import json
import re
import sys
from pathlib import Path

DOC = Path("docs/plans/architecture/services/AS-30-operations.md")
SRC = Path("crates/actions/src/ops")
ACTIONS = Path("docs/design/data/actions.json")
ATTRIBUTE = re.compile(r"#\[(?:crate::)?action\((.*?)\n\)\]", re.S)
SQL_TABLE = re.compile(r"\b(?:FROM|JOIN|INTO|UPDATE)\s+([a-z_][a-z0-9_]*)\b")


def table(text, header):
    """The body rows of the one markdown table whose header row is `header`."""
    if text.count(header) != 1:
        raise SystemExit(f"FAIL: {DOC} must carry exactly one table headed {header!r}")
    rows = []
    for line in text.split(header, 1)[1].splitlines()[2:]:
        if not line.startswith("|"):
            break
        rows.append([cell.strip() for cell in line.strip("|").split("|")])
    return rows


def source():
    return "\n".join(p.read_text(encoding="utf-8") for p in sorted(SRC.glob("*.rs")))


def registered(code):
    family = {}
    for body in ATTRIBUTE.findall(code):
        name = re.search(r'name\s*=\s*"([^"]+)"', body).group(1)
        if name.startswith("ops."):
            family[name] = re.search(r'effect\s*=\s*"([^"]+)"', body).group(1)
    return family


def contract_effects(text):
    family = {}
    for effect, actions in table(text, "| Effect | Actions |"):
        for name in re.findall(r"`([^`]+)`", actions):
            if name in family:
                raise SystemExit(f"FAIL: {name} is listed twice in the effect table")
            family[name] = effect
    return family


def effect_errors(text, code):
    declared, real = contract_effects(text), registered(code)
    if not real:
        return ["no ops.* action was found in the source"]
    errors = [f"{n} is registered but not in the contract" for n in sorted(real.keys() - declared.keys())]
    errors += [f"{n} is in the contract but not registered" for n in sorted(declared.keys() - real.keys())]
    errors += [
        f"{n} is {real[n]} in the source and {declared[n]} in the contract"
        for n in sorted(real.keys() & declared.keys())
        if real[n] != declared[n]
    ]
    return errors


def data_errors(text, code, migrations):
    declared = {re.sub("`", "", row[0]) for row in table(text, "| Table | Use |")}
    created = set(re.findall(r"CREATE TABLE (?:IF NOT EXISTS )?(?:public\.)?([a-z_0-9]+)", migrations))
    code = "\n".join(l for l in code.splitlines() if not l.lstrip().startswith("//"))
    used = set(SQL_TABLE.findall(code))
    if not used:
        return ["no SQL table was found in the family's source"]
    errors = [f"the source uses {t}, which the contract does not declare" for t in sorted(used - declared)]
    errors += [f"the contract declares {t}, which no migration creates" for t in sorted(declared - created)]
    return errors


def control(label, errors, needle):
    if not any(needle in e for e in errors):
        raise SystemExit(f"FAIL: control: {label} was not refused")


def finish(identifier, errors, message):
    for e in errors:
        print(f"FAIL: {identifier} {e}")
    if errors:
        raise SystemExit(1)
    print(f"ok: {identifier} {message}")


def wp01():
    text, code = DOC.read_text(encoding="utf-8"), source()
    control("a dropped action", effect_errors(text.replace("`ops.k8s_pods`, `ops.metrics`", "`ops.metrics`"), code),
            "ops.k8s_pods is registered but not in the contract")
    control("a softened effect", effect_errors(text, re.sub(
        r'(name = "ops\.k8s_restart".*?effect = )"destructive"', r'\1"write"', code, count=1, flags=re.S)),
        "ops.k8s_restart is write in the source")
    errors = effect_errors(text, code)
    published = {a for a in json.loads(ACTIONS.read_text(encoding="utf-8"))["actions"] if a.startswith("ops.")}
    if published != set(registered(code)):
        errors.append(f"actions.json and the source differ: {sorted(published ^ set(registered(code)))}")
    finish("t7-wp0.1-text", errors, f"the contract, the source and actions.json agree on {len(published)} ops.* actions and their effects")


def wp02():
    text, code = DOC.read_text(encoding="utf-8"), source()
    migrations = "\n".join(p.read_text(encoding="utf-8") for p in sorted(Path("migrations").glob("*.sql")))
    control("an undeclared table", data_errors(text, code + '\n"SELECT 1 FROM shadow_store"', migrations), "shadow_store")
    control("an uncreated table", data_errors(text.replace("| `card` |", "| `no_such_table` |"), code, migrations), "no_such_table")
    finish("t7-wp0.2-text", data_errors(text, code, migrations), "every table the family uses is declared and created by a migration")


def wp03(paths):
    if len(paths) != 3:
        raise SystemExit("t7-wp0.3 needs <baselines.json> <contracts.json> <wbs.json>")
    docs = [json.loads(Path(p).read_text(encoding="utf-8")) for p in paths]
    baselines, contracts, wbs = [d if isinstance(d, list) else d["items"] for d in docs]
    packages = {w["id"]: w["title"] for w in wbs if w["kind"] == "work_package"}
    errors = [] if packages else ["the WBS carries no work package"]
    scope = [b for b in baselines if b["kind"] == "scope" and b.get("approved_by")]
    if not scope:
        errors.append("no approved scope baseline")
    else:
        latest = max(scope, key=lambda b: b["taken_at"])
        if latest["approved_by"] == latest["taken_by"]:
            errors.append("the scope baseline was approved by the person who took it")
        frozen = json.dumps(latest["snapshot"])
        errors += [f"scope baseline {latest['id']} ({latest['taken_at']}) lacks {i} {t}"
                   for i, t in sorted(packages.items()) if i not in frozen]
    if not any(c["kind"] == "delivery_contract" and c["status"] == "live" and c.get("approved_at") for c in contracts):
        errors.append("no live approved delivery contract")
    finish("t7-wp0.3", errors, f"the approved scope baseline contains all {len(packages)} work packages")


args = sys.argv[1:]
if not args:
    wp01()
    wp02()
elif args == ["t7-wp0.1-text"]:
    wp01()
elif args == ["t7-wp0.2-text"]:
    wp02()
elif args[0] == "t7-wp0.3":
    wp03(args[1:])
else:
    print(f"t7_architecture_contract: unknown scenario: {args[0]}", file=sys.stderr)
    raise SystemExit(2)
PY
