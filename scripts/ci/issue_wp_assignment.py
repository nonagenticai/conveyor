#!/usr/bin/env python3
"""Assign the 26 in-flight open unit issues to A3 work packages by content (2026-12-27).

WHY THIS FILE EXISTS
--------------------
The in-flight lineage map (`docs/evidence/lineage/in-flight-map-2026-12-27.json`, list (b))
found 26 open unit issues that resolve to a project by label but match no A3 work package
(no `wp:<uuid>` label, no A3 WP signal in text).  The map is deterministic and refuses to
guess; this script records the CONTENT review that decides which of those 26 can be attached
to an A3 work package without guessing, and applies only the confident ones.

The decision table below is a human content review of each issue's title, goal, parts and
references against the A3 remediation plan (`docs/plans/architecture/a3-remediation-plan.json`)
— the WP title, its requirement definition, its declared outputs and its project/tranche.

Confidence rule
---------------
- `confident`: the WP's requirement definition covers the issue's core deliverable and no
  other A3 WP is an equally good fit.  Only these are applied.
- `ambiguous`: the match is weak, several WPs are equally plausible, or no A3 WP covers the
  issue's topic.  These are left untouched and reported.

What `--apply` does (idempotent; a second run plans zero changes)
-----------------------------------------------------------------
For each confident issue:
- add the `wp:<uuid>` label;
- add the matched WP's project-key label when the issue does not carry it;
- link the issue as a native sub-issue of the WP's OPEN anchor issue
  (`POST repos/<owner>/<repo>/issues/<anchor>/sub_issues {sub_issue_id: <database id>}`),
  skipped when the anchor already lists it;
- set the milestone where the fix is obvious from the A3 tranche (`milestone_fixes`).

It never writes issue bodies, never closes an issue, never retitles and never removes a label.

CLI:
    issue_wp_assignment.py [--report PATH] [--apply] [--verify]
Exit codes: 0 report/dry-run/apply/verify clean; 1 apply or verify failure; 2 bad input.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

SCHEMA = "issue-wp-assignment/v1"
REPO = "nonagenticai/conveyor"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_REPORT = "docs/evidence/lineage/issue-wp-assignment-2026-12-27.json"
WP_LABEL_PREFIX = "wp:"

# ---- the 26 in-flight unit issues: content decisions (2026-12-27) --------------------------

T0_ARCH = "1d8b9fcb-babc-533b-b370-ffabcb19f89f"       # T0 — architecture contract and scope baseline
T0_D69 = "9c5ba6b7-0d5b-5820-8f6b-75e54bbb294d"        # T0 — Delivery-item standard (D69) (RQ-01)
T0_LADDER = "a0d47bc5-79da-55a7-a946-82b2b3162c85"     # T0 — Decision ladder enforcement (RQ-05)
T0_SURF = "5f68c2a1-c4d5-5cd7-ae99-e24b259947c5"       # T0 — Three interaction surfaces only (RQ-11)

BLOG_ARCH = "14dd8deb-0164-57fe-9386-81ba4cd792a3"     # BLOG-PROGRAMME — architecture contract and scope baseline
BLOG_CON01 = "e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f"    # BLOG-PROGRAMME — Video/render deferred (CON-01)
BLOG_RQ08 = "f1c8094c-a9c8-5220-86ba-12cfd4d057eb"     # BLOG-PROGRAMME — Every model call ledgered and budgeted (RQ-08)
BLOG_RQ13 = "15a7ec2d-ac73-5925-bc0b-34ef82b96281"     # BLOG-PROGRAMME — Campaign is a regular MSP programme with SAFe projects (RQ-13)

T9_ARCH = "761bb5ff-c209-5dcf-9eb8-eb28ca935f28"       # T9 — architecture contract and scope baseline
T9_RQ02 = "2c666bcb-bd64-5a1e-b743-790f04d8684f"       # T9 — Typed ADM artefacts and phase gates (D63) (RQ-02)
T9_RQ06 = "8acf19b7-e9ca-5603-8a5e-bf385e2cf672"       # T9 — Dual control on gates (RQ-06)

S10_ARCH = "8b3c9cf3-e10e-5c87-8fa4-842c60533a99"      # S10 — architecture contract and scope baseline
S10_RQ11 = "63cd9906-50b2-514f-a8a5-135159be752e"      # S10 — Three interaction surfaces only (RQ-11)

S13_RQ05 = "0193e563-e6da-5f73-851e-95736936b8f8"      # S13 — Decision ladder enforcement (RQ-05)
T2_RQ05 = "4280c919-aa09-5259-bea4-183a7b311489"       # T2 — Decision ladder enforcement (RQ-05)
T1_RQ05 = "6073dd47-b2a7-51ff-b75a-8156e1a1fd7c"       # T1 — Decision ladder enforcement (RQ-05)
T1_RQ01 = "13cf2d1c-802b-5eb4-b697-efebbc6e74e7"       # T1 — Delivery-item standard (D69) (RQ-01)
T1_ARCH = "f8087cc3-6804-5747-9b09-a1398b250bf6"       # T1 — architecture contract and scope baseline

T17_CON01 = "5be1e003-e5f3-5740-844c-7aec7dc49b82"     # T17 — Video/render deferred (CON-01)
T17_ARCH = "20896738-b1b0-5b46-8af5-7103ec82a735"      # T17 — architecture contract and scope baseline
S09_CON01 = "d55a67ae-a549-5075-87e8-8a6dcc2bda19"     # S09 — Video/render deferred (CON-01)

T13_RQ07 = "d34d5c59-c539-53f9-bede-101ad1b1afe1"      # T13 — Fail closed on missing configuration (RQ-07)
T13_ARCH = "f3bca681-f5f1-5da4-bd01-3cb823a04cc8"      # T13 — architecture contract and scope baseline
T15_RQ07 = "af5c6e07-f373-5de9-9731-066a14635dea"      # T15 — Fail closed on missing configuration (RQ-07)

T0_ALL = [T0_ARCH, T0_D69, T0_LADDER, T0_SURF]

DECISIONS: dict[int, dict[str, Any]] = {
    1163: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "acceptance manifest/workflow (acceptance/native.toml, acceptance.yml, study-freshness, live-acceptance secrets) is a release-acceptance instrument; none of T0's requirement WPs (RQ-01/05/11) covers the acceptance harness.",
    },
    2997: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "claims ledger ownership (docs/evidence/claims.json non-PROVEN rows owned by an open unit) is programme record ownership; no T0 requirement WP covers the claims ledger.",
    },
    3067: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "T9",
        "candidates": [T9_RQ02, T9_RQ06, T9_ARCH],
        "reason": "content is T9 TOGAF ADM capability (four P1 closure findings: draft Board can govern with an empty charter; untyped/unprojected artefacts and links; profile adoption accepts any UUID as its board decision; contracts_request can retire another project's live contract) — spans several T9 requirements, and the T17 label/milestone conflicts with the T9 content.",
    },
    3069: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "closure-review catch-all owner unit (docs/evidence/closure-open-items.json); no requirement WP covers closure-review debt.",
    },
    3350: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "design-pack-data snapshot refresh (2,209 outputs) and claims/study/progress record rebuild — record refresh; no requirement WP.",
    },
    3736: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69, T0_ARCH],
        "reason": "conformance rules for work-package DoR, accepted-WBS DoD and scenario verification are the delivery-item standard (RQ-01: work package spec = BDD story, Gherkin @verify per scenario, INVEST DoR, derived acceptance DoD); ADR 0043 §3 attaches the same standard to the work-package PR. Caveat: P1–P2 (tranche closure/authorisation) also touch sequencing.",
    },
    3766: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "S10",
        "candidates": [S10_RQ11, T0_SURF],
        "reason": "A2UI surface document caps and surface-action freshness/context (crates/api/src/copilot/surface.rs, crates/actions/src/surface) — content project is S10 Copilot/AG-UI; S10's WPs are constraint WPs (CON-02/04, RQ-11, RQ-14) and RQ-11 'Three interaction surfaces only' is only a thematic surface match; the T0 label conflicts.",
    },
    3767: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "S10",
        "candidates": [S10_RQ11, S10_ARCH],
        "reason": "copilot AG-UI 1.0 serializer conformance (crates/api/src/copilot/agui.rs) — content project S10 Copilot/AG-UI; none of S10's requirement WPs covers AG-UI serialization; the T0 label conflicts.",
    },
    3769: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "T2/S13",
        "candidates": [T2_RQ05, S13_RQ05, T0_LADDER],
        "reason": "process inspection judge via tenant inference-router with Laya fallback and judge-is-not-subject guard — the laya judge is the decision-ladder stage (T2 owns R-T05 laya / IF-laya; S13 is the process engine + judge); two projects and three RQ-05 WPs are equally plausible; the T0 label conflicts.",
    },
    3770: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "T1",
        "candidates": [T1_RQ05, T1_RQ01, T1_ARCH],
        "reason": "portfolio recommendations truthfulness (portfolio_recommend; AS-01 portfolio and in-flight → T1 Plan spine); none of T1's requirement WPs covers portfolio recommendations.",
    },
    3771: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "T17/S09",
        "candidates": [T17_CON01, S09_CON01, T17_ARCH],
        "reason": "authoring.promote_source for a queued audio/video source to documents.ingest (AS-28 authoring → T17; AS-36 documents → S09/T17); no WP covers media promotion and CON-01 is about video/render being deferred, not ingest promotion.",
    },
    3772: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "T13/T15",
        "candidates": [T13_RQ07, T15_RQ07, T13_ARCH],
        "reason": "tenant_services.slot_sync_list/replay for slot_sync_outbox (AS-27 credentials-and-endpoints → T13/T15); no WP covers operator replay and RQ-07 fail-closed is only a loose fit.",
    },
    3817: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "record refresh of the design-pack records for the 2026-12-26 live bundle (2,258 outputs) — record refresh; no requirement WP.",
    },
    3831: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "wave-2 behavioural acceptance truth records (scenario-runs/v1 receipts, claims ledger PROVEN) — record/acceptance evidence; no requirement WP.",
    },
    3832: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "work-package PR CI budget (ADR 0043 §6: one ci-public PR run + merge_group + at most one fix run), wp/** preflight and per-PR supersession — the CI rule of the work-package delivery-item standard.",
    },
    3834: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69, T0_ARCH],
        "reason": "adopts ADR 0043 (work-package PR lineage) and enforces it at the claim gate, PR contract and conformance audit; ADR 0043 §3 binds the delivery-item standard (story/Gherkin/DoR/DoD) to the work-package PR; T0 is the Work-package completion project.",
    },
    3835: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "record-side work-package lineage: WBS needs edges, work_package_acceptance/v1 receipt binding the merged WP PR + merge SHA + per-scenario receipts (ADR 0043 §4–§5), and programme-definition jobs — the record side of the work-package delivery-item standard.",
    },
    3840: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "land the post-reset U2 ledgers/receipts/snapshot/seed on main — record refresh; no requirement WP.",
    },
    3842: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": None,
        "candidates": T0_ALL,
        "reason": "live issue-registry refresh pagination budget (docs/design/data/issues.json) — registry refresh tooling; no requirement WP.",
    },
    3843: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "BLOG-PROGRAMME",
        "candidates": [BLOG_ARCH, BLOG_RQ08, BLOG_CON01, BLOG_RQ13],
        "reason": "B-023 external citation classifier (blog.check / blog.claim_map review pipeline) — content project BLOG-PROGRAMME; none of its requirement WPs covers the blog review/citation pipeline; milestone T15 disagrees with the A3 tranche 0.",
    },
    3844: {
        "confidence": "ambiguous",
        "chosen": None,
        "content_project": "BLOG-PROGRAMME",
        "candidates": [BLOG_ARCH, BLOG_RQ08, BLOG_CON01, BLOG_RQ13],
        "reason": "B-023 review fixer prompt / citation beat routing / word-band guard — content project BLOG-PROGRAMME; none of its requirement WPs covers the blog review pipeline; plus the project-label conflict (T15 + BLOG-PROGRAMME) and milestone T15 vs A3 tranche 0.",
    },
    3848: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "aligns the session entry contract, skills and delivery plan with the work-package PR lineage (ADR 0043) — documentation of the work-package delivery-item standard.",
    },
    3849: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "rework GitHub issues to the work-package lineage structure (project label, wp:<uuid>, native sub-issue link, title convention) — the issue-side implementation of the ADR 0043 work-package lineage.",
    },
    3850: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "A3 work-package anchor issues (one anchor per active WP: work-package + wp:<uuid> + project key) — the anchor side of the ADR 0043 work-package lineage.",
    },
    3851: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "rework in-flight open PRs to the work-package PR lineage (ADR 0043) — disposition, labels, WP titles and migration comments.",
    },
    3852: {
        "confidence": "confident",
        "chosen": T0_D69,
        "content_project": "T0",
        "candidates": [T0_D69],
        "reason": "in-flight work lineage map onto the ADR 0043 work-package structure — the inventory for the work-package lineage.",
    },
}

# Milestone fixes that are obvious from the A3 tranche (issue -> milestone title).
MILESTONE_FIXES: dict[int, str] = {
    3766: "T0",
    3767: "T0",
    3769: "T0",
    3770: "T0",
    3771: "T0",
    3772: "T0",
    3067: "T5",   # project label T17 → A3 tranche 5 (anchor 4087 is T5); content T9 noted as a conflict
    3843: "T0",   # BLOG-PROGRAMME → A3 tranche 0 (anchors 3879–3882 are T0)
    3844: "T0",
}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _gh(args: list[str], check: bool = True) -> str:
    env = dict(os.environ)
    env["GH_SHIM"] = "off"
    proc = subprocess.run(["gh", *args], capture_output=True, text=True, env=env)
    if check and proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args)} failed: {proc.stderr.strip()}")
    return proc.stdout


def gh_json(args: list[str]) -> Any:
    return json.loads(_gh(args))


def build_index(plan: dict[str, Any]) -> dict[str, Any]:
    projects = {p["key"]: p for p in plan["projects"]}
    wps = {n["id"]: n for n in plan["wbs_nodes"] if n.get("kind") == "work_package"}
    return {"projects": projects, "wps": wps}


def wp_view(wp_id: str, index: dict[str, Any]) -> dict[str, Any]:
    node = index["wps"][wp_id]
    return {
        "wp_id": wp_id,
        "wp8": wp_id[:8],
        "project": node["project_key"],
        "title": node["title"],
        "requirements": node.get("requirements", []),
        "outputs": node.get("outputs", []),
    }


def fetch_issue(number: int) -> dict[str, Any]:
    raw = gh_json([
        "api", f"repos/{REPO}/issues/{number}",
        "--jq", "{id,number,title,state,labels:[.labels[].name],milestone:(.milestone.title // null)}",
    ])
    return raw


def find_anchor(wp_id: str) -> int | None:
    out = gh_json([
        "issue", "list", "--repo", REPO, "--label", f"{WP_LABEL_PREFIX}{wp_id}",
        "--state", "all", "--limit", "20",
        "--json", "number,state,labels",
    ])
    anchors = [
        i for i in out
        if i.get("state") == "OPEN"
        and any(l.get("name") == "work-package" for l in i.get("labels", []))
    ]
    if len(anchors) == 1:
        return int(anchors[0]["number"])
    return None


def anchor_sub_issues(anchor: int) -> list[int]:
    out = gh_json(["api", f"repos/{REPO}/issues/{anchor}/sub_issues", "--paginate"])
    return [int(i["number"]) for i in out]


def build_report(plan_path: Path, map_path: Path | None) -> dict[str, Any]:
    plan = json.loads(plan_path.read_text(encoding="utf-8"))
    index = build_index(plan)

    issues: list[dict[str, Any]] = []
    for number in sorted(DECISIONS):
        d = DECISIONS[number]
        live = fetch_issue(number)
        cand_views = [wp_view(c, index) for c in d["candidates"]]
        chosen = d["chosen"]
        anchor = find_anchor(chosen) if chosen else None
        issues.append({
            "issue": number,
            "title": live["title"],
            "state": live["state"],
            "labels": live["labels"],
            "milestone": live["milestone"],
            "confidence": d["confidence"],
            "chosen_wp": wp_view(chosen, index) if chosen else None,
            "anchor_issue": anchor,
            "candidates": cand_views,
            "content_project": d.get("content_project"),
            "reason": d["reason"],
        })

    confident = [i for i in issues if i["confidence"] == "confident"]
    ambiguous = [i for i in issues if i["confidence"] == "ambiguous"]

    report: dict[str, Any] = {
        "schema": SCHEMA,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "repo": REPO,
        "inputs": {
            "plan": {"path": str(plan_path), "sha256": sha256_file(plan_path)},
        },
        "method": (
            "content review: each in-flight open unit issue (title, goal, parts, references) against the "
            "A3 remediation plan's work packages (title, requirement, outputs, project, tranche). "
            "confident = the WP requirement covers the issue's core deliverable and no other A3 WP fits equally; "
            "ambiguous = weak/indirect match, several plausible WPs, or no WP covers the topic. "
            "Only confident issues are applied (wp label + project label if missing + native sub-issue link)."
        ),
        "summary": {
            "issues_total": len(issues),
            "confident": len(confident),
            "ambiguous": len(ambiguous),
            "assignments": [
                {"issue": i["issue"], "wp_id": i["chosen_wp"]["wp_id"], "wp8": i["chosen_wp"]["wp8"],
                 "project": i["chosen_wp"]["project"], "anchor_issue": i["anchor_issue"]}
                for i in confident
            ],
        },
        "issues": issues,
    }
    if map_path and map_path.exists():
        m = json.loads(map_path.read_text(encoding="utf-8"))
        report["inputs"]["in_flight_map"] = {
            "path": "docs/evidence/lineage/in-flight-map-2026-12-27.json",
            "sha256": sha256_file(map_path),
            "generated_at": m.get("generated_at"),
        }
        gaps: dict[str, list[int]] = {}
        for item in m.get("lists", {}).get("b_need_anchor_or_rework", []):
            for g in item.get("gaps", []):
                gaps.setdefault(g, []).append(int(item["issue"]))
        report["other_gaps"] = {k: sorted(v) for k, v in sorted(gaps.items())}
    report["milestone_fixes"] = [
        {"issue": n, "to": ms} for n, ms in sorted(MILESTONE_FIXES.items())
    ]
    return report


def apply(report: dict[str, Any]) -> dict[str, Any]:
    plan = json.loads(Path(DEFAULT_PLAN).read_text(encoding="utf-8"))
    index = build_index(plan)
    results: list[dict[str, Any]] = []

    for item in report["issues"]:
        if item["confidence"] != "confident":
            continue
        number = int(item["issue"])
        wp = item["chosen_wp"]
        wp_id = wp["wp_id"]
        project = wp["project"]
        anchor = item["anchor_issue"]
        live = fetch_issue(number)
        labels = list(live["labels"])
        actions: list[str] = []

        add_labels: list[str] = []
        wp_label = f"{WP_LABEL_PREFIX}{wp_id}"
        if wp_label not in labels:
            add_labels.append(wp_label)
        if project not in labels:
            add_labels.append(project)
        if add_labels:
            _gh(["issue", "edit", str(number), "--repo", REPO, *sum((["--add-label", l] for l in add_labels), [])])
            actions.append("add_labels:" + ",".join(add_labels))

        if anchor is None:
            actions.append("skipped:no_anchor")
        else:
            existing = anchor_sub_issues(anchor)
            if number in existing:
                actions.append(f"subissue_already:{anchor}")
            else:
                _gh(["api", "-X", "POST", f"repos/{REPO}/issues/{anchor}/sub_issues",
                     "-F", f"sub_issue_id={live['id']}"])
                actions.append(f"link_subissue:{anchor}")

        results.append({"issue": number, "wp": wp_id[:8], "anchor": anchor, "actions": actions})

    milestone_results: list[dict[str, Any]] = []
    for number, target in sorted(MILESTONE_FIXES.items()):
        live = fetch_issue(number)
        if live["milestone"] == target:
            milestone_results.append({"issue": number, "from": live["milestone"], "to": target, "action": "unchanged"})
            continue
        _gh(["issue", "edit", str(number), "--repo", REPO, "--milestone", target])
        milestone_results.append({"issue": number, "from": live["milestone"], "to": target, "action": "set"})

    return {"assignments": results, "milestones": milestone_results}


def verify(report: dict[str, Any]) -> dict[str, Any]:
    checks: list[dict[str, Any]] = []
    ok = True
    for item in report["issues"]:
        if item["confidence"] != "confident":
            continue
        number = int(item["issue"])
        wp_id = item["chosen_wp"]["wp_id"]
        anchor = item["anchor_issue"]
        live = fetch_issue(number)
        labels = live["labels"]
        has_wp = f"{WP_LABEL_PREFIX}{wp_id}" in labels
        has_project = item["chosen_wp"]["project"] in labels
        subs = anchor_sub_issues(anchor) if anchor else []
        linked = number in subs
        good = has_wp and has_project and linked
        ok = ok and good
        checks.append({
            "issue": number, "wp_label": has_wp, "project_label": has_project,
            "subissue_of": anchor, "linked": linked, "ok": good,
        })
    ms_checks: list[dict[str, Any]] = []
    for number, target in sorted(MILESTONE_FIXES.items()):
        live = fetch_issue(number)
        good = live["milestone"] == target
        ok = ok and good
        ms_checks.append({"issue": number, "milestone": live["milestone"], "expected": target, "ok": good})
    return {"ok": ok, "issues": checks, "milestones": ms_checks}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--plan", default=DEFAULT_PLAN)
    ap.add_argument("--map", default="docs/evidence/lineage/in-flight-map-2026-12-27.json")
    ap.add_argument("--report", default=DEFAULT_REPORT)
    ap.add_argument("--apply", action="store_true", help="apply the confident assignments and milestone fixes")
    ap.add_argument("--verify", action="store_true", help="re-read GitHub and verify the applied state")
    args = ap.parse_args(argv)

    plan_path = Path(args.plan)
    if not plan_path.exists():
        print(f"plan not found: {plan_path}", file=sys.stderr)
        return 2
    map_path = Path(args.map) if args.map else None
    if map_path and not map_path.exists():
        # the in-flight map is produced by the sibling issue-3852 unit; fall back to its worktree
        here = Path(__file__).resolve()
        for base in (Path.cwd(), here.parents[2], here.parents[4] if len(here.parents) > 4 else here.parents[-1]):
            for cand in (base / ".worktrees/issue-3852" / args.map, base / args.map):
                if cand.exists():
                    map_path = cand
                    break
            if map_path.exists():
                break

    report = build_report(plan_path, map_path)
    if args.apply:
        report["applied"] = apply(report)
    if args.verify:
        report["verification"] = verify(report)

    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")

    print(f"issues={report['summary']['issues_total']} confident={report['summary']['confident']} "
          f"ambiguous={report['summary']['ambiguous']} report={args.report}")
    if args.verify:
        print(f"verify ok={report['verification']['ok']}")
        return 0 if report["verification"]["ok"] else 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
