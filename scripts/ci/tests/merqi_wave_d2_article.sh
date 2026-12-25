#!/usr/bin/env bash
# conveyor#3345 — WVD2.1–WVD2.2: Wave D D2 local definition (one article through the blog
# pipeline: research -> authoring -> review -> publish PR -> merge-SHA verification).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1
#   bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.2
#   bash scripts/ci/tests/merqi_wave_d2_article.sh        # runs both scenarios
#
# Reads committed source, docs and seed only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVD2.<n> ...` / `FAIL: WVD2.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2.
#
# @verify=WVD2.1 the D2 local definition docs/plans/merqi/wave-d/d2-article.md and
#                 docs/plans/merqi/wave-d/campaigns.json name one article through the five blog
#                 pipeline stages research, authoring, review, publish PR and merge-SHA
#                 verification; every stage action exists in docs/design/data/actions.json and is
#                 declared in its named source file, the three seeded workflows blog.research,
#                 blog.divergent_authoring and blog.review exist in
#                 seed/processes/workflows/catalogue.yaml, and the four blockers #3250, #3273,
#                 #3274 and #3275 are recorded CLOSED with their fix commits; every live clause is
#                 live-pending with no invented merge SHA; negative fixtures (stage removed or
#                 reordered, unknown action, action removed from the doc, missing workflow key,
#                 missing source path, blocker not closed or dropped, claimed live run, non-live
#                 status, invented merge SHA, dropped excluded blocker) are refused.
# @verify=WVD2.2 the D2 local definition is registered in campaigns.json rows.D2, the wave-d
#                 README and the V2-ROADMAP D2 row, naming docs/plans/merqi/wave-d/d2-article.md
#                 and the WVD2.1/WVD2.2 scenarios, with live_run live-pending (claimed=false,
#                 owner approval pending, null merge SHA / PR / published claims), pending on
#                 #3164, #3337 and owner approval, while D1/D3/D5/D6 stay present and live-pending;
#                 negative fixtures (rows.D2 removed, scenario dropped, wrong verify command,
#                 README or roadmap link missing, live claim true, owner approval dropped,
#                 missing local definition path, missing pending dependency, D1 marked live,
#                 excluded blocker reopened) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1] if len(sys.argv) > 1 else ""

D2_DOC_REL = "docs/plans/merqi/wave-d/d2-article.md"
CAMPAIGNS_REL = "docs/plans/merqi/wave-d/campaigns.json"
README_REL = "docs/plans/merqi/wave-d/README.md"
ROADMAP_REL = "docs/plans/merqi/V2-ROADMAP.md"
ACTIONS_REL = "docs/design/data/actions.json"
CATALOGUE_REL = "seed/processes/workflows/catalogue.yaml"

STAGE_SPECS = [
    ("D2.1", "research", "blog.research", [
        "blog.start", "blog.research_plan", "blog.research_compose",
        "blog.dossier_merge", "blog.beat_slices",
    ]),
    ("D2.2", "authoring", "blog.divergent_authoring", [
        "blog.framings_plan", "blog.cores_compose", "blog.check_merge_plan",
        "blog.check_shape", "blog.render", "blog.og_render",
    ]),
    ("D2.3", "review", "blog.review", [
        "blog.check", "blog.claim_map", "blog.review_plan", "blog.review_converge",
        "blog.review_target", "blog.review_fix", "blog.review_recheck",
        "blog.review_certify",
    ]),
    ("D2.4", "publish PR", None, ["blog.publish", "blog.pr_status"]),
    ("D2.5", "merge-SHA verification", None, ["blog.verify_start", "blog.verify_retrieval"]),
]

CLOSED_BLOCKERS = {
    3250: "9ec118af28",
    3273: "ebc76a481f",
    3274: "3f0a1ae6c6",
    3275: "79fceed790",
}

SHA40_RE = re.compile(r"\b[0-9a-fA-F]{40}\b")
WF_KEY_RE_TMPL = r"(?m)^\s*-\s*key:\s*{key}\s*$"


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def load_json(rel, errors):
    raw = read_text(rel, errors)
    if not raw:
        return None
    try:
        value = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{rel} is not valid JSON: {exc}")
        return None
    if not isinstance(value, dict):
        errors.append(f"{rel} must be a JSON object")
        return None
    return value


def load_actions(errors):
    data = load_json(ACTIONS_REL, errors)
    if data is None:
        return set()
    actions = data.get("actions")
    if not isinstance(actions, list) or not all(isinstance(a, str) for a in actions):
        errors.append(f"{ACTIONS_REL} lacks a string actions list")
        return set()
    return set(actions)


def workflow_present(catalogue, key):
    return re.search(WF_KEY_RE_TMPL.format(key=re.escape(key)), catalogue or "") is not None


def stage_declared_in_sources(action, sources, source_cache, problems, label):
    hit = False
    for rel in sources:
        if rel not in source_cache:
            path = ROOT / rel
            source_cache[rel] = path.read_text(encoding="utf-8") if path.is_file() else None
        text = source_cache[rel]
        if text is not None and f'name = "{action}"' in text:
            hit = True
        if text is None:
            pass
    if not hit:
        problems.append(
            f"{label}: action {action!r} is not declared in any named source {sources}"
        )


def stage_problems(data, actions, catalogue, errors, label):
    problems = []
    rows = data.get("rows") if isinstance(data, dict) else None
    row = rows.get("D2") if isinstance(rows, dict) else None
    if not isinstance(row, dict):
        return [f"{label}: rows.D2 is absent"]
    stages = row.get("stages")
    if not isinstance(stages, list) or not stages:
        return [f"{label}: rows.D2.stages is absent or empty"]
    by_id = {}
    for stage in stages:
        if isinstance(stage, dict) and isinstance(stage.get("id"), str):
            by_id[stage["id"]] = stage
    got_order = [
        stage.get("id") for stage in stages if isinstance(stage, dict)
    ]
    want_order = [spec[0] for spec in STAGE_SPECS]
    if got_order != want_order:
        problems.append(
            f"{label}: D2 stages must be ordered {want_order}, got {got_order}"
        )
    source_cache = {}
    for ident, name, workflow, expected_actions in STAGE_SPECS:
        stage = by_id.get(ident)
        if stage is None:
            problems.append(f"{label}: D2 stage {ident} ({name}) is absent")
            continue
        if str(stage.get("name") or "") != name:
            problems.append(
                f"{label}: D2 stage {ident} name is {stage.get('name')!r}, expected {name!r}"
            )
        stage_actions = stage.get("actions")
        if not isinstance(stage_actions, list) or not all(
            isinstance(a, str) for a in stage_actions
        ):
            problems.append(f"{label}: D2 stage {ident} actions are not a string list")
            stage_actions = []
        for action in expected_actions:
            if action not in stage_actions:
                problems.append(
                    f"{label}: D2 stage {ident} does not name action {action!r}"
                )
        for action in stage_actions:
            if action not in actions:
                problems.append(
                    f"{label}: D2 stage {ident} names action {action!r} absent from {ACTIONS_REL}"
                )
        if workflow is not None:
            if stage.get("workflow") != workflow:
                problems.append(
                    f"{label}: D2 stage {ident} workflow is {stage.get('workflow')!r}, expected {workflow!r}"
                )
            if not workflow_present(catalogue, workflow):
                problems.append(
                    f"{label}: seeded workflow {workflow!r} is absent from {CATALOGUE_REL}"
                )
        elif stage.get("workflow") not in (None, ""):
            problems.append(
                f"{label}: D2 stage {ident} must not name a workflow, got {stage.get('workflow')!r}"
            )
        sources = stage.get("sources")
        if not isinstance(sources, list) or not sources or not all(
            isinstance(s, str) and s for s in sources
        ):
            problems.append(f"{label}: D2 stage {ident} sources are not a non-empty path list")
            sources = []
        for rel in sources:
            if not (ROOT / rel).is_file():
                problems.append(
                    f"{label}: D2 stage {ident} source {rel!r} does not exist"
                )
        for action in expected_actions:
            stage_declared_in_sources(
                action, sources, source_cache, problems, f"{label} D2 stage {ident}"
            )
    article = row.get("article")
    if not isinstance(article, dict):
        problems.append(f"{label}: rows.D2.article is absent")
    else:
        if article.get("count") != 1:
            problems.append(f"{label}: D2 must define exactly one article")
        if article.get("owner") != "conveyor":
            problems.append(f"{label}: D2 article must be conveyor-owned")
        if article.get("tenant_role") != "A" or article.get("tenant_slug") != "nonagentic":
            problems.append(f"{label}: D2 article must target tenant A (nonagentic)")
        package = article.get("subject_package")
        if not isinstance(package, str) or not (ROOT / package).is_dir():
            problems.append(f"{label}: D2 subject_package {package!r} does not exist")
    local = row.get("local_definition")
    if not isinstance(local, dict):
        problems.append(f"{label}: rows.D2.local_definition is absent")
    else:
        path = local.get("path")
        if path != D2_DOC_REL or not (ROOT / D2_DOC_REL).is_file():
            problems.append(
                f"{label}: rows.D2.local_definition.path {path!r} must name the existing {D2_DOC_REL}"
            )
        if local.get("status") != "local-definition-live-pending":
            problems.append(
                f"{label}: rows.D2.local_definition.status must be local-definition-live-pending"
            )

    blockers = row.get("closed_blockers")
    if not isinstance(blockers, list) or not blockers:
        problems.append(f"{label}: rows.D2.closed_blockers is absent or empty")
    else:
        seen = {}
        for entry in blockers:
            if isinstance(entry, dict):
                seen[entry.get("issue")] = entry
        for issue, commit in CLOSED_BLOCKERS.items():
            entry = seen.get(issue)
            if entry is None:
                problems.append(f"{label}: D2 closed_blockers lacks #{issue}")
                continue
            if entry.get("status") != "CLOSED":
                problems.append(
                    f"{label}: D2 blocker #{issue} status is {entry.get('status')!r}, expected CLOSED"
                )
            if entry.get("commit") != commit:
                problems.append(
                    f"{label}: D2 blocker #{issue} commit is {entry.get('commit')!r}, expected {commit!r}"
                )

    scenarios = row.get("acceptance_scenarios")
    if not isinstance(scenarios, list) or not scenarios:
        problems.append(f"{label}: rows.D2.acceptance_scenarios is absent or empty")
    else:
        by_scenario = {
            s.get("id"): s for s in scenarios if isinstance(s, dict)
        }
        for sid in ("WVD2.1", "WVD2.2"):
            entry = by_scenario.get(sid)
            if entry is None:
                problems.append(f"{label}: D2 acceptance_scenarios lacks {sid}")
            elif entry.get("verify") != f"bash scripts/ci/tests/merqi_wave_d2_article.sh {sid}":
                problems.append(
                    f"{label}: D2 scenario {sid} verify is {entry.get('verify')!r}"
                )

    live = row.get("live_run")
    if not isinstance(live, dict):
        problems.append(f"{label}: rows.D2.live_run is absent")
    else:
        if live.get("status") != "live-pending":
            problems.append(
                f"{label}: D2 live_run.status is {live.get('status')!r}, expected live-pending"
            )
        if live.get("claimed") is not False:
            problems.append(f"{label}: D2 live_run.claimed must be false")
        if live.get("claimed_merge_sha") is not None:
            problems.append(f"{label}: D2 must not claim a merge SHA")
        if live.get("claimed_pr_number") is not None:
            problems.append(f"{label}: D2 must not claim a PR number")
        if live.get("claimed_published") is not False:
            problems.append(f"{label}: D2 must not claim a published article")
        blocked = live.get("blocked_by")
        if not isinstance(blocked, list) or "#3164" not in blocked:
            problems.append(f"{label}: D2 live_run must be blocked by #3164")
        if live.get("subject_issue") != "#3337":
            problems.append(f"{label}: D2 live_run must name subject issue #3337")
        if live.get("owner_approval") != "pending":
            problems.append(f"{label}: D2 live_run must record owner approval pending")
        pending_ids = {
            e.get("id") for e in live.get("pending_on", []) if isinstance(e, dict)
        }
        for needed in ("#3164", "#3337", "owner-approval"):
            if needed not in pending_ids:
                problems.append(f"{label}: D2 live_run.pending_on lacks {needed}")
        if SHA40_RE.search(json.dumps(row, sort_keys=True)):
            problems.append(f"{label}: rows.D2 carries an invented 40-hex merge SHA")

    excluded = data.get("excluded") if isinstance(data, dict) else None
    d2_excluded = None
    if isinstance(excluded, list):
        for entry in excluded:
            if isinstance(entry, dict) and entry.get("row") == "D2":
                d2_excluded = entry
    if not isinstance(d2_excluded, dict):
        problems.append(f"{label}: excluded D2 row is absent")
    else:
        blocked = d2_excluded.get("blocked_by")
        if not isinstance(blocked, list) or not set(CLOSED_BLOCKERS) <= set(blocked):
            problems.append(
                f"{label}: excluded D2 must record all four blockers {sorted(CLOSED_BLOCKERS)}"
            )
        state = d2_excluded.get("state_measured_2026_12_22")
        if not isinstance(state, dict):
            problems.append(f"{label}: excluded D2 state_measured_2026_12_22 is absent")
        else:
            for issue in CLOSED_BLOCKERS:
                if state.get(str(issue)) != "CLOSED":
                    problems.append(
                        f"{label}: excluded D2 state_measured_{issue} is not CLOSED"
                    )
        if d2_excluded.get("blog_files_touched") is not False:
            problems.append(f"{label}: excluded D2 must record blog_files_touched false")

    grounding = data.get("grounding") if isinstance(data, dict) else None
    if not isinstance(grounding, dict):
        problems.append(f"{label}: grounding is absent")
    else:
        for key in ("d2_local_definition", "blog_programme_index", "blog_workflows"):
            value = grounding.get(key)
            if not isinstance(value, str) or not value:
                problems.append(f"{label}: grounding.{key} is absent")
            elif not (ROOT / value.split("#", 1)[0]).exists():
                problems.append(
                    f"{label}: grounding.{key} path {value!r} does not exist"
                )
    return problems


def doc_problems(doc, data, actions, errors, label):
    problems = []
    if not doc or not doc.strip():
        return [f"{label}: d2-article.md is absent or empty"]
    if not doc.startswith("---\n"):
        problems.append(f"{label}: d2-article.md lacks frontmatter")
    for needle in ("# Wave D D2", "## Pipeline stages", "## What exists vs absent",
                   "## Dependencies", "## Acceptance criteria", "live-pending"):
        if needle.lower() not in doc.lower():
            problems.append(f"{label}: d2-article.md lacks {needle!r}")
    for ident, name, workflow, expected_actions in STAGE_SPECS:
        if name.lower() not in doc.lower():
            problems.append(f"{label}: d2-article.md does not name stage {name!r}")
        for action in expected_actions:
            if action not in doc:
                problems.append(f"{label}: d2-article.md does not name action {action!r}")
        if workflow is not None and workflow not in doc:
            problems.append(f"{label}: d2-article.md does not name workflow {workflow!r}")
    for issue, commit in CLOSED_BLOCKERS.items():
        if f"#{issue}" not in doc:
            problems.append(f"{label}: d2-article.md does not name closed blocker #{issue}")
        if commit not in doc:
            problems.append(f"{label}: d2-article.md does not name fix commit {commit}")
    if "CLOSED" not in doc:
        problems.append(f"{label}: d2-article.md does not record the blockers CLOSED")
    if "WVD2.1" not in doc or "WVD2.2" not in doc:
        problems.append(f"{label}: d2-article.md does not name WVD2.1 and WVD2.2")
    if SHA40_RE.search(doc):
        problems.append(f"{label}: d2-article.md carries an invented 40-hex merge SHA")
    return problems


def registration_problems(data, readme, roadmap, actions, catalogue, errors, label):
    problems = stage_problems(data, actions, catalogue, errors, label)
    rows = data.get("rows") if isinstance(data, dict) else None
    if not isinstance(rows, dict):
        problems.append(f"{label}: rows is absent")
    if not readme or not readme.strip():
        problems.append(f"{label}: README.md is absent")
    else:
        for needle in ("d2-article.md", "WVD2.1", "WVD2.2", "#3274", "#3275",
                       "CLOSED", "live-pending"):
            if needle not in readme:
                problems.append(f"{label}: README.md lacks {needle!r}")
    d2_line = ""
    for line in (roadmap or "").splitlines():
        if line.startswith("| D2 |"):
            d2_line = line
            break
    if not d2_line:
        problems.append(f"{label}: V2-ROADMAP.md has no D2 acceptance row")
    else:
        for needle in ("wave-d/d2-article.md", "WVD2.1", "WVD2.2", "live-pending", "CLOSED"):
            if needle not in d2_line:
                problems.append(f"{label}: V2-ROADMAP D2 row lacks {needle!r}")
    if isinstance(rows, dict):
        for key in ("D1", "D3", "D5", "D6"):
            row = rows.get(key)
            if not isinstance(row, dict):
                problems.append(f"{label}: rows.{key} is absent (D1/D3/D5/D6 must stay present)")
                continue
            if key == "D6":
                live = row.get("live_read_back")
            else:
                live = row.get("live_run")
            if not isinstance(live, dict) or live.get("status") != "live-pending":
                problems.append(
                    f"{label}: rows.{key} live clause is no longer live-pending"
                )
    return problems


errors = []
data = load_json(CAMPAIGNS_REL, errors)
actions = load_actions(errors)
catalogue = read_text(CATALOGUE_REL, errors)
doc = read_text(D2_DOC_REL, errors)
readme = read_text(README_REL, errors)
roadmap = read_text(ROADMAP_REL, errors)
if errors or data is None:
    for message in errors or ["definitions could not be loaded"]:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def validate_wvd21(doc_text, campaign_data, cat_text):
    local_errors = []
    problems = []
    problems += doc_problems(doc_text, campaign_data, actions, local_errors, "WVD2.1")
    problems += stage_problems(campaign_data, actions, cat_text, local_errors, "WVD2.1")
    return problems + local_errors


def validate_wvd22(doc_text, campaign_data, readme_text, roadmap_text):
    local_errors = []
    problems = []
    problems += doc_problems(doc_text, campaign_data, actions, local_errors, "WVD2.2")
    problems += registration_problems(
        campaign_data, readme_text, roadmap_text, actions, catalogue, local_errors, "WVD2.2"
    )
    return problems + local_errors


if TAG == "WVD2.1":
    errs = validate_wvd21(doc, data, catalogue)
    fixtures = []

    def drop_stage(d, ident):
        d["rows"]["D2"]["stages"] = [
            s for s in d["rows"]["D2"]["stages"] if s.get("id") != ident
        ]

    def swap_stages(d):
        stages = d["rows"]["D2"]["stages"]
        stages[0], stages[1] = stages[1], stages[0]

    bad = copy.deepcopy(data)
    drop_stage(bad, "D2.2")
    fixtures.append(("stage D2.2 removed", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    swap_stages(bad)
    fixtures.append(("stages reordered", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["stages"][0]["actions"].append("blog.unknown")
    fixtures.append(("unknown action in stage", doc, bad, catalogue))

    fixtures.append(("action removed from doc", doc.replace("blog.verify_retrieval", "blog.unknown_action"), data, catalogue))

    fixtures.append(("workflow key removed from catalogue", doc, data, catalogue.replace("  - key: blog.review", "")))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["stages"][1]["workflow"] = None
    fixtures.append(("stage workflow dropped", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["stages"][0]["sources"].append("crates/actions/src/blog_missing.rs")
    fixtures.append(("missing source path", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["closed_blockers"][0]["status"] = "OPEN"
    fixtures.append(("blocker not closed", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["closed_blockers"] = [
        b for b in bad["rows"]["D2"]["closed_blockers"] if b.get("issue") != 3274
    ]
    fixtures.append(("blocker #3274 dropped", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["closed_blockers"][0]["commit"] = "0000000000"
    fixtures.append(("blocker fix commit wrong", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["status"] = "done"
    fixtures.append(("live status done", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["claimed"] = True
    fixtures.append(("live run claimed", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["claimed_merge_sha"] = "0123456789abcdef0123456789abcdef01234567"
    fixtures.append(("invented merge SHA", doc, bad, catalogue))

    fixtures.append(("doc invents 40-hex merge SHA", doc + "\nmerge SHA: 0123456789abcdef0123456789abcdef01234567\n", data, catalogue))

    bad = copy.deepcopy(data)
    bad["excluded"][0]["blocked_by"] = [3250, 3273]
    fixtures.append(("excluded D2 blocker dropped", doc, bad, catalogue))

    bad = copy.deepcopy(data)
    bad["grounding"]["d2_local_definition"] = "docs/plans/merqi/wave-d/missing.md"
    fixtures.append(("grounding path missing", doc, bad, catalogue))

    refused = 0
    for name, fdoc, fdata, fcat in fixtures:
        if validate_wvd21(fdoc, fdata, fcat):
            refused += 1
        else:
            errs.append(f"negative fixture not refused: {name}")
    if errs:
        print("FAIL: WVD2.1 D2 local definition validation failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: WVD2.1 the D2 local definition names one article through the five blog pipeline "
        f"stages (research, authoring, review, publish PR, merge-SHA verification) with actions "
        f"in {ACTIONS_REL} and declared in their sources, the three seeded blog workflows, and "
        f"the four closed blockers #3250/#3273/#3274/#3275 with their fix commits; live clauses "
        f"live-pending with no invented merge SHA; {refused} negative fixtures refused"
    )

elif TAG == "WVD2.2":
    errs = validate_wvd22(doc, data, readme, roadmap)
    fixtures = []

    bad = copy.deepcopy(data)
    bad["rows"].pop("D2", None)
    fixtures.append(("rows.D2 removed", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["acceptance_scenarios"] = [
        s for s in bad["rows"]["D2"]["acceptance_scenarios"] if s.get("id") != "WVD2.2"
    ]
    fixtures.append(("scenario WVD2.2 dropped", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["acceptance_scenarios"][0]["verify"] = "bash scripts/ci/tests/other.sh WVD2.1"
    fixtures.append(("wrong verify command", doc, bad, readme, roadmap))

    fixtures.append(("README missing d2 link", doc, data, readme.replace("d2-article.md", "other.md"), roadmap))

    fixtures.append(("README missing WVD2.2", doc, data, readme.replace("WVD2.2", "WVDX"), roadmap))

    bad_roadmap = roadmap.replace(
        "Local definition: [wave-d/d2-article.md](wave-d/d2-article.md)",
        "Local definition: [wave-d/other.md](wave-d/other.md)",
    )
    fixtures.append(("roadmap D2 link missing", doc, data, readme, bad_roadmap))

    bad_roadmap = roadmap.replace("`WVD2.1`–`WVD2.2`", "`WVDX`–`WVDY`")
    fixtures.append(("roadmap D2 scenarios missing", doc, data, readme, bad_roadmap))

    bad_roadmap = roadmap.replace(
        "live-pending; blockers #3250/#3273/#3274/#3275 CLOSED",
        "live; blockers #3250/#3273/#3274/#3275 CLOSED",
    )
    fixtures.append(("roadmap D2 marked live", doc, data, readme, bad_roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["claimed_published"] = True
    fixtures.append(("published claimed", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["pending_on"] = [
        p for p in bad["rows"]["D2"]["live_run"]["pending_on"] if p.get("id") != "owner-approval"
    ]
    fixtures.append(("owner approval pending entry dropped", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["local_definition"]["path"] = "docs/plans/merqi/wave-d/missing.md"
    fixtures.append(("local definition path missing", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["blocked_by"] = []
    fixtures.append(("blocker #3164 dropped", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D2"]["live_run"]["claimed_merge_sha"] = "0123456789abcdef0123456789abcdef01234567"
    fixtures.append(("invented merge SHA", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["rows"]["D1"]["live_run"]["status"] = "done"
    fixtures.append(("D1 marked live", doc, bad, readme, roadmap))

    bad = copy.deepcopy(data)
    bad["excluded"][0]["state_measured_2026_12_22"]["3275"] = "OPEN"
    fixtures.append(("excluded blocker #3275 reopened", doc, bad, readme, roadmap))

    refused = 0
    for name, fdoc, fdata, freadme, froadmap in fixtures:
        if validate_wvd22(fdoc, fdata, freadme, froadmap):
            refused += 1
        else:
            errs.append(f"negative fixture not refused: {name}")
    if errs:
        print("FAIL: WVD2.2 D2 registration validation failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: WVD2.2 the D2 local definition is registered in campaigns.json rows.D2, the "
        f"wave-d README and the V2-ROADMAP D2 row with d2-article.md and WVD2.1/WVD2.2; "
        f"live_run is live-pending (claimed=false, owner approval pending, null merge SHA / PR / "
        f"published claims), pending #3164/#3337/owner approval, D1/D3/D5/D6 stay live-pending; "
        f"{refused} negative fixtures refused"
    )

else:
    print(f"unknown scenario {TAG!r}", file=sys.stderr)
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVD2.1 | WVD2.2) run_check "$scenario" ;;
  "")
    run_check WVD2.1
    run_check WVD2.2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1|WVD2.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_d2_article: FAIL" >&2
  exit 1
fi
