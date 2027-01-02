#!/usr/bin/env python3
"""design-pack-assessment.py — the honest delivery assessment for the design pack.

Reads the materialised pack (snapshot.js + docs/control.json) and, when a token
is available, GitHub's search API. Writes a compact ``assessment.json`` that the
studio's Delivery page renders.

Principles (docs/plans/03-DELIVERY.md § "Issue content contract"; the owner's
2026-12-10 assignment):

- Every count names its source. A source that is absent or unreadable is
  ``not_measured`` with the reason — never ``0``.
- A closed unit is MERGED only when a merged PR's body closes it. No link
  means "closed, merge unproven"; no merge is inferred.
- No wall clock. The assessment clock is the control snapshot's ``measured_at``
  (or the pack's ``generated_at``), so two runs over the same inputs are
  byte-identical.
- The unit rows and flag values are bounded and marked ``sampled``/``total``.

Usage:
  python3 -I scripts/ci/design-pack-assessment.py --pack docs/design \\
      --out docs/design/data/assessment.json
  python3 -I scripts/ci/design-pack-assessment.py --fixtures DIR --out /tmp/a.json
  python3 -I scripts/ci/design-pack-assessment.py --pack /tmp/empty --no-github \\
      --out /tmp/skeleton.json
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

SCHEMA = "design-pack-assessment/v1"
REPO = "nonagenticai/conveyor"
CAP_OPEN_UNITS = 120
CAP_CLOSED_UNITS = 120
CAP_MERGED_PRS = 300
CLOSER_RE = re.compile(r"(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s+#(\d+)")
EMAIL_RE = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")
HEAD_UNIT_RE = re.compile(r"issue/(\d+)-")
DATE_KEY_RE = re.compile(r"(start|end|date|target|due)", re.I)
ISO_RE = re.compile(r"^\d{4}-\d{2}-\d{2}(?:[T ].*)?$")


# --------------------------------------------------------------------- helpers


def _load_json(path: Path):
    """(value, None) or (None, reason). Never raises."""
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except FileNotFoundError:
        return None, f"{path.name} is absent"
    except (OSError, ValueError) as error:
        return None, f"{path.name} is unreadable: {error}"


def _load_snapshot(pack: Path):
    """The snapshot object from data/snapshot.js, or a composed msp+work shape."""
    path = pack / "data" / "snapshot.js"
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        msp, msp_error = _load_json(pack / "data" / "msp.json")
        work, work_error = _load_json(pack / "data" / "work.json")
        programme, programme_error = _load_json(pack / "data" / "programme.json")
        if msp is None and work is None:
            return None, f"data/snapshot.js is absent; {msp_error}; {work_error}"
        return (
            {
                "msp": msp or {},
                "work": work or {},
                "programme": programme or {},
                "delivery": {"units": []},
            },
            None,
        )
    except OSError as error:
        return None, f"data/snapshot.js is unreadable: {error}"
    index = text.find("=")
    if index < 0:
        return None, "data/snapshot.js carries no assignment"
    body = text[index + 1 :].strip().rstrip(";")
    try:
        return json.loads(body), None
    except ValueError as error:
        return None, f"data/snapshot.js does not parse: {error}"


def _js_assignment(path: Path, marker: str):
    """(value, None) or (None, reason) from a generated JS assignment (`window.X = {...};`).

    The same parse as `scripts/ci/record-freshness.py:_js_assignment` (FRESH.3); repeated
    here because `python3 -I` removes the script's directory from sys.path.
    """
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        return None, f"{path.name} is absent"
    except OSError as error:
        return None, f"{path.name} is unreadable: {error}"
    at = text.find(marker)
    if at < 0:
        return None, f"{path.name} carries no {marker} assignment"
    equals = text.find("=", at)
    if equals < 0:
        return None, f"{path.name} carries no assignment"
    body = text[equals + 1 :].strip()
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    try:
        return json.loads(body.strip()), None
    except ValueError as error:
        return None, f"{path.name} does not parse: {error}"


def _normalise_pack_path(value) -> str:
    """`../docs/x` and `docs/x` name the same page relative to the pack root."""
    text = str(value or "").replace("\\", "/")
    changed = True
    while changed:
        changed = False
        for prefix in ("../", "./"):
            if text.startswith(prefix):
                text = text[len(prefix) :]
                changed = True
    return text


def _family(family_id, label, source, rows, path_of, pages):
    """One page-backed family: record rows, indexed rows, pages on disk, dead and orphans."""
    page_set = set(pages)
    indexed = 0
    dead_rows = []
    named: set[str] = set()
    for row in rows:
        raw = path_of(row)
        norm = _normalise_pack_path(raw) if raw else ""
        if raw:
            indexed += 1
            named.add(norm)
        if not norm or norm not in page_set:
            dead_rows.append(norm or "(no document path)")
    orphans = [page for page in pages if page not in named]
    return (
        {
            "id": family_id,
            "label": label,
            "source": source,
            "record": len(rows),
            "indexed": indexed,
            "pages": len(pages),
            "dead": len(dead_rows),
            "orphans": len(orphans),
            "state": "measured",
            "reason": None,
        },
        dead_rows,
        orphans,
    )


def _absent_family(family_id, label, source, reason):
    return {
        "id": family_id,
        "label": label,
        "source": source,
        "record": None,
        "indexed": None,
        "pages": None,
        "dead": None,
        "orphans": None,
        "state": "not_measured",
        "reason": reason,
    }


RECORD_SAMPLE = 20
RECORD_HASH_CAP = 400


def _content_duplicates(pack: Path, entries):
    """Title collisions are information; content-identical pages are the dedupe measure.

    Hashing is bounded to duplicate-title candidates so the publish job's cost stays flat.
    """
    by_title: dict[str, list[str]] = {}
    for entry in entries:
        title = str(_dict(entry).get("title") or "").strip()
        raw = _dict(entry).get("path")
        if title and isinstance(raw, str) and raw:
            by_title.setdefault(title, []).append(raw)
    shared_titles = sum(1 for paths in by_title.values() if len(paths) > 1)
    candidates = [
        path
        for paths in by_title.values()
        if len(paths) > 1
        for path in paths
    ][:RECORD_HASH_CAP]
    hashed: dict[str, list[str]] = {}
    for raw in candidates:
        try:
            text = (pack / _normalise_pack_path(raw)).read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        body = re.sub(r"(?is)<(script|style)[^>]*>.*?</\1>", " ", text)
        body = re.sub(r"(?s)<[^>]+>", " ", body)
        body = re.sub(r"\s+", " ", body).strip().lower()
        digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
        hashed.setdefault(digest, []).append(raw)
    groups = [paths for paths in hashed.values() if len(paths) > 1]
    return {
        "shared_titles": shared_titles,
        "rows": len(entries),
        "content_groups": len(groups),
        "sample": [paths[:3] for paths in groups[:5]],
    }


def _measure_record(pack: Path):
    """The record's own coverage, measured from the materialised pack — no clock, no DB."""
    data = pack / "data"
    docs = pack / "docs"
    manifest, _manifest_error = _load_json(data / "manifest.json")
    generated_at = _dict(manifest).get("generated_at")
    families: list[dict] = []
    dead_all: list[str] = []
    output_entries: list = []

    def page_rel(pattern: str):
        if not docs.is_dir():
            return []
        return sorted(
            str(path.relative_to(pack)).replace("\\", "/")
            for path in docs.glob(pattern)
            if path.is_file()
        )

    # standards: data/standards.json ↔ docs/standards/*.html
    standards, standards_error = _load_json(data / "standards.json")
    if standards is None:
        families.append(
            _absent_family(
                "standards",
                "Standards artefacts",
                "data/standards.json ↔ docs/standards/*.html",
                f"the standards record is absent: {standards_error}",
            )
        )
    else:
        artefacts = _list(_dict(standards).get("artefacts"))
        family, dead, _orphans = _family(
            "standards",
            "Standards artefacts",
            "data/standards.json ↔ docs/standards/*.html",
            artefacts,
            lambda row: _dict(_dict(row).get("document")).get("path"),
            page_rel("standards/*.html"),
        )
        families.append(family)
        dead_all.extend(dead)

    # outputs: the published-output index ↔ docs/output-*.html
    outputs, outputs_error = _js_assignment(docs / "outputs.js", "window.CONVEYOR_OUTPUTS")
    if outputs is None:
        families.append(
            _absent_family(
                "outputs",
                "Platform outputs",
                "docs/outputs.js ↔ docs/output-*.html",
                f"the published-output index is absent: {outputs_error}",
            )
        )
    else:
        output_entries = _list(_dict(outputs).get("outputs"))
        family, dead, _orphans = _family(
            "outputs",
            "Platform outputs",
            "docs/outputs.js ↔ docs/output-*.html",
            output_entries,
            lambda row: _dict(row).get("path"),
            page_rel("output-*.html"),
        )
        families.append(family)
        dead_all.extend(dead)

    # documents: the tracked-document index ↔ its pages
    documents, documents_error = _js_assignment(docs / "documents.js", "window.CONVEYOR_DOCUMENTS")
    if documents is None:
        families.append(
            _absent_family(
                "documents",
                "Tracked documents",
                "docs/documents.js ↔ docs/**",
                f"the tracked-document index is absent: {documents_error}",
            )
        )
    else:
        entries = _list(_dict(documents).get("documents"))
        # A tracked-document entry names its page; the family's page set is the entries that
        # exist on disk, so `pages` is the reachable half of the index and `orphans` is zero
        # by construction (the index is the only door to a tracked page).
        on_disk = [
            _normalise_pack_path(_dict(row).get("path"))
            for row in entries
            if _dict(row).get("path")
            and (pack / _normalise_pack_path(_dict(row).get("path"))).is_file()
        ]
        family, dead, _orphans = _family(
            "documents",
            "Tracked documents",
            "docs/documents.js ↔ docs/**",
            entries,
            lambda row: _dict(row).get("path"),
            on_disk,
        )
        families.append(family)
        dead_all.extend(dead)

    totals = []
    for total_id, label, source, relative, list_key, route in (
        ("architecture", "Architecture artefacts", "data/architecture.json", "architecture.json", "artifacts", "#architecture"),
        ("wbs", "WBS nodes", "data/msp.json", "msp.json", "wbs_nodes", "#plan"),
        ("cards", "Work cards", "data/work.json", "work.json", "cards", "#execution"),
        ("register", "Register items", "data/msp.json", "msp.json", "register_items", "#standards"),
        ("evidence", "Evidence files", "data/evidence.json", "evidence.json", "files", "#documents"),
    ):
        payload, error = _load_json(data / relative)
        rows = _list(_dict(payload).get(list_key))
        if payload is None:
            totals.append(
                {
                    "id": total_id,
                    "label": label,
                    "source": source,
                    "count": None,
                    "state": "not_measured",
                    "reason": error,
                    "route": route,
                }
            )
        else:
            totals.append(
                {
                    "id": total_id,
                    "label": label,
                    "source": source,
                    "count": len(rows),
                    "state": "measured",
                    "reason": None,
                    "route": route,
                }
            )

    duplicates = _content_duplicates(pack, output_entries)
    return {
        "schema": "design-record/v1",
        "generated_at": generated_at,
        "families": families,
        "totals": totals,
        "dead_links": {"count": len(dead_all), "sample": dead_all[:RECORD_SAMPLE]},
        "duplicates": duplicates,
    }


def _parse_ts(value):
    if not isinstance(value, str) or not ISO_RE.match(value.strip()):
        return None
    text = value.strip().replace("Z", "+00:00")
    try:
        return dt.datetime.fromisoformat(text)
    except ValueError:
        return None


def _iso(value):
    return value.astimezone(dt.timezone.utc).isoformat().replace("+00:00", "Z")


def _age_seconds(later, earlier):
    if later is None or earlier is None:
        return None
    delta = (later - earlier).total_seconds()
    return int(max(delta, 0))


def _scrub(text):
    """Public page: no email, no credential-shaped string."""
    if not isinstance(text, str):
        return text
    return EMAIL_RE.sub("[redacted]", text)


def _list(value):
    return value if isinstance(value, list) else []


def _dict(value):
    return value if isinstance(value, dict) else {}


def _num(value):
    try:
        return int(value)
    except (TypeError, ValueError):
        return None


# ----------------------------------------------------------------- GitHub search


def _http_search(url: str, token: str | None):
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            "User-Agent": "conveyor-design-pack-assessment",
            **({"Authorization": f"Bearer {token}"} if token else {}),
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            return json.loads(response.read().decode("utf-8")), None
    except urllib.error.HTTPError as error:
        return None, f"GitHub HTTP {error.code} for {url.split('?')[0]}"
    except (urllib.error.URLError, OSError, ValueError) as error:
        return None, f"GitHub request failed: {error}"


def _search(repo: str, query: str, token: str | None, cap: int, fixture=None):
    """A bounded search. Returns {state,total,items,sampled,reason}."""
    if fixture is not None:
        total = _num(fixture.get("total"))
        items = [row for row in _list(fixture.get("items")) if isinstance(row, dict)]
        return {
            "state": "measured",
            "total": total if total is not None else len(items),
            "items": items[:cap],
            "sampled": min(len(items), cap),
            "reason": None,
        }
    if not token:
        return {
            "state": "not_measured",
            "total": None,
            "items": [],
            "sampled": 0,
            "reason": "no GH_TOKEN/GITHUB_TOKEN in the publish environment",
        }
    collected: list[dict] = []
    total = None
    page = 1
    while len(collected) < cap and page <= 5:
        params = urllib.parse.urlencode(
            {"q": query, "per_page": 100, "page": page, "sort": "updated", "order": "desc"}
        )
        payload, error = _http_search(
            f"https://api.github.com/search/issues?{params}", token
        )
        if payload is None:
            return {
                "state": "not_measured",
                "total": total,
                "items": collected,
                "sampled": len(collected),
                "reason": error,
            }
        if total is None:
            total = _num(payload.get("total_count"))
        items = [row for row in _list(payload.get("items")) if isinstance(row, dict)]
        if not items:
            break
        collected.extend(items)
        page += 1
    return {
        "state": "measured",
        "total": total if total is not None else len(collected),
        "items": collected[:cap],
        "sampled": min(len(collected), cap),
        "reason": None,
    }


def _github_facts(repo: str, token: str | None, fixtures):
    if fixtures is not None:
        open_fixture = fixtures.get("open_units")
        closed_fixture = fixtures.get("closed_units")
        merged_fixture = fixtures.get("merged_prs")
    else:
        open_fixture = closed_fixture = merged_fixture = None
    return {
        "open_units": _search(
            repo, f"repo:{repo} label:unit state:open", token, CAP_OPEN_UNITS, open_fixture
        ),
        "closed_units": _search(
            repo,
            f"repo:{repo} label:unit state:closed",
            token,
            CAP_CLOSED_UNITS,
            closed_fixture,
        ),
        "merged_prs": _search(
            repo,
            f"repo:{repo} type:pr is:merged",
            token,
            CAP_MERGED_PRS,
            merged_fixture,
        ),
    }


# ------------------------------------------------------------------ the record


def _pr_tier(rows, merged_by_unit):
    merged = 0
    unproven = 0
    for unit in rows:
        number = _num(unit.get("number"))
        if number is not None and merged_by_unit.get(number):
            merged += 1
        else:
            unproven += 1
    return merged, unproven


def _project_activity(snapshot):
    work = _dict(snapshot.get("work"))
    boards = {row.get("id"): row.get("project_id") for row in _list(work.get("boards"))}
    cards_by_project: set[str] = set()
    for card in _list(work.get("cards")):
        project = boards.get(card.get("board_id"))
        if project:
            cards_by_project.add(project)
    runs_by_project: set[str] = set()
    for run in _list(work.get("runs")):
        if run.get("project_id"):
            runs_by_project.add(run.get("project_id"))
    activity = {
        row.get("project_id")
        for row in _list(work.get("project_activity"))
        if row.get("project_id")
    }
    return activity | cards_by_project | runs_by_project


def _documented_only(snapshot):
    programme = _dict(snapshot.get("programme"))
    projects = [row for row in _list(programme.get("projects")) if isinstance(row, dict)]
    observed = _project_activity(snapshot)
    count = 0
    for project in projects:
        if project.get("id") in observed:
            continue
        meta = _dict(project.get("meta"))
        linked = _list(meta.get("issues")) or _list(meta.get("wbs_issues"))
        if linked:
            continue
        count += 1
    return count


def _has_date_key(value, depth=0):
    if depth > 4:
        return False
    if isinstance(value, dict):
        for key, child in value.items():
            if isinstance(key, str) and DATE_KEY_RE.search(key):
                if child not in (None, "", [], {}):
                    return True
            if _has_date_key(child, depth + 1):
                return True
    elif isinstance(value, list):
        return any(_has_date_key(child, depth + 1) for child in value[:5])
    return False


KANBAN_NOTE = (
    "kanban: work is done when it is done — effort, sequencing and parallel width "
    "are the plan; dates are not required"
)


def _kanban_effort(msp):
    """WBS effort: sized nodes and points. Zeros are real; absence is not measured."""
    raw = msp.get("wbs_nodes")
    if not isinstance(raw, list):
        return {"state": "not_measured", "reason": "msp.wbs_nodes is absent"}
    well_formed = [node for node in raw if isinstance(node, dict)]
    sized = []
    for node in well_formed:
        size = _num(node.get("job_size"))
        if size is not None and size > 0:
            sized.append((node, size))
    points = sum(size for _, size in sized)
    open_points = sum(size for node, size in sized if node.get("status") != "accepted")
    return {
        "state": "measured",
        "nodes": len(well_formed),
        "sized": len(sized),
        "unsized": len(well_formed) - len(sized),
        "unreadable": len(raw) - len(well_formed),
        "points": points,
        "open_points": open_points,
    }


def _kanban_graph(msp):
    """(project-key edge pairs, None) or (None, reason). Edges are from → to."""
    dependencies = _dict(msp.get("dependencies"))
    edges = dependencies.get("edges")
    if not isinstance(edges, list):
        return None, "msp.dependencies.edges is absent"
    pairs = []
    malformed = 0
    for edge in edges:
        if not isinstance(edge, dict):
            malformed += 1
            continue
        source, target = edge.get("from"), edge.get("to")
        if isinstance(source, str) and source and isinstance(target, str) and target:
            pairs.append((source, target))
        else:
            malformed += 1
    if malformed:
        noun = "edge" if malformed == 1 else "edges"
        return None, (
            f"msp.dependencies.edges carries {malformed} malformed {noun}: "
            "from and to must be non-empty strings; no chain or width is computed"
        )
    return pairs, None


def _kanban_sequence(pairs):
    """The longest dependency chain in edges over project keys; cycles are guarded."""
    nodes = set()
    successors = {}
    for source, target in pairs:
        nodes.update((source, target))
        successors.setdefault(source, []).append(target)
    for targets in successors.values():
        targets.sort()
    WHITE, GREY, BLACK = 0, 1, 2
    color = {node: WHITE for node in nodes}
    span = {}
    following = {}
    cycle = False

    def visit(node):
        nonlocal cycle
        color[node] = GREY
        best, best_next = 0, None
        for target in successors.get(node, []):
            if color.get(target) == GREY:
                cycle = True
                continue
            if color.get(target) == WHITE:
                visit(target)
            candidate = span.get(target, 0) + 1
            if candidate > best:
                best, best_next = candidate, target
        color[node] = BLACK
        span[node] = best
        following[node] = best_next

    for node in sorted(nodes):
        if color[node] == WHITE:
            visit(node)
    base = {"state": "measured", "edges": len(pairs), "projects": len(nodes)}
    if cycle:
        base.update(
            {
                "cycle": True,
                "chain_length": None,
                "chain": [],
                "reason": (
                    "the dependency graph carries a cycle; no longest chain is computed"
                ),
            }
        )
        return base
    chain_length = max(span.values(), default=0)
    chain = []
    if chain_length:
        start = min(node for node in nodes if span[node] == chain_length)
        while start is not None:
            chain.append(start)
            start = following.get(start)
    base.update({"cycle": False, "chain_length": chain_length, "chain": chain})
    return base


def _kanban_parallel(pairs):
    """The widest parallel layer and the number of layers (longest path from a root)."""
    nodes = set()
    successors = {}
    predecessors = {}
    for source, target in pairs:
        nodes.update((source, target))
        successors.setdefault(source, set()).add(target)
        predecessors.setdefault(target, set()).add(source)
    level = {node: 1 for node in nodes}
    pending = {node: len(predecessors.get(node, ())) for node in nodes}
    queue = sorted(node for node in nodes if pending[node] == 0)
    layers = {}
    placed = 0
    while queue:
        node = queue.pop(0)
        placed += 1
        layers[level[node]] = layers.get(level[node], 0) + 1
        for target in sorted(successors.get(node, ())):
            level[target] = max(level[target], level[node] + 1)
            pending[target] -= 1
            if pending[target] == 0:
                queue.append(target)
    projects = len(nodes)
    if placed < projects:
        return {
            "state": "measured",
            "cycle": True,
            "projects": projects,
            "width": None,
            "depth": None,
            "reason": (
                "the dependency graph carries a cycle; no parallel width is computed"
            ),
        }
    return {
        "state": "measured",
        "cycle": False,
        "projects": projects,
        "width": max(layers.values(), default=0),
        "depth": max(layers, default=0),
    }


def _measure_kanban(msp):
    if not msp:
        reason = "snapshot.msp is absent"
        return {
            "state": "not_measured",
            "reason": reason,
            "effort": {"state": "not_measured", "reason": reason},
            "sequence": {"state": "not_measured", "reason": reason},
            "parallel": {"state": "not_measured", "reason": reason},
            "note": KANBAN_NOTE,
        }
    pairs, graph_reason = _kanban_graph(msp)
    if pairs is None:
        sequence = {"state": "not_measured", "reason": graph_reason}
        parallel = {"state": "not_measured", "reason": graph_reason}
    else:
        sequence = _kanban_sequence(pairs)
        parallel = _kanban_parallel(pairs)
    return {
        "state": "measured",
        "effort": _kanban_effort(msp),
        "sequence": sequence,
        "parallel": parallel,
        "note": KANBAN_NOTE,
    }


def _kanban_flag_value(kanban):
    kanban = _dict(kanban)
    if kanban.get("state") != "measured":
        reason = kanban.get("reason") or "the record carries no kanban plan block"
        return f"NOT MEASURED: {reason}"
    effort = _dict(kanban.get("effort"))
    sequence = _dict(kanban.get("sequence"))
    parallel = _dict(kanban.get("parallel"))
    if effort.get("state") == "measured":
        effort_text = (
            f"{effort.get('sized')} of {effort.get('nodes')} WBS nodes sized "
            f"({effort.get('points')} pts)"
        )
    else:
        effort_text = f"effort NOT MEASURED: {effort.get('reason')}"
    if sequence.get("state") == "measured" and sequence.get("chain_length") is not None:
        sequence_text = f"longest chain {sequence.get('chain_length')}"
    else:
        sequence_text = f"longest chain NOT MEASURED: {sequence.get('reason')}"
    if parallel.get("state") == "measured" and parallel.get("width") is not None:
        parallel_text = f"widest layer {parallel.get('width')}"
    else:
        parallel_text = f"widest layer NOT MEASURED: {parallel.get('reason')}"
    return f"{effort_text} · {sequence_text} · {parallel_text}"


def _measure_plan(snapshot):
    msp = _dict(snapshot.get("msp"))
    programme = _dict(snapshot.get("programme"))
    planned = 0
    for project in _list(programme.get("projects")):
        meta = _dict(project.get("meta"))
        if meta.get("plan_start") or meta.get("plan_end"):
            planned += 1
    for cadence in _list(msp.get("cadences")):
        if cadence.get("starts_on") or cadence.get("ends_on"):
            planned += 1
    schedule_rows = [
        row for row in _list(msp.get("project_baselines")) if row.get("kind") == "schedule"
    ]
    dated_baselines = sum(1 for row in schedule_rows if _has_date_key(row.get("snapshot")))
    planned += dated_baselines
    return {
        "baseline": planned > 0,
        "planned_rows": planned,
        "schedule_baseline_rows": len(schedule_rows),
        "dated_baselines": dated_baselines,
        "kanban": _measure_kanban(msp),
        "note": (
            "No project or tranche planned start/end exists in the pack"
            if planned == 0
            else "planned dates exist in the pack"
        ),
    }


def _verified_units(snapshot):
    delivery = _dict(snapshot.get("delivery"))
    units = [row for row in _list(delivery.get("units")) if isinstance(row, dict)]
    complete = 0
    for unit in units:
        closure = _dict(unit.get("closure"))
        live = _dict(closure.get("live_check"))
        if (
            closure.get("ci_verdict") == "green"
            and closure.get("merge_sha")
            and closure.get("deployed_digest")
            and live.get("ok") is True
        ):
            complete += 1
    return units, complete


# -------------------------------------------------------------------- assemble


def _unit_row(unit: dict, tier: str, prs: list[dict]):
    number = _num(unit.get("number"))
    url = unit.get("html_url") or (
        f"https://github.com/{REPO}/issues/{number}" if number is not None else None
    )
    labels = [
        label.get("name")
        for label in _list(unit.get("labels"))
        if isinstance(label, dict) and label.get("name")
    ]
    return {
        "number": number,
        "title": _scrub(unit.get("title") or ""),
        "state": unit.get("state") or "unknown",
        "created_at": unit.get("created_at"),
        "updated_at": unit.get("updated_at"),
        "closed_at": unit.get("closed_at"),
        "labels": labels,
        "tier": tier,
        "prs": prs,
        "evidence": [value for value in [url] if value],
    }


def assess(pack: Path, repo: str, token: str | None, fixtures=None, no_github=False):
    snapshot, snapshot_error = _load_snapshot(pack)
    control, control_error = _load_json(pack / "docs" / "control.json")
    snapshot = snapshot or {}
    control = control or {}

    github = (
        {
            "open_units": {
                "state": "not_measured",
                "total": None,
                "items": [],
                "sampled": 0,
                "reason": "--no-github",
            },
            "closed_units": {
                "state": "not_measured",
                "total": None,
                "items": [],
                "sampled": 0,
                "reason": "--no-github",
            },
            "merged_prs": {
                "state": "not_measured",
                "total": None,
                "items": [],
                "sampled": 0,
                "reason": "--no-github",
            },
        }
        if no_github
        else _github_facts(repo, token, fixtures)
    )

    snapshot_at = _parse_ts(snapshot.get("generated_at"))
    control_at = _parse_ts(control.get("measured_at"))
    assessment_at = control_at or snapshot_at
    generated_at = _iso(assessment_at) if assessment_at else None

    merged_by_unit: dict[int, list[dict]] = {}
    for pull in github["merged_prs"]["items"]:
        number = _num(pull.get("number"))
        if number is None:
            continue
        merged_at = _dict(pull.get("pull_request")).get("merged_at") or pull.get("closed_at")
        closers = sorted({int(value) for value in CLOSER_RE.findall(pull.get("body") or "")})
        for unit_number in closers:
            merged_by_unit.setdefault(unit_number, []).append(
                {
                    "number": number,
                    "merged_at": merged_at,
                    "url": pull.get("html_url")
                    or f"https://github.com/{repo}/pull/{number}",
                }
            )
    for rows in merged_by_unit.values():
        rows.sort(key=lambda row: row["number"])

    open_rows = github["open_units"]["items"]
    closed_rows = github["closed_units"]["items"]
    merged_count, unproven_count = _pr_tier(closed_rows, merged_by_unit)

    claim_numbers = {
        number
        for number in (
            _num(row.get("issue"))
            for row in _list(_dict(control.get("claims")).get("branches"))
        )
        if number is not None
    }
    open_pr_units: set[int] = set()
    open_prs_by_unit: dict[int, list[dict]] = {}
    for pull in _list(control.get("pull_requests")):
        head = pull.get("head")
        ref = head.get("ref") if isinstance(head, dict) else head
        match = HEAD_UNIT_RE.search(ref or "")
        if not match:
            continue
        number = int(match.group(1))
        pull_number = _num(pull.get("number"))
        open_pr_units.add(number)
        open_prs_by_unit.setdefault(number, []).append(
            {
                "number": pull_number,
                "state": "open",
                "merged_at": None,
                "url": f"https://github.com/{repo}/pull/{pull_number}",
            }
        )

    blocked_numbers = {
        _num(row.get("number"))
        for row in _list(_dict(control.get("units")).get("items"))
        if row.get("status") == "status:blocked"
    }

    units: list[dict] = []
    open_counts = {"active": 0, "claimed_only": 0, "blocked": 0}
    for row in open_rows:
        number = _num(row.get("number"))
        labels = [
            label.get("name") for label in _list(row.get("labels")) if isinstance(label, dict)
        ]
        if number in blocked_numbers or "status:blocked" in labels:
            tier = "blocked"
        elif number in open_pr_units:
            tier = "active"
        elif number in claim_numbers:
            tier = "claimed_only"
        else:
            tier = "active"
        open_counts[tier] += 1
        units.append(_unit_row(row, tier, open_prs_by_unit.get(number, [])))
    for row in closed_rows:
        number = _num(row.get("number"))
        prs = merged_by_unit.get(number, [])
        units.append(_unit_row(row, "merged" if prs else "closed_unproven", prs))
    if not open_rows:
        # The GitHub read is unavailable; the control snapshot still names the open
        # units (without dates). They are rows, not a substitute for the dates.
        for item in _list(_dict(control.get("units")).get("items")):
            number = _num(item.get("number"))
            status = item.get("status")
            if status == "status:blocked":
                tier = "blocked"
            elif number in open_pr_units:
                tier = "active"
            elif number in claim_numbers:
                tier = "claimed_only"
            else:
                tier = "active"
            units.append(
                {
                    "number": number,
                    "title": _scrub(item.get("title") or ""),
                    "state": "open",
                    "created_at": None,
                    "updated_at": None,
                    "closed_at": None,
                    "labels": _list(item.get("labels")),
                    "tier": tier,
                    "prs": open_prs_by_unit.get(number, []),
                    "evidence": [
                        f"https://github.com/{repo}/issues/{number}"
                    ]
                    if number is not None
                    else [],
                }
            )
    units.sort(key=lambda row: (row.get("number") is None, -(row.get("number") or 0)))
    units = units[: CAP_OPEN_UNITS + CAP_CLOSED_UNITS]

    delivery_units, verified_count = _verified_units(snapshot)
    documented_only = _documented_only(snapshot)
    plan = _measure_plan(snapshot)

    open_measured = github["open_units"]
    closed_measured = github["closed_units"]
    merged_measured = github["merged_prs"]

    control_units = _dict(control.get("units"))
    control_wip = _dict(control.get("wip"))
    control_checks = _dict(control.get("check_counts"))
    merge_latency = _dict(control.get("merge_latency"))
    portfolio_progress = _dict(_dict(_dict(snapshot.get("work")).get("progress")).get("portfolio"))
    scenarios = _dict(portfolio_progress.get("scenarios"))

    reasons = []
    if snapshot_error:
        reasons.append(f"pack: {snapshot_error}")
    if control_error:
        reasons.append(f"control: {control_error}")
    for name, block in (
        ("open units", open_measured),
        ("closed units", closed_measured),
        ("merged PRs", merged_measured),
    ):
        if block.get("state") != "measured" and block.get("reason"):
            reasons.append(f"{name}: {block['reason']}")

    if open_measured.get("state") == "measured":
        active_count = open_counts["active"]
        claimed_count = open_counts["claimed_only"]
        blocked_count = open_counts["blocked"]
        open_state = "measured"
        open_reason = None
    else:
        blocked_count = len(blocked_numbers)
        claimed_count = len(claim_numbers - open_pr_units)
        open_total = _num(control_units.get("open"))
        active_count = (
            max(open_total - blocked_count - claimed_count, 0)
            if open_total is not None
            else None
        )
        open_state = "measured" if open_total is not None else "not_measured"
        open_reason = open_measured.get("reason") or control_error

    tiers = {
        "verified": {
            "count": verified_count if delivery_units else 0,
            "state": "measured" if delivery_units else "not_measured",
            "reason": None
            if delivery_units
            else "delivery.units is empty: the record carries no unit closure rows",
            "note": f"{len(delivery_units)} unit closure row(s) in the snapshot",
        },
        "merged": {
            "count": merged_count if merged_measured.get("state") == "measured" else None,
            "unproven": unproven_count
            if merged_measured.get("state") == "measured"
            else None,
            "sampled": closed_measured.get("sampled"),
            "total": closed_measured.get("total"),
            "state": "measured"
            if merged_measured.get("state") == "measured"
            and closed_measured.get("state") == "measured"
            else "not_measured",
            "reason": merged_measured.get("reason") or closed_measured.get("reason"),
        },
        "active": {
            "count": active_count,
            "state": open_state,
            "reason": open_reason,
        },
        "claimed_only": {
            "count": claimed_count,
            "state": open_state,
            "reason": open_reason,
        },
        "documented_only": {
            "count": documented_only,
            "state": "measured" if snapshot else "not_measured",
            "reason": snapshot_error,
        },
        "blocked": {
            "count": blocked_count,
            "state": open_state,
            "reason": open_reason,
        },
        "not_measured": {"reasons": reasons},
    }

    # #2372: the record's own coverage — the families the site indexes against the pages the
    # pack actually carries. Measured from the materialised pack only, so it names the drift the
    # served halves can develop between publishes.
    record = _measure_record(pack)

    flags: list[dict] = []
    if control_wip:
        flags.append(
            {
                "id": "over_cap",
                "label": "WIP over cap",
                "value": f"{control_wip.get('active_lanes')} lanes vs cap {control_wip.get('cap')}",
                "tone": "bad" if control_wip.get("over_cap") else "ok",
                "source": "control.wip",
            }
        )
        flags.append(
            {
                "id": "failing_prs",
                "label": "Failing PRs / checks",
                "value": f"{control_wip.get('failing_pull_requests')} PRs; {control_checks.get('failure')} failing checks",
                "tone": "bad"
                if (control_wip.get("failing_pull_requests") or control_checks.get("failure"))
                else "ok",
                "source": "control.wip + control.check_counts",
            }
        )
    if open_measured.get("state") == "measured" and _num(control_wip.get("open_units")) is not None:
        control_open = _num(control_wip.get("open_units"))
        github_open = open_measured.get("total")
        if github_open is not None and github_open != control_open:
            flags.append(
                {
                    "id": "unit_disagreement",
                    "label": "Open units disagree",
                    "value": f"control {control_open} vs GitHub {github_open}",
                    "tone": "warn",
                    "source": "control.wip vs GitHub search",
                }
            )
    flags.append(
        {
            "id": "closure_blind",
            "label": "Unit closure evidence",
            "value": (
                f"delivery.units = 0; {closed_measured.get('total')} closed units"
                if closed_measured.get("state") == "measured"
                else "delivery.units = 0; closed-unit total not measured"
            ),
            "tone": "bad" if not delivery_units else "ok",
            "source": "snapshot.delivery.units",
        }
    )
    if scenarios.get("total") is not None:
        flags.append(
            {
                "id": "scenarios",
                "label": "Portfolio scenarios evidenced",
                "value": f"{scenarios.get('evidenced')} / {scenarios.get('total')}",
                "tone": "bad"
                if _num(scenarios.get("evidenced")) is not None
                and _num(scenarios.get("total")) is not None
                and scenarios.get("evidenced") < scenarios.get("total")
                else "ok",
                "source": "snapshot.work.progress.portfolio",
            }
        )
    flags.append(
        {
            "id": "no_baseline",
            "label": "Plan model (kanban)",
            "value": _kanban_flag_value(plan.get("kanban")),
            "tone": "info",
            "source": "snapshot.programme + snapshot.msp",
        }
    )
    if snapshot_at and control_at:
        skew = _age_seconds(control_at, snapshot_at)
        flags.append(
            {
                "id": "clock_skew",
                "label": "Snapshot / control clocks",
                "value": f"{skew // 3600} h {(skew % 3600) // 60} m apart"
                if skew is not None
                else "not measured",
                "tone": "warn" if skew is not None and skew > 86400 else "ok",
                "source": "snapshot.generated_at vs control.measured_at",
            }
        )
    if merge_latency.get("median_open_to_merge_seconds") is not None:
        flags.append(
            {
                "id": "merge_latency",
                "label": "Merge latency (median)",
                "value": f"{merge_latency.get('median_open_to_merge_seconds')} s "
                f"(n={merge_latency.get('sample_size')})",
                "tone": "info",
                "source": "control.merge_latency",
            }
        )
    record_dead = record.get("dead_links", {}).get("count") or 0
    if record_dead:
        flags.append(
            {
                "id": "record_dead_links",
                "label": "Record / page drift",
                "value": f"{record_dead} indexed row(s) name no published page",
                "tone": "bad",
                "source": "data indexes vs docs pages",
            }
        )
    duplicates = _dict(record.get("duplicates"))
    if _num(duplicates.get("content_groups")):
        flags.append(
            {
                "id": "record_duplicates",
                "label": "Duplicate output pages",
                "value": f"{duplicates.get('content_groups')} content-identical group(s)",
                "tone": "warn",
                "source": "published output pages",
            }
        )
    elif _num(duplicates.get("shared_titles")):
        flags.append(
            {
                "id": "record_duplicates",
                "label": "Shared output titles",
                "value": f"{duplicates.get('shared_titles')} title(s) shared by >1 output row",
                "tone": "info",
                "source": "docs/outputs.js",
            }
        )

    return {
        "schema": SCHEMA,
        "generated_at": generated_at,
        "source_sha": control.get("source_sha") or snapshot.get("git_sha"),
        "clocks": {
            "assessment": generated_at,
            "snapshot": {
                "generated_at": snapshot.get("generated_at"),
                "git_sha": snapshot.get("git_sha"),
                "age_seconds": _age_seconds(assessment_at, snapshot_at),
            },
            "control": {
                "measured_at": control.get("measured_at"),
                "source_sha": control.get("source_sha"),
                "stale_after_seconds": control.get("stale_after_seconds"),
                "age_seconds": 0 if control_at and assessment_at else None,
            },
            "skew_seconds": _age_seconds(control_at, snapshot_at)
            if control_at and snapshot_at
            else None,
        },
        "window": {
            "open_units_sampled": open_measured.get("sampled"),
            "open_units_total": open_measured.get("total"),
            "closed_units_sampled": closed_measured.get("sampled"),
            "closed_units_total": closed_measured.get("total"),
            "merged_prs_sampled": merged_measured.get("sampled"),
            "merged_prs_total": merged_measured.get("total"),
            "note": "rows are capped; totals are the search API's total_count",
        },
        "tiers": tiers,
        "units": units,
        "flags": flags,
        "plan": plan,
        "record": record,
        "sources": {
            "snapshot": "data/snapshot.js",
            "control": "docs/control.json",
            "record": "data/*.json + docs indexes and pages",
            "github": merged_measured.get("state") or "not_measured",
        },
    }


# ------------------------------------------------------------------------ main


def _dump(data, out: Path):
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(
        json.dumps(data, indent=1, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def _pin_manifest(out: Path) -> None:
    """Add or re-pin this file's entry in the design-snapshot manifest.

    `repin-manifest.py` never adds an entry, by design; a new data file must arrive
    with its own pin or `check-data.cjs` refuses it as unlisted.
    """
    data_dir = out.parent
    manifest_path = data_dir / "manifest.json"
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"design-pack-assessment: no manifest at {manifest_path}")
    except ValueError as error:
        raise SystemExit(f"design-pack-assessment: manifest does not parse: {error}")
    entries = manifest.get("files")
    if not isinstance(entries, list):
        raise SystemExit("design-pack-assessment: manifest.files is not a list")
    raw = out.read_bytes()
    entry = {
        "path": out.name,
        "bytes": len(raw),
        "sha256": hashlib.sha256(raw).hexdigest(),
        "records": 0,
    }
    entries = [row for row in entries if row.get("path") != out.name]
    entries.append(entry)
    entries.sort(key=lambda row: row.get("path") or "")
    manifest["files"] = entries
    manifest_path.write_text(
        json.dumps(manifest, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    print(f"design-pack-assessment: pinned {out.name} in {manifest_path.name}")


def self_test() -> int:
    errors = []
    if _parse_ts("2026-12-10T06:08:15Z") is None:
        errors.append("parse_ts rejects a Z timestamp")
    if _age_seconds(_parse_ts("2026-12-10T07:00:00Z"), _parse_ts("2026-12-10T06:00:00Z")) != 3600:
        errors.append("age_seconds is wrong")
    if CLOSER_RE.findall("Closes #12 and fixes #13") != ["12", "13"]:
        errors.append("closer parsing is wrong")
    if _scrub("a@b.com") != "[redacted]":
        errors.append("email scrub is wrong")
    if not _has_date_key({"plan_start": "2026-01-01"}):
        errors.append("date-key scan misses plan_start")
    if _has_date_key({"note": "no dates"}):
        errors.append("date-key scan invents a date")
    if errors:
        for error in errors:
            print(f"FAIL {error}")
        return 1
    print("ok design-pack-assessment self-test")
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pack", default="docs/design", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--repo", default=REPO)
    parser.add_argument("--fixtures", type=Path)
    parser.add_argument("--no-github", action="store_true")
    parser.add_argument(
        "--pin-manifest",
        action="store_true",
        help="add or re-pin this file's entry in the design-snapshot manifest",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    token = None if args.no_github else (
        os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    )
    if args.fixtures:
        snapshot_fixture, error = _load_json(args.fixtures / "snapshot.json")
        if error:
            print(f"design-pack-assessment: {error}", file=sys.stderr)
            return 2
        control_fixture, control_error = _load_json(args.fixtures / "control.json")
        if control_error:
            print(f"design-pack-assessment: {control_error}", file=sys.stderr)
            return 2
        github_fixture, github_error = _load_json(args.fixtures / "github.json")
        if github_error:
            print(f"design-pack-assessment: {github_error}", file=sys.stderr)
            return 2
        with tempfile.TemporaryDirectory(prefix="design-pack-assessment-") as name:
            temporary = Path(name)
            (temporary / "data").mkdir(parents=True, exist_ok=True)
            (temporary / "docs").mkdir(parents=True, exist_ok=True)
            (temporary / "data" / "snapshot.js").write_text(
                "window.CONVEYOR_SNAPSHOT = " + json.dumps(snapshot_fixture) + ";\n",
                encoding="utf-8",
            )
            (temporary / "docs" / "control.json").write_text(
                json.dumps(control_fixture) + "\n", encoding="utf-8"
            )
            data = assess(temporary, args.repo, None, github_fixture, False)
    else:
        data = assess(args.pack, args.repo, token, None, args.no_github)
    out = args.out or (args.pack / "data" / "assessment.json")
    _dump(data, out)
    if args.pin_manifest:
        if args.fixtures:
            print(
                "design-pack-assessment: --pin-manifest cannot be used with --fixtures",
                file=sys.stderr,
            )
            return 2
        _pin_manifest(out)
    print(
        f"design-pack-assessment: wrote {out} "
        f"(tiers measured: {sum(1 for value in data['tiers'].values() if isinstance(value, dict) and value.get('state') == 'measured')})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
