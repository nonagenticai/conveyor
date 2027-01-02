#!/usr/bin/env python3
"""model-artefacts — author model-backed diagram artefacts from a checked source.

The source of record is `docs/architecture/<project>/`: a manifest, one JSON graph per model
(elements, relationships, views with placement) and one JSON binding per artefact (the standard
type key, the model/view it renders, its document meta and links), plus the BPMN process and its
binding. The live rows are the record; this tool is their only writer and a second run is a no-op.

Modes:
  --inventory [--out PATH]          the register-backed projects, ordered, with notation plans
  --coverage --report [--format md|json|html]  the matrix: approved, backed, authored, anomalies
  --coverage --check                the committed register agrees with the record
  --coverage --complete             the finish line: every row satisfied, every determination
  --coverage --live                 the live rows through the operator path (read-only)
  --coverage --non-diagram [--report] [--out PATH]
                                    the approved document-backed catalog/matrix family:
                                    every row's type in the adopted standard (or a recorded
                                    exception) and its document published (read-only)
  --check --project KEY             offline: profile kinds, endpoint rules, viewpoint, unique keys
  --plan  --project KEY             the offline check plus the live rows it would change (no writes)
  --apply --project KEY             apply through scripts/programme-record.py (writes + evidence)
  --publish-documents --project KEY publish each live-head artefact's stored document only
  --verify --project KEY [--key K]  read the live rows back and assert the acceptance fields
  --self-test                       the offline refusals, on a throwaway fixture

The manifest may carry `notation.{uml,bpmn}`: whether the design names a use-case or process
subject, the type keys, and the cited sources. A binding whose type is neither an approved diagram
row nor declared there is refused, and `--verify` refuses a live row whose type is not the
binding's. The register is generated between `<!-- register:generated -->` and the end of
`docs/plans/asset-authoring.md`; `--coverage --check` refuses a hand edit.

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
import contextlib
import hashlib
import html
import importlib.util
import io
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
# The design pack's data half. CI reads the built checkout; verify-project.py runs the same
# checks against a `--snapshot`, whose executor exports its data directory as VERIFY_SNAPSHOT.
# CONVEYOR_DESIGN_PACK_DATA lets the caller point the coverage read at that snapshot without a
# second implementation; the default is unchanged.
PACK = Path(
    os.environ.get("CONVEYOR_DESIGN_PACK_DATA") or ROOT / "docs" / "design" / "data"
)
RECORDER = ROOT / "scripts" / "programme-record.py"
CHECKER = ROOT / "scripts" / "ci" / "check-modelling-skills.py"
PROFILE_ARCHIMATE = ROOT / "crates" / "domain" / "src" / "profile" / "archimate.rs"
PROFILE_UML = ROOT / "crates" / "domain" / "src" / "profile" / "uml.rs"

SCHEMA = "model-artefacts/v1"
# The C-U6 programme model mirror (conveyor#3164) is not a model-artefacts/v1 project: it has
# one model plus five bound views, and its committed shape is owned by
# `scripts/check-programme-model-mirror.py`. `--check --project PROGRAMME` recognises the mirror
# schema and checks the same shape offline instead of refusing it as a wrong schema.
MIRROR_SCHEMA = "programme-model-mirror/v1"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
DELEGATION = "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
CATEGORY = "architecture-artifact-instance"
LINK_KINDS = ("derivation", "realization", "reuse", "dependency")
REGISTER_DOC = ROOT / "docs" / "plans" / "asset-authoring.md"
REGISTER_MARKER = "<!-- register:generated -->"
DETERMINATION_LANGS = ("uml", "bpmn")
# The six meta fields an ArchiMate/UML row must carry, and the document/entries every row needs.
MODEL_META = ("viewpoint", "building_block", "model_id", "view_id", "graph_hash", "render_sha256")

# The diagram keys the standard carries, by the notation that renders them. The standard is the
# authority at apply time (architecture.profile_get); this map is the offline plan for a project
# whose approved rows are known.
# The ArchiMate 3.2 registry relationship matrix (ruleset version 2, owner decision 2026-12-22) is
# enforced by validate and by this checker on every committed model file. The 47 model files of
# 42 earlier projects that carried 244 matrix-illegal edges authored under ruleset version 1 were
# re-authored under the matrix on 2026-12-22 (session 19, owner decision; relationship kinds
# converted, 12 edges (three triples) reversed — mapping table in
# docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md); the former exact-path
# legacy exemption list is removed and no file is exempt.

NOTATION_BY_KEY = {
    "principle_derivation": "archimate",
    "principle_realization": "archimate",
    "solution_concept": "archimate",
    "business_capability_map": "archimate",
    "business_footprint": "archimate",
    "functional_decomposition": "archimate",
    "value_stream_stages": "archimate",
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
    # The thirteen ArchiMate 3.2 standard viewpoints seeded by migration 0286 (registry ids).
    "organization": "archimate",
    "business_process_cooperation": "archimate",
    "product": "archimate",
    "application_cooperation": "archimate",
    "application_structure": "archimate",
    "application_usage": "archimate",
    "service_realization": "archimate",
    "physical": "archimate",
    "requirements_realization": "archimate",
    "strategy": "archimate",
    "outcome_realization": "archimate",
    "resource": "archimate",
    "layered": "archimate",
    "business_use_case": "uml",
    "application_use_case": "uml",
    "class_diagram": "uml",
    "sequence_diagram": "uml",
    "component_diagram": "uml",
    "package_diagram": "uml",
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
        self.checker = module
        self.matrix_targets, self.matrix_rows = module.archimate_matrix(PROFILE_ARCHIMATE)

    def archimate_legal(self, relationship: str, source_kind: str, target_kind: str) -> bool:
        return self.checker.matrix_legal(
            self.matrix_targets, self.matrix_rows, relationship, source_kind, target_kind
        )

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
            if Path(entry).suffix.lower() != ".json":
                raise Refusal(
                    f"{self.dir.name}/manifest.json: the processes list names {entry!r}; a "
                    f"manifest names the binding JSON, not the source — the binding's `xml` "
                    f"names the .bpmn")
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


def check_mirror_project(directory: Path, manifest: dict) -> list[str]:
    """Check the C-U6 programme model mirror (`programme-model-mirror/v1`) offline.

    The mirror has one committed model and five bound Phase B views; its digest, status and
    live-pending content hash follow `scripts/check-programme-model-mirror.py`. Recognising it
    here keeps `--check --project PROGRAMME` honest instead of refusing the mirror as a
    model-artefacts/v1 project.
    """
    problems: list[str] = []
    shown = (directory / "manifest.json").relative_to(ROOT)
    model_rel = manifest.get("model")
    if not isinstance(model_rel, str) or not model_rel:
        return [f"{shown}: model is required"]
    model_path = directory / model_rel
    if not model_path.is_file():
        problems.append(f"{shown}: model {model_rel} does not exist")
    else:
        actual_sha = hashlib.sha256(model_path.read_bytes()).hexdigest()
        if manifest.get("model_sha256") != actual_sha:
            problems.append(
                f"{shown}: model_sha256 does not equal the committed model's sha256 {actual_sha}")
    content_hash = manifest.get("content_hash")
    if content_hash is not None and not (
        isinstance(content_hash, str)
        and len(content_hash) == 64
        and all(character in "0123456789abcdef" for character in content_hash)
    ):
        problems.append(
            f"{shown}: content_hash must be a 64-character lowercase hex digest or null")
    views = manifest.get("bound_views")
    if not isinstance(views, list) or len(views) != 5:
        problems.append(f"{shown}: bound_views must list the 5 Phase B views")
    else:
        for entry in views:
            if not isinstance(entry, dict):
                problems.append(f"{shown}: a bound_views entry is not an object")
                continue
            for field in ("artifact_type_key", "model", "view", "binding"):
                if not str(entry.get(field) or "").strip():
                    problems.append(f"{shown}: a bound_views entry has no {field}")
            for field in ("model", "binding"):
                value = entry.get(field)
                if str(value or "").strip() and not (ROOT / value).is_file():
                    problems.append(f"{shown}: bound view path {value} does not exist")
    return problems


def check_project(key: str, profiles: Profiles) -> list[str]:
    directory = project_dir(key)
    manifest = read_json(directory / "manifest.json")
    if manifest.get("schema") == MIRROR_SCHEMA:
        return check_mirror_project(directory, manifest)
    problems: list[str] = []
    project = Project(key)
    for model in project.models:
        problems += check_model(model, profiles)
        bound = project.bindings_for(model)
        if not bound:
            problems.append(f"{model['_path'].name}: no artefact binds this model")
        for binding in bound:
            problems += check_binding(binding, project, profiles)
    # A model-backed artefact binds one view: the same (model, view) pair cannot be bound twice.
    # One artifact_type_key may back several distinct views when each binding has its own
    # authoring_key (for example the Phase B `business_footprint` type owns both the business
    # footprint and the actor/role/process view, BA1.3 conveyor#3111). A procedure is an
    # instance, not a key: a project may publish several process flows, each with its own
    # process_key and a unique authoring_key (the live row's identity).
    seen_views: set[tuple[str, str]] = set()
    for binding in project.bindings:
        view_key = (str(binding.get("model") or ""), str(binding.get("view") or ""))
        if view_key in seen_views:
            problems.append(
                f"{binding['_path'].name}: a second binding for view {binding.get('view')!r}")
        seen_views.add(view_key)
    seen_authoring: set[str] = set()
    for binding in project.bindings + project.processes:
        authoring_key = binding.get("authoring_key")
        if authoring_key in seen_authoring:
            problems.append(f"{binding['_path'].name}: a duplicate authoring_key {authoring_key!r}")
        seen_authoring.add(authoring_key)
    for binding in project.processes:
        problems += check_process(binding, project)
    problems += check_notation(project)
    return problems


def approved_diagram_keys(project_id: str) -> set[str] | None:
    """The record pack's approved typed diagram keys for a project, or None when absent.

    Offline and pack-only on purpose: the declaration rule is about a binding that expands
    the approved set, and the pack is the committed record of that set.
    """
    if not project_id:
        return None
    try:
        arch = read_json(PACK / "architecture.json")
        programme = read_json(PACK / "programme.json")
    except Refusal:
        return None
    type_by_id = {row.get("id"): row for row in (arch.get("standard") or [])}
    if not any(p.get("id") == project_id for p in (programme.get("projects") or [])):
        return None
    keys: set[str] = set()
    for artefact in arch.get("artifacts") or []:
        if artefact.get("status") != "approved" or artefact.get("project_id") != project_id:
            continue
        type_row = type_by_id.get(artefact.get("artifact_type_id")) or {}
        kind = type_row.get("artifact_kind") or artefact.get("artifact_kind")
        key = type_row.get("key")
        if kind == "diagram" and key:
            keys.add(key)
    return keys


UUID_PATTERN = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
# A phrase made only of these does not name a process ("the live process_flow row <id>").
CITATION_STOPWORDS = {"a", "an", "the", "this", "that", "its", "live", "cited", "recorded",
                      "same", "process"}
PROCESS_CITATION = re.compile(
    # The lookbehind keeps a possessive ("SPEC-V2's delivery-unit lifecycle") from starting the
    # name at the `s` after the apostrophe.
    r"(?:(?<![\w'])([A-Za-z][A-Za-z0-9-]*(?: [A-Za-z][A-Za-z0-9-]*){0,2}) )?"
    r"process_flow (?:row )?(" + UUID_PATTERN + ")"
)


def citation_problems(project: Project) -> list[str]:
    """A manifest's `process_flow` citation must resolve to the process it names.

    conveyor#1461 P3. Offline and pack-only like `approved_diagram_keys`: the pack is the
    published record, so the cited id is resolved there and its `meta.process_key` compared
    with the process the prose names. A fresh tree with no pack skips the check (the live
    `--verify` still reads the live row).
    """
    notation = project.manifest.get("notation")
    if not isinstance(notation, dict):
        return []
    try:
        arch = read_json(PACK / "architecture.json")
    except Refusal:
        return []
    artifacts = {row.get("id"): row for row in arch.get("artifacts") or []}
    problems: list[str] = []
    for lang in DETERMINATION_LANGS:
        entry = notation.get(lang)
        if not isinstance(entry, dict):
            continue
        texts = [str(entry.get("reason") or "")]
        texts += [source for source in entry.get("sources") or [] if isinstance(source, str)]
        for text in texts:
            for match in PROCESS_CITATION.finditer(text):
                name, cited = match.group(1), match.group(2)
                row = artifacts.get(cited)
                if row is None:
                    problems.append(f"manifest.json: the cited process_flow {cited} does not "
                                    "resolve in the record")
                    continue
                if not name:
                    continue
                # "the live process_flow row <id>" names no process; determiners and the
                # citation's own adjectives are not a process name.
                words = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_").split("_")
                if all(word in CITATION_STOPWORDS for word in words):
                    continue
                actual = (row.get("meta") or {}).get("process_key")
                expected = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
                if actual and expected != actual:
                    problems.append(f"manifest.json: the citation names {name!r} but {cited} is "
                                    f"the {actual!r} process")
    return problems


def check_notation(project: Project) -> list[str]:
    """A manifest's UML/BPMN determination, and the rule that a new type is declared.

    The block is optional so an existing manifest is never forced to fabricate a judgement;
    `--coverage --complete` requires it. When it is present the block must be complete, and a
    required determination must carry its cited reason; a binding whose type is neither an
    approved diagram row nor declared here is refused.
    """
    problems: list[str] = []
    notation = project.manifest.get("notation")
    declared: dict[str, list[str]] = {lang: [] for lang in DETERMINATION_LANGS}
    if notation is not None:
        if not isinstance(notation, dict):
            return ["manifest.json: notation must be an object"]
        for lang in DETERMINATION_LANGS:
            entry = notation.get(lang)
            if not isinstance(entry, dict):
                problems.append(f"manifest.json: notation.{lang} is required (an object)")
                continue
            keys = entry.get("keys") or []
            if not isinstance(keys, list) or any(not isinstance(k, str) for k in keys):
                problems.append(f"manifest.json: notation.{lang}.keys must be a list of type keys")
                keys = []
            declared[lang] = keys
            if entry.get("required") not in (True, False):
                problems.append(f"manifest.json: notation.{lang}.required must be true or false")
            sources = entry.get("sources") or []
            if (not isinstance(sources, list)
                    or not any(isinstance(s, str) and s.strip() for s in sources)):
                problems.append(f"manifest.json: notation.{lang}.sources must cite a source")
            if entry.get("required") is True and not keys:
                problems.append(f"manifest.json: notation.{lang} is required but names no keys")
            if entry.get("required") is True and not str(entry.get("reason") or "").strip():
                problems.append(f"manifest.json: notation.{lang} is required but gives no reason")
            if entry.get("required") is False and not str(entry.get("reason") or "").strip():
                problems.append(f"manifest.json: notation.{lang} is not required but gives no reason")
            wrong = [k for k in keys if NOTATION_BY_KEY.get(k) != lang]
            if wrong:
                problems.append(f"manifest.json: notation.{lang} names non-{lang} keys {wrong}")
    bound_types = [b.get("artifact_type_key") for b in project.bindings + project.processes]
    declared_all = {k for keys in declared.values() for k in keys}
    if notation is not None:
        for lang, keys in declared.items():
            for key in keys:
                if key not in bound_types:
                    problems.append(f"manifest.json: notation.{lang} declares {key!r} but no binding exists")
        for key in bound_types:
            if NOTATION_BY_KEY.get(key) in DETERMINATION_LANGS and key not in declared_all:
                problems.append(f"manifest.json: binding type {key!r} is not declared in notation")
    approved = approved_diagram_keys(str(project.manifest.get("project_id") or ""))
    if approved is not None:
        for key in bound_types:
            if key not in approved and key not in declared_all:
                problems.append(f"{key}: the binding is neither an approved diagram row nor "
                                "declared in the manifest's notation")
    problems += citation_problems(project)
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
            if (
                rule == "matrix"
                and not profiles.archimate_legal(kind, source.get("kind"), target.get("kind"))
            ):
                problems.append(
                    f"{name}: {key!r} is an illegal {kind} "
                    f"({source.get('kind')} -> {target.get('kind')}) under the ArchiMate 3.2 matrix"
                )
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


def check_links(binding, project: Project) -> list[str]:
    """A link's kind and target, and — when it carries `elements` — each named use case.

    A whole-artefact realization link is legal; an `elements` list is the per-use-case form
    (conveyor#1578). A malformed or dangling element would otherwise pass offline.
    """
    name = binding["_path"].name
    problems: list[str] = []
    for link in binding.get("links") or []:
        if link.get("kind") not in LINK_KINDS:
            problems.append(f"{name}: link kind {link.get('kind')!r} is not one of the four")
        if link.get("to") == binding.get("artifact_type_key"):
            problems.append(f"{name}: a link cannot target its own type")
        target = project.binding_by_type(link.get("to"))
        if target is None:
            problems.append(f"{name}: link target {link.get('to')!r} is not in the project")
            continue
        if link.get("elements") is None:
            continue
        elements = link.get("elements")
        if (not isinstance(elements, list) or not elements
                or not all(isinstance(element, str) and element.strip() for element in elements)):
            problems.append(f"{name}: link elements must be a non-empty list of element keys")
            continue
        try:
            model = project.model_for(target)
        except Refusal as error:
            problems.append(str(error))
            continue
        known = {
            element.get("key")
            for element in model.get("elements") or []
            if element.get("kind") == "use_case"
        }
        for element in elements:
            if element not in known:
                problems.append(
                    f"{name}: link element {element!r} is not a use_case in "
                    f"{model['_path'].name}")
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
    problems += check_links(binding, project)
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
    problems += check_links(binding, project)
    return problems


# ── the live client ─────────────────────────────────────────────────────────────────────


def journal_row(action, key, payload, written, evidence, *, approval_id=None) -> dict:
    """One write-journal row; an approved destructive action carries its approval id."""
    row = {
        "at": datetime.now(timezone.utc).isoformat(),
        "action": action,
        "key": key,
        "input_sha256": hashlib.sha256(
            json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
        "write": written,
        "evidence": str(evidence.relative_to(ROOT)),
    }
    if approval_id:
        row["approval_id"] = str(approval_id)
    return row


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
        self._journal(action, key, payload, written, evidence, approval_id=approval_id)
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

    def _journal(self, action, key, payload, written, evidence, approval_id=None):
        row = journal_row(action, key, payload, written, evidence, approval_id=approval_id)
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
    """The view journal, rebuilt from the write journal when a run died before saving it.

    The write journal is appended per write, so it holds what a killed run had placed even when
    `views.json` was never written or was written before the killed model — the old early return
    on a non-empty `views.json` lost exactly that evidence. Entries already journaled are kept;
    a view the write journal shows created but not fully placed is recorded as `partial`, which
    `sync_views` completes from the same source instead of refusing (conveyor#1384).
    """
    views = live.load_views()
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
            if (views.get(model["authoring_key"]) or {}).get(view["key"]):
                continue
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
            entry = {"view_id": created["write"]["id"],
                     "objects": objects, "connections": connections}
            if (len(objects) == len(view.get("objects") or [])
                    and len(connections) == len(view.get("connections") or [])):
                entry["placement_sha"] = placement_sha(view)
            else:
                entry["partial"] = True
            views.setdefault(model["authoring_key"], {})[view["key"]] = entry
    return views


def payload_sha(payload: dict) -> str:
    return hashlib.sha256(
        json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def resume_ingest(live: Live, binding: dict, payload: dict):
    """The ingest a previous run made for this exact source, so a re-run publishes THAT id.

    The live procedure/process pair wins over the cumulative journal: a journal is not scoped to
    a source, and conveyor#1737 measured a 2026-12-02 row whose payload sha matches the close
    binding while its procedure is now retired — resuming it would publish a retired procedure
    instead of the live published pair for the same XML. A journal row is returned only while
    its procedure is still draft or published; a retired or superseded id returns None.
    """
    found = resume_live_process(live, binding)
    if found is not None:
        return found
    if not live.journal_path.exists():
        return None
    want = payload_sha(payload)
    row = None
    for line in live.journal_path.read_text(encoding="utf-8").splitlines():
        try:
            candidate = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (candidate.get("action") == "procedures.ingest_process"
                and candidate.get("key") == binding["process_key"]
                and candidate.get("input_sha256") == want
                and isinstance(candidate.get("write"), dict)
                and candidate["write"].get("procedure_id")):
            row = candidate["write"]
    if row is None:
        return None
    try:
        procedure = live.read("procedures.get", {"procedure_id": row["procedure_id"]})
    except Refusal:
        # A journal row whose procedure no longer resolves is no evidence of a live draft:
        # fall through to ingest rather than abort the apply on a deleted id.
        return None
    if procedure.get("status") not in ("draft", "published"):
        return None
    return row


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
        # A human-task BPMN derives the SOP and no process (#1639), so a matched procedure IS
        # the ingest even when no process row exists. Requiring one here made a re-run ingest a
        # second time and collide on the sop_source key: measured 2026-12-10 on the
        # BLOG-PROGRAMME publish-verify SOP after its BPMN changed, where the draft procedure
        # for the new source already existed.
        if process is None and not procedure.get("status") in ("draft", "published"):
            continue
        # The process row carries the converter version; a process-less SOP has none, and the
        # ingested sop_source asset's meta is the authority the ingest itself wrote.
        converter = ((process or {}).get("converter_version")
                     or (asset.get("meta") or {}).get("converter_version"))
        return {"procedure_id": str(procedure["id"]),
                "process_id": process["id"] if process else None,
                "source_asset_id": asset_id,
                "converter_version": converter}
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


def drawn_objects(model: dict, binding: dict) -> int:
    """The objects the binding's view draws, from the model the source hash pins.

    conveyor#1597: `ensure_artefact` writes one entry per drawn object, so a verified row's
    entries must number exactly this. No live action returns a view's objects, and the row's
    `authoring_source_sha256` already ties it to this model, so the source model is the
    comparator — a partially written row fails verify and is not current on apply.
    """
    view = next((v for v in model.get("views") or [] if v.get("key") == binding.get("view")), None)
    if view is None:
        raise Refusal(f"binding {binding.get('artifact_type_key')!r} names view "
                      f"{binding.get('view')!r}, which the model does not declare")
    return len(view.get("objects") or [])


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


def apply_project(key: str, *, approval_id: str | None, project_id: str | None,
                  only_process: str | None = None) -> int:
    profiles = Profiles()
    project = Project(key)
    problems = check_project(key, profiles)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    if only_process and not any(b.get("process_key") == only_process
                                for b in project.processes):
        raise Refusal(f"{key}: no process binding named {only_process!r}")
    live = Live(key)
    target_project = project_id_of(project, project_id)
    standard = standard_by_key(live)
    views = resume_views(live, project)

    model_state: dict[str, dict] = {}
    if only_process is None:
        for model in project.models:
            bound = project.bindings_for(model)
            rows = live.read("architecture.artifacts_list", {"project_id": target_project}).get("items", [])
            pending = [b for b in bound if not _current(live, rows, b, model)]
            if not pending:
                print(f"SKIP   model {model['_path'].name}: every bound artefact is current and approved")
                continue
            authored = sync_model(live, model, target_project, profiles, views, approval_id)
            content_hash = publish_model(live, model, authored)
            model_state[model["_path"].name] = {**authored, "content_hash": content_hash,
                                                "views": views.get(model["authoring_key"], {})}
            for binding in pending:
                ensure_artefact(live, binding, model, model_state[model["_path"].name], profiles,
                                target_project, standard)

        ensure_all_links(live, project, target_project)
        for binding in project.bindings + project.processes:
            approve_artefact(live, binding, target_project)

        # Heal after the loop: a drifted source has just been re-synced and its artefact
        # superseded with its current document, so the head read here is the one to publish.
        # A project every model skipped is healed here instead; nothing is re-synced.
        rows = live.read("architecture.artifacts_list",
                         {"project_id": target_project}).get("items", [])
        healed = heal_documents(live, project, rows)
        if healed:
            print(f"HEAL   {healed} stored document(s) published")

    for binding in project.processes:
        if only_process and binding.get("process_key") != only_process:
            continue
        rows = live.read("architecture.artifacts_list", {"project_id": target_project}).get("items", [])
        own = find_artefact(rows, binding)
        if own and own.get("status") == "approved" \
                and (own.get("meta") or {}).get("authoring_source_sha256") == binding["_sha256"] \
                and process_artefact_current(live, own, binding):
            print(f"SKIP   process {binding['process_key']}: artefact is current and approved")
            continue
        apply_process(live, binding, target_project, standard, approval_id)

    # The process artefact and its links exist only after its publication; both passes are
    # idempotent, so the diagram duties land even when the human gate is still outstanding.
    if only_process is None:
        ensure_all_links(live, project, target_project)
    for binding in project.bindings + project.processes:
        if only_process and binding.get("process_key") != only_process:
            continue
        approve_artefact(live, binding, target_project)

    live.save_views(views)
    print(f"apply {key}: writes={live.writes} reads={live.reads} evidence={live.run_dir.relative_to(ROOT)}")
    return 0


def publish_documents(key: str, project_id: str | None = None) -> int:
    """Publish every live-head artefact's stored document, and nothing else.

    The surgical repair for a record written before the engine could publish a byte-backed
    render. An apply re-syncs any model whose source has drifted and supersedes its artefacts;
    this mode never touches a model, an artefact or a link. Idempotent.
    """
    project = Project(key)
    live = Live(key)
    target_project = project_id_of(project, project_id)
    rows = live.read("architecture.artifacts_list",
                     {"project_id": target_project}).get("items", [])
    published = heal_documents(live, project, rows)
    print(f"publish-documents {key}: {published} published, writes={live.writes} "
          f"reads={live.reads} evidence={live.run_dir.relative_to(ROOT)}")
    return 0


def _current(live: Live, rows: list, binding: dict, model: dict) -> bool:
    own = find_artefact(rows, binding)
    if not own or own.get("status") != "approved":
        return False
    if (own.get("meta") or {}).get("authoring_source_sha256") != source_sha(model, binding):
        return False
    # conveyor#1597: the source hash cannot see a row whose entries are short of the objects
    # its view draws (a partial write, or a truncated read). Such a row is not current, so the
    # next apply supersedes it and rewrites the entries instead of skipping the model.
    if binding.get("model"):
        entries = live.read("architecture.artifacts_entries", {"id": own["id"]}).get("items", [])
        if len(entries) != drawn_objects(model, binding):
            return False
    return True


def sync_model(live: Live, model: dict, project_id: str, profiles: Profiles, views: dict,
               approval_id: str | None = None) -> dict:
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
    view_ids = sync_views(live, model, model_id, element_ids, relationship_ids, views,
                          approval_id=approval_id)
    return {"model_id": model_id, "element_ids": element_ids, "view_ids": view_ids}


def element_meta(element: dict, layer: str | None) -> dict:
    """The metadata one source element is stored with: its own, plus the loader's fields.

    The product reads `meta.key` (the canonical key) and `meta.type` (a stage): the traceability
    report, `benefits.trace` and the campaign gate name elements by them. Storing only
    `authoring_key` and `layer` lost both for every element of the programme model (#3151).
    """
    meta = dict(element.get("meta") or {})
    meta.setdefault("key", element["key"])
    meta["authoring_key"] = element["key"]
    if layer is not None:
        meta["layer"] = layer
    return meta


def relationship_meta(relationship: dict) -> dict:
    """The metadata one source relationship is stored with: its own, plus the loader's key."""
    return {**(relationship.get("meta") or {}), "authoring_key": relationship["key"]}


def sync_elements(live: Live, model: dict, model_id: str, profiles: Profiles) -> dict[str, str]:
    existing = live.read("model_elements.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(e.get("meta") or {}).get("authoring_key"): e for e in existing}
    ids: dict[str, str] = {}
    for element in model["elements"]:
        key = element["key"]
        archimate = model["language"] == "archimate"
        wanted = element_meta(element, profiles.layers.get(element["kind"]) if archimate else None)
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


def relationship_update(current: dict, relationship: dict, source_id: str,
                        target_id: str) -> dict | None:
    """The update body for one live relationship, or `None` when it already matches.

    `model_relationships.update` used to accept kind/meta only; a source whose direction
    changed therefore silently kept the live endpoints (conveyor#1587).
    """
    payload: dict = {}
    if current.get("kind") != relationship["kind"]:
        payload["kind"] = relationship["kind"]
    if (current.get("meta") or {}) != relationship_meta(relationship):
        payload["meta"] = relationship_meta(relationship)
    if current.get("source_id") != source_id:
        payload["source_id"] = source_id
    if current.get("target_id") != target_id:
        payload["target_id"] = target_id
    return {"id": current["id"], **payload} if payload else None


def connection_ends(relationship: dict, objects: dict) -> tuple[str, str]:
    """The object ids a drawn relationship must connect, from its source direction."""
    return (objects[relationship["source"]]["object_id"],
            objects[relationship["target"]]["object_id"])


def sync_relationships(live: Live, model: dict, model_id: str,
                       element_ids: dict[str, str]) -> dict[str, str]:
    existing = live.read("model_relationships.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(r.get("meta") or {}).get("authoring_key"): r for r in existing}
    ids: dict[str, str] = {}
    for relationship in model["relationships"]:
        key = relationship["key"]
        wanted = relationship_meta(relationship)
        source_id = element_ids[relationship["source"]]
        target_id = element_ids[relationship["target"]]
        current = by_key.get(key)
        if current is None:
            written = live.write(
                "model_relationships.create",
                {"model_id": model_id, "kind": relationship["kind"],
                 "source_id": source_id, "target_id": target_id, "meta": wanted},
                key=f"{model['authoring_key']}-{key}",
                header=f"# Relationship {key} ({relationship['kind']})\n\nAction "
                       f"`model_relationships.create` in model {model_id}. Source "
                       f"{model['_path'].relative_to(ROOT)}.",
                read_action="model_relationships.list", read_input={"model_id": model_id})
            ids[key] = written["id"]
        else:
            ids[key] = current["id"]
            payload = relationship_update(current, relationship, source_id, target_id)
            if payload is not None:
                live.write(
                    "model_relationships.update", payload,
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


def place_view(live: Live, model: dict, model_id: str, view: dict, view_id: str,
               objects: dict[str, dict], connections: dict[str, dict],
               element_ids: dict[str, str], relationship_ids: dict[str, str],
               resumed: bool = False) -> None:
    """Place every object and connection `view` declares that the maps do not yet hold.

    The create path starts from empty maps; the resume path starts from the journal's own
    record, so the placement rule lives in one place (conveyor#1384).
    """
    key = view["key"]
    suffix = " (resuming an interrupted apply)" if resumed else ""
    for position, obj in enumerate(view.get("objects") or []):
        if obj["element"] in objects:
            continue
        placed = live.write(
            "view_objects.create",
            {"view_id": view_id, "element_id": element_ids[obj["element"]],
             "bounds": obj.get("bounds") or {}, "position": position,
             "label": obj.get("label")},
            key=f"{model['authoring_key']}-{key}-{obj['element']}",
            header=f"# {obj['element']} on {view['name']}\n\nAction `view_objects.create`{suffix}.",
            read_action="model_views.list", read_input={"model_id": model_id})
        objects[obj["element"]] = {"object_id": placed["id"],
                                   "version": placed.get("version", 1)}
    for connection_key in view.get("connections") or []:
        if connection_key in connections:
            continue
        relationship = next(r for r in model["relationships"] if r["key"] == connection_key)
        drawn = live.write(
            "view_connections.create",
            {"view_id": view_id, "relationship_id": relationship_ids[connection_key],
             "source_object_id": objects[relationship["source"]]["object_id"],
             "target_object_id": objects[relationship["target"]]["object_id"]},
            key=f"{model['authoring_key']}-{key}-{connection_key}",
            header=f"# {connection_key} on {view['name']}\n\nAction "
                   f"`view_connections.create`{suffix}.",
            read_action="model_views.list", read_input={"model_id": model_id})
        connections[connection_key] = {
            "connection_id": drawn["id"], "version": drawn.get("version", 1),
            "source_object_id": objects[relationship["source"]]["object_id"],
            "target_object_id": objects[relationship["target"]]["object_id"]}


def _record_matches_source(view: dict, record: dict) -> bool:
    """The journal record placed only objects and connections this source declares."""
    wanted_elements = {obj["element"] for obj in view.get("objects") or []}
    wanted_connections = set(view.get("connections") or [])
    return (set(record.get("objects") or {}) <= wanted_elements
            and set(record.get("connections") or {}) <= wanted_connections)


def resume_partial_view(live: Live, model: dict, model_id: str, view: dict, current: dict,
                        record: dict, element_ids: dict[str, str],
                        relationship_ids: dict[str, str]) -> dict:
    """Complete a view a killed apply placed partially (conveyor#1384).

    Only the journal's own record is adopted: the record must name the live view, and every
    element and connection key it placed must be one this source declares. Anything else is a
    placement from a different source, which still needs the destructive view gate.
    """
    key = view["key"]
    if not _record_matches_source(view, record):
        raise _destructive_view_refusal(model, key, current)
    objects = dict(record.get("objects") or {})
    connections = dict(record.get("connections") or {})
    place_view(live, model, model_id, view, current["id"], objects, connections,
               element_ids, relationship_ids, resumed=True)
    return {"view_id": current["id"], "placement_sha": placement_sha(view),
            "objects": objects, "connections": connections}


def _destructive_view_refusal(model: dict, key: str, current: dict) -> Refusal:
    """The gate: rebuilding a placed view from a different source is a destructive action."""
    approval_input = json.dumps({"id": str(current["id"])})
    return Refusal(
        f"{model['_path'].name}: view {key!r} exists with a different placement; rebuilding a "
        f"placed view is destructive. Open `approvals.request` for gate model_views.delete with "
        f"action \"model_views.delete\" and input {approval_input}, have the designated approver "
        f"decide it (the `conveyor-gate-approval` skill), then re-run --apply --approval-id "
        f"<id>. The placed view was not changed.")


def rebuild_view(live: Live, model: dict, model_id: str, view: dict, current: dict,
                 journal: dict, approval_id: str | None) -> None:
    """Delete a placed view under a recorded approval so sync_views can re-place it."""
    if not approval_id:
        raise _destructive_view_refusal(model, view["key"], current)
    live.write(
        "model_views.delete",
        {"id": current["id"]},
        key=f"{model['authoring_key']}-{view['key']}",
        if_match=current.get("version"),
        approval_id=approval_id,
        header=f"# Delete view {view['name']}\n\nAction `model_views.delete` at If-Match "
               f"{current.get('version')} for view {current['id']}, approved by {approval_id}; "
               f"{model['_path'].name} places it differently, so it is rebuilt.",
        read_action="model_views.list", read_input={"model_id": model_id})
    journal.pop(view["key"], None)


def sync_connection_ends(live: Live, model: dict, model_id: str, view: dict, record: dict,
                         relationships_by_key: dict) -> bool:
    """Re-point a placed view's connectors to the source relationship's current direction.

    The placement sha hashes objects and connection keys, never a relationship's ends, so a
    flipped source direction is invisible to it. The journal stores the ends it last wrote; an
    old journal without them is upgraded in one pass, after which a re-apply writes nothing.
    """
    objects = record.get("objects") or {}
    connections = record.get("connections") or {}
    changed = False
    for connection_key in view.get("connections") or []:
        connection = connections.get(connection_key)
        if connection is None:
            raise Refusal(f"{model['_path'].name}: view {view['key']!r} has no journal record for "
                          f"connection {connection_key!r}; a partial view needs the resume path")
        relationship = relationships_by_key.get(connection_key)
        if relationship is None:
            raise Refusal(f"{model['_path'].name}: view {view['key']!r} draws undeclared "
                          f"relationship {connection_key!r}")
        source_id, target_id = connection_ends(relationship, objects)
        if (connection.get("source_object_id") == source_id
                and connection.get("target_object_id") == target_id):
            continue
        written = live.write(
            "view_connections.update",
            {"id": connection["connection_id"], "source_object_id": source_id,
             "target_object_id": target_id},
            key=f"{model['authoring_key']}-{view['key']}-{connection_key}",
            header=f"# {connection_key} on {view['name']}\n\nAction "
                   f"`view_connections.update` at If-Match {connection['version']} "
                   "(the source direction).",
            if_match=connection["version"],
            read_action="model_views.list", read_input={"model_id": model_id})
        connection["source_object_id"] = source_id
        connection["target_object_id"] = target_id
        connection["version"] = written.get("version", connection.get("version", 1) + 1)
        changed = True
    return changed


def sync_views(live: Live, model: dict, model_id: str, element_ids: dict[str, str],
               relationship_ids: dict[str, str], views: dict,
               approval_id: str | None = None) -> dict[str, str]:
    existing = live.read("model_views.list", {"model_id": model_id, "limit": 200}).get("items", [])
    by_key = {(v.get("meta") or {}).get("authoring_key"): v for v in existing}
    journal = views.setdefault(model["authoring_key"], {})
    relationships_by_key = {r["key"]: r for r in model["relationships"]}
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
                changed = sync_connection_ends(live, model, model_id, view, record,
                                               relationships_by_key)
                if (current.get("name") != view["name"] or (current.get("meta") or {}) != wanted_meta):
                    live.write("model_views.update",
                               {"id": current["id"], "name": view["name"], "meta": wanted_meta},
                               key=f"{model['authoring_key']}-{key}",
                               header=f"# View {view['name']}\n\nAction `model_views.update` at "
                                      f"If-Match {current['version']}.",
                               if_match=current["version"],
                               read_action="model_views.list", read_input={"model_id": model_id})
                if changed:
                    live.save_views(views)
                continue
            if (record.get("partial") and record.get("view_id") == current["id"]
                    and _record_matches_source(view, record)):
                # conveyor#1384: the journal shows OUR view, partially placed — complete it from
                # the same source rather than send the operator through the destructive gate.
                journal[key] = resume_partial_view(
                    live, model, model_id, view, current, record, element_ids, relationship_ids)
                live.save_views(views)
                continue
            # A placement from a different source is destructive: the delete carries its
            # approval into the journal, then the create path below places the view afresh.
            rebuild_view(live, model, model_id, view, current, journal, approval_id)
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
        connections: dict[str, dict] = {}
        place_view(live, model, model_id, view, view_id, objects, connections,
                   element_ids, relationship_ids)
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
        # The model path carries the artefact's full entry set too: a supersede copies the
        # predecessor's entries and the store upserts by key, so without the replace flag a
        # superseded prose row's entries survive beside the drawn objects (measured on T20,
        # 2026-12-09: 38 entries for 25 drawn objects, 15 for 8). `replace_entries` is the
        # store's full-set contract (#1736), the same flag the process bridge already sends.
        {"id": target["id"], "title": binding["title"], "purpose": binding.get("purpose"),
         "scope": binding.get("scope"), "stakeholders": binding.get("stakeholders"),
         "document_id": document_id, "meta": meta, "entries": entries,
         "replace_entries": True},
        key=key,
        header=f"# {binding['title']} — the model-backed draft\n\nAction "
               f"`architecture.artifacts_update` at If-Match {target['version']}. Document "
               f"{document_id}, graph {state['content_hash'][:12]}.",
        if_match=target["version"], read_action="architecture.artifacts_get",
        read_input={"id": target["id"]})


def ensure_document(live: Live, binding: dict, model: dict, rendered: dict, project_id: str) -> str:
    existing = live.read("documents.list", {"project_id": project_id,
                                            "category": CATEGORY, "limit": 200}).get("items", [])
    document = None
    for row in existing:
        meta = row.get("meta") or {}
        if meta.get("authoring_key") == binding["authoring_key"] \
                and meta.get("render_sha256") == rendered["content_sha256"]:
            document = row
            break
    if document is None:
        document = live.write(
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
        print(f"CREATE document {document['id']}: the render is stored as bytes")
    document_id = document["id"]
    ensure_published(live, document_id, binding)
    return document_id


def ensure_published(live: Live, document_id: str, binding: dict) -> None:
    """The render is a public output: request and publish it (idempotent).

    The engine refuses a public row with no servable content; a byte-backed row with its hash is
    served by the same route as a published parent's attachments, so this is the sanctioned path.
    """
    current = live.read("documents.get", {"id": document_id})
    if current.get("published_at"):
        print(f"SKIP   publish {document_id}: already a public output")
        return
    requested = live.write(
        "documents.request_publish", {"id": document_id}, key=binding["authoring_key"],
        header=f"# Request publish {document_id}\n\nAction `documents.request_publish` at If-Match "
               f"{current['version']}.",
        if_match=current["version"], read_action="documents.get", read_input={"id": document_id})
    live.write(
        "documents.publish", {"id": document_id, "publish": True}, key=binding["authoring_key"],
        header=f"# Publish the render {document_id}\n\nAction `documents.publish` at If-Match "
               f"{requested['version']}. The render is the artefact's public image.",
        if_match=requested["version"], read_action="documents.get", read_input={"id": document_id})
    print(f"PUBLISH document {document_id}: the render is a public output")


def heal_documents(live: Live, project: Project, rows: list) -> int:
    """Publish a live-head artefact's stored document when it is not a public output.

    A byte-backed render created before the engine could publish bytes stays unpublished, and an
    apply that skips a current artefact never reaches `ensure_document` to fix it. The document is
    already the artefact's (`document_id`), so publishing it is the whole repair: no model is
    re-synced, no artefact is superseded, and a published document costs one read.
    """
    published = 0
    for binding in project.bindings:
        own = find_artefact(rows, binding) or {}
        document_id = str(own.get("document_id") or "")
        if not document_id or str(own.get("status") or "") not in {"approved", "draft"}:
            continue
        if live.read("documents.get", {"id": document_id}).get("published_at"):
            continue
        ensure_published(live, document_id, binding)
        published += 1
    return published


def ensure_all_links(live: Live, project: Project, project_id: str) -> None:
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    # A project may publish several artefacts of one type (a process flow is an instance, not a
    # key), so the binding's own row is identified by its authoring_key, never by the type: the
    # latter would overwrite each successive row and orphan all but the last (conveyor#2503).
    # The link target stays type-keyed: check_links validates `to` as an artifact-type key and
    # refuses a self-type link, so the first binding of that type is the declared target.
    ids = {}
    targets = {}
    for binding in project.bindings + project.processes:
        row = find_artefact(rows, binding)
        if row is not None:
            ids[binding["authoring_key"]] = row["id"]
            targets.setdefault(binding["artifact_type_key"], row["id"])
    for binding in project.bindings + project.processes:
        own = ids.get(binding["authoring_key"])
        if own is None:
            continue
        existing = live.read("architecture.artifacts_links", {"id": own}).get("items", [])
        for link in binding.get("links") or []:
            target = targets.get(link["to"])
            if target is None:
                raise Refusal(f"{binding['_path'].name}: link target {link['to']} has no artefact")
            if any(edge.get("from_artifact_id") == own and edge.get("to_artifact_id") == target
                   and edge.get("kind") == link["kind"] for edge in existing):
                continue
            live.write(
                "architecture.artifacts_link",
                {"from_artifact_id": own, "to_artifact_id": target, "kind": link["kind"]},
                key=f"{binding['authoring_key']}-{link['to']}",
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

STEP_CRITERION_PREFIX = "step {position} `"
STEP_CRITERION_SUFFIX = "` executes and its declared effect holds"


def derive_steps(procedure: dict) -> list[dict]:
    """The steps of a process-less SOP (#1639, #1724).

    `procedures.get` carries no steps, and a human BPMN derives no process. The converter writes
    one acceptance criterion per step, exactly
    `step <n> `<action text>` executes and its declared effect holds`. The action text is sliced
    between the exact prefix (which pins the position) and the exact suffix, so a hand-edited,
    truncated or reordered list fails closed instead of silently losing a step; backticks inside
    the action text survive because neither delimiter depends on them.
    """
    criteria = procedure.get("acceptance_criteria")
    if not isinstance(criteria, list) or not criteria:
        raise Refusal("the process-less SOP carries no acceptance criteria; its steps are unknown")
    steps = []
    for index, entry in enumerate(criteria):
        position = index + 1
        text = entry.get("criterion") if isinstance(entry, dict) else None
        prefix = STEP_CRITERION_PREFIX.format(position=position)
        if (not isinstance(text, str) or not text.startswith(prefix)
                or not text.endswith(STEP_CRITERION_SUFFIX)
                or len(text) <= len(prefix) + len(STEP_CRITERION_SUFFIX)):
            raise Refusal(f"acceptance criterion {position} is not the converter's step sentence: "
                          f"{text!r}")
        steps.append({"position": position,
                      "action_text": text[len(prefix):-len(STEP_CRITERION_SUFFIX)]})
    return steps


def process_artefact_current(live: Live, own: dict, binding: dict) -> bool:
    """Whether a process artefact's entries are exactly the steps its procedure derives (#1724).

    The source hash alone cannot see a stale entry: the store upserts by (axis_a, axis_b) and a
    supersede copies the predecessor's rows, so a kind-keyed row a changed source no longer draws
    survives (measured: T10's head carried 18 entries for 15 steps; #1737's heads carried 30
    entries for 24 steps). A process-backed head is current only when it would verify against
    the live process and document — the same checks `verify` runs — because the store's replace
    mode (#1736) is deployed, so an update can now remove a drifted entry (conveyor#1737). A row
    with no procedure is not current: nothing can prove its step set.
    """
    meta = own.get("meta") or {}
    if str(meta.get("process_id") or "").strip():
        return not process_flow_problems(live, binding, own)
    procedure_id = meta.get("procedure_id")
    if not procedure_id:
        return False
    procedure = live.read("procedures.get", {"procedure_id": procedure_id})
    try:
        steps = derive_steps(procedure)
    except Refusal:
        return False
    expected = {(f"step:{step['position']}", step.get("kind") or "computed") for step in steps}
    entries = live.read("architecture.artifacts_entries", {"id": own["id"]}).get("items", [])
    return {(entry.get("axis_a"), entry.get("axis_b")) for entry in entries} == expected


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
    # #1639: a human BPMN derives the SOP and no process, so the field is omitted entirely.
    process_id = ingested.get("process_id")
    asset_id = ingested["source_asset_id"]
    procedure = live.read("procedures.get", {"procedure_id": procedure_id})
    if procedure.get("status") != "published":
        if process_id is None:
            # `procedures.validate` takes a process_id only (`ValidateIn`, deny_unknown_fields)
            # and 404s a missing process, so there is nothing to call for a process-less SOP.
            # The converter's checks ran at ingest; the source review and the human publication
            # gate carry the draft from here (#1724).
            print(f"SKIP   validate {binding['process_key']}: the action accepts only a "
                  f"process_id; the converter's checks ran at ingest and the source review and "
                  f"publication gate carry")
        else:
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
                 "note": binding.get("review_note") or (
                     f"Reviewed against the sources cited in {binding['_path'].name}; the steps "
                     f"follow the process's sequence flows."),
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
    if process_id is None:
        steps = derive_steps(procedure)
    else:
        process = live.read("processes.get", {"process_id": process_id})
        steps = process.get("steps") or []
    body = render_step_table(binding, steps)
    document = live.write(
        "documents.compose",
        {"title": f"{title} — step table", "project_id": project_id, "body": body,
         "category": CATEGORY, "unit": binding["project_key"],
         "meta": {"authoring_key": binding["authoring_key"],
                  "source_asset_id": asset_id, "process_key": binding["process_key"],
                  "procedure_id": procedure_id,
                  "converter_version": ingested.get("converter_version"),
                  **({"process_id": process_id} if process_id is not None else {})}},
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
        "source_asset_id": asset_id,
        "converter_version": ingested.get("converter_version"),
        "process_key": binding["process_key"],
        "procedure_id": procedure_id,
    }
    if process_id is not None:
        meta["process_id"] = process_id
    entries = [{"axis_a": f"step:{step['position']}", "axis_b": step.get("kind") or "computed",
                "value": {"name": step.get("action_text") or f"step {step['position']}",
                          "action_text": step.get("action_text")},
                "position": step["position"]} for step in steps]
    create_payload = {
        "project_id": project_id, "artifact_type_id": type_row["id"],
        "phase_code": type_row["phase_code"], "plateau": type_row["plateau"],
        "artifact_kind": type_row["artifact_kind"], "title": binding["title"],
        "purpose": binding.get("purpose"), "scope": binding.get("scope"),
        "stakeholders": binding.get("stakeholders"), "document_id": document_id,
        "meta": meta, "entries": entries}
    create_header = (f"# {binding['title']}\n\nAction `architecture.artifacts_create` for type "
                     f"{key} at {type_row['phase_code']}/{type_row['plateau']}. Procedure "
                     f"{procedure_id}, document {document_id}.")
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    own = find_artefact(rows, binding)
    if own is not None and process_id is None and own.get("status") != "superseded":
        # The entry store upserts by (axis_a, axis_b) and never removes a key the payload does
        # not name, while a supersede copies the predecessor's entries. A predecessor whose step
        # kinds differ therefore leaks stale kind-keyed rows into the new head (measured: T10's
        # head carried 18 entries for a 15-step SOP, three of them `gate`). A fresh row carries
        # exactly the derived set, so it is authored and approved first and the predecessor is
        # retired against it — the retire action's documented "legacy row against its typed
        # replacement". A predecessor whose keys are all in the derived set keeps the ordinary
        # supersede/update path; the process-backed path is untouched.
        own_entries = live.read("architecture.artifacts_entries", {"id": own["id"]}).get("items", [])
        derived = {(entry["axis_a"], entry["axis_b"]) for entry in entries}
        stale = [entry for entry in own_entries
                 if (entry.get("axis_a"), entry.get("axis_b")) not in derived]
        if stale:
            created = live.write(
                "architecture.artifacts_create", create_payload, key=key, header=create_header,
                read_action="architecture.artifacts_get", read_id_from_output="id")
            live.write(
                "architecture.artifacts_approve", {"id": created["id"]}, key=key,
                actor=APPROVER, if_match=created.get("version") or 1,
                header=f"# Approve {binding['title']}\n\nAction `architecture.artifacts_approve` "
                       f"for the fresh procedure-backed row {created['id']}; it replaces the "
                       f"predecessor whose entries carry keys this source no longer draws.",
                read_action="architecture.artifacts_get", read_input={"id": created["id"]})
            live.write(
                "architecture.artifacts_retire",
                {"id": own["id"], "replaced_by_id": created["id"],
                 "reason": "the procedure-backed replacement carries exactly the steps the "
                           "process-less SOP derives; the predecessor's entries kept keys this "
                           "source no longer draws (#1639/#1724)"},
                key=key, if_match=own["version"],
                header=f"# Retire {own['title']}\n\nAction `architecture.artifacts_retire` at "
                       f"If-Match {own['version']}, replaced by the approved row "
                       f"{created['id']}.",
                read_action="architecture.artifacts_get", read_input={"id": own["id"]})
            return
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
            "architecture.artifacts_create", create_payload, key=key, header=create_header,
            read_action="architecture.artifacts_get", read_id_from_output="id")
        return
    live.write(
        "architecture.artifacts_update",
        # The bridge payload is the artefact's full entry set: a predecessor row whose
        # `axis_b` key the source no longer draws must not survive (measured: #1737's
        # delivery_unit_lifecycle carried 30 entries for a 24-step process). The flag is
        # ignored by an engine that predates #1736 and prunes once that rollout lands.
        {"id": target["id"], "title": binding["title"], "purpose": binding.get("purpose"),
         "scope": binding.get("scope"), "stakeholders": binding.get("stakeholders"),
         "document_id": document_id, "meta": meta, "entries": entries,
         "replace_entries": True},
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
    standard = standard_by_key(live)
    rows = live.read("architecture.artifacts_list", {"project_id": project_id}).get("items", [])
    failures = 0
    for binding in project.bindings + project.processes:
        if only_key and binding["artifact_type_key"] != only_key:
            continue
        problems = verify_binding(live, binding, project, rows, standard)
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


def type_problems(row: dict, binding: dict, standard: dict) -> list[str]:
    """The live row's type must be the standard's row for the binding's key.

    A supersede copies the prior row's type id and `artifacts_update` cannot correct it, so a
    colliding authoring_key would otherwise keep the wrong type and verify would not notice.
    """
    expected = standard.get(binding.get("artifact_type_key"))
    if expected is None:
        return [f"type {binding.get('artifact_type_key')!r} is not in the live standard"]
    if row.get("artifact_type_id") != expected.get("id"):
        return [f"the row's artifact_type_id {row.get('artifact_type_id')!r} is not "
                f"{binding.get('artifact_type_key')!r} ({expected.get('id')!r})"]
    return []


def step_alignment_problems(entries: list[dict], steps: list[dict]) -> list[str]:
    """The entries must be the live steps, in order and by name — not merely the same count.

    conveyor#1461 P2: a kind-keyed row the live source no longer draws must be reported by the
    step it misaligns, never by its `axis_b` key alone. The count check is exact, and each
    ordered pair is compared by position and by the entry's `value.name`.
    """
    if len(entries) != len(steps):
        return [f"entries {len(entries)} != steps {len(steps)}"]
    problems: list[str] = []
    ordered_entries = sorted(entries, key=lambda entry: entry.get("position") or 0)
    ordered_steps = sorted(steps, key=lambda step: step.get("position") or 0)
    for entry, step in zip(ordered_entries, ordered_steps):
        position = step.get("position")
        name = (entry.get("value") or {}).get("name")
        expected_name = step.get("action_text") or f"step {position}"
        if entry.get("position") != position:
            problems.append(f"entry position {entry.get('position')} != step position "
                            f"{position}")
        if name != expected_name:
            problems.append(f"entry {entry.get('position')} name {name!r} != step name "
                            f"{expected_name!r}")
    return problems


def process_flow_problems(live: Live, binding: dict, row: dict) -> list[str]:
    """The process_flow checks against the live procedure, process and document.

    `verify_binding` and the apply's currency test share this body (conveyor#1737), so a head
    whose entries drifted from the live process is not current and the next apply repairs it.
    A row with no procedure_id cannot be proven at all and returns before any
    `procedures.get` with a null id. A read that refuses is reported as a problem, never raised.
    """
    meta = row.get("meta") or {}
    problems: list[str] = []
    if meta.get("renderer") != "none":
        problems.append("meta.renderer must be none")
    if meta.get("graph_hash"):
        problems.append("a BPMN artefact must not claim graph_hash")
    if not str(meta.get("procedure_id") or "").strip():
        problems.append("meta.procedure_id is empty")
        return problems
    try:
        procedure = live.read("procedures.get", {"procedure_id": meta.get("procedure_id")})
        if procedure.get("status") != "published":
            problems.append(f"procedure is {procedure.get('status')!r}, not published")
        if str(meta.get("process_id") or "").strip():
            process = live.read("processes.get", {"process_id": meta.get("process_id")})
            steps = process.get("steps") or []
        else:
            # #1639/#1724: a process-less SOP carries its steps as acceptance criteria; a
            # hand-edited list is a problem to report, never an exception that aborts the run.
            try:
                steps = derive_steps(procedure)
            except Refusal as refusal:
                problems.append(f"the process-less SOP's steps are not derivable: {refusal}")
                steps = []
        entries = live.read("architecture.artifacts_entries",
                            {"id": row["id"]}).get("items", [])
        problems += step_alignment_problems(entries, steps)
        # ...and the published document must be the step table these live steps render.
        document = live.read("documents.get", {"id": row.get("document_id")})
        if not document:
            problems.append("document_id does not resolve")
        else:
            if not document.get("published_at"):
                problems.append("the process document is not published")
            expected_body = render_step_table(binding, steps)
            expected_hash = hashlib.sha256(expected_body.encode()).hexdigest()
            if document.get("content_hash") != expected_hash:
                problems.append("document content_hash != the rendered step table at the live steps")
    except Refusal as refusal:
        problems.append(f"the live row could not be read: {refusal}")
    return problems


def verify_binding(live: Live, binding: dict, project: Project, rows: list,
                   standard: dict) -> list[str]:
    key = binding["artifact_type_key"]
    problems: list[str] = []
    row = find_artefact(rows, binding)
    if row is None:
        return [f"no artefact with authoring_key {binding['authoring_key']!r}"]
    problems += type_problems(row, binding, standard)
    if row.get("status") != "approved":
        problems.append(f"status is {row.get('status')!r}, not approved")
    # The check is for a prose row the unit should have retired. Another harness-authored row
    # of the same type is a different instance (a project may publish several procedures), not
    # an un-retired prose row; `meta.authoring_key` is the harness row's identity.
    others = [r for r in rows if r.get("artifact_type_id") == row.get("artifact_type_id")
              and r.get("id") != row.get("id") and r.get("status") == "approved"
              and not (r.get("meta") or {}).get("authoring_key")]
    if others:
        problems.append(f"another approved row of the same type still exists ({others[0]['id']}); "
                        "the prose row was not retired")
    meta = row.get("meta") or {}
    # conveyor#1461 P1: verify proves the artefact was applied from the source on disk. The
    # source hash is the one `apply` stores; a source edited after its last apply fails here.
    expected_source = (binding.get("_sha256") if not binding.get("model")
                       else source_sha(project.model_for(binding), binding))
    if meta.get("authoring_source_sha256") != expected_source:
        problems.append("meta.authoring_source_sha256 does not match the authored source "
                        "hash (the source changed after its last apply)")
    if not str(meta.get("viewpoint") or "").strip():
        problems.append("meta.viewpoint is empty")
    if not str(meta.get("building_block") or "").strip():
        problems.append("meta.building_block is empty")
    entries = live.read("architecture.artifacts_entries", {"id": row["id"]}).get("items", [])
    if not entries:
        problems.append("entries are empty")
    links = live.read("architecture.artifacts_links", {"id": row["id"]}).get("items", [])
    if key == "process_flow":
        problems.extend(process_flow_problems(live, binding, row))
        return problems
    # conveyor#1597: the entries are one row per drawn object (ensure_artefact). A row whose
    # entries are short of its view's objects was partially written; it is not approved work.
    expected_objects = drawn_objects(project.model_for(binding), binding)
    if len(entries) != expected_objects:
        problems.append(f"entries {len(entries)} != drawn objects {expected_objects}")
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
    if not document.get("published_at"):
        problems.append("the render document is not published; the artefact's image is not a "
                        "public output")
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


# ── coverage ───────────────────────────────────────────────────────────────────────────


def classify_rows(artefacts: list, type_by_id: dict, links: list | None = None) -> dict:
    """Approved diagram rows, split by what the register can and cannot model.

    The row's own `artifact_kind` is not the test: three approved business_capability_map rows
    carry a row kind other than "diagram", and filtering on it hid them (measured 2026-12-02).
    `links` is the record's edge list; None means the source did not carry edges (the live read),
    so the link term is not asserted rather than assumed false.
    """
    linked: set = set()
    for edge in links or []:
        if edge.get("kind") in ("derivation", "realization"):
            linked.add(edge.get("from_artifact_id"))
            linked.add(edge.get("to_artifact_id"))
    out = {"typed": [], "null_type": [], "projectless": [], "unclassified": []}
    for artefact in artefacts:
        if artefact.get("status") != "approved":
            continue
        type_row = type_by_id.get(artefact.get("artifact_type_id")) or {}
        kind = type_row.get("artifact_kind") or artefact.get("artifact_kind")
        if kind != "diagram":
            continue
        key = type_row.get("key")
        item = {"id": artefact.get("id"), "title": artefact.get("title") or "",
                "project_id": artefact.get("project_id"), "key": key,
                "meta": artefact.get("meta") or {},
                "document_id": artefact.get("document_id"),
                "entries": artefact.get("entries") or [],
                "linked": True if links is None else artefact.get("id") in linked}
        if not artefact.get("project_id"):
            out["projectless"].append(item)
        elif not key:
            out["null_type"].append(item)
        elif key not in NOTATION_BY_KEY:
            out["unclassified"].append(item)
        else:
            out["typed"].append(item)
    return out


def row_backed(row: dict) -> bool:
    """The same acceptance `verify_binding` asserts, over a row's stored metadata.

    The model branch includes the derivation/realization link `verify_binding` requires; the BPMN
    branch returns before that check, exactly as verification does.
    """
    meta = row.get("meta") or {}
    if row.get("key") == "process_flow" or meta.get("renderer") == "none":
        # A process-less SOP has no process_id (#1639); the procedure is the row's anchor.
        return (meta.get("renderer") == "none" and bool(str(meta.get("procedure_id") or "").strip())
                and bool(row.get("entries")))
    return (bool(row.get("document_id"))
            and all(str(meta.get(field) or "").strip() for field in MODEL_META)
            and bool(row.get("entries")) and bool(row.get("linked", True)))


def project_source_dir(project_key: str, repo_root: Path) -> Path | None:
    root = repo_root / "docs" / "architecture"
    if not root.exists():
        return None
    return next((p for p in root.iterdir()
                 if p.is_dir() and p.name.lower() == str(project_key).lower()), None)


def authored_state(project_key: str, repo_root: Path) -> tuple[set, dict | None, str]:
    """The repo's authored keys, the manifest's notation block, and the manifest's state."""
    directory = project_source_dir(project_key, repo_root)
    manifest_path = (directory / "manifest.json") if directory else None
    if manifest_path is None or not manifest_path.exists():
        return set(), None, "missing"
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return set(), None, "unreadable"
    keys: set = set()
    for entry in (manifest.get("artefacts") or []) + (manifest.get("processes") or []):
        try:
            binding = json.loads((directory / entry).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if binding.get("artifact_type_key"):
            keys.add(binding["artifact_type_key"])
    notation = manifest.get("notation")
    return keys, (notation if isinstance(notation, dict) else None), "ok"


def evidence_present(project_key: str, repo_root: Path) -> bool:
    directory = repo_root / "docs" / "evidence" / "asset-authoring" / str(project_key).lower()
    return directory.is_dir() and any(p.is_file() for p in directory.rglob("*"))


def coverage_matrix(arch: dict, programme: dict, *, repo_root: Path = ROOT) -> dict:
    type_by_id = {row.get("id"): row for row in (arch.get("standard") or [])}
    classes = classify_rows(arch.get("artifacts") or [], type_by_id, arch.get("links"))
    by_project: dict = {}
    for item in classes["typed"]:
        by_project.setdefault(item["project_id"], []).append(item)
    projects = {p.get("id"): p for p in (programme.get("projects") or [])}
    for project_id in by_project:
        if project_id not in projects:
            projects[project_id] = {"key": f"<unknown:{project_id}>", "status": "unknown",
                                    "name": "project not in the pack's programme", "id": project_id}
    rows = []
    satisfied_by_project: dict = {}
    for project_id, project in projects.items():
        items = by_project.get(project_id, [])
        approved = sorted({item["key"] for item in items})
        backed = sorted({item["key"] for item in items if row_backed(item)})
        authored, determination, manifest_state = authored_state(project.get("key") or "", repo_root)
        evidenced = evidence_present(project.get("key") or "", repo_root)
        satisfied = set(backed) | (authored if evidenced else set())
        satisfied_by_project[project_id] = satisfied
        rows.append({
            "project_key": project.get("key") or "", "project_id": project_id,
            "name": project.get("name") or "", "status": project.get("status") or "",
            "approved": approved, "backed": backed,
            "outstanding": [key for key in approved if key not in satisfied],
            "authored": sorted(authored), "manifest_state": manifest_state,
            "evidenced": evidenced, "determination": determination,
        })
    rows.sort(key=lambda row: (0 if row["project_key"] == "T19F" else
                               1 if row["project_key"] == "GEMBA-WALK" else
                               2 if row["status"] == "active" else 3, row["project_key"]))
    typed = classes["typed"]

    def in_place(item) -> bool:
        return item["key"] in satisfied_by_project.get(item["project_id"], set())

    totals = {
        "typed": len(typed),
        "backed": sum(1 for item in typed if row_backed(item)),
        "satisfied": sum(1 for item in typed if in_place(item)),
        "outstanding": sum(1 for item in typed if not in_place(item)),
        "null_type": len(classes["null_type"]),
        "projectless": len(classes["projectless"]),
        "unclassified": len(classes["unclassified"]),
        "projects": len(rows),
        "projects_outstanding": sum(1 for row in rows if row["outstanding"]),
        "determinations_recorded": sum(1 for row in rows if row["determination"] is not None),
        "determinations_missing": sum(1 for row in rows if row["approved"] and row["determination"] is None),
        "authored": sum(1 for row in rows if row["authored"]),
        "evidenced": sum(1 for row in rows if row["evidenced"]),
    }
    return {"generated_at": arch.get("generated_at"), "totals": totals, "rows": rows,
            "anomalies": {name: classes[name] for name in ("null_type", "projectless", "unclassified")}}


def determination_label(notation: dict | None) -> str:
    if not notation:
        return "missing"
    parts = []
    for lang in DETERMINATION_LANGS:
        entry = notation.get(lang) or {}
        if entry.get("required"):
            parts.append(f"{lang}: required ({', '.join(entry.get('keys') or [])})")
        else:
            parts.append(f"{lang}: not required")
    return "; ".join(parts)


def register_block(matrix: dict) -> str:
    t = matrix["totals"]
    rows = matrix["rows"]
    lines = [
        f"Generated from the record pack at {matrix['generated_at']} by "
        "`scripts/model-artefacts.py --coverage --report`. One row is one unit: the project's "
        "approved diagram keys become model-backed artefacts (ArchiMate, plus UML/BPMN where the "
        "design names a use-case or process subject). Order: the pilot (T19F), the game project "
        "(GEMBA-WALK), the active projects, then the closed ones in programme order.",
        "",
        f"**Approved diagrams: {t['typed']} typed in place (+{t['projectless']} project-less) — "
        f"{t['backed']} backed in the pack, {t['satisfied']} satisfied (backed or "
        f"authored+evidenced), {t['outstanding']} outstanding; {t['null_type']} legacy "
        f"null-type.** "
        f"Projects: {t['projects']} ({t['projects_outstanding']} with work outstanding); "
        f"{t['authored']} authored, {t['evidenced']} evidenced; "
        f"{t['determinations_recorded']} with a recorded determination "
        f"({t['determinations_missing']} missing).",
        "",
        "| # | Project | Status | Project id | Approved diagram keys | Authored | Evidenced | "
        "Backed (pack) | Determination |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for index, row in enumerate(rows, start=1):
        approved = ", ".join(row["approved"]) or "— (none)"
        if row.get("manifest_state") == "unreadable":
            authored = "unreadable"
        else:
            authored = f"{len(row['authored'])}/{len(row['approved'])}" if row["approved"] else "—"
        evidenced = "yes" if row["evidenced"] else "—"
        backed = f"{len(row['backed'])}/{len(row['approved'])}" if row["approved"] else "—"
        lines.append(f"| {index} | {row['project_key']} — {row['name']} | {row['status']} | "
                     f"`{row['project_id']}` | {approved} | {authored} | {evidenced} | {backed} | "
                     f"{determination_label(row['determination'])} |")
    anomalies = matrix["anomalies"]
    lines += ["", "### Anomalies — named, never silently skipped", ""]
    lines.append(f"**Null-type approved diagrams ({len(anomalies['null_type'])})** — no standard "
                 "type, so no model can bind them; the typed duplicate on the same project carries "
                 "the modelling obligation. Disposition: named to `programme-architect` (Unit 1).")
    lines += ["", "| Row | Title | Project |", "|---|---|---|"]
    for item in anomalies["null_type"]:
        lines.append(f"| `{item['id']}` | {item['title']} | `{item['project_id']}` |")
    lines += ["", f"**Project-less approved diagrams ({len(anomalies['projectless'])})** — the "
              "harness is project-scoped, so these cannot be applied; named to "
              "`programme-architect` (Unit 1).", "", "| Row | Title | Type |", "|---|---|---|"]
    for item in anomalies["projectless"]:
        lines.append(f"| `{item['id']}` | {item['title']} | {item['key'] or '— (no type)'} |")
    if anomalies["unclassified"]:
        lines += ["", f"**Unclassified keys ({len(anomalies['unclassified'])})** — a standard "
                  "diagram type absent from the notation map:", ""]
        for item in anomalies["unclassified"]:
            lines.append(f"- `{item['id']}` — {item['title']} ({item['key']})")
    zero = [row for row in rows if not row["approved"]]
    if zero:
        lines += ["", f"**Projects with no approved diagrams ({len(zero)}):** " +
                  "; ".join(f"{row['project_key']} ({row['status']})" for row in zero) + "."]
    unreadable = [row for row in rows if row.get("manifest_state") == "unreadable"]
    if unreadable:
        lines += ["", f"**Manifests unreadable ({len(unreadable)}):** " +
                  "; ".join(row["project_key"] for row in unreadable) + "."]
    return "\n".join(lines) + "\n"


def compose_register(existing: str | None, block: str) -> str:
    """Keep the hand-written prose; replace only the generated block after the marker.

    A document without the marker is appended to, never truncated: the prose above a missing
    marker is the lane's, and a generator that wipes it is the failure this function prevents.
    """
    if existing and REGISTER_MARKER in existing:
        return existing.split(REGISTER_MARKER, 1)[0] + REGISTER_MARKER + "\n\n" + block
    if existing:
        return existing.rstrip("\n") + "\n\n" + REGISTER_MARKER + "\n\n" + block
    return REGISTER_MARKER + "\n\n" + block


def coverage_html(matrix: dict) -> str:
    """The browsable analysis page: the register's matrix as one self-contained document."""
    t = matrix["totals"]

    def esc(value) -> str:
        return html.escape(str(value if value is not None else ""), quote=True)

    body_rows = []
    for row in matrix["rows"]:
        determination = row.get("determination") or {}
        if determination:
            det = "; ".join(
                f"{lang}: {'required' if (determination.get(lang) or {}).get('required') else 'not required'}"
                for lang in ("uml", "bpmn"))
        else:
            det = "missing"
        body_rows.append(
            "<tr>"
            f"<td>{esc(row.get('project_key'))}</td>"
            f"<td>{esc(row.get('name'))}</td>"
            f"<td>{esc(row.get('status'))}</td>"
            f"<td class='n'>{len(row.get('approved') or [])}</td>"
            f"<td class='n'>{len(row.get('authored') or [])}</td>"
            f"<td class='n'>{len(row.get('backed') or [])}</td>"
            f"<td class='n'>{len(row.get('outstanding') or [])}</td>"
            f"<td>{esc(det)}</td>"
            "</tr>")
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Model record analysis</title>
<style>
:root {{ --bg: #fbfaf7; --fg: #1f2426; --muted: #5b666b; --line: #d9d5cc; --accent: #0b5d6b; }}
@media (prefers-color-scheme: dark) {{
  :root {{ --bg: #14181a; --fg: #e8e4dc; --muted: #a3adb1; --line: #333c40; --accent: #5fc7d6; }}
}}
body {{ margin: 0; background: var(--bg); color: var(--fg);
  font: 16px/1.55 "Iowan Old Style", "Palatino Linotype", Georgia, serif; }}
main {{ max-width: 68rem; margin: 0 auto; padding: 2rem 1rem 4rem; }}
h1 {{ font-size: 1.7rem; line-height: 1.2; margin: 0 0 .3rem; }}
p.lede {{ color: var(--muted); margin: 0 0 1.6rem; max-width: 52rem; }}
.summary {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
  gap: .6rem; margin: 0 0 1.6rem; }}
.stat {{ border: 1px solid var(--line); border-radius: .5rem; padding: .6rem .8rem; }}
.stat b {{ display: block; font-size: 1.5rem; color: var(--accent); }}
.stat span {{ color: var(--muted); font-size: .82rem; }}
table {{ width: 100%; border-collapse: collapse; font-size: .82rem;
  font-family: ui-monospace, "SF Mono", Menlo, monospace; }}
th, td {{ text-align: left; padding: .35rem .5rem; border-bottom: 1px solid var(--line);
  vertical-align: top; }}
th {{ position: sticky; top: 0; background: var(--bg); }}
td.n {{ text-align: right; }}
.note {{ color: var(--muted); font-size: .82rem; margin-top: 1.2rem; }}
a {{ color: var(--accent); }}
</style>
</head>
<body>
<main>
<h1>The programme's model record</h1>
<p class="lede">Generated from the record pack at {esc(matrix.get('generated_at'))} by
<code>scripts/model-artefacts.py --coverage --report --format html</code>. One row is one unit;
the narrative analysis is <a href="../plans/asset-authoring-synthesis.md">the synthesis</a>.</p>
<section class="summary">
  <div class="stat"><b>{t['satisfied']}/{t['typed']}</b><span>approved diagram rows satisfied</span></div>
  <div class="stat"><b>{t['outstanding']}</b><span>outstanding rows</span></div>
  <div class="stat"><b>{t['determinations_recorded']}</b><span>projects with a determination</span></div>
  <div class="stat"><b>{t['determinations_missing']}</b><span>missing determinations</span></div>
  <div class="stat"><b>{t['backed']}</b><span>backed in the pack</span></div>
  <div class="stat"><b>{t['projects']}</b><span>projects</span></div>
</section>
<table>
<thead><tr><th>Project</th><th>Name</th><th>Status</th><th class="n">Approved</th>
<th class="n">Authored</th><th class="n">Backed</th><th class="n">Outstanding</th>
<th>UML / BPMN</th></tr></thead>
<tbody>
{''.join(body_rows)}
</tbody>
</table>
<p class="note">The document-backed catalogue/matrix family is asserted separately:
<code>python3 -I scripts/model-artefacts.py --coverage --non-diagram --check</code> (every
approved row's type against the adopted standard, its document published; out-of-profile types
are recorded in <code>docs/plans/asset-authoring-exceptions.json</code>).</p>
</main>
</body>
</html>
"""


def coverage_report(fmt: str, out_path: Path | None) -> int:
    matrix = coverage_matrix(read_json(PACK / "architecture.json"),
                             read_json(PACK / "programme.json"))
    if fmt == "json":
        text = json.dumps(matrix, indent=2, sort_keys=True) + "\n"
    elif fmt == "html":
        text = coverage_html(matrix)
    else:
        text = register_block(matrix)
    if out_path:
        if fmt == "md":
            existing = out_path.read_text(encoding="utf-8") if out_path.exists() else None
            out_path.write_text(compose_register(existing, text), encoding="utf-8")
        else:
            out_path.write_text(text, encoding="utf-8")
        print(f"coverage: {matrix['totals']['typed']} typed, {matrix['totals']['backed']} backed "
              f"-> {out_path}")
    else:
        print(text, end="")
    return 0


# The stamp is the generated header line only (#1446): anchored to a line start, so a content
# row that quotes the phrase is compared as content, never normalised away.
GENERATED_AT = re.compile(r"^Generated from the record pack at (.+?) by", re.MULTILINE)
STAMP_PLACEHOLDER = "Generated from the record pack at <stamp> by"


def stamp_normalised(text: str) -> str:
    """Normalise the record's publish stamp. A pack republish changes this token and nothing
    else, so the register check compares content with the stamp held fixed (#1446)."""
    return GENERATED_AT.sub(STAMP_PLACEHOLDER, text)


def register_stamp(text: str) -> str | None:
    match = GENERATED_AT.search(text)
    return match.group(1) if match else None


def register_stamp_drift(actual: str, matrix: dict) -> tuple[str, str] | None:
    """(register stamp, record stamp) when the register differs from the record only in the
    publish stamp; None when it matches exactly or any content differs."""
    expected = compose_register(actual, register_block(matrix))
    if expected == actual or stamp_normalised(expected) != stamp_normalised(actual):
        return None
    found, record = register_stamp(actual), register_stamp(expected)
    return (found, record) if found is not None and record is not None else None


def register_problems(actual: str, matrix: dict) -> list[str]:
    expected = compose_register(actual, register_block(matrix))
    if expected == actual:
        return []
    # A stamp-only difference is a pack republish, not a content disagreement; every other
    # difference still returns the first differing line, with the stamp normalised on both sides.
    want_text, got_text = stamp_normalised(expected), stamp_normalised(actual)
    if want_text == got_text:
        return []
    for number, (want, got) in enumerate(zip(want_text.splitlines(), got_text.splitlines()),
                                            start=1):
        if want != got:
            return [f"line {number}: expected {want!r}, found {got!r}"]
    return [f"the register has {len(actual.splitlines())} lines, the generated one "
            f"{len(expected.splitlines())}"]


def coverage_check(path: Path = REGISTER_DOC) -> int:
    matrix = coverage_matrix(read_json(PACK / "architecture.json"),
                             read_json(PACK / "programme.json"))
    try:
        actual = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"FAIL: cannot read {path}: {error}", file=sys.stderr)
        return 1
    problems = register_problems(actual, matrix)
    if problems:
        print(f"FAIL: the register disagrees with the record at {problems[0]}", file=sys.stderr)
        print(f"FAIL: regenerate it with `python3 scripts/model-artefacts.py --coverage "
              f"--report --format md --out {path}`, never by hand", file=sys.stderr)
        return 1
    drift = register_stamp_drift(actual, matrix)
    if drift:
        print(f"coverage: the register content matches the record; its publish stamp {drift[0]} "
              f"predates the record's {drift[1]} (the next report refreshes it)")
    else:
        print(f"coverage: the register matches the record ({matrix['totals']['typed']} typed, "
              f"{matrix['totals']['backed']} backed)")
    return 0


def coverage_complete() -> int:
    matrix = coverage_matrix(read_json(PACK / "architecture.json"),
                             read_json(PACK / "programme.json"))
    failures: list[str] = []
    for row in matrix["rows"]:
        if row["approved"] and row["determination"] is None:
            failures.append(f"{row['project_key']}: no recorded UML/BPMN determination")
        for key in row["outstanding"]:
            failures.append(f"{row['project_key']}: {key} is neither backed nor authored+evidenced")
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    t = matrix["totals"]
    print(f"coverage complete: {t['typed']} typed rows satisfied; {t['null_type']} null-type and "
          f"{t['projectless']} project-less rows named; {t['determinations_recorded']} determinations")
    return 0


def coverage_live() -> int:
    """The live read: what each project's rows say now, through the sanctioned operator path.

    Read-only. It needs the transport (`CONVEYOR_SSH_KEY`, `CONVEYOR_HOST`); it is the live
    truth the pack lags, never a substitute for `--verify`'s render and procedure probes.
    """
    programme = read_json(PACK / "programme.json")
    profile = record("architecture.profile_get", {}).get("read") or {}
    type_by_id = {row["id"]: row for row in (profile.get("standard") or [])}
    rows = []
    for project in programme.get("projects") or []:
        artefacts = record("architecture.artifacts_list",
                           {"project_id": project.get("id")}).get("read") or {}
        classes = classify_rows(artefacts.get("items") or [], type_by_id)
        # The list projection carries no entries (measured 2026-12-02 on SPEC-V2: three approved
        # process_flow rows read as entries=0), so reading backing from it alone can never mark a
        # live row backed. Read the entries only for rows that pass every other part of the
        # predicate; that is the live proof the steps exist.
        backed = set()
        for item in classes["typed"]:
            if not row_backed({**item, "entries": [True]}):
                continue
            entries = record("architecture.artifacts_entries", {"id": item["id"]}).get("read") or {}
            if entries.get("items"):
                backed.add(item["key"])
        rows.append({"project_key": project.get("key"),
                     "typed": sorted({item["key"] for item in classes["typed"]}),
                     "backed": sorted(backed),
                     "null_type": len(classes["null_type"])})
    print(json.dumps({"source": "live", "projects": rows}, indent=2, sort_keys=True))
    return 0


# The approved document-backed family: catalogs and matrices carry a document, not a model.
# The adopted standard lists their types as mandatory (`architecture.profile_get`), and the
# artefact standard's backing for them is the published document. Measured live 2026-12-03
# (#1327, #1405): 304 approved rows (catalog 241, matrix 61, principles 2), every one with a type
# in the adopted profile. `--coverage --non-diagram --check` reads the committed pack, not the
# live record, so it names 300 until the next pack refresh.
NON_DIAGRAM_KINDS = ("catalog", "matrix", "principles_catalog")


EXCEPTIONS_DOC = ROOT / "docs" / "plans" / "asset-authoring-exceptions.json"


def load_exceptions() -> dict:
    """The recorded out-of-profile types: a committed row per type key, with its reason."""
    if not EXCEPTIONS_DOC.exists():
        return {}
    data = read_json(EXCEPTIONS_DOC)
    return {row.get("key"): row.get("reason") or "" for row in data.get("exceptions") or []}


def row_type_key(row: dict, type_by_id: dict) -> str | None:
    """A row's type key from the standard's type row, falling back to its meta. The row's own
    kind is not the test: model-backed capability-map rows carry catalog/matrix row kinds."""
    type_row = type_by_id.get(row.get("artifact_type_id")) or {}
    return type_row.get("key") or (row.get("meta") or {}).get("artifact_key")


def non_diagram_rows(artefacts: list, type_by_id: dict) -> list:
    """The approved document-backed rows: a type the standard defines whose key is not a
    diagram key."""
    diagram_keys = set(NOTATION_BY_KEY)
    rows = []
    for row in artefacts:
        if row.get("status") != "approved":
            continue
        type_row = type_by_id.get(row.get("artifact_type_id")) or {}
        kind = type_row.get("artifact_kind") or row.get("artifact_kind")
        if kind not in NON_DIAGRAM_KINDS:
            continue
        key = row_type_key(row, type_by_id)
        if key in diagram_keys:
            continue
        rows.append({**row, "_type_key": key})
    return rows


def non_diagram_types(requirements) -> set:
    """The type keys the adopted standard names, from its phase → plateau → keys map (or the
    flat list the fixture and an older profile shape use)."""
    named: set[str] = set()
    if isinstance(requirements, dict):
        for by_plateau in requirements.values():
            if isinstance(by_plateau, dict):
                for keys in by_plateau.values():
                    named.update(key for key in keys if isinstance(key, str))
            elif isinstance(by_plateau, list):
                named.update(key for key in by_plateau if isinstance(key, str))
    elif isinstance(requirements, list):
        for row in requirements:
            if isinstance(row, dict) and row.get("key"):
                named.add(row["key"])
            elif isinstance(row, str):
                named.add(row)
    return named


def non_diagram_anomalies(artefacts: list, documents: dict, requirements, type_by_id: dict,
                          exceptions: dict) -> tuple[list, list]:
    """Every approved document-backed row needs a type the standard names (or a recorded
    exception) and a published document. Pure classification, so `--self-test` pins the shapes."""
    named = non_diagram_types(requirements)
    rows = non_diagram_rows(artefacts, type_by_id)
    failures: list[str] = []
    for row in rows:
        key = row.get("_type_key")
        label = key or row.get("id")
        if key is None:
            failures.append(f"{label}: no artefact type (unknown type "
                            f"{row.get('artifact_type_id')})")
        elif key not in named and key not in exceptions:
            failures.append(f"{key}: the adopted standard names no such artefact type and no "
                            "exception records it")
        document_id = row.get("document_id")
        if document_id is None:
            failures.append(f"{label}: no document")
            continue
        document = documents.get(document_id)
        if document is None:
            failures.append(f"{label}: document {document_id} is not readable")
        elif document.get("status") != "active" or not document.get("published_at"):
            failures.append(f"{label}: document {document_id} is not a published active document "
                            f"(status={document.get('status')}, "
                            f"published_at={document.get('published_at')})")
    return rows, failures


def coverage_non_diagram(*, report: bool, out_path: Path | None) -> int:
    """The document-backed half of the record: every approved catalog/matrix row, its type in
    the adopted standard, and its document published. Read-only through the operator path."""
    profile = record("architecture.profile_get", {}).get("read") or {}
    requirements = ((profile.get("profile") or {}).get("artifact_requirements")) or []
    type_by_id = {row.get("id"): row for row in (profile.get("standard") or [])}
    exceptions = load_exceptions()
    artefacts = (record("architecture.artifacts_list", {"limit": 1000}).get("read")
                 or {}).get("items") or []
    documents: dict = {}
    cursor = None
    while True:
        payload: dict = {"limit": 200}
        if cursor:
            payload["cursor"] = cursor
        page = record("documents.list", payload).get("read") or {}
        for document in page.get("items") or []:
            documents[document["id"]] = document
        cursor = page.get("next_cursor")
        if not cursor:
            break
    rows, failures = non_diagram_anomalies(artefacts, documents, requirements, type_by_id,
                                           exceptions)
    kinds: dict = {}
    for row in rows:
        type_row = type_by_id.get(row.get("artifact_type_id")) or {}
        kind = type_row.get("artifact_kind") or row.get("artifact_kind")
        kinds[kind] = kinds.get(kind, 0) + 1
    projects = {row.get("project_id") for row in rows if row.get("project_id")}
    if report:
        for row in sorted(rows, key=lambda r: ((r.get("_type_key") or ""),
                                               r.get("project_id") or "", r.get("id") or "")):
            print(f"  {str(row.get('_type_key')):28} {row.get('status')}  "
                  f"{row.get('title', '')[:64]}")
    if out_path:
        out_path.write_text(json.dumps({"rows": rows, "failures": failures}, indent=1) + "\n")
    print(f"coverage non-diagram: {len(rows)} approved document-backed rows "
          f"({', '.join(f'{kind}={count}' for kind, count in sorted(kinds.items()))}) across "
          f"{len(projects)} projects; {len(failures)} anomalies")
    for failure in failures:
        print(f"FAIL: {failure}", file=sys.stderr)
    return 1 if failures else 0


def inventory(out_path: Path | None) -> int:
    matrix = coverage_matrix(read_json(PACK / "architecture.json"),
                             read_json(PACK / "programme.json"))
    block = register_block(matrix)
    if out_path:
        existing = out_path.read_text(encoding="utf-8") if out_path.exists() else None
        out_path.write_text(compose_register(existing, block), encoding="utf-8")
        print(f"inventory: {matrix['totals']['projects']} projects -> {out_path}")
    else:
        print(block, end="")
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
        # A project may publish several process flows of one type, each with its own
        # authoring_key; a duplicate authoring_key is refused.
        two = root / "two"
        (two / "processes").mkdir(parents=True)

        def process_json(name: str, authoring: str) -> dict:
            return {"schema": SCHEMA, "project_key": "TWO", "artifact_type_key": "process_flow",
                    "authoring_key": authoring, "process_key": name, "source_key": f"{name}-v1",
                    "title": name, "xml": f"processes/{name}.bpmn"}

        xml = ('<?xml version="1.0"?><definitions '
               'xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">'
               '<startEvent id="s"/><task id="t"/></process></definitions>')
        (two / "manifest.json").write_text(json.dumps({
            "schema": SCHEMA, "project_key": "TWO",
            "project_id": "00000000-0000-0000-0000-000000000000",
            "models": [], "artefacts": [],
            "processes": ["processes/one.json", "processes/two.json"],
            "notation": {
                "uml": {"required": False, "keys": [], "reason": "none",
                        "sources": ["docs/SPEC_V2.md"]},
                "bpmn": {"required": True, "keys": ["process_flow"],
                         "sources": ["docs/SPEC_V2.md"]}}}))
        for name in ("one", "two"):
            (two / "processes" / f"{name}.json").write_text(
                json.dumps(process_json(name, f"two-{name}")))
            (two / "processes" / f"{name}.bpmn").write_text(xml)
        try:
            ARCH_ROOT = root
            multi = check_project("TWO", profiles)
        finally:
            ARCH_ROOT = original
        if any("second binding" in problem for problem in multi):
            print(f"FAIL: a project's second process flow was refused: {multi}", file=sys.stderr)
            return 1
        (two / "processes" / "two.json").write_text(json.dumps(process_json("two", "two-one")))
        try:
            ARCH_ROOT = root
            duplicate = check_project("TWO", profiles)
        finally:
            ARCH_ROOT = original
        if not any("duplicate authoring_key" in problem for problem in duplicate):
            print(f"FAIL: a duplicate authoring_key was accepted: {duplicate}", file=sys.stderr)
            return 1
        # conveyor#2503 — ensure_all_links must give every artefact of a repeated type its own
        # edge. Two process flows with distinct authoring_keys each derive from the one
        # application_realization; a type-keyed `own` would orphan the first flow.
        link = {"to": "application_realization", "kind": "derivation"}
        flows = [dict(process_json("one", "two-one"), links=[link]),
                 dict(process_json("two", "two-two"), links=[link])]
        realization = {"schema": SCHEMA, "project_key": "TWO",
                       "artifact_type_key": "application_realization",
                       "authoring_key": "two-realization", "title": "Realization"}
        rows = [
            {"id": "a-one", "meta": {"authoring_key": "two-one"}},
            {"id": "a-two", "meta": {"authoring_key": "two-two"}},
            {"id": "a-target", "meta": {"authoring_key": "two-realization"}},
        ]

        class FixtureProject:
            bindings = [realization]
            processes = flows

        class RecordingLive:
            def __init__(self):
                self.writes = []
                self.edges: dict[str, list] = {}

            def read(self, action, payload):
                if action == "architecture.artifacts_list":
                    return {"items": rows}
                if action == "architecture.artifacts_links":
                    return {"items": self.edges.get(payload["id"], [])}
                raise AssertionError(f"unexpected read {action}")

            def write(self, action, payload, *, key, header, **_kwargs):
                self.writes.append({"key": key, **payload})
                self.edges.setdefault(payload["from_artifact_id"], []).append(
                    {"from_artifact_id": payload["from_artifact_id"],
                     "to_artifact_id": payload["to_artifact_id"], "kind": payload["kind"]})

        live = RecordingLive()
        ensure_all_links(live, FixtureProject(), "self-test-project")
        if len(live.writes) != 2 or {w["from_artifact_id"] for w in live.writes} != {"a-one", "a-two"}:
            print(f"FAIL: LINKFIX.1 not every process flow received its own edge: {live.writes}",
                  file=sys.stderr)
            return 1
        if any(w["to_artifact_id"] != "a-target" for w in live.writes):
            print(f"FAIL: LINKFIX.1 a target is not the type-keyed row: {live.writes}",
                  file=sys.stderr)
            return 1
        if len({w["key"] for w in live.writes}) != 2:
            print(f"FAIL: LINKFIX.1 the write keys collide: {live.writes}", file=sys.stderr)
            return 1
        print("  self-test: LINKFIX.1 two process flows each receive their derivation edge")
        written = len(live.writes)
        ensure_all_links(live, FixtureProject(), "self-test-project")
        if len(live.writes) != written:
            print(f"FAIL: LINKFIX.2 the re-run wrote again: {live.writes[written:]}", file=sys.stderr)
            return 1
        print("  self-test: LINKFIX.2 a re-run writes nothing, and the target still resolves by type")
        # conveyor#1576 — the manifest names the binding JSON, never the .bpmn source; the
        # binding's `xml` is what points at the BPMN. A direct .bpmn entry is refused with the
        # rule named, not a JSON parse error.
        direct = root / "direct"
        (direct / "processes").mkdir(parents=True)
        (direct / "processes" / "one.bpmn").write_text(xml)
        (direct / "manifest.json").write_text(json.dumps({
            "schema": SCHEMA, "project_key": "DIRECT",
            "project_id": "00000000-0000-0000-0000-000000000000",
            "models": [], "artefacts": [], "processes": ["processes/one.bpmn"]}))
        try:
            ARCH_ROOT = root
            try:
                check_project("DIRECT", profiles)
            except Refusal as refusal:
                if "binding JSON" not in str(refusal):
                    print(f"FAIL: a direct .bpmn entry was refused without the rule: {refusal}",
                          file=sys.stderr)
                    return 1
            else:
                print("FAIL: a manifest's processes list accepted a .bpmn entry", file=sys.stderr)
                return 1
        finally:
            ARCH_ROOT = original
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

        # conveyor#1461 — the verifier proves the authored source (RV.1), the published
        # steps (RV.2) and the manifest's process_flow citation (RV.3). The live reads are
        # stubbed; each fixture isolates the refusal.
        class StubLive:
            def __init__(self, *, entries, links, document, model, rendered,
                         procedure=None, process=None):
                self.responses = {
                    "architecture.artifacts_entries": {"items": entries},
                    "architecture.artifacts_links": {"items": links},
                    "documents.get": document,
                    "models.get": model,
                    "procedures.get": procedure or {},
                    "processes.get": process or {},
                }
                self.rendered = rendered

            def read(self, action, payload):
                return self.responses[action]

            def export(self, action, payload, **kwargs):
                return self.rendered

        class StubProject:
            def __init__(self, model):
                self._model = model

            def model_for(self, binding):
                return self._model

            def binding_by_type(self, type_key):
                return None

        fixture_model = {"_sha256": "model-sha", "_path": Path("models/bad.json"),
                         "views": [{"key": "v", "objects": [{"element": "a"}]}]}
        fixture_binding = {"artifact_type_key": "solution_concept",
                           "authoring_key": "bad-solution_concept", "model": "models/bad.json",
                           "view": "v", "title": "Bad", "building_block": "ArchiMate 3.2",
                           "viewpoint": "Solution Concept", "_sha256": "binding-sha"}
        fixture_row = {
            "id": "a1", "artifact_type_id": "t-solution", "status": "approved",
            "document_id": "d1",
            "meta": {"authoring_key": "bad-solution_concept",
                     # The authored source on disk is `source_sha(fixture_model, fixture_binding)`;
                     # a stale row stores anything else.
                     "authoring_source_sha256": "not-the-source",
                     "viewpoint": "Solution Concept", "building_block": "ArchiMate 3.2",
                     "model_id": "m", "view_id": "v", "graph_hash": "g",
                     "render_sha256": "r"}}
        fixture_live = StubLive(
            entries=[{"axis_a": "e", "axis_b": "business_actor",
                      "value": {"name": "A"}, "position": 0}],
            links=[{"from_artifact_id": "a1", "to_artifact_id": "a2", "kind": "derivation"}],
            document={"id": "d1", "content_hash": "r", "content_type": "image/svg+xml",
                      "published_at": "2026-12-04T00:00:00Z"},
            model={"id": "m", "published_revision_id": "rev",
                   "latest_validation_run": {"content_hash": "g"}},
            rendered={"graph_hash": "g", "content_sha256": "r",
                      "media_type": "image/svg+xml"})
        stale = verify_binding(fixture_live, fixture_binding, StubProject(fixture_model),
                               [fixture_row],
                               {"solution_concept": {"id": "t-solution"}})
        if not any("authoring_source_sha256" in problem for problem in stale):
            print(f"FAIL: RV.1 a stale source was not refused: {stale}", file=sys.stderr)
            return 1
        print("  self-test: RV.1 a stale source fails verify")

        process_binding = {"artifact_type_key": "process_flow", "authoring_key": "p-bad",
                           "process_key": "delivery_unit_lifecycle", "title": "P",
                           "xml": "processes/p.bpmn", "_sha256": "process-sha"}
        process_row = {
            "id": "p1", "artifact_type_id": "t-bpmn", "status": "approved",
            "document_id": "d2",
            "meta": {"authoring_key": "p-bad", "authoring_source_sha256": "process-sha",
                     "viewpoint": "process flow", "building_block": "BPMN 2.0",
                     "renderer": "none", "process_id": "proc-1", "procedure_id": "proc-2"}}
        fixture_steps = [{"position": 1, "action_text": "Inspect"},
                         {"position": 2, "action_text": "Release"}]
        # The entries carry swapped positions: the reordered artifact is what RV.2 refuses.
        fixture_entries = [
            {"axis_a": "step:2", "axis_b": "computed",
             "value": {"name": "Inspect", "action_text": "Inspect"}, "position": 2},
            {"axis_a": "step:1", "axis_b": "computed",
             "value": {"name": "Release", "action_text": "Release"}, "position": 1},
        ]
        fixture_body = render_step_table(process_binding, fixture_steps)
        process_live = StubLive(
            entries=fixture_entries,
            links=[{"from_artifact_id": "p1", "to_artifact_id": "p2", "kind": "derivation"}],
            document={"id": "d2",
                      "content_hash": hashlib.sha256(fixture_body.encode()).hexdigest(),
                      "published_at": "2026-12-04T00:00:00Z"},
            model={}, rendered={},
            procedure={"id": "proc-2", "status": "published"},
            process={"id": "proc-1", "steps": fixture_steps})
        reordered = verify_binding(process_live, process_binding, StubProject(fixture_model),
                                   [process_row],
                                   {"process_flow": {"id": "t-bpmn"}})
        if not any("name" in problem or "position" in problem for problem in reordered):
            print(f"FAIL: RV.2 a reordered step was not refused: {reordered}", file=sys.stderr)
            return 1
        print("  self-test: RV.2 a reordered step fails verify")

        # RV.3 — a manifest cites "delivery-unit lifecycle" but the id resolves to the
        # tranche_review process, so the check must refuse and quote the citation.
        class CitationProject:
            def __init__(self, manifest):
                self.manifest = manifest

        citation_id = "11111111-2222-3333-4444-555555555555"
        pack = root / "pack"
        pack.mkdir()
        (pack / "architecture.json").write_text(json.dumps({
            "artifacts": [{"id": citation_id, "key": "process_flow",
                           "meta": {"process_key": "tranche_review"}}]}))
        citation_project = CitationProject({"notation": {"bpmn": {
            "required": True, "keys": ["process_flow"], "reason": "",
            "sources": [f"the delivery-unit lifecycle process_flow {citation_id}"]}}})
        global PACK
        original_pack = PACK
        try:
            PACK = pack
            mis_cited = citation_problems(citation_project)
        finally:
            PACK = original_pack
        if not any(citation_id in problem and "tranche_review" in problem
                   for problem in mis_cited):
            print(f"FAIL: RV.3 a mis-cited process artefact was not refused: {mis_cited}",
                  file=sys.stderr)
            return 1
        print("  self-test: RV.3 a mis-cited process artefact is caught")

        # #1987 — the completeness gate must refuse an approved diagram row that is neither
        # backed nor authored+evidenced. The fixture pack carries one approved row on a project
        # with no source directory and no evidence, so `--coverage --complete` exits 1 naming it.
        complete_pack = root / "complete-pack"
        complete_pack.mkdir()
        (complete_pack / "architecture.json").write_text(json.dumps({
            "standard": [{"id": "t-diagram", "key": "solution_concept",
                          "artifact_kind": "diagram"}],
            "artifacts": [{"id": "a-complete", "project_id": "self-test-project",
                           "artifact_type_id": "t-diagram", "status": "approved",
                           "document_id": None, "meta": {}, "entries": []}],
            "links": []}))
        (complete_pack / "programme.json").write_text(json.dumps({
            "projects": [{"id": "self-test-project", "key": "SELF-TEST-NO-SOURCE",
                          "name": "Self-test", "status": "active"}]}))
        try:
            PACK = complete_pack
            complete_out, complete_err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(complete_out), \
                    contextlib.redirect_stderr(complete_err):
                complete_code = coverage_complete()
        finally:
            PACK = original_pack
        complete_text = complete_out.getvalue() + complete_err.getvalue()
        if complete_code != 1 or "SELF-TEST-NO-SOURCE" not in complete_text \
                or "solution_concept" not in complete_text:
            print(f"FAIL: COMPLETE.1 an outstanding row was not refused: exit {complete_code}, "
                  f"output {complete_text!r}", file=sys.stderr)
            return 1
        print("  self-test: COMPLETE.1 an outstanding row fails --coverage --complete")

        # conveyor#1597 — verify proves the entries are exactly the drawn objects, and a short
        # row is not current, so the next apply re-authors it. The source model carries two
        # objects on the bound view; the pass fixture writes two entries, the short one entry.
        source_model = {"_sha256": "model-sha-2", "_path": Path("models/bad.json"),
                        "views": [{"key": "v", "objects": [{"element": "a"}, {"element": "b"}]}]}
        source_binding = dict(fixture_binding, _sha256="binding-sha-2")
        source_row = {
            "id": "a2", "artifact_type_id": "t-solution", "status": "approved",
            "document_id": "d1",
            "meta": {"authoring_key": "bad-solution_concept",
                     "authoring_source_sha256": source_sha(source_model, source_binding),
                     "viewpoint": "Solution Concept", "building_block": "ArchiMate 3.2",
                     "model_id": "m", "view_id": "v", "graph_hash": "g",
                     "render_sha256": "r"}}
        two_entries = [
            {"axis_a": "e1", "axis_b": "business_actor", "value": {"name": "A"}, "position": 0},
            {"axis_a": "e2", "axis_b": "business_actor", "value": {"name": "B"}, "position": 1},
        ]
        one_entry = two_entries[:1]

        def entries_live(entries):
            return StubLive(
                entries=entries,
                links=[{"from_artifact_id": "a2", "to_artifact_id": "a3", "kind": "derivation"}],
                document={"id": "d1", "content_hash": "r", "content_type": "image/svg+xml",
                          "published_at": "2026-12-04T00:00:00Z"},
                model={"id": "m", "published_revision_id": "rev",
                       "latest_validation_run": {"content_hash": "g"}},
                rendered={"graph_hash": "g", "content_sha256": "r",
                          "media_type": "image/svg+xml"})

        complete = verify_binding(entries_live(two_entries), source_binding,
                                  StubProject(source_model), [source_row],
                                  {"solution_concept": {"id": "t-solution"}})
        if complete:
            print(f"FAIL: entries-count-pass the exact entry count did not pass verify: {complete}",
                  file=sys.stderr)
            return 1
        print("  self-test: entries-count-pass the exact entry count passes verify")

        short = verify_binding(entries_live(one_entry), source_binding,
                               StubProject(source_model), [source_row],
                               {"solution_concept": {"id": "t-solution"}})
        if not any("entries 1 != drawn objects 2" in problem for problem in short):
            print(f"FAIL: entries-count-short a short row was not refused: {short}",
                  file=sys.stderr)
            return 1
        print("  self-test: entries-count-short one missing entry fails verify")

        live_short = entries_live(one_entry)
        if _current(live_short, [source_row], source_binding, source_model):
            print("FAIL: entries-current-drift a short row was current", file=sys.stderr)
            return 1
        live_short.responses["architecture.artifacts_entries"]["items"] = two_entries
        if not _current(live_short, [source_row], source_binding, source_model):
            print("FAIL: entries-current-drift a restored row was not current", file=sys.stderr)
            return 1
        print("  self-test: entries-current-drift a short row is re-authored")

        # Coverage classifies by the TYPE's kind, and surfaces what it cannot model.
        standard = [
            {"id": "t-diagram", "key": "solution_concept", "artifact_kind": "diagram"},
            {"id": "t-bpmn", "key": "process_flow", "artifact_kind": "diagram"},
            {"id": "t-catalog", "key": "requirements_catalog", "artifact_kind": "catalog"},
        ]
        model_meta = {"viewpoint": "Solution Concept", "building_block": "ArchiMate 3.2",
                      "model_id": "m", "view_id": "v", "graph_hash": "g", "render_sha256": "r"}

        def coverage_row(row_id, type_id, project="p1", meta=None, entries=(1,),
                         row_kind="catalog"):
            return {"id": row_id, "title": row_id, "artifact_type_id": type_id,
                    "project_id": project, "status": "approved", "meta": meta or {},
                    "document_id": "doc", "entries": list(entries), "artifact_kind": row_kind}

        classes = classify_rows([
            coverage_row("typed", "t-diagram", meta=model_meta),
            coverage_row("hidden", "t-diagram", meta=model_meta),
            coverage_row("null", None, row_kind="diagram"),
            coverage_row("free", "t-diagram", project=None),
            coverage_row("bpmn", "t-bpmn", meta={"renderer": "none", "process_id": "p",
                                                 "procedure_id": "q"}),
            coverage_row("catalog", "t-catalog"),
        ], {row["id"]: row for row in standard},
            [{"from_artifact_id": "typed", "to_artifact_id": "x", "kind": "derivation"}])
        if len(classes["typed"]) != 3:
            print(f"FAIL: coverage typed rows {len(classes['typed'])} != 3 "
                  "(the row kind must not filter)", file=sys.stderr)
            return 1
        if len(classes["null_type"]) != 1 or len(classes["projectless"]) != 1:
            print("FAIL: coverage did not surface the null-type/project-less rows", file=sys.stderr)
            return 1
        if not row_backed({"key": "solution_concept", "meta": model_meta, "document_id": "d",
                           "entries": [1]}):
            print("FAIL: the model backing predicate refused a complete row", file=sys.stderr)
            return 1
        if row_backed({"key": "solution_concept", "meta": {**model_meta, "graph_hash": ""},
                       "document_id": "d", "entries": [1]}):
            print("FAIL: the model backing predicate accepted a row with no graph_hash",
                  file=sys.stderr)
            return 1
        if not row_backed({"key": "process_flow", "meta": {"renderer": "none", "process_id": "p",
                                                           "procedure_id": "q"}, "entries": [1]}):
            print("FAIL: the BPMN backing predicate refused a procedure-backed row", file=sys.stderr)
            return 1
        if not row_backed({"key": "process_flow", "meta": {"renderer": "none",
                                                           "procedure_id": "q"}, "entries": [1]}):
            print("FAIL: the BPMN backing predicate refused a process-less row", file=sys.stderr)
            return 1
        if row_backed({"key": "process_flow", "meta": {"renderer": "none", "process_id": "p"},
                       "entries": [1]}):
            print("FAIL: the BPMN backing predicate accepted a row with no procedure_id",
                  file=sys.stderr)
            return 1
        if row_backed({"key": "solution_concept", "meta": model_meta, "document_id": "d",
                       "entries": [1], "linked": False}):
            print("FAIL: the model backing predicate accepted a row with no "
                  "derivation/realization link", file=sys.stderr)
            return 1
        by_id = {item["id"]: item for item in classes["typed"]}
        if not row_backed(by_id["typed"]) or row_backed(by_id["hidden"]):
            print("FAIL: coverage did not apply the derivation/realization link term",
                  file=sys.stderr)
            return 1
        if not type_problems({"artifact_type_id": "other"},
                             {"artifact_type_key": "solution_concept"},
                             {"solution_concept": {"id": "t-diagram"}}):
            print("FAIL: the type guard accepted a row of a different type", file=sys.stderr)
            return 1
        # conveyor#1587 EP: a source direction flip is an endpoint update; an unchanged source
        # produces none, and a placed view's connection follows the relationship.
        live_relationship = {"id": "r", "kind": "realization", "meta": {"authoring_key": "r01"},
                             "source_id": "p", "target_id": "c", "version": 3}
        flipped = relationship_update(
            live_relationship,
            {"key": "r01", "kind": "realization", "source": "c", "target": "p"}, "c", "p")
        if flipped != {"id": "r", "source_id": "c", "target_id": "p"}:
            print(f"FAIL: EP.1 a flipped direction did not become an endpoint update: {flipped}",
                  file=sys.stderr)
            return 1
        if relationship_update(
                live_relationship,
                {"key": "r01", "kind": "realization", "source": "p", "target": "c"},
                "p", "c") is not None:
            print("FAIL: EP.1 an unchanged relationship produced an update", file=sys.stderr)
            return 1
        kind_only = relationship_update(
            live_relationship,
            {"key": "r01", "kind": "influence", "source": "p", "target": "c"}, "p", "c")
        if kind_only != {"id": "r", "kind": "influence"}:
            print(f"FAIL: EP.1 a kind-only change carried endpoints: {kind_only}", file=sys.stderr)
            return 1
        objects = {"p": {"object_id": "obj-p"}, "c": {"object_id": "obj-c"}}
        if connection_ends({"source": "c", "target": "p"}, objects) != ("obj-c", "obj-p"):
            print("FAIL: EP.2 the connection ends did not follow the source direction",
                  file=sys.stderr)
            return 1

        class StubLive:
            def __init__(self):
                self.writes = []

            def write(self, action, payload, **kwargs):
                self.writes.append((action, payload, kwargs.get("if_match")))
                return {"version": (kwargs.get("if_match") or 1) + 1}

        relationship = {"key": "r01", "source": "c", "target": "p"}
        view = {"key": "view", "name": "View", "connections": ["r01"]}
        stub_model = {"_path": Path("m.json"), "authoring_key": "m",
                      "relationships": [relationship]}
        record = {"objects": objects,
                  "connections": {"r01": {"connection_id": "c01", "version": 2}}}
        stub = StubLive()
        changed = sync_connection_ends(stub, stub_model, "m1", view, record,
                                       {"r01": relationship})
        if (not changed or len(stub.writes) != 1
                or stub.writes[0][0] != "view_connections.update"):
            print(f"FAIL: EP.2 an old journal was not upgraded once: {stub.writes}",
                  file=sys.stderr)
            return 1
        if (record["connections"]["r01"]["source_object_id"] != "obj-c"
                or record["connections"]["r01"]["target_object_id"] != "obj-p"):
            print("FAIL: EP.2 the journal did not record the re-pointed ends", file=sys.stderr)
            return 1
        second = StubLive()
        if sync_connection_ends(second, stub_model, "m1", view, record, {"r01": relationship}):
            print("FAIL: EP.2 a second sync re-pointed an unchanged connection", file=sys.stderr)
            return 1
        if second.writes:
            print(f"FAIL: EP.2 a second sync wrote: {second.writes}", file=sys.stderr)
            return 1
        print("  self-test: EP.1/EP.2 a flipped relationship and its connection re-point once")
        # A UML/BPMN binding type that the manifest does not declare is refused, and so is a
        # declared key with no binding. ArchiMate bindings need no declaration.
        class Stub:
            pass

        stub = Stub()
        stub.manifest = {"project_id": "p1", "notation": {
            "uml": {"required": False, "keys": [], "sources": ["x"], "reason": "no actor"},
            "bpmn": {"required": False, "keys": [], "sources": ["x"], "reason": "no process"}}}
        stub.bindings = [{"artifact_type_key": "business_use_case", "_path": Path("u.json")}]
        stub.processes = []
        problems = check_notation(stub)
        if not any("not declared in notation" in p for p in problems):
            print(f"FAIL: check_notation accepted an undeclared UML binding type: {problems}",
                  file=sys.stderr)
            return 1
        stub.manifest["notation"]["uml"] = {"required": True, "keys": ["business_use_case"],
                                            "sources": ["x"]}
        stub.bindings = []
        problems = check_notation(stub)
        if not any("declares 'business_use_case' but no binding exists" in p for p in problems):
            print(f"FAIL: check_notation accepted a declared key with no binding: {problems}",
                  file=sys.stderr)
            return 1
        # B1.1: a required determination without its reason is refused, naming the blank reason.
        # B1.2: a not-required determination with its cited reason passes. The binding keeps the
        # B1.1 fixture on the reason rule alone (its key is declared and bound).
        stub.bindings = [{"artifact_type_key": "business_use_case", "_path": Path("u.json")}]
        stub.manifest["notation"]["uml"] = {"required": True, "keys": ["business_use_case"],
                                            "sources": ["x"], "reason": "  "}
        problems = check_notation(stub)
        if not any("is required but gives no reason" in p for p in problems):
            print(f"FAIL: check_notation accepted a required notation block with a blank reason: "
                  f"{problems}", file=sys.stderr)
            return 1
        stub.bindings = []
        stub.manifest["notation"]["uml"] = {"required": False, "keys": [], "sources": ["x"],
                                            "reason": "no actor"}
        problems = check_notation(stub)
        if problems:
            print(f"FAIL: check_notation refused a not-required determination with its reason: "
                  f"{problems}", file=sys.stderr)
            return 1
        # The register check accepts its own generated document and refuses a tampered one.
        matrix = coverage_matrix(
            {"standard": standard, "generated_at": "now",
             "artifacts": [coverage_row("typed", "t-diagram", meta=model_meta)]},
            {"projects": [{"id": "p1", "key": "P1", "name": "P1", "status": "active"}]},
            repo_root=root)
        register = root / "register.md"
        register.write_text(compose_register(None, register_block(matrix)), encoding="utf-8")
        if register_problems(register.read_text(encoding="utf-8"), matrix):
            print("FAIL: the register check refused its own generated document", file=sys.stderr)
            return 1
        tampered = register.read_text(encoding="utf-8").replace("1 backed", "0 backed")
        if not register_problems(tampered, matrix):
            print("FAIL: the register check accepted a tampered register", file=sys.stderr)
            return 1
        # #1446: a pack republish changes only the generated-at stamp. The check tolerates a
        # stamp-only difference (and reports both stamps), but a content change still fails.
        current = register.read_text(encoding="utf-8")
        republished = current.replace(
            f"Generated from the record pack at {matrix['generated_at']} by",
            "Generated from the record pack at 2026-12-05T00:00:00Z by")
        if (republished == current or register_problems(republished, matrix)
                or register_stamp_drift(republished, matrix) is None):
            print("FAIL: self-test case 'stamp-only refresh passes': a stamp-only refresh was "
                  "refused or not reported", file=sys.stderr)
            return 1
        print("self-test: case 'stamp-only refresh passes' ok")
        content_change = current.replace("| 1 | P1 — P1 |", "| 1 | P1 — PX |")
        if (content_change == current or not register_problems(content_change, matrix)
                or register_stamp_drift(content_change, matrix) is not None):
            print("FAIL: self-test case 'content change still fails': a content change was "
                  "accepted or reported as stamp-only", file=sys.stderr)
            return 1
        print("self-test: case 'content change still fails' ok")
        # #1446: only the generated header line is a stamp. Two packs whose content rows differ
        # in a quoted stamp value are a content change; normalising every occurrence would
        # collapse both values and accept them.
        phrase = "Generated from the record pack at {} by"

        def stamped_matrix(stamp: str) -> dict:
            return coverage_matrix(
                {"standard": standard, "generated_at": "now",
                 "artifacts": [coverage_row("typed", "t-diagram", meta=model_meta)]},
                {"projects": [{"id": "p1", "key": "P1", "name": phrase.format(stamp),
                               "status": "active"}]},
                repo_root=root)

        stale = compose_register(None, register_block(stamped_matrix("OLD")))
        fresh = stamped_matrix("NEW")
        if (not register_problems(stale, fresh)
                or register_stamp_drift(stale, fresh) is not None):
            print("FAIL: self-test case 'mid-line stamp is content': a content row quoting the "
                  "phrase was accepted or reported as stamp-only", file=sys.stderr)
            return 1
        print("self-test: case 'mid-line stamp is content' ok")
        if not compose_register("prose\n", register_block(matrix)).startswith(
                "prose\n\n" + REGISTER_MARKER):
            print("FAIL: compose_register truncated a marker-less document", file=sys.stderr)
            return 1
    # The skip-path heal: an apply skips a current artefact, so `ensure_document` (and the
    # publish it now performs) never runs for a render created before the engine could publish
    # bytes. `heal_documents` publishes the stored document with no model write, a published
    # document costs one read, and a rejected artefact's document is never published.
    class FakeLive:
        def __init__(self, published: bool) -> None:
            self.published = published
            self.writes: list[str] = []

        def read(self, action: str, payload: dict):
            assert action == "documents.get", action
            return {"id": payload["id"], "version": 3,
                    "published_at": "2026-12-03T00:00:00Z" if self.published else None}

        def write(self, action: str, payload: dict, **_kwargs):
            self.writes.append(action)
            return {"id": payload.get("id"), "version": 4}

    class HealProject:
        bindings = [{"artifact_type_key": "solution_concept",
                     "authoring_key": "p1-solution_concept"}]

    heal_row = {"id": "art1", "status": "approved", "superseded_by_id": None,
                "artifact_version": 1, "document_id": "doc1",
                "meta": {"authoring_key": "p1-solution_concept"}}
    with contextlib.redirect_stdout(io.StringIO()):
        unpublished = FakeLive(published=False)
        healed = heal_documents(unpublished, HealProject(), [heal_row])
        published_state = FakeLive(published=True)
        already = heal_documents(published_state, HealProject(), [heal_row])
        rejected = FakeLive(published=False)
        skipped = heal_documents(rejected, HealProject(), [{**heal_row, "status": "rejected"}])
    if healed != 1 or unpublished.writes != ["documents.request_publish", "documents.publish"]:
        print(f"FAIL: the document heal did not publish an unpublished render: "
              f"{unpublished.writes}", file=sys.stderr)
        return 1
    if already != 0 or published_state.writes:
        print(f"FAIL: the document heal wrote for an already-published render: "
              f"{published_state.writes}", file=sys.stderr)
        return 1
    if skipped != 0 or rejected.writes:
        print(f"FAIL: the document heal published a rejected artefact's document: "
              f"{rejected.writes}", file=sys.stderr)
        return 1
    # The document-backed family: a published catalog passes; a missing document, an unknown
    # type, an unrecorded out-of-profile type and an unpublished document each refuse, and a
    # recorded exception admits the out-of-profile type.
    requirements = {"a": {"psa": ["requirements_catalog"]}}
    type_by_id = {"t-catalog": {"id": "t-catalog", "key": "requirements_catalog",
                                "artifact_kind": "catalog"}}
    catalog_row = {"id": "c1", "status": "approved", "artifact_kind": "catalog",
                   "artifact_type_id": "t-catalog", "document_id": "d1",
                   "meta": {"artifact_key": "requirements_catalog"}}
    out_row = {**catalog_row, "artifact_type_id": "t-out", "meta": {}}
    out_types = {**type_by_id, "t-out": {"id": "t-out", "key": "gap_analysis",
                                         "artifact_kind": "matrix"}}
    published = {"d1": {"id": "d1", "status": "active",
                        "published_at": "2026-12-03T00:00:00Z"}}
    clean_rows, clean_bad = non_diagram_anomalies([catalog_row], published, requirements,
                                                  type_by_id, {})
    if len(clean_rows) != 1 or clean_bad:
        print(f"FAIL: the non-diagram check refused a clean published catalog: {clean_bad}",
              file=sys.stderr)
        return 1
    _, missing = non_diagram_anomalies([catalog_row], {}, requirements, type_by_id, {})
    _, unknown = non_diagram_anomalies(
        [{**catalog_row, "artifact_type_id": "t-unknown", "meta": {}}], published,
        requirements, type_by_id, {})
    _, outside = non_diagram_anomalies([out_row], published, requirements, out_types, {})
    _, excused = non_diagram_anomalies([out_row], published, requirements, out_types,
                                       {"gap_analysis": "recorded"})
    _, unpublished = non_diagram_anomalies(
        [catalog_row], {"d1": {"id": "d1", "status": "draft", "published_at": None}},
        requirements, type_by_id, {})
    if not (missing and unknown and outside and unpublished):
        print(f"FAIL: the non-diagram check missed an anomaly shape: missing={missing} "
              f"unknown={unknown} outside={outside} unpublished={unpublished}",
              file=sys.stderr)
        return 1
    if excused:
        print(f"FAIL: a recorded exception did not admit its type: {excused}", file=sys.stderr)
        return 1
    # conveyor#1384: an apply killed mid-view leaves a partial view. The write journal is the
    # evidence (views.json may predate the killed model); the next apply completes the view and
    # a second apply writes nothing. A placement from a different source still refuses.
    class FakeViews:
        def __init__(self, journal_path: Path, live_view: dict) -> None:
            self.journal_path = journal_path
            self.live_view = live_view
            self.loaded: dict = {}
            self.saved: dict | None = None
            self.calls: list[tuple[str, dict, dict]] = []

        def load_views(self) -> dict:
            return self.loaded

        def save_views(self, views: dict) -> None:
            self.saved = json.loads(json.dumps(views))

        def read(self, action: str, payload: dict):
            assert action == "model_views.list", action
            return {"items": [self.live_view] if self.live_view else []}

        def write(self, action: str, payload: dict, **kwargs):
            self.calls.append((action, payload, kwargs))
            if action == "model_views.delete":
                return {"id": payload["id"], "version": 1}
            return {"id": f"new-{len(self.calls)}", "version": 1}

    class FakeProject:
        def __init__(self, models: list) -> None:
            self.models = models

    partial_view = {"key": "v1", "kind": "archimate", "name": "capability map",
                    "objects": [{"element": e} for e in ("a", "b", "c")],
                    "connections": ["r1"]}
    partial_model = {
        "authoring_key": "m1",
        "_path": ROOT / "models" / "m1.archimate.json",
        "views": [partial_view],
        "relationships": [{"key": "r1", "source": "a", "target": "b"}],
    }
    element_ids = {"a": "el-a", "b": "el-b", "c": "el-c"}
    relationship_ids = {"r1": "rel-r1"}
    live_view = {"id": "view-1", "version": 1, "name": "capability map",
                 "meta": {"authoring_key": "v1"}}

    def no_approval_refusal(case: str, fake: "FakeViews") -> int:
        """The unapproved rebuild refuses, names the gate, and writes nothing."""
        try:
            sync_views(fake, partial_model, "model-1", element_ids, relationship_ids,
                       fake.loaded)
        except Refusal as refusal:
            for phrase in ("approvals.request", "model_views.delete", "--approval-id",
                           '"id": "view-1"'):
                if phrase not in str(refusal):
                    print(f"FAIL: the {case} refusal omits {phrase!r}: {refusal}",
                          file=sys.stderr)
                    return 1
        else:
            print(f"FAIL: the {case} case was rebuilt without an approval", file=sys.stderr)
            return 1
        if fake.calls:
            print(f"FAIL: the {case} refusal wrote: {fake.calls}", file=sys.stderr)
            return 1
        return 0

    with tempfile.TemporaryDirectory() as temporary:
        journal_path = Path(temporary) / "journal.jsonl"
        rows = [
            {"action": "model_views.create", "key": "m1-v1",
             "write": {"id": "view-1", "version": 1}},
            {"action": "view_objects.create", "key": "m1-v1-a",
             "write": {"id": "obj-a", "version": 1}},
            {"action": "view_objects.create", "key": "m1-v1-b",
             "write": {"id": "obj-b", "version": 1}},
        ]
        journal_path.write_text("\n".join(json.dumps(row) for row in rows) + "\n",
                                encoding="utf-8")
        fake = FakeViews(journal_path, live_view)
        # views.json already holds another model's entry: the resume must MERGE, not early-return.
        fake.loaded = {"m0": {"v0": {"view_id": "view-0", "placement_sha": "0" * 64,
                                     "objects": {}, "connections": {}}}}
        views = resume_views(fake, FakeProject([partial_model]))
        entry = (views.get("m1") or {}).get("v1") or {}
        if not entry.get("partial") or set(entry.get("objects") or {}) != {"a", "b"}:
            print(f"FAIL: resume_views did not recover the partial view: {views}", file=sys.stderr)
            return 1
        ids = sync_views(fake, partial_model, "model-1", element_ids, relationship_ids, views)
        if ids.get("v1") != "view-1":
            print(f"FAIL: the resumed view lost its live id: {ids}", file=sys.stderr)
            return 1
        if [call[0] for call in fake.calls] != ["view_objects.create",
                                                "view_connections.create"]:
            print(f"FAIL: the resume did not place exactly the missing object and connection: "
                  f"{[call[0] for call in fake.calls]}", file=sys.stderr)
            return 1
        completed = (fake.saved or {}).get("m1", {}).get("v1") or {}
        if completed.get("placement_sha") != placement_sha(partial_view) or completed.get("partial"):
            print(f"FAIL: the resume did not journal the completed placement: {completed}",
                  file=sys.stderr)
            return 1
        before = [call[0] for call in fake.calls]
        sync_views(fake, partial_model, "model-1", element_ids, relationship_ids, fake.saved)
        if [call[0] for call in fake.calls] != before:
            print(f"FAIL: a second apply wrote on a completed view: "
                  f"{[call[0] for call in fake.calls]}", file=sys.stderr)
            return 1
        if "model_views.delete" in [call[0] for call in fake.calls]:
            print("FAIL: the matching partial resume deleted the view", file=sys.stderr)
            return 1
        # A placement from a different source still refuses — the record must be this source's,
        # and a rebuild without an approval writes nothing and names the gate.
        foreign = FakeViews(journal_path, live_view)
        foreign.loaded = {"m1": {"v1": {"view_id": "view-1", "partial": True,
                                        "objects": {"z": {"object_id": "obj-z", "version": 1}},
                                        "connections": {}}}}
        if no_approval_refusal("foreign-partial", foreign):
            return 1
        other = FakeViews(journal_path, live_view)
        other.loaded = {"m1": {"v1": {"view_id": "view-1", "placement_sha": "1" * 64,
                                      "objects": {}, "connections": {}}}}
        if no_approval_refusal("different-placement", other):
            return 1
        # Under an approval the destructive delete runs first, If-Match and the approval id
        # travel to the action, and the create path then places the view afresh.
        approved = FakeViews(journal_path, live_view)
        approved.loaded = {"m1": {"v1": {"view_id": "view-1", "placement_sha": "1" * 64,
                                         "objects": {}, "connections": {}}}}
        ids = sync_views(approved, partial_model, "model-1", element_ids, relationship_ids,
                         approved.loaded, approval_id="approval-1")
        action, payload, kwargs = approved.calls[0]
        if (action != "model_views.delete" or payload != {"id": "view-1"}
                or kwargs.get("approval_id") != "approval-1"
                or kwargs.get("if_match") != 1):
            print(f"FAIL: the approved rebuild did not delete view-1 under the approval: "
                  f"{approved.calls[:1]}", file=sys.stderr)
            return 1
        placed = ((approved.saved or {}).get("m1") or {}).get("v1") or {}
        if ids.get("v1") != "new-2" or placed.get("view_id") != "new-2":
            print(f"FAIL: the approved rebuild did not re-place the view: ids={ids} "
                  f"placed={placed}", file=sys.stderr)
            return 1
        # A source view with no live row needs no approval: it is created and placed.
        fresh = FakeViews(journal_path, None)
        fresh.loaded = {}
        ids = sync_views(fresh, partial_model, "model-1", element_ids, relationship_ids,
                         fresh.loaded)
        placed = ((fresh.saved or {}).get("m1") or {}).get("v1") or {}
        actions = [call[0] for call in fresh.calls]
        if (ids.get("v1") != "new-1" or placed.get("view_id") != "new-1"
                or actions[:1] != ["model_views.create"]
                or "model_views.delete" in actions):
            print(f"FAIL: a source view with no live row was not created without an approval: "
                  f"{actions} ids={ids}", file=sys.stderr)
            return 1
    approved_row = journal_row(
        "model_views.delete", "m1-v1", {"id": "view-1"}, {"id": "view-1"},
        ROOT / "docs" / "evidence" / "2026-12-11-destructive-view-gate.md",
        approval_id="approval-1")
    plain_row = journal_row(
        "model_views.delete", "m1-v1", {"id": "view-1"}, {"id": "view-1"},
        ROOT / "docs" / "evidence" / "2026-12-11-destructive-view-gate.md")
    if approved_row.get("approval_id") != "approval-1" or "approval_id" in plain_row:
        print(f"FAIL: journal_row did not carry the approval: {approved_row} {plain_row}",
              file=sys.stderr)
        return 1
    # The seam: Live.write carries the approval into the journal row it appends (the stub
    # replaces the recorder, so nothing leaves the process).
    module = sys.modules[__name__]
    original_evidence, original_record = module.EVIDENCE_ROOT, module.record
    try:
        with tempfile.TemporaryDirectory(dir=ROOT) as evidence_dir:
            module.EVIDENCE_ROOT = Path(evidence_dir)

            def stub_record(action, payload, **kwargs):
                return {"write": {"id": "written-1"}}

            module.record = stub_record
            seam = Live("seam")
            seam.write("model_views.delete", {"id": "view-1"}, key="seam-v1",
                       header="# delete view-1\n", approval_id="approval-1")
            rows = [json.loads(line) for line in
                    seam.journal_path.read_text(encoding="utf-8").splitlines()]
            if (not rows or rows[-1].get("approval_id") != "approval-1"
                    or rows[-1].get("action") != "model_views.delete"):
                print(f"FAIL: Live.write did not carry the approval into the journal: {rows}",
                      file=sys.stderr)
                return 1
    finally:
        module.EVIDENCE_ROOT, module.record = original_evidence, original_record
    print("  self-test: VIEWGATE.1/VIEWGATE.2 a placed-view rebuild refuses without an "
          "approval and deletes with one")

    # conveyor#1724 — #1639 derives a procedure and no process for a human BPMN, and omits
    # `process_id` from the ingest output. The harness must apply that draft: no
    # `procedures.validate` (the action takes a process_id only), steps from the procedure's
    # acceptance criteria, no process_id in either meta, and `verify` must accept the row.
    class ProcesslessLive:
        def __init__(self, procedure: dict, *, status: str, documents: dict | None = None,
                     rows: list | None = None, own_entries: list | None = None,
                     listed: list | None = None, asset_sha: str | None = None):
            self.journal_path = Path(tempfile.mkdtemp()) / "absent.jsonl"
            self.procedure = {**procedure, "status": status}
            self.documents = documents or {}
            self.rows = rows or []
            self.own_entries = own_entries
            self.listed = listed or []
            self.asset_sha = asset_sha
            self.reads: list = []
            self.writes: list = []

        def read(self, action, payload):
            self.reads.append((action, payload))
            if action == "procedures.list":
                return {"items": self.listed}
            if action == "processes.list":
                return {"items": []}
            if action == "procedures.get":
                return self.procedure
            if action == "governed_assets.get":
                meta = ({"sha256": self.asset_sha, "converter_version": "bpmn@2"}
                        if self.asset_sha else {})
                return {"id": "asset-1", "status": "pending", "meta": meta}
            if action == "architecture.artifacts_list":
                return {"items": self.rows}
            if action == "architecture.artifacts_entries":
                if self.own_entries is not None and payload.get("id") == "art-0":
                    return {"items": self.own_entries}
                return self.documents.get("entries", {"items": []})
            if action == "architecture.artifacts_links":
                return self.documents.get("links", {"items": []})
            if action == "documents.get":
                return self.documents.get("row", {})
            raise AssertionError(f"unexpected read {action}")

        def write(self, action, payload, **kwargs):
            self.writes.append((action, payload))
            if action == "procedures.ingest_process":
                # #1639: the field is omitted, not null — the shape #1724 must not index.
                return {"procedure_id": "proc-2", "source_asset_id": "asset-1",
                        "converter_version": "bpmn-v2", "steps": 2}
            if action == "procedures.review_source":
                return {"status": "approved"}
            if action == "procedures.publish":
                return {"status": "published"}
            if action == "documents.compose":
                return {"id": "doc-1", "version": 1}
            if action == "documents.request_publish":
                return {"id": "doc-1", "version": 2}
            if action == "documents.publish":
                return {"id": "doc-1", "version": 3}
            if action == "architecture.artifacts_create":
                return {"id": "art-1", "version": 1}
            if action == "architecture.artifacts_approve":
                return {"id": payload["id"], "status": "approved", "version": 2}
            if action == "architecture.artifacts_retire":
                return {"id": payload["id"], "status": "superseded"}
            raise AssertionError(f"unexpected write {action}")

    processless_procedure = {
        "id": "proc-2", "key": "human_sop", "title": "Human SOP",
        "acceptance_criteria": [
            {"criterion": "step 1 `Inspect` executes and its declared effect holds"},
            {"criterion": "step 2 `Release` executes and its declared effect holds"},
        ],
    }
    with tempfile.TemporaryDirectory() as processless_dir:
        processless_xml = Path(processless_dir) / "human_sop.bpmn"
        processless_xml.write_text(
            '<?xml version="1.0"?><definitions '
            'xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">'
            '<startEvent id="s"/><task id="t"/></process></definitions>')
        processless_binding = {
            "artifact_type_key": "process_flow", "authoring_key": "human-sop",
            "process_key": "human_sop", "source_key": "human-sop-v1", "title": "Human SOP",
            "xml": "processes/human_sop.bpmn", "project_key": "HUMAN",
            "_path": Path("processes/human_sop.json"), "_xml_path": processless_xml,
            "_sha256": "processless-source-sha",
        }
        processless_live = ProcesslessLive(processless_procedure, status="draft")
        apply_process(processless_live, processless_binding, "project-h",
                      {"process_flow": {"id": "t-bpmn", "phase_code": "c", "plateau": "hld",
                                        "artifact_kind": "diagram"}},
                      "approval-1")
        written = [action for action, _payload in processless_live.writes]
        if "procedures.validate" in written:
            print("FAIL: SOPNP.1 a process-less SOP called procedures.validate", file=sys.stderr)
            return 1
        if any(action == "processes.get" for action, _payload in processless_live.reads):
            print("FAIL: SOPNP.1 a process-less SOP read processes.get", file=sys.stderr)
            return 1
        expected_writes = ["procedures.ingest_process", "procedures.review_source",
                           "procedures.publish", "documents.compose",
                           "documents.request_publish", "documents.publish",
                           "architecture.artifacts_create"]
        if written != expected_writes:
            print(f"FAIL: SOPNP.1 the process-less apply wrote {written}", file=sys.stderr)
            return 1
        compose = next(payload for action, payload in processless_live.writes
                       if action == "documents.compose")
        create = next(payload for action, payload in processless_live.writes
                      if action == "architecture.artifacts_create")
        for label, meta in (("document", compose["meta"]), ("artefact", create["meta"])):
            if "process_id" in meta or meta.get("procedure_id") != "proc-2":
                print(f"FAIL: SOPNP.1 the {label} meta is not procedure-backed: {meta}",
                      file=sys.stderr)
                return 1
        positions = [(entry["position"], entry["value"]["name"]) for entry in create["entries"]]
        if positions != [(1, "Inspect"), (2, "Release")]:
            print(f"FAIL: SOPNP.1 the entries are not the criteria's steps: {positions}",
                  file=sys.stderr)
            return 1
        steps = derive_steps(processless_procedure)
        body = render_step_table(processless_binding, steps)
        row = {"id": "art-1", "artifact_type_id": "t-bpmn", "status": "approved",
               "artifact_version": 1, "document_id": "doc-1", "meta": create["meta"],
               "entries": create["entries"]}
        verify_live = ProcesslessLive(
            processless_procedure, status="published",
            documents={"entries": {"items": create["entries"]}, "links": {"items": []},
                       "row": {"id": "doc-1", "published_at": "2026-12-06T00:00:00Z",
                               "content_hash": hashlib.sha256(body.encode()).hexdigest()}})
        problems = verify_binding(verify_live, processless_binding, StubProject(None), [row],
                                  {"process_flow": {"id": "t-bpmn"}})
        if problems:
            print(f"FAIL: SOPNP.1 the process-less row did not verify: {problems}",
                  file=sys.stderr)
            return 1
        print("  self-test: SOPNP.1 a process-less SOP applies and verifies without a process")

        # SOPNP.3: a second apply over a process-less SOP resumes the procedure the first
        # ingest made. Requiring a process row made the resume return None, so the re-run
        # ingested again and collided on the sop_source key — measured 2026-12-10 on the
        # BLOG-PROGRAMME publish-verify SOP.
        resumed_live = ProcesslessLive(
            {**processless_procedure,
             "description": "Converted from source asset-1 by bpmn@2."},
            status="draft",
            listed=[{"id": "proc-2", "key": "human_sop", "status": "draft",
                     "source_asset_id": "asset-1"}],
            asset_sha=hashlib.sha256(processless_xml.read_bytes()).hexdigest())
        apply_process(resumed_live, processless_binding, "project-h",
                      {"process_flow": {"id": "t-bpmn", "phase_code": "c", "plateau": "hld",
                                        "artifact_kind": "diagram"}},
                      "approval-1")
        resumed_writes = [action for action, _payload in resumed_live.writes]
        if "procedures.ingest_process" in resumed_writes:
            print("FAIL: SOPNP.3 a re-apply ingested a process-less SOP a second time",
                  file=sys.stderr)
            return 1
        resumed_create = next(payload for action, payload in resumed_live.writes
                              if action == "architecture.artifacts_create")
        if resumed_create["meta"].get("converter_version") != "bpmn@2":
            print(f"FAIL: SOPNP.3 the resumed converter version is "
                  f"{resumed_create['meta'].get('converter_version')!r}", file=sys.stderr)
            return 1
        print("  self-test: SOPNP.3 a re-apply resumes the process-less SOP without a second ingest")

        # A predecessor whose entry keys this source no longer draws (the old process marked
        # positions 4/8/12 as `gate`; the process-less set is all `computed`). The store's
        # upsert cannot remove those rows, so the harness authors a fresh row, approves it, and
        # retires the predecessor against it — never a supersede/update that would keep them.
        old_row = {"id": "art-0", "artifact_type_id": "t-bpmn", "status": "approved",
                   "artifact_version": 2, "version": 2, "title": "Human SOP",
                   "meta": {"authoring_key": "human-sop", "procedure_id": "proc-2"}}
        stale_live = ProcesslessLive(
            processless_procedure, status="draft", rows=[old_row],
            own_entries=[{"axis_a": "step:2", "axis_b": "gate", "position": 2,
                          "value": {"name": "Release", "action_text": "Release"}}])
        apply_process(stale_live, processless_binding, "project-h",
                      {"process_flow": {"id": "t-bpmn", "phase_code": "c", "plateau": "hld",
                                        "artifact_kind": "diagram"}},
                      "approval-1")
        stale_writes = [action for action, _payload in stale_live.writes]
        expected_stale = ["procedures.ingest_process", "procedures.review_source",
                          "procedures.publish", "documents.compose",
                          "documents.request_publish", "documents.publish",
                          "architecture.artifacts_create", "architecture.artifacts_approve",
                          "architecture.artifacts_retire"]
        if stale_writes != expected_stale:
            print(f"FAIL: SOPNP.2 a stale predecessor took {stale_writes}", file=sys.stderr)
            return 1
        retire = next(payload for action, payload in stale_live.writes
                      if action == "architecture.artifacts_retire")
        if retire.get("id") != "art-0" or retire.get("replaced_by_id") != "art-1":
            print(f"FAIL: SOPNP.2 the retire does not name the fresh row: {retire}",
                  file=sys.stderr)
            return 1
        fresh = next(payload for action, payload in stale_live.writes
                     if action == "architecture.artifacts_create")
        if len(fresh["entries"]) != 2:
            print(f"FAIL: SOPNP.2 the fresh row carried {len(fresh['entries'])} entries",
                  file=sys.stderr)
            return 1
        # The currency test the apply's skip reads: an exact-entried head is current, and a head
        # that kept a key the source no longer draws is not — otherwise the repair never runs.
        exact_entries = [{"axis_a": "step:1", "axis_b": "computed"},
                         {"axis_a": "step:2", "axis_b": "computed"}]
        current_live = ProcesslessLive(processless_procedure, status="published",
                                       rows=[old_row], own_entries=exact_entries)
        if not process_artefact_current(current_live, old_row, processless_binding):
            print("FAIL: SOPNP.2 an exact-entried head was not current", file=sys.stderr)
            return 1
        stale_current = ProcesslessLive(
            processless_procedure, status="published", rows=[old_row],
            own_entries=[{"axis_a": "step:1", "axis_b": "computed"},
                         {"axis_a": "step:2", "axis_b": "gate"}])
        if process_artefact_current(stale_current, old_row, processless_binding):
            print("FAIL: SOPNP.2 a stale-entried head was current", file=sys.stderr)
            return 1
        print("  self-test: SOPNP.2 a stale predecessor is replaced by a fresh "
              "procedure-backed row")

    # conveyor#1737 — two live SPEC-V2 process artefacts carried stale entries (30 entries for
    # 24 steps; a close binding pointing at a retired procedure). A process-backed head is
    # current only when it would verify against the live process and document; and a cumulative
    # journal row whose procedure is retired must not shadow the live published pair.
    class StaleProcessLive:
        """Stands in for the live client: the verify reads and the resume reads, nothing else."""

        def __init__(self, *, procedures: dict, processes: dict, entries: dict,
                     documents: dict, journal_path: Path, live_procedures=(),
                     live_processes=(), assets: dict | None = None):
            self.procedures = procedures
            self.processes = processes
            self.entries = entries
            self.documents = documents
            self.journal_path = journal_path
            self.live_procedures = list(live_procedures)
            self.live_processes = list(live_processes)
            self.assets = assets or {}
            self.reads: list = []

        def read(self, action: str, payload: dict):
            self.reads.append((action, payload))
            if action == "procedures.get":
                if payload["procedure_id"] not in self.procedures:
                    raise Refusal(f"no procedure {payload['procedure_id']} in this tenant")
                return self.procedures[payload["procedure_id"]]
            if action == "processes.get":
                return self.processes[payload["process_id"]]
            if action == "architecture.artifacts_entries":
                return {"items": self.entries.get(payload["id"], [])}
            if action == "documents.get":
                return self.documents.get(payload.get("id"), {})
            if action == "procedures.list":
                return {"items": [p for p in self.live_procedures
                                  if p.get("status") == payload.get("status")]}
            if action == "processes.list":
                return {"items": [p for p in self.live_processes
                                  if p.get("status") == payload.get("status")]}
            if action == "governed_assets.get":
                return self.assets[payload["id"]]
            raise AssertionError(f"unexpected read {action}")

        def write(self, action: str, payload: dict, **_kwargs):
            raise AssertionError(f"unexpected write {action}")

    with tempfile.TemporaryDirectory() as stale_dir:
        stale_root = Path(stale_dir)
        stale_xml = stale_root / "delivery_unit_lifecycle.bpmn"
        stale_xml.write_text(
            '<?xml version="1.0"?><definitions '
            'xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">'
            '<startEvent id="s"/><task id="t"/></process></definitions>')
        stale_binding = {
            "artifact_type_key": "process_flow", "authoring_key": "delivery_unit_lifecycle",
            "process_key": "delivery_unit_lifecycle",
            "source_key": "delivery_unit_lifecycle-v1", "title": "Delivery unit lifecycle",
            "xml": "processes/delivery_unit_lifecycle.bpmn", "project_key": "GEMBA",
            "_path": Path("processes/delivery_unit_lifecycle.json"), "_xml_path": stale_xml,
            "_sha256": "stale-process-source-sha",
        }
        stale_steps = [{"position": 1, "action_text": "Inspect", "kind": "computed"},
                       {"position": 2, "action_text": "Release", "kind": "computed"}]
        stale_hash = hashlib.sha256(
            render_step_table(stale_binding, stale_steps).encode()).hexdigest()
        exact_entries = [
            {"axis_a": "step:1", "axis_b": "computed", "position": 1,
             "value": {"name": "Inspect", "action_text": "Inspect"}},
            {"axis_a": "step:2", "axis_b": "computed", "position": 2,
             "value": {"name": "Release", "action_text": "Release"}},
        ]
        drifted_entries = exact_entries + [
            {"axis_a": "step:3", "axis_b": "gate", "position": 3,
             "value": {"name": "Retired gate", "action_text": "Retired gate"}}]
        live_procedure = {"id": "proc-live", "key": "delivery_unit_lifecycle",
                          "status": "published", "source_asset_id": "asset-live"}
        stale_process = {"id": "process-live", "key": "delivery_unit_lifecycle",
                         "status": "published", "source_asset_id": "asset-live",
                         "converter_version": "bpmn-v2", "steps": stale_steps}
        stale_live = StaleProcessLive(
            procedures={"proc-live": live_procedure,
                        "proc-retired": {"id": "proc-retired", "status": "retired"}},
            processes={"process-live": stale_process},
            entries={"art-drifted": drifted_entries, "art-exact": exact_entries,
                     "art-retired": exact_entries},
            documents={"doc-exact": {"id": "doc-exact", "content_hash": stale_hash,
                                     "published_at": "2026-12-07T00:00:00Z"}},
            journal_path=stale_root / "absent.jsonl")
        drifted_row = {"id": "art-drifted", "document_id": "doc-drifted",
                       "meta": {"process_id": "process-live", "procedure_id": "proc-live",
                                "renderer": "none"}}
        exact_row = {"id": "art-exact", "document_id": "doc-exact",
                     "meta": {"process_id": "process-live", "procedure_id": "proc-live",
                              "renderer": "none"}}
        retired_row = {"id": "art-retired", "document_id": "doc-exact",
                       "meta": {"process_id": "process-live", "procedure_id": "proc-retired",
                                "renderer": "none"}}
        if process_artefact_current(stale_live, drifted_row, stale_binding):
            print("FAIL: STALEPROC.1 a drifted process head was current", file=sys.stderr)
            return 1
        if not process_artefact_current(stale_live, exact_row, stale_binding):
            print("FAIL: STALEPROC.1 an exact process head was not current", file=sys.stderr)
            return 1
        if process_artefact_current(stale_live, retired_row, stale_binding):
            print("FAIL: STALEPROC.1 a retired procedure was current", file=sys.stderr)
            return 1
        print("  self-test: STALEPROC.1 a drifted process head is not current and a matching head is")

        # The 2026-12-02 trap: the close binding's payload sha matches a journal row whose
        # procedure is now retired. The live published pair must win; with no live pair the
        # retired row must return None rather than be resumed.
        stale_payload = {"title": "Delivery unit lifecycle",
                         "process_key": "delivery_unit_lifecycle"}
        stale_journal = stale_root / "journal.jsonl"
        stale_journal.write_text(json.dumps({
            "action": "procedures.ingest_process", "key": "delivery_unit_lifecycle",
            "input_sha256": payload_sha(stale_payload),
            "write": {"procedure_id": "proc-old", "process_id": "process-old",
                      "source_asset_id": "asset-old"}}) + "\n", encoding="utf-8")
        xml_sha = hashlib.sha256(stale_xml.read_bytes()).hexdigest()
        resume_live = StaleProcessLive(
            procedures={"proc-old": {"id": "proc-old", "status": "retired"},
                        "proc-live": live_procedure},
            processes={"process-live": stale_process},
            entries={}, documents={}, journal_path=stale_journal,
            live_procedures=[live_procedure], live_processes=[stale_process],
            assets={"asset-live": {"id": "asset-live", "status": "approved",
                                   "meta": {"sha256": xml_sha}}})
        resumed = resume_ingest(resume_live, stale_binding, stale_payload)
        if not isinstance(resumed, dict) or resumed.get("procedure_id") != "proc-live":
            print(f"FAIL: STALEPROC.2 the live published pair did not win the resume: {resumed}",
                  file=sys.stderr)
            return 1
        if any(action == "procedures.get" and found.get("procedure_id") == "proc-old"
               for action, found in resume_live.reads):
            print("FAIL: STALEPROC.2 the retired journal row was consulted first", file=sys.stderr)
            return 1
        no_pair = StaleProcessLive(
            procedures={"proc-old": {"id": "proc-old", "status": "retired"}},
            processes={}, entries={}, documents={}, journal_path=stale_journal)
        if resume_ingest(no_pair, stale_binding, stale_payload) is not None:
            print("FAIL: STALEPROC.2 a retired journal row was resumed", file=sys.stderr)
            return 1
        draft_pair = StaleProcessLive(
            procedures={"proc-old": {"id": "proc-old", "status": "draft"}},
            processes={}, entries={}, documents={}, journal_path=stale_journal)
        draft_resumed = resume_ingest(draft_pair, stale_binding, stale_payload) or {}
        if draft_resumed.get("procedure_id") != "proc-old":
            print(f"FAIL: STALEPROC.2 a live journal row was not resumed: {draft_resumed}",
                  file=sys.stderr)
            return 1
        vanished = StaleProcessLive(
            procedures={}, processes={}, entries={}, documents={}, journal_path=stale_journal)
        if resume_ingest(vanished, stale_binding, stale_payload) is not None:
            print("FAIL: STALEPROC.2 a vanished journal procedure was resumed", file=sys.stderr)
            return 1
        print("  self-test: STALEPROC.2 a retired journal row does not shadow the live published pair")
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
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--inventory", action="store_true")
    mode.add_argument("--plan", action="store_true")
    mode.add_argument("--apply", action="store_true")
    mode.add_argument("--publish-documents", action="store_true",
                      help="publish each live-head artefact's stored document only")
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--self-test", action="store_true")
    parser.add_argument("--coverage", action="store_true",
                        help="the coverage mode; combine with --report, --check, --complete or --live")
    parser.add_argument("--check", action="store_true",
                        help="the offline check with --project; the register consistency check "
                             "with --coverage")
    parser.add_argument("--report", action="store_true", help="with --coverage: print the matrix")
    parser.add_argument("--complete", action="store_true",
                        help="with --coverage: assert the programme's finish line")
    parser.add_argument("--live", action="store_true",
                        help="with --coverage: read the live rows through the operator path")
    parser.add_argument("--non-diagram", action="store_true",
                        help="with --coverage: the approved document-backed catalog/matrix family")
    parser.add_argument("--format", choices=("md", "json", "html"), default="md")
    parser.add_argument("--project")
    parser.add_argument("--key")
    parser.add_argument("--process", help="with --apply: apply only this process_key")
    parser.add_argument("--project-id")
    parser.add_argument("--approval-id")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        if args.coverage:
            if any((args.inventory, args.plan, args.apply, args.publish_documents, args.verify,
                    args.self_test)):
                parser.error("--coverage is a mode of its own")
            if args.project or args.key or args.process or args.project_id or args.approval_id:
                parser.error("--coverage is project-agnostic; drop --project/--key/--process/"
                             "--project-id/--approval-id")
            if args.non_diagram:
                if args.complete or args.live:
                    parser.error("--non-diagram cannot combine with --complete or --live")
                return coverage_non_diagram(report=args.report, out_path=args.out)
            actions = [name for name, flag in (("--report", args.report), ("--check", args.check),
                                               ("--complete", args.complete),
                                               ("--live", args.live)) if flag]
            if len(actions) > 1:
                parser.error("choose one coverage action: --report, --check, --complete or --live")
            if args.check:
                return coverage_check(args.out or REGISTER_DOC)
            if args.complete:
                return coverage_complete()
            if args.live:
                return coverage_live()
            return coverage_report(args.format, args.out)
        if args.self_test:
            return self_test()
        if args.inventory:
            return inventory(args.out)
        if not any((args.check, args.plan, args.apply, args.publish_documents, args.verify)):
            parser.error("choose a mode: --inventory, --coverage, --check, --plan, --apply, "
                         "--publish-documents, --verify or --self-test")
        if not args.project:
            parser.error("--project is required for this mode")
        if args.publish_documents and (args.key or args.process or args.approval_id):
            parser.error("--key, --process and --approval-id are not valid with "
                         "--publish-documents")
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
        if args.process and not args.apply:
            parser.error("--process is only valid with --apply")
        if args.apply:
            return apply_project(args.project, approval_id=args.approval_id,
                                 project_id=args.project_id, only_process=args.process)
        if args.publish_documents:
            return publish_documents(args.project, args.project_id)
        if args.verify:
            return verify_project(args.project, args.key)
    except RecorderError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    except Refusal as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
