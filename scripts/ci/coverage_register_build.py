#!/usr/bin/env python3
"""Build the M5T coverage register from the legacy snapshot and the owner rules (#2474).

    python3 -I scripts/ci/coverage_register_build.py [--units units.json] [--out register.json]

Reads ``docs/plans/merqi/M5T/legacy-source.json``, ``coverage-rules.json``, the three M1
registers and the units map, then writes the register JSON and its Markdown summary.
Prints counts per row kind and every row without an owner; exits 1 if any row is unmatched.

The rules file carries symbolic unit keys (``{"kind": "unit", "unit": "U1"}``) which are
resolved here from the units map (``{"U1": 2480, ...}``) to the gate's issue owner form.
An unresolved key, or a unit mapped to a non-positive issue, leaves the row unmatched.
"""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SNAPSHOT = ROOT / "docs/plans/merqi/M5T/legacy-source.json"
RULES = ROOT / "docs/plans/merqi/M5T/coverage-rules.json"
DEFAULT_OUT = ROOT / "docs/plans/merqi/M5T/coverage-register.json"
DEFAULT_UNITS = ROOT / "docs/plans/merqi/M5T/coverage-units.example.json"
M1_FILES = {
    "procedure-inventory": ROOT / "docs/plans/merqi/M1/procedure-inventory.md",
    "disposition-register": ROOT / "docs/plans/merqi/M1/disposition-register.md",
    "drop-register": ROOT / "docs/plans/merqi/M1/drop-register.md",
}
SCHEMA = "merqi.coverage-register/1"
RULES_SCHEMA = "merqi.coverage-rules/1"
TABLE_ID = re.compile(r"^\|\s*([A-Z][A-Z0-9-]*[0-9])\s*\|")
TYPE_ROW = re.compile(r"project type `([^`]+)`")
STAGE_ROW = re.compile(r"stage `([^`]+)` in `([^`]+)`")
KIND_ORDER = ["type", "stage", "client", "route", "ui", "qa", "variant"]


def fail(message):
    print(message, file=sys.stderr)
    return 2


def load_json(path):
    try:
        return json.loads(path.read_text())
    except FileNotFoundError:
        raise SystemExit(f"missing {path}")
    except json.JSONDecodeError as error:
        raise SystemExit(f"{path} is not JSON: {error}")


def table_ids(path):
    """The first column id of every data row in a Markdown table (the gate's rule)."""
    return [match.group(1) for match in
            (TABLE_ID.match(line) for line in path.read_text().splitlines()) if match]


def procedure_refs():
    """Map the M1 PR-P ids to the type and (type, stage) definitions they describe."""
    types, stages = {}, {}
    for line in M1_FILES["procedure-inventory"].read_text().splitlines():
        if not line.startswith("| PR-"):
            continue
        row_id = TABLE_ID.match(line).group(1)
        type_match = TYPE_ROW.search(line)
        if type_match:
            types[type_match.group(1)] = row_id
            continue
        stage_match = STAGE_ROW.search(line)
        if stage_match:
            stages[(stage_match.group(2), stage_match.group(1))] = row_id
    return types, stages


def rel(path):
    try:
        return path.relative_to(ROOT).as_posix()
    except ValueError:
        return path.as_posix()


class Resolver:
    def __init__(self, units):
        self.units = units

    def resolve(self, spec):
        """Return (gate-form owner or None, reason when unmatched)."""
        if not isinstance(spec, dict):
            return None, "no owner rule"
        kind = spec.get("kind")
        if kind == "issue":
            issue = spec.get("issue")
            if isinstance(issue, int) and not isinstance(issue, bool) and issue > 0:
                return {"kind": "issue", "issue": issue}, None
            return None, f"bad issue {issue!r}"
        if kind == "drop":
            dr = spec.get("dr")
            if isinstance(dr, str) and re.fullmatch(r"DR-\d+", dr):
                return {"kind": "drop", "dr": dr}, None
            return None, f"bad drop {dr!r}"
        if kind == "unit":
            key = spec.get("unit")
            if key not in self.units:
                return None, f"unresolved unit key {key!r}"
            value = self.units[key]
            if isinstance(value, int) and not isinstance(value, bool) and value > 0:
                return {"kind": "issue", "issue": value}, None
            return None, f"unit {key} has no assigned issue (mapped to {value!r})"
        return None, f"unknown owner kind {kind!r}"


def first_match(rules, value):
    for rule in rules:
        if re.search(rule["match"], value):
            return rule
    return None


def owner_from_entry(resolver, entry):
    if entry is None:
        return None, None, "no owner rule"
    owner, reason = resolver.resolve(entry.get("owner"))
    return owner, entry.get("note", ""), reason


def build(snapshot, rules, units):
    resolver = Resolver(units)
    m1_types, m1_stages = procedure_refs()
    rows, unmatched = [], []

    def add(kind, row_id, source_ref, owner_spec, note="", m1_refs=None):
        owner, reason = resolver.resolve(owner_spec)
        row = {
            "id": row_id,
            "kind": kind,
            "source_ref": source_ref,
            "m1_refs": m1_refs or [],
            "owner": owner,
            "note": note,
        }
        rows.append(row)
        if owner is None:
            unmatched.append((row_id, reason))

    # Types: one row per project type, family owner, M1 type id cited.
    for project_type in snapshot["project_types"]:
        code = project_type["code"]
        rule = first_match(rules["type_rules"], code)
        if rule is None:
            add("type", f"type|{code}", f"{rel(SNAPSHOT)}#project_types/{code}", None,
                "no type family rule")
            continue
        ref = m1_types.get(code)
        if ref is None:
            add("type", f"type|{code}", f"{rel(SNAPSHOT)}#project_types/{code}",
                rule["owner"], rule.get("note", ""))
            unmatched.append((f"type|{code}", "no M1 type row"))
            continue
        add("type", f"type|{code}", f"{rel(SNAPSHOT)}#project_types/{code}",
            rule["owner"], rule.get("note", ""), [ref])

    # Stages: overrides, then ordered rules, then the default; M1 stage id cited.
    overrides = rules.get("stage_overrides", {})
    for project_type in snapshot["project_types"]:
        code = project_type["code"]
        for stage in project_type["stages"]:
            name = stage["name"]
            row_id = f"stage|{code}|{name}"
            source_ref = f"{rel(SNAPSHOT)}#project_types/{code}/stages/{name}"
            entry = overrides.get(name)
            if entry is None:
                entry = first_match(rules["stage_rules"], name)
            if entry is None:
                entry = rules["stage_default"]
            ref = m1_stages.get((code, name))
            add("stage", row_id, source_ref, entry["owner"], entry.get("note", ""),
                [ref] if ref else [])
            if ref is None:
                unmatched.append((row_id, "no M1 stage row"))

    # Clients: exact name, with schemas.* as the module-prefix rule.
    for client in snapshot["clients"]:
        name = client["name"]
        entry = rules["clients"].get(name)
        if entry is None and name.startswith("schemas."):
            entry = rules["clients"].get("schemas.*")
        owner, note, reason = owner_from_entry(resolver, entry)
        row_id = f"client|{name}"
        rows.append({
            "id": row_id, "kind": "client",
            "source_ref": f"{rel(SNAPSHOT)}#clients/{name}",
            "m1_refs": [], "owner": owner, "note": note,
        })
        if owner is None:
            unmatched.append((row_id, reason))

    # Routes: one row per API module, keyed by the path under src/api/routes/.
    route_owners = {}
    for route in snapshot["routes"]:
        module = route["module"]
        key = module[len("src/api/routes/"):-len(".py")]
        entry = rules["routes"].get(key)
        owner, note, reason = owner_from_entry(resolver, entry)
        route_owners[key] = (owner, note)
        row_id = f"route|{module}"
        rows.append({
            "id": row_id, "kind": "route",
            "source_ref": f"{rel(SNAPSHOT)}#routes/{module}",
            "m1_refs": [], "owner": owner, "note": note,
        })
        if owner is None:
            unmatched.append((row_id, reason))

    # Frontend surfaces: one row per distinct non-null route path; the owner is the
    # matching route rule or an explicit override (the SPA drops).
    seen_paths = []
    for surface in snapshot["frontend_surfaces"]:
        path = surface.get("route")
        if path and path not in seen_paths:
            seen_paths.append(path)
    for path in seen_paths:
        entry = rules["ui"].get(path)
        row_id = f"ui|{path}"
        source_ref = f"{rel(SNAPSHOT)}#frontend_surfaces/route={path}"
        owner, note, reason = None, "", "no UI rule"
        if entry is not None:
            if "owner" in entry:
                owner, note, reason = owner_from_entry(resolver, entry)
            elif entry.get("route") in route_owners:
                route_owner, route_note = route_owners[entry["route"]]
                owner, note = route_owner, route_note
                reason = None if route_owner else f"route {entry['route']} is unmatched"
            else:
                reason = f"unknown route rule {entry.get('route')!r}"
        rows.append({
            "id": row_id, "kind": "ui", "source_ref": source_ref,
            "m1_refs": [], "owner": owner, "note": note,
        })
        if owner is None:
            unmatched.append((row_id, reason))

    # QA loops.
    for loop in snapshot["qa_loops"]:
        name = loop["name"]
        owner, note, reason = owner_from_entry(resolver, rules["qa"])
        row_id = f"qa|{name}"
        rows.append({
            "id": row_id, "kind": "qa",
            "source_ref": f"{rel(SNAPSHOT)}#qa_loops/{name}",
            "m1_refs": [], "owner": owner, "note": note,
        })
        if owner is None:
            unmatched.append((row_id, reason))

    # End-to-end variants: ordered family rules, then the default family.
    for variant in snapshot["e2e_variants"]:
        name = variant["name"]
        entry = first_match(rules["variants"], name) or rules["variant_default"]
        owner, note, reason = owner_from_entry(resolver, entry)
        row_id = f"variant|{name}"
        rows.append({
            "id": row_id, "kind": "variant",
            "source_ref": f"{rel(SNAPSHOT)}#e2e_variants/{name}",
            "m1_refs": [], "owner": owner, "note": note,
        })
        if owner is None:
            unmatched.append((row_id, reason))

    m1 = {name: table_ids(path) for name, path in M1_FILES.items()}
    register = {
        "schema": SCHEMA,
        "source": {
            "snapshot": rel(SNAPSHOT),
            "sha256": hashlib.sha256(SNAPSHOT.read_bytes()).hexdigest(),
        },
        "m1": m1,
        "rows": rows,
    }
    return register, unmatched, seen_paths


def summary_markdown(register, unmatched, ui_paths, units, rules):
    counts = {kind: 0 for kind in KIND_ORDER}
    owners = {}
    for row in register["rows"]:
        counts[row["kind"]] = counts.get(row["kind"], 0) + 1
        owner = row["owner"]
        if isinstance(owner, dict) and owner.get("kind") == "issue":
            key = f"issue #{owner['issue']}"
        elif isinstance(owner, dict) and owner.get("kind") == "drop":
            key = f"drop {owner['dr']}"
        else:
            key = "UNMATCHED"
        owners[key] = owners.get(key, 0) + 1
    null_surfaces = sum(1 for surface in json.loads(SNAPSHOT.read_text())["frontend_surfaces"]
                        if not surface.get("route"))
    lines = [
        "# M5T coverage register",
        "",
        "Generated by `scripts/ci/coverage_register_build.py`; do not hand-edit.",
        "One row, one owner; the gate is `scripts/ci/tests/coverage_register.sh`.",
        "",
        "- spec: [tool-estate-spec.md](tool-estate-spec.md) (the spec's legacy catalogue mirrors this register)",
        f"- schema: `{register['schema']}`",
        f"- snapshot: `{register['source']['snapshot']}`",
        f"- snapshot sha256: `{register['source']['sha256']}`",
        f"- rows: {len(register['rows'])}",
        f"- M1 rows listed: " + ", ".join(
            f"{name} {len(ids)}" for name, ids in register["m1"].items()),
        "",
        "## Rows per kind",
        "",
        "| kind | rows |",
        "|---|---|",
    ]
    for kind in KIND_ORDER:
        lines.append(f"| {kind} | {counts.get(kind, 0)} |")
    lines += ["", "## Rows per owner", "", "| owner | rows |", "|---|---|"]
    for key in sorted(owners):
        lines.append(f"| {key} | {owners[key]} |")
    lines += ["", "## Unmatched rows", ""]
    if unmatched:
        lines += [f"- `{row_id}`: {reason}" for row_id, reason in unmatched]
    else:
        lines.append("None.")
    lines += [
        "",
        "## Notes",
        "",
        f"- {len(ui_paths)} distinct frontend route paths have a `ui|` row; "
        f"{null_surfaces} component/api modules carry no route and are represented by the "
        "client and route rows.",
        "- Unit keys U1-U8 are symbolic; the numbers come from the units map supplied at "
        "build time. The example map uses 0, which leaves those rows unmatched by design.",
        f"- U8 ({(rules.get('units') or {}).get('U8', 'reserved')}) is reserved and not yet "
        "referenced by a rule.",
        "",
    ]
    return "\n".join(lines)


def main(argv):
    parser = argparse.ArgumentParser(description="Build the M5T coverage register.")
    parser.add_argument("--units", default=str(DEFAULT_UNITS), help="units map JSON")
    parser.add_argument("--out", default=str(DEFAULT_OUT), help="register JSON output")
    args = parser.parse_args(argv)

    out = Path(args.out)
    if not out.is_absolute():
        out = Path.cwd() / out
    units = load_json(Path(args.units))
    if not isinstance(units, dict):
        return fail(f"{args.units}: units map is not an object")
    rules = load_json(RULES)
    if rules.get("schema") != RULES_SCHEMA:
        return fail(f"{rel(RULES)}: schema is {rules.get('schema')!r}, not {RULES_SCHEMA!r}")
    snapshot = load_json(SNAPSHOT)

    register, unmatched, ui_paths = build(snapshot, rules, units)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(register, indent=2) + "\n")
    markdown = out.with_suffix(".md")
    markdown.write_text(summary_markdown(register, unmatched, ui_paths, units, rules))

    counts = {kind: 0 for kind in KIND_ORDER}
    for row in register["rows"]:
        counts[row["kind"]] = counts.get(row["kind"], 0) + 1
    print(f"coverage register: {len(register['rows'])} row(s)")
    for kind in KIND_ORDER:
        print(f"  {kind}: {counts.get(kind, 0)}")
    print(f"unmatched: {len(unmatched)}")
    for row_id, reason in unmatched:
        print(f"  - {row_id}: {reason}")
    print(f"wrote {out}")
    print(f"wrote {markdown}")
    return 1 if unmatched else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
