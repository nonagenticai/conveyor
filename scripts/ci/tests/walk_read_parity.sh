#!/usr/bin/env bash
# Walk-to-console read parity acceptance harness (issue #2673).
#
#   walk_read_parity.sh          run the U7.1 check
#   walk_read_parity.sh U7.1     run it and print `ok: U7.1` only when it passed
#
# Every walk screen read is either named by the console screen for the same route (following the
# screens modules the screen imports one hop) or recorded below with its reason.
# @verify=U7.1 — every walk read is reached by the console screen or exempt with a reason.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-}"
if [ -n "$WANT" ] && [ "$WANT" != "U7.1" ]; then
  echo "FAIL: unknown scenario ${WANT}" >&2
  exit 2
fi
python3 - <<'PY'
import json, re, pathlib

screens = json.load(open("crates/walk-game/data/screens.json"))["screens"]
app = pathlib.Path("apps/web/src/app.rs").read_text()
routes = dict(re.findall(r'<Route\s+path=path!\("([^"]+)"\)\s+view=([A-Za-z0-9_]+)', app))

mods = {}
for path in pathlib.Path("apps/web/src/screens").glob("*.rs"):
    text = path.read_text()
    for name in re.findall(r'pub fn ([A-Za-z0-9_]+)\s*\(', text):
        mods.setdefault(name, []).append(text)

def screen_text(component):
    texts = list(mods.get(component, []))
    joined = "\n".join(texts)
    for module in set(re.findall(r'use crate::screens::([a-z0-9_]+)::', joined)):
        target = pathlib.Path(f"apps/web/src/screens/{module}.rs")
        if target.exists():
            texts.append(target.read_text())
    return "\n".join(texts)

# Each exemption carries its reason; a row is never exempt without one.
EXEMPT = {
    ("/evals/improvement", "coach.list"):
        "the console's /improve screen renders coach.list; /evals/improvement is the benchmark hillclimb screen",
    ("/evals/improvement", "lessons.list"):
        "the console's /improve screen renders lessons.list; /evals/improvement is the benchmark hillclimb screen",
    ("/settings/inference", "approval_policies.list"):
        "/settings/inference redirects to /settings/services; approval_policies.list is read on /organisation and /approvals",
    ("/knowledge", "capabilities.list"):
        "the Sources & retrieval screen (sources.rs) reads capabilities.list; /knowledge mounts it in the #2670 workbench",
    ("/architecture", "architecture.profile_get"):
        "the game's Architecture wall reads architecture.profile_get for the phase overview (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.board_list"):
        "the game's Architecture wall reads architecture.board_list for the board decisions (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.contracts_list"):
        "the game's Architecture wall reads architecture.contracts_list for the delivery contracts (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.artifacts_list"):
        "the game's Architecture wall reads architecture.artifacts_list for the artefact register (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.repository_search"):
        "the game's Architecture wall reads architecture.repository_search for the artefact repository search (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.waivers_list"):
        "the game's Architecture wall reads architecture.waivers_list for the waivers register (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.reviews_list"):
        "the game's Architecture wall reads architecture.reviews_list for the architecture reviews (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "positions.chart"):
        "the game's Architecture wall reads positions.chart for the organisation context (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "departments.list"):
        "the game's Architecture wall reads departments.list for the organisation context (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/design/adm", "architecture.waivers_list"):
        "the game's Architecture wall reads architecture.waivers_list for the waivers register (BGG.18, #3665); the console ArchitectureScreen has no waivers register",
    ("/design/adm", "architecture.reviews_list"):
        "the game's Architecture wall reads architecture.reviews_list for the architecture reviews (BGG.18, #3665); the console ArchitectureScreen has no reviews register",
    ("/design/adm", "positions.chart"):
        "the game's Architecture wall reads positions.chart for the organisation context (BGG.18, #3665); the console ArchitectureScreen has no organisation section",
    ("/design/adm", "departments.list"):
        "the game's Architecture wall reads departments.list for the organisation context (BGG.18, #3665); the console ArchitectureScreen has no organisation section",
    ("/board/:board_id", "boards.get"):
        "the game's Board flow panel reads boards.get lanes (wip_limit, card_count); the console BoardScreen reads the same lanes through GET /api/boards/:id",
    ("/board/:board_id", "metrics.flow"):
        "the game's Board flow summary reads metrics.flow; the console board screen has no flow panel",
    ("/board/:board_id", "coach.list"):
        "the game's Board flow panel reads the board's coach queue items; the console coach queue lives on /improve",
    ("/board/:board_id", "messages.list"):
        "the game's Board flow panel reads the board's collaboration threads; the console messages.list lives on the meetings screen",
    ("/portfolio", "value_stream_budgets.list"):
        "the game's Portfolio dashboard reads value_stream_budgets.list for the budget and capacity section; the console PortfolioScreen has no budget panel",
    ("/portfolio", "stakeholders.list"):
        "the game's Portfolio dashboard reads the tenant stakeholders list; the console PortfolioScreen has no stakeholder panel",
    ("/portfolio", "metrics.flow"):
        "the game's Portfolio dashboard reads metrics.flow for the flow and capacity section; the console PortfolioScreen has no flow panel",
    ("/portfolio/:programme_id", "programmes.stream_list"):
        "the game's Programme dashboard reads the programme's streams; the console PortfolioScreen names no stream read",
    ("/portfolio/:programme_id", "stakeholders.list"):
        "the game's Programme dashboard reads stakeholders.list for the stakeholders section; the console PortfolioScreen has no stakeholder panel",
    ("/meetings", "decisions.list"):
        "the game's Council view reads decisions.list for the governance decision records (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/meetings", "ladder.list"):
        "the game's Council view reads ladder.list for the ladder decision records (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/meetings", "governed_assets.list"):
        "the game's Council view reads governed_assets.list (kind=minutes) for the published minutes (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/projects/:project_id", "baselines.list"):
        "the game's Project wall reads baselines.list for the delivery timeline; the console ProjectWorkspace has no baselines panel",
    ("/projects/:project_id", "positions.chart"):
        "the game's Project wall reads the project-scoped positions.chart for the organisation section; the console ProjectWorkspace names no organisation chart",
    ("/projects/:project_id", "raci.matrix"):
        "the game's Project wall reads the project-scoped raci.matrix for the organisation section; the console ProjectWorkspace names no RACI matrix",
    ("/operations", "runs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run on /operations; the console operations screen has no run panel (the console run queue is /runs)",
    ("/operations", "runs.get"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run's details on /operations; the console operations screen has no run panel (the console run detail is /runs/:run_id)",
    ("/operations", "jobs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the service queue from jobs.list on /operations; the console operations screen has no queue panel",
    ("/operations", "workers.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the worker queue buckets and host registry from workers.list on /operations; the console operations screen has no worker panel",
    ("/platform", "runs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "runs.get"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run's details on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "jobs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the service queue from jobs.list on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "workers.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the worker queue buckets and host registry from workers.list on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "ops.stack"):
        "the game's runtime rack chain (#3683 BGG.26) shows the app, pod section state and dependency summary from ops.stack on /platform; the console platform screen has no stack panel",
    ("/platform", "ops.dependency_health"):
        "the game's runtime rack chain (#3683 BGG.26) shows the probed dependencies from ops.dependency_health on /platform; the console operations screen reads ops.dependency_health, not platform.rs",
}

registry = set(json.load(open("docs/design/data/actions.json"))["actions"])
bad = []
for screen in screens:
    path = screen["path"]
    for read in screen.get("reads", []):
        if not isinstance(read, dict) or "action" not in read:
            continue
        action = read["action"]
        component = routes.get(path)
        if not component:
            bad.append(f"{path}: the console serves no route for walk read {action}")
            continue
        text = screen_text(component)
        named = set(re.findall(r'"([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)"', text)) & registry
        if action not in named and (path, action) not in EXEMPT:
            bad.append(f"{path}: walk read {action} is neither named by {component} nor exempt with a reason")

if bad:
    print("\n".join(bad))
    raise SystemExit(1)
print("ok: U7.1")
PY
