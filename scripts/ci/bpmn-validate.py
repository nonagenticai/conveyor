#!/usr/bin/env python3
"""Official BPMN 2.0 validation and the semantic rules the engine needs (conveyor#1577).

WHY THIS FILE EXISTS
--------------------
The 2026-12-04 seven-family audit measured that the authored process models promise routing
the converter and run engine cannot perform: `BpmnDraft.steps` is a linear `Vec`, and a
gateway's outgoing flows, names, conditions and end events are recorded as *notes* rather
than carried into the draft. The owner decision of 2026-12-05 is that the models stay BPMN
2.0 and are executable, enforced by official BPMN 2.0 model validation with errors that name
what needs to be improved.

This script is that instrument. It has two halves:

1. **Official schema validation.** Every source is validated with `xmllint --nonet --schema`
   against the OMG BPMN 2.0 XSDs vendored under `vendor/bpmn20/xsd/`. A pass proves the
   document conforms to the normative schema with no network access.

2. **Semantic rules the schema cannot express** — the ones that decide whether the run
   engine can execute the model at all:

   | code | meaning | fix the message names |
   |---|---|---|
   | `ambiguous_outcome` | a gateway's outgoing flow has no `name` and no `conditionExpression`, so no outcome can select it | name the flow (the outcome) or add a condition |
   | `unresolved_endpoint` | a `sequenceFlow`'s `sourceRef`/`targetRef` names no flow node | point it at an existing id or delete the flow |
   | `duplicate_outcome_name` | one gateway has two outgoing flows with the same name | give each outcome a distinct name |
   | `dead_end_event` | an `endEvent` has no incoming flow | connect it or remove it |
   | `unreachable_node` | no start event reaches the node | connect it to the flow or remove it |
   | `unbounded_loop` | a cycle has no `standardLoopCharacteristics/loopMaximum` on any participating activity | add the official BPMN loop bound or break the cycle |
   | `no_process` | the document declares no `<process>` | add one; the converter refuses a document without it |
   | `xsd` | the official schema rejected the document | correct the reported attribute or child |

   A gateway without a `default` attribute is *not* a finding: BPMN 2.0 permits it, and the
   engine's refusal of an undeclared outcome is the real gate. The script reports only what
   cannot be executed or is ambiguous, never a style preference.

THE RATCHET
-----------
The 15 authored sources carry known debt (measured 2026-12-05: 43 ambiguous outcomes, 3
unreachable tasks and the unbounded cycles). A hard gate would red every PR on day one, so
CI runs with `--baseline docs/architecture/bpmn-validation-baseline.json`: **a finding class
may shrink, never grow**. A new ambiguous flow, loop or unreachable node fails; a fixed one
simply disappears. `--write-baseline` records the current counts and is used only by a PR
that deliberately changes the population.

CLI
---
    bpmn-validate.py [--source PATH ...] [--schema PATH] [--report PATH]
                     [--baseline PATH] [--write-baseline] [--json]
        Default sources: docs/architecture/*/processes/*.bpmn and */models/*.bpmn
        Default schema:  vendor/bpmn20/xsd/BPMN20.xsd
    bpmn-validate.py --source a.bpmn --source b.bpmn   # fixtures, no baseline

Exit: 0 clean (or only baseline findings with the ratchet held), 1 findings (or a class
grew beyond the baseline), 2 unreadable input, missing schema or missing xmllint.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
SOURCE_GLOBS = (
    "docs/architecture/*/processes/*.bpmn",
    # A process model that is not a mandated live procedure (T16's procedure-lifecycle
    # overview, #1577) still validates; it is simply outside the census population.
    "docs/architecture/*/models/*.bpmn",
)
DEFAULT_SCHEMA = ROOT / "vendor/bpmn20/xsd/BPMN20.xsd"
DEFAULT_BASELINE = ROOT / "docs/architecture/bpmn-validation-baseline.json"
REPORT_SCHEMA = "conveyor.bpmn-validation/1"
BASELINE_SCHEMA = "conveyor.bpmn-validation-baseline/1"

# A flow node the engine can step onto. `boundaryEvent` is excluded from the reachability
# rule because it is attached to an activity rather than reached by a sequence flow.
FLOW_NODES = {
    "task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
    "sendTask", "receiveTask", "callActivity", "subProcess",
    "exclusiveGateway", "inclusiveGateway", "parallelGateway", "eventBasedGateway",
    "complexGateway", "startEvent", "endEvent", "intermediateCatchEvent",
    "intermediateThrowEvent", "boundaryEvent",
}
GATEWAYS = {"exclusiveGateway", "inclusiveGateway"}
ACTIVITIES = {
    "task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
    "sendTask", "receiveTask", "callActivity", "subProcess",
}
# Names carrying the outcome to the engine are meaningful only for gateways that choose one
# outgoing flow. A parallel gateway takes every outgoing flow and an event-based gateway
# chooses by event, not by flow name.
DECISION_GATEWAYS = {"exclusiveGateway", "inclusiveGateway"}


def local(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def finding(code: str, element_id: str, element_type: str, message: str, fix: str) -> dict[str, str]:
    return {
        "code": code,
        "element_id": element_id,
        "element_type": element_type,
        "message": message,
        "fix": fix,
    }


# ── the official schema half ─────────────────────────────────────────────────────────────


def _line_ids(text: str) -> dict[int, tuple[str, str]]:
    """Map a source line to the element opened on it, for naming xmllint's line errors."""
    pattern = re.compile(r"<([A-Za-z_][\w.-]*:)?([A-Za-z_][\w.-]*)\b([^>]*)>")
    ids: dict[int, tuple[str, str]] = {}
    for number, line in enumerate(text.splitlines(), start=1):
        match = pattern.search(line)
        if not match:
            continue
        identifier = re.search(r'\bid="([^"]+)"', match.group(3))
        if identifier:
            ids[number] = (match.group(2), identifier.group(1))
    return ids


def validate_schema(path: Path, schema: Path) -> tuple[list[dict[str, str]], str | None]:
    """Run xmllint and convert its stderr into findings that name the element id."""
    result = subprocess.run(
        ["xmllint", "--noout", "--nonet", "--schema", str(schema), str(path)],
        capture_output=True,
        text=True,
    )
    if result.returncode == 0:
        return [], None
    stderr = result.stderr.strip()
    # 3 is xmllint's validation-failure exit; anything else is a usage/IO failure.
    if result.returncode != 3 and "validity error" not in stderr and "Schemas" not in stderr:
        return [], stderr or f"xmllint exited {result.returncode}"
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        text = ""
    line_ids = _line_ids(text)
    findings: list[dict[str, str]] = []
    for line in stderr.splitlines():
        match = re.match(r"^.*?:(\d+):\s*(.*)$", line)
        if not match:
            # xmllint's trailing "fails to validate" summary names no element; the error
            # lines above it already carry the detail.
            continue
        number = int(match.group(1))
        message = match.group(2)
        element_type, element_id = "", ""
        earlier = [n for n in line_ids if n <= number]
        if earlier:
            element_type, element_id = line_ids[max(earlier)]
        findings.append(
            finding(
                "xsd",
                element_id,
                element_type,
                message.strip(),
                "correct the reported element, attribute or child to the BPMN 2.0 schema",
            )
        )
    return findings, None


# ── the semantic half ────────────────────────────────────────────────────────────────────


def _flow(graph: ET.Element) -> dict[str, dict[str, Any]]:
    """The sequence flows directly under the process, by id."""
    flows: dict[str, dict[str, Any]] = {}
    for element in graph:
        if local(element.tag) != "sequenceFlow":
            continue
        identifier = element.get("id")
        if not identifier:
            continue
        condition = any(
            local(child.tag) == "conditionExpression" and (child.text or "").strip()
            for child in element
        )
        flows[identifier] = {
            "id": identifier,
            "source": element.get("sourceRef") or "",
            "target": element.get("targetRef") or "",
            "name": (element.get("name") or "").strip(),
            "condition": condition,
            "element": element,
        }
    return flows


def _nodes(graph: ET.Element) -> dict[str, tuple[str, ET.Element]]:
    """The flow nodes directly under the process, by id."""
    nodes: dict[str, tuple[str, ET.Element]] = {}
    for element in graph:
        name = local(element.tag)
        if name in FLOW_NODES and element.get("id"):
            nodes[element.get("id") or ""] = (name, element)
    return nodes


def _loop_bound(node: ET.Element) -> bool:
    """Whether the activity carries the official BPMN loop bound."""
    for child in node.iter():
        if local(child.tag) == "standardLoopCharacteristics":
            maximum = (child.get("loopMaximum") or "").strip()
            if maximum.isdigit() and int(maximum) > 0:
                return True
    return False


def _cycles(adjacency: dict[str, list[str]], nodes: dict[str, Any]) -> list[tuple[str, ...]]:
    """Every distinct directed cycle, as a deterministic node tuple."""
    found: set[frozenset[str]] = set()
    cycles: list[tuple[str, ...]] = []
    colour: dict[str, int] = {}
    stack: list[str] = []

    def walk(node: str) -> None:
        colour[node] = 1
        stack.append(node)
        for nxt in adjacency.get(node, []):
            if colour.get(nxt) == 1:
                start = stack.index(nxt)
                members = frozenset(stack[start:])
                if members not in found:
                    found.add(members)
                    cycles.append(tuple(sorted(members)))
            elif colour.get(nxt, 0) == 0:
                walk(nxt)
        stack.pop()
        colour[node] = 2

    for node in sorted(nodes):
        if colour.get(node, 0) == 0:
            walk(node)
    return sorted(cycles)


def validate_semantics(path: Path) -> list[dict[str, str]]:
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as error:
        return [finding("parse", "", "", f"not well-formed XML: {error}", "make the document well-formed XML")]
    graph = next((element for element in root if local(element.tag) == "process"), None)
    if graph is None:
        return [
            finding(
                "no_process",
                "",
                "definitions",
                "the document declares no <process>",
                "add the <process> the model executes; the converter refuses a document without one",
            )
        ]
    nodes = _nodes(graph)
    flows = _flow(graph)
    findings: list[dict[str, str]] = []

    outgoing: dict[str, list[dict[str, Any]]] = defaultdict(list)
    incoming: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for flow in flows.values():
        outgoing[flow["source"]].append(flow)
        incoming[flow["target"]].append(flow)

    # unresolved endpoints — name the gateway when the flow leaves one
    for flow in flows.values():
        for side, reference in (("sourceRef", flow["source"]), ("targetRef", flow["target"])):
            if not reference:
                findings.append(
                    finding(
                        "unresolved_endpoint",
                        flow["id"],
                        "sequenceFlow",
                        f"{flow['id']} has no {side}",
                        "name an existing flow-node id or delete the flow",
                    )
                )
            elif reference not in nodes:
                source = nodes.get(flow["source"], ("", None))[0]
                source_text = (
                    f" from gateway {flow['source']}" if source in DECISION_GATEWAYS else ""
                )
                findings.append(
                    finding(
                        "unresolved_endpoint",
                        flow["id"],
                        "sequenceFlow",
                        f"flow {flow['id']}{source_text}: {side} \"{reference}\" matches no element",
                        "point the flow at an existing flow-node id or delete it",
                    )
                )

    # ambiguous gateway outcomes
    for node_id, (node_type, _) in nodes.items():
        if node_type not in DECISION_GATEWAYS:
            continue
        for flow in outgoing.get(node_id, []):
            if not flow["name"] and not flow["condition"]:
                findings.append(
                    finding(
                        "ambiguous_outcome",
                        flow["id"],
                        "sequenceFlow",
                        f"gateway {node_id} outcome {flow['id']} has no name and no conditionExpression",
                        "name the flow with the outcome it carries (e.g. name=\"yes\") or add a "
                        "conditionExpression; the engine routes by name and refuses an unnamed outcome",
                    )
                )
        names = [flow["name"] for flow in outgoing.get(node_id, []) if flow["name"]]
        for name, count in Counter(name.lower() for name in names).items():
            if count > 1:
                findings.append(
                    finding(
                        "duplicate_outcome_name",
                        node_id,
                        node_type,
                        f"gateway {node_id} has {count} outgoing flows named \"{name}\"",
                        "give each outgoing flow a distinct outcome name",
                    )
                )

    # dead end events
    for node_id, (node_type, _) in nodes.items():
        if node_type == "endEvent" and not incoming.get(node_id):
            findings.append(
                finding(
                    "dead_end_event",
                    node_id,
                    node_type,
                    f"end event {node_id} has no incoming flow",
                    "add an incoming sequenceFlow or remove the end event",
                )
            )

    # unreachable nodes, from every start event
    starts = [node_id for node_id, (node_type, _) in nodes.items() if node_type == "startEvent"]
    reached: set[str] = set(starts)
    stack = list(starts)
    while stack:
        node = stack.pop()
        for flow in outgoing.get(node, []):
            target = flow["target"]
            if target in nodes and target not in reached:
                reached.add(target)
                stack.append(target)
    for node_id, (node_type, _) in nodes.items():
        if node_id not in reached and node_type != "boundaryEvent":
            findings.append(
                finding(
                    "unreachable_node",
                    node_id,
                    node_type,
                    f"no start event reaches {node_type} {node_id}",
                    "connect it to the flow with a sequenceFlow from a reachable node, or remove it",
                )
            )

    # unbounded loops
    adjacency: dict[str, list[str]] = defaultdict(list)
    for flow in flows.values():
        if flow["source"] in nodes and flow["target"] in nodes:
            adjacency[flow["source"]].append(flow["target"])
    for cycle in _cycles(adjacency, nodes):
        if any(nodes[node][0] in ACTIVITIES and _loop_bound(nodes[node][1]) for node in cycle):
            continue
        named = " -> ".join(cycle)
        findings.append(
            finding(
                "unbounded_loop",
                cycle[0],
                "cycle",
                f"cycle {named} has no standardLoopCharacteristics/loopMaximum on any "
                "participating activity",
                "add standardLoopCharacteristics loopMaximum=\"N\" to one activity in the "
                "cycle (the official BPMN bound), or break the cycle",
            )
        )

    return sorted(findings, key=lambda item: (item["code"], item["element_id"], item["message"]))


# ── report, ratchet and CLI ──────────────────────────────────────────────────────────────


def validate(path: Path, schema: Path) -> dict[str, Any]:
    xsd, schema_error = validate_schema(path, schema)
    semantic = validate_semantics(path)
    return {
        "path": str(path),
        "xsd": {"ok": not xsd, "errors": xsd, "failure": schema_error},
        "semantic": {"ok": not semantic, "findings": semantic},
    }


def counts(sources: list[dict[str, Any]]) -> Counter[str]:
    tally: Counter[str] = Counter()
    for source in sources:
        tally["xsd"] += len(source["xsd"]["errors"])
        for item in source["semantic"]["findings"]:
            tally[item["code"]] += 1
    return tally


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Official BPMN 2.0 validation (conveyor#1577)")
    parser.add_argument("--source", action="append", default=[], metavar="PATH")
    parser.add_argument("--schema", default=str(DEFAULT_SCHEMA))
    parser.add_argument("--report", metavar="PATH")
    parser.add_argument("--baseline", metavar="PATH")
    parser.add_argument("--write-baseline", nargs="?", const="", metavar="PATH")
    parser.add_argument("--json", action="store_true")
    options = parser.parse_args(argv)

    if not shutil.which("xmllint"):
        print("bpmn-validate: xmllint (libxml2-utils) is required for the official schema check", file=sys.stderr)
        return 2
    schema = Path(options.schema)
    if not schema.is_file():
        print(f"bpmn-validate: no schema at {schema}", file=sys.stderr)
        return 2
    if options.source:
        paths = [Path(item) for item in options.source]
    else:
        paths = sorted({path for pattern in SOURCE_GLOBS for path in Path(ROOT).glob(pattern)})
    if not paths:
        print("bpmn-validate: no source matched", file=sys.stderr)
        return 2
    unreadable = [path for path in paths if not path.is_file()]
    if unreadable:
        print(f"bpmn-validate: no such file: {', '.join(map(str, unreadable))}", file=sys.stderr)
        return 2

    sources = [validate(path, schema) for path in paths]
    tally = counts(sources)
    report = {
        "schema": REPORT_SCHEMA,
        "ok": not any(tally.values()),
        "counts": {"sources": len(sources), "errors": sum(tally.values()), **dict(sorted(tally.items()))},
        "sources": sources,
    }
    if options.report:
        Path(options.report).parent.mkdir(parents=True, exist_ok=True)
        Path(options.report).write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")

    if options.write_baseline is not None:
        target = Path(options.write_baseline or options.baseline or DEFAULT_BASELINE)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(
            json.dumps(
                {
                    "schema": BASELINE_SCHEMA,
                    "sources": len(sources),
                    "counts": dict(sorted(tally.items())),
                    "note": "the finding classes may shrink, never grow; regenerate only in a PR that changes the population",
                },
                indent=2,
                sort_keys=True,
            )
            + "\n",
            encoding="utf-8",
        )
        print(f"bpmn-validate: baseline written to {target} ({sum(tally.values())} findings)")
        return 0

    if options.baseline:
        baseline_path = Path(options.baseline)
        try:
            baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
            allowed = {str(key): int(value) for key, value in baseline.get("counts", {}).items()}
        except (OSError, json.JSONDecodeError, ValueError) as error:
            print(f"bpmn-validate: cannot read baseline {baseline_path}: {error}", file=sys.stderr)
            return 2
        grew = {
            code: (tally.get(code, 0), allowed.get(code, 0))
            for code in tally
            if tally[code] > allowed.get(code, 0)
        }
        fixed = {code: allowed[code] - tally.get(code, 0) for code in allowed if tally.get(code, 0) < allowed[code]}
        if grew:
            if options.json:
                print(json.dumps(report, indent=2, sort_keys=True))
            else:
                for source in sources:
                    for item in source["xsd"]["errors"] + source["semantic"]["findings"]:
                        print(
                            f"{source['path']}: {item['code']} {item['element_id']} "
                            f"({item['element_type']}): {item['message']} — {item['fix']}"
                        )
            for code, (now, before) in sorted(grew.items()):
                print(f"bpmn-validate: {code} grew {before} -> {now}", file=sys.stderr)
            return 1
        if fixed:
            print(f"bpmn-validate: {sum(fixed.values())} finding(s) fixed since the baseline "
                  f"({', '.join(f'{code} -{delta}' for code, delta in sorted(fixed.items()))}); "
                  "update the baseline in a PR that fixes them")
        print(f"bpmn-validate: baseline held ({sum(tally.values())} recorded findings, none new)")
        return 0

    if options.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        for source in sources:
            for item in source["xsd"]["errors"] + source["semantic"]["findings"]:
                print(
                    f"{source['path']}: {item['code']} {item['element_id']} "
                    f"({item['element_type']}): {item['message']} — {item['fix']}"
                )
        print(f"bpmn-validate: {sum(tally.values())} finding(s) in {len(sources)} source(s)")
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
