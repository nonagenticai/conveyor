#!/usr/bin/env python3
"""Load the programme sequencing record for the claim gate, PR contract and audit.

The pure sequencing rules live in `scripts/ci/issue_contract.py` (no I/O). This module is their
one loader: it reads the rendered design-pack snapshot (or a combined fixture table) into the
plain dict those rules take:

    {
      "tranches": [...],          # msp.json tranches (state, number, authorised_at, ...)
      "projects": [...],          # programme.json projects (id, key, status, meta.tranche, ...)
      "wbs_nodes": [...],         # msp.json wbs_nodes (id, project_id, kind, status, ...)
      "project_baselines": [...], # msp.json project_baselines (kind=scope, approved_by, snapshot)
      "wbs_dependencies": [...],  # optional typed work-package edges ({from, to, kind: needs})
      "dependencies": {...},      # msp.json dependencies ({edges: [{from, to, kind}]} over project keys)
      "source": "<source label>",
    }

`source` may be the snapshot directory (`docs/design/data`: `msp.json` + `programme.json`) or
one JSON file: a combined fixture object carrying the keys above, or an msp.json-shaped file
whose sibling `programme.json` supplies the projects. An unreadable or malformed source returns
`(None, reason)` so every caller fails closed naming the source, exactly like the tranche table
(`board.load_tranche_table`, conveyor#3328).

ADR 0044: `project_needs`, `tranche_order_gaps` and `order_verdict` expose the project-level
`needs` edges and the tranche order through `scripts/ci/branch_model.py` — the one rule the
claim gate's order check reads.

No network, git or clock access. `scripts/ci/tests/sequencing_enforcement.sh` is the matrix.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import branch_model  # noqa: E402  (ADR 0044: project/tranche order, single source)
import work_package_lineage as lineage  # noqa: E402  (single source of the branch and short-id rules)
import issue_contract as contract  # noqa: E402  (single source of the sequencing rules)

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SOURCE = "docs/design/data"


def _list_field(data: dict, key: str) -> list | None:
    value = data.get(key)
    if value is None:
        return []
    return value if isinstance(value, list) else None


def normalize_table(
    msp: dict | None,
    programme: dict | None = None,
    *,
    source: str = "table",
) -> tuple[dict | None, str | None]:
    """Assemble the sequencing table from an msp-shaped record and a programme record.

    Pure over its inputs so the conformance audit can build the same table from its own
    snapshot documents and share the exact rules the claim gate reads.
    """
    if not isinstance(msp, dict):
        return None, "the msp record is not a JSON object"
    tranches = _list_field(msp, "tranches")
    if tranches is None:
        return None, "`tranches` is not an array"
    if msp.get("tranches") is None:
        return None, "no `tranches` array"
    wbs_nodes = _list_field(msp, "wbs_nodes")
    if wbs_nodes is None:
        return None, "`wbs_nodes` is not an array"
    project_baselines = _list_field(msp, "project_baselines")
    if project_baselines is None:
        return None, "`project_baselines` is not an array"
    wbs_dependencies = _list_field(msp, "wbs_dependencies")
    if wbs_dependencies is None:
        return None, "`wbs_dependencies` is not an array"
    dependencies = msp.get("dependencies")
    if dependencies is None:
        dependencies = {}
    if not isinstance(dependencies, dict):
        return None, "`dependencies` is not an object"
    projects: list = []
    if programme is not None:
        if not isinstance(programme, dict):
            return None, "the programme record is not a JSON object"
        listed = _list_field(programme, "projects")
        if listed is None:
            return None, "`projects` is not an array"
        projects = listed
    elif _list_field(msp, "projects") is None:
        return None, "`projects` is not an array"
    else:
        projects = msp.get("projects") or []
    return (
        {
            "tranches": tranches,
            "projects": projects,
            "wbs_nodes": wbs_nodes,
            "project_baselines": project_baselines,
            "wbs_dependencies": wbs_dependencies,
            "dependencies": dependencies,
            "source": source,
        },
        None,
    )


def _read_json(path: Path):
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return None, error.strerror or str(error)
    try:
        return json.loads(raw), None
    except json.JSONDecodeError as error:
        return None, f"invalid JSON at line {error.lineno}: {error.msg}"


def load_sequencing_table(source: str | Path | None = None) -> tuple[dict | None, str | None]:
    """Read the sequencing record from a snapshot directory or one JSON file.

    Returns `(table, None)` on success and `(None, reason)` on any read, parse or shape error.
    """
    label = str(source if source is not None else DEFAULT_SOURCE)
    path = Path(label).expanduser()
    if not path.is_absolute():
        path = ROOT / path
    if path.is_dir():
        msp, error = _read_json(path / "msp.json")
        if error:
            return None, f"msp.json: {error}"
        programme, error = _read_json(path / "programme.json")
        if error:
            return None, f"programme.json: {error}"
        return normalize_table(msp, programme, source=label)
    data, error = _read_json(path)
    if error:
        return None, error
    if not isinstance(data, dict):
        return None, "not a JSON object"
    has_projects = isinstance(data.get("projects"), list)
    if "tranches" not in data:
        return None, "no `tranches` array"
    if has_projects:
        return normalize_table(data, None, source=label)
    sibling = path.parent / "programme.json"
    if sibling.is_file():
        programme, error = _read_json(sibling)
        if error:
            return None, f"programme.json: {error}"
        return normalize_table(data, programme, source=label)
    return normalize_table(data, None, source=label)


WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)


def branch_work_package(ref: str | None, table: dict | None) -> dict | None:
    """Resolve a `wp/<project-key>-<wp8>-<slug>` branch to its WBS work_package node.

    Returns None when the ref is not a work-package branch shape. A work-package branch yields
    a dict naming the project key, wp8, slug, the single matching node id (when unique), the
    candidates, and an error string when the sequencing record is unreadable (ADR 0043). Work
    packages made shortly after each other share the wp8: then there is no `wp_id`, only the
    candidates. A project key the record does not hold has no candidates.
    """
    match = WP_BRANCH_RE.match((ref or "").strip())
    if not match:
        return None
    project_key = match.group("project")
    wp8 = match.group("wp8").lower()
    slug = match.group("slug")
    branch = lineage.parse_branch(match.group(0))
    result: dict = {
        "project_key": project_key,
        "wp8": wp8,
        "slug": slug,
        "wp_id": None,
        "candidates": [],
        "error": None,
    }
    if not isinstance(table, dict):
        result["error"] = "the sequencing record is unreadable"
        return result
    projects = {
        str(row.get("key")): row
        for row in table.get("projects") or []
        if isinstance(row, dict) and row.get("key")
    }
    project = projects.get(project_key)
    project_id = str(project.get("id")) if isinstance(project, dict) else None
    candidates: list[str] = []
    for node in table.get("wbs_nodes") or []:
        if not isinstance(node, dict) or node.get("id") is None:
            continue
        if str(node.get("kind") or "").strip().lower() != "work_package":
            continue
        node_id = str(node.get("id"))
        if not lineage.branch_fits(branch, node_id):
            continue
        if project_id is None or str(node.get("project_id")) != project_id:
            continue
        candidates.append(node_id)
    result["candidates"] = sorted(set(candidates))
    if len(result["candidates"]) == 1:
        result["wp_id"] = result["candidates"][0]
    return result


def wp_ids_from_branch(ref: str | None, table: dict | None) -> list[str]:
    """The WBS work-package ids a `wp/<project-key>-<wp8>-<slug>` branch uniquely names."""
    resolved = branch_work_package(ref, table)
    if resolved and resolved.get("wp_id"):
        return [str(resolved["wp_id"])]
    return []


def wp_ids_from_labels_and_branch(labels, branch_ref: str | None, table: dict | None) -> list[str]:
    """Work-package identity from the anchor issue's `wp:` labels; the branch only without one.

    A label carries the full id. The branch wp8 may be another work package's, so it never adds
    to a label.
    """
    ids: list[str] = []
    for name in labels or []:
        if isinstance(name, str) and name.startswith("wp:"):
            value = name[3:].strip()
            if value and value not in ids:
                ids.append(value)
    return ids or wp_ids_from_branch(branch_ref, table)


if __name__ == "__main__":  # pragma: no cover — tiny operator probe
    table, error = load_sequencing_table(sys.argv[1] if len(sys.argv) > 1 else None)
    if error:
        raise SystemExit(f"sequencing: {error}")
    state = contract.sequencing_state(table)
    print(json.dumps({**state, "source": table.get("source")}, sort_keys=True))


# ── ADR 0044: the project/tranche order the claim gate reads, through branch_model ──────────


def project_needs(table) -> dict[str, list[str]]:
    """Project-level `needs` edges (dependent -> prerequisites), via `branch_model`."""
    return branch_model.project_needs(table)


def tranche_order_gaps(table, number: int, complete_tranches=None) -> list:
    """Why a tranche is not admitted for execution now (`branch_model.tranche_order_gaps`)."""
    return branch_model.tranche_order_gaps(table, number, complete_tranches)


def order_verdict(
    table,
    project_key: str | None = None,
    tranche_number: int | None = None,
    accepted=None,
    complete_tranches=None,
) -> dict:
    """The ADR 0044 order-of-execution verdict (`branch_model.order_verdict`)."""
    return branch_model.order_verdict(
        table,
        project_key=project_key,
        tranche_number=tranche_number,
        accepted=accepted,
        complete_tranches=complete_tranches,
    )
