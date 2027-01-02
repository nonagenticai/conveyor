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


def row_kind(row: dict, field: str) -> str:
    """The kind of a row; a replaced row of the public projection has none (#4720)."""
    return str(row.get(field) or ("replaced" if row.get("status") == "superseded" else ""))


def counts_text(values, order=None) -> str:
    counter = Counter(values)
    keys = order or sorted(counter)
    return " · ".join(f"{key} {fmt(counter.get(key, 0))}" for key in keys)


def status_order(statuses: dict[str, int]) -> list[str]:
    preferred = ["active", "closed", "paused", "draft", "archived"]
    keys = [k for k in preferred if k in statuses]
    keys += sorted(k for k in statuses if k not in preferred)
    return keys


def load_receipts(directory: Path) -> dict[str, dict]:
    """The project acceptance receipts (docs/evidence/rework/<KEY>.json), keyed by project."""
    receipts: dict[str, dict] = {}
    if not directory or not directory.is_dir():
        return receipts
    for path in sorted(directory.glob("*.json")):
        try:
            doc = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if not isinstance(doc, dict):
            continue
        key = str(doc.get("project") or path.stem)
        snapshot = doc.get("snapshot") if isinstance(doc.get("snapshot"), dict) else {}
        failures = doc.get("failures") or []
        verdict = str(doc.get("verdict") or "")
        receipts[key] = {
            "project": key,
            "verdict": verdict,
            "green": verdict.lower() in ("green", "pass", "ok") and not failures,
            "failures": len(failures) if isinstance(failures, list) else 0,
            "snapshot_sha": str(snapshot.get("git_sha") or ""),
            "generated_at": str(doc.get("generated_at") or ""),
            "path": path.name,
        }
    return receipts


def _run_verifies(run: dict, card_id: str, spec_version, scenario: dict) -> bool:
    """A succeeded run pinned to the card's current spec carries the scenario's @verify id/key.

    The pin is required: a legacy run with no `work_package_spec_version` (or a stale version)
    never verifies a current-spec scenario, because the spec may have changed since it ran.
    """
    if not isinstance(run, dict) or str(run.get("card_id") or "") != card_id:
        return False
    if str(run.get("status") or "") != "succeeded":
        return False
    if spec_version is None or run.get("work_package_spec_version") != spec_version:
        return False
    keys = {str(key) for key in run.get("scenario_keys") or [] if str(key).strip()}
    ids = {str(scenario.get("verify") or ""), str(scenario.get("key") or "")}
    ids.discard("")
    return bool(keys & ids)


def compute_completion(
    projects: list[dict],
    msp: dict,
    work: dict,
    outputs: list[dict],
    receipts: dict[str, dict],
    snapshot_sha: str,
    baseline_sha: str = "",
) -> dict:
    """Evidence-based completion for the programme-progress record.

    Completion is counted only from verifiable evidence:
      * a scenario is verified by an approved DoD row (`verified: true`) or by a succeeded run on
        the card whose `scenario_keys` carries the scenario's `@verify` id (or stored key) and
        whose `work_package_spec_version` is the card's current spec version;
      * a work package (WBS `kind=work_package`) is proven when its status is `accepted` and its
        linked card's spec has at least one scenario and every scenario is verified;
      * a green project acceptance receipt counts only when its `snapshot.git_sha` equals the
        snapshot `git_sha` (the accepted-baseline sha is reported separately, never merged in);
      * a project is done only when it has evidence, a green receipt at the snapshot sha, every
        work package proven and every scenario verified. A project with no evidence is not done.
    """
    project_rows = [p for p in projects if isinstance(p, dict) and p.get("key")]
    project_by_id = {str(p.get("id") or ""): p for p in project_rows}
    cards = {
        str(card.get("id") or ""): card
        for card in work.get("cards") or []
        if isinstance(card, dict)
    }
    runs = [run for run in work.get("runs") or [] if isinstance(run, dict)]
    boards = {
        str(board.get("id") or ""): str(board.get("project_id") or "")
        for board in work.get("boards") or []
        if isinstance(board, dict)
    }
    list_kinds = {
        str(row.get("id") or ""): str(row.get("kind") or "")
        for row in work.get("lists") or []
        if isinstance(row, dict)
    }

    def project_key(pid=None, key=None) -> str:
        if key and str(key) in per:
            return str(key)
        p = project_by_id.get(str(pid or "")) or {}
        return str(p.get("key") or "")

    def card_project_key(card: dict) -> str:
        return project_key(pid=boards.get(str(card.get("board_id") or ""), ""))

    def evaluate_card(card: dict) -> dict | None:
        spec = card.get("spec") if isinstance(card, dict) else None
        if not isinstance(spec, dict):
            return None
        scenarios = [s for s in spec.get("scenarios") or [] if isinstance(s, dict)]
        dod_rows = {
            str(row.get("scenario") or ""): row
            for row in spec.get("dod") or []
            if isinstance(row, dict)
        }
        version = spec.get("version")
        card_id = str(card.get("id") or "")
        evaluated = []
        for scenario in scenarios:
            key = str(scenario.get("key") or "")
            verify = str(scenario.get("verify") or "")
            dod_ok = bool(
                (dod_rows.get(key) or dod_rows.get(verify) or {}).get("verified") is True
            )
            hits = [run for run in runs if _run_verifies(run, card_id, version, scenario)]
            evaluated.append(
                {
                    "key": key,
                    "verify": verify,
                    "dod": dod_ok,
                    "runs": len(hits),
                    "run_ids": [str(run.get("id") or "") for run in hits if run.get("id")],
                    "verified": dod_ok or bool(hits),
                }
            )
        return {"version": version, "scenarios": evaluated}

    per: dict[str, dict] = {
        str(p["key"]): {
            "key": str(p["key"]),
            "work_packages_total": 0,
            "work_packages_proven": 0,
            "accepted_work_packages_dod_verified": 0,
            "scenarios_total": 0,
            "scenarios_verified": 0,
            "verified_runs": 0,
            "verified_scenario_keys": 0,
            "accepted_nodes": 0,
            "accepted_nodes_evidenced_in_tree": 0,
            "open_wbs_nodes": 0,
            "accepted_evidence_external": 0,
            "open_cards": 0,
            "open_runs": 0,
            "green_receipt": False,
            "green_receipt_at_baseline": False,
            "receipt_snapshot_sha": "",
            "evidence_count": 0,
            "done": False,
            "_run_ids": set(),
        }
        for p in project_rows
    }

    def evidence_paths(evidence) -> list[str]:
        entries = (
            evidence
            if isinstance(evidence, list)
            else ([evidence] if evidence is not None else [])
        )
        paths: list[str] = []
        for entry in entries:
            if isinstance(entry, dict):
                entry = entry.get("path") or entry.get("file") or ""
            if not isinstance(entry, str):
                continue
            text = entry.strip()
            if text:
                paths.append(text)
        return paths

    def path_is_external(text: str) -> bool:
        return text.startswith(("/", "~")) or "/tmp/" in text

    def path_is_in_tree(text: str) -> bool:
        if not text or path_is_external(text):
            return False
        return "/" in text or bool(re.search(r"\.[A-Za-z0-9]{1,8}$", text))

    for node in msp.get("wbs_nodes") or []:
        if not isinstance(node, dict):
            continue
        pkey = project_key(pid=node.get("project_id"))
        if pkey not in per:
            continue
        accepted = str(node.get("status") or "") == "accepted"
        if accepted:
            per[pkey]["accepted_nodes"] += 1
            paths = evidence_paths(node.get("evidence"))
            if any(path_is_external(path) for path in paths):
                per[pkey]["accepted_evidence_external"] += 1
            if any(path_is_in_tree(path) for path in paths):
                per[pkey]["accepted_nodes_evidenced_in_tree"] += 1
        else:
            per[pkey]["open_wbs_nodes"] += 1
        if node.get("kind") != "work_package":
            continue
        card = cards.get(str(node.get("card_id") or "")) if node.get("card_id") else None
        spec_state = evaluate_card(card) if card else None
        scenarios = spec_state["scenarios"] if spec_state else []
        dod_all = bool(scenarios) and all(s["dod"] for s in scenarios)
        verified_all = bool(scenarios) and all(s["verified"] for s in scenarios)
        per[pkey]["work_packages_total"] += 1
        if accepted and dod_all:
            per[pkey]["accepted_work_packages_dod_verified"] += 1
        if accepted and verified_all:
            per[pkey]["work_packages_proven"] += 1

    # Open cards and runs block a no-work-package project's closure evidence rule.
    for card in cards.values():
        pkey = card_project_key(card)
        if pkey not in per:
            continue
        if (
            list_kinds.get(str(card.get("list_id") or "")) in ("intake", "active", "waiting")
            and not card.get("archived_at")
        ):
            per[pkey]["open_cards"] += 1
    for run in runs:
        pkey = project_key(pid=run.get("project_id"))
        if pkey in per and str(run.get("status") or "") in (
            "queued",
            "running",
            "waiting_approval",
        ):
            per[pkey]["open_runs"] += 1

    # Scenario evidence is counted across every spec'd card of the project (a run may verify an
    # open work package's scenario too; only accepted WPs with verified DoD count as proven).
    for card in cards.values():
        state = evaluate_card(card)
        if state is None:
            continue
        pkey = card_project_key(card)
        if pkey not in per:
            continue
        record = per[pkey]
        record["scenarios_total"] += len(state["scenarios"])
        for scenario in state["scenarios"]:
            if scenario["verified"]:
                record["scenarios_verified"] += 1
                record["verified_scenario_keys"] += 1
            for run_id in scenario["run_ids"]:
                record["_run_ids"].add((str(card.get("id") or ""), run_id))

    for pkey, record in per.items():
        record["verified_runs"] = len(record["_run_ids"])
        del record["_run_ids"]
        receipt = receipts.get(pkey)
        if receipt:
            record["receipt_snapshot_sha"] = receipt["snapshot_sha"]
            record["green_receipt"] = bool(
                receipt["green"]
                and snapshot_sha
                and receipt["snapshot_sha"] == snapshot_sha
            )
            record["green_receipt_at_baseline"] = bool(
                receipt["green"]
                and baseline_sha
                and receipt["snapshot_sha"] == baseline_sha
            )
        record["evidence_count"] = (
            record["verified_scenario_keys"]
            + record["accepted_work_packages_dod_verified"]
            + (1 if record["green_receipt"] else 0)
        )
        if record["work_packages_total"] > 0:
            # Real proof: at least one accepted WP whose scenarios are all verified (DoD or a
            # pinned succeeded run), every WP proven, every declared scenario verified, and a
            # green receipt at the snapshot sha.
            record["done"] = bool(
                record["green_receipt"]
                and record["work_packages_proven"] >= 1
                and record["work_packages_proven"] == record["work_packages_total"]
                and record["scenarios_total"] > 0
                and record["scenarios_verified"] == record["scenarios_total"]
            )
        else:
            # Explicit no-work-package rule: green receipt at the snapshot sha, at least one
            # accepted WBS node and EVERY accepted node carrying a non-empty in-tree evidence
            # path (empty/missing evidence never counts), no open WBS node, and no open card or
            # run in the project's boards. A receipt alone is never done.
            record["done"] = bool(
                record["green_receipt"]
                and record["accepted_nodes"] >= 1
                and record["accepted_nodes_evidenced_in_tree"] == record["accepted_nodes"]
                and record["open_wbs_nodes"] == 0
                and record["accepted_evidence_external"] == 0
                and record["open_cards"] == 0
                and record["open_runs"] == 0
            )

    totals = {
        "projects_total": len(per),
        "projects_done": sum(1 for row in per.values() if row["done"]),
        "projects_done_keys": sorted(key for key, row in per.items() if row["done"]),
        "projects_with_evidence": sum(1 for row in per.values() if row["evidence_count"] > 0),
        "work_packages_total": sum(1 for n in msp.get("wbs_nodes") or [] if isinstance(n, dict) and n.get("kind") == "work_package"),
        "work_packages_proven": sum(row["work_packages_proven"] for row in per.values()),
        "accepted_work_packages_dod_verified": sum(
            row["accepted_work_packages_dod_verified"] for row in per.values()
        ),
        "scenarios_total": sum(row["scenarios_total"] for row in per.values()),
        "scenarios_verified": sum(row["scenarios_verified"] for row in per.values()),
        "verified_scenario_runs": sum(row["verified_runs"] for row in per.values()),
        "green_receipts_at_snapshot": sum(
            1 for row in per.values() if row["green_receipt"]
        ),
        "green_receipts_at_baseline": sum(
            1 for row in per.values() if row["green_receipt_at_baseline"]
        ),
        "baseline_receipt_projects": sorted(
            key for key, row in per.items() if row["green_receipt_at_baseline"]
        ),
    }
    totals["projects"] = per
    return totals


def latest_closure_reviews(
    closure_rows: list[dict],
    outputs: list[dict],
    outputs_dir: Path | None = None,
) -> dict:
    """Latest published closure review per project wins; older reviews are history.

    The subject comes from the closure-review output metadata (`project_key`/`project_id`/`unit`)
    and the newest `published_at` wins. A latest review whose ledger row is absent is read from
    its built page when available; when the page is also absent its item count is UNKNOWN
    (`carried: false`, `items: None`) and named in `latest_unknown`, never counted as zero.
    """
    metadata = {
        str(o.get("id") or ""): o
        for o in outputs
        if isinstance(o, dict) and str(o.get("category") or "") == "closure-review"
    }
    ledger_by_review = {
        str(row.get("review") or ""): row
        for row in closure_rows
        if isinstance(row, dict) and row.get("review")
    }

    def review_output_id(row: dict) -> str:
        rid = str(row.get("review") or "")
        return rid[len("output-"):] if rid.startswith("output-") else rid

    def page_items(output_id: str) -> list[str] | None:
        if outputs_dir is None:
            return None
        page = outputs_dir / f"output-{output_id}.html"
        if not page.is_file():
            return None
        raw = page.read_text(encoding="utf-8", errors="replace")
        match = re.search(
            r"<h2[^>]*>\s*Open items\s*</h2>(.*?)(?=<h2|</main>|</body>|\Z)",
            raw,
            re.IGNORECASE | re.S,
        )
        if not match:
            return None
        body = re.sub(r"<[^>]+>", " ", match.group(1))
        body = re.sub(r"\s+", " ", body).strip()
        if not body or re.match(r"^(?:none\.?|no open items?)\b", body, re.I):
            return []
        items = [
            re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", m)).strip()
            for m in re.findall(r"<li[^>]*>(.*?)</li>", match.group(1), re.S)
        ]
        return [item for item in items if item] or ([body] if body else [])

    groups: dict[str, list[tuple[str, str, dict | None]]] = {}
    for row in closure_rows:
        if not isinstance(row, dict) or not row.get("review"):
            continue
        oid = review_output_id(row)
        meta = metadata.get(oid) or {}
        subject = str(
            meta.get("project_key") or meta.get("project_id") or meta.get("unit") or row.get("review")
        )
        at = str(meta.get("published_at") or meta.get("updated_at") or "")
        groups.setdefault(subject, []).append((at, row.get("review"), row))
    for oid, meta in metadata.items():
        row = ledger_by_review.get(f"output-{oid}")
        if row is not None:
            continue
        subject = str(meta.get("project_key") or meta.get("project_id") or meta.get("unit") or f"output-{oid}")
        at = str(meta.get("published_at") or meta.get("updated_at") or "")
        groups.setdefault(subject, []).append((at, f"output-{oid}", None))

    latest: dict[str, dict] = {}
    superseded: list[dict] = []
    for subject, entries in groups.items():
        entries.sort(key=lambda entry: (entry[0], entry[1]))
        at, review, row = entries[-1]
        oid = review_output_id({"review": review})
        items = row.get("items") if isinstance(row, dict) else None
        carried = items is not None
        if items is None:
            page = page_items(oid)
            if page is not None:
                items = page
                carried = True
        latest[subject] = {
            "subject": subject,
            "review": review,
            "title": (row or {}).get("title") or (metadata.get(oid) or {}).get("title") or "",
            "items": len(items) if items is not None else None,
            "published_at": at,
            "carried": carried,
        }
        for at_old, review_old, row_old in entries[:-1]:
            old_items = row_old.get("items") if isinstance(row_old, dict) else None
            superseded.append(
                {
                    "subject": subject,
                    "review": review_old,
                    "items": len(old_items) if isinstance(old_items, list) else 0,
                    "published_at": at_old,
                    "superseded_by": review,
                }
            )
    latest_unknown = sorted(
        row["subject"] for row in latest.values() if not row["carried"]
    )
    return {
        "latest": latest,
        "superseded": superseded,
        "latest_reviews": len(latest),
        "latest_items": sum(
            row["items"] for row in latest.values() if isinstance(row["items"], int)
        ),
        "latest_items_complete": not latest_unknown,
        "latest_unknown": latest_unknown,
        "latest_unknown_count": len(latest_unknown),
        "superseded_reviews": len(superseded),
        "superseded_items": sum(row["items"] for row in superseded),
    }


def provenance_commit_count(outputs: list[dict]) -> int:
    """Outputs whose `provenance.commit` is recorded (the field the studio shows)."""
    total = 0
    for output in outputs:
        if not isinstance(output, dict):
            continue
        provenance = output.get("provenance")
        if isinstance(provenance, dict) and str(provenance.get("commit") or "").strip():
            total += 1
    return total


def provenance_summary(outputs: list[dict]) -> str:
    """The one outputs-with-a-source-commit line, read from provenance.commit."""
    with_commit = provenance_commit_count(outputs)
    total = len(outputs)
    return (
        f"{fmt(with_commit)} of {fmt(total)} outputs carry `provenance.commit` "
        f"({fmt(total - with_commit)} unrecorded)"
    )


def completion_section_lines(
    completion: dict,
    audit_ledger: list | None = None,
    baseline_sha: str = "",
    snapshot_sha: str = "",
    baseline_accepted_at: str = "",
) -> list[str]:
    """Render the evidence-based completion table the dossier and the harness read."""
    lines = [
        "### Evidence-based completion",
        "",
        "| Measure | Value | Source |",
        "|---|---|---|",
        f"| Work packages proven | **{fmt(completion['work_packages_proven'])} of "
        f"{fmt(completion['work_packages_total'])}** — accepted work packages whose linked card "
        "spec verifies every scenario (approved DoD row or pinned succeeded run carrying its "
        "`@verify` id/key) | `msp.json`, `work.json` |",
        f"| Accepted work packages with verified DoD rows | "
        f"**{fmt(completion['accepted_work_packages_dod_verified'])}** — accepted WPs whose "
        "spec DoD rows are all `verified: true` | `work.cards[].spec.dod` |",
        f"| Verified scenario runs | **{fmt(completion['verified_scenario_runs'])} succeeded runs** · "
        f"{fmt(completion['scenarios_verified'])} of {fmt(completion['scenarios_total'])} spec "
        "scenarios verified (distinct pinned runs, not run-scenario pairs) | `work.runs`, "
        "`work.cards[].spec` |",
        f"| Green receipts at the snapshot sha | **{fmt(completion['green_receipts_at_snapshot'])}** "
        "project receipt(s) green at the snapshot `git_sha` | `docs/evidence/rework/*.json` |",
        f"| Projects done | **{fmt(completion['projects_done'])} of "
        f"{fmt(completion['projects_total'])}** evidence-complete projects"
        f" ({', '.join(completion['projects_done_keys']) or 'none'}); "
        f"{fmt(completion['projects_with_evidence'])} carry any evidence | computed |",
    ]
    if baseline_sha:
        baseline_keys = ", ".join(completion["baseline_receipt_projects"]) or "none"
        snapshot_keys = ", ".join(
            sorted(
                key
                for key, row in completion["projects"].items()
                if row["green_receipt"]
            )
        ) or "none"
        if snapshot_sha and baseline_sha != snapshot_sha:
            accepted_note = f" accepted {baseline_accepted_at[:10]}" if baseline_accepted_at else ""
            lines.append(
                f"| Baseline record pin | The conformance-baseline record{accepted_note} pins "
                f"`{baseline_sha}`, which is NOT this snapshot `{snapshot_sha}` — stale pin; "
                f"green receipts at this snapshot sha: "
                f"{fmt(completion['green_receipts_at_snapshot'])} ({snapshot_keys}) | "
                "`docs/evidence/conformance-baseline.json`, `docs/evidence/rework/*.json` |"
            )
        else:
            lines.append(
                f"| Accepted baseline snapshot | matches this snapshot `{snapshot_sha or baseline_sha}`; "
                f"{fmt(completion['green_receipts_at_snapshot'])} green receipt(s) at this sha "
                f"({snapshot_keys}; baseline-pin receipts {baseline_keys}) | "
                "`docs/evidence/conformance-baseline.json`, `docs/evidence/rework/*.json` |"
            )
    if isinstance(audit_ledger, list) and audit_ledger:
        rows = [row for row in audit_ledger if isinstance(row, dict)]
        classes = Counter(str(row.get("class") or "") for row in rows)
        fully = [str(row.get("key") or "") for row in rows if row.get("class") == "FULLY_DONE"]
        order = [
            "FULLY_DONE",
            "CLAIMED_DONE_UNPROVEN",
            "IN_FLIGHT",
            "BLOCKED",
            "NOT_STARTED",
            "ABANDONED_SUPERSEDED",
            "HONEST_EMPTY",
        ]
        parts = [f"{classes[k]} `{k}`" for k in order if classes.get(k)]
        parts += [f"{v} `{k}`" for k, v in sorted(classes.items()) if k not in order]
        lines.append(
            f"| Audit ledger classes | **{classes.get('FULLY_DONE', 0)} of {len(rows)} fully done** "
            f"({', '.join(fully) or 'none'}) · " + " · ".join(parts) + " | `--audit-ledger` |"
        )
    lines += [
        "",
        "Completion is counted from verified scenario runs (a succeeded run pinned to the "
        "card's current `work_package_spec_version` whose `scenario_keys` carries a spec "
        "scenario's `@verify` id or key; a run without the pin never verifies), accepted work "
        "packages whose DoD/scenarios are verified, and green acceptance receipts pinned to the "
        "snapshot `git_sha`. A project with work packages is done only with a green receipt at "
        "the snapshot sha, at least one accepted proven work package, every work package "
        "proven and every scenario verified. A project with no work package is done only with "
        "a green receipt at the snapshot sha, at least one accepted WBS node and every accepted "
        "node carrying a non-empty in-tree evidence path (empty/missing or external evidence "
        "never counts), no open WBS node and no open card or run — a receipt alone is never "
        "done. "
        "The older studio headline counted only card-linked work packages with an empty DoD "
        "evidence list, so it read 0/36 by construction.",
        "",
    ]
    projects_with_rows = [
        row
        for row in completion["projects"].values()
        if row["work_packages_total"]
        or row["scenarios_total"]
        or row["green_receipt"]
        or row["green_receipt_at_baseline"]
    ]
    if projects_with_rows:
        lines += [
            "| Project | Work packages proven | Scenario runs | Scenarios verified | Green receipt "
            "at snapshot sha | Evidence count | Done |",
            "|---|---|---|---|---|---|---|",
        ]
        for row in sorted(projects_with_rows, key=lambda item: item["key"]):
            receipt = (
                "yes"
                if row["green_receipt"]
                else ("baseline sha only" if row["green_receipt_at_baseline"] else "no")
            )
            lines.append(
                f"| `{row['key']}` | {fmt(row['work_packages_proven'])} of "
                f"{fmt(row['work_packages_total'])} | {fmt(row['verified_runs'])} | "
                f"{fmt(row['scenarios_verified'])} of {fmt(row['scenarios_total'])} | {receipt} | "
                f"{fmt(row['evidence_count'])} | {'done' if row['done'] else 'not-done'} |"
            )
        lines.append("")
    return lines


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
    parser.add_argument(
        "--receipts-dir", type=Path, default=ROOT / "docs/evidence/rework"
    )
    parser.add_argument(
        "--baseline",
        type=Path,
        default=ROOT / "docs/evidence/conformance-baseline.json",
    )
    parser.add_argument("--audit-ledger", type=Path)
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
    with_commit = provenance_commit_count(outputs)
    baseline_doc = read_json(args.baseline, {})
    baseline_sha = str(
        baseline_doc.get("git_sha")
        or (baseline_doc.get("snapshot") or {}).get("git_sha")
        or ""
    )
    baseline_accepted_at = str(baseline_doc.get("accepted_at") or "")
    receipts = load_receipts(args.receipts_dir.resolve())
    completion = compute_completion(
        projects, msp, work, outputs, receipts, git_sha, baseline_sha
    )
    governed_assets = artefacts.get("governed_assets") or []
    adr_rows = [a for a in governed_assets if str(a.get("kind") or "") == "adr"]

    closure_rows = closure.get("reviews") or []
    closure_latest = latest_closure_reviews(closure_rows, outputs, args.outputs_dir)
    closure_items = [
        item for row in closure_rows for item in row.get("items") or []
    ]
    carriers = Counter(
        str(item.get("carrier") or "").split(":", 1)[0]
        for item in closure_items
    )
    audit_ledger = read_json(args.audit_ledger) if args.audit_ledger else None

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
    closure_unknown = (
        f"; {fmt(closure_latest['latest_unknown_count'])} latest review(s) unknown "
        f"({', '.join(closure_latest['latest_unknown'])}) — not carried, never counted as zero"
        if closure_latest["latest_unknown"]
        else ""
    )
    add(
        f"| Closure debt | **{fmt(closure_latest['latest_items'])} open items from carried latest "
        f"closure reviews** ({fmt(closure_latest['latest_reviews'])} latest reviews; "
        f"{fmt(closure_latest['superseded_reviews'])} superseded reviews / "
        f"{fmt(closure_latest['superseded_items'])} historical items not counted{closure_unknown}) | `outputs.js`, "
        "`docs/evidence/closure-open-items.json` |"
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
        f"({fmt(len(outputs) - with_commit)} unrecorded) | `outputs.js` |"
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
        f"`needs` edges), {fmt(closure_latest['latest_items'])} latest-review closure open items "
        f"({len(closure_rows)} closure reviews), and a {fmt(claims_total)}-row claims ledger. "
        f"Evidence-based completion: {fmt(completion['work_packages_proven'])} of "
        f"{fmt(completion['work_packages_total'])} work packages proven, "
        f"{fmt(completion['verified_scenario_runs'])} verified scenario runs, "
        f"{fmt(completion['green_receipts_at_snapshot'])} green receipt(s) at the snapshot sha."
    )
    add("")
    for completion_line in completion_section_lines(
        completion, audit_ledger, baseline_sha, git_sha, baseline_accepted_at
    ):
        add(completion_line)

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
    # The programme-definition categories the live P0 rows carry beyond the 36 expected
    # categories (the legacy studio filter defined the same set).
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
    artefact_kinds = Counter(row_kind(a, "artifact_kind") for a in architecture.get("artifacts") or [])
    links = architecture.get("links") or []
    link_kinds = Counter(str(l.get("kind") or "") for l in links if isinstance(l, dict))
    contracts = architecture.get("contracts") or []
    contract_kinds = Counter(row_kind(c, "kind") for c in contracts if isinstance(c, dict))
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
        f"**Closure debt (latest review wins).** `docs/evidence/closure-open-items.json` carries "
        f"{fmt(len(closure_rows))} closure reviews / {fmt(len(closure_items))} historical ledger "
        f"items. Selecting the latest published closure review per project ({date}) leaves "
        f"**{fmt(closure_latest['latest_reviews'])} latest reviews and "
        f"{fmt(closure_latest['latest_items'])} open items** in carried rows; "
        f"{fmt(closure_latest['superseded_reviews'])} superseded reviews "
        f"({fmt(closure_latest['superseded_items'])} items) are history and are not counted."
        + (
            " Latest reviews with NO carried ledger row or built page (count UNKNOWN, never "
            "silently zero): "
            + ", ".join(closure_latest["latest_unknown"])
            + "."
            if closure_latest["latest_unknown"]
            else ""
        )
    )
    add("")
    add(
        f"**Provenance.** {provenance_summary(outputs)} in `outputs.js`; the studio Progress tab reads "
        "the same `provenance.commit` field (the legacy "
        "`programme_health.provenance.with_source_commit` meta counter is not used when outputs carry "
        "provenance)."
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
        "| `#documents` | the app's Documents route reads the published output index "
        "(`docs/design/docs/outputs.js`) and the tracked Markdown sources directly; the studio mock "
        "pages were removed | every plan, evidence and decision source, including "
        "`plans/PROGRAMME-PROGRESS.md` |"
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
        f"{completion['work_packages_proven']}/{completion['work_packages_total']} work packages proven, "
        f"{closure_latest['latest_items']} latest-review closure open items"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
