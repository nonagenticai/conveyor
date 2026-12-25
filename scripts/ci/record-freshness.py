#!/usr/bin/env python3
"""record-freshness — refuse a plan, reference or record that has drifted (#2096).

The register's measured status is the authority: a plan may not read `planned` when the
register reads `built`, S10's deliverable paths must resolve in the tree, and S19's gate must
name the current compile route (preflight), not the retired `rbuild`.

Honesty rule: when a register source is missing or unreadable the command exits non-zero and
names it. It never passes on a subject it could not read.

Usage:
  python3 scripts/ci/record-freshness.py --check-plans [--sweep]
  python3 scripts/ci/record-freshness.py --check-references
  python3 scripts/ci/record-freshness.py --check-hygiene
  python3 scripts/ci/record-freshness.py --reconcile-outputs [--require-output NAME ...]
  python3 scripts/ci/record-freshness.py --require-output 'T0 project brief'
  python3 scripts/ci/record-freshness.py --check-generated --check-seeds
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

# P1's carried plans: the issue names these eight. The `planned` sweep is scoped to them.
P1_PLANS = ("S03", "S05", "S06", "S09", "S10", "S19", "S20", "T18")

# A plan reading a built state must never be rewritten downwards by a stale register value.
BUILT_STATES = {"built", "superseded", "archived", "partial"}
UNBUILT_STATES = {"planned", "proposed", "draft", "approved"}

STALE_S11_CODES = (
    "procedure.template_unresolved",
    "procedure.action_forbidden",
    "procedure_audit_findings",
)
PROCESS_RENAME_MARKER = "RENAME TO process"

UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")


class Drift(Exception):
    """A subject that has drifted; the message names the file and the drift."""


def _die(message: str) -> "NoReturn":  # type: ignore[valid-type]
    print(f"record-freshness: {message}", file=sys.stderr)
    sys.exit(1)


def _read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        raise Drift(f"{path}: unreadable ({exc})") from exc


def _read_json(path: Path) -> object:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise Drift(f"{path}: unreadable ({exc})") from exc


def _json_objects_loose(path: Path) -> list[object]:
    """All top-level JSON values in a transcript-style file (`== write: … ==` headers between)."""
    text = _read_text(path)
    decoder = json.JSONDecoder()
    values: list[object] = []
    index = 0
    while True:
        index = text.find("{", index)
        if index == -1:
            return values
        try:
            value, end = decoder.raw_decode(text, index)
        except json.JSONDecodeError:
            index += 1
            continue
        values.append(value)
        index = end


def _rel(root: Path, path: Path) -> str:
    try:
        return str(path.relative_to(root))
    except ValueError:
        return str(path)


def _frontmatter(text: str) -> dict[str, str]:
    if not text.startswith("---"):
        return {}
    end = text.find("\n---", 3)
    if end == -1:
        return {}
    fields: dict[str, str] = {}
    for line in text[3:end].splitlines():
        match = re.match(r"^([A-Za-z_][\w-]*):\s*(.*)$", line)
        if match:
            fields[match.group(1)] = match.group(2).strip()
    return fields


def _status_token(value: str) -> str:
    match = re.match(r"[\w-]+", value.strip())
    return match.group(0) if match else ""


def load_register(root: Path) -> tuple[dict[str, str], str]:
    """Return key -> measured status, and the sources read.

    The materialised measured coverage (`docs/design/data/coverage.json`, a build output) is
    the register's measured status when present; `seed/programme.json`'s
    `meta.measured_status` is the committed seed. Neither is invented.
    """
    coverage = root / "docs/design/data/coverage.json"
    seed = root / "seed/programme.json"
    register: dict[str, str] = {}
    sources: list[Path] = []

    if coverage.is_file():
        data = _read_json(coverage)
        rows = data.get("projects") if isinstance(data, dict) else None
        for row in rows or []:
            if isinstance(row, dict) and row.get("key") and row.get("status"):
                register[str(row["key"])] = str(row["status"])
        sources.append(coverage)

    if seed.is_file():
        data = _read_json(seed)
        rows = data.get("projects") if isinstance(data, dict) else None
        for row in rows or []:
            if not isinstance(row, dict):
                continue
            key = row.get("key")
            meta = row.get("meta") or {}
            value = meta.get("measured_status") if isinstance(meta, dict) else None
            if key and value and str(key) not in register:
                register[str(key)] = str(value)
        sources.append(seed)

    if not register:
        raise Drift(
            "register unreadable: neither %s nor %s carries a project measured status"
            % (_rel(root, coverage), _rel(root, seed))
        )
    return register, ", ".join(_rel(root, path) for path in sources)


def _plan_paths(root: Path) -> list[Path]:
    paths: list[Path] = []
    slices = root / "docs/plans/slices"
    if slices.is_dir():
        paths.extend(sorted(slices.glob("*.md")))
    t18 = root / "docs/plans/T18-real-v2-ui.md"
    if t18.is_file():
        paths.append(t18)
    return paths


def _set_status(text: str, value: str) -> str:
    """Replace the frontmatter `status:` line, leaving the body untouched."""
    end = text.find("\n---", 3)
    if end == -1:
        raise Drift("no frontmatter block to sweep")
    head, body = text[:end], text[end:]
    new_head, count = re.subn(r"(?m)^status:[^\n]*$", f"status: {value}", head, count=1)
    if not count:
        raise Drift("frontmatter carries no status line")
    return new_head + body


def _expand_braces(value: str) -> list[str]:
    match = re.search(r"\{([^{}]*)\}", value)
    if not match:
        return [value]
    expanded: list[str] = []
    for part in match.group(1).split(","):
        expanded.extend(
            _expand_braces(value[: match.start()] + part.strip() + value[match.end() :])
        )
    return expanded


def _s10_paths(root: Path, path: Path, text: str) -> list[str]:
    missing: list[str] = []
    for span in re.findall(r"`([^`]+)`", text):
        for piece in re.split(r"\s*[·]\s*|\s+", span):
            piece = piece.strip().strip(",.;:")
            if not piece.startswith("crates/"):
                continue
            if not re.match(r"^crates/[\w./{},-]+$", piece):
                continue
            for candidate in _expand_braces(piece):
                if not (root / candidate).exists():
                    missing.append(candidate)
    return sorted(set(missing))


def _s19_gate_drift(root: Path, path: Path, text: str) -> list[str]:
    drift: list[str] = []
    rel = _rel(root, path)
    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if stripped.startswith("rbuild --gate"):
            drift.append(f"{rel}:{number}: retired gate command `{stripped}`")
        if "rbuild, not `cargo`" in line:
            drift.append(f"{rel}:{number}: retired route assertion `rbuild, not cargo`")
    if "preflight.yml" not in text:
        drift.append(f"{rel}: the gate does not name the current route `preflight.yml`")
    return drift


def check_plans(root: Path, sweep: bool) -> list[str]:
    register, sources = load_register(root)
    errors: list[str] = []
    plans: dict[str, tuple[Path, str, str]] = {}

    for path in _plan_paths(root):
        text = _read_text(path)
        fields = _frontmatter(text)
        key = (fields.get("slice") or "").strip()
        if key not in P1_PLANS:
            continue
        plans[key] = (path, text, fields.get("status", ""))

    for key in P1_PLANS:
        if key not in plans:
            errors.append(f"plan {key}: no plan file found for a P1 carried plan")
            continue
        path, text, raw_status = plans[key]
        rel = _rel(root, path)
        token = _status_token(raw_status)
        if key not in register:
            errors.append(f"{rel}: no measured status for {key} in {sources}")
            continue
        measured = register[key]
        if token == measured:
            continue
        if sweep:
            if token in BUILT_STATES and measured in UNBUILT_STATES:
                errors.append(
                    f"{rel}: refusing to sweep a built plan down to '{measured}' "
                    f"(frontmatter '{token}', register {sources})"
                )
                continue
            path.write_text(_set_status(text, measured), encoding="utf-8")
            print(f"record-freshness: swept {rel}: status '{token}' -> '{measured}'")
            continue
        errors.append(
            f"{rel}: frontmatter status '{token}' disagrees with the register's "
            f"measured_status '{measured}' ({sources})"
        )

    s10 = root / "docs/plans/slices/S10-copilot-ag-ui.md"
    if s10.is_file():
        missing = _s10_paths(root, s10, _read_text(s10))
        for candidate in missing:
            errors.append(
                f"{_rel(root, s10)}: deliverable path '{candidate}' does not resolve in the tree"
            )
    else:
        errors.append(f"{_rel(root, s10)}: missing (S10's deliverable paths are a P1 subject)")

    s19 = root / "docs/plans/slices/S19-eval-builder.md"
    if s19.is_file():
        errors.extend(_s19_gate_drift(root, s19, _read_text(s19)))
    else:
        errors.append(f"{_rel(root, s19)}: missing (S19's retired gate lines are a P1 subject)")

    return errors


def _collect_texts(node: object) -> list[str]:
    texts: list[str] = []
    if isinstance(node, dict):
        for value in node.values():
            texts.extend(_collect_texts(value))
    elif isinstance(node, list):
        for value in node:
            texts.extend(_collect_texts(value))
    elif isinstance(node, str):
        texts.append(node)
    return texts


def _closure_items(root: Path) -> list[str]:
    path = root / "docs/evidence/closure-open-items.json"
    if not path.is_file():
        raise Drift(f"{_rel(root, path)}: missing (the open-item record is unreadable)")
    return _collect_texts(_read_json(path))


DECISION_0031 = "docs/decisions/0031-package-a-bcm-and-homepage-gate.md"
DECISION_0031_LABEL = DECISION_0031

# The published index and the output pack. `documents.json` (or its `documents.js` twin) is the
# live docs index; `outputs.js` is the published-output index the console writes.
PACK_ROOT = "docs/design"
PACK_DOCS = "docs/design/docs"
DOCUMENTS_JSON = "docs/design/docs/documents.json"
DOCUMENTS_JS = "docs/design/docs/documents.js"
OUTPUTS_JS = "docs/design/docs/outputs.js"

# Committed Markdown that is deliberately not a published output page: the design app's own
# sources and generated data and the generated conformance register.
UNPUBLISHED_EXEMPT_PREFIXES = (
    "docs/design/",
)
UNPUBLISHED_EXEMPT_FILES = (
    "docs/evidence/conformance-gap-register.md",
)
# The study's snapshot-primary markers, mirrored in docs/design/scripts/check-docs.cjs (#2096):
# v2.js binds the app-served snapshot and consults it before the fixture study.
STUDY_PRIMARY_MARKERS = (
    "const S = window.CONVEYOR_SNAPSHOT;",
    'S.schema === "design-snapshot/v1"',
    "if (live && live.ops) return operationsLive();",
    "return operationsStudy();",
    "if (consoleOn() || live) return consoleExecutionPage();",
    "if (studyOn()) return executionStudy();",
)
PRIVATE_ORG_PATH = re.compile(r"\bnonagenticai/")


def _study_reads_snapshot_primary(root: Path) -> tuple[bool, str]:
    """True when v2.js binds the snapshot and consults it before the fixture study."""
    path = root / "docs/design/v2.js"
    try:
        text = _read_text(path)
    except Drift as exc:
        return False, f"the study is unreadable ({exc})"
    for marker in STUDY_PRIMARY_MARKERS:
        if marker not in text:
            return False, f"{_rel(root, path)} is missing {marker!r}"
    if text.index(STUDY_PRIMARY_MARKERS[2]) > text.index(STUDY_PRIMARY_MARKERS[3]):
        return False, f"{_rel(root, path)} returns the fixture study before the snapshot page"
    if text.index(STUDY_PRIMARY_MARKERS[4]) > text.index(STUDY_PRIMARY_MARKERS[5]):
        return False, f"{_rel(root, path)} returns the fixture study before the snapshot page"
    return True, ""


def _decision_0031_path(root: Path) -> Path | None:
    path = root / DECISION_0031
    return path if path.is_file() else None


def _decision_0031(root: Path) -> str | None:
    path = _decision_0031_path(root)
    return _read_text(path) if path else None


def _js_assignment(path: Path, marker: str) -> object:
    """Parse `marker = {json};`, ignoring // comments; None when the value is null/absent."""
    code = re.sub(r"(?m)^\s*//.*$", "", _read_text(path))
    at = code.rfind(marker)
    if at == -1:
        return None
    equals = code.find("=", at)
    if equals == -1:
        raise Drift(f"{path}: no assignment after {marker}")
    body = code[equals + 1 :]
    end = body.rfind(";")
    if end != -1:
        body = body[:end]
    body = body.strip()
    if not body or body == "null":
        return None
    try:
        return json.loads(body)
    except json.JSONDecodeError as exc:
        raise Drift(f"{path}: does not parse ({exc})") from exc


def _documents_index(root: Path) -> tuple[list[dict[str, object]], str]:
    """The live docs index: `documents.json` when present, else its `documents.js` twin."""
    json_path = root / DOCUMENTS_JSON
    if json_path.is_file():
        data = _read_json(json_path)
        source = _rel(root, json_path)
    else:
        js_path = root / DOCUMENTS_JS
        if not js_path.is_file():
            raise Drift(
                f"documents index unreadable: neither {DOCUMENTS_JSON} nor {DOCUMENTS_JS} exists"
            )
        data = _js_assignment(js_path, "window.CONVEYOR_DOCUMENTS")
        source = _rel(root, js_path)
    documents = data.get("documents") if isinstance(data, dict) else None
    if not isinstance(documents, list):
        raise Drift(f"{source}: no documents array")
    return [entry for entry in documents if isinstance(entry, dict)], source


def _resolve_published(root: Path, value: str | None) -> Path | None:
    """Resolve a published path against the pack root first, then the repository root."""
    if not value:
        return None
    for base in (root / PACK_ROOT, root):
        candidate = base / value
        if candidate.exists():
            return candidate
    return root / PACK_ROOT / value


def _committed_markdown(root: Path) -> list[Path]:
    docs = root / "docs"
    return sorted(docs.rglob("*.md")) if docs.is_dir() else []


def _outputs_index_errors(root: Path) -> list[str]:
    """The committed `output-*.html` pages and the published-output index agree (FRESH.3)."""
    page_dir = root / PACK_DOCS
    pages = sorted(path.name for path in page_dir.glob("output-*.html")) if page_dir.is_dir() else []
    index_path = root / OUTPUTS_JS
    if not index_path.is_file():
        if not pages:
            return []
        return [f"{OUTPUTS_JS}: missing while {len(pages)} published page(s) are committed"]
    index = _js_assignment(index_path, "window.CONVEYOR_OUTPUTS")
    if index is None:
        if not pages:
            return []
        return [
            f"{OUTPUTS_JS}: has no CONVEYOR_OUTPUTS assignment while {len(pages)} "
            "published page(s) are committed"
        ]
    entries = index.get("outputs") if isinstance(index, dict) else None
    if not isinstance(entries, list):
        return [f"{OUTPUTS_JS}: has no outputs array"]
    errors: list[str] = []
    named: set[str] = set()
    for entry in entries:
        if not isinstance(entry, dict) or not isinstance(entry.get("path"), str) or not entry["path"]:
            errors.append(f"{OUTPUTS_JS}: an outputs entry has no path")
            continue
        resolved = root / PACK_ROOT / entry["path"]
        named.add(resolved.name)
        if not resolved.exists():
            errors.append(f"{OUTPUTS_JS}: a live output has no page: {entry['path']} is not committed")
    for name in pages:
        if name not in named:
            errors.append(f"{PACK_DOCS}/{name}: a committed page has no live output in {OUTPUTS_JS}")
    return errors


def _outputs_index(root: Path) -> tuple[list[dict[str, object]], str]:
    """The published-output index the console writes: `outputs.js` (`CONVEYOR_OUTPUTS`)."""
    path = root / OUTPUTS_JS
    if not path.is_file():
        raise Drift(f"published-output index unreadable: {OUTPUTS_JS} does not exist")
    data = _js_assignment(path, "window.CONVEYOR_OUTPUTS")
    outputs = data.get("outputs") if isinstance(data, dict) else None
    if not isinstance(outputs, list):
        raise Drift(f"{_rel(root, path)}: no outputs array")
    return [entry for entry in outputs if isinstance(entry, dict)], _rel(root, path)


def _normalise_category(value: object) -> str:
    """`project brief`, `project_brief` and `project-brief` are the same category."""
    return re.sub(r"[\s_]+", "-", str(value or "").strip().lower())


def _required_output_errors(
    root: Path, names: list[str], documents: list[dict[str, object]], source: str
) -> list[str]:
    """Each required output (`<project key> <category>`) resolves to a committed published page.

    A requirement names a category and a project key. The category must match exactly, the key
    must sit on a word boundary in the document's title or project key (`T0` never matches
    `T01`), and the entry must be published (`published_at`). One published match is enough: an
    unpublished duplicate in the docs index neither satisfies nor blocks it.
    """
    if not names:
        return []
    outputs, outputs_source = _outputs_index(root)
    errors: list[str] = []
    for name in names:
        parts = name.split()
        if len(parts) < 2:
            errors.append(
                f"--require-output '{name}': name a project key and a category, e.g. 'T0 project brief'"
            )
            continue
        key, category = parts[0], " ".join(parts[1:])
        key_pattern = re.compile(rf"(?<![A-Za-z0-9]){re.escape(key)}(?![A-Za-z0-9])", re.IGNORECASE)
        wanted = _normalise_category(category)
        found: dict[str, object] | None = None
        for entry in outputs:
            if _normalise_category(entry.get("category")) != wanted:
                continue
            if not entry.get("published_at"):
                continue
            provenance = entry.get("provenance")
            status = str(provenance.get("status") or "") if isinstance(provenance, dict) else ""
            if status and status.lower() != "active":
                continue
            title = str(entry.get("title") or "")
            project_key = str(entry.get("project_key") or "")
            if not (key_pattern.search(title) or key_pattern.search(project_key)):
                continue
            found = entry
            break
        if found is None:
            errors.append(
                f"--require-output '{name}': no published document in {outputs_source} or {source} "
                f"carries '{key} {category}'"
            )
            continue
        target = str(found.get("path") or "")
        resolved = _resolve_published(root, target)
        if resolved is None or not resolved.exists():
            errors.append(
                f"--require-output '{name}': {found.get('title')!r} names "
                f"'{target}' which is not committed in the tree (a 404)"
            )
            continue
        rel_source = found.get("source")
        if rel_source and not (root / str(rel_source)).exists():
            errors.append(
                f"--require-output '{name}': {found.get('title')!r} names source "
                f"'{rel_source}' which is not committed in the tree (a 404)"
            )
    return errors


def check_reconcile_outputs(root: Path, required: list[str]) -> list[str]:
    """The live index and the committed pages agree, both directions (FRESH.3, FRESH.4)."""
    documents, source = _documents_index(root)
    errors: list[str] = []
    published: set[str] = set()
    for entry in documents:
        rel_source = entry.get("source")
        if rel_source:
            published.add(str(rel_source))
            if not (root / str(rel_source)).exists():
                errors.append(
                    f"{source}: a live output has no page: {entry.get('title')!r} names source "
                    f"'{rel_source}' which is not committed in the tree"
                )
        path = entry.get("path")
        resolved = _resolve_published(root, str(path) if path else None)
        if path and (resolved is None or not resolved.exists()):
            errors.append(
                f"{source}: a live output has no page: {entry.get('title')!r} names "
                f"'{path}' which is not committed in the tree"
            )
    for page in _committed_markdown(root):
        rel = _rel(root, page)
        if rel in published or rel in UNPUBLISHED_EXEMPT_FILES:
            continue
        if any(rel.startswith(prefix) for prefix in UNPUBLISHED_EXEMPT_PREFIXES):
            continue
        errors.append(f"{rel}: a committed page has no live output in {source}")
    errors.extend(_outputs_index_errors(root))
    errors.extend(_required_output_errors(root, required, documents, source))
    return errors


def check_generated(root: Path, warnings: list[str] | None = None) -> list[str]:
    """The generated registry snapshot matches the tree (FRESH.5, first clause).

    The snapshot/tree match is fatal for the documents index and for a seed-carried project's
    pages. A key the frozen seed never carried (a live-only project) is membership drift: it is a
    named warning, because the bootstrap seed stops being regenerated (#782 P4) and FRESH.5 makes
    a status disagreement, not a new live project, the refusal.
    """
    warnings = warnings if warnings is not None else []
    register_path = root / "docs/design/data/register.json"
    live_path = root / "docs/design/data/programme.json"
    seed_path = root / "seed/programme.json"
    register = _read_json(register_path)
    live = _read_json(live_path)
    if not isinstance(register, dict) or not register.get("generated_at"):
        raise Drift(f"{_rel(root, register_path)}: the registry snapshot carries no generated_at")
    if not isinstance(live, dict) or not live.get("generated_at"):
        raise Drift(f"{_rel(root, live_path)}: the live snapshot carries no generated_at")

    seed = _read_json(seed_path) if seed_path.is_file() else {}
    seed_keys: set[str] = set()
    for project in (seed.get("projects") if isinstance(seed, dict) else None) or []:
        if isinstance(project, dict) and project.get("key"):
            seed_keys.add(str(project["key"]))

    errors: list[str] = []
    register_keys: set[str] = set()
    for project in register.get("projects") or []:
        if not isinstance(project, dict):
            continue
        key = str(project["key"]) if project.get("key") else ""
        if key:
            register_keys.add(key)
        for document in project.get("documents") or []:
            if not isinstance(document, dict) or not document.get("path"):
                continue
            resolved = _resolve_published(root, str(document["path"]))
            if resolved is None or not resolved.exists():
                message = (
                    f"{_rel(root, register_path)}: the registry snapshot lags the tree: "
                    f"{key} names '{document['path']}' which is not committed"
                )
                # A seed-carried project's page is the snapshot/tree match (fatal); a live-only
                # project the frozen seed never carried is membership drift (a named warning).
                (errors if key in seed_keys else warnings).append(message)

    documents, source = _documents_index(root)
    for entry in documents:
        path = entry.get("path")
        resolved = _resolve_published(root, str(path) if path else None)
        if path and (resolved is None or not resolved.exists()):
            errors.append(f"{source}: names '{path}' which is not committed in the tree")
        rel_source = entry.get("source")
        if rel_source and not (root / str(rel_source)).exists():
            errors.append(f"{source}: names source '{rel_source}' which is not committed in the tree")

    for project in (seed.get("projects") if isinstance(seed, dict) else None) or []:
        if not isinstance(project, dict) or not project.get("key"):
            continue
        if str(project["key"]) not in register_keys:
            warnings.append(
                f"{_rel(root, register_path)}: the registry snapshot lags the tree: seed "
                f"project {project['key']} has no row in the snapshot"
            )
    return errors


def acceptance_pin(root: Path, key: str) -> str | None:
    """The acceptance manifest's pinned target status for `<KEY>-project`, when it has one.

    Same rule as `scripts/audit-programme-conformance.py::acceptance_status`: a manifest that pins
    `active` holds the project open by decision (for example S05 until its gate properties
    execute, T18/T14 by their acceptance, and a reopened project whose acceptance pins `active`),
    so the frozen seed's historical `closed` status is not drift against the live row.
    """
    path = root / "acceptance/programme" / f"{key}.toml"
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    match = re.search(
        r'\[\[check\]\]\s*id\s*=\s*"' + re.escape(key) + r'-project".*?status\s*=\s*"(\w+)"',
        text,
        re.S,
    )
    return match.group(1) if match else None


def seed_live_statuses(
    seed: object, live: object, root: Path | None = None
) -> tuple[dict[str, str], list[str], list[str]]:
    """Compare the seed and live project statuses; the live snapshot is authoritative.

    Returns `(merged, errors, warnings)`. `merged` carries every key in either file with the live
    status when the key is in the live snapshot and the seed status otherwise (so a live-only
    project is included and a reopened project reads its live status). A status disagreement for
    a project carried by both files is an error (T3's `seed_live_drift`, FRESH.5) unless the
    project's acceptance manifest pins the live status (`acceptance_pin`), in which case the
    project is open by decision and the seed's historical status is not drift; membership
    drift — a key in only one file — is a warning naming the key.
    """

    def statuses(node: object) -> dict[str, str]:
        rows = node.get("projects") if isinstance(node, dict) else None
        return {
            str(row["key"]): str(row.get("status"))
            for row in rows or []
            if isinstance(row, dict) and row.get("key")
        }

    seed_status = statuses(seed)
    live_status = statuses(live)
    errors: list[str] = []
    warnings: list[str] = []
    merged: dict[str, str] = {}
    for key in sorted(set(seed_status) | set(live_status)):
        seeded = seed_status.get(key)
        current = live_status.get(key)
        if seeded is None or current is None:
            warnings.append(
                f"seed_live_drift: {key} is in only one of seed/programme.json and the live "
                f"snapshot (seed '{seeded}', live '{current}')"
            )
            merged[key] = current if current is not None else str(seeded)
            continue
        merged[key] = current
        if seeded != current:
            if root is not None and acceptance_pin(root, key) == current:
                continue
            errors.append(f"seed_live_drift: {key} (seed '{seeded}', live '{current}')")
    return merged, errors, warnings


def check_seeds(root: Path, warnings: list[str] | None = None) -> list[str]:
    """The seed statuses match the live snapshot; a closed-live project is closed in the seed.

    A status disagreement for a project carried by both files is fatal (T3's `seed_live_drift`,
    FRESH.5). Membership drift — a key in only one file — is a warning naming the key: the seed is
    the frozen bootstrap of record, so a live-only project is carried by the live snapshot and a
    seed-only project by the seed, and neither is the refusal FRESH.5 describes.
    """
    warnings = warnings if warnings is not None else []
    seed = _read_json(root / "seed/programme.json")
    live = _read_json(root / "docs/design/data/programme.json")
    _, errors, drift_warnings = seed_live_statuses(seed, live, root)
    warnings.extend(drift_warnings)
    return errors


def check_references(root: Path) -> list[str]:
    errors: list[str] = []
    s11 = root / "docs/plans/slices/S11-procedures.md"
    if not s11.is_file():
        return [f"{_rel(root, s11)}: missing (S11's references are a P3 subject)"]
    text = _read_text(s11)
    rel = _rel(root, s11)

    for stale in STALE_S11_CODES:
        if stale in text:
            replacement = stale.replace("procedure.", "process.").replace(
                "procedure_", "process_"
            )
            errors.append(
                f"{rel}: stale refusal code `{stale}` (the tree uses `{replacement}`)"
            )

    cited: set[str] = set()
    for line in text.splitlines():
        if "rename" in line.lower() or "migration" in line.lower():
            cited.update(re.findall(r"\b(0\d{3})\b", line))
    rename_migrations = []
    for number in sorted(cited):
        matches = sorted((root / "migrations").glob(f"{number}_*.sql"))
        if not matches:
            errors.append(f"{rel}: cites migration `{number}` which has no migrations/ file")
            continue
        for match in matches:
            if PROCESS_RENAME_MARKER in _read_text(match):
                rename_migrations.append(match)
    if not rename_migrations:
        errors.append(
            f"{rel}: no cited migration performs the process rename "
            f"(`{PROCESS_RENAME_MARKER}`); the tree's rename is migrations/0035_process_tree.sql"
        )

    tranche_ids = set()
    tranche_context = 0
    for line in text.splitlines():
        if re.search(r"tranche[- ]6", line, re.IGNORECASE):
            tranche_context = 2
        if tranche_context:
            tranche_ids.update(UUID.findall(line))
            tranche_context -= 1
    tranche_evidence = root / "docs/evidence/tranche-review/tranche-6.md"
    if not tranche_ids:
        errors.append(
            f"{rel}: the tranche-6 authorisation cites no recorded approval id"
        )
    else:
        if not tranche_evidence.is_file():
            errors.append(f"{_rel(root, tranche_evidence)}: missing (tranche-6 authority)")
        else:
            evidence = _read_text(tranche_evidence)
            for approval in sorted(tranche_ids):
                if approval not in evidence:
                    errors.append(
                        f"{rel}: tranche-6 approval `{approval}` is not recorded in "
                        f"{_rel(root, tranche_evidence)}"
                    )

    for item in _closure_items(root):
        if "The study pages still read the snapshot, not the tenant rows" in item:
            ok, why = _study_reads_snapshot_primary(root)
            if not ok:
                errors.append(
                    f"{_rel(root, root / 'docs/evidence/closure-open-items.json')}: open item "
                    f"not satisfied: \"{item}\" — the study does not read the app-served "
                    f"snapshot as primary ({why})"
                )
            break
    return errors


def check_hygiene(root: Path) -> list[str]:
    errors: list[str] = []

    t19 = root / "docs/evidence/t19/approval-superseded.json"
    if not t19.is_file():
        errors.append(f"{_rel(root, t19)}: missing (the superseded approval is a P3 subject)")
    else:
        noted = False
        seen_superseded = False

        def walk(node: object) -> None:
            nonlocal noted, seen_superseded
            if isinstance(node, dict):
                if node.get("gate") == "t19_live_gate_web":
                    seen_superseded = True
                note = node.get("note")
                if isinstance(note, str) and "t19_live_gate_web_v2" in note:
                    noted = True
                for value in node.values():
                    walk(value)
            elif isinstance(node, list):
                for value in node:
                    walk(value)

        for value in _json_objects_loose(t19):
            walk(value)
        if not seen_superseded:
            errors.append(
                f"{_rel(root, t19)}: the superseded `t19_live_gate_web` approval is not recorded"
            )
        elif not noted:
            errors.append(
                f"{_rel(root, t19)}: the rejected `t19_live_gate_web` carries no note naming "
                "`t19_live_gate_web_v2`"
            )

    t11 = root / "docs/evidence/standards-authoring/architecture-design/T11.md"
    if not t11.is_file():
        errors.append(f"{_rel(root, t11)}: missing (the T11 rate record is a P3 subject)")
    else:
        text = _read_text(t11)
        for rate in ("pack hit rate", "lesson promotion rate"):
            if rate not in text:
                errors.append(f"{_rel(root, t11)}: `{rate}` is absent from the record")
            elif "unavailable until T8's ledgers exist" not in text:
                errors.append(
                    f"{_rel(root, t11)}: `{rate}` carries no recorded unavailability reason "
                    "(expected: unavailable until T8's ledgers exist)"
                )

    decision = _decision_0031(root)
    for item in _closure_items(root):
        if "the tranche-0 review names the BCM unstaffed" in item:
            if decision is None:
                errors.append(
                    f"the tranche-0 BCM is unstaffed and no holder is recorded: \"{item}\" — "
                    f"{DECISION_0031_LABEL} is absent; staffing is a recorded decision, not an "
                    "invented value"
                )
            elif PRIVATE_ORG_PATH.search(decision):
                errors.append(
                    f"{DECISION_0031_LABEL}: names a private repository slug; the record is "
                    "public-role only"
                )
            elif not all(k in decision for k in ("BCM", "programme owner")) or (
                "appointment to a named person is pending" in decision
            ):
                errors.append(
                    f"the tranche-0 BCM is unstaffed and {DECISION_0031_LABEL} does not record the "
                    f"programme owner as the named BCM holder (owner direction, 2026-12-10): "
                    f"\"{item}\""
                )
        if "The homepage mirror of the design pack" in item:
            if decision is None:
                errors.append(
                    f"the homepage design-pack mirror has no recorded gate: \"{item}\" — "
                    f"{DECISION_0031_LABEL} is absent"
                )
            elif PRIVATE_ORG_PATH.search(decision):
                errors.append(
                    f"{DECISION_0031_LABEL}: names a private repository slug; the record is "
                    "public-role only"
                )
            elif not all(
                k in decision
                for k in ("make verify", "2026-11-18", "homepage", "outbound link")
            ):
                errors.append(
                    f"the homepage design-pack mirror is retirable but {DECISION_0031_LABEL} does not "
                    f"record its 2026-11-18 retirement and the CI-enforced `make verify` gate: "
                    f"\"{item}\""
                )
    return errors


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Refuse a drifted plan, reference or record.")
    parser.add_argument("--check-plans", action="store_true", help="compare plans to the register")
    parser.add_argument("--sweep", action="store_true", help="rewrite drifted P1 plans from the register")
    parser.add_argument("--check-references", action="store_true", help="S11 codes, migrations, authority, P4 path")
    parser.add_argument("--check-hygiene", action="store_true", help="BCM, mirror, t19 note, T11 rates")
    parser.add_argument(
        "--reconcile-outputs",
        action="store_true",
        help="committed pages and the live documents/outputs index agree",
    )
    parser.add_argument(
        "--require-output",
        action="append",
        default=[],
        metavar="NAME",
        help="a published output ('<project key> <category>') that must resolve in the index",
    )
    parser.add_argument(
        "--check-generated", action="store_true", help="the generated snapshot matches the tree"
    )
    parser.add_argument(
        "--check-seeds", action="store_true", help="the seed statuses match the live snapshot"
    )
    parser.add_argument("--root", default=None, help="tree root (default: the repository root)")
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else Path(__file__).resolve().parents[2]

    if not any(
        (
            args.check_plans,
            args.check_references,
            args.check_hygiene,
            args.reconcile_outputs,
            args.require_output,
            args.check_generated,
            args.check_seeds,
        )
    ):
        parser.print_help(sys.stderr)
        return 2

    errors: list[str] = []
    warnings: list[str] = []
    try:
        if args.check_plans:
            errors.extend(check_plans(root, args.sweep))
        if args.check_references:
            errors.extend(check_references(root))
        if args.check_hygiene:
            errors.extend(check_hygiene(root))
        if args.reconcile_outputs:
            errors.extend(check_reconcile_outputs(root, args.require_output))
        elif args.require_output:
            documents, source = _documents_index(root)
            errors.extend(_required_output_errors(root, args.require_output, documents, source))
        if args.check_generated:
            errors.extend(check_generated(root, warnings))
        if args.check_seeds:
            errors.extend(check_seeds(root, warnings))
    except Drift as exc:
        print(f"record-freshness: {exc}", file=sys.stderr)
        return 1

    for warning in warnings:
        print(f"record-freshness: warning: {warning}", file=sys.stderr)
    if errors:
        for error in errors:
            print(f"record-freshness: {error}", file=sys.stderr)
        return 1
    print("record-freshness: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
