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


def _decision_0031(root: Path) -> str | None:
    path = root / DECISION_0031
    return _read_text(path) if path.is_file() else None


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
                    f"{DECISION_0031} is absent; staffing is a recorded decision, not an "
                    "invented value"
                )
            elif PRIVATE_ORG_PATH.search(decision):
                errors.append(
                    f"{DECISION_0031}: names a private repository slug; the record is "
                    "public-role only"
                )
            elif not all(k in decision for k in ("BCM", "programme owner")) or (
                "appointment to a named person is pending" in decision
            ):
                errors.append(
                    f"the tranche-0 BCM is unstaffed and {DECISION_0031} does not record the "
                    f"programme owner as the named BCM holder (owner direction, 2026-12-10): "
                    f"\"{item}\""
                )
        if "The homepage mirror of the design pack" in item:
            if decision is None:
                errors.append(
                    f"the homepage design-pack mirror has no recorded gate: \"{item}\" — "
                    f"{DECISION_0031} is absent"
                )
            elif PRIVATE_ORG_PATH.search(decision):
                errors.append(
                    f"{DECISION_0031}: names a private repository slug; the record is "
                    "public-role only"
                )
            elif not all(
                k in decision
                for k in ("make verify", "2026-11-18", "homepage", "outbound link")
            ):
                errors.append(
                    f"the homepage design-pack mirror is retirable but {DECISION_0031} does not "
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
    parser.add_argument("--root", default=None, help="tree root (default: the repository root)")
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else Path(__file__).resolve().parents[2]

    if not any((args.check_plans, args.check_references, args.check_hygiene)):
        parser.print_help(sys.stderr)
        return 2

    errors: list[str] = []
    try:
        if args.check_plans:
            errors.extend(check_plans(root, args.sweep))
        if args.check_references:
            errors.extend(check_references(root))
        if args.check_hygiene:
            errors.extend(check_hygiene(root))
    except Drift as exc:
        print(f"record-freshness: {exc}", file=sys.stderr)
        return 1

    if errors:
        for error in errors:
            print(f"record-freshness: {error}", file=sys.stderr)
        return 1
    print("record-freshness: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
