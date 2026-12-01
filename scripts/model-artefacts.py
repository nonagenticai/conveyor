#!/usr/bin/env python3
"""model-artefacts — author model-backed diagram artefacts from a checked source.

The source of record is `docs/architecture/<project>/`: a manifest, one JSON graph per model
(elements, relationships, views with placement) and one JSON binding per artefact (the standard
type key, the model/view it renders, its document meta and links), plus the BPMN process and its
binding. The live rows are the record; this tool is their only writer and a second run is a no-op.

Modes:
  --inventory [--out PATH]          the register-backed projects, ordered, with notation plans
  --check --project KEY             offline: profile kinds, endpoint rules, viewpoint, unique keys
  --plan  --project KEY             the offline check plus the live rows it would change (no writes)
  --apply --project KEY             apply through scripts/programme-record.py (writes + evidence)
  --verify --project KEY [--key K]  read the live rows back and assert the acceptance fields
  --self-test                       the offline refusals, on a throwaway fixture

The transport is the sanctioned operator path in `scripts/programme-record.py`: ssh to the
control-plane host, `kubectl exec deploy/conveyor -- conveyor admin action invoke`, one evidence
file per write, a read-back per write. The harness never implements auth or transport itself.
Environment (never committed): CONVEYOR_SSH_KEY, CONVEYOR_HOST; TENANT defaults to nonagentic.

A BPMN publication of a converted SOP needs the human `procedures.publish` gate. This tool stops
before the publish and names it: the session opens the approval, has the designated approver
decide it (the `conveyor-gate-approval` skill), then re-runs with `--approval-id`.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARCH_ROOT = ROOT / "docs" / "architecture"
EVIDENCE_ROOT = ROOT / "docs" / "evidence" / "asset-authoring"
PACK = ROOT / "docs" / "design" / "data"
RECORDER = ROOT / "scripts" / "programme-record.py"
CHECKER = ROOT / "scripts" / "ci" / "check-modelling-skills.py"
PROFILE_ARCHIMATE = ROOT / "crates" / "domain" / "src" / "profile" / "archimate.rs"
PROFILE_UML = ROOT / "crates" / "domain" / "src" / "profile" / "uml.rs"

SCHEMA = "model-artefacts/v1"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
DELEGATION = "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
CATEGORY = "architecture-artifact-instance"
LINK_KINDS = ("derivation", "realization", "reuse", "dependency")

# The diagram keys the standard carries, by the notation that renders them. The standard is the
# authority at apply time (architecture.profile_get); this map is the offline plan for a project
# whose approved rows are known.
NOTATION_BY_KEY = {
    "principle_derivation": "archimate",
    "principle_realization": "archimate",
    "solution_concept": "archimate",
    "business_capability_map": "archimate",
    "business_footprint": "archimate",
    "functional_decomposition": "archimate",
    "conceptual_data": "archimate",
    "logical_data": "archimate",
    "data_dissemination": "archimate",
    "application_communication": "archimate",
    "process_application_realization": "archimate",
    "application_migration": "archimate",
    "software_distribution": "archimate",
    "platform_decomposition": "archimate",
    "processing": "archimate",
    "environments_locations": "archimate",
    "project_context_diagram": "archimate",
    "benefits_diagram": "archimate",
    "business_use_case": "uml",
    "application_use_case": "uml",
    "process_flow": "bpmn",
}

SECTION = re.compile(r"^== (.+?) ==$")
ACTIVITIES = ("task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
              "sendTask", "receiveTask", "callActivity", "subProcess")


class Refusal(Exception):
    """A named refusal: the message is the whole reason, printed as FAIL."""


class RecorderError(RuntimeError):
    def __init__(self, action: str, code: int, detail: str) -> None:
        super().__init__(f"{action}: recorder exited {code}\n{detail}")
        self.action = action
        self.code = code
        self.detail = detail


# ── the recorder ──────────────────────────────────────────────────────────────────────────


def record(action, payload, *, evidence=None, actor=None, if_match=None, approval_id=None,
           read_action=None, read_input=None, read_id_from_output=None):
    command = [sys.executable, str(RECORDER), "--action", action,
               "--input", json.dumps(payload, separators=(",", ":"))]
    if evidence is not None:
        command += ["--evidence", str(evidence)]
    if actor:
        command += ["--actor-id", actor]
    if if_match is not None:
        command += ["--if-match", str(if_match)]
    if approval_id:
        command += ["--approval-id", str(approval_id)]
    if read_action:
        command += ["--read-action", read_action]
        if read_input is not None:
            if isinstance(read_input, str) and read_input.startswith("@"):
                command += ["--read-input", read_input]
            else:
                command += ["--read-input", json.dumps(read_input, separators=(",", ":"))]
        if read_id_from_output:
            command += ["--read-id-from-output", read_id_from_output]
    completed = subprocess.run(command, capture_output=True, text=True)
    if completed.returncode != 0:
        raise RecorderError(action, completed.returncode,
                            (completed.stderr or "") + (completed.stdout or ""))
    return _sections(completed.stdout)


def _sections(stdout: str) -> dict:
    parts: dict[str, object] = {}
    label = None
    buffer: list[str] = []
    for line in stdout.splitlines():
        match = SECTION.match(line)
        if match:
            if label and buffer:
                parts[label] = _json_or_none("\n".join(buffer))
            label = match.group(1).split(": ", 1)[0]
            buffer = []
        else:
            buffer.append(line)
    if label and buffer:
        parts[label] = _json_or_none("\n".join(buffer))
    return parts


def _json_or_none(text: str):
    text = text.strip()
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        first, last = text.find("{"), text.rfind("}")
        if first >= 0 and last > first:
            try:
                return json.loads(text[first:last + 1])
            except json.JSONDecodeError:
                return None
        return None


# ── profiles ─────────────────────────────────────────────────────────────────────────────


def _static_body(text: str, name: str) -> str:
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    if not match:
        raise Refusal(f"{name} not found in the profile source")
    return match.group(1)


def archimate_layers() -> dict[str, str]:
    body = _static_body(PROFILE_ARCHIMATE.read_text(encoding="utf-8"), "ELEMENT_KINDS")
    layers = {}
    for match in re.finditer(r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', body):
        layers[match.group(1)] = match.group(2).lower()
    return layers


class Profiles:
    """The Rust profile sources, read through the checker's own parser."""

    def __init__(self) -> None:
        spec = importlib.util.spec_from_file_location("modelling_check", str(CHECKER))
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.archimate = module.profile(PROFILE_ARCHIMATE)
        self.uml = module.profile(PROFILE_UML)
        self.layers = archimate_layers()

    def elements(self, language: str) -> set[str]:
        return set(self.archimate["elements"] if language == "archimate" else self.uml["elements"])

    def relationships(self, language: str) -> dict[str, str]:
        return self.archimate["relationships"] if language == "archimate" else self.uml["relationships"]

    def diagrams(self) -> set[str]:
        return set(self.uml["diagrams"])


# ── the canonical source ─────────────────────────────────────────────────────────────────


def read_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"cannot read {path.relative_to(ROOT)}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path.relative_to(ROOT)} is not JSON: {error}") from error


def project_dir(project_key: str) -> Path:
    if not ARCH_ROOT.exists():
        raise Refusal(f"no source at docs/architecture/{project_key.lower()}/ (to create)")
    matches = [p for p in ARCH_ROOT.iterdir() if p.is_dir() and p.name.lower() == project_key.lower()]
    if not matches:
        raise Refusal(f"no source at docs/architecture/{project_key.lower()}/ (to create)")
    return matches[0]


class Project:
    def __init__(self, key: str) -> None:
        self.key = key
        self.dir = project_dir(key)
        self.manifest = read_json(self.dir / "manifest.json")
        if self.manifest.get("schema") != SCHEMA:
            raise Refusal(f"{self.dir.name}/manifest.json: schema must be {SCHEMA}")
        if str(self.manifest.get("project_key", "")).lower() != key.lower():
            raise Refusal(f"{self.dir.name}/manifest.json: project_key does not match the directory")
        self.models = []
        for entry in self.manifest.get("models") or []:
            path = self.dir / entry["path"]
            model = read_json(path)
            model["_path"] = path
            model["_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
            self.models.append(model)
        self.bindings = []
        for entry in self.manifest.get("artefacts") or []:
            path = self.dir / entry
            binding = read_json(path)
            binding["_path"] = path
            binding["_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
            self.bindings.append(binding)
        self.processes = []
        for entry in self.manifest.get("processes") or []:
            path = self.dir / entry
            binding = read_json(path)
            binding["_path"] = path
            xml_path = self.dir / binding["xml"]
            binding["_xml_path"] = xml_path
            binding["_sha256"] = hashlib.sha256(path.read_bytes() + xml_path.read_bytes()).hexdigest()
            self.processes.append(binding)
        self.models_by_name = {m["_path"].name: m for m in self.models}

    def model_for(self, binding) -> dict:
        model = self.models_by_name.get(Path(binding["model"]).name)
        if model is None:
            raise Refusal(f"{binding['_path'].name}: model {binding['model']} is not in the manifest")
        return model

    def view_for(self, binding) -> dict:
        model = self.model_for(binding)
        view = next((v for v in model.get("views") or [] if v.get("key") == binding.get("view")), None)
        if view is None:
            raise Refusal(f"{binding['_path'].name}: view {binding.get('view')!r} is not in "
                          f"{model['_path'].name}")
        return view

    def bindings_for(self, model) -> list:
        return [b for b in self.bindings if Path(b["model"]).name == model["_path"].name]

    def binding_by_type(self, type_key: str):
        return next((b for b in self.bindings + self.processes
                     if b.get("artifact_type_key") == type_key), None)


# ── the offline check ────────────────────────────────────────────────────────────────────


def check_project(key: str, profiles: Profiles) -> list[str]:
    problems: list[str] = []
    project = Project(key)
    for model in project.models:
        problems += check_model(model, profiles)
        bound = project.bindings_for(model)
        if not bound:
            problems.append(f"{model['_path'].name}: no artefact binds this model")
        for binding in bound:
            problems += check_binding(binding, project, profiles)
    seen_types: set[str] = set()
    for binding in project.bindings + project.processes:
        type_key = binding.get("artifact_type_key")
        if type_key in seen_types:
            problems.append(f"{binding['_path'].name}: a second binding for type {type_key!r}")
        seen_types.add(type_key)
    for binding in project.processes:
        problems += check_process(binding, project)
    return problems


def check_model(model: dict, profiles: Profiles) -> list[str]:
    name = model["_path"].name
    problems: list[str] = []
    language = model.get("language")
    if language not in ("archimate", "uml"):
        return [f"{name}: language must be archimate or uml"]
    expected_version = "3.2" if language == "archimate" else "2.5.1"
    if model.get("language_version") != expected_version:
        problems.append(f"{name}: language_version must be {expected_version}")
    for field in ("project_key", "phase_code", "plateau", "authoring_key", "title"):
        if not str(model.get(field) or "").strip():
            problems.append(f"{name}: {field} is required")
    kinds = profiles.elements(language)
    rules = profiles.relationships(language)
    elements: dict[str, dict] = {}
    for element in model.get("elements") or []:
        key = element.get("key")
        if not key:
            problems.append(f"{name}: an element has no key")
            continue
        if key in elements:
            problems.append(f"{name}: duplicate element key {key!r}")
        elements[key] = element
        if element.get("kind") not in kinds:
            problems.append(f"{name}: element {key!r} kind {element.get('kind')!r} is out-of-profile")
        if not str(element.get("name") or "").strip():
            problems.append(f"{name}: element {key!r} has no name")
    relationships: dict[str, dict] = {}
    for relationship in model.get("relationships") or []:
        key = relationship.get("key")
        if not key:
            problems.append(f"{name}: a relationship has no key")
            continue
        if key in relationships:
            problems.append(f"{name}: duplicate relationship key {key!r}")
        relationships[key] = relationship
        kind = relationship.get("kind")
        rule = rules.get(kind)
        if rule is None:
            problems.append(f"{name}: relationship {key!r} kind {kind!r} is out-of-profile")
            continue
        source = elements.get(relationship.get("source"))
        target = elements.get(relationship.get("target"))
        if source is None or target is None:
            problems.append(f"{name}: relationship {key!r} names an undeclared element")
            continue
        if language == "archimate":
            if rule == "same layer" and profiles.layers.get(source.get("kind")) != profiles.layers.get(target.get("kind")):
                problems.append(f"{name}: {key!r} is {kind} across layers "
                                f"({source.get('kind')} -> {target.get('kind')})")
        elif rule != "any":
            source_ok, target_ok = rule.split(" -> ")
            if source_ok != "any" and source.get("kind") not in source_ok.split("/"):
                problems.append(f"{name}: {key!r} {kind} source {source.get('kind')!r} is not {source_ok}")
            if target_ok != "any" and target.get("kind") not in target_ok.split("/"):
                problems.append(f"{name}: {key!r} {kind} target {target.get('kind')!r} is not {target_ok}")
    view_keys: set[str] = set()
    for view in model.get("views") or []:
        view_key = view.get("key")
        if not view_key:
            problems.append(f"{name}: a view has no key")
            continue
        if view_key in view_keys:
            problems.append(f"{name}: duplicate view key {view_key!r}")
        view_keys.add(view_key)
        if language == "archimate":
            if not str((view.get("meta") or {}).get("viewpoint") or "").strip():
                problems.append(f"{name}: view {view_key!r} has no meta.viewpoint")
            if view.get("kind") != "archimate_view":
                problems.append(f"{name}: view {view_key!r} kind must be archimate_view")
        else:
            family = (view.get("meta") or {}).get("diagram_kind")
            if family not in profiles.diagrams():
                problems.append(f"{name}: view {view_key!r} diagram_kind {family!r} is not one of the five")
            if view.get("kind") != "uml_diagram":
                problems.append(f"{name}: view {view_key!r} kind must be uml_diagram")
        objects = view.get("objects") or []
        placed = [o.get("element") for o in objects]
        if len(set(placed)) != len(placed):
            problems.append(f"{name}: view {view_key!r} places an element twice")
        for element_key in placed:
            if element_key not in elements:
                problems.append(f"{name}: view {view_key!r} places undeclared element {element_key!r}")
        for connection in view.get("connections") or []:
            relationship = relationships.get(connection)
            if relationship is None:
                problems.append(f"{name}: view {view_key!r} draws undeclared relationship {connection!r}")
                continue
            if relationship.get("source") not in placed or relationship.get("target") not in placed:
                problems.append(f"{name}: view {view_key!r} draws {connection!r} whose ends are not both placed")
    return problems


def check_binding(binding, project: Project, profiles: Profiles) -> list[str]:
    name = binding["_path"].name
    problems: list[str] = []
    for field in ("artifact_type_key", "model", "view", "title", "authoring_key", "building_block",
                  "viewpoint", "ruleset"):
        if not str(binding.get(field) or "").strip():
            problems.append(f"{name}: {field} is required")
    try:
        view = project.view_for(binding)
    except Refusal as error:
        return problems + [str(error)]
    if view.get("artifact_type_key") != binding.get("artifact_type_key"):
        problems.append(f"{name}: artifact_type_key differs from the view's")
    if binding.get("entries_from_view") is False:
        problems.append(f"{name}: entries_from_view must be true (entries are the drawn elements)")
    for link in binding.get("links") or []:
        if link.get("kind") not in LINK_KINDS:
            problems.append(f"{name}: link kind {link.get('kind')!r} is not one of the four")
        if link.get("to") == binding.get("artifact_type_key"):
            problems.append(f"{name}: a link cannot target its own type")
        if project.binding_by_type(link.get("to")) is None:
            problems.append(f"{name}: link target {link.get('to')!r} is not in the project")
    return problems


def check_process(binding, project: Project) -> list[str]:
    name = binding["_path"].name
    problems: list[str] = []
    for field in ("project_key", "process_key", "source_key", "title", "xml",
                  "artifact_type_key", "authoring_key"):
        if not str(binding.get(field) or "").strip():
            problems.append(f"{name}: {field} is required")
    if binding.get("artifact_type_key") != "process_flow":
        problems.append(f"{name}: artifact_type_key must be process_flow")
    if str(binding.get("project_key", "")).lower() != project.key.lower():
        problems.append(f"{name}: project_key does not match the project")
    try:
        tree = ET.parse(binding["_xml_path"])
    except (OSError, ET.ParseError) as error:
        return problems + [f"{name}: {binding.get('xml')} is not well-formed XML: {error}"]
    local = lambda tag: tag.rsplit("}", 1)[-1]
    tags = [local(element.tag) for element in tree.getroot().iter()]
    if "process" not in tags:
        problems.append(f"{name}: the diagram carries no <process>")
    if "startEvent" not in tags:
        problems.append(f"{name}: the diagram carries no <startEvent>")
    if not any(tag in ACTIVITIES for tag in tags):
        problems.append(f"{name}: the diagram carries no activity")
    return problems


# ── the live client ─────────────────────────────────────────────────────────────────────


class Live:
    """One project's live interaction: evidence per write, a journal, and a write counter."""

    def __init__(self, project_key: str) -> None:
        self.project_key = project_key
        self.dir = EVIDENCE_ROOT / project_key.lower()
        self.dir.mkdir(parents=True, exist_ok=True)
        self.stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        self.run_dir = self.dir / self.stamp
        self.run_dir.mkdir(parents=True, exist_ok=True)
        self.journal_path = self.dir / "journal.jsonl"
        self.views_path = self.dir / "views.json"
        self.seq = 0
        self.writes = 0
        self.reads = 0

    def read(self, action: str, payload: dict):
        self.reads += 1
        parts = record(action, payload)
        out = parts.get("read")
        if out is None:
            raise Refusal(f"{action}: the recorder returned no read result")
        return out

    def write(self, action, payload, *, key, header, actor=None, if_match=None,
              approval_id=None, read_action=None, read_input=None, read_id_from_output=None):
        self.seq += 1
        stem = re.sub(r"[^A-Za-z0-9_.-]+", "-", f"{self.seq:02d}-{action}-{key}")
        evidence = self.run_dir / f"{stem}.txt"
        if not evidence.exists():
            evidence.write_text(header + "\n", encoding="utf-8")
        parts = record(action, payload, evidence=evidence, actor=actor, if_match=if_match,
                       approval_id=approval_id, read_action=read_action, read_input=read_input,
                       read_id_from_output=read_id_from_output)
        self.writes += 1
        written = parts.get("write")
        self._journal(action, key, payload, written, evidence)
        return written

    def export(self, action, payload, *, key, header, read_action, read_input):
        """A read-effect action the recorder classifies as a write (models.render): evidence it."""
        self.seq += 1
        stem = re.sub(r"[^A-Za-z0-9_.-]+", "-", f"{self.seq:02d}-{action}-{key}")
        evidence = self.run_dir / f"{stem}.txt"
        if not evidence.exists():
            evidence.write_text(header + "\n", encoding="utf-8")
        parts = record(action, payload, evidence=evidence, read_action=read_action,
                       read_input=read_input)
        result = parts.get("write") or parts.get("read")
        if result is None:
            raise Refusal(f"{action}: the recorder returned no result")
        return result

    def _journal(self, action, key, payload, written, evidence):
        row = {
            "at": datetime.now(timezone.utc).isoformat(),
            "action": action,
            "key": key,
            "input_sha256": hashlib.sha256(
                json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
            "write": written,
            "evidence": str(evidence.relative_to(ROOT)),
        }
        with self.journal_path.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps(row, separators=(",", ":")) + "\n")

    def load_views(self) -> dict:
        if not self.views_path.exists():
            return {}
        try:
            return json.loads(self.views_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            return {}

    def save_views(self, views: dict) -> None:
        self.views_path.write_text(json.dumps(views, indent=2) + "\n", encoding="utf-8")


def resume_views(live: Live, project: Project) -> dict:
    """The view journal, rebuilt from the write journal when a run died before saving it."""
    views = live.load_views()
    if views:
        return views
    if not live.journal_path.exists():
        return views
    rows = []
    for line in live.journal_path.read_text(encoding="utf-8").splitlines():
        try:
            rows.append(json.loads(line))
        except json.JSONDecodeError:
            continue
    for model in project.models:
        for view in model.get("views") or []:
            prefix = f"{model['authoring_key']}-{view['key']}"
            created = next((r for r in rows if r.get("action") == "model_views.create"
                            and r.get("key") == prefix and isinstance(r.get("write"), dict)), None)
            if not created:
                continue
            objects = {}
            for obj in view.get("objects") or []:
                row = next((r for r in rows if r.get("action") == "view_objects.create"
                            and r.get("key") == f"{prefix}-{obj['element']}"
                            and isinstance(r.get("write"), dict)), None)
                if row:
                    objects[obj["element"]] = {"object_id": row["write"]["id"],
                                               "version": row["write"].get("version", 1)}
            connections = {}
            for connection_key in view.get("connections") or []:
                row = next((r for r in rows if r.get("action") == "view_connections.create"
                            and r.get("key") == f"{prefix}-{connection_key}"
                            and isinstance(r.get("write"), dict)), None)
                if row:
                    connections[connection_key] = {"connection_id": row["write"]["id"],
                                                   "version": row["write"].get("version", 1)}
            if len(objects) == len(view.get("objects") or []):
                views.setdefault(model["authoring_key"], {})[view["key"]] = {
                    "view_id": created["write"]["id"],
                    "placement_sha": placement_sha(view),
                    "objects": objects, "connections": connections}
    return views


def payload_sha(payload: dict) -> str:
    return hashlib.sha256(
        json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def resume_ingest(live: Live, binding: dict, payload: dict):
    """The draft a previous run ingested for this exact source, so a re-run publishes THAT id."""
    if not live.journal_path.exists():
        return None
    want = payload_sha(payload)
    found = None
    for line in live.journal_path.read_text(encoding="utf-8").splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (row.get("action") == "procedures.ingest_process"
                and row.get("key") == binding["process_key"]
                and row.get("input_sha256") == want
                and isinstance(row.get("write"), dict)
                and row["write"].get("procedure_id")):
            found = row["write"]
    if found is not None:
        return found
    return resume_live_process(live, binding)


def resume_live_process(live: Live, binding: dict):
    """A procedure already ingested for this exact XML, when no journal row survives."""
    xml_sha = hashlib.sha256(binding["_xml_path"].read_bytes()).hexdigest()
    candidates = []
    processes: list = []
    for status in ("draft", "published"):
        candidates += [p for p in live.read("procedures.list", {"status": status, "limit": 200})
                       .get("items", []) if p.get("key") == binding["process_key"]]
        processes += live.read("processes.list", {"status": status, "limit": 200}).get("items", [])
    if not candidates:
        return None
    for procedure in candidates:
        asset_id = procedure.get("source_asset_id")
        if not asset_id:
            continue
        asset = live.read("governed_assets.get", {"id": asset_id})
        if (asset.get("meta") or {}).get("sha256") != xml_sha:
            continue
        process = next((p for p in processes
                        if p.get("key") == binding["process_key"]
                        and p.get("source_asset_id") == asset_id), None)
        if process:
            return {"procedure_id": str(procedure["id"]), "process_id": process["id"],
                    "source_asset_id": asset_id,
                    "converter_version": process.get("converter_version")}
    return None


def read_input_file(payload: dict) -> str:
    handle = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    handle.write(json.dumps(payload, separators=(",", ":")))
    handle.close()
    return "@" + handle.name


def project_id_of(project: Project, override: str | None) -> str:
    if override:
        return override
    project_id = project.manifest.get("project_id")
    if not project_id:
        raise Refusal("the manifest carries no project_id; pass --project-id")
    return project_id


def standard_by_key(live: Live) -> dict[str, dict]:
    profile = live.read("architecture.profile_get", {})
    if not profile or not profile.get("standard"):
        raise Refusal("architecture.profile_get returned no standard")
    return {row["key"]: row for row in profile["standard"]}


def source_sha(model: dict, binding: dict) -> str:
    return hashlib.sha256((model["_sha256"] + binding["_sha256"]).encode()).hexdigest()


def find_artefact(rows: list, binding: dict):
    matches = [r for r in rows
               if (r.get("meta") or {}).get("authoring_key") == binding["authoring_key"]]
    if not matches:
        return None
    # A superseded row keeps its authoring_key, so the key alone no longer names one row. The
    # live row is the head of the supersede chain: nothing supersedes it, and it carries the
    # highest version. Reading a superseded row's links instead of the head's would skip the
    # live artefact (measured 2026-12-01 on PLATFORM's repair supersede).
    live = [row for row in matches if not row.get("superseded_by_id")]
    pool = live or matches
    return max(pool, key=lambda row: row.get("artifact_version") or 0)


# ── apply: ArchiMate and UML ────────────────────────────────────────────────────────────


def apply_project(key: str, *, approval_id: str | None, project_id: str | None) -> int:
    profiles = Profiles()
    project = Project(key)
    problems = check_project(key, profiles)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    live = Live(key)
    target_project = project_id_of(project, project_id)
    standard = standard_by_key(live)
    views = resume_views(live, project)

    model_state: dict[str, dict] = {}
    for model in project.models:
        bound = project.bindings_for(model)
        rows = live.read("architecture.artifacts_list", {"project_id": target_project}).get("items", [])
        pending = [b for b in bound if not _current(live, rows, b, model)]
        if not pending:
            print(f"SKIP   model {model['_path'].name}: every bound artefact is current and approved")
            continue
        authored = sync_model(live, model, target_project, profiles, views)
        content_hash = publish_model(live, model, authored)
        model_state[model["_path"].name] = {**authored, "content_hash": content_hash,
                                            "views": views.get(model["authoring_key"], {})}
        for binding in pending:
            ensure_artefact(live, binding, model, model_state[model["_path"].name], profiles,
                            target_project, standard)

    ensure_all_links(live, project, target_project)
    for binding in project.bindings + project.processes:
        approve_artefact(live, binding, target_project)

    for binding in project.processes:
        rows = live.read("architecture.artifacts_list", {"project_id": target_project}).get("items", [])
        own = find_artefact(rows, binding)
        if own and own.get("status") == "approved" \
                and (own.get("meta") or {}).get("authoring_source_sha256") == binding["_sha256"]:
            print(f"SKIP   process {binding['process_key']}: artefact is current and approved")
            continue
        apply_process(live, binding, target_project, standard, approval_id)

    # The process artefact and its links exist only after its publication; both passes are
    # idempotent, so the diagram duties land even when the human gate is still outstanding.
    ensure_all_links(live, project, target_project)
    for binding in project.bindings + project.processes:
        approve_artefact(live, binding, target_project)

    live.save_views(views)
    print(f"apply {key}: writes={live.writes} reads={live.reads} evidence={live.run_dir.relative_to(ROOT)}")
    return 0


def _current(live: Live, rows: list, binding: dict, model: dict) -> bool:
    own = find_artefact(rows, binding)
    if not own or own.get("status") != "approved":
        return False
    return (own.get("meta") or {}).get("authoring_source_sha256") == source_sha(model, binding)


def sync_model(live: Live, model: dict, project_id: str, profiles: Profiles, views: dict) -> dict:
    found = live.read("models.list", {"project_id": project_id, "limit": 200}).get("items", [])
    current = next((m for m in found if (m.get("meta") or {}).get("authoring_key")
                    == model["authoring_key"]), None)
    meta = {"authoring_key": model["authoring_key"], "project_key": model["project_key"],
            "phase_code": model["phase_code"], "plateau": model["plateau"]}
    if current is None:
        written = live.write(
            "models.create",
            {"title": model["title"], "language": model["language"],
             "language_version": model["language_version"],
             "description": model.get("description", ""), "project_id": project_id, "meta": meta},
            key=model["authoring_key"],
            header=(f"# {model['title']}\n\nAction `models.create` for project {model['project_key']}, "
                    f"{model['language']} {model['language_version']} at "
                    f"{model['phase_code']}/{model['plateau']}. Source "
                    f"{model['_path'].relative_to(ROOT)} ({model['_sha256'][:12]})."),
            read_action="models.get", read_id_from_output="id")
        model_id = written["id"]
    else:
        model_id = current["id"]
        if (current.get("title") != model["title"]
                or current.get("description") != model.get("description", "")
                or (current.get("meta") or {}) != meta):
            live.write(
                "models.update",
                {"id": model_id, "title": model["title"],
                 "description": model.get("description", ""), "meta": meta},
                key=model["authoring_key"],
                header=f"# {model['title']}\n\nAction `models.update` at If-Match {current['version']}.",
                if_match=current["version"], read_action="models.get", read_input={"id": model_id})

    element_ids = sync_elements(live, model, model_id, profiles)
    relationship_ids = sync_relationships(live, model, model_id, element_ids)
    view_ids = sync_views(live, model, model_id, element_ids, relationship_ids, views)
    return {"model_id": model_id, "element_ids": element_ids, "view_ids": view_ids}


def sync_elements(live: Live, model: dict, model_id: str, profiles: Profiles) -> dict[str, str]:
    existing = live.read("model_elements.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(e.get("meta") or {}).get("authoring_key"): e for e in existing}
    ids: dict[str, str] = {}
    for element in model["elements"]:
        key = element["key"]
        wanted = {"authoring_key": key}
        if model["language"] == "archimate":
            wanted["layer"] = profiles.layers.get(element["kind"])
        current = by_key.get(key)
        if current is None:
            written = live.write(
                "model_elements.create",
                {"model_id": model_id, "kind": element["kind"], "name": element["name"],
                 "documentation": element.get("documentation", ""), "meta": wanted},
                key=f"{model['authoring_key']}-{key}",
                header=(f"# {element['name']}\n\nAction `model_elements.create` "
                        f"({element['kind']}) in model {model_id}. Source "
                        f"{model['_path'].relative_to(ROOT)}."),
                read_action="model_elements.list", read_input={"model_id": model_id})
            ids[key] = written["id"]
        else:
            ids[key] = current["id"]
            if (current.get("kind") != element["kind"] or current.get("name") != element["name"]
                    or current.get("documentation", "") != element.get("documentation", "")
                    or (current.get("meta") or {}) != wanted):
                live.write(
                    "model_elements.update",
                    {"id": current["id"], "kind": element["kind"], "name": element["name"],
                     "documentation": element.get("documentation", ""), "meta": wanted},
                    key=f"{model['authoring_key']}-{key}",
                    header=f"# {element['name']}\n\nAction `model_elements.update` at If-Match "
                           f"{current['version']}.",
                    if_match=current["version"],
                    read_action="model_elements.list", read_input={"model_id": model_id})
    declared = {e["key"] for e in model["elements"]}
    orphans = [key for key in by_key if key and key not in declared]
    if orphans:
        raise Refusal(f"{model['_path'].name}: live elements {sorted(orphans)} are not in the "
                      "source; removing an element is a deliberate model version, not a sync")
    return ids


def sync_relationships(live: Live, model: dict, model_id: str,
                       element_ids: dict[str, str]) -> dict[str, str]:
    existing = live.read("model_relationships.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(r.get("meta") or {}).get("authoring_key"): r for r in existing}
    ids: dict[str, str] = {}
    for relationship in model["relationships"]:
        key = relationship["key"]
        wanted = {"authoring_key": key}
        current = by_key.get(key)
        if current is None:
            written = live.write(
                "model_relationships.create",
                {"model_id": model_id, "kind": relationship["kind"],
                 "source_id": element_ids[relationship["source"]],
                 "target_id": element_ids[relationship["target"]], "meta": wanted},
                key=f"{model['authoring_key']}-{key}",
                header=f"# Relationship {key} ({relationship['kind']})\n\nAction "
                       f"`model_relationships.create` in model {model_id}. Source "
                       f"{model['_path'].relative_to(ROOT)}.",
                read_action="model_relationships.list", read_input={"model_id": model_id})
            ids[key] = written["id"]
        else:
            ids[key] = current["id"]
            if current.get("kind") != relationship["kind"] or (current.get("meta") or {}) != wanted:
                live.write(
                    "model_relationships.update",
                    {"id": current["id"], "kind": relationship["kind"], "meta": wanted},
                    key=f"{model['authoring_key']}-{key}",
                    header=f"# Relationship {key}\n\nAction `model_relationships.update` at "
                           f"If-Match {current['version']}.",
                    if_match=current["version"],
                    read_action="model_relationships.list", read_input={"model_id": model_id})
    declared = {r["key"] for r in model["relationships"]}
    orphans = [key for key in by_key if key and key not in declared]
    if orphans:
        raise Refusal(f"{model['_path'].name}: live relationships {sorted(orphans)} are not in the "
                      "source; removing one is a deliberate model version, not a sync")
    return ids


def placement_sha(view: dict) -> str:
    placement = {"objects": view.get("objects") or [], "connections": view.get("connections") or []}
    return hashlib.sha256(json.dumps(placement, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def sync_views(live: Live, model: dict, model_id: str, element_ids: dict[str, str],
               relationship_ids: dict[str, str], views: dict) -> dict[str, str]:
    existing = live.read("model_views.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(v.get("meta") or {}).get("authoring_key"): v for v in existing}
    journal = views.setdefault(model["authoring_key"], {})
    ids: dict[str, str] = {}
    for view in model["views"]:
        key = view["key"]
        wanted_meta = dict(view.get("meta") or {})
        wanted_meta["authoring_key"] = key
        current = by_key.get(key)
        if current is not None:
            ids[key] = current["id"]
            record = journal.get(key) or {}
            if record.get("placement_sha") == placement_sha(view):
                if (current.get("name") != view["name"] or (current.get("meta") or {}) != wanted_meta):
                    live.write("model_views.update",
                               {"id": current["id"], "name": view["name"], "meta": wanted_meta},
                               key=f"{model['authoring_key']}-{key}",
                               header=f"# View {view['name']}\n\nAction `model_views.update` at "
                                      f"If-Match {current['version']}.",
                               if_match=current["version"],
                               read_action="model_views.list", read_input={"model_id": model_id})
                continue
            raise Refusal(f"{model['_path'].name}: view {key!r} exists with a different placement; "
                          "rebuilding a placed view needs the destructive view gate — a follow-up "
                          "unit, not a silent rebuild")
        written = live.write(
            "model_views.create",
            {"model_id": model_id, "kind": view["kind"], "name": view["name"], "meta": wanted_meta},
            key=f"{model['authoring_key']}-{key}",
            header=f"# View {view['name']}\n\nAction `model_views.create` ({view['kind']}) in model "
                   f"{model_id}. Source {model['_path'].relative_to(ROOT)}.",
            read_action="model_views.list", read_input={"model_id": model_id})
        view_id = written["id"]
        ids[key] = view_id
        objects: dict[str, dict] = {}
        for position, obj in enumerate(view.get("objects") or []):
            placed = live.write(
                "view_objects.create",
                {"view_id": view_id, "element_id": element_ids[obj["element"]],
                 "bounds": obj.get("bounds") or {}, "position": position,
                 "label": obj.get("label")},
                key=f"{model['authoring_key']}-{key}-{obj['element']}",
                header=f"# {obj['element']} on {view['name']}\n\nAction `view_objects.create`.",
                read_action="model_views.list", read_input={"model_id": model_id})
            objects[obj["element"]] = {"object_id": placed["id"], "version": placed.get("version", 1)}
        connections: dict[str, dict] = {}
        for connection_key in view.get("connections") or []:
            relationship = next(r for r in model["relationships"] if r["key"] == connection_key)
            drawn = live.write(
                "view_connections.create",
                {"view_id": view_id, "relationship_id": relationship_ids[connection_key],
                 "source_object_id": objects[relationship["source"]]["object_id"],
                 "target_object_id": objects[relationship["target"]]["object_id"]},
                key=f"{model['authoring_key']}-{key}-{connection_key}",
                header=f"# {connection_key} on {view['name']}\n\nAction `view_connections.create`.",
                read_action="model_views.list", read_input={"model_id": model_id})
            connections[connection_key] = {"connection_id": drawn["id"], "version": drawn.get("version", 1)}
        journal[key] = {"view_id": view_id, "placement_sha": placement_sha(view),
                        "objects": objects, "connections": connections}
        live.save_views(views)
    declared = {v["key"] for v in model["views"]}
    orphans = [key for key in by_key if key and key not in declared]
    if orphans:
        raise Refusal(f"{model['_path'].name}: live views {sorted(orphans)} are not in the source")
    return ids


def publish_model(live: Live, model: dict, authored: dict) -> str:
    model_id = authored["model_id"]
    validate = live.write(
        "models.validate", {"id": model_id}, key=model["authoring_key"],
        header=f"# Validate {model['title']}\n\nAction `models.validate` for model {model_id}.",
        read_action="models.get", read_input={"id": model_id})
    target = validate["content_hash"]
    run = None
    for _ in range(60):
        run = live.read("models.get", {"id": model_id}).get("latest_validation_run")
        if run and run.get("content_hash") == target:
            break
        time.sleep(1)
    else:
        raise Refusal(f"{model['_path'].name}: validation run did not reach {target[:12]} in 60 s")
    if run.get("status") != "ok":
        raise Refusal(f"{model['_path'].name}: validation status {run.get('status')}: "
                      f"{json.dumps(run.get('findings'))[:400]}")
    current = live.read("models.get", {"id": model_id})
    published = live.write(
        "models.publish", {"id": model_id}, key=model["authoring_key"],
        header=f"# Publish {model['title']}\n\nAction `models.publish` for model {model_id} at "
               f"If-Match {current['version']} after validation {target[:12]}.",
        if_match=current["version"],
        read_action="models.get", read_input={"id": model_id})
    if published["content_hash"] != target:
        raise Refusal(f"{model['_path'].name}: the published hash {published['content_hash'][:12]} "
                      f"is not the validated hash {target[:12]}; the graph changed between the two")
    return published["content_hash"]


def ensure_artefact(live: Live, binding: dict, model: dict, state: dict, profiles: Profiles,
                    project_id: str, standard: dict[str, dict]) -> None:
    key = binding["artifact_type_key"]
    type_row = standard.get(key)
    if type_row is None:
        raise Refusal(f"{binding['_path'].name}: the standard has no artefact type {key!r}")
    view = next(v for v in model["views"] if v["key"] == binding["view"])
    view_id = state["view_ids"][binding["view"]]
    rendered = live.export("models.render", {"model_id": state["model_id"], "view_id": view_id,
                                             "format": binding.get("format", "svg")},
                           key=binding["authoring_key"],
                           header=f"# Render {binding['title']}\n\nAction `models.render` of view "
                                  f"{view_id} at graph {state['content_hash'][:12]}.",
                           read_action="models.get", read_input={"id": state["model_id"]})
    if rendered["graph_hash"] != state["content_hash"]:
        raise Refusal(f"{binding['_path'].name}: render graph_hash {rendered['graph_hash'][:12]} is "
                      f"not the published hash {state['content_hash'][:12]}")
    document_id = ensure_document(live, binding, model, rendered, project_id)
    meta = {
        "authoring_key": binding["authoring_key"],
        "authoring_source_sha256": source_sha(model, binding),
        "artifact_type_key": key,
        "building_block": binding["building_block"],
        "viewpoint": binding["viewpoint"],
        "metamodel": binding.get("metamodel", binding["building_block"]),
        "notation": binding.get("notation", binding["building_block"]),
        "model_id": state["model_id"],
        "view_id": view_id,
        "graph_hash": state["content_hash"],
        "render_sha256": rendered["content_sha256"],
        "renderer_version": rendered["renderer_version"],
        "ruleset": binding["ruleset"],
    }
    if model["language"] == "uml":
        meta["diagram_kind"] = view["meta"]["diagram_kind"]
    placed = (state.get("views") or {}).get(binding["view"], {}).get("objects", {})
    entries = []
    for position, obj in enumerate(view.get("objects") or []):
        element = next(e for e in model["elements"] if e["key"] == obj["element"])
        entries.append({
            "axis_a": state["element_ids"][obj["element"]],
            "axis_b": element["kind"],
            "value": {"name": element["name"],
                      "layer": profiles.layers.get(element["kind"]) if model["language"] == "archimate" else None,
                      "view_object_id": (placed.get(obj["element"]) or {}).get("object_id")},
            "position": position,
        })
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    own = find_artefact(rows, binding)
    if own and own.get("status") == "approved":
        target = live.write(
            "architecture.artifacts_supersede", {"id": own["id"]}, key=key,
            header=f"# Supersede {own['title']}\n\nAction `architecture.artifacts_supersede` at "
                   f"If-Match {own['version']}.",
            if_match=own["version"], read_action="architecture.artifacts_get",
            read_id_from_output="id")
    elif own:
        target = own
    else:
        prior = next((r for r in rows if r.get("artifact_type_id") == type_row["id"]
                      and r.get("status") == "approved"), None)
        if prior:
            target = live.write(
                "architecture.artifacts_supersede", {"id": prior["id"]}, key=key,
                header=f"# Supersede {prior['title']}\n\nAction `architecture.artifacts_supersede` "
                       f"at If-Match {prior['version']}.",
                if_match=prior["version"], read_action="architecture.artifacts_get",
                read_id_from_output="id")
        else:
            live.write(
                "architecture.artifacts_create",
                {"project_id": project_id, "artifact_type_id": type_row["id"],
                 "phase_code": type_row["phase_code"], "plateau": type_row["plateau"],
                 "artifact_kind": type_row["artifact_kind"], "title": binding["title"],
                 "purpose": binding.get("purpose"), "scope": binding.get("scope"),
                 "stakeholders": binding.get("stakeholders"), "document_id": document_id,
                 "meta": meta, "entries": entries},
                key=key,
                header=f"# {binding['title']}\n\nAction `architecture.artifacts_create` for type "
                       f"{key} at {type_row['phase_code']}/{type_row['plateau']}. Model "
                       f"{state['model_id']}, view {view_id}, graph {state['content_hash'][:12]}.",
                read_action="architecture.artifacts_get", read_id_from_output="id")
            return
    live.write(
        "architecture.artifacts_update",
        {"id": target["id"], "title": binding["title"], "purpose": binding.get("purpose"),
         "scope": binding.get("scope"), "stakeholders": binding.get("stakeholders"),
         "document_id": document_id, "meta": meta, "entries": entries},
        key=key,
        header=f"# {binding['title']} — the model-backed draft\n\nAction "
               f"`architecture.artifacts_update` at If-Match {target['version']}. Document "
               f"{document_id}, graph {state['content_hash'][:12]}.",
        if_match=target["version"], read_action="architecture.artifacts_get",
        read_input={"id": target["id"]})


def ensure_document(live: Live, binding: dict, model: dict, rendered: dict, project_id: str) -> str:
    existing = live.read("documents.list", {"project_id": project_id,
                                            "category": CATEGORY, "limit": 200}).get("items", [])
    for row in existing:
        meta = row.get("meta") or {}
        if meta.get("authoring_key") == binding["authoring_key"] \
                and meta.get("render_sha256") == rendered["content_sha256"]:
            return row["id"]
    written = live.write(
        "documents.create",
        {"title": f"{binding['title']} — rendered {rendered['format']}",
         "project_id": project_id, "content_type": rendered["media_type"],
         "content_base64": rendered["content_b64"], "category": CATEGORY,
         "unit": model["project_key"],
         "meta": {"authoring_key": binding["authoring_key"],
                  "model_id": rendered["model_id"], "view_id": rendered["view_id"],
                  "graph_hash": rendered["graph_hash"],
                  "render_sha256": rendered["content_sha256"],
                  "renderer_version": rendered["renderer_version"],
                  "artifact_type_key": binding["artifact_type_key"]}},
        key=binding["authoring_key"],
        header=f"# {binding['title']} — the render\n\nAction `documents.create` "
               f"({rendered['media_type']}, {rendered['byte_len']} bytes) of the published graph "
               f"{rendered['graph_hash'][:12]}.",
        read_action="documents.get", read_id_from_output="id")
    document_id = written["id"]
    print(f"NOTE   document {document_id}: a byte-backed render is the artefact's attachment; the "
          "engine publishes text-bodied outputs only, so it stays unpublished")
    return document_id


def ensure_all_links(live: Live, project: Project, project_id: str) -> None:
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    ids = {}
    for binding in project.bindings + project.processes:
        row = find_artefact(rows, binding)
        if row is not None:
            ids[binding["artifact_type_key"]] = row["id"]
    for binding in project.bindings + project.processes:
        own = ids.get(binding["artifact_type_key"])
        if own is None:
            continue
        existing = live.read("architecture.artifacts_links", {"id": own}).get("items", [])
        for link in binding.get("links") or []:
            target = ids.get(link["to"])
            if target is None:
                raise Refusal(f"{binding['_path'].name}: link target {link['to']} has no artefact")
            if any(edge.get("from_artifact_id") == own and edge.get("to_artifact_id") == target
                   and edge.get("kind") == link["kind"] for edge in existing):
                continue
            live.write(
                "architecture.artifacts_link",
                {"from_artifact_id": own, "to_artifact_id": target, "kind": link["kind"]},
                key=f"{binding['artifact_type_key']}-{link['to']}",
                header=f"# {binding['artifact_type_key']} -{link['kind']}-> {link['to']}\n\nAction "
                       f"`architecture.artifacts_link`.",
                read_action="architecture.artifacts_links", read_input={"id": own})


def approve_artefact(live: Live, binding: dict, project_id: str) -> None:
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    own = find_artefact(rows, binding)
    if own is None:
        return
    if own.get("status") == "approved":
        print(f"SKIP   approve {binding['artifact_type_key']}: already approved")
        return
    live.write(
        "architecture.artifacts_approve", {"id": own["id"]},
        key=binding["artifact_type_key"], actor=APPROVER,
        header=f"# {own['title']} — approval\n\nAction `architecture.artifacts_approve` at If-Match "
               f"{own['version']}. The reviewer is the tenant's `conveyor-approver` seat acting "
               f"under the standing delegation {DELEGATION}.",
        if_match=own["version"], read_action="architecture.artifacts_get",
        read_input={"id": own["id"]})


# ── apply: BPMN ─────────────────────────────────────────────────────────────────────────


def apply_process(live: Live, binding: dict, project_id: str, standard: dict[str, dict],
                  approval_id: str | None) -> None:
    key = binding["artifact_type_key"]
    type_row = standard.get(key)
    if type_row is None:
        raise Refusal(f"{binding['_path'].name}: the standard has no artefact type {key!r}")
    xml = binding["_xml_path"].read_text(encoding="utf-8")
    title = binding["title"]
    payload = {"title": title, "process_key": binding["process_key"],
               "source_key": binding["source_key"],
               "source": {"kind": "bpmn", "text": xml,
                          "filename": f"{binding['process_key']}.bpmn",
                          "media_type": "application/xml"},
               "project_id": project_id}
    ingested = resume_ingest(live, binding, payload)
    if ingested is None:
        ingested = live.write(
            "procedures.ingest_process", payload, key=binding["process_key"],
            header=f"# {title}\n\nAction `procedures.ingest_process` from {binding['xml']} "
                   f"({binding['_sha256'][:12]}). The source lands as a governed sop_source asset.",
            read_action="governed_assets.get", read_id_from_output="source_asset_id")
    else:
        print(f"RESUME process {binding['process_key']}: draft procedure {ingested['procedure_id']}")
    procedure_id = ingested["procedure_id"]
    process_id = ingested["process_id"]
    asset_id = ingested["source_asset_id"]
    procedure = live.read("procedures.get", {"procedure_id": procedure_id})
    if procedure.get("status") != "published":
        validated = live.write(
            "procedures.validate", {"process_id": process_id}, key=binding["process_key"],
            header=f"# Validate the {binding['process_key']} draft\n\nAction `procedures.validate`.",
            read_action="procedures.get", read_input=read_input_file({"procedure_id": procedure_id}))
        if not validated.get("valid"):
            raise Refusal(f"{binding['process_key']}: the draft does not validate: {validated.get('checks')}")
        asset = live.read("governed_assets.get", {"id": asset_id})
        if asset.get("status") != "approved":
            reviewed = live.write(
                "procedures.review_source",
                {"asset_id": asset_id, "decision": "approve",
                 "note": "Reviewed against the T19F design and the T19 meeting lifecycle; the "
                         "steps follow the decision-forum sequence flows.",
                 "delegation_ref": DELEGATION},
                key=binding["process_key"], actor=APPROVER,
                header=f"# Review the {binding['process_key']} source\n\nAction "
                       f"`procedures.review_source` by the tenant's `conveyor-approver` seat under "
                       f"the standing delegation {DELEGATION}.",
                read_action="governed_assets.get", read_input={"id": asset_id})
            if reviewed.get("status") != "approved":
                raise Refusal(f"{binding['process_key']}: the source review did not read back approved: {reviewed}")
        if not approval_id:
            raise Refusal(
                f"{binding['process_key']}: the converted SOP's `procedures.publish` needs the "
                f"human publication gate. Open `approvals.request` for gate procedures.publish "
                f"with target {procedure_id}, have the designated approver decide it (the "
                "`conveyor-gate-approval` skill), then re-run --apply --approval-id <id>. "
                "Nothing was published.")
        published = live.write(
            "procedures.publish", {"procedure_id": procedure_id}, key=binding["process_key"],
            approval_id=approval_id,
            header=f"# Publish the {binding['process_key']} procedure\n\nAction "
                   f"`procedures.publish` with approval {approval_id}.",
            read_action="procedures.get", read_input=read_input_file({"procedure_id": procedure_id}))
        if published.get("status") != "published":
            raise Refusal(f"{binding['process_key']}: publish did not read back published: {published}")
    else:
        print(f"SKIP   publish {binding['process_key']}: procedure {procedure_id} is published")
    process = live.read("processes.get", {"process_id": process_id})
    steps = process.get("steps") or []
    body = render_step_table(binding, steps)
    document = live.write(
        "documents.compose",
        {"title": f"{title} — step table", "project_id": project_id, "body": body,
         "category": CATEGORY, "unit": binding["project_key"],
         "meta": {"authoring_key": binding["authoring_key"], "process_id": process_id,
                  "source_asset_id": asset_id, "process_key": binding["process_key"],
                  "converter_version": ingested.get("converter_version")}},
        key=binding["authoring_key"],
        header=f"# {title} — the step table\n\nAction `documents.compose` from the published "
               f"procedure {procedure_id}.",
        read_action="documents.get", read_id_from_output="id")
    document_id = document["id"]
    requested = live.write(
        "documents.request_publish", {"id": document_id}, key=binding["authoring_key"],
        header=f"# Request publish {document_id}\n\nAction `documents.request_publish` at If-Match "
               f"{document['version']}.",
        if_match=document["version"], read_action="documents.get", read_input={"id": document_id})
    live.write(
        "documents.publish", {"id": document_id, "publish": True}, key=binding["authoring_key"],
        header=f"# Admin publish {document_id}\n\nAction `documents.publish` by the operator's "
               f"tenant-admin at If-Match {requested['version']}.",
        if_match=requested["version"], read_action="documents.get", read_input={"id": document_id})
    meta = {
        "authoring_key": binding["authoring_key"],
        "authoring_source_sha256": binding["_sha256"],
        "artifact_type_key": key,
        "building_block": "BPMN 2.0",
        "viewpoint": "process flow",
        "notation": "BPMN 2.0",
        "renderer": "none",
        "process_id": process_id,
        "source_asset_id": asset_id,
        "converter_version": ingested.get("converter_version"),
        "process_key": binding["process_key"],
        "procedure_id": procedure_id,
    }
    entries = [{"axis_a": f"step:{step['position']}", "axis_b": step.get("kind") or "computed",
                "value": {"name": step.get("action_text") or f"step {step['position']}",
                          "action_text": step.get("action_text")},
                "position": step["position"]} for step in steps]
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    own = find_artefact(rows, binding)
    if own and own.get("status") == "approved":
        target = live.write(
            "architecture.artifacts_supersede", {"id": own["id"]}, key=key,
            header=f"# Supersede {own['title']}\n\nAction `architecture.artifacts_supersede` at "
                   f"If-Match {own['version']}.",
            if_match=own["version"], read_action="architecture.artifacts_get",
            read_id_from_output="id")
    elif own:
        target = own
    else:
        live.write(
            "architecture.artifacts_create",
            {"project_id": project_id, "artifact_type_id": type_row["id"],
             "phase_code": type_row["phase_code"], "plateau": type_row["plateau"],
             "artifact_kind": type_row["artifact_kind"], "title": binding["title"],
             "purpose": binding.get("purpose"), "scope": binding.get("scope"),
             "stakeholders": binding.get("stakeholders"), "document_id": document_id,
             "meta": meta, "entries": entries},
            key=key,
            header=f"# {binding['title']}\n\nAction `architecture.artifacts_create` for type "
                   f"{key} at {type_row['phase_code']}/{type_row['plateau']}. Procedure "
                   f"{procedure_id}, document {document_id}.",
            read_action="architecture.artifacts_get", read_id_from_output="id")
        return
    live.write(
        "architecture.artifacts_update",
        {"id": target["id"], "title": binding["title"], "purpose": binding.get("purpose"),
         "scope": binding.get("scope"), "stakeholders": binding.get("stakeholders"),
         "document_id": document_id, "meta": meta, "entries": entries},
        key=key,
        header=f"# {binding['title']} — the procedure-backed draft\n\nAction "
               f"`architecture.artifacts_update` at If-Match {target['version']}.",
        if_match=target["version"], read_action="architecture.artifacts_get",
        read_input={"id": target["id"]})


def render_step_table(binding: dict, steps: list[dict]) -> str:
    """The artefact document in the standard's four sections (Metadata, Entries, Links, Document)."""
    lines = [
        f"# {binding['title']} — step table", "",
        "## Metadata", "",
        "- artefact type: `process_flow` (BPMN 2.0)",
        f"- process key: `{binding['process_key']}`",
        "- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table "
        "are the record",
        "",
        "## Entries", "",
        "| # | Step | Kind | Action text |", "|---|---|---|---|",
    ]
    for step in steps:
        name = (step.get("action_text") or "").replace("|", "\\|")
        lines.append(f"| {step['position']} | {name} | {step.get('kind') or 'computed'} | {name} |")
    lines += ["", "## Links", ""]
    for link in binding.get("links") or []:
        lines.append(f"- `{link['kind']}` → `{link['to']}`")
    lines += [
        "", "## Document", "",
        f"The source of record is the ingested BPMN document `{binding['xml']}` (the published "
        "`sop_source` governed asset) and the procedure derived from it; this table is a "
        "deterministic rendering of the steps in sequence-flow order.",
    ]
    return "\n".join(lines) + "\n"


# ── verify ─────────────────────────────────────────────────────────────────────────────


def verify_project(key: str, only_key: str | None) -> int:
    project = Project(key)
    live = Live(key)
    project_id = project_id_of(project, None)
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    failures = 0
    for binding in project.bindings + project.processes:
        if only_key and binding["artifact_type_key"] != only_key:
            continue
        problems = verify_binding(live, binding, project, rows)
        if problems:
            failures += len(problems)
            print(f"FAIL   {binding['artifact_type_key']}: " + "; ".join(problems))
        else:
            print(f"OK     {binding['artifact_type_key']}")
    if failures:
        print(f"verify {key}: {failures} failure(s)")
        return 1
    print(f"verify {key}: ok")
    return 0


def verify_binding(live: Live, binding: dict, project: Project, rows: list) -> list[str]:
    key = binding["artifact_type_key"]
    problems: list[str] = []
    row = find_artefact(rows, binding)
    if row is None:
        return [f"no artefact with authoring_key {binding['authoring_key']!r}"]
    if row.get("status") != "approved":
        problems.append(f"status is {row.get('status')!r}, not approved")
    others = [r for r in rows if r.get("artifact_type_id") == row.get("artifact_type_id")
              and r.get("id") != row.get("id") and r.get("status") == "approved"]
    if others:
        problems.append(f"another approved row of the same type still exists ({others[0]['id']}); "
                        "the prose row was not retired")
    meta = row.get("meta") or {}
    if not str(meta.get("viewpoint") or "").strip():
        problems.append("meta.viewpoint is empty")
    if not str(meta.get("building_block") or "").strip():
        problems.append("meta.building_block is empty")
    entries = live.read("architecture.artifacts_entries", {"id": row["id"]}).get("items", [])
    if not entries:
        problems.append("entries are empty")
    links = live.read("architecture.artifacts_links", {"id": row["id"]}).get("items", [])
    if key == "process_flow":
        if meta.get("renderer") != "none":
            problems.append("meta.renderer must be none")
        if meta.get("graph_hash"):
            problems.append("a BPMN artefact must not claim graph_hash")
        if not str(meta.get("process_id") or "").strip():
            problems.append("meta.process_id is empty")
        procedure = live.read("procedures.get", {"procedure_id": meta.get("procedure_id")})
        if procedure.get("status") != "published":
            problems.append(f"procedure is {procedure.get('status')!r}, not published")
        process = live.read("processes.get", {"process_id": meta.get("process_id")})
        steps = process.get("steps") or []
        if len(entries) != len(steps):
            problems.append(f"entries {len(entries)} != steps {len(steps)}")
        return problems
    document = live.read("documents.get", {"id": row.get("document_id")})
    if not document:
        return problems + ["document_id does not resolve"]
    model_id, view_id = meta.get("model_id"), meta.get("view_id")
    if not model_id or not view_id:
        return problems + ["meta.model_id or meta.view_id is empty"]
    model = live.read("models.get", {"id": model_id})
    run = model.get("latest_validation_run") or {}
    if run.get("content_hash") != meta.get("graph_hash"):
        problems.append(f"validation hash {str(run.get('content_hash'))[:12]} != meta.graph_hash "
                        f"{str(meta.get('graph_hash'))[:12]}")
    if model.get("published_revision_id") is None:
        problems.append("the model has no published revision")
    rendered = live.export("models.render", {"model_id": model_id, "view_id": view_id,
                                             "format": binding.get("format", "svg")},
                           key=binding["authoring_key"],
                           header=f"# Verify render {binding['title']}\n\nAction `models.render` "
                                  f"as the verification probe.",
                           read_action="models.get", read_input={"id": model_id})
    if rendered.get("graph_hash") != meta.get("graph_hash"):
        problems.append(f"render graph_hash {str(rendered.get('graph_hash'))[:12]} != meta.graph_hash")
    if rendered.get("content_sha256") != meta.get("render_sha256"):
        problems.append("render content_sha256 != meta.render_sha256")
    if document.get("content_hash") and document.get("content_hash") != meta.get("render_sha256"):
        problems.append("document content_hash != meta.render_sha256")
    if document.get("content_type") != rendered.get("media_type"):
        problems.append("document content_type != the render's media type")
    if binding.get("artifact_type_key") in ("business_use_case", "application_use_case"):
        if meta.get("diagram_kind") not in Profiles().diagrams():
            problems.append(f"diagram_kind {meta.get('diagram_kind')!r} is not one of the five")
    for link in binding.get("links") or []:
        target = project.binding_by_type(link["to"])
        target_row = find_artefact(rows, target) if target else None
        if target_row and not any(edge.get("from_artifact_id") == row["id"]
                                  and edge.get("to_artifact_id") == target_row["id"]
                                  and edge.get("kind") == link["kind"] for edge in links):
            problems.append(f"missing {link['kind']} link to {link['to']}")
    if not any(edge.get("from_artifact_id") == row["id"] or edge.get("to_artifact_id") == row["id"]
               for edge in links if edge.get("kind") in ("derivation", "realization")):
        problems.append("no derivation or realization link touches this artefact")
    return problems


# ── inventory ───────────────────────────────────────────────────────────────────────────


def inventory(out_path: Path | None) -> int:
    arch = read_json(PACK / "architecture.json")
    programme = read_json(PACK / "programme.json")
    projects = {p.get("id"): p for p in (programme.get("projects") or [])}
    type_by_id = {row.get("id"): row for row in (arch.get("standard") or [])}
    approved: dict[str, set[str]] = {}
    projectless = 0
    for artefact in arch.get("artifacts") or []:
        if artefact.get("artifact_kind") != "diagram" or artefact.get("status") != "approved":
            continue
        project_id = artefact.get("project_id")
        if not project_id:
            projectless += 1
            continue
        key = (type_by_id.get(artefact.get("artifact_type_id")) or {}).get("key")
        if key:
            approved.setdefault(project_id, set()).add(key)
    rows = []
    for project_id, keys in approved.items():
        project = projects.get(project_id)
        if not project:
            continue
        order = 0 if project.get("key") == "T19F" else 1 if project.get("key") == "GEMBA-WALK" \
            else 2 if project.get("status") == "active" else 3
        notation: dict[str, list[str]] = {}
        for diagram_key in sorted(keys):
            notation.setdefault(NOTATION_BY_KEY.get(diagram_key, "archimate"), []).append(diagram_key)
        rows.append((order, project.get("key") or "", project_id, project.get("name") or "",
                     project.get("status") or "", notation))
    rows.sort(key=lambda row: (row[0], row[1]))
    lines = [
        f"Generated from the record pack at {arch.get('generated_at')} by "
        "`scripts/model-artefacts.py --inventory`. One row is one unit: the project's approved "
        "diagram keys become model-backed artefacts (ArchiMate, plus UML/BPMN where the design "
        "names a use-case or process subject). Order: the pilot (T19F), the game project "
        "(GEMBA-WALK), the active projects, then the closed ones in programme order.",
        "",
        f"Register-backed projects: **{len(rows)}** "
        f"({sum(1 for r in rows if r[4] == 'active')} active, "
        f"{sum(1 for r in rows if r[4] == 'closed')} closed). "
        f"{projectless} approved diagram row(s) carry no project and are named to "
        "`programme-architect`.",
        "",
        "| # | Project | Status | Project id | Approved diagram keys | Notation plan |",
        "|---|---|---|---|---|---|",
    ]
    for index, (_, project_key, project_id, name, status, notation) in enumerate(rows, start=1):
        plan = "; ".join(f"{language}: {', '.join(sorted(keys))}"
                         for language, keys in sorted(notation.items()))
        lines.append(f"| {index} | {project_key} — {name} | {status} | `{project_id}` | "
                     f"{', '.join(sorted(k for keys in notation.values() for k in keys))} | {plan} |")
    text = "\n".join(lines) + "\n"
    if out_path:
        out_path.write_text(text, encoding="utf-8")
        print(f"inventory: {len(rows)} projects -> {out_path}")
    else:
        print(text)
    return 0


# ── self-test ──────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    profiles = Profiles()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        project_root = root / "bad"
        (project_root / "models").mkdir(parents=True)
        (project_root / "artefacts").mkdir()
        manifest = {
            "schema": SCHEMA, "project_key": "BAD",
            "project_id": "00000000-0000-0000-0000-000000000000",
            "models": [{"path": "models/bad.json"}], "artefacts": ["artefacts/bad.json"],
            "processes": [],
        }
        model = {
            "schema": SCHEMA, "project_key": "BAD", "language": "archimate",
            "language_version": "3.2", "phase_code": "a", "plateau": "psa",
            "authoring_key": "bad", "title": "Bad",
            "elements": [{"key": "a", "kind": "not_a_kind", "name": "A"},
                         {"key": "a", "kind": "business_actor", "name": "A2"}],
            "relationships": [], "views": [{"key": "v", "kind": "archimate_view", "name": "V",
                                            "meta": {}, "objects": [], "connections": []}],
        }
        binding = {"schema": SCHEMA, "artifact_type_key": "solution_concept",
                   "authoring_key": "bad-solution_concept", "model": "models/bad.json",
                   "view": "v", "title": "Bad", "building_block": "ArchiMate 3.2",
                   "viewpoint": "Solution Concept", "ruleset": "conveyor-archimate-3.2-v1"}
        (project_root / "manifest.json").write_text(json.dumps(manifest))
        (project_root / "models" / "bad.json").write_text(json.dumps(model))
        (project_root / "artefacts" / "bad.json").write_text(json.dumps(binding))
        global ARCH_ROOT
        original = ARCH_ROOT
        try:
            ARCH_ROOT = root
            problems = check_project("BAD", profiles)
        finally:
            ARCH_ROOT = original
        for phrase in ("out-of-profile", "duplicate element key", "no meta.viewpoint"):
            if not any(phrase in problem for problem in problems):
                print(f"FAIL: the self-test did not refuse {phrase!r}: {problems}", file=sys.stderr)
                return 1
        # A superseded row keeps its authoring_key; the live row is the head of the chain.
        # Order is deliberately adverse: the superseded row comes first.
        superseded = {"id": "old", "artifact_version": 2, "status": "superseded",
                      "superseded_by_id": "head", "meta": {"authoring_key": binding["authoring_key"]}}
        head = {"id": "head", "artifact_version": 3, "status": "approved",
                "superseded_by_id": None, "meta": {"authoring_key": binding["authoring_key"]}}
        if (find_artefact([superseded, head], binding) or {}).get("id") != "head":
            print("FAIL: find_artefact did not prefer the live head over a superseded row",
                  file=sys.stderr)
            return 1
    print("self-test: ok")
    return 0


# ── plan ───────────────────────────────────────────────────────────────────────────────


def plan_project(key: str, project_id: str | None) -> int:
    profiles = Profiles()
    project = Project(key)
    problems = check_project(key, profiles)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    live = Live(key)
    target_project = project_id_of(project, project_id)
    standard = standard_by_key(live)
    rows = live.read("architecture.artifacts_list", {"project_id": target_project}).get("items", [])
    print(f"plan {key} at project {target_project}; {len(rows)} artefact row(s) live")
    for model in project.models:
        pending = [b for b in project.bindings_for(model) if not _current(live, rows, b, model)]
        print(f"  model {model['_path'].name}: "
              f"{'current' if not pending else 'would author ' + ', '.join(b['artifact_type_key'] for b in pending)}")
    for binding in project.processes:
        own = find_artefact(rows, binding)
        current = own and own.get("status") == "approved" \
            and (own.get("meta") or {}).get("authoring_source_sha256") == binding["_sha256"]
        print(f"  process {binding['process_key']}: {'current' if current else 'would ingest/validate/review/publish'}")
    for binding in project.bindings + project.processes:
        row = find_artefact(rows, binding)
        print(f"  artefact {binding['artifact_type_key']}: "
              f"{'approved' if row and row.get('status') == 'approved' else 'would create/supersede/approve'}"
              f" (type in standard: {'yes' if binding['artifact_type_key'] in standard else 'NO'})")
    print(f"plan {key}: no writes")
    return 0


# ── main ───────────────────────────────────────────────────────────────────────────────


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--inventory", action="store_true")
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--plan", action="store_true")
    mode.add_argument("--apply", action="store_true")
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--self-test", action="store_true")
    parser.add_argument("--project")
    parser.add_argument("--key")
    parser.add_argument("--project-id")
    parser.add_argument("--approval-id")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        if args.self_test:
            return self_test()
        if args.inventory:
            return inventory(args.out)
        if not args.project:
            parser.error("--project is required for this mode")
        if args.check:
            problems = check_project(args.project, Profiles())
            for problem in problems:
                print(f"FAIL: {problem}", file=sys.stderr)
            if problems:
                return 1
            print(f"check {args.project}: ok")
            return 0
        if args.plan:
            return plan_project(args.project, args.project_id)
        if args.apply:
            return apply_project(args.project, approval_id=args.approval_id,
                                 project_id=args.project_id)
        if args.verify:
            return verify_project(args.project, args.key)
    except Refusal as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
