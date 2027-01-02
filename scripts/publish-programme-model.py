#!/usr/bin/env python3
"""Load the committed programme model into the live model and publish a new revision (#3151, #3164).

    python3 scripts/publish-programme-model.py            read the live model, print the plan
    python3 scripts/publish-programme-model.py --apply    write, validate, publish, update the mirror

A published revision is never changed. The live model's working rows are brought to the committed
document (`docs/architecture/programme/`), the product validates that graph, and `models.publish`
freezes it as the next revision. Every step is an action; nothing is deleted.

The plan is the difference between the document and what the product returns, so an interrupted run
is resumed by running it again: rows already written are no longer part of the plan, and a graph that
is already the published one is not published twice. At the end `manifest.json` is rewritten from the
values the product returned.

Refused before any write: a live row the document does not have (removing one is a gated, separate
decision), two live rows with one key, and a graph over the revision size limit.

Environment: CONVEYOR_SSH_KEY and CONVEYOR_HOST, as for scripts/programme-record.py.
Exit 0: done, or the plan was printed. Exit 1: a named refusal. Exit 2: usage.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from collections import Counter
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs" / "architecture" / "programme" / "manifest.json"
JOURNALS = ROOT / "docs" / "evidence" / "asset-authoring" / "programme"
# crates/domain/src/model.rs REVISION_CONTENT_MAX_BYTES
REVISION_MAX_BYTES = 512 * 1024
XML = "{http://www.opengroup.org/xsd/archimate/3.0/}"
PAGE = 200


class Refusal(Exception):
    """A named refusal; its message is the whole reason."""


class StaleRow(Exception):
    """The product refused a write because the row is at another version."""

    def __init__(self, current: int) -> None:
        super().__init__(f"the row is at version {current}")
        self.current = current


def load_script(name: str):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / "scripts" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


loader = load_script("model-artefacts")


class Product:
    """The deployed product through the operator path of scripts/programme-record.py."""

    def __init__(self) -> None:
        self.recorder = load_script("programme-record")
        self.transport = self.recorder.Transport()

    def call(self, action: str, payload: dict, if_match: int | None = None):
        command = self.transport.build(action, if_match=if_match)
        done = subprocess.run(command, input=json.dumps(payload) + "\n", capture_output=True,
                              text=True, encoding="utf-8", errors="replace")
        if done.returncode:
            reason = (done.stderr.strip() or done.stdout.strip())[-600:]
            stale = re.search(r"\(412\).* is at version (\d+)", reason, re.S)
            if stale:
                raise StaleRow(int(stale.group(1)))
            raise Refusal(f"{action}: {reason}")
        return self.recorder.parse_action_output(done.stdout)

    def pages(self, action: str, payload: dict) -> list:
        items, cursor = [], None
        while True:
            page = self.call(action, {**payload, "limit": PAGE, **({"cursor": cursor} if cursor else {})})
            items += page["items"]
            cursor = page.get("next_cursor")
            if not cursor:
                return items


# ── what is live ─────────────────────────────────────────────────────────────────────────


def by_key(rows: list, what: str) -> dict[str, dict]:
    """Live rows by their key. The earlier loader wrote only `authoring_key`."""
    found: dict[str, dict] = {}
    for row in rows:
        meta = row.get("meta") or {}
        name = meta.get("authoring_key") or meta.get("key")
        if not name:
            raise Refusal(f"live {what} {row['id']} has no key; it is not part of the document")
        if name in found:
            raise Refusal(f"two live {what}s have the key {name!r}: {found[name]['id']} and {row['id']}")
        found[name] = row
    return found


@dataclass
class Live:
    model: dict
    elements: dict[str, dict]
    relationships: dict[str, dict]
    views: dict[str, dict]
    # view key → element key → {"id", "bounds"}; view key → drawn relationship keys
    objects: dict[str, dict[str, dict]]
    drawn: dict[str, Counter]


def read_live(product, model_id: str) -> Live:
    model = product.call("models.get", {"id": model_id})
    elements = by_key(product.pages("model_elements.list", {"model_id": model_id}), "element")
    relationships = by_key(
        product.pages("model_relationships.list", {"model_id": model_id}), "relationship")
    views = by_key(product.pages("model_views.list", {"model_id": model_id}), "view")
    element_keys = {row["id"]: key for key, row in elements.items()}
    relationship_keys = {row["id"]: key for key, row in relationships.items()}
    view_keys = {row["id"]: key for key, row in views.items()}
    objects: dict[str, dict[str, dict]] = {key: {} for key in views}
    drawn: dict[str, Counter] = {key: Counter() for key in views}
    # No list action returns what a view holds; the export does. Its ids carry a two-character prefix.
    document = ET.fromstring(product.call("models.export_xmi", {"model_id": model_id})["xml"])
    for view in document.iter(f"{XML}view"):
        key = view_keys[view.attrib["identifier"][2:]]
        for node in view.iter(f"{XML}node"):
            if "elementRef" in node.attrib:
                objects[key][element_keys[node.attrib["elementRef"][2:]]] = {
                    "id": node.attrib["identifier"][2:],
                    "bounds": {side: float(node.attrib[side]) for side in "xywh"},
                }
        for connection in view.iter(f"{XML}connection"):
            if "relationshipRef" in connection.attrib:
                drawn[key][relationship_keys[connection.attrib["relationshipRef"][2:]]] += 1
    return Live(model, elements, relationships, views, objects, drawn)


# ── the plan ─────────────────────────────────────────────────────────────────────────────


@dataclass
class Step:
    action: str
    what: str
    payload: dict
    if_match: int | None = None
    # Payload fields whose value is the id of a row that may be created by an earlier step.
    refs: dict[str, tuple] | None = None
    # The name under which the created row's id is known to later steps.
    creates: tuple | None = None


def same_bounds(wanted: dict, live: dict) -> bool:
    return all(float(wanted[side]) == float(live[side]) for side in "xywh")


def refuse_extra(live: dict, wanted: list, what: str) -> None:
    extra = sorted(set(live) - {row["key"] for row in wanted})
    if extra:
        raise Refusal(f"the live model has {what}s the document does not have: {extra}; removing one "
                      "needs its own approval")


def make_plan(document: dict, live: Live, layers: dict[str, str]) -> list[Step]:
    refuse_extra(live.elements, document["elements"], "element")
    refuse_extra(live.relationships, document["relationships"], "relationship")
    refuse_extra(live.views, document["views"], "view")
    model_id = live.model["id"]
    steps: list[Step] = []
    header = {field: document[field] for field in ("title", "description")
              if live.model.get(field) != document[field]}
    if header:
        steps.append(Step("models.update", "model header", {"id": model_id, **header},
                          live.model["version"]))

    for element in document["elements"]:
        key, row = element["key"], live.elements.get(element["key"])
        wanted = {"kind": element["kind"], "name": element["name"],
                  "documentation": element.get("documentation", ""),
                  "meta": loader.element_meta(element, layers.get(element["kind"]))}
        if row is None:
            steps.append(Step("model_elements.create", key, {"model_id": model_id, **wanted},
                              creates=("element", key)))
            continue
        changed = {field: value for field, value in wanted.items()
                   if (row.get(field) or ("" if field == "documentation" else {})) != value}
        if changed:
            steps.append(Step("model_elements.update", key, {"id": row["id"], **changed}, row["version"]))

    element_ids = {row["id"]: key for key, row in live.elements.items()}
    for relationship in document["relationships"]:
        key, row = relationship["key"], live.relationships.get(relationship["key"])
        ends = {"source_id": ("element", relationship["source"]),
                "target_id": ("element", relationship["target"])}
        meta = loader.relationship_meta(relationship)
        if row is None:
            steps.append(Step("model_relationships.create", key,
                              {"model_id": model_id, "kind": relationship["kind"], "meta": meta},
                              refs=ends, creates=("relationship", key)))
            continue
        changed = {}
        if row["kind"] != relationship["kind"]:
            changed["kind"] = relationship["kind"]
        if (row.get("meta") or {}) != meta:
            changed["meta"] = meta
        moved = {field: ref for field, ref in ends.items() if element_ids.get(row[field]) != ref[1]}
        if changed or moved:
            steps.append(Step("model_relationships.update", key, {"id": row["id"], **changed},
                              row["version"], refs=moved))

    ends_of = {row["key"]: row for row in document["relationships"]}
    for view in document["views"]:
        key, row = view["key"], live.views.get(view["key"])
        meta = {**(view.get("meta") or {}), "authoring_key": key}
        if row is None:
            steps.append(Step("model_views.create", key,
                              {"model_id": model_id, "kind": view["kind"], "name": view["name"],
                               "meta": meta}, creates=("view", key)))
        elif row["name"] != view["name"] or (row.get("meta") or {}) != meta:
            steps.append(Step("model_views.update", key,
                              {"id": row["id"], "name": view["name"], "meta": meta}, row["version"]))
        placed = live.objects.get(key, {})
        extra = sorted(set(placed) - {item["element"] for item in view["objects"]})
        extra += sorted(set(live.drawn.get(key, ())) - set(view["connections"]))
        if extra:
            raise Refusal(f"live view {key} draws what the document does not draw: {extra}")
        for item in view["objects"]:
            what, current = f"{key}/{item['element']}", placed.get(item["element"])
            if current is None:
                steps.append(Step("view_objects.create", what,
                                  {"bounds": item["bounds"], "position": item["position"]},
                                  refs={"view_id": ("view", key), "element_id": ("element", item["element"])},
                                  creates=("object", key, item["element"])))
            elif not same_bounds(item["bounds"], current["bounds"]):
                # No read returns an object's version; apply() learns it from the refusal.
                steps.append(Step("view_objects.update", what,
                                  {"id": current["id"], "bounds": item["bounds"],
                                   "position": item["position"]}, 1))
        for name in view["connections"]:
            if live.drawn.get(key, {}).get(name):
                continue
            relationship = ends_of[name]
            steps.append(Step("view_connections.create", f"{key}/{name}", {},
                              refs={"view_id": ("view", key),
                                    "relationship_id": ("relationship", name),
                                    "source_object_id": ("object", key, relationship["source"]),
                                    "target_object_id": ("object", key, relationship["target"])}))
    return steps


def content_bytes(document: dict, live: Live, layers: dict[str, str]) -> int:
    """The size of the revision the document becomes, as `ModelSnapshot::content_len` counts it."""
    some_id = live.model["id"]
    repeated = {key: sum(n - 1 for n in drawn.values() if n > 1) for key, drawn in live.drawn.items()}
    content = {
        "model": {"id": some_id, "language": document["language"],
                  "language_version": document["language_version"], "title": document["title"],
                  "description": document["description"], "meta": live.model.get("meta") or {}},
        "elements": [{"id": some_id, "kind": e["kind"], "name": e["name"],
                      "documentation": e.get("documentation", ""), "parent_element_id": None,
                      "meta": loader.element_meta(e, layers.get(e["kind"]))}
                     for e in document["elements"]],
        "relationships": [{"id": some_id, "kind": r["kind"], "source_id": some_id,
                           "target_id": some_id, "meta": loader.relationship_meta(r)}
                          for r in document["relationships"]],
        "views": [{"id": some_id, "kind": v["kind"], "name": v["name"],
                   "meta": {**(v.get("meta") or {}), "authoring_key": v["key"]},
                   "objects": [{"id": some_id, "element_id": some_id, "parent_object_id": None,
                                "kind": "element", "bounds": o["bounds"], "style": {}, "label": None,
                                "position": float(o["position"])} for o in v["objects"]],
                   "connections": [{"id": some_id, "relationship_id": some_id,
                                    "source_object_id": some_id, "target_object_id": some_id,
                                    "bendpoints": [], "style": {}}]
                   * (len(v["connections"]) + repeated.get(v["key"], 0))}
                  for v in document["views"]],
    }
    return len(json.dumps(content, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode())


# ── the run ──────────────────────────────────────────────────────────────────────────────


def apply(product, steps: list[Step], live: Live, journal) -> None:
    ids: dict[tuple, str] = {("element", key): row["id"] for key, row in live.elements.items()}
    ids.update({("relationship", key): row["id"] for key, row in live.relationships.items()})
    ids.update({("view", key): row["id"] for key, row in live.views.items()})
    ids.update({("object", view, key): row["id"]
                for view, placed in live.objects.items() for key, row in placed.items()})
    for number, step in enumerate(steps, 1):
        payload = {**step.payload, **{field: ids[ref] for field, ref in (step.refs or {}).items()}}
        try:
            written = product.call(step.action, payload, step.if_match)
        except StaleRow as stale:
            if step.action != "view_objects.update":
                raise Refusal(f"{step.action} {step.what}: {stale}; someone else changed it, run again") \
                    from stale
            written = product.call(step.action, payload, stale.current)
        if step.creates:
            ids[step.creates] = written["id"]
        journal(step.action, step.what, payload, written)
        print(f"  {number}/{len(steps)} {step.action} {step.what}", flush=True)


def published_hash(product, model: dict) -> str | None:
    """The content hash of the published revision, from the product."""
    revision = model.get("published_revision_id")
    if not revision:
        return None
    return product.call("models.compare", {"model_id": model["id"], "from_revision_id": revision,
                                           "to_revision_id": revision})["to_content_hash"]


def validated(product, model_id: str, journal, wait: float = 90.0) -> str:
    queued = product.call("models.validate", {"id": model_id})
    journal("models.validate", "model", {"id": model_id}, queued)
    target, deadline = queued["content_hash"], time.monotonic() + wait
    while True:
        run = product.call("models.get", {"id": model_id}).get("latest_validation_run") or {}
        if run.get("content_hash") == target and run.get("status") not in ("queued", "running"):
            break
        if time.monotonic() > deadline:
            raise Refusal(f"no validation result for {target[:12]} after {wait:.0f} s; run again")
        time.sleep(2)
    if run["status"] != "ok":
        raise Refusal(f"validation status {run['status']}: {json.dumps(run.get('findings'))[:600]}")
    return target


def publish(product, model_id: str, journal) -> tuple[dict, str]:
    target = validated(product, model_id, journal)
    model = product.call("models.get", {"id": model_id})
    if published_hash(product, model) == target:
        print(f"already published: {target}")
        return model, target
    done = product.call("models.publish", {"id": model_id}, model["version"])
    journal("models.publish", "model", {"id": model_id}, done)
    if done["content_hash"] != target:
        raise Refusal(f"the published hash {done['content_hash'][:12]} is not the validated hash "
                      f"{target[:12]}: the graph changed in between")
    model = product.call("models.get", {"id": model_id})
    if published_hash(product, model) != target:
        raise Refusal(f"the read-back does not show revision {done['revision_id']} as published")
    return model, target


def new_manifest(manifest: dict, model_path: Path, document: dict, model: dict, content_hash: str) -> dict:
    """The mirror after the run: what the product returned, and the digest of the committed file."""
    kinds = Counter(element["kind"] for element in document["elements"])
    stages = sum(1 for e in document["elements"] if (e.get("meta") or {}).get("type") == "stage")
    out = dict(manifest)
    if out.get("published_revision_id") != model["published_revision_id"]:
        # The recorded Board decision was taken on the earlier revision.
        out["board_decision_id"] = None
    out.update({
        "model_sha256": hashlib.sha256(model_path.read_bytes()).hexdigest(),
        "status": "published",
        "content_hash": content_hash,
        "published_revision_id": model["published_revision_id"],
        "published_version": model["version"],
        "counts": {**manifest["counts"], "capability_active": kinds["capability"],
                   "value_stream": kinds["value_stream"] - stages, "stage": stages,
                   "course_of_action": kinds["course_of_action"], "principle": kinds["principle"],
                   "outcome": kinds["outcome"]},
        "live": {"models_validate": "validated", "models_publish": "published",
                 "content_hash": content_hash},
        "model_state": "published",
        "content_hash_note": (
            "content_hash is the hash models.publish returned for published_revision_id. It covers "
            "the live row ids, so it cannot be computed from the committed model. "
            "scripts/check-programme-model-mirror.py --published-hash <hash> fails named on a mismatch."),
        "model_state_note": (
            "The published revision holds the committed model: scripts/publish-programme-model.py "
            "found no difference between the two before it published, and wrote this file from what "
            "the product returned."),
    })
    return out


def run(product, manifest_path: Path, write: bool, journal=lambda *_: None) -> int:
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    model_path = manifest_path.parent / manifest["model"]
    document = json.loads(model_path.read_text(encoding="utf-8"))
    layers = loader.archimate_layers()
    live = read_live(product, manifest["model_id"])
    if live.model.get("programme_id") != manifest["programme_id"]:
        raise Refusal(f"live model {manifest['model_id']} is not anchored to programme "
                      f"{manifest['programme_id']}")
    steps = make_plan(document, live, layers)
    size = content_bytes(document, live, layers)
    counts = Counter(step.action for step in steps)
    print(f"model {live.model['id']} at version {live.model['version']}, published revision "
          f"{live.model.get('published_revision_id')}")
    print(f"writes: {len(steps)} {dict(sorted(counts.items()))}")
    print(f"revision size: about {size} of {REVISION_MAX_BYTES} bytes")
    for key, drawn in live.drawn.items():
        repeated = sorted(name for name, times in drawn.items() if times > 1)
        if repeated:
            print(f"note: {key} draws {repeated} more than once; removing a connection is gated, so "
                  "they stay")
    if size > REVISION_MAX_BYTES:
        raise Refusal(f"the graph would be about {size} bytes, over the limit of {REVISION_MAX_BYTES}")
    if not write:
        for step in steps:
            print(f"  would {step.action} {step.what}")
        print("dry run: nothing was written")
        return 0

    apply(product, steps, live, journal)
    left = make_plan(document, read_live(product, manifest["model_id"]), layers)
    if left:
        raise Refusal(f"{len(left)} differences are left after the writes, first {left[0].action} "
                      f"{left[0].what}; run again")
    model, content_hash = publish(product, manifest["model_id"], journal)
    found = product.call("models.traceability", {"model_id": model["id"]})["bindings"]["element_counts"]
    if not found["complete"]:
        raise Refusal(f"published, but the product still misses {found['missing_keys'] or found}")
    fresh = new_manifest(manifest, model_path, document, model, content_hash)
    if fresh != manifest:
        manifest_path.write_text(json.dumps(fresh, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"published revision {model['published_revision_id']} content_hash {content_hash}")
    if fresh["board_decision_id"] is None:
        print("open: the Architecture Board has not decided on this revision")
    return 0


def file_journal():
    """One JSON line per write, for the evidence."""
    path = JOURNALS / f"publish-{datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ')}.jsonl"

    def write(action: str, what: str, payload: dict, written) -> None:
        row = {"at": datetime.now(timezone.utc).isoformat(), "action": action, "what": what,
               "input": payload,
               "result": {field: written.get(field) for field in
                          ("id", "version", "revision_id", "seq", "content_hash", "job_id")
                          if isinstance(written, dict) and field in written}}
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps(row, ensure_ascii=False) + "\n")

    return write


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="publish the committed programme model")
    parser.add_argument("--apply", action="store_true", help="write; without it nothing is written")
    parser.add_argument("--manifest", type=Path, default=MANIFEST)
    args = parser.parse_args(argv)
    try:
        return run(Product(), args.manifest, args.apply, file_journal())
    except Refusal as refusal:
        print(f"FAIL: {refusal}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
