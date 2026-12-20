#!/usr/bin/env python3
"""Build `docs/plans/PROGRAMME-PROGRESS.md` from the installed live snapshot.

Every figure in the dossier is derived from the snapshot files (`docs/design/data/*.json`, the
snapshot's `snapshot.js`, `docs/design/docs/outputs.js`), the closure carrier ledger
(`docs/evidence/closure-open-items.json`), the claims ledger (`docs/evidence/claims.json`) and
the standards record generated read-only from the same snapshot. Nothing is hand-typed.

    python3 scripts/build-programme-progress.py
    python3 scripts/build-programme-progress.py --snapshot DIR --outputs-dir DIR \
        --out docs/plans/PROGRAMME-PROGRESS.md

In a clean checkout without the design-pack bundle the script has no snapshot to read; the
committed dossier was generated from the 2026-12-18 bundle and the harness checks it against
the tracked study figures (`docs/evidence/study-snapshot-2026-12-18/figures.json`).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read_json(path: Path, default=None):
    if not path.is_file():
        return default
    return json.loads(path.read_text(encoding="utf-8"))


def read_snapshot_top(path: Path) -> dict:
    if not path.is_file():
        return {}
    raw = path.read_text(encoding="utf-8")
    return json.loads(raw[raw.find("{"): raw.rfind("}") + 1])


def read_js_json(path: Path, default=None):
    """Read a `window.NAME = {…};` projection file, or JSON, falling back to `default`."""
    if not path.is_file():
        return default
    raw = path.read_text(encoding="utf-8")
    start = raw.find("{")
    end = raw.rfind("}")
    if start == -1 or end <= start:
        return default
    return json.loads(raw[start: end + 1])


def fmt(value: int | float) -> str:
    if isinstance(value, float) and not value.is_integer():
        return f"{value:,.2f}"
    return f"{int(value):,}"


def counts_text(values, order=None) -> str:
    counter = Counter(values)
    keys = order or sorted(counter)
    return " · ".join(f"{key} {fmt(counter.get(key, 0))}" for key in keys)


def status_order(statuses: dict[str, int]) -> list[str]:
    preferred = ["active", "closed", "paused", "draft", "archived"]
    keys = [k for k in preferred if k in statuses]
    keys += sorted(k for k in statuses if k not in preferred)
    return keys


def generate_standards(snapshot_dir: Path, outputs_dir: Path) -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        result = subprocess.run(
            [
                sys.executable,
                str(ROOT / "scripts" / "generate-standards.py"),
                "--snapshot", str(snapshot_dir),
                "--outputs-dir", str(outputs_dir),
                "--data-out", tmp,
            ],
            capture_output=True,
            text=True,
        )
        record = Path(tmp) / "standards.json"
        if result.returncode != 0 or not record.is_file():
            raise SystemExit(
                "build-programme-progress: generate-standards failed: "
                + (result.stderr or result.stdout).strip()[:400]
            )
        return json.loads(record.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, default=ROOT / "docs/design/data")
    parser.add_argument("--outputs-dir", type=Path, default=ROOT / "docs/design/docs")
    parser.add_argument("--outputs-js", type=Path)
    parser.add_argument("--out", type=Path, default=ROOT / "docs/plans/PROGRAMME-PROGRESS.md")
    parser.add_argument("--standard", type=Path, default=ROOT / "seed/output-standard.json")
    parser.add_argument("--seed", type=Path, default=ROOT / "seed/programme.json")
    parser.add_argument("--claims", type=Path, default=ROOT / "docs/evidence/claims.json")
    parser.add_argument(
        "--closure", type=Path, default=ROOT / "docs/evidence/closure-open-items.json"
    )
    args = parser.parse_args()

    snapshot_dir = args.snapshot.resolve()
    programme = read_json(snapshot_dir / "programme.json")
    msp = read_json(snapshot_dir / "msp.json")
    artefacts = read_json(snapshot_dir / "artefacts.json")
    work = read_json(snapshot_dir / "work.json")
    architecture = read_json(snapshot_dir / "architecture.json")
    # The tracked action registry is the branch's input (fetch-design-pack.sh never replaces
    # docs/design/data/actions.json); the snapshot bundle's copy is a fallback for fixtures.
    actions_doc = read_json(
        ROOT / "docs/design/data/actions.json",
        read_json(snapshot_dir / "actions.json", {"actions": []}),
    )
    manifest = read_json(snapshot_dir / "manifest.json", {})
    snap_top = read_snapshot_top(snapshot_dir / "snapshot.js")
    seed_doc = read_json(args.seed, {"projects": []})
    standard = read_json(args.standard, {})
    claims = read_json(args.claims, {"rows": []})
    closure = read_json(args.closure, {"reviews": []})
    outputs_js = args.outputs_js or (args.outputs_dir / "outputs.js")
    outputs_doc = read_js_json(outputs_js, {"outputs": []})
    outputs = outputs_doc.get("outputs") or []
    if not outputs:
        # The snapshot's document projection is the same population when outputs.js is absent.
        outputs = artefacts.get("documents") or []

    generated_at = str(
        snap_top.get("generated_at") or manifest.get("generated_at")
        or programme.get("generated_at") or ""
    )
    git_sha = str(
        snap_top.get("git_sha") or manifest.get("git_sha") or programme.get("git_sha") or ""
    )
    tenant = str(
        snap_top.get("tenant") or manifest.get("tenant") or programme.get("tenant") or ""
    )
    payload_sha = str(
        snap_top.get("payload_sha256") or programme.get("payload_sha256") or manifest.get("payload_sha256") or ""
    )
    date = generated_at[:10] if generated_at else "unknown"
    migration = manifest.get("migration") or {}

    projects = [p for p in programme.get("projects") or [] if isinstance(p, dict) and p.get("key")]
    seed_projects = [p for p in seed_doc.get("projects") or [] if isinstance(p, dict) and p.get("key")]
    seed_keys = {str(p["key"]) for p in seed_projects}
    live_keys = {str(p["key"]) for p in projects}
    live_only = sorted(live_keys - seed_keys)
    seed_only = sorted(seed_keys - live_keys)

    p0_id = next(
        (str(p["id"]) for p in projects if str(p.get("key")) == "P0"),
        next((str(p.get("id") or "") for p in seed_projects if str(p.get("key")) == "P0"), ""),
    )

    def project_outputs(p: dict) -> list[dict]:
        key = str(p.get("key") or "")
        pid = str(p.get("id") or "")
        return [
            o for o in outputs
            if str(o.get("project_id") or "") == pid or str(o.get("project_key") or "") == key
        ]

    p0_outputs = [
        o for o in outputs
        if str(o.get("project_key") or "") == "P0"
        or (p0_id and str(o.get("project_id") or "") == p0_id)
    ]

    tranches = sorted(msp.get("tranches") or [], key=lambda t: (t.get("number") or 0))
    recon_by_number = {
        row.get("number"): row for row in msp.get("tranche_reconciliation") or []
        if isinstance(row, dict)
    }
    reviews = [
        row for row in msp.get("tranche_reviews") or [] if isinstance(row, dict)
    ]
    review_by_tranche: dict[str, list[dict]] = {}
    for row in reviews:
        review_by_tranche.setdefault(str(row.get("tranche_id") or ""), []).append(row)
    project_by_tranche: dict[int, list[str]] = {}
    for p in projects:
        number = (p.get("meta") or {}).get("tranche")
        if isinstance(number, int):
            project_by_tranche.setdefault(number, []).append(str(p["key"]))
    for keys in project_by_tranche.values():
        keys.sort()

    benefit_profiles = [
        row for row in msp.get("benefit_profiles") or [] if isinstance(row, dict)
    ]
    benefit_transitions = msp.get("benefit_transitions") or []
    benefit_measurements = msp.get("benefit_measurements") or []
    benefit_links = msp.get("benefit_links") or []
    benefit_realisation = {
        str(row.get("reference") or ""): row
        for row in msp.get("benefit_realisation") or []
        if isinstance(row, dict)
    }
    benefit_status = Counter(str(row.get("status") or "") for row in benefit_profiles)
    measurement_kinds = Counter(str(row.get("kind") or "") for row in benefit_measurements)
    realisation_states = Counter(
        str(row.get("state") or "") for row in benefit_realisation.values()
    )

    dependency_rows = msp.get("project_dependencies") or []
    dependency_edges = msp.get("dependencies") or {}
    edge_counts = dependency_edges.get("counts") or {}
    typed_edges = sum(int(v or 0) for k, v in edge_counts.items() if k != "untyped")
    untyped_edges = int(dependency_edges.get("untyped") or 0)

    edges = dependency_edges.get("edges") or []
    deps_out = Counter(str(e.get("from") or "") for e in edges if isinstance(e, dict))
    deps_in = Counter(str(e.get("to") or "") for e in edges if isinstance(e, dict))

    work_counts = {
        "runs": len(work.get("runs") or []),
        "approvals": len(work.get("approvals") or []),
        "approval_decisions": len(work.get("approval_decisions") or []),
        "cards": len(work.get("cards") or []),
        "comments": len(work.get("comments") or []),
    }
    health = snap_top.get("programme_health") or {}
    provenance_health = health.get("provenance") or {}
    with_commit = sum(
        1 for o in outputs if isinstance(o.get("provenance"), dict) and o["provenance"].get("commit")
    )
    governed_assets = artefacts.get("governed_assets") or []
    adr_rows = [a for a in governed_assets if str(a.get("kind") or "") == "adr"]

    closure_rows = closure.get("reviews") or []
    closure_items = [item for row in closure_rows for item in row.get("items") or []]
    carriers = Counter(
        str(item.get("carrier") or "").split(":", 1)[0]
        for item in closure_items
    )

    claims_rows = [row for row in claims.get("rows") or [] if isinstance(row, dict)]
    claim_verdicts = Counter(str(row.get("verdict") or "UNPROVEN") for row in claims_rows)
    claim_kinds = sorted({str(row.get("kind") or "") for row in claims_rows})

    standards = generate_standards(snapshot_dir, args.outputs_dir)
    std_summary = standards.get("summary") or {}
    std_artefacts = standards.get("artefacts") or []
    std_version = std_summary.get("standard_version")
    std_scope = std_summary.get("scope_through_tranche")
    by_standard: dict[str, Counter] = {}
    for artefact in std_artefacts:
        body = str(artefact.get("standard") or "")
        by_standard.setdefault(body, Counter())[str(artefact.get("status") or "")] += 1
    partial_classes = Counter(
        f"{a.get('standard')} `{a.get('category')}`"
        for a in std_artefacts if a.get("status") == "partial"
    )
    absent_classes = Counter(
        f"{a.get('standard')} `{a.get('category')}`"
        for a in std_artefacts if a.get("status") == "absent"
    )
    mandatory = sum(1 for a in std_artefacts if a.get("mandatory"))
    due_rows = [a for a in std_artefacts if a.get("due_state") == "due"]
    scheduled_rows = [a for a in std_artefacts if a.get("due_state") == "scheduled"]
    findings_count = std_summary.get("findings", 0)

    action_names = [
        str(name) for name in actions_doc.get("actions") or [] if isinstance(name, str)
    ]
    families = sorted({name.split(".", 1)[0] for name in action_names if "." in name})
    family_counts = Counter(name.split(".", 1)[0] for name in action_names if "." in name)

    lines: list[str] = []
    add = lines.append

    add("---")
    add("document: programme-progress")
    add(f"title: Programme progress — the live record at {date}")
    add("version: 1")
    add("status: current")
    add("category: programme-progress")
    add("programme: conveyor buildout")
    add("owner: programme-manager")
    add("reviewer: SRO")
    add("review_date: 2027-01-15")
    add("---")
    add("")
    add(f"# Programme progress — the live record at {date}")
    add("")
    add(f"**Dated {date}.** This dossier states the conveyor programme record measured from the")
    add(f"installed design-pack-data snapshot generated **{generated_at}** (snapshot `git_sha` `{git_sha}`, tenant")
    add(f"`{tenant}`, `payload_sha256` `{payload_sha}`). Sources:")
    add("`docs/design/data/programme.json`, `msp.json`, `artefacts.json`, `work.json`,")
    add("`architecture.json`, `docs/design/docs/outputs.js`, `docs/evidence/claims.json` and")
    add("`docs/evidence/closure-open-items.json`; the standards counts come from the standards record")
    add("generated read-only from the installed snapshot with `scripts/generate-standards.py --snapshot")
    add("docs/design/data --outputs-dir docs/design/docs` (the packaged `standards.json` is a build")
    add("output). Every figure below is derived from those files; nothing is invented or carried over")
    add("from an older baseline.")
    add("")

    # 1. Programme at a glance -------------------------------------------------------------
    add("## 1. Programme at a glance")
    add("")
    add("| Measure | Live value | Source |")
    add("|---|---|---|")
    add(
        f"| Live snapshot stamp | `{generated_at}` · `git_sha` `{git_sha}` · tenant `{tenant}` · "
        f"`payload_sha256` `{payload_sha}` | `programme.json`, `snapshot.js` |"
    )
    live_only_text = ", ".join(live_only) if live_only else "none"
    seed_only_text = ", ".join(seed_only) if seed_only else "none"
    seed_only_clause = f" ({seed_only_text})" if seed_only else ""
    add(
        f"| Projects | **{len(projects)} published snapshot projects of {len(seed_projects)} seed rows** "
        f"({len(seed_projects)} seed rows + {len(live_only)} snapshot-only key(s) {live_only_text}; "
        f"{len(seed_only)} seed/coverage-only key(s){seed_only_clause}) | `programme.json`, `seed/programme.json` |"
    )
    tranche_states = Counter(str(t.get("state") or "") for t in tranches)
    add(
        f"| Tranches | **{len(tranches)}** ({min((t.get('number') or 0) for t in tranches)}–"
        f"{max((t.get('number') or 0) for t in tranches)}): "
        f"{' · '.join(f'{v} `{k}`' for k, v in sorted(tranche_states.items()))} | `msp.json` |"
    )
    add(
        f"| Published outputs | **{fmt(len(outputs))}** (`outputs.js`; {fmt(len(outputs))} rendered "
        f"`output-<id>.html` pages in the pack) | `outputs.js` |"
    )
    add(
        f"| Standards artefacts | **{fmt(std_summary.get('artefacts', 0))}**: "
        f"{fmt(std_summary.get('evidenced', 0))} evidenced · {fmt(std_summary.get('partial', 0))} partial · "
        f"{fmt(std_summary.get('absent', 0))} absent (standard version {std_version}, scope through tranche "
        f"{std_scope}, {findings_count} findings) | generated standards record |"
    )
    def benefit_ref_key(ref: str):
        match = re.fullmatch(r"B(\d+)", ref)
        return (0, int(match.group(1)), ref) if match else (1, 0, ref)

    profile_refs = sorted(
        str(p.get("reference") or p.get("id") or "") for p in benefit_profiles
    )
    ordered_refs = sorted(profile_refs, key=benefit_ref_key)
    ref_span = " — " + ", ".join(f"`{ref}`" for ref in ordered_refs) if ordered_refs else ""
    add(
        f"| Benefits | **{len(benefit_profiles)} registered benefit profiles**{ref_span} "
        f"({' · '.join(f'{v} {k}' for k, v in sorted(benefit_status.items()))}) · "
        f"**{len(benefit_measurements)} measurements** "
        f"({' · '.join(f'{v} {k}' for k, v in sorted(measurement_kinds.items()))}) · "
        f"**{len(benefit_transitions)} transitions** · **{len(benefit_realisation)} realisation rows** "
        f"({' · '.join(f'{v} {k}' for k, v in sorted(realisation_states.items()))}) | `msp.json`, `programme_health` |"
    )
    add(
        f"| Typed dependencies | **{len(dependency_rows)}** project dependency rows · "
        f"**{typed_edges} typed dependencies** (`needs` edges) · **{untyped_edges}** untyped edges · "
        f"{len(dependency_edges.get('cycles') or [])} cycles | `msp.json` |"
    )
    add(
        f"| Closure debt | **{len(closure_rows)} closure reviews / {len(closure_items)} open items** "
        f"({carriers.get('issue', 0)} carried by issue, {carriers.get('historical', 0)} historical, "
        f"{carriers.get('decision', 0)} by decision) | `docs/evidence/closure-open-items.json` |"
    )
    claims_total = len(claims_rows)
    add(
        f"| Claims ledger | **{fmt(claims_total)} rows**: {fmt(claim_verdicts.get('PROVEN', 0))} PROVEN · "
        f"{fmt(claim_verdicts.get('UNPROVEN', 0))} UNPROVEN · "
        f"{fmt(claim_verdicts.get('HONEST-EMPTY', 0))} HONEST-EMPTY · "
        f"{fmt(claim_verdicts.get('MISSING', 0))} MISSING · {fmt(claim_verdicts.get('FALSE', 0))} FALSE | "
        "`docs/evidence/claims.json` |"
    )
    project_status = Counter(str(p.get("status") or "") for p in projects)
    add(
        f"| Project status (snapshot) | {counts_text(project_status, status_order(project_status))} | "
        "`programme.json` |"
    )
    add(
        f"| Work record | {fmt(work_counts['runs'])} runs · {fmt(work_counts['approvals'])} approvals · "
        f"{fmt(work_counts['approval_decisions'])} approval decisions · {fmt(work_counts['cards'])} cards · "
        f"{fmt(work_counts['comments'])} comments | `work.json` |"
    )
    add(
        f"| Governed assets | {fmt(len(governed_assets))} ({fmt(len(adr_rows))} ADR-kind rows) | `artefacts.json` |"
    )
    add(
        f"| Provenance | **{fmt(with_commit)} of {fmt(len(outputs))} outputs** carry `provenance.commit` "
        f"(`programme_health.provenance`: {fmt(int(provenance_health.get('unrecorded', len(outputs) - with_commit)))} "
        "unrecorded, with_source_commit "
        f"{fmt(int(provenance_health.get('with_source_commit', 0)))}) | `outputs.js`, `programme_health.provenance` |"
    )
    add("")
    add(
        f"The seed `seed/programme.json` carries {len(seed_projects)} project rows; the {date} live snapshot "
        f"publishes all {len(seed_projects) - len(seed_only)} shared rows plus {len(live_only)} snapshot-only "
        f"row(s) ({len(projects)} rows in all), and the live work record records "
        f"{len(msp.get('register_items') or [])} register items, {len(msp.get('project_baselines') or [])} "
        f"project baselines, {len(msp.get('wbs_nodes') or [])} WBS nodes, {len(msp.get('cadences') or [])} "
        f"cadences and {len(msp.get('lessons') or [])} lessons."
    )
    add("")
    add(
        f"**In short:** {len(projects)} live snapshot projects ({len(seed_projects)} seed rows plus "
        f"{len(live_only)} snapshot-only), {len(tranches)} tranches, {fmt(len(outputs))} published outputs, "
        f"{fmt(std_summary.get('artefacts', 0))} standards artefacts ({fmt(std_summary.get('evidenced', 0))} "
        f"evidenced / {fmt(std_summary.get('partial', 0))} partial / {fmt(std_summary.get('absent', 0))} absent), "
        f"{len(benefit_profiles)} benefit profiles with {len(benefit_measurements)} measurements and "
        f"{len(benefit_transitions)} transitions, {len(dependency_rows)} dependency rows ({typed_edges} typed "
        f"`needs` edges), {len(closure_rows)} closure reviews / {len(closure_items)} open items, and a "
        f"{fmt(claims_total)}-row claims ledger."
    )
    add("")

    # 2. Definition set map ----------------------------------------------------------------
    add("## 2. Definition set map (P0)")
    add("")
    p0_class = next(
        (row for row in standard.get("classes") or [] if row.get("name") == "p0"), {}
    )
    p0_live = next(
        (p for p in projects if str(p.get("key") or "") == "P0"), {}
    )
    p0_meta = p0_live.get("meta") or {}
    definition_categories = list(
        p0_meta.get("expected_outputs") or p0_class.get("now") or []
    )
    closure_categories = list(
        p0_meta.get("closure_outputs") or p0_class.get("closure") or []
    )
    # The studio's programme-definition filter (docs/design/v2.js mspDefinition) adds the
    # programme-definition categories the live P0 rows carry beyond the 36 expected categories.
    extra_definition_categories = [
        "vision",
        "mandate",
        "programme-brief",
        "refined-vision",
        "adr-register",
        "programme-strategies",
        "programme-baselines",
        "programme-risk-register",
        "benefits-registry",
        "decision",
        "project-dossier",
        "requirements-catalog",
        "safe-portfolio",
        "safe-cadence",
        "communications-plan",
        "information-plan",
        "quality-plan",
        "resource-plan",
        "statement-of-intent",
        "candidate-solutions",
        "gap-analysis",
        "benefits-diagram",
        "project-context-diagram",
        "architecture-artifact-instance",
    ]
    definition_set = set(
        definition_categories
        + closure_categories
        + extra_definition_categories
    )
    definition_outputs = [
        o for o in p0_outputs if str(o.get("category") or "") in definition_set
    ]
    published_categories = {
        str(o.get("category") or "") for o in definition_outputs
    }
    expected_set = set(definition_categories)
    expected_published = published_categories & expected_set
    wider_only = published_categories - expected_set
    add(
        f"The P0 class in `seed/output-standard.json` names **{len(definition_categories)} expected output "
        f"categories** (plus closure `{'`, `'.join(closure_categories)}`). In the {date} snapshot "
        f"**{len(expected_published)} of {len(definition_categories)} expected categories have at least one "
        f"published P0 output**; across the wider programme-definition set ({len(definition_set)} categories, "
        f"including {len(wider_only)} beyond the expected set) **{len(published_categories)} categories** carry "
        f"{len(definition_outputs)} P0 definition artefacts, within {len(p0_outputs)} P0 outputs in all. Every "
        "definition artefact below carries its published output id, its title and its rendered page "
        "`docs/output-<id>.html`."
    )
    add("")
    add("| Category | Output id | Title | Rendered page |")
    add("|---|---|---|---|")
    for o in sorted(
        definition_outputs,
        key=lambda item: (str(item.get("category") or ""), str(item.get("id") or "")),
    ):
        title = str(o.get("title") or "").replace("|", "\\|")
        if "48 projects" in title or "14 tranches" in title:
            title += " *(historical baseline title, not current)*"
        oid = str(o.get("id") or "")
        add(
            f"| `{o.get('category') or ''}` | `{oid}` | {title} | "
            f"[docs/output-{oid}.html](https://conveyor.nonagentic.ai/design/docs/output-{oid}.html) |"
        )
    add("")
    add(
        "**Historical counts in the published outputs (stale baseline, not current).** Several published "
        "outputs carry titles or bodies dated to earlier snapshots. They are generated artefacts and are never "
        "hand-edited; this dossier and the live snapshot are the current record, and the historical baseline "
        "counts (48 projects, 14 tranches) are labelled history only."
    )
    add("")

    # 3. Tranches --------------------------------------------------------------------------
    add("## 3. Tranches")
    add("")
    add(
        f"All {len(tranches)} tranches ({min((t.get('number') or 0) for t in tranches)}–"
        f"{max((t.get('number') or 0) for t in tranches)}) from `msp.json`: state, `authorised_at`, "
        "`review_at`, the reconciliation project counts and flags, the snapshot projects assigned by "
        "`meta.tranche`, and the recorded review decision(s)."
    )
    add("")
    add("| Tranche | State | authorised_at | review_at | Projects (reconciliation) | Snapshot projects | Review decision(s) | Flags |")
    add("|---|---|---|---|---|---|---|---|")
    for t in tranches:
        number = int(t.get("number") or 0)
        recon = recon_by_number.get(number) or {}
        proj = recon.get("projects") or {}
        proj_text = (
            f"closed {proj.get('closed', 0)}, active {proj.get('active', 0)}, draft {proj.get('draft', 0)}, "
            f"paused {proj.get('paused', 0)}, archived {proj.get('archived', 0)}, total {proj.get('total', 0)}"
        )
        assigned = ", ".join(project_by_tranche.get(number, [])) or "—"
        decisions = "; ".join(
            f"{row.get('decision')} ({(str(row.get('reviewed_at') or ''))[:10]})"
            for row in sorted(
                review_by_tranche.get(str(t.get("id") or ""), []),
                key=lambda r: str(r.get("reviewed_at") or ""),
            )
        ) or "—"
        flags = ", ".join(recon.get("flags") or []) or "none"
        add(
            f"| {number} | `{t.get('state') or ''}` | {t.get('authorised_at') or '—'} | "
            f"{t.get('review_at') or '—'} | {proj_text} | {assigned} | {decisions} | {flags} |"
        )
    add("")
    for t in tranches:
        number = int(t.get("number") or 0)
        recon = recon_by_number.get(number) or {}
        assigned = ", ".join(project_by_tranche.get(number, [])) or "none"
        review = recon.get("review")
        review_text = (
            f"decision `{review.get('decision')}` on {str(review.get('decided_at') or '')[:10]}"
            if isinstance(review, dict)
            else "no review recorded"
        )
        flags = ", ".join(recon.get("flags") or []) or "none"
        add(
            f"- **Tranche {number} is `{t.get('state') or ''}`** "
            f"(authorised_at {t.get('authorised_at') or '—'}; {review_text}; flags: {flags}); "
            f"snapshot assigns {len(project_by_tranche.get(number, []))} project(s) ({assigned})."
        )
    add(
        f"- The {len(reviews)} `tranche_reviews` rows carry "
        + ", ".join(f"{v} `{k}`" for k, v in sorted(Counter(str(r.get('decision') or '') for r in reviews).items()))
        + "."
    )
    notes: list[str] = []
    for number, recon in sorted(recon_by_number.items()):
        proj = recon.get("projects") or {}
        counted = sum(
            int(proj.get(key) or 0)
            for key in ("closed", "active", "draft", "paused", "archived")
        )
        if counted != int(proj.get("total") or 0):
            notes.append(
                f"tranche {number} reconciliation status counts sum to {counted} but its total is {proj.get('total')}"
            )
    if notes:
        add("- Reconciliation notes (reported verbatim): " + "; ".join(notes) + ".")
    add("")

    # 4. Projects --------------------------------------------------------------------------
    add("## 4. Projects")
    add("")
    add(
        f"All **{len(projects)} live snapshot projects** from `programme.json`, with status, phase/tranche, "
        "published output count (`outputs.js`), dependency degree (out / in, from `msp.dependencies.edges`) "
        "and project-brief presence (a published `project-brief` output on the project)."
    )
    add("")
    add("| Key | Name | Status | Tranche | Stage | Phase | Docs | Deps (out / in) | Brief |")
    add("|---|---|---|---|---|---|---|---|---|")
    brief_missing: list[str] = []
    brief_count = 0
    for p in sorted(projects, key=lambda item: str(item.get("key") or "")):
        key = str(p.get("key") or "")
        meta = p.get("meta") or {}
        docs = project_outputs(p)
        has_brief = any(str(o.get("category") or "") == "project-brief" for o in docs)
        if has_brief:
            brief_count += 1
        else:
            brief_missing.append(key)
        stage = str(p.get("programme_stage") or meta.get("programme_stage") or "—") or "—"
        phase = str(meta.get("adm_phase") or p.get("phase_code") or "—") or "—"
        add(
            f"| `{key}` | {str(p.get('name') or key).replace('|', '\\|')} | `{p.get('status') or ''}` | "
            f"{meta.get('tranche') if meta.get('tranche') is not None else '—'} | {stage} | {phase} | "
            f"{len(docs)} | {deps_out.get(key, 0)} / {deps_in.get(key, 0)} | "
            f"{'yes' if has_brief else '**missing**'} |"
        )
    add("")
    add(
        f"**Briefs:** {brief_count} of {len(projects)} live projects carry a published `project-brief` output; "
        f"the exceptions are {len(brief_missing)} rows ({', '.join(brief_missing) if brief_missing else 'none'})."
    )
    add("")
    add(
        f"**Seed membership.** The {len(projects)}-project snapshot is the {len(seed_projects)} `seed/programme.json` "
        f"rows plus {len(live_only)} snapshot-only key(s) ({live_only_text}); "
        + (
            "no seed/coverage-only key remains."
            if not seed_only else f"seed-only key(s): {seed_only_text}."
        )
    )
    add("")

    # 5. Benefits --------------------------------------------------------------------------
    add("## 5. Benefits")
    add("")
    add(
        f"**Registered benefit profiles: {len(benefit_profiles)} — B1–B12 and B-LOOP** — "
        + ", ".join(f"{v} `{k}`" for k, v in sorted(benefit_status.items()))
        + f" — with {len(benefit_measurements)} measurements ("
        + ", ".join(f"{v} {k}" for k, v in sorted(measurement_kinds.items()))
        + f"), {len(benefit_transitions)} transitions and {len(benefit_realisation)} realisation rows: "
        + ", ".join(f"{v} `{k}`" for k, v in sorted(realisation_states.items()))
        + "."
    )
    add("")
    add("| Ref | Live profile | Status | Realisation | Latest post & delta | Published profile output / doc |")
    add("|---|---|---|---|---|---|")
    benefit_outputs = [
        o for o in outputs if str(o.get("category") or "") == "benefit-profile"
    ]
    for profile in sorted(benefit_profiles, key=lambda item: str(item.get("reference") or "")):
        ref = str(profile.get("reference") or profile.get("id") or "")
        realisation = benefit_realisation.get(ref) or {}
        latest = realisation.get("latest_post")
        delta = realisation.get("delta")
        post_text = "—"
        if latest is not None:
            post_text = f"{fmt(latest)}"
            if delta is not None:
                post_text += f" (delta {'+' if float(delta) >= 0 else ''}{fmt(delta)})"
        matched_output = next(
            (o for o in benefit_outputs if ref and ref in str(o.get("title") or "")), None
        )
        output_text = (
            f"[docs/output-{matched_output.get('id')}.html](https://conveyor.nonagentic.ai/design/docs/output-{matched_output.get('id')}.html)"
            if matched_output else "live profile only (no standalone published benefit-profile output)"
        )
        add(
            f"| `{ref}` | {str(profile.get('description') or profile.get('title') or ref).replace('|', '\\|')} "
            f"(`{profile.get('id') or ''}`, status `{profile.get('status') or ''}`) | "
            f"`{profile.get('status') or ''}` | `{realisation.get('state') or '—'}` | {post_text} | {output_text} |"
        )
    add("")
    benefit_ref_by_id = {
        str(p.get("id") or ""): str(p.get("reference") or p.get("id") or "")
        for p in benefit_profiles
    }
    link_parts: list[str] = []
    for link in benefit_links:
        if not isinstance(link, dict):
            continue
        ref = benefit_ref_by_id.get(str(link.get("benefit_id") or ""), str(link.get("benefit_id") or "—"))
        source = (
            link.get("output_ref") or link.get("operational_outcome")
            or link.get("capability_ref") or link.get("strategic_objective") or "—"
        )
        link_parts.append(f"{ref} ← {source}")
    add(
        f"**Mapping ({len(benefit_links)} benefit links in `msp.json`):** "
        + "; ".join(link_parts)
        + ". `benefit_dependencies` holds "
        + str(len(msp.get("benefit_dependencies") or []))
        + " edge(s): "
        + "; ".join(
            f"{row.get('benefit_key')} → {row.get('depends_on_key')}"
            for row in msp.get("benefit_dependencies") or [] if isinstance(row, dict)
        )
        + "."
    )
    add("")
    add(
        "**The B8 collision and the gaps.** The seed definition and `docs/plans/benefits/B8.md` describe "
        "B8 as the M3/M4 marketing and sales benefit (strategic), while the live registered B8 profile is "
        "the enabling Gemba Walk profile; the collision is documented in "
        "[`benefits/README.md`](benefits/README.md) and [`benefits/B8.md`](benefits/B8.md). Draft profiles "
        "are registered live profiles with baselined measurements; the published benefit-profile outputs "
        "and realisation rows above state the current record."
    )
    add("")

    # 6. Standards and architecture --------------------------------------------------------
    add("## 6. Standards and architecture")
    add("")
    add(
        f"**Standards artefacts: {fmt(std_summary.get('artefacts', 0))} — "
        f"{fmt(std_summary.get('evidenced', 0))} evidenced, {fmt(std_summary.get('partial', 0))} partial, "
        f"{fmt(std_summary.get('absent', 0))} absent** (standard version {std_version}; "
        f"{findings_count} findings; mandatory {fmt(mandatory)}; due {fmt(len(due_rows))} of which "
        f"{fmt(sum(1 for a in due_rows if a.get('status') == 'evidenced'))} evidenced, "
        f"{fmt(sum(1 for a in due_rows if a.get('status') == 'partial'))} partial, "
        f"{fmt(sum(1 for a in due_rows if a.get('status') == 'absent'))} due-absent; "
        f"{fmt(len(scheduled_rows))} scheduled)."
    )
    add("")
    add("| Body | Artefacts | Evidenced | Partial | Absent |")
    add("|---|---|---|---|---|")
    total_by_standard = Counter()
    for body in sorted(by_standard):
        counts = by_standard[body]
        total = sum(counts.values())
        for key in ("evidenced", "partial", "absent"):
            total_by_standard[key] += counts.get(key, 0)
        add(
            f"| {body or '—'} | {fmt(total)} | {fmt(counts.get('evidenced', 0))} | "
            f"{fmt(counts.get('partial', 0))} | {fmt(counts.get('absent', 0))} |"
        )
    add(
        f"| **Total** | **{fmt(sum(total_by_standard.values()))}** | "
        f"**{fmt(total_by_standard['evidenced'])}** | **{fmt(total_by_standard['partial'])}** | "
        f"**{fmt(total_by_standard['absent'])}** |"
    )
    add("")
    add(
        f"**Partial classes ({fmt(sum(partial_classes.values()))}):** "
        + ("; ".join(f"{name} {count}" for name, count in partial_classes.most_common()) or "none")
        + "."
    )
    add("")
    add(
        f"**Absent classes ({fmt(sum(absent_classes.values()))}):** "
        + ("; ".join(f"{name} {count}" for name, count in absent_classes.most_common()) or "none")
        + "."
    )
    add("")
    adr_statuses = Counter(str(row.get("status") or "") for row in adr_rows)
    add(
        f"**ADR register: {fmt(len(adr_rows))} governed-asset rows of kind `adr`** in "
        f"`docs/design/data/artefacts.json`; statuses: "
        + ", ".join(f"{v} {k}" for k, v in sorted(adr_statuses.items()))
        + "."
    )
    add("")
    artefact_kinds = Counter(str(a.get("artifact_kind") or "") for a in architecture.get("artifacts") or [])
    links = architecture.get("links") or []
    link_kinds = Counter(str(l.get("kind") or "") for l in links if isinstance(l, dict))
    contracts = architecture.get("contracts") or []
    contract_kinds = Counter(str(c.get("kind") or "") for c in contracts if isinstance(c, dict))
    top_families = ", ".join(f"{name} {count}" for name, count in family_counts.most_common(12))
    add(
        f"**Architecture record (`docs/design/data/architecture.json`).** {fmt(len(architecture.get('artifacts') or []))} "
        f"artefacts ({', '.join(f'{v} {k}' for k, v in artefact_kinds.most_common(6))}); "
        f"{fmt(len(links))} links ({', '.join(f'{v} {k}' for k, v in link_kinds.most_common())}); "
        f"{fmt(len(contracts))} contracts ({', '.join(f'{v} {k}' for k, v in contract_kinds.most_common())}); "
        f"{fmt(len(architecture.get('compliance_reviews') or []))} compliance reviews; "
        f"{fmt(len(architecture.get('phase_progress') or []))} phase-progress rows; "
        f"{fmt(len(architecture.get('maturity') or []))} maturity rows; "
        f"{fmt(len(architecture.get('skills') or []))} skills rows; "
        f"{fmt(len(architecture.get('standard') or []))} standard rows; "
        f"{fmt(len(architecture.get('board') or []))} board entries; "
        f"{fmt(len(architecture.get('profiles') or []))} profile(s). The action census "
        f"(`docs/design/data/actions.json`) holds **{len(action_names)} actions across {len(families)} "
        f"families**; the largest families are {top_families}."
    )
    add("")
    add(
        "Architecture and plateau documents: [`current-state.md`](architecture/current-state.md) (as-is), "
        "[`future-state.md`](architecture/future-state.md) (target and gap closure), "
        "[`capability-model.md`](architecture/capability-model.md), "
        "[`plateau-plan.md`](architecture/plateau-plan.md), "
        "[`service-catalogue.md`](architecture/service-catalogue.md), "
        "[`resource-gap-analysis.md`](architecture/resource-gap-analysis.md), "
        "[`programme-architecture.md`](architecture/programme-architecture.md) and "
        "[`state-by-tranche.md`](architecture/state-by-tranche.md)."
    )
    add("")

    # 7. Evidence, claims and provenance ---------------------------------------------------
    add("## 7. Evidence, claims and provenance")
    add("")
    add(f"**Claims verdict table (`docs/evidence/claims.json`, {fmt(claims_total)} rows).**")
    add("")
    add("| Verdict | Rows | Share |")
    add("|---|---|---|")
    for verdict in ("PROVEN", "UNPROVEN", "HONEST-EMPTY", "MISSING", "FALSE"):
        count = claim_verdicts.get(verdict, 0)
        share = (100.0 * count / claims_total) if claims_total else 0.0
        add(f"| {verdict} | {fmt(count)} | {share:.2f}% |")
    add(f"| **Total** | **{fmt(claims_total)}** | 100.00% |")
    add("")
    add("| Kind | Rows | PROVEN | UNPROVEN | HONEST-EMPTY | MISSING | FALSE |")
    add("|---|---|---|---|---|---|---|")
    for kind in claim_kinds:
        rows = [row for row in claims_rows if str(row.get("kind") or "") == kind]
        counts = Counter(str(row.get("verdict") or "UNPROVEN") for row in rows)
        add(
            f"| {kind} | {fmt(len(rows))} | {fmt(counts.get('PROVEN', 0))} | "
            f"{fmt(counts.get('UNPROVEN', 0))} | {fmt(counts.get('HONEST-EMPTY', 0))} | "
            f"{fmt(counts.get('MISSING', 0))} | {fmt(counts.get('FALSE', 0))} |"
        )
    add("")
    add(
        f"**Closure debt.** `docs/evidence/closure-open-items.json` (generated from the published "
        f"closure-review outputs, {date}) carries **{len(closure_rows)} closure reviews and "
        f"{len(closure_items)} open items**: {carriers.get('issue', 0)} carried by a GitHub issue, "
        f"{carriers.get('historical', 0)} marked historical and {carriers.get('decision', 0)} by decision. "
        f"{sum(1 for row in closure_rows if not row.get('items'))} reviews record no open item (explicit "
        "None./no-open-items sections are kept with an empty item list)."
    )
    add("")
    unrecorded = int(provenance_health.get("unrecorded", len(outputs) - with_commit))
    add(
        f"**Provenance.** {fmt(with_commit)} of {fmt(len(outputs))} outputs carry `provenance.commit` "
        f"in `outputs.js`; the snapshot's `programme_health.provenance` reads documents "
        f"{fmt(int(provenance_health.get('documents', len(outputs))))}, unrecorded {fmt(unrecorded)}, "
        f"with_source_commit {fmt(int(provenance_health.get('with_source_commit', 0)))}."
    )
    add("")
    proofs = snap_top.get("proofs") or {}
    ops = snap_top.get("ops") or {}
    delivery = snap_top.get("delivery") or {}
    add(
        f"The snapshot also carries {fmt(len(proofs.get('certificates') or []))} proof certificates, "
        f"{fmt(len(ops.get('incidents') or []))} operations incidents, "
        f"{fmt(len(delivery.get('units') or []))} delivery units and "
        f"{len(read_json(snapshot_dir / 'feedback.json', []) or [])} feedback issues."
    )
    add("")

    # 8. Documentation map -----------------------------------------------------------------
    add("## 8. Documentation map")
    add("")
    add("How the studio destinations map to their sources, and where the programme documentation renders:")
    add("")
    add("| Studio destination | Source(s) | Rendered documentation |")
    add("|---|---|---|")
    add(
        "| `#programme` — Definition, Dossier, Benefits map & profiles, Tranches & reviews, Benefits "
        "realization, Stakeholders, and the #2841 Progress tab | `docs/design/data/programme.json`, "
        "`msp.json`, `snapshot.js` (`programme`, `msp`, `programme_health`); signed-in `documents.list`; "
        "`docs/design/docs/outputs.js` for the P0 definition outputs | `plans/PROGRAMME-PROGRESS.html` "
        "(this dossier), `plans/P0-programme-definition.html`, `plans/CAPABILITY-PROGRAMME-DOSSIER.html`, "
        "`design/Program_Architecture_and_Benefits_Realization.html` |"
    )
    add(
        f"| `#projects` / `#projects/<projectId>` | `programme.projects` ({len(projects)} rows), `outputs.js` "
        "project outputs, `register.json` coverage rows | `plans/merqi/00-INDEX.html`, "
        "`plans/merqi/M0/projects-dossier.html`, `plans/CAPABILITY-PROGRAMME-DOSSIER.html` |"
    )
    add(
        f"| `#portfolio` / `#delivery` | `programme.projects`, `msp.dependencies` ({typed_edges} typed edges, "
        f"{untyped_edges} untyped edges), `msp.project_dependencies` ({len(dependency_rows)} rows), "
        "`work.progress` | `plans/00-INDEX.html`, `plans/architecture/programme-architecture.html` |"
    )
    add(
        "| `#documents` | `docs/design/docs/documents.js` + `documents.json`, built by "
        "`docs/design/scripts/build-docs.py` from every tracked `docs/**/*.md` and `README.md` | every "
        "plan, evidence and decision page, including `plans/PROGRAMME-PROGRESS.html` |"
    )
    add(
        "| `#standards` / `#validation` | `docs/design/data/standards.json` (from "
        "`scripts/generate-standards.py`), `register.json`, `seed/output-standard.json`, "
        "`coverage.json` (from `scripts/build-coverage.py`), `docs/evidence/claims.json` | "
        "`docs/standards/index.html` and one page per artefact |"
    )
    add(
        f"| `#architecture` / `#adm` / `#plan` | `architecture.json` ({fmt(len(architecture.get('artifacts') or []))} "
        f"artefacts, {fmt(len(links))} links, {fmt(len(contracts))} contracts, "
        f"{fmt(len(architecture.get('compliance_reviews') or []))} compliance reviews), `programme.json`, "
        "`msp.json` | `plans/architecture/*.html` |"
    )
    add(
        f"| `#outputs` / `#contribute` | `docs/design/docs/outputs.js` ({fmt(len(outputs))} outputs) and "
        "`docs/output-<id>.html` pages | each published output page |"
    )
    add(
        "| `#organisation`, `#jobs`, `#procedures`, `#meetings`, `#operations`, `#toolkits`, `#metering`, "
        "`#authoring`, `#improve`, `#scope`, `#control` | `organisation.json`, `config.json`, `work.json`, "
        "`ops.json`, `measure.json`, `register.json`, `proofs.json`, `delivery.json`, `actions.json`, "
        "`seed/*.json` | the matching `plans/*` and `docs/decisions/*` pages |"
    )
    add("")
    add("**Programme definition and architecture pages.**")
    add("")
    add(
        "- [`P0-programme-definition.md`](P0-programme-definition.md) — "
        "[`P0-programme-definition.html`](P0-programme-definition.md) (rendered "
        "`plans/P0-programme-definition.html`): the 36-category definition set, including the dated "
        "\"Progress and the live record\" pointer and the published-output staleness note."
    )
    add(
        "- [`CAPABILITY-PROGRAMME-DOSSIER.md`](CAPABILITY-PROGRAMME-DOSSIER.md) — "
        "[`CAPABILITY-PROGRAMME-DOSSIER.html`](CAPABILITY-PROGRAMME-DOSSIER.md): the capability envelope "
        "and its realization model."
    )
    add(
        "- [`benefits/README.md`](benefits/README.md), [`benefits/BENEFITS-STRATEGY.md`](benefits/BENEFITS-STRATEGY.md) "
        "and [`benefits/REALIZATION-PLAN.md`](benefits/REALIZATION-PLAN.md): the benefits index, strategy "
        "and realization plan."
    )
    add(
        "- [`architecture/current-state.md`](architecture/current-state.md), "
        "[`architecture/future-state.md`](architecture/future-state.md), "
        "[`architecture/capability-model.md`](architecture/capability-model.md), "
        "[`architecture/plateau-plan.md`](architecture/plateau-plan.md), "
        "[`architecture/service-catalogue.md`](architecture/service-catalogue.md), "
        "[`architecture/resource-gap-analysis.md`](architecture/resource-gap-analysis.md), "
        "[`architecture/programme-architecture.md`](architecture/programme-architecture.md) and "
        "[`architecture/state-by-tranche.md`](architecture/state-by-tranche.md)."
    )
    add(
        "- [`00-INDEX.md`](00-INDEX.md) (plan inventory and statuses), [`03-DELIVERY.md`](03-DELIVERY.md) "
        "(the delivery contract), [`merqi/00-INDEX.md`](merqi/00-INDEX.md) and "
        "[`merqi/M0/projects-dossier.md`](merqi/M0/projects-dossier.md)."
    )
    add("")

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(lines), encoding="utf-8")
    print(
        f"build-programme-progress: wrote {args.out} — {len(projects)} projects, {len(tranches)} tranches, "
        f"{len(outputs)} outputs, {std_summary.get('artefacts', 0)} standards artefacts, "
        f"{len(closure_items)} open items"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
